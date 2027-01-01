# Phase 3B Implementation Tasks — Open-Source CI/CD & Public README

> **Spec**: [phase-3b-cicd-and-readme.md](../specs/phase-3b-cicd-and-readme.md)  
> **Plan**: [phase-3b-implementation-plan.md](../plans/phase-3b-implementation-plan.md)

---

## 1. Bundle Configuration & Workflows
- [x] **T3B.1** Update `src-tauri/tauri.conf.json` to set `bundle.targets` to `["nsis"]`.
- [x] **T3B.2** Create `.github/workflows/ci.yml` (Frontend `tsc` + `vite build`, Rust `fmt` + `clippy` + `test`, Zero-Copyright-Asset Audit, pnpm & Cargo caching).
- [x] **T3B.3** Create `.github/workflows/release.yml` (Version Sync Guard, CI checks, `pnpm tauri build --bundles nsis`, `SHA256SUMS.txt` staging, artifact upload, `softprops/action-gh-release@v2` on `v*.*.*` tags).

## 2. Public Documentation
- [x] **T3B.4** Write public `README.md` targeting `https://github.com/Zennisch/UmaHowa` (features, ecosystem links, end-user install & SHA-256 verification, SmartScreen note, developer build guide, privacy & disclaimer).

## 3. Verification
- [x] **T3B.5** Dry-run the Zero-Copyright-Asset Audit and Version Sync Guard scripts locally in PowerShell, validate workflow YAML, and verify `cargo test --all-targets` + `pnpm build`.
