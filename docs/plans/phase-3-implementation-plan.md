# Phase 3 Implementation Plan — 1-Click Howa Manager, Settings Modal & System Tray

> **Spec Reference**: [phase-3-howa-manager-settings-tray.md](../specs/phase-3-howa-manager-settings-tray.md)  
> **Branch Strategy**: Create `feature/phase-3-howa-manager-tray` from current HEAD (after SDD docs commit)  
> **Design Contract**: OpenPencil `UmaHowa v2` → **Option A (`Settings Modal — Centered Dialog`, 760px)**

---

## 1. Crate & Package Additions

### Rust (`src-tauri/Cargo.toml`)
- Enable `tray-icon` feature on `tauri = { version = "2", features = ["protocol-asset", "tray-icon"] }`.
- Add `tauri-plugin-dialog = "2"` (native folder picker for Game Installation Folder).
- Add `tauri-plugin-single-instance = "2"` (prevent duplicate instances, focus/recreate window).
- Add `pelite = "0.10"` (pure-Rust, read-only PE version resource parser for `version.dll` ownership check).
- Add Windows-only (`[target.'cfg(target_os = "windows")'.dependencies]`):
  - `winreg = "0.55"` (read Steam registry keys `HKCU`/`HKLM`).
  - `windows-sys = { version = "0.59", features = ["Win32_Foundation", "Win32_System_LibraryLoader", "Win32_System_Diagnostics_ToolHelp"] }` (SAC Pre-Flight `LoadLibraryExW(..., DONT_RESOLVE_DLL_REFERENCES)` + running `UmamusumePrettyDerby.exe` process check).

### Frontend (`package.json`) & Capabilities (`src-tauri/capabilities/default.json`)
- Add `@tauri-apps/plugin-dialog` via `pnpm add @tauri-apps/plugin-dialog`.
- Add `"dialog:default"` to `src-tauri/capabilities/default.json`.

---

## 2. Backend Architecture (Rust)

### Stage A — Persistent Settings (`002_app_settings.sql` & `src-tauri/src/db/settings.rs`)
1. Add `src-tauri/migrations/002_app_settings.sql` creating `app_settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at INTEGER NOT NULL)` and register it in `db/mod.rs` (`rusqlite_migration::Migrations`).
2. Implement `db/settings.rs` with strongly typed `AppSettingsRecord`, `get_setting`, `set_setting`, `load_app_settings`, and `save_app_settings` (with validation for `skill_condition_mode` and `close_behavior`).
3. Update `catalog/sync.rs` so successful hub syncs persist `catalog_last_synced_at` (RFC3339) into `app_settings`.

### Stage B — 1-Click Howa Manager (`src-tauri/src/howa_manager/`)
Modularize into clean, unit-testable submodules:
- `mod.rs`: Public DTOs (`HowaStatusDto`, `HowaReleaseInfoDto`, `InstallHowaInput`, `DllOwnership`, `SacProbeStatus`, `CoexistenceInfo`), `HowaManagerError` variants mapped into `AppError`, and top-level orchestration (`inspect_howa_status`, `install_or_update_howa`, `remove_howa`).
- `steam.rs`:
  - `parse_library_folders_vdf(vdf_text: &str) -> Vec<PathBuf>` (pure function, thoroughly unit-tested).
  - `detect_steam_game_dir() -> Option<PathBuf>` (Windows Registry `SteamPath` / `InstallPath` + `C:\Program Files (x86)\Steam` fallback → `libraryfolders.vdf` → check `steamapps\common\UmamusumePrettyDerby\UmamusumePrettyDerby.exe`).
  - `validate_game_dir(dir: &Path) -> bool`.
- `pe_check.rs`:
  - `inspect_version_dll(path: &Path) -> DllOwnership` using `pelite::PeFile` resource version info (`ProductName`, `FileVersion`). Classifies `NotPresent`, `Howa { version }`, `ThirdParty { product_name }`, `Unreadable`.
  - `detect_hachimi_coexistence(game_dir: &Path) -> bool` (checks `winhttp.dll` or `hachimi/` directory).
- `win32_guard.rs` (`#[cfg(windows)]` + non-Windows stub):
  - `is_game_process_running() -> bool` (`CreateToolhelp32Snapshot` scanning for `UmamusumePrettyDerby.exe`, case-insensitive).
  - `run_sac_preflight_probe(staged_dll: &Path) -> SacProbeResult` (`LoadLibraryExW` with `DONT_RESOLVE_DLL_REFERENCES`, immediate `FreeLibrary`, detects `ERROR_SYSTEM_INTEGRITY_POLICY_VIOLATION == 4551`).
- `release.rs`:
  - `fetch_latest_howa_release(http: &reqwest::Client) -> Result<HowaReleaseInfoDto>` (queries `https://api.github.com/repos/Zennisch/Howa/releases/latest`, locates `version.dll` + `SHA256SUMS.txt` asset URLs).
  - `parse_sha256sums(text: &str, filename: &str) -> Option<String>` (pure function, unit-tested).
  - `download_and_verify_dll(...) -> Result<PathBuf>` (streams into `%LOCALAPPDATA%\UmaHowa\cache\howa\staging\`, verifies `sha2::Sha256`, rejects & cleans up on mismatch).
- `runtime_files.rs`:
  - Serde structs for `howa/config.json` (`HowaConfigV1`) and `howa/status.json` (`HowaStatusSnapshotV1` matching `Howa v0.1.0`).
  - `ensure_howa_config(game_dir: &Path)` (atomic write only if missing/unparseable, preserving valid user edits).
  - `read_howa_status(game_dir: &Path) -> Option<HowaStatusSnapshotV1>`.

### Stage C — System Tray, Single Instance & Low-RAM Lifecycle (`src-tauri/src/tray.rs` & `lib.rs`)
1. Create `src-tauri/src/tray.rs`:
   - `TrayState { is_quitting: AtomicBool, status_item: Mutex<Option<MenuItem<Wry>>> }`.
   - `setup_system_tray(app: &App) -> tauri::Result<()>` building menu (`Show UmaHowa`, separator, `Howa: <status>` disabled item, `Open Captures Folder`, separator, `Quit UmaHowa`), left-click restore, and right-click menu.
   - `show_or_recreate_main_window(app: &AppHandle)` using `WebviewWindowBuilder::from_config` when `"main"` was destroyed.
   - `update_tray_howa_label(app: &AppHandle, label: &str)` called whenever `get_howa_status` / install / remove completes.
2. Update `src-tauri/src/lib.rs`:
   - Register `tauri-plugin-single-instance` first (callback calls `show_or_recreate_main_window`).
   - Register `tauri-plugin-dialog`.
   - Switch `.run(...)` to `.build(...)?.run(|app_handle, event| ...)` to handle `RunEvent::ExitRequested`: if `!tray_state.is_quitting()` and `close_behavior == "tray"`, call `api.prevent_exit()`.
   - Also keep `notify` watcher + `AppState` alive while window is destroyed.

### Stage D — Tauri Commands & Specta Bindings (`src-tauri/src/commands.rs`)
Register all 9 new Phase 3 commands in `build_specta_builder()` and run `cargo test` / dev export to regenerate `src/bindings.ts`:
- `get_app_settings`, `update_app_settings`
- `get_howa_status`, `check_howa_updates`, `install_or_update_howa`, `remove_howa`
- `sync_catalog_now`, `open_captures_folder`, `open_howa_logs_folder`

---

## 3. Frontend Architecture (React + Tailwind CSS v4)

### Stage E — Settings State & Synced Condition Mode
1. Update `src/hooks/useConditionMode.tsx` so it hydrates from `commands.getAppSettings()` on startup and persists changes via `commands.updateAppSettings({ skill_condition_mode })` (with `localStorage` as instant fallback so there is zero flash on boot).
2. Create `src/features/settings/useSettingsQueries.ts` wrapping React Query hooks (`useAppSettings`, `useHowaStatus`, `useUpdateSettings`, `useCheckHowaUpdates`, `useInstallOrUpdateHowa`, `useRemoveHowa`, `useSyncCatalogNow`).

### Stage F — Settings Modal (Option A — Centered Dialog `760px`)
Create `src/features/settings/`:
- `SettingsModal.tsx`: Centered `760px` modal shell with backdrop blur, `Escape` / outside-click close guard (locked during active install), Left Rail (`204px`: header, `Howa Integration` tab with live dot, `Preferences` tab, footer diagnostics `Catalog` + `Matches DB`), and `556px` content pane.
- `HowaIntegrationTab.tsx`:
  - Live Runtime Status Card (Installed & Ready / Update Available / Not Installed + inline Informed Consent checkbox / Blocked & Error remediation banners).
  - Game Installation Folder card (`JetBrains Mono` path, Steam VDF / Custom badge, `Browse...` via `@tauri-apps/plugin-dialog`, 2-column `Hachimi Coexistence` & `Smart App Control` cards).
  - Quick Folders row (`%LOCALAPPDATA%\UmaHowa\captures`, `Open Captures`, `Open Logs`).
- `PreferencesTab.tsx`:
  - `Skill Condition Display` (`Natural` | `Raw DSL`).
  - `Close Window Behavior` (`System Tray` | `Quit App`).
  - `Game Data & Skill Catalog` (source + relative last-sync timestamp + `Sync Now`).

### Stage G — Top Bar Integration (`App.tsx`, `TopCompanionBar.tsx`, `DrillDownBar.tsx`)
- Lift `settingsOpen` state (and initial tab) into `App.tsx` so Settings Modal can be opened from both Screen 1 (`TopCompanionBar` live `Howa` pill) and Screen 2 (`DrillDownBar` compact settings/Howa button).
- Replace static `Howa` pill in `TopCompanionBar` with live status indicator bound to `useHowaStatus()`.

---

## 4. Verification & QA Plan
1. **Rust Unit & Integration Tests**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` (adding tests for `002_app_settings`, VDF parser, `SHA256SUMS` verifier, `config.json`/`status.json` serde, and PE ownership classification).
2. **TypeScript & Vite Build**: `pnpm exec tsc --noEmit` & `pnpm build`.
3. **Live Visual & Interactive QA via `tauri` MCP**:
   - Launch `pnpm tauri dev`, connect `tauri` MCP, verify zero console errors.
   - Click Top Bar `Howa` pill → capture screenshot of **Tab 1 (`Howa Integration`)** and **Tab 2 (`Preferences`)** and verify parity with OpenPencil Option A (`760px`).
   - Test `Natural` ↔ `Raw DSL` sync between Settings Modal and `SkillHoverTooltip`.
   - Test `Close Window Behavior` toggle persistence and `Sync Now` catalog refresh.
