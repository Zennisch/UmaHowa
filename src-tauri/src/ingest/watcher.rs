use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use notify::RecursiveMode;
use notify_debouncer_mini::new_debouncer;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Emitter};

use crate::db::Database;

use super::scan_captures_dir;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct IngestBatchEvent {
    pub ingested_count: u32,
    pub duplicate_count: u32,
    pub latest_match_id: Option<i64>,
}

/// Spawns a debounced directory watcher on `captures_dir` that emits `"captures:ingested"`.
pub fn start_capture_watcher(
    app: AppHandle,
    db: Arc<Database>,
    captures_dir: PathBuf,
) -> notify::Result<notify_debouncer_mini::Debouncer<notify::RecommendedWatcher>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut debouncer = new_debouncer(Duration::from_millis(300), tx)?;
    debouncer
        .watcher()
        .watch(&captures_dir, RecursiveMode::NonRecursive)?;

    std::thread::Builder::new()
        .name("uma-howa-capture-watcher".to_string())
        .spawn(move || {
            for res in rx {
                match res {
                    Ok(events) => {
                        let has_tt_json = events.iter().any(|ev| {
                            ev.path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .is_some_and(|n| n.starts_with("TT-") && n.ends_with(".json"))
                        });
                        if has_tt_json {
                            match scan_captures_dir(&db, &captures_dir) {
                                Ok(batch) if batch.ingested_count > 0 => {
                                    let _ = app.emit("captures:ingested", batch);
                                }
                                Ok(_) => {}
                                Err(err) => {
                                    log::warn!("Capture watcher scan error: {err}");
                                }
                            }
                        }
                    }
                    Err(err) => {
                        log::warn!("File watcher error: {err}");
                    }
                }
            }
        })
        .ok();

    Ok(debouncer)
}
