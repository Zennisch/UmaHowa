# Spec — Phase 1: Nền tảng Dữ liệu Rust, Giải mã `race_scenario` & Analytics Engine

- **Trạng thái**: `Approved`
- **Kho lưu trữ mục tiêu**: `D:\05_Project\uma-howa` (`src-tauri/`)
- **Tài liệu tham chiếu**:
  - [02-system-architecture-and-tech-stack.md](../02-system-architecture-and-tech-stack.md)
  - [03-analytics-engine-and-database.md](../03-analytics-engine-and-database.md)
  - [04-static-data-hub-and-asset-pipeline.md](../04-static-data-hub-and-asset-pipeline.md)
  - [06-domain-model-and-database-schema.md](../06-domain-model-and-database-schema.md)

---

## 1. Mục tiêu & Phạm vi

Xây dựng hoàn chỉnh toàn bộ **"bộ não" Backend bằng Rust Edition 2024** trong `src-tauri/` cho `UmaHowa v2` — từ tầng lưu trữ SQLite, bộ nạp/đồng bộ `catalog` + từ điển dịch Skill DSL, bộ giải mã `TT-*.json` & nhị phân `race_scenario`, trình theo dõi thư mục captures realtime, động cơ thống kê thực chứng cho Screen 1 & Screen 2, cho tới hợp đồng IPC an toàn kiểu (`tauri-specta` → `src/bindings.ts`).

### Trong phạm vi (In-Scope)
1. **Lược đồ SQLite (`db` module)**: Khởi tạo `umahowa.db` (`rusqlite` bundled, `WAL mode`, `foreign_keys = ON`) cùng migration `001_initial_schema.sql` (8 bảng + 8 composite indexes theo tài liệu 06).
2. **Quản lý Dữ liệu Tĩnh & Từ điển Skill (`catalog` module)**:
   - Nạp ngay lập tức bản nhúng sẵn `src-tauri/assets/catalog.baseline.json` và `skill-dictionary.baseline.json` khi khởi động (hoạt động 100% offline từ giây đầu tiên).
   - Đồng bộ nền không chặn UI từ GitHub Pages `uma-howa-data` (`/v1/manifest.json` → kiểm chứng `SHA-256` → cập nhật cache `%LOCALAPPDATA%\UmaHowa\cache\`).
   - Hỗ trợ tải lười & cache cục bộ ảnh `.webp` (`icons/chara/{card_id}.webp`, `icons/skills/{icon_id}.webp`) để Frontend đọc qua Tauri asset protocol hoặc đường dẫn local.
   - Bộ định dạng `SkillHoverDto` dịch điều kiện DSL & hiệu ứng sang **cả 2 chế độ `Natural` và `Raw`**, hỗ trợ cả 1-Trigger lẫn Multi-Trigger (tối đa 3 nhóm), quy đổi `order_rate` sang bậc hạng 12 ngựa Team Trials.
3. **Bộ Giải mã & Ingest Một Lần (`ingest` module)**:
   - Đọc `TT-*.json` (tương thích cả đầu ra của `Howa` lẫn `horseACT`), kiểm tra trùng lặp bằng `match_fingerprint` (`SHA-256`), ghi nhận trạng thái file vào `ingested_files`.
   - Giải mã luồng nhị phân `race_scenario` (`Base64 -> Gzip -> Little-Endian Structs`, tham chiếu `hakuraku` Tầng A) để trích xuất `mid_race_order`, `late_entry_order`, `finish_hp`, `hit_zero_hp`, `start_delay_ms`, `is_late_start`, `rushed_ms`, `had_duel`, và danh sách kích hoạt skill kèm `trigger_phase`.
   - Bóc tách chính xác `base_score` (4 nhóm: `Placement`, `Unique`, `Normal Skills`, `Positioning`) bằng đẳng thức `base_score = score - sum(bonus_array.bonus_score)`, tách riêng `used_parfait`.
   - Upsert `trained_uma_snapshots` (0% PII — loại bỏ tuyệt đối `trainer_name`, `viewer_id`), tính `lineup_hash` và cập nhật chuỗi `lineup_epochs`, cập nhật `account_stamina_state` từ `rp_info`.
   - Trình theo dõi thư mục (`notify` + `notify-debouncer-mini`) quét bù file chưa ingest lúc mở app và ingest tức thì khi có file mới, phát sự kiện Tauri `captures:ingested`.
4. **Động cơ Thống kê Thực chứng (`analytics` module)**:
   - **Screen 1 (`SquadOverviewDto`)**: Cửa sổ mẫu `CurrentLineup` (truy vấn theo `lineup_hash` hiện tại — tự động gom đúng lịch sử khi đổi đội `A -> B -> A`), `LastN(n)`, `AllTime`; `Team Form Banner` (cột lẻ khi $N \le 45$, tự chuyển sang **40-Bucket `P10–P90` Range Capsules** khi $N > 45$); chỉ số 5 cự ly & 15 thẻ Uma (Avg Adjusted, Spread 12 bậc, cờ cảnh báo).
   - **Screen 2 (`UmaDeepDiveDto`)**: Độc lập hoàn toàn với `CurrentLineup`; `Floor (P10) / Mean / Ceiling (P90) / Swing%`; biểu đồ cột đơn ($N \le 45$) và **14-Bin Score Histogram** ($N > 45$); `Data Observations` thực chứng; `Score Breakdown vs Teammates` (có tùy chọn bỏ `Ace ×1.1` để đọ công bằng); `Current Build Skill Audit`; `Archetype Skill Playbook` (lọc `All / Solo / Multi-style`); `Snapshot History` & `Automated Snapshot Diff`.
5. **Tauri IPC & Type Generation (`commands` module)**:
   - Định nghĩa toàn bộ `#[tauri::command]` với `#[specta::specta]`, xuất tự động `src/bindings.ts` khi chạy test/dev.

### Ngoài phạm vi (Non-Goals trong Phase 1)
- Không xây dựng giao diện React / Tailwind / SVG (thuộc Phase 2).
- Không triển khai `howa_manager` (Steam VDF, Win32 PE check, SAC Probe, cài/gỡ `Howa.dll`) và System Tray `Close-to-Tray` (thuộc Phase 3).
- Không dùng Machine Learning hay giả lập ngược DSL điều kiện skill để suy đoán nguyên nhân skill xịt.

---

## 2. Đặc tả Kỹ thuật từng Module

### 2.1. Quản lý Đường dẫn & Cơ sở Dữ liệu (`src-tauri/src/db/`)

- **Thư mục dữ liệu mặc định (Windows)**:
  - Database: `%LOCALAPPDATA%\UmaHowa\umahowa.db`
  - Cache dữ liệu tĩnh & ảnh: `%LOCALAPPDATA%\UmaHowa\cache\` (`catalog.json`, `skill-dictionary.json`, `manifest.json`, `icons/chara/*.webp`, `icons/skills/*.webp`)
  - Thư mục captures mặc định: `%LOCALAPPDATA%\UmaHowa\captures\Team trials\` (có thể cấu hình đè qua bảng cài đặt hoặc đối số test).
- **Cấu hình SQLite**:
  - `PRAGMA journal_mode = WAL;`
  - `PRAGMA synchronous = NORMAL;`
  - `PRAGMA foreign_keys = ON;`
  - `PRAGMA busy_timeout = 5000;`
- **Migrations**: Sử dụng `rusqlite_migration` với `001_initial_schema.sql` triển khai chính xác 8 bảng và 8 composite indexes từ [06-domain-model-and-database-schema.md](../06-domain-model-and-database-schema.md#L244-L377).
- **Testability**: Hỗ trợ khởi tạo `Database::open_in_memory()` cho toàn bộ unit & integration tests.

---

### 2.2. Module Dữ liệu Tĩnh & Từ điển Skill (`src-tauri/src/catalog/`)

1. **Khởi động Zero-Latency**:
   - Đọc cache `%LOCALAPPDATA%\UmaHowa\cache\catalog.json` và `skill-dictionary.json` nếu tồn tại và parse hợp lệ.
   - Nếu chưa có cache (lần đầu mở app hoặc cache bị lỗi), nạp ngay bản nhúng sẵn `include_str!("../../assets/catalog.baseline.json")` và `include_str!("../../assets/skill-dictionary.baseline.json")`.
   - Lưu trong `Arc<RwLock<CatalogStore>>` để các truy vấn analytics và IPC đọc đồng thời không khóa lẫn nhau.
2. **Đồng bộ Nền (`sync_catalog_from_hub`)**:
   - Gọi `GET {hub_base_url}/v1/manifest.json` (mặc định `https://zennisch.github.io/uma-howa-data`, timeout `10s`).
   - So sánh `files.catalog.sha256` và `files.dictionary.sha256` với bản hiện tại. Chỉ tải file thay đổi, kiểm chứng khớp `SHA-256` bằng `sha2`, ghi atomic (`.tmp` → rename) vào `cache/`, rồi swap nóng vào `CatalogStore`.
   - Mọi lỗi mạng đều ghi log cảnh báo và âm thầm giữ nguyên bản hiện tại (không crash, không chặn người dùng).
3. **Cache Ảnh `.webp` Theo Yêu cầu (`ensure_icon_cached`)**:
   - Nhận yêu cầu `(kind: "chara" | "skill", id: u32)`.
   - Nếu tệp `%LOCALAPPDATA%\UmaHowa\cache\icons\{kind}\{id}.webp` đã tồn tại, trả về đường dẫn ngay lập tức.
   - Nếu chưa có và `id` nằm trong danh sách `manifest.icons`, tải về từ `{hub_base_url}/v1/icons/{kind}/{id}.webp`, kiểm tra magic bytes `RIFF....WEBP`, lưu atomic và trả về đường dẫn; nếu lỗi trả `None` để UI hiển thị Silhouette theo `color_main`.
4. **Bộ Dịch `SkillHoverDto` (`format_skill_hover`)**:
   - Trả về cấu trúc đầy đủ cho `Skill Hover Tooltip` gồm:
     - Metadata: `id`, `icon_id`, `name`, `desc`, `rarity` (`normal | rare | unique | evolved`), `inherited`, `unreleased_en`, `activation` (`guaranteed | wit_check`), `cost`, `evolved_from_name`, `parent_skill_name`.
     - `triggers: Vec<FormattedTriggerDto>`: mỗi trigger có `index` (`1..3`), `duration_sec` (`base_time as f64 / 10000.0`), `precondition_raw`, `precondition_natural`, `condition_raw`, `condition_natural`, và `effects: Vec<FormattedEffectDto>`.
   - **Quy tắc dịch `Natural`**:
     - Tách nhánh `OR` bằng ký tự `@` thành danh sách các nhánh điều kiện rõ ràng (`Branch 1` / `OR` / `Branch 2`).
     - Tách mệnh đề `AND` bằng `&`, parse `<var><op><val>` (`==`, `!=`, `>=`, `<=`, `>`, `<`).
     - Tra `skill-dictionary.json`:
       - Với `order_rate`: quy đổi trực tiếp sang thứ hạng 12 ngựa Team Trials (`ceil(rate * 12 / 100)` cho `>=` và `floor(rate * 12 / 100)` cho `<=`, kẹp trong `[1..12]`, VD: `order_rate>=50&order_rate<=70` → `"Pos 6th–8th (of 12)"`).
       - Với biến enum (`phase`, `distance_type`, `ground_type`, `running_style`, ...): tra nhãn tương ứng trong `values`.
       - Với biến chưa có trong từ điển (skill JP mới phát hành): fallback an toàn giữ nguyên chuỗi raw `var op val` thay vì panic hay bỏ trống.
     - Với `effects`: kết hợp `effect_types[type]` + định dạng `value` theo đơn vị (`m/s`, `%`, `s`, `pts`) + `target_types[target]` (nếu khác `Self`) + ghi chú `value_scales[value_scale]` nếu có.

---

### 2.3. Bộ Giải mã Nhị phân `race_scenario` & Ingest `TT-*.json` (`src-tauri/src/ingest/`)

#### A. Giải mã Nhị phân `race_scenario` (`race_scenario.rs`)
Tuân thủ chính xác bố cục Little-Endian đã kiểm chứng từ `hakuraku/src/data/RaceDataParser.ts`:
1. Giải mã `Base64` → giải nén `Gzip` (`flate2::read::GzDecoder`).
2. Đọc tuần tự bằng con trỏ byte có kiểm tra biên (`ensure_readable` — tuyệt đối không panic trên input hỏng):
   - **Header**: `max_length: i32`, `version: i32` → nhảy tới `offset = 4 + max_length`.
   - **RaceStruct (16 bytes)**: `distance_diff_max: f32`, `horse_num: i32`, `horse_frame_size: i32`, `horse_result_size: i32`.
   - **Padding 1**: `pad1: i32` → bỏ qua `pad1` bytes.
   - **Frames**: `frame_count: i32`, `frame_size: i32`. Lặp `frame_count` lần: đọc `time: f32`, sau đó `horse_num` phần tử `HorseFrame` (`distance: f32`, `lane_position: u16`, `speed: u16`, `hp: u16`, `temptation_mode: i8`, `block_front_horse_index: i8`), bước nhảy `horse_frame_size`, hết frame nhảy theo `frame_size`.
   - **Padding 2**: `pad2: i32` → bỏ qua `pad2` bytes.
   - **HorseResults**: `horse_num` phần tử (`finish_order: i32`, `finish_time: f32`, `finish_diff_time: f32`, `start_delay_time: f32`, `guts_order: u8`, `wiz_order: u8`, `last_spurt_start_distance: f32`, `running_style: u8`, `defeat: i32`, `finish_time_raw: f32`), bước nhảy `horse_result_size`.
   - **Padding 3**: `pad3: i32` → bỏ qua `pad3` bytes.
   - **Events**: `event_count: i32`. Lặp `event_count` lần: `event_size: i16`, đọc `frame_time: f32`, `event_type: i8`, `param_count: i8`, `params: [i32; param_count]`, bước nhảy `event_size`.
3. **Trích xuất chỉ số thực chứng cho mỗi hiệp (`course_length_m`)**:
   - Xác định `course_length_m` từ khoảng cách lớn nhất của frame cán đích (làm tròn về bội số 100m gần nhất hoặc lấy `max_distance` thực tế).
   - **`mid_race_order` (1..12)**: Tìm frame đầu tiên mà ngựa dẫn đầu đạt `>= 50% * course_length_m`; sắp xếp giảm dần theo `distance` của cả 12 ngựa để gán thứ hạng `1..12`.
   - **`late_entry_order` (1..12)**: Tương tự tại mốc `>= 66.7% * course_length_m`.
   - **`finish_hp` & `hit_zero_hp`**: Áp dụng quy tắc `freezeHpAtFinish` — với mỗi ngựa `i`, duyệt các frame có `frame.time <= finish_time_raw[i]` (hoặc frame cuối cùng trước khi cán đích); ghi nhận `finish_hp` tại thời điểm cán đích và `hit_zero_hp = true` nếu có bất kỳ frame nào trước/tại vạch đích mà `hp == 0`.
   - **`rushed_ms`**: Cộng dồn `delta_time` giữa các frame liên tiếp có `temptation_mode > 0` (chuyển sang milliseconds).
   - **`start_delay_ms` & `is_late_start`**: `(start_delay_time * 1000.0).round() as u16`; `is_late_start = start_delay_time >= 0.08`.
   - **`had_duel`**: `true` nếu tồn tại event `event_type == 5` (`COMPETE_FIGHT`) có `param[0] == horse_idx`.
   - **Skill Activations**: Với mọi event `event_type == 3` (`SKILL`), lấy `horse_idx = param[0]`, `skill_id = param[1]`, nội suy `distance` của `horse_idx` tại `frame_time` để phân loại `trigger_phase`:
     - `0 (Early)`: `distance / course_length < 1.0 / 6.0`
     - `1 (Mid)`: `1.0 / 6.0 <= ratio < 2.0 / 3.0`
     - `2 (Late/Spurt)`: `ratio >= 2.0 / 3.0`

#### B. Pipeline Ingest `TT-*.json` (`parser.rs`)
1. **Timestamp (`captured_at`)**: Parse từ tên file `TT-YYYYMMDD_HHMMSS_mmm.json` (fallback về `mtime` của file nếu tên không đúng mẫu).
2. **Chống trùng lặp (`match_fingerprint`)**:
   - Băm `SHA-256` từ chuỗi canonical của 5 hiệp đã sắp xếp theo `round`: `round|race_instance_id|random_seed|team_total_score`.
   - Nếu `match_fingerprint` đã tồn tại trong `matches` → ghi `ingested_files(status = 'duplicate')` và bỏ qua.
3. **Chuẩn hóa Điểm số (`Adjusted Score`)**:
   - Với từng Uma người chơi (`team_id == 1`, khớp theo `frame_order` hoặc `trained_chara_id` giữa `race_horse_data_array` và `chara_result_array`):
     - Tính `base_score = entry.score - sum(entry.bonus_array.bonus_score)` cho từng phần tử `score_array`.
     - Cộng dồn vào 4 nhóm theo `raw_score_id`:
       - `Placement`: `60..=71`
       - `Unique`: `41 | 42 | 50 | 51 | 52`
       - `Normal Skills`: `56` (Gold/Evo → tăng `rare_skills_procced += num`), `57` (White/Normal → tăng `normal_skills_procced += num`)
       - `Positioning`: các mã còn lại (`58, 59, 14, 17, 21, 25, 77, 85, 87, ...`)
     - `base_score_total = base_score_placement + base_score_unique + base_score_skills + base_score_positioning`.
     - `adj_score_total = round(base_score_total * (1.0 + support_card_bonus / 10000.0) * (if is_ace { 1.1 } else { 1.0 }))`.
       *(Lưu ý: vì cả 4 thành phần `base_score_*` đều được lưu nguyên vẹn trong DB, tầng Analytics có thể nhân theo `latest_support_card_bonus` của tài khoản hoặc bỏ `×1.1` khi so sánh công bằng 1v1 giữa các đồng đội cùng cự ly mà không cần re-ingest!)*
   - `base_team_bonus` của hiệp: tổng `base_score` từ `team_score_array`.
   - `adj_round_score` = tổng `adj_score_total` của 3 Uma + `round(base_team_bonus * (1.0 + support_card_bonus / 10000.0))`.
   - `adj_total_score` = tổng 5 `adj_round_score`.
4. **Tính `lineup_hash` & Quản lý `lineup_epochs`**:
   - Thu thập đủ 15 bộ bốn `(distance_type, trained_chara_id, running_style, is_ace)` sắp xếp theo `(distance_type, is_ace DESC, trained_chara_id)`, băm `SHA-256` ra `lineup_hash`.
   - So sánh với epoch mới nhất (`ORDER BY id DESC LIMIT 1`):
     - Nếu `latest_epoch.lineup_hash == lineup_hash` (và trận đang ingest mới hơn hoặc nối tiếp epoch đó): cộng dồn `matches_count += 1`, cập nhật `first_match_at` / `last_match_at`.
     - Nếu khác: tạo dòng `lineup_epochs` mới (cho phép trùng `lineup_hash` với epoch cũ hơn để bảo toàn lịch sử Stints `A -> B -> A`).
5. **Ghi `uma_skill_activations`**:
   - Duyệt toàn bộ `equipped_skills` của `trained_uma_snapshots` cho Uma đó.
   - Kết hợp với map skill kích hoạt từ `race_scenario`: ghi **tất cả skill trang bị** với `procced = 1` (kèm `trigger_phase`, `activation_count`) hoặc `procced = 0` (`trigger_phase = NULL`, `activation_count = 0`).
   - Ghi bổ sung bất kỳ skill nào kích hoạt trong `race_scenario` (như Unique skill đôi khi không nằm trong `skill_array` phụ) đảm bảo không sót Unique.
6. **Transaction nguyên tử**: Toàn bộ quá trình ingest 1 file nằm trong **1 SQLite Transaction duy nhất**. Nếu file JSON hỏng giữa chừng → rollback sạch và ghi `ingested_files(status = 'invalid')`.

---

### 2.4. Trình Theo dõi Thư mục (`src-tauri/src/ingest/watcher.rs`)

- **Startup Catch-up Scan**: Khi app khởi chạy, quét toàn bộ file `TT-*.json` trong thư mục captures, sắp xếp theo thời gian tăng dần (để `lineup_epochs` hình thành đúng thứ tự lịch sử), bỏ qua những file đã khớp `(filename, file_size, mtime_unix)` trong `ingested_files`, và ingest các file mới.
- **Realtime Watcher**: Dùng `notify-debouncer-mini` (debounce `300ms`) theo dõi sự kiện tạo/đổi tên file `.json` (bỏ qua `.tmp`). Khi ingest thành công ít nhất 1 match mới, phát sự kiện Tauri:
  - Event name: `"captures:ingested"`
  - Payload: `IngestBatchEvent { ingested_count: u32, duplicate_count: u32, latest_match_id: Option<i64> }`

---

### 2.5. Động cơ Thống kê Thực chứng (`src-tauri/src/analytics/`)

Tất cả truy vấn đều chạy trên SQLite với chuẩn hóa theo **`latest_support_card_bonus`** hiện tại của tài khoản (lấy từ trận gần nhất) để các trận cũ từ nhiều tháng trước so sánh công bằng với trận hôm nay. Mặc định **loại `used_parfait = 1`** khỏi tính `Mean / P10 / P90` (vẫn trả về trên timeline để vẽ cột màu tím `#A855F7` với cờ `used_parfait: true`).

#### A. Screen 1 — `get_squad_overview(window: SampleWindow)`
- `SampleWindow`: `CurrentLineup` | `LastN(u32)` (mặc định `30`) | `AllTime`.
  - `CurrentLineup`: Lấy `lineup_hash` của epoch mới nhất, truy vấn **tất cả các trận thuộc mọi epoch có cùng `lineup_hash`** (đảm bảo kịch bản đổi đội `A -> B -> A` gom đủ `40 + 1 = 41` trận).
- **Team Form Banner**:
  - `avg_adjusted_score`, `p10_score`, `p90_score`, `delta_vs_prev_window` (so với cửa sổ liền trước cùng cỡ hoặc epoch trước), `total_matches`, `parfait_matches_count`.
  - `series`:
    - Nếu $N \le 45$: `TeamSeries::Individual(Vec<TeamRunPoint>)` (gồm `match_id`, `captured_at`, `adj_total_score`, `used_parfait`, `tier: HighRoll | Normal | Bust`).
    - Nếu $N > 45$: `TeamSeries::Buckets(Vec<RangeCapsuleBucket>)` chia thành tối đa **40 cụm liên tiếp**, mỗi cụm gồm `index`, `run_count`, `start_at`, `end_at`, `p10`, `mean`, `p90`, `parfait_count`.
- **5 Cự ly × 3 Thẻ Uma (`distances: Vec<DistanceColumnDto>`)**:
  - Mỗi cự ly (`1=Sprint, 2=Mile, 3=Medium, 4=Long, 5=Dirt`): `avg_round_score`, `style_comp_tag`, `issue_count`, và 3 thẻ Uma sắp xếp theo `is_ace DESC, trained_chara_id ASC`.
  - Mỗi thẻ Uma (`UmaSquadCardDto`): `trained_chara_id`, `card_id`, `chara_id`, `name`, `color_main`, `running_style`, `is_ace`, `races_count`, `avg_adjusted_score`, `p10_score`, `p90_score`, `swing_pct`, `unique_proc_rate`, `avg_finish`, `podium_rate`, `status_flag` (`Carry | Solid | Volatile | Underperforming | LowSample`), `primary_tag` (nhãn ngắn gọn từ dữ liệu thực, VD: `"Unique 33%"`, `"0 HP 45%"`, `"Swing ±39%"`, `"Podium 82%"`).
  - **Ngưỡng gắn cờ `status_flag`** (khi `races_count >= 10`; nếu `< 10` → `LowSample`):
    - `Underperforming`: `avg_adjusted_score` thấp hơn trung bình 2 đồng đội cùng cự ly `>= 15%` (hoặc `avg_finish >= 5.5`).
    - `Volatile`: `swing_pct >= 25.0` (kể cả khi `avg_adjusted_score` đạt chuẩn).
    - `Carry`: `avg_adjusted_score` cao nhất cự ly và `podium_rate >= 0.65`.
    - `Solid`: các trường hợp còn lại.

#### B. Screen 2 — `get_uma_deep_dive(trained_chara_id: i64, distance_type: u8, playbook_filter: PlaybookStyleFilter)`
> **Độc lập phạm vi**: Toàn bộ dữ liệu Screen 2 truy vấn trực tiếp theo `trained_chara_id` / `(chara_id, distance_type)` / `(distance_type, running_style)` — **không bị cắt theo `CurrentLineup`**.

1. **Cột 1 — Hồ sơ, Biến thiên & Đối chiếu Đồng đội**:
   - `profile`: 5 chỉ số (`SPD/STA/POW/GUTS/WIT`), `aptitudes`, `running_style`, `is_ace`, `races_count`, `delta_vs_distance_avg`.
   - `consistency`: `p10`, `mean`, `p90`, `swing_pct`, `avg_finish`, `podium_rate`, `unique_procced_avg`, `unique_missed_avg`, `unique_procced_count`, `unique_missed_count`.
   - `score_chart`:
     - `recent_runs` (tối đa 45 trận gần nhất để vẽ cột Xanh/Đỏ theo trạng thái nổ Unique).
     - `histogram` (luôn tính sẵn **14 bins cố định** rộng `5,000 pts` từ `< 30k` đến `>= 90k`, tách `procced_count` và `missed_count` trong từng bin; UI tự ưu tiên hiển thị khi `N > 45`).
   - `observations: Vec<DataObservationDto>` (chỉ sinh khi `races_count >= 10`):
     - `DUAL/TRIPLE <STYLE>`: khi `same_style_count >= 2` chiếm đa số trận, thống kê tỷ lệ `%` đứng đầu nhóm trùng lối chạy tại `mid_race_order` của từng Uma trong nhóm.
     - `UNIQUE MISS`: khi `unique_proc_rate < 0.60`, báo chênh lệch `avg_finish` và `avg_adjusted_score` giữa trận nổ vs xịt Unique.
     - `0 HP DRAIN`: khi `hit_zero_hp_rate >= 0.20`, báo tỷ lệ `%` trận cạn bình và `avg_finish` trong các trận đó.
     - `LATE START`: khi `is_late_start_rate >= 0.25`, báo tỷ lệ trễ cổng thực tế.
   - `teammate_breakdown: Vec<TeammateScoreBreakdownDto>`: 3 đồng đội cùng cự ly (lấy từ đội hình hiện tại), tách 4 khúc điểm chuẩn hóa (`placement`, `unique`, `skills`, `positioning` — bỏ hệ số `Ace ×1.1` để đọ công bằng 1v1, kèm `podium_rate`).
2. **Cột 2 — `Current Build Skill Audit` & `Archetype Skill Playbook`**:
   - `skill_audit`: danh sách toàn bộ skill trang bị trên `trained_chara_id` (sắp xếp: Unique → Evolved → Rare → Normal), mỗi dòng gồm `skill_id`, `icon_id`, `name`, `rarity`, `inherited`, `procced_count`, `total_races`, `proc_rate`, `avg_trigger_phase` (`Early | Mid | Late | Never`), `tier` (`Reliable >= 75% | Situational 40–74% | Unreliable 1–39% | Dead 0%`).
   - `archetype_playbook`: thống kê lịch sử toàn bộ skill đã từng build trên cặp `(distance_type, running_style)` qua mọi Uma & Snapshot trước nay, lọc theo `playbook_filter` (`All | SoloOnly | MultiStyleOnly`), gồm `skill_id`, `icon_id`, `name`, `rarity`, `proc_rate`, `procced_count`, `total_races`, `distinct_umas_count`, `currently_equipped: bool`.
3. **Cột 3 — `Snapshot History` & `Automated Snapshot Diff`**:
   - `snapshots`: tất cả các `trained_chara_id` từng chạy của cùng `(chara_id, distance_type)` sắp xếp theo `last_seen_at DESC`, kèm 5 chỉ số, `races_count`, `avg_adjusted_score`, `avg_finish`, `unique_proc_rate`, `is_current`.
   - `default_diff: Option<SnapshotDiffDto>`: tự động so sánh Snapshot đang xem với Snapshot tốt nhất (hoặc liền trước) có `races_count >= 5`; đồng thời cung cấp command riêng `compare_snapshots(base_id, target_id)` khi người dùng click chọn 2 snapshot bất kỳ.
   - Nội dung `SnapshotDiffDto`: hiệu 5 chỉ số (`d_spd..d_wit`), `d_avg_score`, `d_unique_score`, `d_skill_count`, `style_comp_change`, `dropped_reliable_skills` (tỷ lệ nổ `>= 60%` ở bản kia), `added_low_proc_skills` (tỷ lệ nổ `< 15%` ở bản đang xem).

---

### 2.6. Hợp đồng Tauri IPC (`src-tauri/src/commands/`)

Tất cả các command đều gắn `#[tauri::command]` + `#[specta::specta]` và được đăng ký qua `tauri_specta::Builder` để xuất ra `src/bindings.ts`:

| Command | Tham số | Kiểu trả về | Mục đích |
|---|---|---|---|
| `get_squad_overview` | `window: SampleWindow` | `Result<SquadOverviewDto, String>` | Tải toàn bộ dữ liệu Screen 1 |
| `get_uma_deep_dive` | `trained_chara_id: i64, distance_type: u8, playbook_filter: PlaybookStyleFilter` | `Result<UmaDeepDiveDto, String>` | Tải toàn bộ dữ liệu Screen 2 |
| `compare_snapshots` | `current_id: i64, compare_id: i64, distance_type: u8` | `Result<SnapshotDiffDto, String>` | So sánh 2 snapshot bất kỳ |
| `get_skill_hover` | `skill_id: u32` | `Result<SkillHoverDto, String>` | Dữ liệu tooltip 2 chế độ `Natural` & `Raw` |
| `resolve_asset_icon` | `kind: IconKind, id: u32` | `Result<Option<String>, String>` | Trả về đường dẫn local của `.webp` (tải lười nếu cần) |
| `sync_catalog_now` | *(none)* | `Result<CatalogSyncStatusDto, String>` | Đồng bộ chủ động từ `uma-howa-data` Pages |
| `rescan_captures` | *(none)* | `Result<IngestBatchEvent, String>` | Quét bù thủ công thư mục captures |
| `get_app_data_status` | *(none)* | `Result<AppDataStatusDto, String>` | Trạng thái DB (số trận, thư mục captures, phiên bản catalog) |

---

## 3. Tiêu chí Nghiệm thu (Acceptance Criteria — Exit Gate 1)

Phase 1 được coi là hoàn thành khi đạt **100% các tiêu chí sau**:

1. **Biên dịch & Chất lượng mã nguồn**:
   - `cargo fmt --check` sạch lỗi định dạng.
   - `cargo clippy --all-targets -- -D warnings` đạt `0 warnings`.
   - `cargo test --all-targets` đạt `100% PASS`.
2. **Kiểm chứng Dữ liệu Thực tế (`Integration Tests`)**:
   - Ingest thành công tệp mẫu thực tế [TT-20260710_081736_661.json](file:///d:/05_Project/Project_Howa_Research/references/horseACT-data/TT-20260710_081736_661.json): trích xuất đủ `5` hiệp, `15` bản ghi `uma_race_entries`, giải mã thành công `race_scenario` (có `mid_race_order`, `late_entry_order`, `finish_hp`, `start_delay_ms`, và `uma_skill_activations` với cả `procced=0` và `procced=1`).
   - Đẳng thức `base_score = score - sum(bonus_score)` khớp 100% với tổng điểm từng hạng mục; không lưu `trainer_name` hay `viewer_id`.
   - Ingest lại cùng tệp (hoặc bản sao đổi tên mô phỏng dual-write `Howa` + `horseACT`) → bị chặn trùng lặp an toàn bởi `match_fingerprint`.
   - Kiểm chứng bài toán `Lineup Epoch`: nạp chuỗi giả lập `Đội A (40 trận) -> Đội B (1 trận) -> Đội A (1 trận)` → `get_squad_overview(CurrentLineup)` trả về đúng `41` trận của Đội A, đồng thời `get_uma_deep_dive` trả về đủ toàn bộ lịch sử của Uma đó độc lập với đội hình.
   - Kiểm chứng tự động chuyển đổi biểu đồ: `N <= 45` trả về cột lẻ; `N = 120` trả về đúng `40` `RangeCapsuleBucket` trên Screen 1 và `14` bins trên Screen 2.
   - Kiểm chứng `format_skill_hover` trên 6 skill chuẩn (gồm `110031`/`910031`, `100591` có `@`, `110061` 3 effects, `100401111` Evolved, `200691` Debuff, `100751` JP 3-trigger).
3. **Hiệu năng & An toàn kiểu**:
   - Thời gian ingest 1 file `TT-*.json` (kèm giải mã 5 `race_scenario`) đạt `< 10ms` (release) và truy vấn `get_squad_overview` / `get_uma_deep_dive` đạt `< 2ms` trên SQLite.
   - File `src/bindings.ts` được sinh tự động bởi `tauri-specta` và vượt qua `tsc --noEmit` không lỗi.
