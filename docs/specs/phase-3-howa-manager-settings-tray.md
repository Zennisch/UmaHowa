# Phase 3 Specification — 1-Click Howa Manager, Settings Modal & System Tray

> **Status**: Draft (Awaiting Approval)  
> **Project**: `UmaHowa v2` (`D:\05_Project\uma-howa`)  
> **Target Runtime**: Tauri v2 + Rust (Edition 2024) + React 19 + Tailwind CSS v4  
> **Design Contract**: OpenPencil `UmaHowa v2 — Tactical Squad Concept` → **Option A (`Settings Modal — Centered Dialog`, 760px)**  
> **Companion DLL Contract**: `Zennisch/Howa` (`v0.1.0+`, `version.dll` proxy + `howa/config.json` + `howa/status.json`)

---

## 1. Goals & Scope

Phase 3 turns `UmaHowa` from an analytics viewer into a self-contained, zero-friction desktop companion by integrating lifecycle management for **`Howa`**, a **Low-RAM System Tray** mode, and a unified **Settings Modal** (`Option A`).

### In Scope
1. **Persistent App Settings (`app_settings`)**: SQLite-backed preferences (`skill_condition_mode`, `close_behavior`, `game_dir_override`, `howa_consent_accepted_at`, `catalog_last_synced_at`) synced across Rust backend and React frontend.
2. **1-Click Howa Manager (`src-tauri/src/howa_manager/`)**:
   - Steam VDF auto-discovery + manual folder browse (`tauri-plugin-dialog`).
   - Safe PE version resource inspection (`ProductName == "Howa"`) to prevent overwriting or deleting third-party `version.dll` loaders, plus `Hachimi Edge` coexistence detection.
   - Informed Consent gate before first-time DLL installation.
   - GitHub Releases (`Zennisch/Howa`) download + mandatory `SHA-256` verification against `SHA256SUMS.txt`.
   - Windows **Smart App Control (SAC)** pre-flight load probe (`LoadLibraryExW` with `DONT_RESOLVE_DLL_REFERENCES`).
   - Running-game guard (`UmamusumePrettyDerby.exe` process check), atomic install/update/reinstall/remove, `howa/config.json` synchronization, live `howa/status.json` telemetry, and quick folder launchers (`Open Captures`, `Open Logs`).
3. **System Tray & Low-RAM `Close-to-Tray`**:
   - Tauri `tray-icon` + `tauri-plugin-single-instance`.
   - Destroying the `main` WebView2 window when closing to tray (`RAM < 25 MB`) while keeping the Rust capture watcher & SQLite DB alive in the background, and recreating the window on tray click or second-instance launch.
4. **Settings Modal UI (Option A — Centered Dialog, `760px`)**:
   - Left Navigation Rail (`Howa Integration`, `Preferences`, live `Catalog` & `Matches DB` footer diagnostics) + Right Content Area (`556px`).
   - Live `Howa` status pill in `TopCompanionBar` that opens the Settings Modal directly.
   - Synced `Skill Condition Display` (`Natural` / `Raw DSL`), `Close Window Behavior` (`System Tray` / `Quit App`), and manual `Sync Now` for the catalog.

### Out of Scope (Deferred)
- **CI/CD & Private-to-Public Release Workflows**: Deferred to a dedicated release phase per user request.
- **TP/RP OS Notifications & Uma Roster**: Deferred to Phase 4.
- **Custom Captures Directory Relocation / Migration**: Captures remain at `%LOCALAPPDATA%\UmaHowa\captures\Team trials` in Phase 3 (read-only display + `Open Captures` button).

---

## 2. Architecture & Data Contracts

### 2.1 SQLite Migration `002_app_settings.sql`
Add a lightweight key-value table in `src-tauri/migrations/002_app_settings.sql`:

```sql
CREATE TABLE IF NOT EXISTS app_settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL,
    updated_at  INTEGER NOT NULL
);
```

| Key | Allowed Values | Default | Notes |
| --- | --- | --- | --- |
| `skill_condition_mode` | `"natural"` \| `"raw"` | `"natural"` | Synced with `SkillHoverTooltip` toggle & `Preferences` tab |
| `close_behavior` | `"tray"` \| `"quit"` | `"tray"` | Controls `CloseRequested` / `ExitRequested` lifecycle |
| `game_dir_override` | Absolute path string | `""` (empty = auto-detect) | Persisted when user picks folder via `Browse...` |
| `howa_consent_accepted_at` | RFC3339 timestamp | `""` (not accepted) | Required before first-time Howa install |
| `catalog_last_synced_at` | RFC3339 timestamp | `""` | Updated whenever `sync_catalog_from_hub` succeeds |

### 2.2 Howa v0.1.0 Integration Contract
Aligned strictly with `Zennisch/Howa` (`v0.1.0`):

- **Installed DLL path**: `<GameDir>\version.dll` (next to `UmamusumePrettyDerby.exe`).
- **PE Ownership Signature** (compiled via `tauri-winres` in `Howa`):
  - `ProductName == "Howa"`
  - `OriginalFilename == "version.dll"`
  - Parsed in pure Rust via `pelite` (read-only PE resource parsing, zero unsafe Win32 FFI for version lookup).
- **Config file**: `<GameDir>\howa\config.json`
  ```json
  {
    "schema_version": 1,
    "enabled": true,
    "output_dir": null,
    "modules": {
      "team_trials": true,
      "enrich_trained_chara": true
    },
    "diagnostics": true
  }
  ```
  - `UmaHowa` writes `config.json` atomically (`config.json.tmp` → rename) on install/reinstall only if missing or invalid, preserving any user customizations when valid.
- **Runtime telemetry**: `<GameDir>\howa\status.json` (`StatusSnapshot` schema v1: `howa_version`, `state` (`initializing` | `active` | `degraded` | `disabled` | `aborted`), `coexistence: { hachimi, horse_act }`, `captures_count`, `last_capture_at`, `degraded_reason`, `updated_at`).
- **Logs directory**: `<GameDir>\howa\` (`howa.log`).

### 2.3 Safety Guardrails (Hard Requirements)
1. **Steam VDF Discovery**:
   - Read Steam install path from Windows Registry (`HKCU\Software\Valve\Steam\SteamPath`, fallback `HKLM\SOFTWARE\WOW6432Node\Valve\Steam\InstallPath`, fallback `C:\Program Files (x86)\Steam`).
   - Parse `<SteamPath>\steamapps\libraryfolders.vdf` to collect all Steam library roots.
   - Check each `<Library>\steamapps\common\UmamusumePrettyDerby\UmamusumePrettyDerby.exe`.
   - Manual `Browse...` validates that `UmamusumePrettyDerby.exe` exists in the chosen folder before saving `game_dir_override`.
2. **Third-Party DLL Protection & Hachimi Coexistence**:
   - Inspect `<GameDir>\version.dll` via `pelite` before any write or delete:
     - `NotPresent` → Safe to install.
     - `Howa { version }` → Safe to update, reinstall, or remove.
     - `ThirdParty { product_name }` → **Hard block**: refuse to overwrite or delete; show clear warning banner.
   - Detect `Hachimi Edge` presence (`<GameDir>\winhttp.dll` or `<GameDir>\hachimi\`) and report coexistence status as `Safe (winhttp.dll / Cellar preserved)` since `Howa` uses `version.dll`.
3. **Informed Consent Gate**:
   - On first install (`howa_consent_accepted_at` empty), the UI presents a concise, transparent consent notice explaining:
     - `Howa` is an independent, read-only, 100% offline open-source DLL (`GPLv3`) that reads Team Trials results in memory without modifying gameplay.
     - Loading any third-party DLL may technically violate game Terms of Service; the user installs and uses it at their own discretion.
   - User must explicitly check/confirm before `install_howa` proceeds; Rust backend enforces `accept_consent == true` (or already persisted consent) and rejects unconsented install calls.
4. **SHA-256 Integrity Verification**:
   - Download `version.dll` and `SHA256SUMS.txt` from `https://api.github.com/repos/Zennisch/Howa/releases/latest` into `%LOCALAPPDATA%\UmaHowa\cache\howa\staging\`.
   - Compute `SHA-256` of staged `version.dll` and compare case-insensitively with the `version.dll` entry in `SHA256SUMS.txt`.
   - Abort and delete staged files immediately on any mismatch.
5. **Smart App Control (SAC) Pre-Flight Probe** (Windows):
   - Before copying staged `version.dll` to `<GameDir>`, call Win32 `LoadLibraryExW(staged_path, NULL, DONT_RESOLVE_DLL_REFERENCES)` and immediately `FreeLibrary` on success.
   - `DONT_RESOLVE_DLL_REFERENCES` validates Windows Code Integrity / Smart App Control **without executing `DllMain`**.
   - If `GetLastError() == 4551` (`ERROR_SYSTEM_INTEGRITY_POLICY_VIOLATION`), abort install and return `HowaError::SmartAppControlBlocked` with clear user guidance.
6. **Running-Game Guard**:
   - Before `install`, `update`, `reinstall`, or `remove`, check if `UmamusumePrettyDerby.exe` is running (via `CreateToolhelp32Snapshot` / process list).
   - If running, abort with `HowaError::GameRunning` so Windows never throws a partial `ERROR_SHARING_VIOLATION`.

---

## 3. System Tray & Low-RAM Lifecycle Contract

### 3.1 Single-Instance Behavior
- Register `tauri-plugin-single-instance` as the first plugin in `lib.rs`.
- When a second instance is launched, the existing instance immediately calls `show_or_recreate_main_window(&app)` and focuses the window.

### 3.2 Close-to-Tray (Low-RAM Architecture)
- Maintain an `AtomicBool` (`is_quitting`, default `false`) in managed Tauri state.
- **On `WindowEvent::CloseRequested`** for `"main"`:
  - Read `close_behavior` from `app_settings`.
  - If `close_behavior == "tray"` and `!is_quitting`: allow the `main` window to close/destroy (freeing WebView2's ~150–250 MB RAM) while `RunEvent::ExitRequested` intercepts exit (`api.prevent_exit()`) so the Rust process stays alive in the System Tray with **< 25 MB RAM**.
  - If `close_behavior == "quit"` or `is_quitting`: allow normal app exit.
- **On Restore** (Tray left-click, Tray menu `Show UmaHowa`, or second-instance trigger):
  - If `"main"` window exists: `unminimize()`, `show()`, `set_focus()`.
  - If `"main"` window was destroyed: recreate it via `WebviewWindowBuilder::from_config(&app, &main_window_config)` so the full React UI loads fresh from SQLite.
- **Background Continuity**:
  - The `notify` file watcher (`AppPaths::captures_dir`) remains active while in tray mode and continues ingesting new `TT-*.json` files into SQLite automatically.

### 3.3 System Tray Menu
- Tray icon: `UmaHowa` app icon (`default_window_icon`), tooltip `"UmaHowa — Team Trials Companion"`.
- Left-click on tray icon: Restore / show `main` window.
- Right-click context menu:
  1. `Show UmaHowa`
  2. *(Separator)*
  3. `Howa: <Dynamic Status>` (disabled info item, updated when Howa state changes)
  4. `Open Captures Folder`
  5. *(Separator)*
  6. `Quit UmaHowa` (sets `is_quitting = true` and calls `app.exit(0)`)

---

## 4. Tauri IPC Commands (Typed via `tauri-specta`)

All new commands are registered in `build_specta_builder()` and exported to `src/bindings.ts`:

| Command | Input | Output | Purpose |
| --- | --- | --- | --- |
| `get_app_settings` | — | `AppSettingsDto` | Load `skill_condition_mode`, `close_behavior`, `game_dir_override`, `howa_consent_accepted`, `catalog_last_synced_at`, `matches_count` |
| `update_app_settings` | `UpdateAppSettingsInput` | `AppSettingsDto` | Persist preference changes (`skill_condition_mode`, `close_behavior`, `game_dir_override`) |
| `get_howa_status` | — | `HowaStatusDto` | Detect game dir, PE ownership of `version.dll`, Hachimi coexistence, SAC probe readiness, live `status.json`, running-game flag |
| `check_howa_updates` | — | `HowaReleaseInfoDto` | Query latest `Zennisch/Howa` GitHub Release & compare semver with installed version |
| `install_or_update_howa` | `InstallHowaInput { accept_consent: bool, force_reinstall: bool }` | `HowaStatusDto` | Full safe pipeline: consent → game-not-running → PE check → download + SHA-256 → SAC probe → atomic copy → sync `config.json` |
| `remove_howa` | — | `HowaStatusDto` | Verify game-not-running & PE `ProductName == "Howa"` → remove `<GameDir>\version.dll` |
| `sync_catalog_now` | — | `CatalogSyncResultDto` | Manual trigger for `sync_catalog_from_hub`, updates `catalog_last_synced_at` |
| `open_captures_folder` | — | `()` | Opens `%LOCALAPPDATA%\UmaHowa\captures` in Windows Explorer |
| `open_howa_logs_folder` | — | `()` | Opens `<GameDir>\howa` in Windows Explorer (creates if missing) |

---

## 5. UI Design Contract (Option A — Centered Modal)

Strict adherence to the locked OpenPencil component **`Settings Modal — Centered Dialog` (`760px`)**:

### 5.1 Modal Shell & Backdrop
- Centered modal (`w-[760px] max-w-[92vw] rounded-[20px] bg-white border border-[#DCE6DF] shadow-2xl overflow-hidden flex`) over a subtle `bg-[#16221C]/35 backdrop-blur-[2px]` overlay.
- Dismissible via Close `×` button, `Escape` key, or backdrop click (blocked while an install/update operation is in-flight).

### 5.2 Left Navigation Rail (`204px`, `bg-[#F5F7F5]`, right border `#DCE6DF`)
- **Header**: Settings icon badge (`#EBF7EE` bg) + `Settings` (`Outfit 800 15px`) + `UmaHowa v2.0` (`Nunito 600 12px #53665C`).
- **Tabs**:
  - `Howa Integration` — active state `bg-[#EBF7EE] border-[#C4E8D0] text-[#115E36] font-bold` + live status dot (green = installed/ready, amber = update/degraded, gray = not installed).
  - `Preferences` — inactive `text-[#4A5D53]`, active matches same turf pill style.
- **Footer Diagnostics** (separated by top border `#DCE6DF`):
  - `Catalog` → `Synced · <relative time>` (or `Baseline`)
  - `Matches DB` → `<N> runs` (`Outfit 800`)

### 5.3 Tab 1 — `Howa Integration` (`556px` right pane)
1. **Runtime Status Card**:
   - **Installed & Ready** (`bg-[#EBF7EE] border-[#C4E8D0]`): Green dot + `Howa vX.Y.Z Installed & Ready`, right pill `✓ Game Build Verified` (or runtime state from `status.json`), description, action buttons: `Check for Updates` (`#158045` primary), `Reinstall DLL` (white outline), `Remove` (soft rose `#FFF1F2` / `#FECDD3` / `#BE123C`).
   - **Update Available** (`bg-[#FFFBEB] border-[#FDE68A]`): Shows installed vs latest version + primary CTA `Update to vX.Y.Z`.
   - **Not Installed** (`bg-[#F5F7F5] border-[#DCE6DF]`): Explains read-only capture + inline **Informed Consent checkbox** (required if not yet accepted) + primary CTA `Install Howa (1-Click)`.
   - **Blocked / Error State** (Third-party `version.dll`, `GameRunning`, or `SAC Blocked`): Clear rose/amber callout with exact remediation steps.
2. **Game Installation Folder Card**:
   - Header: `Game Installation Folder` + right status `Auto-detected via Steam VDF` (or `Custom folder` / `Not found`).
   - Path row: Monospace (`JetBrains Mono`) read-only path box + `Browse...` button (opens native folder picker via `tauri-plugin-dialog`).
   - **2-Column Pre-Flight Safety Checks**:
     - Left: `Hachimi Coexistence` (`PE check passed · version.dll preserved` / `Third-party version.dll detected`).
     - Right: `Smart App Control` (`Pre-flight DLL probe passed (no block)` / `Verified on install` / `Blocked by OS`).
3. **Quick Folders Row** (`bg-[#F5F7F5] border-[#DCE6DF]`):
   - Label `Captures & Runtime Logs` + `%LOCALAPPDATA%\UmaHowa\captures` (`JetBrains Mono`).
   - Buttons: `Open Captures`, `Open Logs`.

### 5.4 Tab 2 — `Preferences` (`556px` right pane)
1. **Skill Condition Display**:
   - Title `Skill Condition Display`, subtitle `Synced with Skill Hover Tooltip toggle across Deep-Dive`.
   - Segmented control: `Natural` | `Raw DSL`. Changing here immediately persists to SQLite and updates `useConditionMode` (and toggling inside `SkillHoverTooltip` also persists to SQLite).
2. **Close Window Behavior**:
   - Title `Close Window Behavior`, subtitle `Minimize to System Tray destroys WebView2 to keep RAM < 25 MB`.
   - Segmented control: `System Tray` | `Quit App`.
3. **Game Data & Skill Catalog**:
   - Title `Game Data & Skill Catalog`, subtitle `Source: uma-howa-data (GitHub Pages) · Last sync: <timestamp>`.
   - Action button: `Sync Now` (with loading spinner + toast/inline status feedback).

### 5.5 Top Bar Entry Point
- Update the existing `Howa` pill in `TopCompanionBar` (Screen 1) and add a compact Settings trigger in `DrillDownBar` (Screen 2) so users can open the Settings Modal from anywhere:
  - Green dot + `Howa v0.1.0` when installed & healthy.
  - Amber dot + `Howa Update` / `Howa Degraded` when update available or degraded.
  - Neutral dot + `Setup Howa` when not installed.

---

## 6. Exit Gate & Verification Criteria

1. **Automated Checks**:
   - `cargo fmt --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test --all-targets` covering:
     - `002_app_settings.sql` migration & settings CRUD persistence.
     - Steam `libraryfolders.vdf` parser (multiple libraries, escaped paths, missing files).
     - `SHA256SUMS.txt` parser & digest verifier (valid match, mismatch rejection).
     - `howa/config.json` and `howa/status.json` serde round-trip.
     - PE ownership classification (missing file, non-PE/corrupt file, real DLL check).
   - `pnpm exec tsc --noEmit` & `pnpm build`.
2. **Visual & Interactive QA (via `tauri` MCP)**:
   - Open Settings Modal from Top Bar `Howa` pill → verify pixel alignment with OpenPencil Option A (`760px`, Left Rail, Tab 1 & Tab 2, `JetBrains Mono` paths, contrast).
   - Toggle `Skill Condition Display` (`Natural` ↔ `Raw DSL`) in Settings → verify `SkillHoverTooltip` reflects the change immediately and persists across reload.
   - Toggle `Close Window Behavior` (`System Tray` ↔ `Quit App`) → verify persistence in SQLite.
   - Verify `Sync Now`, `Check for Updates`, `Browse...`, `Open Captures`, and `Open Logs` commands respond without console errors.
   - Manual Windows verification: closing window in `System Tray` mode drops memory to `< 25 MB` (WebView2 destroyed) and clicking Tray icon restores the full app cleanly.
