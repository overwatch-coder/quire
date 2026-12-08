use crate::citekey::CitekeyGenerator;
use crate::models::*;
use crate::policy::PolicyEngine;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Item not found: {0}")]
    NotFound(String),
    #[error("Sync version conflict: expected {expected}, actual {actual}")]
    SyncConflict { expected: i64, actual: i64 },
}

pub struct LibraryStore {
    conn: Connection,
}

impl LibraryStore {
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    pub fn open_path(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        let store = Self { conn };
        store.init_schema()?;
        Ok(store)
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    fn init_schema(&self) -> Result<(), StoreError> {
        self.conn.pragma_update(None, "foreign_keys", "ON")?;
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS libraries (
                library_id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                library_type TEXT NOT NULL DEFAULT 'user',
                version INTEGER NOT NULL DEFAULT 0,
                last_sync TEXT
            );

            INSERT OR IGNORE INTO libraries (library_id, name, library_type, version)
            VALUES (1, 'My Library', 'user', 0);

            CREATE TABLE IF NOT EXISTS items (
                key TEXT PRIMARY KEY,
                library_id INTEGER NOT NULL DEFAULT 1,
                item_type TEXT NOT NULL,
                title TEXT NOT NULL,
                abstract_note TEXT NOT NULL DEFAULT '',
                publication_title TEXT NOT NULL DEFAULT '',
                date TEXT NOT NULL DEFAULT '',
                year INTEGER,
                doi TEXT NOT NULL DEFAULT '',
                isbn TEXT NOT NULL DEFAULT '',
                url TEXT NOT NULL DEFAULT '',
                citekey TEXT NOT NULL DEFAULT '',
                citekey_pinned INTEGER NOT NULL DEFAULT 0,
                fields_json TEXT NOT NULL DEFAULT '{}',
                version INTEGER NOT NULL DEFAULT 0,
                synced INTEGER NOT NULL DEFAULT 0,
                deleted INTEGER NOT NULL DEFAULT 0,
                date_added TEXT NOT NULL,
                date_modified TEXT NOT NULL,
                FOREIGN KEY (library_id) REFERENCES libraries(library_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS creators (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                first_name TEXT NOT NULL,
                last_name TEXT NOT NULL,
                UNIQUE(first_name, last_name)
            );

            CREATE TABLE IF NOT EXISTS item_creators (
                item_key TEXT NOT NULL,
                creator_id INTEGER NOT NULL,
                creator_type TEXT NOT NULL DEFAULT 'author',
                order_index INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (item_key, creator_id, creator_type, order_index),
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE,
                FOREIGN KEY (creator_id) REFERENCES creators(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS collections (
                key TEXT PRIMARY KEY,
                library_id INTEGER NOT NULL DEFAULT 1,
                name TEXT NOT NULL,
                parent_key TEXT,
                policy_sync TEXT NOT NULL DEFAULT 'cloud',
                policy_ai TEXT NOT NULL DEFAULT 'cloud',
                version INTEGER NOT NULL DEFAULT 0,
                synced INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (library_id) REFERENCES libraries(library_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS collection_items (
                collection_key TEXT NOT NULL,
                item_key TEXT NOT NULL,
                PRIMARY KEY (collection_key, item_key),
                FOREIGN KEY (collection_key) REFERENCES collections(key) ON DELETE CASCADE,
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS tags (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE
            );

            CREATE TABLE IF NOT EXISTS item_tags (
                item_key TEXT NOT NULL,
                tag_id INTEGER NOT NULL,
                PRIMARY KEY (item_key, tag_id),
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE,
                FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS notes (
                key TEXT PRIMARY KEY,
                item_key TEXT,
                title TEXT NOT NULL DEFAULT '',
                content TEXT NOT NULL DEFAULT '',
                date_modified TEXT NOT NULL,
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS attachments (
                key TEXT PRIMARY KEY,
                item_key TEXT NOT NULL,
                title TEXT NOT NULL DEFAULT '',
                path TEXT NOT NULL DEFAULT '',
                content_type TEXT NOT NULL DEFAULT '',
                sha256 TEXT,
                md5 TEXT,
                file_size INTEGER NOT NULL DEFAULT 0,
                mtime INTEGER NOT NULL DEFAULT 0,
                sync_state TEXT NOT NULL DEFAULT 'pending',
                storage_mode TEXT NOT NULL DEFAULT 'managed',
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS annotations (
                key TEXT PRIMARY KEY,
                attachment_key TEXT NOT NULL,
                annotation_type TEXT NOT NULL DEFAULT 'highlight',
                author_name TEXT NOT NULL DEFAULT '',
                text TEXT NOT NULL DEFAULT '',
                comment TEXT NOT NULL DEFAULT '',
                color TEXT NOT NULL DEFAULT '#ffd400',
                page_label TEXT NOT NULL DEFAULT '',
                sort_index TEXT NOT NULL DEFAULT '',
                position_json TEXT NOT NULL DEFAULT '{}',
                FOREIGN KEY (attachment_key) REFERENCES attachments(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS export_profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                format TEXT NOT NULL,
                field_filter_mode TEXT NOT NULL,
                field_list_json TEXT NOT NULL DEFAULT '[]',
                excluded_tags_json TEXT NOT NULL DEFAULT '[]',
                skip_items_with_excluded_tags INTEGER NOT NULL DEFAULT 1,
                include_notes INTEGER NOT NULL DEFAULT 0,
                include_annotations INTEGER NOT NULL DEFAULT 0,
                include_file_paths INTEGER NOT NULL DEFAULT 0,
                include_urls INTEGER NOT NULL DEFAULT 1,
                include_abstract INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS item_policies (
                item_key TEXT PRIMARY KEY,
                sync_policy TEXT NOT NULL DEFAULT 'cloud',
                ai_policy TEXT NOT NULL DEFAULT 'cloud',
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS sync_cache (
                library_id INTEGER NOT NULL,
                object_type TEXT NOT NULL,
                key TEXT NOT NULL,
                version INTEGER NOT NULL,
                data_json TEXT NOT NULL,
                PRIMARY KEY (library_id, object_type, key)
            );

            CREATE TABLE IF NOT EXISTS sync_delete_log (
                library_id INTEGER NOT NULL,
                object_type TEXT NOT NULL,
                key TEXT NOT NULL,
                date_deleted TEXT NOT NULL,
                PRIMARY KEY (library_id, object_type, key)
            );

            CREATE TABLE IF NOT EXISTS fulltext_docs (
                item_key TEXT PRIMARY KEY,
                text TEXT NOT NULL,
                page_count INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS embeddings (
                item_key TEXT PRIMARY KEY,
                model_id TEXT NOT NULL,
                vector_json TEXT NOT NULL,
                FOREIGN KEY (item_key) REFERENCES items(key) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS items_fts USING fts5(
                item_key UNINDEXED,
                title,
                creators,
                publication_title,
                abstract_note,
                tags,
                notes,
                fulltext,
                tokenize = 'unicode61'
            );
            "#,
        )?;

        self.seed_default_export_profiles()?;
        Ok(())
    }

    fn seed_default_export_profiles(&self) -> Result<(), StoreError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM export_profiles", [], |r| r.get(0))?;
        if count > 0 {
            return Ok(());
        }

        let defaults = vec![
            ExportProfile {
                id: "clean-bibtex".to_string(),
                name: "Clean BibTeX (Journal Submission)".to_string(),
                format: ExportFormat::Bibtex,
                field_filter_mode: FieldFilterMode::ExcludeListed,
                field_list: vec![
                    "file".to_string(),
                    "abstract".to_string(),
                    "url".to_string(),
                    "urldate".to_string(),
                ],
                excluded_tags: vec!["_private".to_string(), "private".to_string()],
                skip_items_with_excluded_tags: true,
                include_notes: false,
                include_annotations: false,
                include_file_paths: false,
                include_urls: false,
                include_abstract: false,
            },
            ExportProfile {
                id: "full-biblatex".to_string(),
                name: "Full BibLaTeX".to_string(),
                format: ExportFormat::Biblatex,
                field_filter_mode: FieldFilterMode::ExcludeListed,
                field_list: vec!["file".to_string()],
                excluded_tags: vec!["_private".to_string()],
                skip_items_with_excluded_tags: false,
                include_notes: false,
                include_annotations: false,
                include_file_paths: false,
                include_urls: true,
                include_abstract: true,
            },
            ExportProfile {
                id: "obsidian-markdown".to_string(),
                name: "Obsidian Research Note (Markdown)".to_string(),
                format: ExportFormat::ObsidianMarkdown,
                field_filter_mode: FieldFilterMode::ExcludeListed,
                field_list: vec![],
                excluded_tags: vec!["_private".to_string()],
                skip_items_with_excluded_tags: false,
                include_notes: true,
                include_annotations: true,
                include_file_paths: true,
                include_urls: true,
                include_abstract: true,
            },
            ExportProfile {
                id: "csl-json".to_string(),
                name: "CSL JSON (Standard)".to_string(),
                format: ExportFormat::CslJson,
                field_filter_mode: FieldFilterMode::ExcludeListed,
                field_list: vec!["file".to_string()],
                excluded_tags: vec!["_private".to_string()],
                skip_items_with_excluded_tags: false,
                include_notes: false,
                include_annotations: false,
                include_file_paths: false,
                include_urls: true,
                include_abstract: true,
            },
        ];

        for p in defaults {
            self.upsert_export_profile(&p)?;
        }
        Ok(())
    }

    pub fn existing_citekeys(&self) -> Result<HashSet<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT citekey FROM items WHERE deleted = 0 AND citekey != ''")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut set = HashSet::new();
        for r in rows {
            set.insert(r?);
        }
        Ok(set)
    }

    pub fn create_item(&self, input: NewItemInput) -> Result<Item, StoreError> {
        let key = input
            .key
            .clone()
            .filter(|k| !k.trim().is_empty())
            .unwrap_or_else(new_short_key);
        let now = Utc::now().to_rfc3339();
        let fields_json = serde_json::to_string(&input.fields)?;

        let existing = self.existing_citekeys()?;
        let mut temp_item = Item {
            key: key.clone(),
            library_id: 1,
            item_type: input.item_type.clone(),
            title: input.title.clone(),
            abstract_note: input.abstract_note.clone(),
            publication_title: input.publication_title.clone(),
            date: input.date.clone(),
            year: input.year,
            doi: input.doi.clone(),
            isbn: input.isbn.clone(),
            url: input.url.clone(),
            citekey: input.citekey.clone().unwrap_or_default(),
            citekey_pinned: input.citekey_pinned,
            creators: input.creators.clone(),
            tags: input.tags.clone(),
            collections: input.collections.clone(),
            notes: vec![],
            attachments: vec![],
            annotations: vec![],
            fields: input.fields.clone(),
            version: 0,
            synced: false,
            deleted: false,
            date_added: now.clone(),
            date_modified: now.clone(),
        };

        let citekey = if let Some(explicit) = input.citekey.filter(|s| !s.trim().is_empty()) {
            explicit
        } else {
            CitekeyGenerator::default().generate_for_item(&temp_item, &existing)
        };
        temp_item.citekey = citekey.clone();

        self.conn.execute(
            r#"
            INSERT INTO items (
                key, library_id, item_type, title, abstract_note, publication_title,
                date, year, doi, isbn, url, citekey, citekey_pinned, fields_json,
                version, synced, deleted, date_added, date_modified
            ) VALUES (?1, 1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 0, 0, 0, ?14, ?15)
            "#,
            params![
                key,
                input.item_type.as_str(),
                input.title,
                input.abstract_note,
                input.publication_title,
                input.date,
                input.year,
                input.doi,
                input.isbn,
                input.url,
                citekey,
                i32::from(input.citekey_pinned),
                fields_json,
                now,
                now,
            ],
        )?;

        self.replace_creators(&key, &input.creators)?;
        self.replace_tags(&key, &input.tags)?;
        self.replace_item_collections(&key, &input.collections)?;
        self.rebuild_item_fts(&key)?;

        self.get_item(&key)?
            .ok_or_else(|| StoreError::NotFound(key))
    }

    pub fn update_item(&self, key: &str, input: NewItemInput) -> Result<Item, StoreError> {
        let existing_item = self
            .get_item(key)?
            .ok_or_else(|| StoreError::NotFound(key.to_string()))?;

        let now = Utc::now().to_rfc3339();
        let fields_json = serde_json::to_string(&input.fields)?;

        let citekey = if existing_item.citekey_pinned && !input.citekey_pinned {
            input.citekey.unwrap_or(existing_item.citekey)
        } else if existing_item.citekey_pinned {
            existing_item.citekey
        } else if let Some(explicit) = input.citekey.filter(|s| !s.trim().is_empty()) {
            explicit
        } else {
            let mut existing_keys = self.existing_citekeys()?;
            existing_keys.remove(&existing_item.citekey);
            let probe = Item {
                citekey: String::new(),
                citekey_pinned: input.citekey_pinned,
                creators: input.creators.clone(),
                year: input.year,
                date: input.date.clone(),
                title: input.title.clone(),
                ..existing_item
            };
            CitekeyGenerator::default().generate_for_item(&probe, &existing_keys)
        };

        self.conn.execute(
            r#"
            UPDATE items SET
                item_type = ?2,
                title = ?3,
                abstract_note = ?4,
                publication_title = ?5,
                date = ?6,
                year = ?7,
                doi = ?8,
                isbn = ?9,
                url = ?10,
                citekey = ?11,
                citekey_pinned = ?12,
                fields_json = ?13,
                synced = 0,
                date_modified = ?14
            WHERE key = ?1
            "#,
            params![
                key,
                input.item_type.as_str(),
                input.title,
                input.abstract_note,
                input.publication_title,
                input.date,
                input.year,
                input.doi,
                input.isbn,
                input.url,
                citekey,
                i32::from(input.citekey_pinned),
                fields_json,
                now,
            ],
        )?;

        self.replace_creators(key, &input.creators)?;
        self.replace_tags(key, &input.tags)?;
        self.replace_item_collections(key, &input.collections)?;
        self.rebuild_item_fts(key)?;

        self.get_item(key)?
            .ok_or_else(|| StoreError::NotFound(key.to_string()))
    }

    pub fn delete_item(&self, key: &str) -> Result<(), StoreError> {
        let now = Utc::now().to_rfc3339();
        let updated = self.conn.execute(
            "UPDATE items SET deleted = 1, synced = 0, date_modified = ?2 WHERE key = ?1",
            params![key, now],
        )?;
        if updated == 0 {
            return Err(StoreError::NotFound(key.to_string()));
        }
        self.conn.execute(
            "INSERT OR REPLACE INTO sync_delete_log (library_id, object_type, key, date_deleted) VALUES (1, 'item', ?1, ?2)",
            params![key, now],
        )?;
        self.conn
            .execute("DELETE FROM items_fts WHERE item_key = ?1", params![key])?;
        Ok(())
    }

    pub fn list_deleted_item_keys(&self) -> Result<Vec<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT key FROM items WHERE deleted = 1 ORDER BY date_modified DESC")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Atomically merges `duplicate_keys` into `master_key`, combining notes, unique attachments,
    /// annotations, fulltext, collections, tags, and soft-deleting redundant copies.
    pub fn merge_duplicate_group(
        &self,
        master_key: &str,
        duplicate_keys: &[String],
        mut merged_input: NewItemInput,
    ) -> Result<Item, StoreError> {
        let Some(master) = self.get_item(master_key)? else {
            return Err(StoreError::NotFound(master_key.to_string()));
        };
        if master.deleted {
            return Err(StoreError::NotFound(master_key.to_string()));
        }

        merged_input.key = Some(master_key.to_string());
        self.update_item(master_key, merged_input)?;

        // Track existing attachments on master to avoid duplicate attachment entries
        let mut seen_attachments: Vec<(String, Option<String>, String, u64)> = master
            .attachments
            .iter()
            .map(|a| (a.key.clone(), a.sha256.clone(), a.title.clone(), a.file_size))
            .collect();

        let mut best_fulltext: Option<(String, i64)> = self
            .conn
            .query_row(
                "SELECT text, page_count FROM fulltext_docs WHERE item_key = ?1",
                params![master_key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        for dup_key in duplicate_keys {
            if dup_key == master_key {
                continue;
            }
            let Some(dup) = self.get_item(dup_key)? else {
                continue;
            };
            if dup.deleted {
                continue;
            }

            // Re-parent notes
            self.conn.execute(
                "UPDATE notes SET item_key = ?1 WHERE item_key = ?2",
                params![master_key, dup_key],
            )?;

            // Re-parent attachments and deduplicate identical files
            for att in &dup.attachments {
                let matching_master_att = seen_attachments.iter().find(|(_, m_sha, m_title, m_size)| {
                    if let (Some(s1), Some(s2)) = (att.sha256.as_deref(), m_sha.as_deref()) {
                        if !s1.trim().is_empty() && s1 == s2 {
                            return true;
                        }
                    }
                    !att.title.trim().is_empty()
                        && att.title == *m_title
                        && att.file_size == *m_size
                });

                if let Some((target_att_key, _, _, _)) = matching_master_att {
                    let target_key = target_att_key.clone();
                    self.conn.execute(
                        "UPDATE annotations SET attachment_key = ?1 WHERE attachment_key = ?2",
                        params![target_key, att.key],
                    )?;
                    self.conn.execute(
                        "DELETE FROM attachments WHERE key = ?1",
                        params![att.key],
                    )?;
                } else {
                    self.conn.execute(
                        "UPDATE attachments SET item_key = ?1, sync_state = 'pending' WHERE key = ?2",
                        params![master_key, att.key],
                    )?;
                    seen_attachments.push((
                        att.key.clone(),
                        att.sha256.clone(),
                        att.title.clone(),
                        att.file_size,
                    ));
                }
            }

            // Preserve longest fulltext document if richer
            if let Some((dup_ft, dup_pages)) = self
                .conn
                .query_row(
                    "SELECT text, page_count FROM fulltext_docs WHERE item_key = ?1",
                    params![dup_key],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)),
                )
                .optional()?
            {
                let should_take = best_fulltext
                    .as_ref()
                    .map(|(cur, _)| dup_ft.len() > cur.len())
                    .unwrap_or(true);
                if should_take {
                    best_fulltext = Some((dup_ft, dup_pages));
                }
            }

            self.delete_item(dup_key)?;
        }

        if let Some((ft_text, ft_pages)) = best_fulltext {
            self.conn.execute(
                "INSERT OR REPLACE INTO fulltext_docs (item_key, text, page_count) VALUES (?1, ?2, ?3)",
                params![master_key, ft_text, ft_pages],
            )?;
        }

        self.rebuild_item_fts(master_key)?;
        self.get_item(master_key)?
            .ok_or_else(|| StoreError::NotFound(master_key.to_string()))
    }

    fn replace_creators(&self, item_key: &str, creators: &[Creator]) -> Result<(), StoreError> {
        self.conn
            .execute("DELETE FROM item_creators WHERE item_key = ?1", params![item_key])?;
        for (idx, c) in creators.iter().enumerate() {
            self.conn.execute(
                "INSERT OR IGNORE INTO creators (first_name, last_name) VALUES (?1, ?2)",
                params![c.first_name.trim(), c.last_name.trim()],
            )?;
            let creator_id: i64 = self.conn.query_row(
                "SELECT id FROM creators WHERE first_name = ?1 AND last_name = ?2",
                params![c.first_name.trim(), c.last_name.trim()],
                |r| r.get(0),
            )?;
            self.conn.execute(
                "INSERT OR IGNORE INTO item_creators (item_key, creator_id, creator_type, order_index) VALUES (?1, ?2, ?3, ?4)",
                params![item_key, creator_id, c.creator_type, idx as i64],
            )?;
        }
        Ok(())
    }

    fn replace_tags(&self, item_key: &str, tags: &[String]) -> Result<(), StoreError> {
        self.conn
            .execute("DELETE FROM item_tags WHERE item_key = ?1", params![item_key])?;
        for tag in tags {
            let clean = tag.trim();
            if clean.is_empty() {
                continue;
            }
            self.conn
                .execute("INSERT OR IGNORE INTO tags (name) VALUES (?1)", params![clean])?;
            let tag_id: i64 = self.conn.query_row(
                "SELECT id FROM tags WHERE name = ?1",
                params![clean],
                |r| r.get(0),
            )?;
            self.conn.execute(
                "INSERT OR IGNORE INTO item_tags (item_key, tag_id) VALUES (?1, ?2)",
                params![item_key, tag_id],
            )?;
        }
        Ok(())
    }

    fn replace_item_collections(
        &self,
        item_key: &str,
        collections: &[String],
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM collection_items WHERE item_key = ?1",
            params![item_key],
        )?;
        for col_key in collections {
            let exists: bool = self
                .conn
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM collections WHERE key = ?1)",
                    params![col_key],
                    |r| r.get(0),
                )?;
            if exists {
                self.conn.execute(
                    "INSERT OR IGNORE INTO collection_items (collection_key, item_key) VALUES (?1, ?2)",
                    params![col_key, item_key],
                )?;
            }
        }
        Ok(())
    }

    pub fn upsert_collection(
        &self,
        key: Option<&str>,
        name: &str,
        parent_key: Option<&str>,
        policy_sync: SyncPolicy,
        policy_ai: AiPolicy,
    ) -> Result<Collection, StoreError> {
        let col_key = key
            .filter(|k| !k.trim().is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(new_short_key);

        self.conn.execute(
            r#"
            INSERT INTO collections (key, library_id, name, parent_key, policy_sync, policy_ai, version, synced)
            VALUES (?1, 1, ?2, ?3, ?4, ?5, 0, 0)
            ON CONFLICT(key) DO UPDATE SET
                name = excluded.name,
                parent_key = excluded.parent_key,
                policy_sync = excluded.policy_sync,
                policy_ai = excluded.policy_ai,
                synced = 0
            "#,
            params![
                col_key,
                name,
                parent_key,
                policy_sync.as_str(),
                policy_ai.as_str(),
            ],
        )?;

        self.get_collection(&col_key)?
            .ok_or_else(|| StoreError::NotFound(col_key))
    }

    pub fn get_collection(&self, key: &str) -> Result<Option<Collection>, StoreError> {
        self.conn
            .query_row(
                "SELECT key, library_id, name, parent_key, policy_sync, policy_ai, version FROM collections WHERE key = ?1",
                params![key],
                |r| {
                    Ok(Collection {
                        key: r.get(0)?,
                        library_id: r.get(1)?,
                        name: r.get(2)?,
                        parent_key: r.get(3)?,
                        policy_sync: SyncPolicy::from_str_lossy(&r.get::<_, String>(4)?),
                        policy_ai: AiPolicy::from_str_lossy(&r.get::<_, String>(5)?),
                        version: r.get(6)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn list_collections(&self) -> Result<Vec<Collection>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT key, library_id, name, parent_key, policy_sync, policy_ai, version FROM collections ORDER BY name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Collection {
                key: r.get(0)?,
                library_id: r.get(1)?,
                name: r.get(2)?,
                parent_key: r.get(3)?,
                policy_sync: SyncPolicy::from_str_lossy(&r.get::<_, String>(4)?),
                policy_ai: AiPolicy::from_str_lossy(&r.get::<_, String>(5)?),
                version: r.get(6)?,
            })
        })?;
        let mut cols = Vec::new();
        for r in rows {
            cols.push(r?);
        }
        Ok(cols)
    }

    pub fn add_item_to_collection(&self, collection_key: &str, item_key: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR IGNORE INTO collection_items (collection_key, item_key) VALUES (?1, ?2)",
            params![collection_key, item_key],
        )?;
        Ok(())
    }

    pub fn add_note(&self, note: &Note) -> Result<(), StoreError> {
        self.conn.execute(
            r#"
            INSERT OR REPLACE INTO notes (key, item_key, title, content, date_modified)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#,
            params![
                note.key,
                note.item_key,
                note.title,
                note.content,
                note.date_modified
            ],
        )?;
        if let Some(ik) = &note.item_key {
            self.rebuild_item_fts(ik)?;
        }
        Ok(())
    }

    pub fn add_attachment(&self, att: &Attachment) -> Result<(), StoreError> {
        self.conn.execute(
            r#"
            INSERT OR REPLACE INTO attachments (
                key, item_key, title, path, content_type, sha256, md5, file_size, mtime, sync_state, storage_mode
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            "#,
            params![
                att.key,
                att.item_key,
                att.title,
                att.path,
                att.content_type,
                att.sha256,
                att.md5,
                att.file_size as i64,
                att.mtime,
                att.sync_state,
                att.storage_mode
            ],
        )?;
        Ok(())
    }

    pub fn get_attachment(&self, key: &str) -> Result<Option<Attachment>, StoreError> {
        self.conn
            .query_row(
                r#"
                SELECT key, item_key, title, path, content_type, sha256, md5, file_size, mtime, sync_state, storage_mode
                FROM attachments WHERE key = ?1
                "#,
                params![key],
                |r| {
                    Ok(Attachment {
                        key: r.get(0)?,
                        item_key: r.get(1)?,
                        title: r.get(2)?,
                        path: r.get(3)?,
                        content_type: r.get(4)?,
                        sha256: r.get(5)?,
                        md5: r.get(6)?,
                        file_size: r.get::<_, i64>(7)? as u64,
                        mtime: r.get(8)?,
                        sync_state: r.get(9)?,
                        storage_mode: r.get(10)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn add_annotation(&self, ann: &Annotation) -> Result<(), StoreError> {
        self.conn.execute(
            r#"
            INSERT OR REPLACE INTO annotations (
                key, attachment_key, annotation_type, author_name, text, comment, color, page_label, sort_index, position_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            "#,
            params![
                ann.key,
                ann.attachment_key,
                ann.annotation_type,
                ann.author_name,
                ann.text,
                ann.comment,
                ann.color,
                ann.page_label,
                ann.sort_index,
                ann.position_json
            ],
        )?;
        Ok(())
    }

    pub fn delete_annotation(&self, key: &str) -> Result<bool, StoreError> {
        let changed = self
            .conn
            .execute("DELETE FROM annotations WHERE key = ?1", params![key])?;
        Ok(changed > 0)
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO app_settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    /// Reads the single global Privacy & AI Access setting (defaults to Cloud Sync + Cloud AI).
    pub fn get_global_policy(&self) -> Result<PolicyScope, StoreError> {
        let sync = self
            .get_setting("global_sync_policy")?
            .map(|s| SyncPolicy::from_str_lossy(&s))
            .unwrap_or(SyncPolicy::Cloud);
        let ai = self
            .get_setting("global_ai_policy")?
            .map(|s| AiPolicy::from_str_lossy(&s))
            .unwrap_or(AiPolicy::Cloud);
        Ok(PolicyScope {
            sync_policy: sync,
            ai_policy: ai,
        })
    }

    /// Saves the single global Privacy & AI Access setting and applies it uniformly across all collections/items.
    pub fn set_global_policy(&self, scope: PolicyScope) -> Result<(), StoreError> {
        self.set_setting("global_sync_policy", scope.sync_policy.as_str())?;
        self.set_setting("global_ai_policy", scope.ai_policy.as_str())?;
        self.conn.execute(
            "UPDATE collections SET policy_sync = ?1, policy_ai = ?2",
            params![scope.sync_policy.as_str(), scope.ai_policy.as_str()],
        )?;
        self.conn.execute("DELETE FROM item_policies", [])?;
        Ok(())
    }

    pub fn set_fulltext(&self, item_key: &str, text: &str, page_count: i64) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO fulltext_docs (item_key, text, page_count) VALUES (?1, ?2, ?3)",
            params![item_key, text, page_count],
        )?;
        self.rebuild_item_fts(item_key)?;
        Ok(())
    }

    pub fn set_embedding(
        &self,
        item_key: &str,
        model_id: &str,
        vector: &[f32],
    ) -> Result<(), StoreError> {
        let json = serde_json::to_string(vector)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO embeddings (item_key, model_id, vector_json) VALUES (?1, ?2, ?3)",
            params![item_key, model_id, json],
        )?;
        Ok(())
    }

    pub fn set_item_policy(&self, item_key: &str, scope: PolicyScope) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO item_policies (item_key, sync_policy, ai_policy) VALUES (?1, ?2, ?3)",
            params![item_key, scope.sync_policy.as_str(), scope.ai_policy.as_str()],
        )?;
        Ok(())
    }

    pub fn resolve_item_policy(&self, item_key: &str) -> Result<PolicyScope, StoreError> {
        let item_override = self
            .conn
            .query_row(
                "SELECT sync_policy, ai_policy FROM item_policies WHERE item_key = ?1",
                params![item_key],
                |r| {
                    Ok(PolicyScope {
                        sync_policy: SyncPolicy::from_str_lossy(&r.get::<_, String>(0)?),
                        ai_policy: AiPolicy::from_str_lossy(&r.get::<_, String>(1)?),
                    })
                },
            )
            .optional()?;

        let mut stmt = self.conn.prepare(
            r#"
            SELECT c.key, c.library_id, c.name, c.parent_key, c.policy_sync, c.policy_ai, c.version
            FROM collections c
            JOIN collection_items ci ON ci.collection_key = c.key
            WHERE ci.item_key = ?1
            "#,
        )?;
        let cols: Vec<Collection> = stmt
            .query_map(params![item_key], |r| {
                Ok(Collection {
                    key: r.get(0)?,
                    library_id: r.get(1)?,
                    name: r.get(2)?,
                    parent_key: r.get(3)?,
                    policy_sync: SyncPolicy::from_str_lossy(&r.get::<_, String>(4)?),
                    policy_ai: AiPolicy::from_str_lossy(&r.get::<_, String>(5)?),
                    version: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let resolved = PolicyEngine::resolve(item_override, &cols);
        let global = self.get_global_policy()?;
        let sync_policy = if global.sync_policy == SyncPolicy::LocalOnly
            || resolved.sync_policy == SyncPolicy::LocalOnly
        {
            SyncPolicy::LocalOnly
        } else {
            SyncPolicy::Cloud
        };
        let ai_policy = match (global.ai_policy, resolved.ai_policy) {
            (AiPolicy::Disabled, _) | (_, AiPolicy::Disabled) => AiPolicy::Disabled,
            (AiPolicy::LocalOllama, _) | (_, AiPolicy::LocalOllama) => AiPolicy::LocalOllama,
            _ => AiPolicy::Cloud,
        };
        Ok(PolicyScope {
            sync_policy,
            ai_policy,
        })
    }

    pub fn get_item(&self, key: &str) -> Result<Option<Item>, StoreError> {
        let row = self
            .conn
            .query_row(
                r#"
                SELECT key, library_id, item_type, title, abstract_note, publication_title,
                       date, year, doi, isbn, url, citekey, citekey_pinned, fields_json,
                       version, synced, deleted, date_added, date_modified
                FROM items WHERE key = ?1
                "#,
                params![key],
                |r| {
                    let fields_str: String = r.get(13)?;
                    let fields: BTreeMap<String, String> =
                        serde_json::from_str(&fields_str).unwrap_or_default();
                    Ok(Item {
                        key: r.get(0)?,
                        library_id: r.get(1)?,
                        item_type: ItemType::from_str_lossy(&r.get::<_, String>(2)?),
                        title: r.get(3)?,
                        abstract_note: r.get(4)?,
                        publication_title: r.get(5)?,
                        date: r.get(6)?,
                        year: r.get(7)?,
                        doi: r.get(8)?,
                        isbn: r.get(9)?,
                        url: r.get(10)?,
                        citekey: r.get(11)?,
                        citekey_pinned: r.get::<_, i32>(12)? != 0,
                        creators: vec![],
                        tags: vec![],
                        collections: vec![],
                        notes: vec![],
                        attachments: vec![],
                        annotations: vec![],
                        fields,
                        version: r.get(14)?,
                        synced: r.get::<_, i32>(15)? != 0,
                        deleted: r.get::<_, i32>(16)? != 0,
                        date_added: r.get(17)?,
                        date_modified: r.get(18)?,
                    })
                },
            )
            .optional()?;

        let Some(mut item) = row else {
            return Ok(None);
        };
        self.hydrate_item(&mut item)?;
        Ok(Some(item))
    }

    fn hydrate_item(&self, item: &mut Item) -> Result<(), StoreError> {
        let mut c_stmt = self.conn.prepare(
            r#"
            SELECT c.first_name, c.last_name, ic.creator_type, ic.order_index
            FROM item_creators ic
            JOIN creators c ON c.id = ic.creator_id
            WHERE ic.item_key = ?1
            ORDER BY ic.order_index ASC
            "#,
        )?;
        item.creators = c_stmt
            .query_map(params![item.key], |r| {
                Ok(Creator {
                    first_name: r.get(0)?,
                    last_name: r.get(1)?,
                    creator_type: r.get(2)?,
                    order_index: r.get::<_, i64>(3)? as usize,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut t_stmt = self.conn.prepare(
            r#"
            SELECT t.name FROM item_tags it
            JOIN tags t ON t.id = it.tag_id
            WHERE it.item_key = ?1
            ORDER BY t.name COLLATE NOCASE
            "#,
        )?;
        item.tags = t_stmt
            .query_map(params![item.key], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut col_stmt = self.conn.prepare(
            "SELECT collection_key FROM collection_items WHERE item_key = ?1 ORDER BY collection_key",
        )?;
        item.collections = col_stmt
            .query_map(params![item.key], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        let mut n_stmt = self.conn.prepare(
            "SELECT key, item_key, title, content, date_modified FROM notes WHERE item_key = ?1 ORDER BY date_modified DESC",
        )?;
        item.notes = n_stmt
            .query_map(params![item.key], |r| {
                Ok(Note {
                    key: r.get(0)?,
                    item_key: r.get(1)?,
                    title: r.get(2)?,
                    content: r.get(3)?,
                    date_modified: r.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut a_stmt = self.conn.prepare(
            r#"
            SELECT key, item_key, title, path, content_type, sha256, md5, file_size, mtime, sync_state, storage_mode
            FROM attachments WHERE item_key = ?1 ORDER BY title COLLATE NOCASE
            "#,
        )?;
        item.attachments = a_stmt
            .query_map(params![item.key], |r| {
                Ok(Attachment {
                    key: r.get(0)?,
                    item_key: r.get(1)?,
                    title: r.get(2)?,
                    path: r.get(3)?,
                    content_type: r.get(4)?,
                    sha256: r.get(5)?,
                    md5: r.get(6)?,
                    file_size: r.get::<_, i64>(7)? as u64,
                    mtime: r.get(8)?,
                    sync_state: r.get(9)?,
                    storage_mode: r.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        if !item.attachments.is_empty() {
            let mut ann_stmt = self.conn.prepare(
                r#"
                SELECT an.key, an.attachment_key, an.annotation_type, an.author_name,
                       an.text, an.comment, an.color, an.page_label, an.sort_index, an.position_json
                FROM annotations an
                JOIN attachments att ON att.key = an.attachment_key
                WHERE att.item_key = ?1
                ORDER BY an.sort_index ASC
                "#,
            )?;
            item.annotations = ann_stmt
                .query_map(params![item.key], |r| {
                    Ok(Annotation {
                        key: r.get(0)?,
                        attachment_key: r.get(1)?,
                        annotation_type: r.get(2)?,
                        author_name: r.get(3)?,
                        text: r.get(4)?,
                        comment: r.get(5)?,
                        color: r.get(6)?,
                        page_label: r.get(7)?,
                        sort_index: r.get(8)?,
                        position_json: r.get(9)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
        }

        Ok(())
    }

    pub fn count_items(&self) -> Result<usize, StoreError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM items WHERE deleted = 0",
            [],
            |r| r.get(0),
        )?;
        Ok(count.max(0) as usize)
    }

    pub fn count_collections(&self) -> Result<usize, StoreError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM collections",
            [],
            |r| r.get(0),
        )?;
        Ok(count.max(0) as usize)
    }

    pub fn list_items(&self) -> Result<Vec<Item>, StoreError> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT key, library_id, item_type, title, abstract_note, publication_title,
                   date, year, doi, isbn, url, citekey, citekey_pinned, fields_json,
                   version, synced, deleted, date_added, date_modified
            FROM items
            WHERE deleted = 0
            ORDER BY date_modified DESC, title COLLATE NOCASE
            "#,
        )?;
        let mut items: Vec<Item> = stmt
            .query_map([], |r| {
                let fields_str: String = r.get(13)?;
                let fields: BTreeMap<String, String> =
                    serde_json::from_str(&fields_str).unwrap_or_default();
                Ok(Item {
                    key: r.get(0)?,
                    library_id: r.get(1)?,
                    item_type: ItemType::from_str_lossy(&r.get::<_, String>(2)?),
                    title: r.get(3)?,
                    abstract_note: r.get(4)?,
                    publication_title: r.get(5)?,
                    date: r.get(6)?,
                    year: r.get(7)?,
                    doi: r.get(8)?,
                    isbn: r.get(9)?,
                    url: r.get(10)?,
                    citekey: r.get(11)?,
                    citekey_pinned: r.get::<_, i32>(12)? != 0,
                    creators: vec![],
                    tags: vec![],
                    collections: vec![],
                    notes: vec![],
                    attachments: vec![],
                    annotations: vec![],
                    fields,
                    version: r.get(14)?,
                    synced: r.get::<_, i32>(15)? != 0,
                    deleted: r.get::<_, i32>(16)? != 0,
                    date_added: r.get(17)?,
                    date_modified: r.get(18)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        if items.is_empty() {
            return Ok(items);
        }

        let mut index_by_key: HashMap<String, usize> = HashMap::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            index_by_key.insert(item.key.clone(), idx);
        }

        // Bulk load creators
        {
            let mut c_stmt = self.conn.prepare(
                r#"
                SELECT ic.item_key, c.first_name, c.last_name, ic.creator_type, ic.order_index
                FROM item_creators ic
                JOIN creators c ON c.id = ic.creator_id
                JOIN items i ON i.key = ic.item_key
                WHERE i.deleted = 0
                ORDER BY ic.item_key, ic.order_index ASC
                "#,
            )?;
            let mut rows = c_stmt.query([])?;
            while let Some(r) = rows.next()? {
                let item_key: String = r.get(0)?;
                if let Some(&idx) = index_by_key.get(&item_key) {
                    items[idx].creators.push(Creator {
                        first_name: r.get(1)?,
                        last_name: r.get(2)?,
                        creator_type: r.get(3)?,
                        order_index: r.get::<_, i64>(4)? as usize,
                    });
                }
            }
        }

        // Bulk load tags
        {
            let mut t_stmt = self.conn.prepare(
                r#"
                SELECT it.item_key, t.name
                FROM item_tags it
                JOIN tags t ON t.id = it.tag_id
                JOIN items i ON i.key = it.item_key
                WHERE i.deleted = 0
                ORDER BY it.item_key, t.name COLLATE NOCASE
                "#,
            )?;
            let mut rows = t_stmt.query([])?;
            while let Some(r) = rows.next()? {
                let item_key: String = r.get(0)?;
                if let Some(&idx) = index_by_key.get(&item_key) {
                    items[idx].tags.push(r.get(1)?);
                }
            }
        }

        // Bulk load collections
        {
            let mut col_stmt = self.conn.prepare(
                r#"
                SELECT ci.item_key, ci.collection_key
                FROM collection_items ci
                JOIN items i ON i.key = ci.item_key
                WHERE i.deleted = 0
                ORDER BY ci.item_key, ci.collection_key
                "#,
            )?;
            let mut rows = col_stmt.query([])?;
            while let Some(r) = rows.next()? {
                let item_key: String = r.get(0)?;
                if let Some(&idx) = index_by_key.get(&item_key) {
                    items[idx].collections.push(r.get(1)?);
                }
            }
        }

        // Bulk load notes
        {
            let mut n_stmt = self.conn.prepare(
                r#"
                SELECT n.key, n.item_key, n.title, n.content, n.date_modified
                FROM notes n
                JOIN items i ON i.key = n.item_key
                WHERE i.deleted = 0
                ORDER BY n.date_modified DESC
                "#,
            )?;
            let mut rows = n_stmt.query([])?;
            while let Some(r) = rows.next()? {
                let item_key: String = r.get(1)?;
                if let Some(&idx) = index_by_key.get(&item_key) {
                    items[idx].notes.push(Note {
                        key: r.get(0)?,
                        item_key: Some(item_key),
                        title: r.get(2)?,
                        content: r.get(3)?,
                        date_modified: r.get(4)?,
                    });
                }
            }
        }

        // Bulk load attachments
        {
            let mut a_stmt = self.conn.prepare(
                r#"
                SELECT a.key, a.item_key, a.title, a.path, a.content_type, a.sha256, a.md5,
                       a.file_size, a.mtime, a.sync_state, a.storage_mode
                FROM attachments a
                JOIN items i ON i.key = a.item_key
                WHERE i.deleted = 0
                ORDER BY a.title COLLATE NOCASE
                "#,
            )?;
            let mut rows = a_stmt.query([])?;
            while let Some(r) = rows.next()? {
                let item_key: String = r.get(1)?;
                if let Some(&idx) = index_by_key.get(&item_key) {
                    items[idx].attachments.push(Attachment {
                        key: r.get(0)?,
                        item_key,
                        title: r.get(2)?,
                        path: r.get(3)?,
                        content_type: r.get(4)?,
                        sha256: r.get(5)?,
                        md5: r.get(6)?,
                        file_size: r.get::<_, i64>(7)? as u64,
                        mtime: r.get(8)?,
                        sync_state: r.get(9)?,
                        storage_mode: r.get(10)?,
                    });
                }
            }
        }

        // Bulk load annotations
        {
            let mut ann_stmt = self.conn.prepare(
                r#"
                SELECT att.item_key, an.key, an.attachment_key, an.annotation_type, an.author_name,
                       an.text, an.comment, an.color, an.page_label, an.sort_index, an.position_json
                FROM annotations an
                JOIN attachments att ON att.key = an.attachment_key
                JOIN items i ON i.key = att.item_key
                WHERE i.deleted = 0
                ORDER BY an.sort_index ASC
                "#,
            )?;
            let mut rows = ann_stmt.query([])?;
            while let Some(r) = rows.next()? {
                let item_key: String = r.get(0)?;
                if let Some(&idx) = index_by_key.get(&item_key) {
                    items[idx].annotations.push(Annotation {
                        key: r.get(1)?,
                        attachment_key: r.get(2)?,
                        annotation_type: r.get(3)?,
                        author_name: r.get(4)?,
                        text: r.get(5)?,
                        comment: r.get(6)?,
                        color: r.get(7)?,
                        page_label: r.get(8)?,
                        sort_index: r.get(9)?,
                        position_json: r.get(10)?,
                    });
                }
            }
        }

        Ok(items)
    }

    pub fn list_tags(&self) -> Result<Vec<String>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT name FROM tags ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn rebuild_item_fts(&self, item_key: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM items_fts WHERE item_key = ?1",
            params![item_key],
        )?;
        let Some(item) = self.get_item(item_key)? else {
            return Ok(());
        };
        if item.deleted {
            return Ok(());
        }
        let creators_text = item
            .creators
            .iter()
            .map(|c| format!("{} {}", c.first_name, c.last_name))
            .collect::<Vec<_>>()
            .join(" ");
        let tags_text = item.tags.join(" ");
        let notes_text = item
            .notes
            .iter()
            .map(|n| format!("{} {}", n.title, n.content))
            .collect::<Vec<_>>()
            .join(" ");
        let fulltext: String = self
            .conn
            .query_row(
                "SELECT text FROM fulltext_docs WHERE item_key = ?1",
                params![item_key],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or_default();

        self.conn.execute(
            r#"
            INSERT INTO items_fts (
                item_key, title, creators, publication_title, abstract_note, tags, notes, fulltext
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
            params![
                item.key,
                item.title,
                creators_text,
                item.publication_title,
                item.abstract_note,
                tags_text,
                notes_text,
                fulltext
            ],
        )?;
        Ok(())
    }

    pub fn search(&self, query: &SearchQuery) -> Result<Vec<SearchHit>, StoreError> {
        let limit = if query.limit == 0 { 50 } else { query.limit };
        let mut keyword_scores: HashMap<String, f64> = HashMap::new();

        let trimmed = query.text.trim();
        if !trimmed.is_empty() {
            let fts_query = build_fts_query(trimmed);
            if !fts_query.is_empty() {
                let mut stmt = self.conn.prepare(
                    "SELECT item_key, bm25(items_fts) FROM items_fts WHERE items_fts MATCH ?1 ORDER BY bm25(items_fts) ASC LIMIT ?2",
                )?;
                let rows = stmt.query_map(params![fts_query, (limit * 3) as i64], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))
                })?;
                for r in rows {
                    let (key, bm25_val) = r?;
                    // bm25 is more negative for better matches in SQLite FTS5
                    let normalized = 1.0 / (1.0 + (-bm25_val).max(0.0).recip_or_zero());
                    keyword_scores.insert(key, normalized);
                }
            }
        }

        let mut semantic_scores: HashMap<String, f64> = HashMap::new();
        if let Some(q_vec) = &query.query_embedding {
            if !q_vec.is_empty() {
                let mut stmt = self
                    .conn
                    .prepare("SELECT item_key, vector_json FROM embeddings")?;
                let rows = stmt.query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })?;
                for r in rows {
                    let (key, vec_json) = r?;
                    if let Ok(doc_vec) = serde_json::from_str::<Vec<f32>>(&vec_json) {
                        let sim = cosine_similarity(q_vec, &doc_vec).max(0.0);
                        if sim > 0.0 {
                            semantic_scores.insert(key, sim);
                        }
                    }
                }
            }
        }

        let candidate_keys: HashSet<String> = if trimmed.is_empty() && query.query_embedding.is_none()
        {
            self.list_items()?.into_iter().map(|i| i.key).collect()
        } else {
            keyword_scores
                .keys()
                .chain(semantic_scores.keys())
                .cloned()
                .collect()
        };

        let mut hits = Vec::new();
        for key in candidate_keys {
            let Some(item) = self.get_item(&key)? else {
                continue;
            };
            if item.deleted {
                continue;
            }
            if let Some(col_filter) = &query.collection_key {
                if !item.collections.contains(col_filter) {
                    continue;
                }
            }
            if let Some(tag_filter) = &query.tag {
                if !item
                    .tags
                    .iter()
                    .any(|t| t.eq_ignore_ascii_case(tag_filter))
                {
                    continue;
                }
            }
            let kw = keyword_scores.get(&key).copied().unwrap_or(0.0);
            let sem = semantic_scores.get(&key).copied().unwrap_or(0.0);
            let combined = if query.query_embedding.is_some() && !trimmed.is_empty() {
                0.55 * kw + 0.45 * sem
            } else if query.query_embedding.is_some() {
                sem
            } else if !trimmed.is_empty() {
                kw
            } else {
                1.0
            };

            hits.push(SearchHit {
                item,
                keyword_score: kw,
                semantic_score: sem,
                combined_score: combined,
            });
        }

        hits.sort_by(|a, b| {
            b.combined_score
                .partial_cmp(&a.combined_score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.item.title.cmp(&b.item.title))
        });
        hits.truncate(limit);
        Ok(hits)
    }

    pub fn list_export_profiles(&self) -> Result<Vec<ExportProfile>, StoreError> {
        let mut stmt = self.conn.prepare(
            r#"
            SELECT id, name, format, field_filter_mode, field_list_json, excluded_tags_json,
                   skip_items_with_excluded_tags, include_notes, include_annotations,
                   include_file_paths, include_urls, include_abstract
            FROM export_profiles ORDER BY name COLLATE NOCASE
            "#,
        )?;
        let rows = stmt.query_map([], |r| {
            let fl_str: String = r.get(4)?;
            let et_str: String = r.get(5)?;
            Ok(ExportProfile {
                id: r.get(0)?,
                name: r.get(1)?,
                format: ExportFormat::from_str_lossy(&r.get::<_, String>(2)?),
                field_filter_mode: FieldFilterMode::from_str_lossy(&r.get::<_, String>(3)?),
                field_list: serde_json::from_str(&fl_str).unwrap_or_default(),
                excluded_tags: serde_json::from_str(&et_str).unwrap_or_default(),
                skip_items_with_excluded_tags: r.get::<_, i32>(6)? != 0,
                include_notes: r.get::<_, i32>(7)? != 0,
                include_annotations: r.get::<_, i32>(8)? != 0,
                include_file_paths: r.get::<_, i32>(9)? != 0,
                include_urls: r.get::<_, i32>(10)? != 0,
                include_abstract: r.get::<_, i32>(11)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_export_profile(&self, profile: &ExportProfile) -> Result<(), StoreError> {
        self.conn.execute(
            r#"
            INSERT OR REPLACE INTO export_profiles (
                id, name, format, field_filter_mode, field_list_json, excluded_tags_json,
                skip_items_with_excluded_tags, include_notes, include_annotations,
                include_file_paths, include_urls, include_abstract
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            "#,
            params![
                profile.id,
                profile.name,
                profile.format.as_str(),
                profile.field_filter_mode.as_str(),
                serde_json::to_string(&profile.field_list)?,
                serde_json::to_string(&profile.excluded_tags)?,
                i32::from(profile.skip_items_with_excluded_tags),
                i32::from(profile.include_notes),
                i32::from(profile.include_annotations),
                i32::from(profile.include_file_paths),
                i32::from(profile.include_urls),
                i32::from(profile.include_abstract),
            ],
        )?;
        Ok(())
    }

    pub fn delete_export_profile(&self, id: &str) -> Result<(), StoreError> {
        self.conn
            .execute("DELETE FROM export_profiles WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_library_version(&self) -> Result<i64, StoreError> {
        let v: i64 = self.conn.query_row(
            "SELECT version FROM libraries WHERE library_id = 1",
            [],
            |r| r.get(0),
        )?;
        Ok(v)
    }

    pub fn get_dirty_changes(&self) -> Result<SyncSnapshot, StoreError> {
        let library_version = self.get_library_version()?;
        let mut dirty_items = Vec::new();
        for item in self.list_items()? {
            if !item.synced {
                let policy = self.resolve_item_policy(&item.key)?;
                if policy.sync_policy == SyncPolicy::Cloud {
                    dirty_items.push(item);
                }
            }
        }

        let mut col_stmt = self.conn.prepare(
            "SELECT key, library_id, name, parent_key, policy_sync, policy_ai, version FROM collections WHERE synced = 0 AND policy_sync = 'cloud'",
        )?;
        let dirty_collections = col_stmt
            .query_map([], |r| {
                Ok(Collection {
                    key: r.get(0)?,
                    library_id: r.get(1)?,
                    name: r.get(2)?,
                    parent_key: r.get(3)?,
                    policy_sync: SyncPolicy::from_str_lossy(&r.get::<_, String>(4)?),
                    policy_ai: AiPolicy::from_str_lossy(&r.get::<_, String>(5)?),
                    version: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut del_stmt = self.conn.prepare(
            "SELECT object_type, key, date_deleted FROM sync_delete_log WHERE library_id = 1",
        )?;
        let deleted_keys = del_stmt
            .query_map([], |r| {
                Ok(DeletedEntry {
                    object_type: r.get(0)?,
                    key: r.get(1)?,
                    date_deleted: r.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(SyncSnapshot {
            library_version,
            dirty_items,
            dirty_collections,
            deleted_keys,
        })
    }

    pub fn commit_sync_ack(
        &self,
        new_library_version: i64,
        synced_items: &[Item],
        synced_collection_keys: &[String],
        deleted_keys: &[String],
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE libraries SET version = ?1, last_sync = ?2 WHERE library_id = 1",
            params![new_library_version, Utc::now().to_rfc3339()],
        )?;
        for item in synced_items {
            self.conn.execute(
                "UPDATE items SET synced = 1, version = ?2 WHERE key = ?1",
                params![item.key, new_library_version],
            )?;
            let snapshot = serde_json::to_string(item)?;
            self.conn.execute(
                "INSERT OR REPLACE INTO sync_cache (library_id, object_type, key, version, data_json) VALUES (1, 'item', ?1, ?2, ?3)",
                params![item.key, new_library_version, snapshot],
            )?;
        }
        for key in synced_collection_keys {
            self.conn.execute(
                "UPDATE collections SET synced = 1, version = ?2 WHERE key = ?1",
                params![key, new_library_version],
            )?;
        }
        for key in deleted_keys {
            self.conn.execute(
                "DELETE FROM sync_delete_log WHERE library_id = 1 AND key = ?1",
                params![key],
            )?;
        }
        Ok(())
    }
}

trait RecipOrZero {
    fn recip_or_zero(self) -> f64;
}

impl RecipOrZero for f64 {
    fn recip_or_zero(self) -> f64 {
        if self <= 0.0 {
            1.0
        } else {
            1.0 / self
        }
    }
}

fn build_fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .map(|tok| {
            let clean: String = tok
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if clean.is_empty() {
                String::new()
            } else {
                format!("\"{clean}\"*")
            }
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for (x, y) in a.iter().zip(b.iter()) {
        let xf = f64::from(*x);
        let yf = f64::from(*y);
        dot += xf * yf;
        na += xf * xf;
        nb += yf * yf;
    }
    let denom = na.sqrt() * nb.sqrt();
    if denom == 0.0 {
        0.0
    } else {
        dot / denom
    }
}

pub fn new_short_key() -> String {
    let raw = Uuid::new_v4().simple().to_string();
    raw[..8].to_ascii_uppercase()
}
