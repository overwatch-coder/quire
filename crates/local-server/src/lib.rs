use axum::{
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use quire_ai::{ask_items, discover_models, fallback_models, AskRequest, ProviderConfig, ProviderKind};
use quire_core::{
    check_zotero_running, collect_connector_push_plan, find_duplicate_groups,
    get_zotero_sync_status, pull_from_zotero, push_new_items_via_connector, push_to_zotero_sqlite,
    resolver::resolve_identifier, store::new_short_key, AiPolicy, Annotation, Attachment,
    AttachmentManager, BatchMergeSummary, Creator, DuplicateConfidence, DuplicatesSummary,
    ExportEngine, ExportProfile, Item, ItemType, LibraryStore, NewItemInput, Note, PolicyScope,
    SearchQuery, SyncPolicy, ZoteroImporter, ZoteroSyncDirection, ZoteroSyncSummary,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tower_http::cors::{Any, CorsLayer};

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub port: u16,
    pub zotero_compat: bool,
    pub db_path: Option<PathBuf>,
    pub storage_dir: PathBuf,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: 23120,
            zotero_compat: true,
            db_path: None,
            storage_dir: PathBuf::from("./quire-data/storage"),
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Mutex<LibraryStore>>,
    pub storage_dir: PathBuf,
    pub port: u16,
    pub zotero_compat: bool,
    pub active_collection_key: Arc<Mutex<Option<String>>>,
}

impl AppState {
    pub fn in_memory(port: u16, storage_dir: PathBuf) -> Result<Self, quire_core::StoreError> {
        let store = LibraryStore::open_in_memory()?;
        Ok(Self {
            store: Arc::new(Mutex::new(store)),
            storage_dir,
            port,
            zotero_compat: true,
            active_collection_key: Arc::new(Mutex::new(None)),
        })
    }

    pub fn from_config(cfg: &ServerConfig) -> Result<Self, quire_core::StoreError> {
        let store = match &cfg.db_path {
            Some(p) => LibraryStore::open_path(p)?,
            None => LibraryStore::open_in_memory()?,
        };
        Ok(Self {
            store: Arc::new(Mutex::new(store)),
            storage_dir: cfg.storage_dir.clone(),
            port: cfg.port,
            zotero_compat: cfg.zotero_compat,
            active_collection_key: Arc::new(Mutex::new(None)),
        })
    }
}

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // Drop-in Zotero Browser Connector routes
        .route("/connector/ping", get(connector_ping).post(connector_ping))
        .route("/connector/getSelectedCollection", post(connector_selected_collection))
        .route("/connector/saveItems", post(connector_save_items))
        .route("/connector/saveSnapshot", post(connector_save_snapshot))
        .route("/connector/saveSingleFile", post(connector_save_snapshot))
        .route("/connector/saveAttachment", post(connector_save_snapshot))
        // Drop-in Zotero Local API v3 routes
        .route("/api/", get(local_api_root))
        .route("/api/users/{user_id}/items", get(local_api_items))
        .route("/api/users/{user_id}/collections", get(local_api_collections))
        .route("/api/users/{user_id}/tags", get(local_api_tags))
        // Quire UI API routes
        .route("/quire/v1/health", get(quire_health))
        .route("/quire/v1/items", get(quire_list_items).post(quire_create_item))
        .route(
            "/quire/v1/items/{key}",
            get(quire_get_item)
                .patch(quire_update_item)
                .delete(quire_delete_item),
        )
        .route("/quire/v1/items/{key}/notes", post(quire_add_note))
        .route("/quire/v1/items/{key}/annotations", post(quire_add_annotation))
        .route(
            "/quire/v1/annotations/{key}",
            axum::routing::delete(quire_delete_annotation),
        )
        .route("/quire/v1/resolve", post(quire_resolve_identifier))
        .route(
            "/quire/v1/settings/server",
            get(quire_get_server_settings).put(quire_set_server_settings),
        )
        .route(
            "/quire/v1/settings/privacy",
            get(quire_get_privacy_settings).put(quire_set_privacy_settings),
        )
        .route(
            "/quire/v1/settings/sync",
            get(quire_get_sync_settings).put(quire_set_sync_settings),
        )
        .route(
            "/quire/v1/attachments/{key}/file",
            get(quire_serve_attachment_file),
        )
        .route(
            "/quire/v1/collections",
            get(quire_list_collections).post(quire_upsert_collection),
        )
        .route("/quire/v1/tags", get(quire_list_tags))
        .route("/quire/v1/search", get(quire_search))
        .route(
            "/quire/v1/export-profiles",
            get(quire_list_export_profiles).post(quire_upsert_export_profile),
        )
        .route(
            "/quire/v1/export-profiles/{id}",
            axum::routing::delete(quire_delete_export_profile),
        )
        .route("/quire/v1/export/preview", post(quire_export_preview))
        .route(
            "/quire/v1/policies/item/{key}",
            get(quire_get_item_policy).put(quire_set_item_policy),
        )
        .route("/quire/v1/import/zotero", post(quire_import_zotero))
        .route("/quire/v1/duplicates", get(quire_list_duplicates))
        .route("/quire/v1/duplicates/count", get(quire_duplicates_count))
        .route("/quire/v1/duplicates/merge", post(quire_merge_duplicate_group))
        .route("/quire/v1/duplicates/merge-batch", post(quire_merge_duplicates_batch))
        .route("/quire/v1/sync/zotero/status", get(quire_zotero_sync_status))
        .route("/quire/v1/sync/zotero", post(quire_zotero_sync))
        .route("/quire/v1/ai/providers", get(quire_ai_providers))
        .route("/quire/v1/ai/models/discover", post(quire_ai_discover_models))
        .route("/quire/v1/ai/ask", post(quire_ai_ask))
        .route("/quire/v1/active-collection", put(quire_set_active_collection))
        .layer(middleware::from_fn(reject_dns_rebinding))
        .layer(cors)
        .with_state(state)
}

async fn reject_dns_rebinding(req: Request, next: Next) -> Response {
    if let Some(host_val) = req.headers().get(header::HOST).and_then(|v| v.to_str().ok()) {
        let host_only = host_val.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
        let allowed = matches!(host_only.as_str(), "127.0.0.1" | "localhost" | "[::1]" | "::1");
        if !allowed {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "Blocked non-loopback Host header (DNS rebinding protection)" })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

fn api_err(status: StatusCode, msg: impl Into<String>) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": msg.into() })))
}

// --- Zotero Connector Endpoints ---

async fn connector_ping() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert("X-Zotero-Version", "7.0.0-quire".parse().unwrap());
    headers.insert("X-Zotero-Connector-API-Version", "3".parse().unwrap());
    (StatusCode::OK, headers, "Zotero is running (Quire Compat)")
}

async fn connector_selected_collection(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let active_key = state.active_collection_key.lock().unwrap().clone();
    let collections = store.list_collections().unwrap_or_default();
    let targets: Vec<Value> = collections
        .iter()
        .map(|c| {
            json!({
                "id": c.key,
                "name": c.name,
                "parent": c.parent_key,
            })
        })
        .collect();
    Json(json!({
        "libraryID": 1,
        "libraryName": "My Library",
        "id": active_key.unwrap_or_else(|| "library".to_string()),
        "name": "My Library",
        "targets": targets,
        "editable": true,
        "filesEditable": true
    }))
}

#[derive(Debug, Deserialize)]
struct ConnectorSaveItemsPayload {
    items: Vec<Value>,
}

async fn connector_save_items(
    State(state): State<AppState>,
    Json(payload): Json<ConnectorSaveItemsPayload>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let active_col = state.active_collection_key.lock().unwrap().clone();
    let mut saved_keys = Vec::new();

    for raw in payload.items {
        let item_type_str = raw
            .get("itemType")
            .and_then(|v| v.as_str())
            .unwrap_or("journalArticle");
        let title = raw
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled Web Item")
            .to_string();
        let abstract_note = raw
            .get("abstractNote")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let publication_title = raw
            .get("publicationTitle")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let date = raw
            .get("date")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let doi = raw
            .get("DOI")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let isbn = raw
            .get("ISBN")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let url = raw
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let creators = raw
            .get("creators")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .enumerate()
                    .map(|(i, c)| Creator {
                        first_name: c
                            .get("firstName")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        last_name: c
                            .get("lastName")
                            .or_else(|| c.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        creator_type: c
                            .get("creatorType")
                            .and_then(|v| v.as_str())
                            .unwrap_or("author")
                            .to_string(),
                        order_index: i,
                    })
                    .collect()
            })
            .unwrap_or_default();

        let tags = raw
            .get("tags")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|t| {
                        t.as_str()
                            .or_else(|| t.get("tag").and_then(|x| x.as_str()))
                            .map(ToString::to_string)
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut collections = Vec::new();
        if let Some(col_key) = &active_col {
            collections.push(col_key.clone());
        }

        let input = NewItemInput {
            key: None,
            item_type: ItemType::from_str_lossy(item_type_str),
            title,
            abstract_note,
            publication_title,
            date: date.clone(),
            year: quire_core::citekey::extract_year(None, &date).parse::<i32>().ok(),
            doi,
            isbn,
            url,
            citekey: None,
            citekey_pinned: false,
            creators,
            tags,
            collections,
            fields: BTreeMap::new(),
        };

        match store.create_item(input) {
            Ok(item) => saved_keys.push(item.key),
            Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        }
    }

    (StatusCode::CREATED, Json(json!({ "savedKeys": saved_keys }))).into_response()
}

async fn connector_save_snapshot() -> impl IntoResponse {
    (StatusCode::CREATED, Json(json!({ "ok": true })))
}

// --- Zotero Local API v3 Routes ---

async fn local_api_root() -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert("Zotero-API-Version", "3".parse().unwrap());
    (StatusCode::OK, headers, Json(json!({ "apiVersion": 3, "server": "Quire" })))
}

async fn local_api_items(
    Path(_user_id): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let items = store.list_items().unwrap_or_default();
    let mapped: Vec<Value> = items.iter().map(item_to_zotero_v3).collect();
    let mut headers = HeaderMap::new();
    headers.insert("Zotero-API-Version", "3".parse().unwrap());
    (StatusCode::OK, headers, Json(Value::Array(mapped)))
}

async fn local_api_collections(
    Path(_user_id): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let cols = store.list_collections().unwrap_or_default();
    let mapped: Vec<Value> = cols
        .iter()
        .map(|c| {
            json!({
                "key": c.key,
                "version": c.version,
                "data": {
                    "key": c.key,
                    "name": c.name,
                    "parentCollection": c.parent_key
                }
            })
        })
        .collect();
    let mut headers = HeaderMap::new();
    headers.insert("Zotero-API-Version", "3".parse().unwrap());
    (StatusCode::OK, headers, Json(Value::Array(mapped)))
}

async fn local_api_tags(
    Path(_user_id): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let tags = store.list_tags().unwrap_or_default();
    let mapped: Vec<Value> = tags.into_iter().map(|t| json!({ "tag": t })).collect();
    let mut headers = HeaderMap::new();
    headers.insert("Zotero-API-Version", "3".parse().unwrap());
    (StatusCode::OK, headers, Json(Value::Array(mapped)))
}

fn item_to_zotero_v3(item: &Item) -> Value {
    json!({
        "key": item.key,
        "version": item.version,
        "data": {
            "key": item.key,
            "itemType": item.item_type.as_str(),
            "title": item.title,
            "abstractNote": item.abstract_note,
            "publicationTitle": item.publication_title,
            "date": item.date,
            "DOI": item.doi,
            "ISBN": item.isbn,
            "url": item.url,
            "citationKey": item.citekey,
            "creators": item.creators.iter().map(|c| json!({
                "creatorType": c.creator_type,
                "firstName": c.first_name,
                "lastName": c.last_name
            })).collect::<Vec<_>>(),
            "tags": item.tags.iter().map(|t| json!({ "tag": t })).collect::<Vec<_>>(),
            "collections": item.collections,
            "dateAdded": item.date_added,
            "dateModified": item.date_modified,
        }
    })
}

// --- Quire UI Routes ---

async fn quire_health(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let items_count = store.count_items().unwrap_or(0);
    let cols_count = store.count_collections().unwrap_or(0);
    let version = store.get_library_version().unwrap_or(0);
    Json(json!({
        "status": "ok",
        "app": "Quire",
        "port": state.port,
        "zoteroCompat": state.zotero_compat,
        "libraryVersion": version,
        "itemsCount": items_count,
        "collectionsCount": cols_count
    }))
}

async fn quire_list_items(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.list_items() {
        Ok(items) => Json(json!({ "items": items })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_create_item(
    State(state): State<AppState>,
    Json(input): Json<NewItemInput>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.create_item(input) {
        Ok(item) => (StatusCode::CREATED, Json(json!({ "item": item }))).into_response(),
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

async fn quire_get_item(
    Path(key): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.get_item(&key) {
        Ok(Some(item)) => Json(json!({ "item": item })).into_response(),
        Ok(None) => api_err(StatusCode::NOT_FOUND, "Item not found").into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_update_item(
    Path(key): Path<String>,
    State(state): State<AppState>,
    Json(input): Json<NewItemInput>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.update_item(&key, input) {
        Ok(item) => Json(json!({ "item": item })).into_response(),
        Err(quire_core::StoreError::NotFound(_)) => {
            api_err(StatusCode::NOT_FOUND, "Item not found").into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_delete_item(
    Path(key): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.delete_item(&key) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(quire_core::StoreError::NotFound(_)) => {
            api_err(StatusCode::NOT_FOUND, "Item not found").into_response()
        }
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpsertCollectionPayload {
    key: Option<String>,
    name: String,
    parent_key: Option<String>,
    policy_sync: Option<SyncPolicy>,
    policy_ai: Option<AiPolicy>,
}

async fn quire_list_collections(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.list_collections() {
        Ok(collections) => Json(json!({ "collections": collections })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_upsert_collection(
    State(state): State<AppState>,
    Json(payload): Json<UpsertCollectionPayload>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.upsert_collection(
        payload.key.as_deref(),
        &payload.name,
        payload.parent_key.as_deref(),
        payload.policy_sync.unwrap_or(SyncPolicy::Cloud),
        payload.policy_ai.unwrap_or(AiPolicy::Cloud),
    ) {
        Ok(col) => Json(json!({ "collection": col })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_list_tags(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.list_tags() {
        Ok(tags) => Json(json!({ "tags": tags })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct SearchParams {
    q: Option<String>,
    collection: Option<String>,
    tag: Option<String>,
    limit: Option<usize>,
}

async fn quire_search(
    Query(params): Query<SearchParams>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let query = SearchQuery {
        text: params.q.unwrap_or_default(),
        collection_key: params.collection,
        tag: params.tag,
        query_embedding: None,
        limit: params.limit.unwrap_or(50),
    };
    match store.search(&query) {
        Ok(hits) => Json(json!({ "hits": hits })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_list_export_profiles(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.list_export_profiles() {
        Ok(profiles) => Json(json!({ "profiles": profiles })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_upsert_export_profile(
    State(state): State<AppState>,
    Json(profile): Json<ExportProfile>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.upsert_export_profile(&profile) {
        Ok(()) => Json(json!({ "profile": profile })).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_delete_export_profile(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.delete_export_profile(&id) {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExportPreviewRequest {
    profile: ExportProfile,
    item_keys: Option<Vec<String>>,
}

async fn quire_export_preview(
    State(state): State<AppState>,
    Json(req): Json<ExportPreviewRequest>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let items = match req.item_keys {
        Some(keys) => keys
            .iter()
            .filter_map(|k| store.get_item(k).ok().flatten())
            .collect::<Vec<_>>(),
        None => store.list_items().unwrap_or_default(),
    };
    let result = ExportEngine::export_items(&items, &req.profile);
    Json(result)
}

async fn quire_get_item_policy(
    Path(key): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.resolve_item_policy(&key) {
        Ok(policy) => Json(policy).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_set_item_policy(
    Path(key): Path<String>,
    State(state): State<AppState>,
    Json(policy): Json<PolicyScope>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.set_item_policy(&key, policy) {
        Ok(()) => Json(policy).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ZoteroImportRequest {
    zotero_dir: String,
    copy_attachments: Option<bool>,
}

fn expand_home_dir(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("~/") {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        home.join(rest)
    } else if trimmed == "~" {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        PathBuf::from(trimmed)
    }
}

async fn quire_import_zotero(
    State(state): State<AppState>,
    Json(req): Json<ZoteroImportRequest>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let mgr = if req.copy_attachments.unwrap_or(true) {
        Some(AttachmentManager::new(&state.storage_dir))
    } else {
        None
    };
    let expanded_dir = expand_home_dir(&req.zotero_dir);
    match ZoteroImporter::import_from_zotero_dir(&expanded_dir, &store, mgr.as_ref()) {
        Ok(summary) => Json(summary).into_response(),
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DuplicatesQuery {
    collection: Option<String>,
}

fn descendant_collection_keys(
    collections: &[quire_core::Collection],
    root_key: &str,
) -> std::collections::HashSet<String> {
    let mut children_map: std::collections::HashMap<&str, Vec<&str>> =
        std::collections::HashMap::new();
    for col in collections {
        if let Some(parent) = col.parent_key.as_deref() {
            children_map.entry(parent).or_default().push(col.key.as_str());
        }
    }
    let mut result = std::collections::HashSet::new();
    result.insert(root_key.to_string());
    let mut queue = std::collections::VecDeque::new();
    queue.push_back(root_key.to_string());
    while let Some(cur) = queue.pop_front() {
        if let Some(kids) = children_map.get(cur.as_str()) {
            for kid in kids {
                if result.insert((*kid).to_string()) {
                    queue.push_back((*kid).to_string());
                }
            }
        }
    }
    result
}

async fn quire_list_duplicates(
    Query(q): Query<DuplicatesQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let mut items = match store.list_items() {
        Ok(i) => i,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    if let Some(col_key) = q.collection.filter(|c| !c.trim().is_empty() && c != "all") {
        let collections = store.list_collections().unwrap_or_default();
        let scope_keys = descendant_collection_keys(&collections, &col_key);
        items.retain(|it| it.collections.iter().any(|c| scope_keys.contains(c)));
    }
    let groups = find_duplicate_groups(&items);
    let total_groups = groups.len();
    let high_confidence_groups = groups
        .iter()
        .filter(|g| g.confidence == DuplicateConfidence::High)
        .count();
    let total_redundant_items = groups.iter().map(|g| g.items.len().saturating_sub(1)).sum();
    Json(DuplicatesSummary {
        groups,
        total_groups,
        high_confidence_groups,
        total_redundant_items,
    })
    .into_response()
}

async fn quire_duplicates_count(
    Query(q): Query<DuplicatesQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let mut items = match store.list_items() {
        Ok(i) => i,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let collections = store.list_collections().unwrap_or_default();

    if let Some(col_key) = q.collection.filter(|c| !c.trim().is_empty() && c != "all") {
        let scope_keys = descendant_collection_keys(&collections, &col_key);
        items.retain(|it| it.collections.iter().any(|c| scope_keys.contains(c)));
        let groups = find_duplicate_groups(&items);
        let total_groups = groups.len();
        let high_confidence_groups = groups
            .iter()
            .filter(|g| g.confidence == DuplicateConfidence::High)
            .count();
        let total_redundant_items: usize =
            groups.iter().map(|g| g.items.len().saturating_sub(1)).sum();
        return Json(json!({
            "totalGroups": total_groups,
            "highConfidenceGroups": high_confidence_groups,
            "totalRedundantItems": total_redundant_items,
            "byCollection": {},
        }))
        .into_response();
    }

    let groups = find_duplicate_groups(&items);
    let total_groups = groups.len();
    let high_confidence_groups = groups
        .iter()
        .filter(|g| g.confidence == DuplicateConfidence::High)
        .count();
    let total_redundant_items: usize = groups.iter().map(|g| g.items.len().saturating_sub(1)).sum();

    let mut by_collection: BTreeMap<String, usize> = BTreeMap::new();
    for col in &collections {
        let scope_keys = descendant_collection_keys(&collections, &col.key);
        let scoped_items: Vec<Item> = items
            .iter()
            .filter(|it| it.collections.iter().any(|c| scope_keys.contains(c)))
            .cloned()
            .collect();
        if scoped_items.len() < 2 {
            continue;
        }
        let count = find_duplicate_groups(&scoped_items).len();
        if count > 0 {
            by_collection.insert(col.key.clone(), count);
        }
    }

    Json(json!({
        "totalGroups": total_groups,
        "highConfidenceGroups": high_confidence_groups,
        "totalRedundantItems": total_redundant_items,
        "byCollection": by_collection,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MergeDuplicateGroupPayload {
    master_key: String,
    duplicate_keys: Vec<String>,
    merged_input: NewItemInput,
}

async fn quire_merge_duplicate_group(
    State(state): State<AppState>,
    Json(payload): Json<MergeDuplicateGroupPayload>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let removed_count = payload
        .duplicate_keys
        .iter()
        .filter(|k| k.as_str() != payload.master_key)
        .count();
    match store.merge_duplicate_group(
        &payload.master_key,
        &payload.duplicate_keys,
        payload.merged_input,
    ) {
        Ok(item) => Json(json!({
            "item": item,
            "removedCount": removed_count,
        }))
        .into_response(),
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchMergePayload {
    mode: String,
    group_ids: Option<Vec<String>>,
    collection_key: Option<String>,
}

async fn quire_merge_duplicates_batch(
    State(state): State<AppState>,
    Json(payload): Json<BatchMergePayload>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let mut items = match store.list_items() {
        Ok(i) => i,
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    if let Some(col_key) = payload
        .collection_key
        .as_deref()
        .filter(|c| !c.trim().is_empty() && *c != "all")
    {
        let collections = store.list_collections().unwrap_or_default();
        let scope_keys = descendant_collection_keys(&collections, col_key);
        items.retain(|it| it.collections.iter().any(|c| scope_keys.contains(c)));
    }
    let groups = find_duplicate_groups(&items);
    let selected_ids: Option<std::collections::HashSet<String>> =
        payload.group_ids.map(|ids| ids.into_iter().collect());

    let targets: Vec<_> = groups
        .into_iter()
        .filter(|g| match payload.mode.as_str() {
            "all" => true,
            "selected" => selected_ids
                .as_ref()
                .map(|set| set.contains(&g.id))
                .unwrap_or(false),
            _ => g.confidence == DuplicateConfidence::High,
        })
        .collect();

    let mut groups_merged = 0usize;
    let mut items_removed = 0usize;
    let mut merged_keys = Vec::with_capacity(targets.len());

    for g in targets {
        let removed = g.recommended.duplicate_keys.len();
        if let Ok(merged) = store.merge_duplicate_group(
            &g.recommended.master_key,
            &g.recommended.duplicate_keys,
            g.recommended.merged_input,
        ) {
            groups_merged += 1;
            items_removed += removed;
            merged_keys.push(merged.key);
        }
    }

    Json(BatchMergeSummary {
        groups_merged,
        items_removed,
        merged_keys,
    })
    .into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ZoteroSyncStatusQuery {
    zotero_dir: Option<String>,
}

async fn quire_zotero_sync_status(
    Query(q): Query<ZoteroSyncStatusQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let dir = expand_home_dir(q.zotero_dir.as_deref().unwrap_or("~/Zotero"));
    let store = state.store.lock().unwrap();
    match get_zotero_sync_status(&dir, &store) {
        Ok(status) => Json(status).into_response(),
        Err(e) => api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ZoteroSyncPayload {
    zotero_dir: Option<String>,
    direction: ZoteroSyncDirection,
    copy_attachments: Option<bool>,
}

async fn quire_zotero_sync(
    State(state): State<AppState>,
    Json(payload): Json<ZoteroSyncPayload>,
) -> impl IntoResponse {
    let dir = expand_home_dir(payload.zotero_dir.as_deref().unwrap_or("~/Zotero"));
    let mgr = if payload.copy_attachments.unwrap_or(true) {
        Some(AttachmentManager::new(&state.storage_dir))
    } else {
        None
    };

    let mut pulled_new = 0usize;
    let mut pulled_updated = 0usize;
    let mut collections_synced = 0usize;
    let mut attachments_copied = 0usize;

    let zotero_running = check_zotero_running();

    let connector_plan = {
        let store = state.store.lock().unwrap();
        if matches!(
            payload.direction,
            ZoteroSyncDirection::Pull | ZoteroSyncDirection::Both
        ) {
            match pull_from_zotero(&dir, &store, mgr.as_ref()) {
                Ok((pnew, pupd, cols, files)) => {
                    pulled_new = pnew;
                    pulled_updated = pupd;
                    collections_synced += cols;
                    attachments_copied = files;
                }
                Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
            }
        }

        if payload.direction == ZoteroSyncDirection::Pull {
            return Json(ZoteroSyncSummary {
                direction: payload.direction,
                mode: "readonly_snapshot".to_string(),
                zotero_running,
                backup_path: None,
                pulled_new,
                pulled_updated,
                pushed_new: 0,
                pushed_updated: 0,
                pushed_trashed: 0,
                collections_synced,
                attachments_copied,
                warning: None,
            })
            .into_response();
        }

        if !zotero_running {
            match push_to_zotero_sqlite(&dir, &store) {
                Ok(mut summary) => {
                    summary.direction = payload.direction;
                    summary.pulled_new = pulled_new;
                    summary.pulled_updated = pulled_updated;
                    summary.collections_synced += collections_synced;
                    summary.attachments_copied = attachments_copied;
                    return Json(summary).into_response();
                }
                Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
            }
        }

        match collect_connector_push_plan(&dir, &store) {
            Ok(plan) => plan,
            Err(e) => return api_err(StatusCode::BAD_REQUEST, e.to_string()).into_response(),
        }
    };

    // MutexGuard is dropped here before awaiting HTTP Connector push
    let (new_items, trashed_count) = connector_plan;
    let pushed_new = match push_new_items_via_connector(&new_items).await {
        Ok(n) => n,
        Err(e) => return api_err(StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    };
    let warning = Some(if trashed_count > 0 {
        format!(
            "Zotero.app is running: {pushed_new} new item(s) were sent via Zotero Connector, \
             and {trashed_count} merged/trashed duplicate(s) are waiting. Quit Zotero.app and click Sync again \
             for full SQLite write with automatic backup."
        )
    } else {
        format!(
            "Zotero.app is running: pushed {pushed_new} new item(s) via live Zotero Connector. \
             Quit Zotero.app before syncing edits or duplicate removals back into Zotero."
        )
    });

    Json(ZoteroSyncSummary {
        direction: payload.direction,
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
    })
    .into_response()
}

async fn quire_ai_providers() -> impl IntoResponse {
    Json(json!({
        "providers": [
            { "kind": "gemini", "label": "Google Gemini", "isLocal": false, "fallbackModels": fallback_models(ProviderKind::Gemini) },
            { "kind": "openai", "label": "OpenAI", "isLocal": false, "fallbackModels": fallback_models(ProviderKind::OpenAi) },
            { "kind": "groq", "label": "Groq", "isLocal": false, "fallbackModels": fallback_models(ProviderKind::Groq) },
            { "kind": "ollama", "label": "Ollama (Local)", "isLocal": true, "fallbackModels": fallback_models(ProviderKind::Ollama) },
            { "kind": "openai_compatible", "label": "Custom OpenAI-Compatible (MLX / LM Studio)", "isLocal": true, "fallbackModels": fallback_models(ProviderKind::OpenAiCompatible) }
        ]
    }))
}

async fn quire_ai_discover_models(Json(cfg): Json<ProviderConfig>) -> impl IntoResponse {
    match discover_models(&cfg).await {
        Ok(models) => Json(json!({ "models": models, "source": "live" })).into_response(),
        Err(e) => {
            let fallback = fallback_models(cfg.kind);
            if !fallback.is_empty() {
                Json(json!({
                    "models": fallback,
                    "source": "fallback",
                    "warning": e.to_string()
                }))
                .into_response()
            } else {
                api_err(StatusCode::BAD_GATEWAY, e.to_string()).into_response()
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UiAskRequest {
    item_keys: Vec<String>,
    ask: AskRequest,
}

async fn quire_ai_ask(
    State(state): State<AppState>,
    Json(payload): Json<UiAskRequest>,
) -> impl IntoResponse {
    let collected: Vec<(Item, PolicyScope)> = {
        let store = state.store.lock().unwrap();
        let mut out = Vec::new();
        for key in &payload.item_keys {
            if let Ok(Some(item)) = store.get_item(key) {
                let policy = store.resolve_item_policy(key).unwrap_or_default();
                out.push((item, policy));
            }
        }
        out
    };

    let refs: Vec<(&Item, PolicyScope)> = collected.iter().map(|(i, p)| (i, *p)).collect();
    match ask_items(&refs, &payload.ask).await {
        Ok(resp) => Json(resp).into_response(),
        Err(quire_ai::AiError::BlockedByPolicy(policy, provider)) => api_err(
            StatusCode::FORBIDDEN,
            format!("Blocked by PolicyScope ({policy}): cannot send to {provider}"),
        )
        .into_response(),
        Err(e) => api_err(StatusCode::BAD_GATEWAY, e.to_string()).into_response(),
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ActiveCollectionPayload {
    collection_key: Option<String>,
}

async fn quire_set_active_collection(
    State(state): State<AppState>,
    Json(payload): Json<ActiveCollectionPayload>,
) -> impl IntoResponse {
    *state.active_collection_key.lock().unwrap() = payload.collection_key.clone();
    Json(payload)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddNotePayload {
    title: Option<String>,
    content: String,
}

async fn quire_add_note(
    Path(item_key): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<AddNotePayload>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.get_item(&item_key) {
        Ok(None) => return api_err(StatusCode::NOT_FOUND, "Item not found").into_response(),
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        Ok(Some(_)) => {}
    }

    let note = Note {
        key: new_short_key(),
        item_key: Some(item_key),
        title: payload.title.unwrap_or_default(),
        content: payload.content,
        date_modified: chrono::Utc::now().to_rfc3339(),
    };
    match store.add_note(&note) {
        Ok(()) => (StatusCode::CREATED, Json(json!({ "note": note }))).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddAnnotationPayload {
    attachment_key: Option<String>,
    annotation_type: Option<String>,
    author_name: Option<String>,
    text: String,
    comment: Option<String>,
    color: Option<String>,
    page_label: Option<String>,
    position_json: Option<String>,
}

async fn quire_add_annotation(
    Path(item_key): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<AddAnnotationPayload>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let item = match store.get_item(&item_key) {
        Ok(Some(i)) => i,
        Ok(None) => return api_err(StatusCode::NOT_FOUND, "Item not found").into_response(),
        Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };

    let att_key = if let Some(k) = payload.attachment_key.filter(|s| !s.trim().is_empty()) {
        k
    } else if let Some(first_att) = item.attachments.first() {
        first_att.key.clone()
    } else {
        let virtual_key = new_short_key();
        let virtual_att = Attachment {
            key: virtual_key.clone(),
            item_key: item_key.clone(),
            title: "Structured Text".to_string(),
            path: String::new(),
            content_type: "text/plain".to_string(),
            sha256: None,
            md5: None,
            file_size: 0,
            mtime: 0,
            sync_state: "local".to_string(),
            storage_mode: "virtual".to_string(),
        };
        if let Err(e) = store.add_attachment(&virtual_att) {
            return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
        }
        virtual_key
    };

    let page = payload.page_label.unwrap_or_else(|| "1".to_string());
    let ann = Annotation {
        key: new_short_key(),
        attachment_key: att_key,
        annotation_type: payload
            .annotation_type
            .unwrap_or_else(|| "highlight".to_string()),
        author_name: payload.author_name.unwrap_or_else(|| "Quire".to_string()),
        text: payload.text,
        comment: payload.comment.unwrap_or_default(),
        color: payload.color.unwrap_or_else(|| "#ffd400".to_string()),
        page_label: page.clone(),
        sort_index: format!("{page:0>5}|00001"),
        position_json: payload
            .position_json
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "{}".to_string()),
    };

    match store.add_annotation(&ann) {
        Ok(()) => (StatusCode::CREATED, Json(json!({ "annotation": ann }))).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_delete_annotation(
    Path(ann_key): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.delete_annotation(&ann_key) {
        Ok(true) => Json(json!({ "deleted": true, "key": ann_key })).into_response(),
        Ok(false) => api_err(StatusCode::NOT_FOUND, "Annotation not found").into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResolveIdentifierPayload {
    identifier: String,
}

async fn quire_resolve_identifier(
    Json(payload): Json<ResolveIdentifierPayload>,
) -> impl IntoResponse {
    match resolve_identifier(&payload.identifier).await {
        Ok(item) => Json(json!({ "item": item })).into_response(),
        Err(e) => api_err(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()).into_response(),
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ServerSettingsResponse {
    running_port: u16,
    preferred_port: u16,
    zotero_compat: bool,
    restart_required: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateServerSettingsPayload {
    preferred_port: u16,
}

async fn quire_get_server_settings(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let preferred_port = store
        .get_setting("preferred_port")
        .ok()
        .flatten()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(state.port);
    Json(ServerSettingsResponse {
        running_port: state.port,
        preferred_port,
        zotero_compat: state.zotero_compat,
        restart_required: preferred_port != state.port,
    })
    .into_response()
}

async fn quire_set_server_settings(
    State(state): State<AppState>,
    Json(payload): Json<UpdateServerSettingsPayload>,
) -> impl IntoResponse {
    if payload.preferred_port < 1024 {
        return api_err(
            StatusCode::BAD_REQUEST,
            "Port must be >= 1024 (use 23120 for side-by-side or 23119 for Zotero drop-in)",
        )
        .into_response();
    }
    let store = state.store.lock().unwrap();
    if let Err(e) = store.set_setting("preferred_port", &payload.preferred_port.to_string()) {
        return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    Json(ServerSettingsResponse {
        running_port: state.port,
        preferred_port: payload.preferred_port,
        zotero_compat: state.zotero_compat,
        restart_required: payload.preferred_port != state.port,
    })
    .into_response()
}

pub const DEFAULT_SYNC_WORKER_URL: &str = "https://quire-sync-server.overwatchinc.workers.dev";

async fn quire_get_privacy_settings(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.get_global_policy() {
        Ok(scope) => Json(scope).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn quire_set_privacy_settings(
    State(state): State<AppState>,
    Json(scope): Json<PolicyScope>,
) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    match store.set_global_policy(scope) {
        Ok(()) => Json(scope).into_response(),
        Err(e) => api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncSettingsPayload {
    sync_url: String,
}

async fn quire_get_sync_settings(State(state): State<AppState>) -> impl IntoResponse {
    let store = state.store.lock().unwrap();
    let sync_url = store
        .get_setting("sync_worker_url")
        .ok()
        .flatten()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SYNC_WORKER_URL.to_string());
    Json(SyncSettingsPayload { sync_url }).into_response()
}

async fn quire_set_sync_settings(
    State(state): State<AppState>,
    Json(payload): Json<SyncSettingsPayload>,
) -> impl IntoResponse {
    let clean = payload.sync_url.trim().trim_end_matches('/').to_string();
    let store = state.store.lock().unwrap();
    if let Err(e) = store.set_setting("sync_worker_url", &clean) {
        return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    Json(SyncSettingsPayload { sync_url: clean }).into_response()
}

/// Resolves the HTTP port for server startup: `QUIRE_PORT` env > stored `preferred_port` > `23120`.
pub fn resolve_startup_port(db_path: Option<&std::path::Path>) -> u16 {
    if let Ok(raw) = std::env::var("QUIRE_PORT") {
        if let Ok(p) = raw.parse::<u16>() {
            return p;
        }
    }
    if let Some(path) = db_path {
        if path.exists() {
            if let Ok(store) = LibraryStore::open_path(path) {
                if let Ok(Some(saved)) = store.get_setting("preferred_port") {
                    if let Ok(p) = saved.parse::<u16>() {
                        return p;
                    }
                }
            }
        }
    }
    23120
}

async fn quire_serve_attachment_file(
    Path(att_key): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let attachment = {
        let store = state.store.lock().unwrap();
        match store.get_attachment(&att_key) {
            Ok(Some(a)) => a,
            Ok(None) => return api_err(StatusCode::NOT_FOUND, "Attachment not found").into_response(),
            Err(e) => return api_err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        }
    };

    if attachment.path.trim().is_empty() {
        return api_err(StatusCode::NOT_FOUND, "Attachment has no local file").into_response();
    }

    let Ok(storage_root) = std::fs::canonicalize(&state.storage_dir) else {
        return api_err(StatusCode::NOT_FOUND, "Storage directory does not exist").into_response();
    };
    let Ok(file_path) = std::fs::canonicalize(&attachment.path) else {
        return api_err(StatusCode::NOT_FOUND, "Attachment file missing on disk").into_response();
    };
    if !file_path.starts_with(&storage_root) {
        return api_err(StatusCode::FORBIDDEN, "Blocked attachment path outside storage root")
            .into_response();
    }

    let Ok(bytes) = tokio::fs::read(&file_path).await else {
        return api_err(StatusCode::INTERNAL_SERVER_ERROR, "Failed to read attachment")
            .into_response();
    };
    let mime = if attachment.content_type.trim().is_empty() {
        "application/octet-stream"
    } else {
        attachment.content_type.as_str()
    };
    let mut headers = HeaderMap::new();
    if let Ok(val) = mime.parse() {
        headers.insert(header::CONTENT_TYPE, val);
    }
    (StatusCode::OK, headers, bytes).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_app() -> Router {
        let tmp = tempfile::tempdir().unwrap();
        let state = AppState::in_memory(23120, tmp.keep()).unwrap();
        build_router(state)
    }

    #[tokio::test]
    async fn blocks_dns_rebinding_non_loopback_host_headers() {
        let app = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/health")
                    .header(header::HOST, "evil.example.com:23119")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn zotero_connector_ping_and_save_items_roundtrip() {
        let app = test_app();

        let ping = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/connector/ping")
                    .header(header::HOST, "127.0.0.1:23119")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ping.status(), StatusCode::OK);
        assert_eq!(
            ping.headers()
                .get("X-Zotero-Connector-API-Version")
                .unwrap()
                .to_str()
                .unwrap(),
            "3"
        );

        let save = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/connector/saveItems")
                    .header(header::HOST, "127.0.0.1:23119")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "items": [{
                                "itemType": "journalArticle",
                                "title": "Connector Ingested Paper",
                                "date": "2026",
                                "DOI": "10.1000/conn",
                                "creators": [{ "creatorType": "author", "firstName": "Grace", "lastName": "Hopper" }],
                                "tags": [{ "tag": "compilers" }]
                            }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(save.status(), StatusCode::CREATED);

        // Verify Local API v3 exposes the ingested item
        let v3 = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/users/0/items")
                    .header(header::HOST, "localhost:23119")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(v3.status(), StatusCode::OK);
        let bytes = v3.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body[0]["data"]["citationKey"], "hopper2026connector");

        // Verify FTS5 search finds it
        let search = app
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/search?q=Hopper")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(search.status(), StatusCode::OK);
        let sbytes = search.into_body().collect().await.unwrap().to_bytes();
        let sbody: Value = serde_json::from_slice(&sbytes).unwrap();
        assert_eq!(sbody["hits"].as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn export_preview_endpoint_returns_filtered_output() {
        let app = test_app();
        let _ = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/quire/v1/items")
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "itemType": "journalArticle",
                            "title": "Minimalist Library Systems",
                            "abstractNote": "Should be stripped",
                            "url": "https://secret.local",
                            "year": 2026,
                            "creators": [{ "firstName": "Alan", "lastName": "Kay", "creatorType": "author" }]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        let preview = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/quire/v1/export/preview")
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "profile": {
                                "id": "test",
                                "name": "Clean",
                                "format": "bibtex",
                                "fieldFilterMode": "exclude_listed",
                                "fieldList": [],
                                "excludedTags": [],
                                "skipItemsWithExcludedTags": false,
                                "includeNotes": false,
                                "includeAnnotations": false,
                                "includeFilePaths": false,
                                "includeUrls": false,
                                "includeAbstract": false
                            }
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(preview.status(), StatusCode::OK);
        let bytes = preview.into_body().collect().await.unwrap().to_bytes();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let out = body["output"].as_str().unwrap();
        assert!(out.contains("@article{kay2026minimalist,"));
        assert!(!out.contains("Should be stripped"));
        assert!(!out.contains("https://secret.local"));
    }

    #[tokio::test]
    async fn notes_annotations_and_attachment_streaming_respect_storage_root() {
        let tmp = tempfile::tempdir().unwrap();
        let storage_dir = tmp.path().join("storage");
        std::fs::create_dir_all(&storage_dir).unwrap();
        let state = AppState::in_memory(23120, storage_dir.clone()).unwrap();

        let created_key = {
            let store = state.store.lock().unwrap();
            let item = store
                .create_item(NewItemInput {
                    key: Some("ITEMNOTE1".to_string()),
                    item_type: ItemType::JournalArticle,
                    title: "Annotated Paper".to_string(),
                    abstract_note: String::new(),
                    publication_title: "Quire Press".to_string(),
                    date: "2026".to_string(),
                    year: Some(2026),
                    doi: String::new(),
                    isbn: String::new(),
                    url: String::new(),
                    citekey: None,
                    citekey_pinned: false,
                    creators: vec![],
                    tags: vec![],
                    collections: vec![],
                    fields: BTreeMap::new(),
                })
                .unwrap();

            let src = tmp.path().join("sample.pdf");
            std::fs::write(&src, b"%PDF-1.7 sample bytes").unwrap();
            let mgr = AttachmentManager::new(&storage_dir);
            let att = mgr
                .ingest_file("ATTFILE1", &src, "sample.pdf", "application/pdf", &item.key)
                .unwrap();
            store.add_attachment(&att).unwrap();

            // Also insert an attachment pointing outside storage_dir to verify traversal block
            store
                .add_attachment(&Attachment {
                    key: "ATT_EVIL".to_string(),
                    item_key: item.key.clone(),
                    title: "evil".to_string(),
                    path: "/etc/passwd".to_string(),
                    content_type: "text/plain".to_string(),
                    sha256: None,
                    md5: None,
                    file_size: 0,
                    mtime: 0,
                    sync_state: "local".to_string(),
                    storage_mode: "linked".to_string(),
                })
                .unwrap();
            item.key
        };

        let app = build_router(state);

        // 1. Add note
        let note_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/quire/v1/items/{created_key}/notes"))
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({ "title": "Summary", "content": "Clean architecture" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(note_res.status(), StatusCode::CREATED);

        // 2. Add annotation with normalized coordinate positionJson, then delete it
        let pos_json = r#"{"pageIndex":1,"rects":[[0.1,0.2,0.5,0.23]]}"#;
        let ann_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/quire/v1/items/{created_key}/annotations"))
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({
                            "attachmentKey": "ATTFILE1",
                            "text": "Important theorem",
                            "comment": "Verify lemma",
                            "pageLabel": "2",
                            "color": "#ffd400",
                            "positionJson": pos_json
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ann_res.status(), StatusCode::CREATED);
        let ann_body = ann_res.into_body().collect().await.unwrap().to_bytes();
        let ann_json: Value = serde_json::from_slice(&ann_body).unwrap();
        let ann_key = ann_json["annotation"]["key"].as_str().unwrap().to_string();
        assert_eq!(ann_json["annotation"]["positionJson"].as_str(), Some(pos_json));

        let del_ann_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/quire/v1/annotations/{ann_key}"))
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_ann_res.status(), StatusCode::OK);

        // 2b. Server port settings GET/PUT
        let put_port_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/quire/v1/settings/server")
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "preferredPort": 23119 }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(put_port_res.status(), StatusCode::OK);
        let put_body = put_port_res.into_body().collect().await.unwrap().to_bytes();
        let put_json: Value = serde_json::from_slice(&put_body).unwrap();
        assert_eq!(put_json["preferredPort"], 23119);
        assert_eq!(put_json["restartRequired"], true);

        // 2c. Global privacy settings + sync URL settings
        let put_priv_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/quire/v1/settings/privacy")
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({ "syncPolicy": "local_only", "aiPolicy": "local_ollama" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(put_priv_res.status(), StatusCode::OK);

        let get_priv_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/settings/privacy")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_priv_res.status(), StatusCode::OK);
        let priv_body = get_priv_res.into_body().collect().await.unwrap().to_bytes();
        let priv_json: Value = serde_json::from_slice(&priv_body).unwrap();
        assert_eq!(priv_json["syncPolicy"], "local_only");
        assert_eq!(priv_json["aiPolicy"], "local_ollama");

        let get_sync_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/settings/sync")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_sync_res.status(), StatusCode::OK);
        let sync_body = get_sync_res.into_body().collect().await.unwrap().to_bytes();
        let sync_json: Value = serde_json::from_slice(&sync_body).unwrap();
        assert_eq!(sync_json["syncUrl"], DEFAULT_SYNC_WORKER_URL);

        // 3. Stream valid managed attachment
        let file_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/attachments/ATTFILE1/file")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(file_res.status(), StatusCode::OK);
        assert_eq!(
            file_res
                .headers()
                .get(header::CONTENT_TYPE)
                .unwrap()
                .to_str()
                .unwrap(),
            "application/pdf"
        );
        let file_bytes = file_res.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(file_bytes.as_ref(), b"%PDF-1.7 sample bytes");

        // 4. Reject attachment outside storage_dir
        let evil_res = app
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/attachments/ATT_EVIL/file")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(evil_res.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn duplicate_detection_and_batch_merge_endpoints_work() {
        use tower::ServiceExt;

        let storage_dir = tempfile::tempdir().unwrap();
        let state = AppState::in_memory(23120, storage_dir.path().to_path_buf()).unwrap();
        {
            let store = state.store.lock().unwrap();
            store
                .create_item(NewItemInput {
                    key: Some("LDUP1".to_string()),
                    item_type: ItemType::JournalArticle,
                    title: "Sensor Fusion in Rain".to_string(),
                    abstract_note: String::new(),
                    publication_title: "IEEE Access".to_string(),
                    date: "2025".to_string(),
                    year: Some(2025),
                    doi: "10.1109/rain.2025.1".to_string(),
                    isbn: String::new(),
                    url: String::new(),
                    citekey: None,
                    citekey_pinned: false,
                    creators: vec![],
                    tags: vec!["rain".to_string()],
                    collections: vec![],
                    fields: BTreeMap::new(),
                })
                .unwrap();
            store
                .create_item(NewItemInput {
                    key: Some("LDUP2".to_string()),
                    item_type: ItemType::JournalArticle,
                    title: "Sensor Fusion in Rain".to_string(),
                    abstract_note: "Detailed abstract from second copy.".to_string(),
                    publication_title: "IEEE Access".to_string(),
                    date: "2025".to_string(),
                    year: Some(2025),
                    doi: "https://doi.org/10.1109/rain.2025.1".to_string(),
                    isbn: String::new(),
                    url: String::new(),
                    citekey: None,
                    citekey_pinned: false,
                    creators: vec![],
                    tags: vec!["fusion".to_string()],
                    collections: vec![],
                    fields: BTreeMap::new(),
                })
                .unwrap();
        }

        let app = build_router(state);
        let list_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/duplicates")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list_res.status(), StatusCode::OK);
        let list_body = list_res.into_body().collect().await.unwrap().to_bytes();
        let list_json: Value = serde_json::from_slice(&list_body).unwrap();
        assert_eq!(list_json["totalGroups"], 1);
        assert_eq!(list_json["highConfidenceGroups"], 1);

        let batch_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/quire/v1/duplicates/merge-batch")
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({ "mode": "all_high" }).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(batch_res.status(), StatusCode::OK);
        let batch_body = batch_res.into_body().collect().await.unwrap().to_bytes();
        let batch_json: Value = serde_json::from_slice(&batch_body).unwrap();
        assert_eq!(batch_json["groupsMerged"], 1);
        assert_eq!(batch_json["itemsRemoved"], 1);

        // Verify merged item preserved abstract & tags
        let items_res = app
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/items")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let items_body = items_res.into_body().collect().await.unwrap().to_bytes();
        let items_json: Value = serde_json::from_slice(&items_body).unwrap();
        let arr = items_json["items"].as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(
            arr[0]["abstractNote"].as_str(),
            Some("Detailed abstract from second copy.")
        );
        assert_eq!(arr[0]["tags"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn collection_scoped_duplicates_and_counts_work() {
        use tower::ServiceExt;

        let storage_dir = tempfile::tempdir().unwrap();
        let state = AppState::in_memory(23120, storage_dir.path().to_path_buf()).unwrap();
        {
            let store = state.store.lock().unwrap();
            store
                .upsert_collection(Some("SLR"), "SLR", None, SyncPolicy::Cloud, AiPolicy::Cloud)
                .unwrap();
            store
                .upsert_collection(
                    Some("IEEE"),
                    "IEEE",
                    Some("SLR"),
                    SyncPolicy::Cloud,
                    AiPolicy::Cloud,
                )
                .unwrap();
            store
                .upsert_collection(
                    Some("SCOPUS"),
                    "SCOPUS",
                    Some("SLR"),
                    SyncPolicy::Cloud,
                    AiPolicy::Cloud,
                )
                .unwrap();
            store
                .upsert_collection(Some("OTHER"), "OTHER", None, SyncPolicy::Cloud, AiPolicy::Cloud)
                .unwrap();

            let mk = |key: &str, title: &str, doi: &str, col: &str| NewItemInput {
                key: Some(key.to_string()),
                item_type: ItemType::JournalArticle,
                title: title.to_string(),
                abstract_note: String::new(),
                publication_title: "Journal".to_string(),
                date: "2025".to_string(),
                year: Some(2025),
                doi: doi.to_string(),
                isbn: String::new(),
                url: String::new(),
                citekey: None,
                citekey_pinned: false,
                creators: vec![],
                tags: vec![],
                collections: vec![col.to_string()],
                fields: BTreeMap::new(),
            };

            // 2 duplicates inside SCOPUS + 1 matching copy inside IEEE -> SLR sees 1 group of 3, SCOPUS sees 1 group of 2
            store
                .create_item(mk("S1", "Perception Paper A", "10.1000/paper-a", "SCOPUS"))
                .unwrap();
            store
                .create_item(mk("S2", "Perception Paper A", "10.1000/paper-a", "SCOPUS"))
                .unwrap();
            store
                .create_item(mk("I1", "Perception Paper A", "10.1000/paper-a", "IEEE"))
                .unwrap();

            // 2 duplicates inside OTHER only
            store
                .create_item(mk("O1", "Control Paper B", "10.1000/paper-b", "OTHER"))
                .unwrap();
            store
                .create_item(mk("O2", "Control Paper B", "10.1000/paper-b", "OTHER"))
                .unwrap();
        }

        let app = build_router(state);

        // 1. Global /duplicates/count includes byCollection breakdown
        let count_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/duplicates/count")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(count_res.status(), StatusCode::OK);
        let count_body = count_res.into_body().collect().await.unwrap().to_bytes();
        let count_json: Value = serde_json::from_slice(&count_body).unwrap();
        assert_eq!(count_json["totalGroups"], 2);
        assert_eq!(count_json["byCollection"]["SCOPUS"], 1);
        assert_eq!(count_json["byCollection"]["SLR"], 1);
        assert_eq!(count_json["byCollection"]["OTHER"], 1);
        assert!(count_json["byCollection"].get("IEEE").is_none());

        // 2. Scoped list returns only SCOPUS copies (2 items)
        let scopus_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/duplicates?collection=SCOPUS")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let scopus_body = scopus_res.into_body().collect().await.unwrap().to_bytes();
        let scopus_json: Value = serde_json::from_slice(&scopus_body).unwrap();
        assert_eq!(scopus_json["totalGroups"], 1);
        assert_eq!(scopus_json["groups"][0]["items"].as_array().unwrap().len(), 2);

        // 3. Batch merge scoped to SCOPUS leaves OTHER untouched
        let batch_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/quire/v1/duplicates/merge-batch")
                    .header(header::HOST, "127.0.0.1:23120")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({ "mode": "all_high", "collectionKey": "SCOPUS" }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(batch_res.status(), StatusCode::OK);
        let batch_body = batch_res.into_body().collect().await.unwrap().to_bytes();
        let batch_json: Value = serde_json::from_slice(&batch_body).unwrap();
        assert_eq!(batch_json["groupsMerged"], 1);
        assert_eq!(batch_json["itemsRemoved"], 1);

        // OTHER should still have 1 duplicate group
        let other_res = app
            .oneshot(
                Request::builder()
                    .uri("/quire/v1/duplicates/count?collection=OTHER")
                    .header(header::HOST, "127.0.0.1:23120")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let other_body = other_res.into_body().collect().await.unwrap().to_bytes();
        let other_json: Value = serde_json::from_slice(&other_body).unwrap();
        assert_eq!(other_json["totalGroups"], 1);
    }
}
