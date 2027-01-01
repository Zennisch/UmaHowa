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
use crate::db::settings::{
    AppSettingsDto, KEY_CATALOG_LAST_SYNCED_AT, UpdateAppSettingsInput, apply_settings_update,
    load_app_settings, set_setting,
};
use crate::howa_manager::release::{HowaReleaseInfoDto, fetch_latest_howa_release};
use crate::howa_manager::{
    HowaStatusDto, InstallHowaInput, format_tray_howa_label, inspect_howa_status,
    install_or_update_howa as run_install_or_update_howa, remove_howa as run_remove_howa,
};
use crate::ingest::scan_captures_dir;
use crate::ingest::watcher::IngestBatchEvent;
use crate::paths::AppPaths;
use crate::tray::update_tray_howa_label;
use tauri_plugin_opener::OpenerExt;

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
    let dto = sync_catalog_from_hub(
        &state.http,
        &state.hub_base_url,
        &state.paths,
        &state.catalog,
    )
    .await
    .map_err(String::from)?;
    let _ = set_setting(
        &state.db,
        KEY_CATALOG_LAST_SYNCED_AT,
        &chrono::Utc::now().to_rfc3339(),
    );
    Ok(dto)
}

#[tauri::command]
#[specta::specta]
pub fn get_app_settings(state: State<'_, AppState>) -> Result<AppSettingsDto, String> {
    load_app_settings(&state.db).map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub fn update_app_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    input: UpdateAppSettingsInput,
) -> Result<AppSettingsDto, String> {
    let updated = apply_settings_update(&state.db, input).map_err(String::from)?;
    if let Ok(status) = inspect_howa_status(&state.db, &state.paths) {
        update_tray_howa_label(&app, &format_tray_howa_label(&status));
    }
    Ok(updated)
}

#[tauri::command]
#[specta::specta]
pub fn get_howa_status(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HowaStatusDto, String> {
    let status = inspect_howa_status(&state.db, &state.paths).map_err(String::from)?;
    update_tray_howa_label(&app, &format_tray_howa_label(&status));
    Ok(status)
}

#[tauri::command]
#[specta::specta]
pub async fn check_howa_updates(state: State<'_, AppState>) -> Result<HowaReleaseInfoDto, String> {
    let status = inspect_howa_status(&state.db, &state.paths).map_err(String::from)?;
    fetch_latest_howa_release(&state.http, status.installed_version.as_deref())
        .await
        .map_err(Into::into)
}

#[tauri::command]
#[specta::specta]
pub async fn install_or_update_howa(
    app: AppHandle,
    state: State<'_, AppState>,
    input: InstallHowaInput,
) -> Result<HowaStatusDto, String> {
    let status = run_install_or_update_howa(&state.db, &state.paths, &state.http, input)
        .await
        .map_err(String::from)?;
    update_tray_howa_label(&app, &format_tray_howa_label(&status));
    Ok(status)
}

#[tauri::command]
#[specta::specta]
pub fn remove_howa(app: AppHandle, state: State<'_, AppState>) -> Result<HowaStatusDto, String> {
    let status = run_remove_howa(&state.db, &state.paths).map_err(String::from)?;
    update_tray_howa_label(&app, &format_tray_howa_label(&status));
    Ok(status)
}

#[tauri::command]
#[specta::specta]
pub fn open_captures_folder(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    std::fs::create_dir_all(&state.paths.captures_dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(
            state.paths.captures_dir.to_string_lossy().as_ref(),
            None::<&str>,
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[specta::specta]
pub fn open_howa_logs_folder(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let status = inspect_howa_status(&state.db, &state.paths).map_err(String::from)?;
    let logs_dir = status
        .logs_dir
        .ok_or_else(|| "Game installation folder not found.".to_string())?;
    std::fs::create_dir_all(&logs_dir).map_err(|e| e.to_string())?;
    app.opener()
        .open_path(&logs_dir, None::<&str>)
        .map_err(|e| e.to_string())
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
        get_app_settings,
        update_app_settings,
        get_howa_status,
        check_howa_updates,
        install_or_update_howa,
        remove_howa,
        open_captures_folder,
        open_howa_logs_folder,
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
