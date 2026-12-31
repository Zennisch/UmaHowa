# Implementation Plan — Phase 1: Rust Core, SQLite, `race_scenario` & Analytics Engine

- **Spec tham chiếu**: [phase-1-core-engine.md](../specs/phase-1-core-engine.md) (`Approved`)
- **Kho lưu trữ**: `D:\05_Project\uma-howa`
- **Nhánh triển khai dự kiến**: `feature/phase-1-core-engine`

---

## 1. Cấu trúc Thư mục & Phân rã Module (`src-tauri/`)

```text
src-tauri/
├── Cargo.toml                         # Crates Core + tauri-specta + rusqlite
├── assets/
│   ├── catalog.baseline.json          # Đã xuất từ Phase 0 (~1.15 MB)
│   └── skill-dictionary.baseline.json # Đã xuất từ Phase 0 (~15 KB)
├── migrations/
│   └── 001_initial_schema.sql         # 8 bảng + 8 composite indexes
└── src/
    ├── main.rs                        # Entrypoint Windows (gọi uma_howa_lib::run)
    ├── lib.rs                         # AppState, Tauri Builder, specta wiring, startup sync & watcher
    ├── error.rs                       # AppError (thiserror) -> String cho IPC
    ├── paths.rs                       # Giải quyết %LOCALAPPDATA%\UmaHowa\{umahowa.db,cache,captures}
    ├── db/
    │   ├── mod.rs                     # Database wrapper (Mutex<Connection>), WAL, migrations, open_in_memory
    │   └── models.rs                  # Persisted Domain Entities (LineupEpoch, TrainedUmaSnapshot, ...)
    ├── catalog/
    │   ├── mod.rs                     # CatalogStore (Arc<RwLock<...>>), baseline load, lookup helpers
    │   ├── models.rs                  # Serde structs khớp 1:1 với catalog.json & skill-dictionary.json
    │   ├── sync.rs                    # GitHub Pages manifest check, SHA-256 verify, atomic swap, lazy .webp cache
    │   └── formatter.rs               # SkillHoverDto + trình dịch DSL Natural (hệ 12 ngựa TT) & Raw
    ├── ingest/
    │   ├── mod.rs                     # Điều phối ingest file / directory catch-up scan
    │   ├── raw.rs                     # Serde structs cho TT-*.json (tương thích Howa & horseACT)
    │   ├── race_scenario.rs           # Base64 -> Gzip -> Little-Endian Binary Decoder (hakuraku Tầng A)
    │   ├── parser.rs                  # Fingerprint, Adjusted Score, Lineup Hash/Epoch, Atomic SQLite TX
    │   └── watcher.rs                 # notify + notify-debouncer-mini + Tauri event "captures:ingested"
    ├── analytics/
    │   ├── mod.rs                     # Export các hàm truy vấn Screen 1, Screen 2, Snapshot Diff
    │   ├── dto.rs                     # Specta DTOs (SquadOverviewDto, UmaDeepDiveDto, SnapshotDiffDto, ...)
    │   ├── stats.rs                   # Percentile (P10/P90), Swing%, 40-Bucket Capsules, 14-Bin Histogram
    │   ├── squad_overview.rs          # Truy vấn Screen 1 (CurrentLineup / LastN / AllTime)
    │   ├── uma_deep_dive.rs           # Truy vấn Screen 2 (Profile, Observations, Breakdown, Audit, Playbook)
    │   └── snapshot_diff.rs           # Automated Snapshot Diff & compare_snapshots
    └── commands/
        └── mod.rs                     # 8 #[tauri::command] gắn #[specta::specta] + export bindings.ts
```

---

## 2. Danh mục Dependencies (`src-tauri/Cargo.toml`)

| Crate | Phiên bản / Feature | Mục đích |
|---|---|---|
| `tauri` | `2` | Desktop runtime & state management |
| `tauri-plugin-opener` | `2` | Đã có sẵn trong scaffold |
| `serde` / `serde_json` | `1` (`derive`) | JSON serialization/deserialization |
| `specta` | `2.0.0-rc.22` (`derive`) | Type metadata cho DTO Rust |
| `specta-typescript` | `0.0.9` | Xuất file `src/bindings.ts` |
| `tauri-specta` | `2.0.0-rc.21` (`derive`, `typescript`) | Bridge lệnh & sự kiện Tauri sang TypeScript |
| `rusqlite` | `0.32` (`bundled`) | SQLite nhúng trực tiếp, WAL mode |
| `rusqlite_migration` | `1.3` | Quản lý version lược đồ SQLite |
| `base64` | `0.22` | Giải mã chuỗi `race_scenario` |
| `flate2` | `1` | Giải nén Gzip của `race_scenario` |
| `sha2` | `0.10` | Băm `match_fingerprint`, `lineup_hash`, kiểm chứng `catalog.json` |
| `hex` | `0.4` | Định dạng chuỗi hex SHA-256 |
| `notify` / `notify-debouncer-mini` | `7` / `0.5` | Theo dõi thư mục captures realtime |
| `reqwest` | `0.12` (`rustls-tls`, `json`, `blocking` hoặc async) | Đồng bộ `uma-howa-data` GitHub Pages & tải lười `.webp` |
| `thiserror` | `2` | Định nghĩa lỗi có cấu trúc `AppError` |
| `chrono` | `0.4` | Parse timestamp từ tên tệp `TT-YYYYMMDD_HHMMSS_mmm.json` |
| `dirs` | `6` | Lấy `%LOCALAPPDATA%` chuẩn trên Windows |
| `log` / `env_logger` | `0.4` / `0.11` | Logging chẩn đoán gọn nhẹ |

> [!NOTE]
> Với `specta` + `tauri-specta` v2 RC, ta sẽ chọn cặp phiên bản khớp nhau trên crates.io và xác nhận biên dịch sạch + sinh `src/bindings.ts` bằng một unit test chuyên dụng (`export_typescript_bindings`), tránh lỗi mismatch giữa `specta` và `tauri-specta`.

---

## 3. Thiết kế Chi tiết Từng Thành phần Cốt lõi

### 3.1. `db` & `AppState`
- `Database` bọc `Mutex<rusqlite::Connection>` (với SQLite WAL, mọi truy vấn analytics chạy `< 2ms` nên 1 kết nối đồng bộ có khóa `Mutex` là đủ nhanh, không phức tạp pool, không rủi ro deadlock).
- `001_initial_schema.sql` được nhúng bằng `include_str!("../../migrations/001_initial_schema.sql")` và thực thi qua `Migrations::new(vec![M::up(...)])`.
- `AppState` lưu trong Tauri `manage(...)`:
  - `db: Arc<Database>`
  - `catalog: Arc<CatalogStore>`
  - `paths: AppPaths`
  - `hub_base_url: String` (mặc định `https://zennisch.github.io/uma-howa-data`)
  - `http: reqwest::Client` (timeout `10s`, User-Agent `UmaHowa/0.1.0`)

### 3.2. `catalog` & Trình Dịch DSL (`formatter.rs`)
- **Nạp Baseline**: `CatalogStore::load_or_baseline(&paths)` thử đọc `cache/catalog.json` + `cache/skill-dictionary.json`; nếu thiếu hoặc JSON hỏng → parse `include_str!("../../assets/catalog.baseline.json")` và `skill-dictionary.baseline.json`.
- **Đồng bộ Nền (`sync.rs`)**:
  - Chạy trong `tauri::async_runtime::spawn` sau khi app khởi động (không chặn cửa sổ).
  - Kiểm tra `manifest.json`, chỉ tải `catalog.json` / `skill-dictionary.json` nếu `sha256` khác với hash lưu trong `CatalogStore`.
  - Xác minh `sha256` trước khi ghi `.tmp` → `rename`, rồi khóa ghi `RwLock` để hoán đổi nóng trong RAM.
- **Trình Dịch `Natural` (`formatter.rs`)**:
  - Tách chuỗi bằng `@` → mỗi nhánh tách bằng `&`.
  - Parser biểu thức nguyên tử: tìm toán tử dài nhất trong `[==, !=, >=, <=, >, <]` tách `(var, op, val)`.
  - **Gộp cặp biên `order_rate`**: Trước khi dịch từng mệnh đề, nếu trong cùng nhánh có cả `order_rate>=L` và `order_rate<=R`, gom lại thành 1 dòng ngắn gọn `"Pos {ceil(L*12/100)}–{floor(R*12/100)} (of 12)"` (VD: `>=50 & <=70` → `"Pos 6th–8th (of 12)"`). Tương tự gộp `order>=L & order<=R` → `"Pos {L}–{R}"`, `distance_rate>=L & distance_rate<=R` → `"Distance {L}%–{R}%"`.
  - **Hiệu ứng (`FormattedEffectDto`)**:
    - Dùng bảng `effect_types` trong `skill-dictionary.json` (`label`, `unit`, `scale` — VD: `value / 10000.0` cho `m/s` hoặc `%`).
    - Nếu `effect.value_scale` tồn tại, đính kèm nhãn từ `value_scales[code]`.
    - Nếu `effect.target` tồn tại và khác `1` (`Self`), đính kèm nhãn từ `target_types[code]` (VD: `"[Debuff · Runners Ahead]"`).

### 3.3. `ingest::race_scenario` (Binary Decoder)
- Struct `BinaryCursor<'a> { buf: &'a [u8], pos: usize }` với các phương thức `read_i32_le`, `read_i16_le`, `read_u16_le`, `read_f32_le`, `read_u8`, `read_i8`, `skip(n)`, `seek(offset)` đều trả `Result<_, AppError>` khi vượt biên `buf.len()`.
- Giải mã:
  1. `base64::engine::general_purpose::STANDARD.decode(b64.trim())`
  2. Kiểm tra magic `0x1f, 0x8b` → giải nén bằng `flate2::read::GzDecoder` (fallback `ZlibDecoder` nếu stream không có gzip header).
  3. Đọc `Header` → `RaceStruct` → `Padding1` → `Frames` → `Padding2` → `HorseResults` → `Padding3` → `Events`.
- Tính `ParsedRoundScenario`:
  - `course_length_m: u16` (suy ra từ `max_distance` của frame cán đích, làm tròn về bội 100m gần nhất nếu chênh lệch `< 30m`, fallback `round()`).
  - Map theo `horse_idx` (`0..horse_num`): `mid_race_order`, `late_entry_order`, `finish_hp`, `hit_zero_hp`, `start_delay_ms`, `is_late_start`, `rushed_ms`, `had_duel`, `skill_procs: HashMap<u32, (u8 /* first_phase */, u8 /* count */)>`.
- **Đối chiếu `horse_idx` với `frame_order`**: Trong `race_scenario`, mảng `horse_frame` và `horse_result` lập chỉ mục theo `0..11` tương ứng `frame_order - 1` (`1..12`) trong `race_horse_data_array`. Ta sẽ xác nhận điều này bằng integration test trực tiếp trên file mẫu `TT-20260710_081736_661.json` (đối chiếu `finish_order` và `finish_time` giữa `chara_result_array` và `horse_result[frame_order - 1]`).

### 3.4. `ingest::parser` (TT JSON & Atomic SQLite TX)
- Hỗ trợ cả hai cấu trúc `TT-*.json` (file của `Howa` và `horseACT`):
  - Dùng `#[serde(default)]` cho các trường không bắt buộc.
  - Nếu `race_horse_data_array` dùng `trained_chara_id` + `trained_chara_data` ở root hoặc lồng bên trong, parser đọc linh hoạt và kiểm chứng trực tiếp với file mẫu `TT-20260710_081736_661.json`.
- Tính `style_comp_tag` của hiệp từ 3 Uma người chơi: đếm số lượng `(Front=F, Pace=P, Late=L, End=E)` và ghép chuỗi chuẩn như `"2F-1P"`, `"1F-1P-1L"`.
- Tính `same_style_count` cho từng Uma trong hiệp (`1`, `2`, hoặc `3`).
- Ghi nhận `account_stamina_state` từ `rp_info` nếu `captured_at` mới hơn `updated_at` hiện tại trong bảng.

### 3.5. `analytics` (Thuật toán Thống kê Thực chứng)
- **Hệ số chuẩn hóa toàn cục (`account_bonus_mult`)**:
  - Lấy `support_card_bonus` từ trận mới nhất (`SELECT support_card_bonus FROM matches ORDER BY captured_at DESC, id DESC LIMIT 1`), tính `mult = 1.0 + (bonus as f64) / 10000.0`.
  - Điểm chuẩn hóa 1 Uma khi tính đóng góp đội hình: `round(base_score_total * mult * if is_ace { 1.1 } else { 1.0 })`.
  - Điểm chuẩn hóa 4 hạng mục khi đọ đồng đội 1v1 (`Score Breakdown vs Teammates`): `round(base_score_* * mult)` (bỏ `Ace ×1.1` để so công bằng).
- **Hàm phân vị (`stats.rs`)**:
  - `percentile_sorted(sorted: &[f64], p: f64)` dùng nội suy tuyến tính chuẩn (`idx = p * (len - 1)`).
  - `compute_swing_pct(p10, p90, mean)`: nếu `mean <= 0.0` trả `0.0`, ngược lại `((p90 - p10) / (2.0 * mean)) * 100.0`.
  - `build_range_capsules(runs, max_buckets = 40)`: chia đều `N` trận thành 40 cụm liên tiếp (`start = i * N / 40`, `end = (i + 1) * N / 40`), tính `(p10, mean, p90, parfait_count)` trên các trận không dùng Parfait trong cụm.
  - `build_score_histogram(entries)`: 14 bins cố định (`<30k`, `30–35k`, ..., `85–90k`, `>=90k`), đếm `procced_count` và `missed_count` theo `unique_procced`.
- **Kiểm chứng `Lineup Epoch` (`A -> B -> A`)**:
  - `CurrentLineup` lấy `latest_hash = SELECT lineup_hash FROM lineup_epochs ORDER BY id DESC LIMIT 1`, rồi truy vấn `WHERE lineup_epoch_id IN (SELECT id FROM lineup_epochs WHERE lineup_hash = ?1)`.
  - `UmaDeepDive` truy vấn thẳng trên `uma_race_entries WHERE trained_chara_id = ?1` và `uma_skill_activations WHERE distance_type = ?1 AND running_style = ?2` — hoàn toàn độc lập với `lineup_epochs`.

---

## 4. Chiến lược Kiểm thử & Exit Gate 1

1. **Unit Tests (`#[cfg(test)]`)**:
   - `db`: migration idempotent, WAL + foreign keys active, cascade delete.
   - `catalog::formatter`: test 6 skill chuẩn (`110031`/`910031`, `100591` `@` OR-branch, `110061` 3 effects, `100401111` Evolved, `200691` Debuff, `100751` JP 3-trigger) + unknown variable fallback.
   - `analytics::stats`: `P10/P90`, `Swing%`, `40-Bucket Range Capsules` với `N=120`, `14-Bin Score Histogram`.
   - `commands`: test `export_typescript_bindings` ghi `src/bindings.ts` đồng bộ.
2. **Integration Tests (`src-tauri/tests/core_pipeline.rs`)**:
   - Ingest tệp thực tế `TT-20260710_081736_661.json` (tìm tương đối từ workspace sang `../Project_Howa_Research/references/horseACT-data/TT-20260710_081736_661.json`, skip lịch sự nếu chạy ngoài máy dev).
   - Xác minh: 5 rounds, 15 player entries, 0% PII, `base_score` khớp đẳng thức, `race_scenario` khớp `finish_order` với `chara_result_array`, skill activations đầy đủ cả `procced=0` & `procced=1`.
   - Xác minh dedup khi ingest bản sao đổi tên.
   - Xác minh kịch bản `Đội A (40 trận) -> Đội B (1 trận) -> Đội A (1 trận)` trên DB in-memory: `CurrentLineup` trả 41 trận, `UmaDeepDive` độc lập đội hình, `N > 45` chuyển sang 40 buckets & 14 bins, `Snapshot Diff` phát hiện đúng thay đổi stat/skill.
   - Đo benchmark thời gian ingest & query (`std::time::Instant`).
3. **Exit Gate Commands**:
   - `cargo fmt --check`
   - `cargo clippy --all-targets -- -D warnings`
   - `cargo test --all-targets`
   - `pnpm exec tsc --noEmit` (xác minh `src/bindings.ts` biên dịch sạch với TypeScript 6).
