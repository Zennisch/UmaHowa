pub mod pe_check;
pub mod release;
pub mod runtime_files;
pub mod steam;
pub mod win32_guard;

use std::path::PathBuf;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::db::Database;
use crate::db::settings::{KEY_HOWA_CONSENT_ACCEPTED_AT, load_app_settings, set_setting};
use crate::error::{AppError, AppResult};
use crate::paths::AppPaths;

use pe_check::{DllOwnership, detect_hachimi_coexistence, inspect_version_dll};
use release::{download_and_verify_dll, fetch_latest_howa_release};
use runtime_files::{ensure_howa_config, read_howa_status};
use steam::{GameDirSource, resolve_game_dir};
use win32_guard::{SacProbeResult, is_game_process_running, run_sac_preflight_probe};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum InstallStateKind {
    Installed,
    NotInstalled,
    ThirdPartyBlocked,
    GameNotFound,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct HowaStatusDto {
    pub install_state: InstallStateKind,
    pub game_dir: Option<String>,
    pub game_dir_source: String,
    pub installed_version: Option<String>,
    pub third_party_product: Option<String>,
    pub hachimi_detected: bool,
    pub game_running: bool,
    pub runtime_state: Option<String>,
    pub runtime_degraded_reason: Option<String>,
    pub runtime_captures_count: Option<u32>,
    pub runtime_last_capture_at: Option<String>,
    pub sac_status: String,
    pub sac_message: String,
    pub captures_dir: String,
    pub logs_dir: Option<String>,
    pub consent_accepted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct InstallHowaInput {
    pub accept_consent: bool,
    pub force_reinstall: bool,
}

/// Inspects the current Howa installation, Steam directory, PE ownership, and live `status.json`.
pub fn inspect_howa_status(db: &Database, paths: &AppPaths) -> AppResult<HowaStatusDto> {
    let settings = load_app_settings(db)?;
    let resolved = resolve_game_dir(&settings.game_dir_override);
    let game_running = is_game_process_running();

    let source_label = match resolved.source {
        GameDirSource::Override => "override",
        GameDirSource::SteamVdf => "steam_vdf",
        GameDirSource::NotFound => "not_found",
    }
    .to_string();

    let Some(game_dir) = resolved.path else {
        return Ok(HowaStatusDto {
            install_state: InstallStateKind::GameNotFound,
            game_dir: None,
            game_dir_source: source_label,
            installed_version: None,
            third_party_product: None,
            hachimi_detected: false,
            game_running,
            runtime_state: None,
            runtime_degraded_reason: None,
            runtime_captures_count: None,
            runtime_last_capture_at: None,
            sac_status: "pending".to_string(),
            sac_message: "Locate UmamusumePrettyDerby.exe to enable pre-flight checks.".to_string(),
            captures_dir: paths.captures_dir.to_string_lossy().to_string(),
            logs_dir: None,
            consent_accepted: settings.howa_consent_accepted,
        });
    };

    let dll_path = game_dir.join("version.dll");
    let ownership = inspect_version_dll(&dll_path);
    let hachimi_detected = detect_hachimi_coexistence(&game_dir);
    let status_snap = read_howa_status(&game_dir);
    let logs_dir = game_dir.join("howa").to_string_lossy().to_string();

    let (install_state, installed_version, third_party_product) = match ownership {
        DllOwnership::NotPresent => (InstallStateKind::NotInstalled, None, None),
        DllOwnership::Howa { version } => {
            let clean_ver = status_snap
                .as_ref()
                .map(|s| s.howa_version.clone())
                .or(version)
                .map(|v| {
                    // Trim trailing ".0" from Windows 4-part FileVersion if present (e.g. "0.1.0.0" -> "0.1.0")
                    let parts: Vec<&str> = v.split('.').collect();
                    if parts.len() == 4 && parts[3] == "0" {
                        parts[..3].join(".")
                    } else {
                        v
                    }
                });
            (InstallStateKind::Installed, clean_ver, None)
        }
        DllOwnership::ThirdParty { product_name } => {
            (InstallStateKind::ThirdPartyBlocked, None, product_name)
        }
        DllOwnership::Unreadable { reason } => {
            (InstallStateKind::ThirdPartyBlocked, None, Some(reason))
        }
    };

    // Run non-executing SAC check on installed Howa DLL when present
    let (sac_status, sac_message) = if matches!(install_state, InstallStateKind::Installed) {
        match run_sac_preflight_probe(&dll_path) {
            SacProbeResult::Passed => (
                "passed".to_string(),
                "Pre-flight DLL probe passed (no OS block)".to_string(),
            ),
            SacProbeResult::BlockedBySac { message, .. } => ("blocked".to_string(), message),
            SacProbeResult::OtherError { message, .. } => ("warning".to_string(), message),
        }
    } else {
        (
            "ready".to_string(),
            "Pre-flight probe runs automatically during install".to_string(),
        )
    };

    Ok(HowaStatusDto {
        install_state,
        game_dir: Some(game_dir.to_string_lossy().to_string()),
        game_dir_source: source_label,
        installed_version,
        third_party_product,
        hachimi_detected,
        game_running,
        runtime_state: status_snap.as_ref().map(|s| s.state.clone()),
        runtime_degraded_reason: status_snap.as_ref().and_then(|s| s.degraded_reason.clone()),
        runtime_captures_count: status_snap.as_ref().map(|s| s.captures_count as u32),
        runtime_last_capture_at: status_snap.and_then(|s| s.last_capture_at),
        sac_status,
        sac_message,
        captures_dir: paths.captures_dir.to_string_lossy().to_string(),
        logs_dir: Some(logs_dir),
        consent_accepted: settings.howa_consent_accepted,
    })
}

/// Concise tray status string derived from `HowaStatusDto`.
pub fn format_tray_howa_label(status: &HowaStatusDto) -> String {
    match status.install_state {
        InstallStateKind::Installed => {
            let ver = status.installed_version.as_deref().unwrap_or("installed");
            match status.runtime_state.as_deref() {
                Some("degraded") => format!("Howa v{ver} (Degraded)"),
                Some("aborted") => format!("Howa v{ver} (Paused)"),
                _ => format!("Howa v{ver} (Ready)"),
            }
        }
        InstallStateKind::NotInstalled => "Howa: Not Installed".to_string(),
        InstallStateKind::ThirdPartyBlocked => "Howa: Blocked (3rd-party DLL)".to_string(),
        InstallStateKind::GameNotFound => "Howa: Game Folder Not Found".to_string(),
    }
}

/// Installs or updates `Howa` (`version.dll`) with Informed Consent, PE, SHA-256, and SAC checks.
pub async fn install_or_update_howa(
    db: &Database,
    paths: &AppPaths,
    http: &reqwest::Client,
    input: InstallHowaInput,
) -> AppResult<HowaStatusDto> {
    let settings = load_app_settings(db)?;
    if !settings.howa_consent_accepted && !input.accept_consent {
        return Err(AppError::Howa(
            "Informed consent must be accepted before installing Howa.".to_string(),
        ));
    }

    if is_game_process_running() {
        return Err(AppError::Howa(
            "UmamusumePrettyDerby.exe is currently running. Please close the game before modifying version.dll.".to_string(),
        ));
    }

    let resolved = resolve_game_dir(&settings.game_dir_override);
    let game_dir = resolved.path.ok_or_else(|| {
        AppError::Howa(
            "Game installation folder not found. Please locate UmamusumePrettyDerby.exe via Browse...".to_string(),
        )
    })?;

    let target_dll = game_dir.join("version.dll");
    match inspect_version_dll(&target_dll) {
        DllOwnership::ThirdParty { product_name } => {
            let label = product_name.unwrap_or_else(|| "Unknown DLL".to_string());
            return Err(AppError::Howa(format!(
                "Refusing to overwrite existing third-party version.dll ({label}). Remove it manually first."
            )));
        }
        DllOwnership::Unreadable { reason } => {
            return Err(AppError::Howa(format!(
                "Existing version.dll could not be verified ({reason}). Refusing to overwrite."
            )));
        }
        DllOwnership::Howa { .. } | DllOwnership::NotPresent => {}
    }

    let current_status = inspect_howa_status(db, paths)?;
    let release =
        fetch_latest_howa_release(http, current_status.installed_version.as_deref()).await?;

    if !input.force_reinstall
        && matches!(current_status.install_state, InstallStateKind::Installed)
        && !release.update_available
    {
        ensure_howa_config(&game_dir)?;
        return inspect_howa_status(db, paths);
    }

    let staging_dir: PathBuf = paths.cache_dir.join("howa").join("staging");
    let staged_dll = download_and_verify_dll(http, &release, &staging_dir).await?;

    // Verify PE ownership of downloaded binary
    if !matches!(inspect_version_dll(&staged_dll), DllOwnership::Howa { .. }) {
        let _ = std::fs::remove_file(&staged_dll);
        return Err(AppError::Howa(
            "Downloaded version.dll failed PE ownership verification (ProductName != Howa)."
                .to_string(),
        ));
    }

    // Non-executing Smart App Control pre-flight probe
    match run_sac_preflight_probe(&staged_dll) {
        SacProbeResult::Passed => {}
        SacProbeResult::BlockedBySac { message, .. } => {
            let _ = std::fs::remove_file(&staged_dll);
            return Err(AppError::Howa(format!(
                "{message} Smart App Control is blocking unsigned DLLs on this PC."
            )));
        }
        SacProbeResult::OtherError { message, .. } => {
            let _ = std::fs::remove_file(&staged_dll);
            return Err(AppError::Howa(message));
        }
    }

    // Copy to temp file in game_dir then atomic rename, cleaning up staging/temp on any error
    let game_tmp = game_dir.join("version.dll.howa_tmp");
    if let Err(err) = std::fs::copy(&staged_dll, &game_tmp) {
        let _ = std::fs::remove_file(&game_tmp);
        let _ = std::fs::remove_file(&staged_dll);
        return Err(AppError::Io(err));
    }
    if let Err(err) = std::fs::rename(&game_tmp, &target_dll) {
        let _ = std::fs::remove_file(&game_tmp);
        let _ = std::fs::remove_file(&staged_dll);
        return Err(AppError::Io(err));
    }
    let _ = std::fs::remove_file(&staged_dll);

    if !settings.howa_consent_accepted && input.accept_consent {
        set_setting(db, KEY_HOWA_CONSENT_ACCEPTED_AT, &Utc::now().to_rfc3339())?;
    }

    ensure_howa_config(&game_dir)?;
    inspect_howa_status(db, paths)
}

/// Safely removes `version.dll` only if it is verified to belong to `Howa`.
pub fn remove_howa(db: &Database, paths: &AppPaths) -> AppResult<HowaStatusDto> {
    if is_game_process_running() {
        return Err(AppError::Howa(
            "UmamusumePrettyDerby.exe is currently running. Please close the game before removing Howa.".to_string(),
        ));
    }

    let settings = load_app_settings(db)?;
    let game_dir = resolve_game_dir(&settings.game_dir_override)
        .path
        .ok_or_else(|| AppError::Howa("Game installation folder not found.".to_string()))?;

    let target_dll = game_dir.join("version.dll");
    match inspect_version_dll(&target_dll) {
        DllOwnership::NotPresent => {}
        DllOwnership::Howa { .. } => {
            std::fs::remove_file(&target_dll)?;
        }
        DllOwnership::ThirdParty { product_name } => {
            let label = product_name.unwrap_or_else(|| "Unknown DLL".to_string());
            return Err(AppError::Howa(format!(
                "Refusing to delete third-party version.dll ({label})."
            )));
        }
        DllOwnership::Unreadable { reason } => {
            return Err(AppError::Howa(format!(
                "Refusing to delete unverified version.dll ({reason})."
            )));
        }
    }

    inspect_howa_status(db, paths)
}
