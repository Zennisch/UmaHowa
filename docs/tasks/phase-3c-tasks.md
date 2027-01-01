# Phase 3C Implementation Tasks — Brand Icons, Tray Icon, README Banner & Asset Cleanup

> **Spec**: [phase-3c-branding-icons-cleanup.md](../specs/phase-3c-branding-icons-cleanup.md)  
> **Plan**: [phase-3c-implementation-plan.md](../plans/phase-3c-implementation-plan.md)

---

## 1. Icons & Asset Hygiene
- [x] **T3C.1** Run `pnpm tauri icon public/icon-main.png` to regenerate `src-tauri/icons/*`.
- [x] **T3C.2** Copy `public/icon-tray-idle.png` to `src-tauri/icons/tray-idle.png`.
- [x] **T3C.3** Move `banner.*`, `icon-main.png`, `icon-tray-idle.*`, and `icon-tray-capturing.*` from `public/` to `docs/assets/`, leaving only `public/icon-main.svg` in `public/`.
- [x] **T3C.4** Delete unused starter assets (`public/tauri.svg`, `public/vite.svg`, `src/assets/react.svg`, and empty `src/assets/`).

## 2. System Tray, UI & README
- [x] **T3C.5** Enable `image-png` feature on `tauri` in `src-tauri/Cargo.toml` and load `../icons/tray-idle.png` in `src-tauri/src/tray.rs`.
- [x] **T3C.6** Update `index.html` favicon to `/icon-main.svg` and replace the `"U"` placeholder badge in `src/components/layout/TopCompanionBar.tsx` with `icon-main.svg`.
- [x] **T3C.7** Embed `docs/assets/banner.png` at the top of `README.md`.

## 3. Verification & Visual QA
- [x] **T3C.8** Run Zero-Copyright-Asset Audit, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, `pnpm exec tsc --noEmit`, and `pnpm build`.
- [x] **T3C.9** Verify `TopCompanionBar` logo rendering live via `tauri` MCP (`0` console errors) and commit all changes cleanly on `feature/phase-3c-branding-cleanup`.
