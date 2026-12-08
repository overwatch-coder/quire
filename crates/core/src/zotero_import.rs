use crate::citekey::{extract_year, CitekeyGenerator};
use crate::files::AttachmentManager;
use crate::models::{Annotation, Attachment, Creator, ImportSummary, ItemType, NewItemInput, Note};
use crate::store::{LibraryStore, StoreError};
use chrono::Utc;
use rusqlite::{Connection, OpenFlags};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ZoteroImportError {
    #[error("Zotero database not found at {0}")]
    MissingDatabase(String),
    #[error("I/O error while reading Zotero snapshot: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite error reading Zotero database: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Store error importing into Quire: {0}")]
    Store(#[from] StoreError),
}

/// Strictly read-only importer for Zotero 10 (`userdata` v131) libraries.
/// Copies the source SQLite (+ WAL/SHM) to an isolated temporary snapshot so
/// a live Zotero database is never locked or mutated.
pub struct ZoteroImporter;

impl ZoteroImporter {
    pub fn import_from_zotero_dir(
        zotero_dir: &Path,
        store: &LibraryStore,
        attachment_manager: Option<&AttachmentManager>,
    ) -> Result<ImportSummary, ZoteroImportError> {
        let db_path = zotero_dir.join("zotero.sqlite");
        if !db_path.exists() {
            return Err(ZoteroImportError::MissingDatabase(
                db_path.to_string_lossy().to_string(),
            ));
        }

        // Copy to a temporary snapshot so ~/Zotero is never locked or modified.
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

        Self::import_from_connection(&zconn, zotero_dir, store, attachment_manager)
    }

    pub fn import_from_connection(
        zconn: &Connection,
        zotero_dir: &Path,
        store: &LibraryStore,
        attachment_manager: Option<&AttachmentManager>,
    ) -> Result<ImportSummary, ZoteroImportError> {
        let mut summary = ImportSummary::default();

        // 1. Import collections (preserving hierarchy via key lookup)
        let mut col_id_to_key: HashMap<i64, String> = HashMap::new();
        let mut raw_cols: Vec<(i64, String, Option<i64>, String)> = Vec::new();
        {
            let mut stmt = zconn.prepare(
                "SELECT collectionID, collectionName, parentCollectionID, key FROM collections ORDER BY collectionID ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?;
            for r in rows {
                let row = r?;
                col_id_to_key.insert(row.0, row.3.clone());
                raw_cols.push(row);
            }
        }
        for (_cid, name, parent_id, key) in &raw_cols {
            let parent_key = parent_id.and_then(|pid| col_id_to_key.get(&pid).cloned());
            store.upsert_collection(
                Some(key),
                name,
                parent_key.as_deref(),
                crate::models::SyncPolicy::Cloud,
                crate::models::AiPolicy::Cloud,
            )?;
            summary.collections_imported += 1;
        }

        // 2. Load top-level bibliographic items (exclude note, attachment, annotation, deleted)
        let mut zotero_item_id_to_key: HashMap<i64, String> = HashMap::new();
        let mut bib_items: Vec<(i64, String, String, String, String)> = Vec::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT i.itemID, i.key, it.typeName, i.dateAdded, i.dateModified
                FROM items i
                JOIN itemTypesCombined it ON it.itemTypeID = i.itemTypeID
                WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
                  AND it.typeName NOT IN ('note', 'attachment', 'annotation')
                ORDER BY i.itemID ASC
                "#,
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })?;
            for r in rows {
                let row = r?;
                zotero_item_id_to_key.insert(row.0, row.1.clone());
                bib_items.push(row);
            }
        }

        // Preload EAV fields, creators, tags, collection memberships
        let mut item_fields_map: HashMap<i64, BTreeMap<String, String>> = HashMap::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT id.itemID, fc.fieldName, idv.value
                FROM itemData id
                JOIN fieldsCombined fc ON fc.fieldID = id.fieldID
                JOIN itemDataValues idv ON idv.valueID = id.valueID
                "#,
            )?;
            let rows = stmt.query_map([], |r| {
                let val = r.get::<_, rusqlite::types::Value>(2)?;
                let val_str = match val {
                    rusqlite::types::Value::Text(s) => s,
                    rusqlite::types::Value::Integer(n) => n.to_string(),
                    rusqlite::types::Value::Real(f) => f.to_string(),
                    _ => String::new(),
                };
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, val_str))
            })?;
            for r in rows {
                let (iid, fname, fval) = r?;
                item_fields_map.entry(iid).or_default().insert(fname, fval);
            }
        }

        let mut item_creators_map: HashMap<i64, Vec<Creator>> = HashMap::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT ic.itemID, c.firstName, c.lastName, ct.creatorType, ic.orderIndex
                FROM itemCreators ic
                JOIN creators c ON c.creatorID = ic.creatorID
                JOIN creatorTypes ct ON ct.creatorTypeID = ic.creatorTypeID
                ORDER BY ic.itemID ASC, ic.orderIndex ASC
                "#,
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    Creator {
                        first_name: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        last_name: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        creator_type: r.get(3)?,
                        order_index: r.get::<_, i64>(4)? as usize,
                    },
                ))
            })?;
            for r in rows {
                let (iid, creator) = r?;
                item_creators_map.entry(iid).or_default().push(creator);
            }
        }

        let mut item_tags_map: HashMap<i64, Vec<String>> = HashMap::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT it.itemID, t.name
                FROM itemTags it
                JOIN tags t ON t.tagID = it.tagID
                "#,
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for r in rows {
                let (iid, tname) = r?;
                item_tags_map.entry(iid).or_default().push(tname);
            }
        }

        let mut item_cols_map: HashMap<i64, Vec<String>> = HashMap::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT ci.itemID, c.key
                FROM collectionItems ci
                JOIN collections c ON c.collectionID = ci.collectionID
                "#,
            )?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for r in rows {
                let (iid, ckey) = r?;
                item_cols_map.entry(iid).or_default().push(ckey);
            }
        }

        for (iid, key, type_name, _added, _modified) in &bib_items {
            if store.get_item(key)?.is_some() {
                summary.items_skipped += 1;
                continue;
            }
            let mut fields = item_fields_map.remove(iid).unwrap_or_default();
            let title = fields
                .remove("title")
                .unwrap_or_else(|| "Untitled Item".to_string());
            let abstract_note = fields.remove("abstractNote").unwrap_or_default();
            let publication_title = fields
                .remove("publicationTitle")
                .or_else(|| fields.remove("proceedingsTitle"))
                .or_else(|| fields.remove("bookTitle"))
                .unwrap_or_default();
            let date = fields.remove("date").unwrap_or_default();
            let year = extract_year(None, &date).parse::<i32>().ok();
            let doi = fields.remove("DOI").unwrap_or_default();
            let isbn = fields.remove("ISBN").unwrap_or_default();
            let url = fields.remove("url").unwrap_or_default();

            let creators = item_creators_map.remove(iid).unwrap_or_default();
            let tags = item_tags_map.remove(iid).unwrap_or_default();
            let collections = item_cols_map.remove(iid).unwrap_or_default();

            let input = NewItemInput {
                key: Some(key.clone()),
                item_type: ItemType::from_str_lossy(type_name),
                title,
                abstract_note,
                publication_title,
                date,
                year,
                doi,
                isbn,
                url,
                citekey: None,
                citekey_pinned: false,
                creators,
                tags,
                collections,
                fields,
            };
            store.create_item(input)?;
            summary.items_imported += 1;
        }

        // 3. Import notes (child notes attached to imported items)
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT i.itemID, i.key, n.parentItemID, COALESCE(n.title, ''), COALESCE(n.note, ''), i.dateModified
                FROM itemNotes n
                JOIN items i ON i.itemID = n.itemID
                WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
                "#,
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })?;
            for r in rows {
                let (_nid, nkey, parent_id, title, content, modified) = r?;
                let parent_key = parent_id.and_then(|pid| zotero_item_id_to_key.get(&pid).cloned());
                if let Some(pk) = parent_key {
                    store.add_note(&Note {
                        key: nkey,
                        item_key: Some(pk),
                        title,
                        content,
                        date_modified: modified,
                    })?;
                    summary.notes_imported += 1;
                }
            }
        }

        // 4. Import attachments
        let mut zotero_att_id_to_key: HashMap<i64, String> = HashMap::new();
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT i.itemID, i.key, a.parentItemID, COALESCE(a.contentType, ''), COALESCE(a.path, ''),
                       a.storageModTime, a.storageHash
                FROM itemAttachments a
                JOIN items i ON i.itemID = a.itemID
                WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
                "#,
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, Option<i64>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                ))
            })?;
            for r in rows {
                let (aid, akey, parent_id, content_type, raw_path, mtime, md5) = r?;
                let Some(parent_key) =
                    parent_id.and_then(|pid| zotero_item_id_to_key.get(&pid).cloned())
                else {
                    continue;
                };
                zotero_att_id_to_key.insert(aid, akey.clone());

                let filename = raw_path
                    .strip_prefix("storage:")
                    .unwrap_or(&raw_path)
                    .to_string();

                let mut final_path = raw_path.clone();
                let mut sha256 = None;
                let mut file_size = 0u64;

                if raw_path.starts_with("storage:") {
                    let src_file = zotero_dir.join("storage").join(&akey).join(&filename);
                    if src_file.exists() {
                        if let Some(mgr) = attachment_manager {
                            let target_name = if filename.is_empty() {
                                format!("{akey}.pdf")
                            } else {
                                filename.clone()
                            };
                            if let Ok(ingested) =
                                mgr.ingest_file(&akey, &src_file, &target_name, &content_type, &parent_key)
                            {
                                final_path = ingested.path;
                                sha256 = ingested.sha256;
                                file_size = ingested.file_size;
                                summary.files_copied += 1;
                            }
                        } else {
                            final_path = src_file.to_string_lossy().to_string();
                        }
                    }
                }

                store.add_attachment(&Attachment {
                    key: akey,
                    item_key: parent_key,
                    title: if filename.is_empty() {
                        "Attachment".to_string()
                    } else {
                        filename
                    },
                    path: final_path,
                    content_type,
                    sha256,
                    md5,
                    file_size,
                    mtime: mtime.unwrap_or(0),
                    sync_state: "imported".to_string(),
                    storage_mode: "managed".to_string(),
                })?;
                summary.attachments_imported += 1;
            }
        }

        // 5. Import PDF/EPUB annotations
        {
            let mut stmt = zconn.prepare(
                r#"
                SELECT i.key, an.parentItemID, an.type, COALESCE(an.authorName, ''),
                       COALESCE(an.text, ''), COALESCE(an.comment, ''), COALESCE(an.color, '#ffd400'),
                       COALESCE(an.pageLabel, ''), an.sortIndex, an.position
                FROM itemAnnotations an
                JOIN items i ON i.itemID = an.itemID
                WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
                "#,
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                ))
            })?;
            for r in rows {
                let (key, parent_att_id, ann_type_num, author_name, text, comment, color, page_label, sort_index, position_json) = r?;
                let Some(att_key) = zotero_att_id_to_key.get(&parent_att_id).cloned() else {
                    continue;
                };
                let annotation_type = match ann_type_num {
                    1 => "highlight",
                    2 => "note",
                    3 => "image",
                    4 => "ink",
                    5 => "underline",
                    _ => "highlight",
                }
                .to_string();

                store.add_annotation(&Annotation {
                    key,
                    attachment_key: att_key,
                    annotation_type,
                    author_name,
                    text,
                    comment,
                    color,
                    page_label,
                    sort_index,
                    position_json,
                })?;
                summary.annotations_imported += 1;
            }
        }

        let _ = CitekeyGenerator::default();
        let _ = Utc::now();
        Ok(summary)
    }
}
