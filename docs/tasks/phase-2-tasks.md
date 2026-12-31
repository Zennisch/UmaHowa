# Tasks — Phase 2: Team Trials Tactical UI (`1600 × 900`) & Visual QA

- **Spec**: [phase-2-tactical-ui.md](../specs/phase-2-tactical-ui.md) (`Approved`)
- **Plan**: [phase-2-implementation-plan.md](../plans/phase-2-implementation-plan.md)
- **Quy tắc Git**:
  1. Commit tài liệu SDD Phase 2 (`docs/specs`, `docs/plans`, `docs/tasks`) trước trên `master`.
  2. Rẽ nhánh `feature/phase-2-tactical-ui` từ `master` để triển khai mã nguồn bằng các **Atomic Commits** theo chuẩn Conventional Commits.

---

## Nhóm 1 — Cấu hình Tauri v2, Dev Bridge & Design System (`Tracen Daylight`)
- [ ] **T2.1**: Cấu hình `src-tauri/Cargo.toml` (`protocol-asset`, `tauri-plugin-mcp-bridge`), `src-tauri/tauri.conf.json` (`1600×900`, `withGlobalTauri: true`, `assetProtocol`), `src-tauri/capabilities/default.json` (`mcp-bridge:default`), và đăng ký bridge trong `#[cfg(debug_assertions)]` tại `src-tauri/src/lib.rs`.
- [ ] **T2.2**: Cài đặt frontend dependencies (`tailwindcss`, `@tailwindcss/vite`, `@tanstack/react-query`, `@floating-ui/react`, `lucide-react`, `@fontsource-variable/nunito`, `@fontsource-variable/outfit`, `@fontsource-variable/jetbrains-mono`) và cấu hình `vite.config.ts`, `index.html`, `src/styles/tokens.css`, `src/main.tsx`.
- [ ] **T2.3**: Tạo tầng hooks & helpers (`src/hooks/useTeamTrials.ts`, `src/hooks/useConditionMode.ts`, `src/lib/format.ts`) bọc toàn bộ `commands.*` từ `src/bindings.ts` và cơ chế lắng nghe `"captures:ingested"`.

## Nhóm 2 — Biểu đồ SVG Thuần Nhẹ & `AssetImage`
- [ ] **T2.4**: Tạo `src/components/layout/AssetImage.tsx` (tải lười `.webp` qua `convertFileSrc` + fallback Silhouette theo `color_main`) và `src/components/skill/SkillThumbnail.tsx`.
- [ ] **T2.5**: Tạo 4 SVG chart components: `RangeCapsuleStrip.tsx`, `SpreadMeter12.tsx`, `BimodalBarsAndHistogram.tsx`, và `StackedScoreBar.tsx`.

## Nhóm 3 — Screen 1 (`Squad Overview` — `1600 × 900`)
- [ ] **T2.6**: Tạo `TopCompanionBar.tsx`, `TeamFormBanner.tsx`, `CharaSquadCard.tsx`, và `SquadOverviewScreen.tsx` (lưới 5 cột dọc × 3 thẻ, `SampleWindow`, `Focus Issues`, Empty State thân thiện).

## Nhóm 4 — Screen 2 (`Uma & Archetype Deep-Dive`) & `Skill Hover Tooltip`
- [ ] **T2.7**: Tạo `DrillDownBar.tsx`, `ProfileAndTrendColumn.tsx` (Cột 1: 5 stat chuẩn màu, Consistency, Observations, Score Breakdown), `SkillAuditColumn.tsx` (Cột 2: Skill Audit 1 `%`/hàng + Archetype Playbook lọc `All/Solo/Multi`), `SnapshotHistoryColumn.tsx` (Cột 3: Snapshot History + Automated Diff), và `UmaDeepDiveScreen.tsx`.
- [ ] **T2.8**: Tạo `SkillHoverTooltip.tsx` bằng `@floating-ui/react` (`safePolygon`, thích ứng 1-Trigger vs Multi-Trigger, công tắc `[Natural | Raw]` lưu `localStorage`) và đấu nối vào `App.tsx`.

## Nhóm 5 — Kiểm chứng Build & Visual QA Trực tiếp qua MCP `tauri` (Exit Gate 2)
- [ ] **T2.9**: Chạy `pnpm exec tsc --noEmit`, `pnpm build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, và `cargo test --all-targets`.
- [ ] **T2.10**: Khởi chạy `pnpm tauri dev` với dữ liệu `TT-*.json` thực tế, chạy Visual QA qua MCP `tauri` (`driver_session`, `read_logs`, `webview_screenshot`, `webview_interact`) kiểm tra Screen 1, Screen 2 và `Skill Hover Tooltip` (`Natural` & `Raw`), sửa mọi lỗi layout/UI nếu phát hiện.
