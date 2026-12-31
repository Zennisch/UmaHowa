use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};
use tauri_specta::{Builder, collect_commands};

use crate::analytics::dto::{
    AppDataStatusDto, PlaybookStyleFilter, SampleWindow, SnapshotDiffDto, SquadOverviewDto,
    UmaDeepDiveDto,
};
use crate::catalog::CatalogStore;
use crate::catalog::formatter::{SkillHoverDto, format_skill_hover};
use crate::catalog::models::{CatalogSyncStatusDto, IconKind};
use crate::catalog::sync::{ensure_icon_cached, sync_catalog_from_hub};
use crate::db::Database;
use crate::ingest::scan_captures_dir;
use crate::ingest::watcher::IngestBatchEvent;
use crate::paths::AppPaths;

pub struct AppState {
    pub db: Arc<Database>,
    pub catalog: Arc<CatalogStore>,
    pub paths: AppPaths,
    pub hub_base_url: String,
    pub http: reqwest::Client,
}

#[tauri::command]
#[specta::specta]
pub fn get_squad_overview(
    state: State<'_, AppState>,
    window: SampleWindow,
) -> Result<SquadOverviewDto, String> {
    crate::analytics::get_squad_overview(&state.db, &state.catalog, window).map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub fn get_uma_deep_dive(
    state: State<'_, AppState>,
    trained_chara_id: i64,
    distance_type: u8,
    playbook_filter: PlaybookStyleFilter,
) -> Result<UmaDeepDiveDto, String> {
    crate::analytics::get_uma_deep_dive(
        &state.db,
        &state.catalog,
        trained_chara_id,
        distance_type,
        playbook_filter,
    )
    .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub fn compare_snapshots(
    state: State<'_, AppState>,
    current_id: i64,
    compare_id: i64,
    distance_type: u8,
) -> Result<SnapshotDiffDto, String> {
    crate::analytics::compare_snapshots(
        &state.db,
        &state.catalog,
        current_id,
        compare_id,
        distance_type,
    )
    .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub fn get_skill_hover(state: State<'_, AppState>, skill_id: u32) -> Result<SkillHoverDto, String> {
    format_skill_hover(&state.catalog, skill_id).map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn resolve_asset_icon(
    state: State<'_, AppState>,
    kind: IconKind,
    id: u32,
) -> Result<Option<String>, String> {
    let path = ensure_icon_cached(
        &state.http,
        &state.hub_base_url,
        &state.paths,
        &state.catalog,
        kind,
        id,
    )
    .await;
    Ok(path.map(|p| p.display().to_string()))
}

#[tauri::command]
#[specta::specta]
pub async fn sync_catalog_now(state: State<'_, AppState>) -> Result<CatalogSyncStatusDto, String> {
    sync_catalog_from_hub(
        &state.http,
        &state.hub_base_url,
        &state.paths,
        &state.catalog,
    )
    .await
    .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub fn rescan_captures(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<IngestBatchEvent, String> {
    let batch = scan_captures_dir(&state.db, &state.paths.captures_dir).map_err(String::from)?;
    if batch.ingested_count > 0 {
        let _ = app.emit("captures:ingested", batch.clone());
    }
    Ok(batch)
}

#[tauri::command]
#[specta::specta]
pub fn get_app_data_status(state: State<'_, AppState>) -> Result<AppDataStatusDto, String> {
    crate::analytics::get_app_data_status(&state.db, &state.catalog, &state.paths)
        .map_err(Into::into)
}

pub fn build_specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new().commands(collect_commands![
        get_squad_overview,
        get_uma_deep_dive,
        compare_snapshots,
        get_skill_hover,
        resolve_asset_icon,
        sync_catalog_now,
        rescan_captures,
        get_app_data_status,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use specta_typescript::{BigIntExportBehavior, Typescript};

    #[test]
    fn export_typescript_bindings() {
        let out_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts");
        build_specta_builder()
            .export(
                Typescript::default()
                    .bigint(BigIntExportBehavior::Number)
                    .header("// @ts-nocheck\n"),
                &out_path,
            )
            .expect("Failed to export TypeScript bindings");
        assert!(out_path.exists());
    }
}
