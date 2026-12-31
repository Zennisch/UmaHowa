# Tasks — Phase 1: Rust Core, SQLite, `race_scenario` & Analytics Engine

- **Spec**: [phase-1-core-engine.md](../specs/phase-1-core-engine.md) (`Approved`)
- **Plan**: [phase-1-implementation-plan.md](../plans/phase-1-implementation-plan.md)
- **Quy tắc Git**:
  1. Commit tài liệu SDD Phase 1 (`docs/specs`, `docs/plans`, `docs/tasks`) + `src-tauri/assets/*.baseline.json` trước trên `master`.
  2. Rẽ nhánh `feature/phase-1-core-engine` từ `master` để triển khai mã nguồn bằng các **Atomic Commits** theo chuẩn Conventional Commits.

---

## Nhóm 1 — Nền tảng Dependencies, Paths & SQLite (`db`)
- [x] **T1.1**: Cập nhật `src-tauri/Cargo.toml` với đầy đủ crates Phase 1 (`rusqlite`, `rusqlite_migration`, `specta`, `tauri-specta`, `base64`, `flate2`, `sha2`, `hex`, `notify`, `notify-debouncer-mini`, `reqwest`, `thiserror`, `chrono`, `dirs`, `log`, `env_logger`).
- [x] **T1.2**: Tạo `src-tauri/src/error.rs` (`AppError`) và `src-tauri/src/paths.rs` (giải quyết `%LOCALAPPDATA%\UmaHowa\{umahowa.db,cache,captures}`).
- [x] **T1.3**: Tạo `src-tauri/migrations/001_initial_schema.sql` (8 bảng + 8 composite indexes) và `src-tauri/src/db/{mod.rs,models.rs}` (`WAL`, `foreign_keys`, `open_file`, `open_in_memory`, unit tests migration).

## Nhóm 2 — Dữ liệu Tĩnh, Đồng bộ GitHub Pages & Dịch Skill DSL (`catalog`)
- [x] **T2.1**: Tạo `src-tauri/src/catalog/{models.rs,mod.rs}` nạp baseline nhúng sẵn (`catalog.baseline.json`, `skill-dictionary.baseline.json`) hoặc đọc cache local vào `Arc<RwLock<CatalogStore>>`.
- [x] **T2.2**: Tạo `src-tauri/src/catalog/sync.rs` đồng bộ nền từ GitHub Pages `uma-howa-data` (kiểm chứng `SHA-256`, ghi atomic, tải lười `.webp` có kiểm tra magic bytes `RIFF....WEBP`).
- [x] **T2.3**: Tạo `src-tauri/src/catalog/formatter.rs` xuất `SkillHoverDto` cho cả chế độ `Natural` (quy đổi `order_rate` sang hệ 12 ngựa Team Trials, gộp biên, tách nhánh `@`, fallback an toàn biến mới) và `Raw`, kèm unit tests cho 6 skill chuẩn.

## Nhóm 3 — Giải mã `race_scenario`, Parser `TT-*.json` & Watcher (`ingest`)
- [x] **T3.1**: Tạo `src-tauri/src/ingest/race_scenario.rs` giải mã `Base64 -> Gzip -> Little-Endian` theo cấu trúc `hakuraku` Tầng A (`mid_race_order`, `late_entry_order`, `finish_hp`, `hit_zero_hp`, `start_delay_ms`, `is_late_start`, `rushed_ms`, `had_duel`, skill procs + `trigger_phase`).
- [x] **T3.2**: Tạo `src-tauri/src/ingest/{raw.rs,parser.rs}` đọc `TT-*.json`, tính `match_fingerprint` chống trùng lặp, bóc tách 4 nhóm `base_score`, lọc 0% PII, upsert `trained_uma_snapshots`, tính `lineup_hash` & quản lý `lineup_epochs`, ghi `uma_skill_activations` (cả `procced=0` và `procced=1`), cập nhật `account_stamina_state` trong 1 SQLite transaction nguyên tử.
- [x] **T3.3**: Tạo `src-tauri/src/ingest/{mod.rs,watcher.rs}` thực hiện startup catch-up scan + theo dõi thư mục bằng `notify-debouncer-mini` và phát sự kiện Tauri `"captures:ingested"`.

## Nhóm 4 — Động cơ Thống kê Thực chứng (`analytics`)
- [x] **T4.1**: Tạo `src-tauri/src/analytics/{dto.rs,stats.rs}` với các hàm `percentile`, `swing_pct`, `40-Bucket Range Capsules`, `14-Bin Score Histogram` và unit tests toán học.
- [x] **T4.2**: Tạo `src-tauri/src/analytics/squad_overview.rs` phục vụ Screen 1 (`CurrentLineup` theo `lineup_hash`, `LastN`, `AllTime`, tách `Parfait`, gắn cờ `Carry / Solid / Volatile / Underperforming / LowSample`).
- [x] **T4.3**: Tạo `src-tauri/src/analytics/{uma_deep_dive.rs,snapshot_diff.rs,mod.rs}` phục vụ Screen 2 (độc lập `CurrentLineup`, `Data Observations` với ngưỡng `N >= 10`, `Score Breakdown vs Teammates` bỏ `Ace ×1.1`, `Current Build Skill Audit`, `Archetype Skill Playbook` lọc `All/Solo/Multi-style`, `Snapshot History` & `Automated Snapshot Diff`).

## Nhóm 5 — Tauri IPC, Xuất `bindings.ts` & Kiểm thử Tích hợp (Exit Gate 1)
- [x] **T5.1**: Tạo `src-tauri/src/commands/mod.rs` (8 `#[tauri::command]` gắn `#[specta::specta]`) và đấu nối hoàn chỉnh vào `src-tauri/src/lib.rs` (AppState, background catalog sync, capture watcher, xuất `src/bindings.ts`).
- [x] **T5.2**: Viết integration test `src-tauri/tests/core_pipeline.rs` kiểm chứng trên tệp mẫu thực tế `TT-20260710_081736_661.json`, kịch bản dedup dual-write, kịch bản `Đội A (40) -> Đội B (1) -> Đội A (1)`, kịch bản `N = 120` (40 buckets + 14 bins), `Snapshot Diff`, và đo hiệu năng.
- [x] **T5.3**: Chạy trọn bộ Exit Gate 1: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, và `pnpm exec tsc --noEmit`.
