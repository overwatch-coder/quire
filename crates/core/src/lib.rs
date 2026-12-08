pub mod citekey;
pub mod dedupe;
pub mod export;
pub mod files;
pub mod models;
pub mod policy;
pub mod resolver;
pub mod store;
pub mod zotero_import;
pub mod zotero_sync;

pub use citekey::CitekeyGenerator;
pub use dedupe::{
    clean_date_string, compute_smart_merge_plan, find_duplicate_groups, sanitize_display_text,
    BatchMergeSummary, DuplicateConfidence, DuplicateGroup, DuplicatesSummary, SmartMergePlan,
};
pub use export::ExportEngine;
pub use files::AttachmentManager;
pub use models::*;
pub use policy::PolicyEngine;
pub use store::{LibraryStore, StoreError};
pub use zotero_import::{ZoteroImportError, ZoteroImporter};
pub use zotero_sync::{
    check_zotero_running, collect_connector_push_plan, get_zotero_sync_status, pull_from_zotero,
    push_new_items_via_connector, push_to_zotero_sqlite, sync_zotero, ZoteroSyncDirection,
    ZoteroSyncError, ZoteroSyncStatus, ZoteroSyncSummary,
};
