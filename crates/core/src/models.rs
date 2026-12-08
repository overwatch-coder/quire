use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemType {
    JournalArticle,
    Book,
    BookSection,
    ConferencePaper,
    Preprint,
    Thesis,
    Report,
    Webpage,
    Patent,
    Software,
    Document,
    Other(String),
}

impl ItemType {
    pub fn as_str(&self) -> &str {
        match self {
            ItemType::JournalArticle => "journalArticle",
            ItemType::Book => "book",
            ItemType::BookSection => "bookSection",
            ItemType::ConferencePaper => "conferencePaper",
            ItemType::Preprint => "preprint",
            ItemType::Thesis => "thesis",
            ItemType::Report => "report",
            ItemType::Webpage => "webpage",
            ItemType::Patent => "patent",
            ItemType::Software => "software",
            ItemType::Document => "document",
            ItemType::Other(s) => s.as_str(),
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "journalArticle" => ItemType::JournalArticle,
            "book" => ItemType::Book,
            "bookSection" => ItemType::BookSection,
            "conferencePaper" => ItemType::ConferencePaper,
            "preprint" => ItemType::Preprint,
            "thesis" => ItemType::Thesis,
            "report" => ItemType::Report,
            "webpage" => ItemType::Webpage,
            "patent" => ItemType::Patent,
            "software" => ItemType::Software,
            "document" => ItemType::Document,
            other => ItemType::Other(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Creator {
    pub first_name: String,
    pub last_name: String,
    pub creator_type: String,
    #[serde(default)]
    pub order_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub key: String,
    pub item_key: Option<String>,
    pub title: String,
    pub content: String,
    pub date_modified: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub key: String,
    pub item_key: String,
    pub title: String,
    pub path: String,
    pub content_type: String,
    pub sha256: Option<String>,
    pub md5: Option<String>,
    pub file_size: u64,
    pub mtime: i64,
    pub sync_state: String,
    pub storage_mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Annotation {
    pub key: String,
    pub attachment_key: String,
    pub annotation_type: String,
    pub author_name: String,
    pub text: String,
    pub comment: String,
    pub color: String,
    pub page_label: String,
    pub sort_index: String,
    pub position_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub key: String,
    pub library_id: i64,
    pub item_type: ItemType,
    pub title: String,
    pub abstract_note: String,
    pub publication_title: String,
    pub date: String,
    pub year: Option<i32>,
    pub doi: String,
    pub isbn: String,
    pub url: String,
    pub citekey: String,
    pub citekey_pinned: bool,
    pub creators: Vec<Creator>,
    pub tags: Vec<String>,
    pub collections: Vec<String>,
    pub notes: Vec<Note>,
    pub attachments: Vec<Attachment>,
    pub annotations: Vec<Annotation>,
    pub fields: BTreeMap<String, String>,
    pub version: i64,
    pub synced: bool,
    pub deleted: bool,
    pub date_added: String,
    pub date_modified: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewItemInput {
    pub key: Option<String>,
    pub item_type: ItemType,
    pub title: String,
    #[serde(default)]
    pub abstract_note: String,
    #[serde(default)]
    pub publication_title: String,
    #[serde(default)]
    pub date: String,
    pub year: Option<i32>,
    #[serde(default)]
    pub doi: String,
    #[serde(default)]
    pub isbn: String,
    #[serde(default)]
    pub url: String,
    pub citekey: Option<String>,
    #[serde(default)]
    pub citekey_pinned: bool,
    #[serde(default)]
    pub creators: Vec<Creator>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub fields: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub key: String,
    pub library_id: i64,
    pub name: String,
    pub parent_key: Option<String>,
    pub policy_sync: SyncPolicy,
    pub policy_ai: AiPolicy,
    pub version: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncPolicy {
    Cloud = 0,
    LocalOnly = 1,
}

impl SyncPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            SyncPolicy::Cloud => "cloud",
            SyncPolicy::LocalOnly => "local_only",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "local_only" => SyncPolicy::LocalOnly,
            _ => SyncPolicy::Cloud,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiPolicy {
    Cloud = 0,
    LocalOllama = 1,
    Disabled = 2,
}

impl AiPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            AiPolicy::Cloud => "cloud",
            AiPolicy::LocalOllama => "local_ollama",
            AiPolicy::Disabled => "disabled",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "local_ollama" => AiPolicy::LocalOllama,
            "disabled" => AiPolicy::Disabled,
            _ => AiPolicy::Cloud,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolicyScope {
    pub sync_policy: SyncPolicy,
    pub ai_policy: AiPolicy,
}

impl Default for PolicyScope {
    fn default() -> Self {
        Self {
            sync_policy: SyncPolicy::Cloud,
            ai_policy: AiPolicy::Cloud,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Bibtex,
    Biblatex,
    Ris,
    CslJson,
    ObsidianMarkdown,
}

impl ExportFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            ExportFormat::Bibtex => "bibtex",
            ExportFormat::Biblatex => "biblatex",
            ExportFormat::Ris => "ris",
            ExportFormat::CslJson => "csl_json",
            ExportFormat::ObsidianMarkdown => "obsidian_markdown",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "biblatex" => ExportFormat::Biblatex,
            "ris" => ExportFormat::Ris,
            "csl_json" | "cslJson" => ExportFormat::CslJson,
            "obsidian_markdown" | "obsidianMarkdown" | "markdown" => ExportFormat::ObsidianMarkdown,
            _ => ExportFormat::Bibtex,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldFilterMode {
    ExcludeListed,
    IncludeOnlyListed,
}

impl FieldFilterMode {
    pub fn as_str(self) -> &'static str {
        match self {
            FieldFilterMode::ExcludeListed => "exclude_listed",
            FieldFilterMode::IncludeOnlyListed => "include_only_listed",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "include_only_listed" => FieldFilterMode::IncludeOnlyListed,
            _ => FieldFilterMode::ExcludeListed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProfile {
    pub id: String,
    pub name: String,
    pub format: ExportFormat,
    pub field_filter_mode: FieldFilterMode,
    pub field_list: Vec<String>,
    pub excluded_tags: Vec<String>,
    pub skip_items_with_excluded_tags: bool,
    pub include_notes: bool,
    pub include_annotations: bool,
    pub include_file_paths: bool,
    pub include_urls: bool,
    pub include_abstract: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub output: String,
    pub included_count: usize,
    pub excluded_count: usize,
    pub stripped_fields_summary: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub text: String,
    pub collection_key: Option<String>,
    pub tag: Option<String>,
    pub query_embedding: Option<Vec<f32>>,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    50
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub item: Item,
    pub keyword_score: f64,
    pub semantic_score: f64,
    pub combined_score: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub items_imported: usize,
    pub items_skipped: usize,
    pub collections_imported: usize,
    pub notes_imported: usize,
    pub attachments_imported: usize,
    pub annotations_imported: usize,
    pub files_copied: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameTemplate {
    pub pattern: String,
}

impl Default for RenameTemplate {
    fn default() -> Self {
        Self {
            pattern: "{author}_{year}_{shortTitle}".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncSnapshot {
    pub library_version: i64,
    pub dirty_items: Vec<Item>,
    pub dirty_collections: Vec<Collection>,
    pub deleted_keys: Vec<DeletedEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedEntry {
    pub object_type: String,
    pub key: String,
    pub date_deleted: String,
}
