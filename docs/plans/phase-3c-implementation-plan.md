# Phase 3C Implementation Plan — Brand Icons, Tray Icon, README Banner & Asset Cleanup

> **Spec Reference**: [phase-3c-branding-icons-cleanup.md](../specs/phase-3c-branding-icons-cleanup.md)  
> **Branch Strategy**: Create `feature/phase-3c-branding-cleanup` from `master`, commit SDD docs first, then implement and commit changes.

---

## 1. Execution Steps

### Stage A — Generate App Icons & Organize Brand Assets
1. Run `pnpm tauri icon public/icon-main.png` to generate the full Windows/macOS/Store icon suite under `src-tauri/icons/`.
2. Copy `public/icon-tray-idle.png` → `src-tauri/icons/tray-idle.png`.
3. Create `docs/assets/` and move non-runtime design/README assets out of `public/`:
   - `public/banner.png`, `public/banner.svg` → `docs/assets/`
   - `public/icon-main.png` → `docs/assets/`
   - `public/icon-tray-idle.png`, `public/icon-tray-idle.svg` → `docs/assets/`
   - `public/icon-tray-capturing.png`, `public/icon-tray-capturing.svg` → `docs/assets/`
4. Keep `public/icon-main.svg` (`7.7 KB`) as the only file in `public/`.
5. Delete unused template files: `public/tauri.svg`, `public/vite.svg`, `src/assets/react.svg` (and remove empty `src/assets/`).

### Stage B — Wire System Tray Icon (Rust)
1. Enable `image-png` on `tauri` in `src-tauri/Cargo.toml`:
   `tauri = { version = "2", features = ["protocol-asset", "tray-icon", "image-png"] }`.
2. Update `src-tauri/src/tray.rs` to load `Image::from_bytes(include_bytes!("../icons/tray-idle.png"))` for the tray icon, falling back to `app.default_window_icon()`.

### Stage C — Wire Frontend Favicon, Top Bar Logo & README Banner
1. Update `index.html` favicon link from `/vite.svg` to `/icon-main.svg`.
2. Update `src/components/layout/TopCompanionBar.tsx` to replace the placeholder `"U"` badge with `<img src="/icon-main.svg" alt="UmaHowa" className="w-7 h-7 shrink-0" />`.
3. Update `README.md` to add the centered banner (`docs/assets/banner.png`) at the top.

### Stage D — Verification & Visual QA
1. Verify zero references to `vite.svg`, `tauri.svg`, or `react.svg`.
2. Run local **Zero-Copyright-Asset Audit** (exact PowerShell script from `.github/workflows/ci.yml`).
3. Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, `pnpm exec tsc --noEmit`, and `pnpm build`.
4. Run live visual QA via `tauri` MCP to verify `TopCompanionBar` renders `icon-main.svg` crisply with `0` console errors.
