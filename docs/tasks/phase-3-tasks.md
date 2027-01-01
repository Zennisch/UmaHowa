# Phase 3 Implementation Tasks — 1-Click Howa Manager, Settings Modal & System Tray

> **Spec**: [phase-3-howa-manager-settings-tray.md](../specs/phase-3-howa-manager-settings-tray.md)  
> **Plan**: [phase-3-implementation-plan.md](../plans/phase-3-implementation-plan.md)

---

## 1. Dependencies & Capabilities
- [x] **T3.1** Update `src-tauri/Cargo.toml`: enable `tauri` `tray-icon` feature; add `tauri-plugin-dialog`, `tauri-plugin-single-instance`, `pelite`, and Windows-only `winreg` + `windows-sys`.
- [x] **T3.2** Install `@tauri-apps/plugin-dialog` in `package.json` and add `"dialog:default"` to `src-tauri/capabilities/default.json`.

## 2. Persistent Settings (SQLite Migration & CRUD)
- [x] **T3.3** Create `src-tauri/migrations/002_app_settings.sql` (`app_settings` table) and register migration #2 in `src-tauri/src/db/mod.rs`.
- [x] **T3.4** Implement `src-tauri/src/db/settings.rs` (`AppSettingsRecord`, `load_app_settings`, `update_app_settings`, `set_setting`, `get_setting`) and update `catalog/sync.rs` to persist `catalog_last_synced_at`.

## 3. 1-Click Howa Manager Backend (`src-tauri/src/howa_manager/`)
- [x] **T3.5** Implement `steam.rs`: Windows Registry Steam path lookup, `libraryfolders.vdf` parser, `UmamusumePrettyDerby.exe` validation.
- [x] **T3.6** Implement `pe_check.rs`: pure-Rust `pelite` version resource inspection (`ProductName == "Howa"` vs `ThirdParty` vs `NotPresent`) and `Hachimi Edge` coexistence detection.
- [x] **T3.7** Implement `win32_guard.rs`: `is_game_process_running()` (`CreateToolhelp32Snapshot`) and `run_sac_preflight_probe()` (`LoadLibraryExW` with `DONT_RESOLVE_DLL_REFERENCES`, detecting error `4551`).
- [x] **T3.8** Implement `release.rs`: GitHub Releases (`Zennisch/Howa`) latest release query, `SHA256SUMS.txt` parser, staged download + mandatory `SHA-256` verification.
- [x] **T3.9** Implement `runtime_files.rs` & `mod.rs`: `howa/config.json` atomic sync, `howa/status.json` reader, Informed Consent backend guard, atomic install/update/reinstall/remove orchestration.

## 4. System Tray, Single Instance & Commands
- [x] **T3.10** Implement `src-tauri/src/tray.rs` (`TrayState`, tray icon + context menu, left-click restore, `show_or_recreate_main_window`, `update_tray_howa_label`).
- [x] **T3.11** Wire `tauri-plugin-single-instance`, `tauri-plugin-dialog`, tray setup, and Low-RAM `ExitRequested` (`close_behavior == "tray"`) lifecycle in `src-tauri/src/lib.rs`.
- [x] **T3.12** Register all 9 Phase 3 Tauri commands in `src-tauri/src/commands.rs` (`get_app_settings`, `update_app_settings`, `get_howa_status`, `check_howa_updates`, `install_or_update_howa`, `remove_howa`, `sync_catalog_now`, `open_captures_folder`, `open_howa_logs_folder`) and regenerate `src/bindings.ts`.

## 5. Frontend — Settings Modal (Option A) & Top Bar
- [x] **T3.13** Upgrade `src/hooks/useConditionMode.tsx` to hydrate from and persist to SQLite (`get_app_settings` / `update_app_settings`) with `localStorage` instant fallback.
- [x] **T3.14** Create `src/features/settings/useSettingsQueries.ts` React Query hooks for settings, Howa status/updates/install/remove, and catalog sync.
- [x] **T3.15** Implement `SettingsModal.tsx` (760px centered dialog, 204px Left Rail + diagnostics footer, 556px content pane, Escape/backdrop handling).
- [x] **T3.16** Implement `HowaIntegrationTab.tsx` (Installed/Update/Not Installed + Informed Consent/Error states, Steam VDF path + `Browse...`, 2-col Safety Checks, `Open Captures` / `Open Logs`).
- [x] **T3.17** Implement `PreferencesTab.tsx` (`Skill Condition Display`, `Close Window Behavior`, `Game Data & Skill Catalog` + `Sync Now`).
- [x] **T3.18** Wire live `Howa` status pill in `TopCompanionBar.tsx` and Settings trigger in `DrillDownBar.tsx` via `App.tsx`.

## 6. Testing & Visual QA (Exit Gate)
- [x] **T3.19** Write Rust unit/integration tests for `002_app_settings`, VDF parsing, `SHA256SUMS.txt` verification, `config.json`/`status.json` serde, and PE ownership check.
- [x] **T3.20** Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, `pnpm exec tsc --noEmit`, `pnpm build`.
- [x] **T3.21** Run live visual & interactive QA via `tauri` MCP on both Settings Modal tabs (`Howa Integration` & `Preferences`), verifying parity with OpenPencil Option A and zero console errors.
