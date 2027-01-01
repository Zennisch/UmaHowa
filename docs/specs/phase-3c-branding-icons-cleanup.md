# Phase 3C Specification — Brand Icons, Tray Icon, README Banner & Asset Cleanup

> **Status**: Draft (Awaiting Approval)  
> **Repository**: `Zennisch/UmaHowa` (`D:\05_Project\uma-howa`)  
> **Source Assets**: `public/icon-main.{png,svg}`, `public/icon-tray-idle.{png,svg}`, `public/banner.{png,svg}`

---

## 1. Goals & Scope

Apply the custom **UmaHowa** brand identity across the Windows executable, NSIS installer, System Tray, desktop UI, and GitHub `README.md`, while removing default Tauri/Vite/React template assets and keeping the production binary lean and compliant with CI's **Zero-Copyright-Asset Audit**.

### In Scope
1. **Desktop App & Installer Icons (`src-tauri/icons/`)**:
   - Generate the full Tauri v2 icon set (`icon.ico`, `icon.icns`, `32x32.png`, `128x128.png`, `128x128@2x.png`, Windows Store tiles) from `public/icon-main.png` via `pnpm tauri icon`.
2. **System Tray Icon (`src-tauri/src/tray.rs`)**:
   - Place `icon-tray-idle.png` at `src-tauri/icons/tray-idle.png`.
   - Enable Tauri's `image-png` feature in `src-tauri/Cargo.toml` and load the transparent-background `tray-idle.png` via `Image::from_bytes(include_bytes!("../icons/tray-idle.png"))` (falling back to `default_window_icon()` if decoding fails).
3. **Frontend UI & Favicon**:
   - Keep `public/icon-main.svg` (`7.7 KB`) as the sole public runtime brand asset.
   - Update `index.html` favicon from `/vite.svg` to `/icon-main.svg`.
   - Update `src/components/layout/TopCompanionBar.tsx` to replace the placeholder green `"U"` badge with `<img src="/icon-main.svg" alt="UmaHowa" className="w-7 h-7 shrink-0" />`.
4. **README Banner (`README.md` + `docs/assets/`)**:
   - Move `banner.png` (and optional vector sources `banner.svg`, `icon-main.png`, `icon-tray-idle.svg`) out of `public/` into `docs/assets/` so Vite does **not** bundle ~550 KB of unused banner/PNG files into `dist/` and `UmaHowa.exe`, and CI's **Zero-Copyright-Asset Audit** on `public/` remains 100% green without exceptions.
   - Embed `![UmaHowa Banner](docs/assets/banner.png)` at the top of `README.md`.
5. **Unused Template Asset Cleanup**:
   - Delete `public/tauri.svg`, `public/vite.svg`, and `src/assets/react.svg` (and empty `src/assets/` directory).

### Out of Scope
- **`icon-tray-capturing`**: Excluded from runtime wiring per user request; source files (`icon-tray-capturing.{png,svg}`) are moved out of `public/` into `docs/assets/` for future use without bloating `dist/`.

---

## 2. File Layout After Changes

| Location | Contents | Purpose |
| --- | --- | --- |
| `public/icon-main.svg` | Vector app mark (`7.7 KB`) | Favicon (`index.html`) + `TopCompanionBar` brand logo |
| `src-tauri/icons/*` | Generated `icon.ico`, `32x32.png`, `128x128.png`, `tray-idle.png`, etc. | Windows `.exe`, NSIS installer, window titlebar, System Tray |
| `docs/assets/*` | `banner.png`, `banner.svg`, `icon-main.png`, `icon-tray-*.{png,svg}` | GitHub `README.md` banner + archived design sources (excluded from Vite `dist/`) |
| *(Deleted)* | `public/tauri.svg`, `public/vite.svg`, `src/assets/react.svg` | Unused starter template files |

---

## 3. Exit Gate & Verification Criteria

1. `pnpm tauri icon` completes cleanly and updates `src-tauri/icons/icon.ico` + PNG sizes.
2. Zero references to `vite.svg`, `tauri.svg`, or `react.svg` remain in the codebase.
3. **Zero-Copyright-Asset Audit** (from `.github/workflows/ci.yml`) passes locally with `0` violations (`public/` contains only `icon-main.svg`).
4. `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, `pnpm exec tsc --noEmit`, and `pnpm build` all pass cleanly.
5. Visual QA via `tauri` MCP confirms `TopCompanionBar` displays `icon-main.svg` cleanly with `0` console errors.
