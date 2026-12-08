use quire_local_server::{build_router, resolve_startup_port, AppState, ServerConfig};
use std::net::SocketAddr;
use std::path::PathBuf;
use tracing::info;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "quire_local_server=info".into()),
        )
        .init();

    let data_dir = std::env::var("QUIRE_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./quire-data"));
    let db_path = data_dir.join("quire.sqlite");
    let port: u16 = resolve_startup_port(Some(&db_path));

    let cfg = ServerConfig {
        port,
        zotero_compat: true,
        db_path: Some(db_path),
        storage_dir: data_dir.join("storage"),
    };

    let state = AppState::from_config(&cfg).expect("Failed to initialize Quire LibraryStore");
    let app = build_router(state);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    info!("Quire local server listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind local server port");
    axum::serve(listener, app).await.expect("Server exited");
}
