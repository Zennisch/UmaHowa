# Phase 3B Specification — Open-Source CI/CD Pipeline & Public README

> **Status**: Draft (Awaiting Approval)  
> **Repository**: `Zennisch/uma-howa` (`D:\05_Project\uma-howa`)  
> **Distribution Model**: Open-source, single-repository GitHub Releases (`NSIS .exe` + `SHA256SUMS.txt`)  
> **Target Platform**: Windows x64 (`windows-latest` GitHub Actions runner)

---

## 1. Goals & Scope

Establish automated quality gates, reproducible Windows installer builds, and public-facing documentation directly on **`Zennisch/uma-howa`**, aligned with the conventions already proven in **`Zennisch/Howa`**.

### In Scope
1. **Continuous Integration Workflow (`.github/workflows/ci.yml`)**:
   - Triggered on `push` to `master`, `feature/**`, `bugfix/**` and `pull_request` to `master`.
   - Validates Frontend (`pnpm install --frozen-lockfile`, `tsc --noEmit`, `pnpm build`) and Rust Backend (`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`).
   - Runs a **Zero-Copyright-Asset Audit** ensuring no game character/skill images (`.png`, `.webp`, `.jpg`) are committed outside `src-tauri/icons/`.
2. **Release Pipeline Workflow (`.github/workflows/release.yml`)**:
   - Triggered on version tags (`v*.*.*`) and manual `workflow_dispatch` (dry-run build without publishing a GitHub Release when dispatched manually).
   - Enforces a **Version Sync Guard** on tag pushes: verifies that tag `vX.Y.Z` matches `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`.
   - Runs all CI checks before building.
   - Builds the Windows **NSIS installer** via `pnpm tauri build --bundles nsis`.
   - Generates `SHA256SUMS.txt` (lowercase SHA-256 hex digest) and publishes the installer + `SHA256SUMS.txt` to GitHub Releases via `softprops/action-gh-release@v2` (`generate_release_notes: true`) using built-in `GITHUB_TOKEN` (`permissions: contents: write`).
3. **Tauri Bundle Configuration (`src-tauri/tauri.conf.json`)**:
   - Scope `bundle.targets` to `["nsis"]` so local and CI builds produce a clean, modern Windows x64 NSIS setup executable without requiring WiX Toolset.
4. **Public Documentation (`README.md`)**:
   - Replace the default Tauri template with a complete, clear English `README.md` covering features, screenshots/architecture overview, installation & SHA-256 verification, 1-Click Howa setup, ecosystem repositories (`Howa`, `uma-howa-data`), building from source, and privacy/disclaimer notices.

### Out of Scope
- **Generating `LICENSE`**: User will generate the license directly on GitHub.
- **Authenticode Code Signing**: No EV/OV certificate configured; `README.md` documents Windows SmartScreen guidance for unsigned open-source builds.
- **In-App Auto-Updater (`tauri-plugin-updater`)**: Deferred to a later release once the first public release is live.

---

## 2. Workflow Specifications

### 2.1 `.github/workflows/ci.yml`
- **Runner**: `windows-latest`
- **Concurrency**: Cancel superseded runs on the same branch/PR (`cancel-in-progress: true`).
- **Caching**:
  - `pnpm/action-setup@v4` + `actions/setup-node@v4` (`node-version: 22`, `cache: pnpm`).
  - `dtolnay/rust-toolchain@stable` (`components: rustfmt, clippy`) + `Swatinem/rust-cache@v2` (`workspaces: src-tauri -> target`).
- **Steps**:
  1. Checkout (`actions/checkout@v4`).
  2. Setup Node.js + pnpm & install dependencies (`pnpm install --frozen-lockfile`).
  3. TypeScript check & Vite production build (`pnpm exec tsc --noEmit`, `pnpm build`).
  4. Setup Rust toolchain & Cargo cache.
  5. Rust formatting check (`cargo fmt --all -- --check` in `src-tauri`).
  6. Rust Clippy check (`cargo clippy --all-targets -- -D warnings` in `src-tauri`).
  7. Rust test suite (`cargo test --all-targets` in `src-tauri`).
  8. **Zero-Copyright-Asset Audit** (PowerShell): fail if any `.png`, `.jpg`, `.jpeg`, `.webp` files exist under `src/`, `public/`, or `src-tauri/assets/`.

### 2.2 `.github/workflows/release.yml`
- **Triggers**: `push.tags: ["v*.*.*"]`, `workflow_dispatch`.
- **Permissions**: `contents: write`.
- **Runner**: `windows-latest`.
- **Steps**:
  1. Checkout + setup Node/pnpm + setup Rust/cache.
  2. **Version Sync Guard** (runs when `startsWith(github.ref, 'refs/tags/v')`):
     - Extracts `X.Y.Z` from `github.ref_name` (`vX.Y.Z`).
     - Reads `version` from `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`.
     - Fails immediately with a clear diff message if any of the 3 versions do not match `X.Y.Z`.
  3. Run full Frontend & Rust quality checks (`tsc --noEmit`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`).
  4. Build release installer: `pnpm tauri build --bundles nsis`.
  5. Stage artifacts into `release-artifacts/`:
     - Copy `src-tauri/target/release/bundle/nsis/UmaHowa_*_x64-setup.exe` into `release-artifacts/`.
     - Compute lowercase SHA-256 digest via `Get-FileHash -Algorithm SHA256` and write `release-artifacts/SHA256SUMS.txt` (ASCII, GNU `sha256sum` format: `<hash>  <filename>`).
  6. Upload build artifacts via `actions/upload-artifact@v4` (useful for `workflow_dispatch` dry runs).
  7. **Create GitHub Release** (`if: startsWith(github.ref, 'refs/tags/')`):
     - Uses `softprops/action-gh-release@v2` with `generate_release_notes: true` and attaches `release-artifacts/*.exe` + `release-artifacts/SHA256SUMS.txt`.

---

## 3. `README.md` Content Structure

The public `README.md` must be concise, welcoming to everyday players, and transparent about safety/privacy:
1. **Header & Tagline**: `UmaHowa` — Lightweight desktop companion & Team Trials analytics for *Umamusume: Pretty Derby* (Global Steam).
2. **Highlights / Features**:
   - Squad Overview (5 distance lanes, normalized score formula, P10–P90 spread & trend).
   - Uma & Archetype Deep-Dive (score distribution histogram, real skill proc audit, archetype playbook, automated snapshot diff).
   - Interactive Skill Hover Tooltip (`Natural` & `Raw DSL` modes).
   - 1-Click `Howa` Manager (Steam VDF auto-detection, PE ownership protection, Hachimi coexistence, SHA-256 & Smart App Control pre-flight verification).
   - Low-RAM System Tray mode (`< 25 MB` background RAM with WebView2 destroyed while capture watcher stays live).
3. **Ecosystem**: Links to [`Zennisch/Howa`](https://github.com/Zennisch/Howa) and [`Zennisch/uma-howa-data`](https://github.com/Zennisch/uma-howa-data).
4. **Installation (End Users)**:
   - Download `UmaHowa_<version>_x64-setup.exe` & `SHA256SUMS.txt` from Releases.
   - PowerShell `Get-FileHash` verification command.
   - Note on Windows SmartScreen for unsigned open-source installers.
   - Open `Settings → Howa Integration` for 1-Click DLL setup.
5. **Building from Source (Developers)**:
   - Prerequisites: Node.js 22+, pnpm 10+, Rust stable (`x86_64-pc-windows-msvc`), Visual Studio Build Tools (MSVC + Windows SDK), WebView2 runtime.
   - Commands: `pnpm install`, `pnpm tauri dev`, `pnpm tauri build`, plus test/lint commands.
6. **Privacy, Safety & Disclaimer**:
   - 100% local SQLite database (`%LOCALAPPDATA%\UmaHowa`), 0% PII, no telemetry/analytics phoning home, no copyrighted game art in repository.
   - Independent open-source project not affiliated with Cygames, Inc.; ToS & license notice.

---

## 4. Exit Gate & Verification Criteria

1. `.github/workflows/ci.yml` and `.github/workflows/release.yml` have valid YAML syntax and mirror all local checks cleanly.
2. `src-tauri/tauri.conf.json` bundles `["nsis"]` cleanly and passes `pnpm exec tsc --noEmit` + `cargo test --all-targets`.
3. Local dry-run of the Zero-Copyright-Asset Audit and Version Sync Guard scripts pass with exit code `0`.
4. `README.md` has zero broken local links, zero PII, and accurate commands/paths.
