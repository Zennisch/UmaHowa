pub mod analytics;
pub mod catalog;
pub mod commands;
pub mod db;
pub mod error;
pub mod ingest;
pub mod paths;

use std::sync::Arc;
use std::time::Duration;

use tauri::{Emitter, Manager};

use crate::catalog::CatalogStore;
use crate::catalog::sync::{DEFAULT_HUB_BASE_URL, sync_catalog_from_hub};
use crate::commands::{AppState, build_specta_builder};
use crate::db::Database;
use crate::ingest::scan_captures_dir;
use crate::ingest::watcher::start_capture_watcher;
use crate::paths::AppPaths;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    let paths = AppPaths::default_paths();
    paths
        .ensure_dirs()
        .expect("Failed to initialize UmaHowa data directories");

    let db = Arc::new(Database::open_file(&paths.db_path).expect("Failed to open SQLite database"));
    let catalog =
        Arc::new(CatalogStore::load_or_baseline(&paths).expect("Failed to load catalog store"));
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("UmaHowa/0.1.0")
        .build()
        .expect("Failed to build HTTP client");

    let state = AppState {
        db: Arc::clone(&db),
        catalog: Arc::clone(&catalog),
        paths: paths.clone(),
        hub_base_url: DEFAULT_HUB_BASE_URL.to_string(),
        http: http.clone(),
    };

    let specta_builder = build_specta_builder();

    #[cfg(debug_assertions)]
    {
        let bindings_path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts");
        let _ = specta_builder.export(
            specta_typescript::Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::Number)
                .header("// @ts-nocheck\n"),
            bindings_path,
        );
    }

    let mut builder = tauri::Builder::default().plugin(tauri_plugin_opener::init());

    #[cfg(debug_assertions)]
    {
        builder = builder.plugin(tauri_plugin_mcp_bridge::init());
    }

    builder
        .manage(state)
        .invoke_handler(specta_builder.invoke_handler())
        .setup(move |app| {
            // 1. Startup catch-up ingest on blocking thread pool (avoids starving Tokio workers)
            let handle = app.handle().clone();
            let db_bg = Arc::clone(&db);
            let captures_dir = paths.captures_dir.clone();
            tauri::async_runtime::spawn_blocking(move || {
                match scan_captures_dir(&db_bg, &captures_dir) {
                    Ok(batch) if batch.ingested_count > 0 => {
                        let _ = handle.emit("captures:ingested", batch);
                    }
                    Ok(_) => {}
                    Err(err) => log::warn!("Startup capture scan failed: {err}"),
                }
            });

            // 2. Background catalog sync from GitHub Pages
            let paths_sync = paths.clone();
            let catalog_sync = Arc::clone(&catalog);
            let http_sync = http.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(err) = sync_catalog_from_hub(
                    &http_sync,
                    DEFAULT_HUB_BASE_URL,
                    &paths_sync,
                    &catalog_sync,
                )
                .await
                {
                    log::warn!("Background catalog sync skipped: {err}");
                }
            });

            // 3. Realtime file watcher (kept alive in Tauri state)
            match start_capture_watcher(app.handle().clone(), Arc::clone(&db), paths.captures_dir) {
                Ok(debouncer) => {
                    app.manage(debouncer);
                }
                Err(err) => log::warn!("Failed to start capture watcher: {err}"),
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
