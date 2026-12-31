pub mod parser;
pub mod race_scenario;
pub mod raw;
pub mod watcher;

use std::path::{Path, PathBuf};

use crate::db::Database;
use crate::error::AppResult;

use self::parser::{IngestOutcome, ingest_tt_file};
use self::watcher::IngestBatchEvent;

/// Scans `captures_dir` in chronological filename order and ingests any unseen `TT-*.json` files.
pub fn scan_captures_dir(db: &Database, captures_dir: &Path) -> AppResult<IngestBatchEvent> {
    if !captures_dir.exists() {
        return Ok(IngestBatchEvent {
            ingested_count: 0,
            duplicate_count: 0,
            latest_match_id: None,
        });
    }

    let mut files: Vec<PathBuf> = std::fs::read_dir(captures_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("TT-") && n.ends_with(".json"))
        })
        .collect();

    files.sort();

    let mut ingested_count: u32 = 0;
    let mut duplicate_count: u32 = 0;
    let mut latest_match_id: Option<i64> = None;

    for file in files {
        match ingest_tt_file(db, &file) {
            Ok(IngestOutcome::Ingested { match_id }) => {
                ingested_count += 1;
                latest_match_id = Some(match_id);
            }
            Ok(IngestOutcome::Duplicate) => {
                duplicate_count += 1;
            }
            Ok(IngestOutcome::SkippedAlreadyScanned) => {}
            Ok(IngestOutcome::Invalid(reason)) => {
                log::warn!("Skipped invalid TT file {}: {reason}", file.display());
            }
            Err(err) => {
                log::warn!("Failed to ingest {}: {err}", file.display());
            }
        }
    }

    Ok(IngestBatchEvent {
        ingested_count,
        duplicate_count,
        latest_match_id,
    })
}
