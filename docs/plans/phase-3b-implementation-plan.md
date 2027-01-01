# Phase 3B Implementation Plan — Open-Source CI/CD & Public README

> **Spec Reference**: [phase-3b-cicd-and-readme.md](../specs/phase-3b-cicd-and-readme.md)  
> **Repository**: `https://github.com/Zennisch/UmaHowa`  
> **License**: Already generated on GitHub (`LICENSE` will not be touched locally)

---

## 1. File Changes Overview

1. **`src-tauri/tauri.conf.json`**:
   - Set `"bundle": { "targets": ["nsis"] }` so `pnpm tauri build` cleanly outputs the Windows x64 NSIS installer (`UmaHowa_<version>_x64-setup.exe`) without requiring WiX Toolset.
2. **`.github/workflows/ci.yml`**:
   - Triggers on `push` (`master`, `feature/**`, `bugfix/**`) and `pull_request` (`master`), with `concurrency` cancellation.
   - `windows-latest` job:
     - `actions/checkout@v4`
     - `pnpm/action-setup@v4` + `actions/setup-node@v4` (`node-version: 22`, `cache: pnpm`)
     - `pnpm install --frozen-lockfile`
     - `pnpm exec tsc --noEmit` & `pnpm build`
     - `dtolnay/rust-toolchain@stable` (`rustfmt, clippy`) + `Swatinem/rust-cache@v2` (`workspaces: src-tauri -> target`)
     - `cargo fmt --all -- --check` (working-directory: `src-tauri`)
     - `cargo clippy --all-targets -- -D warnings` (working-directory: `src-tauri`)
     - `cargo test --all-targets` (working-directory: `src-tauri`)
     - PowerShell **Zero-Copyright-Asset Audit** scanning `src/`, `public/`, `src-tauri/assets/` for `.png`, `.jpg`, `.jpeg`, `.webp`.
3. **`.github/workflows/release.yml`**:
   - Triggers on `push.tags: ["v*.*.*"]` and `workflow_dispatch`.
   - `permissions: contents: write`.
   - `windows-latest` job:
     - Checkout + Node/pnpm + Rust/cache.
     - **Version Sync Guard** (PowerShell, runs on tag push): parses `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml` and asserts all 3 equal `github.ref_name.TrimStart('v')`.
     - Full Frontend & Rust quality gate (`tsc --noEmit`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`).
     - Zero-Copyright-Asset Audit.
     - Build NSIS installer: `pnpm tauri build --bundles nsis`.
     - Stage `UmaHowa_*_x64-setup.exe` into `release-artifacts/` and generate `release-artifacts/SHA256SUMS.txt` (lowercase SHA-256 hex, ASCII).
     - `actions/upload-artifact@v4` for dry-run inspection.
     - `softprops/action-gh-release@v2` (`if: startsWith(github.ref, 'refs/tags/')`, `generate_release_notes: true`) attaching `release-artifacts/*.exe` and `release-artifacts/SHA256SUMS.txt`.
4. **`README.md`**:
   - Public English documentation for **`Zennisch/UmaHowa`**:
     - Overview, Features (Squad Overview, Uma & Archetype Deep-Dive, Interactive Skill Tooltip, 1-Click `Howa` Manager, Low-RAM System Tray).
     - Ecosystem links (`Zennisch/Howa`, `Zennisch/uma-howa-data`).
     - Installation guide (`UmaHowa_<version>_x64-setup.exe` + `SHA256SUMS.txt` PowerShell verification + Windows SmartScreen note + 1-Click Howa setup).
     - Developer quickstart & build/test commands.
     - Privacy, Safety & Disclaimer (0% PII, read-only capture, no copyrighted assets in repo, independent open-source project).

---

## 2. Verification Strategy
1. Run PowerShell dry-run of both the **Zero-Copyright-Asset Audit** and **Version Sync Guard** locally against `D:\05_Project\uma-howa`.
2. Verify `src-tauri/tauri.conf.json` parses cleanly and `cargo test --all-targets` + `pnpm exec tsc --noEmit` + `pnpm build` still pass.
3. Validate YAML syntax of `.github/workflows/ci.yml` and `.github/workflows/release.yml`.
4. Check `README.md` for accurate `Zennisch/UmaHowa` URLs, zero PII, and clean formatting.
