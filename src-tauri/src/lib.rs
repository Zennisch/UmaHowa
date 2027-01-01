pub mod analytics;
pub mod catalog;
pub mod commands;
pub mod db;
pub mod error;
pub mod howa_manager;
pub mod ingest;
pub mod paths;
pub mod tray;

use std::sync::Arc;
use std::time::Duration;

use tauri::{Emitter, Manager, RunEvent};

use crate::catalog::CatalogStore;
use crate::catalog::sync::{DEFAULT_HUB_BASE_URL, sync_catalog_from_hub};
use crate::commands::{AppState, build_specta_builder};
use crate::db::Database;
use crate::db::settings::{KEY_CATALOG_LAST_SYNCED_AT, load_app_settings, set_setting};
use crate::howa_manager::{format_tray_howa_label, inspect_howa_status};
use crate::ingest::scan_captures_dir;
use crate::ingest::watcher::start_capture_watcher;
use crate::paths::AppPaths;
use crate::tray::{TrayState, setup_system_tray, show_or_recreate_main_window};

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
        .user_agent(concat!("UmaHowa/", env!("CARGO_PKG_VERSION")))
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

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_or_recreate_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init());

    #[cfg(debug_assertions)]
    let builder = builder.plugin(tauri_plugin_mcp_bridge::init());

    let db_setup = Arc::clone(&db);
    let paths_setup = paths.clone();
    let db_exit = Arc::clone(&db);

    let app = builder
        .manage(state)
        .manage(TrayState::new())
        .invoke_handler(specta_builder.invoke_handler())
        .setup(move |app| {
            let initial_howa_label = inspect_howa_status(&db_setup, &paths_setup)
                .map(|s| format_tray_howa_label(&s))
                .unwrap_or_else(|_| "Howa: Checking...".to_string());
            setup_system_tray(app, &initial_howa_label)?;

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
            let db_sync = Arc::clone(&db);
            tauri::async_runtime::spawn(async move {
                match sync_catalog_from_hub(
                    &http_sync,
                    DEFAULT_HUB_BASE_URL,
                    &paths_sync,
                    &catalog_sync,
                )
                .await
                {
                    Ok(_) => {
                        let _ = set_setting(
                            &db_sync,
                            KEY_CATALOG_LAST_SYNCED_AT,
                            &chrono::Utc::now().to_rfc3339(),
                        );
                    }
                    Err(err) => log::warn!("Background catalog sync skipped: {err}"),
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
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(move |app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            let is_quitting = app_handle
                .try_state::<TrayState>()
                .is_some_and(|t| t.is_quitting());
            if !is_quitting {
                let close_to_tray = load_app_settings(&db_exit)
                    .map(|s| s.close_behavior == "tray")
                    .unwrap_or(true);
                if close_to_tray {
                    // WebView2 window was closed; keep Rust backend + capture watcher alive in System Tray.
                    api.prevent_exit();
                }
            }
        }
    });
}
