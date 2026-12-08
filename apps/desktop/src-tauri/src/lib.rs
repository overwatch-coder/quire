use quire_local_server::{build_router, resolve_startup_port, AppState, ServerConfig};
use std::net::SocketAddr;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("./quire-data"));
            let _ = std::fs::create_dir_all(&data_dir);

            let db_path = data_dir.join("quire.sqlite");
            let port: u16 = resolve_startup_port(Some(&db_path));

            let cfg = ServerConfig {
                port,
                zotero_compat: true,
                db_path: Some(db_path),
                storage_dir: data_dir.join("storage"),
            };

            let state =
                AppState::from_config(&cfg).expect("Failed to initialize Quire SQLite store");

            tauri::async_runtime::spawn(async move {
                let router = build_router(state);
                let addr = SocketAddr::from(([127, 0, 0, 1], port));
                if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
                    let _ = axum::serve(listener, router).await;
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Quire desktop application");
}
