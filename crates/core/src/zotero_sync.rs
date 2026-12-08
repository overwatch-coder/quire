use crate::files::AttachmentManager;
use crate::models::{Item, NewItemInput};
use crate::store::{LibraryStore, StoreError};
use crate::zotero_import::{ZoteroImportError, ZoteroImporter};
use chrono::Utc;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZoteroSyncError {
    #[error("Zotero database not found at {0}")]
    MissingDatabase(String),
    #[error("I/O error during Zotero sync: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite error during Zotero sync: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Quire store error: {0}")]
    Store(#[from] StoreError),
    #[error("Zotero import error: {0}")]
    Import(#[from] ZoteroImportError),
    #[error("HTTP error contacting Zotero Connector: {0}")]
    Http(#[from] reqwest::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ZoteroSyncDirection {
    Pull,
    Push,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroSyncStatus {
    pub zotero_db_exists: bool,
    pub zotero_running: bool,
    pub zotero_items_count: usize,
    pub quire_items_count: usize,
    pub quire_deleted_count: usize,
    pub new_in_zotero: usize,
    pub new_in_quire: usize,
    pub trashed_in_quire: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroSyncSummary {
    pub direction: ZoteroSyncDirection,
    pub mode: String,
    pub zotero_running: bool,
    pub backup_path: Option<String>,
    pub pulled_new: usize,
    pub pulled_updated: usize,
    pub pushed_new: usize,
    pub pushed_updated: usize,
    pub pushed_trashed: usize,
    pub collections_synced: usize,
    pub attachments_copied: usize,
    pub warning: Option<String>,
}

/// Checks whether Zotero desktop is currently running (process check + loopback 23119 probe).
pub fn check_zotero_running() -> bool {
    if let Ok(out) = std::process::Command::new("pgrep")
        .args(["-ix", "zotero"])
        .output()
    {
        if out.status.success() && !out.stdout.is_empty() {
            return true;
        }
    }
    let addr: SocketAddr = ([127, 0, 0, 1], 23119).into();
    TcpStream::connect_timeout(&addr, Duration::from_millis(180)).is_ok()
}

fn open_readonly_zotero_snapshot(
    zotero_dir: &Path,
) -> Result<Option<(tempfile::TempDir, Connection)>, ZoteroSyncError> {
    let db_path = zotero_dir.join("zotero.sqlite");
    if !db_path.exists() {
        return Ok(None);
    }
    let tmp_dir = tempfile::tempdir()?;
    let tmp_db = tmp_dir.path().join("zotero.sqlite");
    fs::copy(&db_path, &tmp_db)?;
    for suffix in ["-wal", "-shm"] {
        let sidecar = zotero_dir.join(format!("zotero.sqlite{suffix}"));
        if sidecar.exists() {
            let _ = fs::copy(&sidecar, tmp_dir.path().join(format!("zotero.sqlite{suffix}")));
        }
    }
    let zconn = Connection::open_with_flags(
        &tmp_db,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    Ok(Some((tmp_dir, zconn)))
}

fn read_zotero_active_keys(zconn: &Connection) -> Result<HashSet<String>, ZoteroSyncError> {
    let mut stmt = zconn.prepare(
        r#"
        SELECT i.key
        FROM items i
        JOIN itemTypesCombined it ON it.itemTypeID = i.itemTypeID
        WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
          AND it.typeName NOT IN ('note', 'attachment', 'annotation')
        "#,
    )?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut keys = HashSet::new();
    for r in rows {
        keys.insert(r?);
    }
    Ok(keys)
}

/// Computes non-destructive sync diff statistics between Zotero (`zotero_dir`) and Quire's store.
pub fn get_zotero_sync_status(
    zotero_dir: &Path,
    store: &LibraryStore,
) -> Result<ZoteroSyncStatus, ZoteroSyncError> {
    let quire_items = store.list_items()?;
    let quire_deleted = store.list_deleted_item_keys()?;
    let quire_active_keys: HashSet<String> = quire_items.iter().map(|i| i.key.clone()).collect();
    let quire_deleted_set: HashSet<String> = quire_deleted.iter().cloned().collect();

    let zotero_running = check_zotero_running();

    let Some((_tmp, zconn)) = open_readonly_zotero_snapshot(zotero_dir)? else {
        return Ok(ZoteroSyncStatus {
            zotero_db_exists: false,
            zotero_running,
            zotero_items_count: 0,
            quire_items_count: quire_items.len(),
            quire_deleted_count: quire_deleted.len(),
            new_in_zotero: 0,
            new_in_quire: quire_items.len(),
            trashed_in_quire: 0,
        });
    };

    let zkeys = read_zotero_active_keys(&zconn)?;
    let new_in_zotero = zkeys
        .iter()
        .filter(|k| !quire_active_keys.contains(*k) && !quire_deleted_set.contains(*k))
        .count();
    let new_in_quire = quire_active_keys
        .iter()
        .filter(|k| !zkeys.contains(*k))
        .count();
    let trashed_in_quire = quire_deleted_set
        .iter()
        .filter(|k| zkeys.contains(*k))
        .count();

    Ok(ZoteroSyncStatus {
        zotero_db_exists: true,
        zotero_running,
        zotero_items_count: zkeys.len(),
        quire_items_count: quire_items.len(),
        quire_deleted_count: quire_deleted.len(),
        new_in_zotero,
        new_in_quire,
        trashed_in_quire,
    })
}

/// Pulls new items/collections/files from Zotero and fills empty fields on existing Quire items
/// without overwriting existing richer fields or resurrecting items deleted/merged in Quire.
pub fn pull_from_zotero(
    zotero_dir: &Path,
    store: &LibraryStore,
    attachment_manager: Option<&AttachmentManager>,
) -> Result<(usize, usize, usize, usize), ZoteroSyncError> {
    let import_summary = ZoteroImporter::import_from_zotero_dir(zotero_dir, store, attachment_manager)?;

    // Fill missing metadata/collections/tags on existing Quire items from Zotero snapshot
    let mut pulled_updated = 0usize;
    if let Some((_tmp, zconn)) = open_readonly_zotero_snapshot(zotero_dir)? {
        let mut key_to_id: HashMap<String, i64> = HashMap::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT i.itemID, i.key
                FROM items i
                JOIN itemTypesCombined it ON it.itemTypeID = i.itemTypeID
                WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
                  AND it.typeName NOT IN ('note', 'attachment', 'annotation')
                "#,
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for r in rows {
                let (iid, key) = r?;
                key_to_id.insert(key, iid);
            }
        }

        let mut fields_stmt = zconn.prepare(
            r#"
            SELECT fc.fieldName, idv.value
            FROM itemData id
            JOIN fieldsCombined fc ON fc.fieldID = id.fieldID
            JOIN itemDataValues idv ON idv.valueID = id.valueID
            WHERE id.itemID = ?1
            "#,
        )?;
        let mut cols_stmt = zconn.prepare(
            r#"
            SELECT c.key FROM collectionItems ci
            JOIN collections c ON c.collectionID = ci.collectionID
            WHERE ci.itemID = ?1
            "#,
        )?;
        let mut tags_stmt = zconn.prepare(
            r#"
            SELECT t.name FROM itemTags it
            JOIN tags t ON t.tagID = it.tagID
            WHERE it.itemID = ?1
            "#,
        )?;

        for item in store.list_items()? {
            let Some(&ziid) = key_to_id.get(&item.key) else {
                continue;
            };
            let mut zfields: BTreeMap<String, String> = BTreeMap::new();
            let frows = fields_stmt.query_map(params![ziid], |r| {
                let val = r.get::<_, rusqlite::types::Value>(1)?;
                let s = match val {
                    rusqlite::types::Value::Text(t) => t,
                    rusqlite::types::Value::Integer(n) => n.to_string(),
                    rusqlite::types::Value::Real(f) => f.to_string(),
                    _ => String::new(),
                };
                Ok((r.get::<_, String>(0)?, s))
            })?;
            for fr in frows {
                let (k, v) = fr?;
                if !v.trim().is_empty() {
                    zfields.insert(k, v);
                }
            }

            let zcols: Vec<String> = cols_stmt
                .query_map(params![ziid], |r| r.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            let ztags: Vec<String> = tags_stmt
                .query_map(params![ziid], |r| r.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;

            let mut changed = false;
            let mut abstract_note = item.abstract_note.clone();
            if abstract_note.trim().is_empty() {
                if let Some(za) = zfields.get("abstractNote") {
                    abstract_note = za.clone();
                    changed = true;
                }
            }
            let mut doi = item.doi.clone();
            if doi.trim().is_empty() {
                if let Some(zd) = zfields.get("DOI") {
                    doi = zd.clone();
                    changed = true;
                }
            }
            let mut publication_title = item.publication_title.clone();
            if publication_title.trim().is_empty() {
                if let Some(zp) = zfields
                    .get("publicationTitle")
                    .or_else(|| zfields.get("proceedingsTitle"))
                {
                    publication_title = zp.clone();
                    changed = true;
                }
            }
            let mut url = item.url.clone();
            if url.trim().is_empty() {
                if let Some(zu) = zfields.get("url") {
                    url = zu.clone();
                    changed = true;
                }
            }

            let mut cols_union = item.collections.clone();
            let col_set: HashSet<String> = cols_union.iter().cloned().collect();
            for zc in zcols {
                if !col_set.contains(&zc) {
                    cols_union.push(zc);
                    changed = true;
                }
            }

            let mut tags_union = item.tags.clone();
            let tag_lower: HashSet<String> =
                tags_union.iter().map(|t| t.to_ascii_lowercase()).collect();
            for zt in ztags {
                if !tag_lower.contains(&zt.to_ascii_lowercase()) {
                    tags_union.push(zt);
                    changed = true;
                }
            }

            if changed {
                store.update_item(
                    &item.key,
                    NewItemInput {
                        key: Some(item.key.clone()),
                        item_type: item.item_type.clone(),
                        title: item.title.clone(),
                        abstract_note,
                        publication_title,
                        date: item.date.clone(),
                        year: item.year,
                        doi,
                        isbn: item.isbn.clone(),
                        url,
                        citekey: Some(item.citekey.clone()),
                        citekey_pinned: item.citekey_pinned,
                        creators: item.creators.clone(),
                        tags: tags_union,
                        collections: cols_union,
                        fields: item.fields.clone(),
                    },
                )?;
                pulled_updated += 1;
            }
        }
    }

    Ok((
        import_summary.items_imported,
        pulled_updated,
        import_summary.collections_imported,
        import_summary.files_copied,
    ))
}

fn upsert_zotero_field(
    tx: &rusqlite::Transaction<'_>,
    item_id: i64,
    field_ids: &HashMap<String, i64>,
    field_name: &str,
    value: &str,
) -> Result<(), rusqlite::Error> {
    let trimmed = value.trim();
    let Some(&field_id) = field_ids.get(field_name) else {
        return Ok(());
    };
    if trimmed.is_empty() {
        return Ok(());
    }
    tx.execute(
        "INSERT OR IGNORE INTO itemDataValues (value) VALUES (?1)",
        params![trimmed],
    )?;
    let value_id: i64 = tx.query_row(
        "SELECT valueID FROM itemDataValues WHERE value = ?1",
        params![trimmed],
        |r| r.get(0),
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO itemData (itemID, fieldID, valueID) VALUES (?1, ?2, ?3)",
        params![item_id, field_id, value_id],
    )?;
    Ok(())
}

/// Pushes Quire collections, active items (new + merged/updated), and soft-deleted items
/// (moved into Zotero's `deletedItems` Trash) directly into `zotero_dir/zotero.sqlite`
/// after creating a timestamped backup. Must only be called when Zotero.app is NOT running.
pub fn push_to_zotero_sqlite(
    zotero_dir: &Path,
    store: &LibraryStore,
) -> Result<ZoteroSyncSummary, ZoteroSyncError> {
    let db_path = zotero_dir.join("zotero.sqlite");
    if !db_path.exists() {
        return Err(ZoteroSyncError::MissingDatabase(
            db_path.to_string_lossy().to_string(),
        ));
    }

    let stamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let backup_file = zotero_dir.join(format!("zotero.sqlite.quire-backup-{stamp}"));
    fs::copy(&db_path, &backup_file)?;

    let quire_collections = store.list_collections()?;
    let quire_items = store.list_items()?;
    let quire_deleted = store.list_deleted_item_keys()?;

    let mut conn = Connection::open(&db_path)?;
    conn.busy_timeout(Duration::from_secs(5))?;
    let tx = conn.transaction()?;

    // Ensure libraryID = 1 exists if synthetic DB doesn't pre-seed libraries table
    let has_libraries: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='libraries')",
        [],
        |r| r.get(0),
    )?;
    if has_libraries {
        let _ = tx.execute(
            "INSERT OR IGNORE INTO libraries (libraryID, type, editable, filesEditable, version, storageVersion, lastSync) VALUES (1, 'user', 1, 1, 0, 0, 0)",
            [],
        );
    }

    // Load lookup maps
    let mut item_type_ids: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT itemTypeID, typeName FROM itemTypesCombined")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (id, name) = r?;
            item_type_ids.insert(name, id);
        }
    }

    let mut field_ids: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT fieldID, fieldName FROM fieldsCombined")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (id, name) = r?;
            field_ids.insert(name, id);
        }
    }

    let mut creator_type_ids: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT creatorTypeID, creatorType FROM creatorTypes")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (id, name) = r?;
            creator_type_ids.insert(name, id);
        }
    }
    let default_creator_type_id = creator_type_ids.get("author").copied().unwrap_or(1);

    // 1. Upsert collections (two passes: create rows, then resolve parentCollectionID)
    let mut col_key_to_id: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT collectionID, key FROM collections")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (cid, key) = r?;
            col_key_to_id.insert(key, cid);
        }
    }

    let mut collections_synced = 0usize;
    for col in &quire_collections {
        if let Some(&cid) = col_key_to_id.get(&col.key) {
            tx.execute(
                "UPDATE collections SET collectionName = ?1, clientDateModified = CURRENT_TIMESTAMP, synced = 0 WHERE collectionID = ?2",
                params![col.name, cid],
            )?;
        } else {
            tx.execute(
                "INSERT INTO collections (collectionName, parentCollectionID, libraryID, key, version, synced, clientVersion) VALUES (?1, NULL, 1, ?2, 0, 0, 0)",
                params![col.name, col.key],
            )?;
            let cid = tx.last_insert_rowid();
            col_key_to_id.insert(col.key.clone(), cid);
            collections_synced += 1;
        }
    }
    for col in &quire_collections {
        if let Some(&cid) = col_key_to_id.get(&col.key) {
            let parent_cid = col
                .parent_key
                .as_deref()
                .and_then(|pk| col_key_to_id.get(pk).copied());
            tx.execute(
                "UPDATE collections SET parentCollectionID = ?1 WHERE collectionID = ?2",
                params![parent_cid, cid],
            )?;
        }
    }

    // 2. Push active Quire items
    let mut zotero_items_by_key: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT itemID, key FROM items")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for r in rows {
            let (iid, key) = r?;
            zotero_items_by_key.insert(key, iid);
        }
    }

    let mut pushed_new = 0usize;
    let mut pushed_updated = 0usize;
    for item in &quire_items {
        let type_id = item_type_ids
            .get(item.item_type.as_str())
            .or_else(|| item_type_ids.get("journalArticle"))
            .or_else(|| item_type_ids.get("document"))
            .or_else(|| item_type_ids.values().next())
            .copied()
            .unwrap_or(1);

        let item_id = if let Some(&existing_id) = zotero_items_by_key.get(&item.key) {
            // Ensure it isn't marked deleted if active in Quire
            tx.execute("DELETE FROM deletedItems WHERE itemID = ?1", params![existing_id])?;
            tx.execute(
                "UPDATE items SET itemTypeID = ?1, dateModified = CURRENT_TIMESTAMP, clientDateModified = CURRENT_TIMESTAMP, synced = 0 WHERE itemID = ?2",
                params![type_id, existing_id],
            )?;
            pushed_updated += 1;
            existing_id
        } else {
            tx.execute(
                "INSERT INTO items (itemTypeID, libraryID, key, version, synced, clientVersion) VALUES (?1, 1, ?2, 0, 0, 0)",
                params![type_id, item.key],
            )?;
            let new_id = tx.last_insert_rowid();
            zotero_items_by_key.insert(item.key.clone(), new_id);
            pushed_new += 1;
            new_id
        };

        upsert_zotero_field(&tx, item_id, &field_ids, "title", &item.title)?;
        upsert_zotero_field(&tx, item_id, &field_ids, "abstractNote", &item.abstract_note)?;
        upsert_zotero_field(
            &tx,
            item_id,
            &field_ids,
            "publicationTitle",
            &item.publication_title,
        )?;
        let date_str = if !item.date.trim().is_empty() {
            item.date.trim().to_string()
        } else if let Some(y) = item.year {
            y.to_string()
        } else {
            String::new()
        };
        upsert_zotero_field(&tx, item_id, &field_ids, "date", &date_str)?;
        upsert_zotero_field(&tx, item_id, &field_ids, "DOI", &item.doi)?;
        upsert_zotero_field(&tx, item_id, &field_ids, "ISBN", &item.isbn)?;
        upsert_zotero_field(&tx, item_id, &field_ids, "url", &item.url)?;
        for (fk, fv) in &item.fields {
            upsert_zotero_field(&tx, item_id, &field_ids, fk, fv)?;
        }

        // Refresh creators when item has creators
        if !item.creators.is_empty() {
            tx.execute("DELETE FROM itemCreators WHERE itemID = ?1", params![item_id])?;
            for (idx, c) in item.creators.iter().enumerate() {
                let first = c.first_name.trim();
                let last = c.last_name.trim();
                tx.execute(
                    "INSERT OR IGNORE INTO creators (firstName, lastName, fieldMode) VALUES (?1, ?2, 0)",
                    params![first, last],
                )?;
                let creator_id: i64 = tx.query_row(
                    "SELECT creatorID FROM creators WHERE firstName = ?1 AND lastName = ?2 AND fieldMode = 0",
                    params![first, last],
                    |r| r.get(0),
                )?;
                let ctype_id = creator_type_ids
                    .get(&c.creator_type)
                    .copied()
                    .unwrap_or(default_creator_type_id);
                tx.execute(
                    "INSERT OR IGNORE INTO itemCreators (itemID, creatorID, creatorTypeID, orderIndex) VALUES (?1, ?2, ?3, ?4)",
                    params![item_id, creator_id, ctype_id, idx as i64],
                )?;
            }
        }

        // Union tags
        for tag in &item.tags {
            let clean = tag.trim();
            if clean.is_empty() {
                continue;
            }
            tx.execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", params![clean])?;
            let tag_id: i64 = tx.query_row(
                "SELECT tagID FROM tags WHERE name = ?1",
                params![clean],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO itemTags (itemID, tagID, type) VALUES (?1, ?2, 0)",
                params![item_id, tag_id],
            )?;
        }

        // Union collection memberships
        for col_key in &item.collections {
            if let Some(&cid) = col_key_to_id.get(col_key) {
                tx.execute(
                    "INSERT OR IGNORE INTO collectionItems (collectionID, itemID, orderIndex) VALUES (?1, ?2, 0)",
                    params![cid, item_id],
                )?;
            }
        }
    }

    // 3. Move items deleted/merged in Quire to Zotero's Trash (deletedItems)
    let mut pushed_trashed = 0usize;
    for del_key in &quire_deleted {
        if let Some(&ziid) = zotero_items_by_key.get(del_key) {
            let already_deleted: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM deletedItems WHERE itemID = ?1)",
                    params![ziid],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or(false);
            if !already_deleted {
                tx.execute(
                    "INSERT OR IGNORE INTO deletedItems (itemID, dateDeleted) VALUES (?1, CURRENT_TIMESTAMP)",
                    params![ziid],
                )?;
                pushed_trashed += 1;
            }
        }
    }

    tx.commit()?;

    Ok(ZoteroSyncSummary {
        direction: ZoteroSyncDirection::Push,
        mode: "sqlite_full".to_string(),
        zotero_running: false,
        backup_path: Some(backup_file.to_string_lossy().to_string()),
        pulled_new: 0,
        pulled_updated: 0,
        pushed_new,
        pushed_updated,
        pushed_trashed,
        collections_synced,
        attachments_copied: 0,
        warning: None,
    })
}

/// Collects new Quire items that are not yet in `zotero_dir/zotero.sqlite` and counts merged/trashed items.
pub fn collect_connector_push_plan(
    zotero_dir: &Path,
    store: &LibraryStore,
) -> Result<(Vec<Item>, usize), ZoteroSyncError> {
    let quire_items = store.list_items()?;
    let quire_deleted = store.list_deleted_item_keys()?;
    if let Some((_tmp, zconn)) = open_readonly_zotero_snapshot(zotero_dir)? {
        let zkeys = read_zotero_active_keys(&zconn)?;
        let new_items = quire_items
            .into_iter()
            .filter(|it| !zkeys.contains(&it.key))
            .collect();
        let trashed_count = quire_deleted.iter().filter(|k| zkeys.contains(*k)).count();
        Ok((new_items, trashed_count))
    } else {
        Ok((quire_items, 0))
    }
}

pub async fn push_new_items_via_connector(items: &[Item]) -> Result<usize, ZoteroSyncError> {
    if items.is_empty() {
        return Ok(0);
    }
    let client = reqwest::Client::new();
    let payload_items: Vec<serde_json::Value> = items
        .iter()
        .map(|it| {
            json!({
                "id": it.key,
                "itemType": it.item_type.as_str(),
                "title": it.title,
                "abstractNote": it.abstract_note,
                "publicationTitle": it.publication_title,
                "date": if it.date.is_empty() { it.year.map(|y| y.to_string()).unwrap_or_default() } else { it.date.clone() },
                "DOI": it.doi,
                "ISBN": it.isbn,
                "url": it.url,
                "creators": it.creators.iter().map(|c| json!({
                    "firstName": c.first_name,
                    "lastName": c.last_name,
                    "creatorType": c.creator_type
                })).collect::<Vec<_>>(),
                "tags": it.tags.iter().map(|t| json!({ "tag": t })).collect::<Vec<_>>(),
            })
        })
        .collect();

    let res = client
        .post("http://127.0.0.1:23119/connector/saveItems")
        .json(&json!({ "items": payload_items }))
        .send()
        .await?;
    if !res.status().is_success() {
        return Err(ZoteroSyncError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Zotero Connector returned HTTP {}", res.status()),
        )));
    }
    Ok(items.len())
}

/// Runs Pull (`Zotero -> Quire`), Push (`Quire -> Zotero`), or Both (`Zotero <-> Quire`).
pub async fn sync_zotero(
    zotero_dir: &Path,
    store: &LibraryStore,
    attachment_manager: Option<&AttachmentManager>,
    direction: ZoteroSyncDirection,
) -> Result<ZoteroSyncSummary, ZoteroSyncError> {
    let mut pulled_new = 0usize;
    let mut pulled_updated = 0usize;
    let mut collections_synced = 0usize;
    let mut attachments_copied = 0usize;

    if matches!(direction, ZoteroSyncDirection::Pull | ZoteroSyncDirection::Both) {
        let (pnew, pupd, cols, files) = pull_from_zotero(zotero_dir, store, attachment_manager)?;
        pulled_new = pnew;
        pulled_updated = pupd;
        collections_synced += cols;
        attachments_copied = files;
    }

    if direction == ZoteroSyncDirection::Pull {
        return Ok(ZoteroSyncSummary {
            direction,
            mode: "readonly_snapshot".to_string(),
            zotero_running: check_zotero_running(),
            backup_path: None,
            pulled_new,
            pulled_updated,
            pushed_new: 0,
            pushed_updated: 0,
            pushed_trashed: 0,
            collections_synced,
            attachments_copied,
            warning: None,
        });
    }

    let zotero_running = check_zotero_running();
    if zotero_running {
        let (new_items, trashed_count) = collect_connector_push_plan(zotero_dir, store)?;
        let pushed_new = push_new_items_via_connector(&new_items).await?;
        let warning = Some(if trashed_count > 0 {
            format!(
                "Zotero.app is running: {pushed_new} new item(s) were sent via Zotero Connector, \
                 and {trashed_count} merged/trashed duplicate(s) are queued. Quit Zotero.app and click Sync again \
                 for full database write (with automatic SQLite backup)."
            )
        } else {
            format!(
                "Zotero.app is running: pushed {pushed_new} new item(s) via live Zotero Connector. \
                 Quit Zotero.app before syncing edits or duplicate removals back into Zotero."
            )
        });

        return Ok(ZoteroSyncSummary {
            direction,
            mode: "connector_live".to_string(),
            zotero_running: true,
            backup_path: None,
            pulled_new,
            pulled_updated,
            pushed_new,
            pushed_updated: 0,
            pushed_trashed: 0,
            collections_synced,
            attachments_copied,
            warning,
        });
    }

    let mut summary = push_to_zotero_sqlite(zotero_dir, store)?;
    summary.direction = direction;
    summary.pulled_new = pulled_new;
    summary.pulled_updated = pulled_updated;
    summary.collections_synced += collections_synced;
    summary.attachments_copied = attachments_copied;
    Ok(summary)
}
