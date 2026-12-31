# 06 — Phân tích Mô hình Lớp (Class Model) & Lược đồ Cơ sở Dữ liệu SQLite

> Tài liệu này thực hiện kiểm toán chi tiết từng trường dữ liệu từ tệp Team Trials thực tế (`TT-*.json` do `Howa` / `horseACT` xuất ra) kết hợp cấu trúc đầu ra khi giải mã `race_scenario` theo chuẩn `hakuraku`, từ đó chọn lọc chính xác các lớp miền (Domain Classes), thuộc tính cần lưu trữ (KEEP vs DROP) và lược đồ SQLite DDL chính thức cho `UmaHowa v2`.

---

## 1. Kiểm toán Nguồn Dữ liệu (Field-by-Field Audit: KEEP vs DROP)

### 1.1. Tầng Gốc & Tầng Hiệp của `TT-*.json`

| Vị trí & Trường JSON | Kiểu | Quyết định | Lý do / Ánh xạ lưu trữ |
|---|---|---|---|
| `use_item_id_array` | `number[]` | **KEEP (Biến đổi)** | Chuyển thành cờ `used_parfait` (`0/1`) để tách các lượt cắn vật phẩm tăng Mood khỏi điểm chuẩn hóa. |
| `support_card_bonus` | `number` | **KEEP** | Lưu nguyên (VD: `2740` = `+27.40%`). Dùng để chuẩn hóa `Adjusted Score` xuyên suốt nhiều tháng mà không bị lệch khi tài khoản tăng điểm bonus. |
| `rp_info` (`current_rp`, `max_rp`, `max_recovery_time`) | `object` | **KEEP (Phase 4 Ready)** | Lưu vào bảng trạng thái tài khoản (`account_stamina_state`) để sẵn sàng làm nền cho module `TP/RP Tray Notification` mà không cần sửa schema về sau. |
| `race_start_params_array[]` + `race_result_array[]` | `array[5]` | **KEEP (Lọc)** | Ghép đôi theo `round` (`1..5`) thành 5 bản ghi `match_rounds`. |
| `round`, `distance_type` (`1..5`), `race_instance_id`, `season`, `weather`, `ground_condition` | `number` | **KEEP** | Lưu vào `match_rounds`. Lưu ý: `distance_type` không luôn xếp theo thứ tự `1,2,3,4,5` (`1=Sprint, 2=Mile, 3=Medium, 4=Long, 5=Dirt`). |
| `random_seed` | `number` | **KEEP (Băm Dedup)** | Kết hợp với `(round, race_instance_id, team_total_score)` của cả 5 hiệp để băm `match_fingerprint` (`SHA-256`), chống ghi trùng khi chạy song song `Howa` + `horseACT`. |
| `self_evaluate`, `opponent_evaluate`, `win_type`, `current_consecutive_win_count`, `team_total_score` | `number` | **KEEP** | Lưu vào `match_rounds` để đối chiếu bậc đối thủ và chuỗi thắng. |
| `team_score_array[]` (`raw_score_id = 95`, ...) | `array` | **KEEP (Tổng hợp)** | Rút trích tổng `base_team_bonus` (điểm thưởng đồng đội như All-Win / 3 lối chạy khác nhau). |
| `race_scenario` (Base64 Gzip) | `string` | **PARSE -> DROP** | Chỉ giải mã 1 lần lúc ingest để rút trích chỉ số thực chứng vào SQLite rồi loại bỏ chuỗi thô (tệp JSON gốc vẫn còn trên ổ đĩa). |
| `item_info_array`, `winning_reward_*`, `last_checked_round`, `*_copy`, `is_include_unsupported_race`, `horseACT_version`, `howa_version`, `bonus_rate_by_next_win` | mixed | **DROP** | Dữ liệu phụ trợ UI trong game / metadata phiên bản injector, không phục vụ phân tích đội hình. |

---

### 1.2. Tầng Ngựa Đua (`race_horse_data_array` + `chara_result_array` + `trained_chara_data`)

> [!IMPORTANT]
> **Quy tắc lọc 75% dung lượng**: Mỗi hiệp Team Trials có 12 ngựa (`team_id = 0`: 6 NPC; `team_id = 1`: **3 Uma của người chơi**; `team_id = 2`: 3 Uma của đối thủ). `UmaHowa` chỉ đọc vị trí của cả 12 ngựa trong RAM lúc tính thứ hạng theo frame, sau đó **chỉ lưu bền vững 3 Uma của người chơi (`team_id == 1`)** vào SQLite.

#### A. Bóc tách sang bảng `trained_uma_snapshots` (Lưu 1 lần duy nhất cho mỗi `trained_chara_id`)

| Trường nguồn | Quyết định | Ánh xạ lưu trữ |
|---|---|---|
| `trained_chara_id` (`trained_chara_data.id`) | **KEEP (PK)** | Định danh bất biến của một bản build. Khi người chơi train lại con mới đắp vào, ID đổi $\rightarrow$ tự động tạo Snapshot mới để làm `Snapshot Diff`. |
| `card_id`, `chara_id`, `rarity`, `talent_level` | **KEEP** | Liên kết sang `catalog.json` (lấy tên, màu `color_main`, ảnh `.webp`). |
| `speed`, `stamina`, `power` (`pow`), `guts`, `wiz`, `rankScore` | **KEEP** | 5 chỉ số cốt lõi + điểm đánh giá build. |
| `properDistance*`, `properRunningStyle*`, `properGround*` | **KEEP (JSON gọn)** | Nén thành mảng 10 ký tự/số `aptitudes_json` để hiển thị `Turf A · Mile A · Front A`. |
| `skill_array` / `acquiredSkillArray` (`skill_id`, `level`) | **KEEP (JSON gọn)** | Lưu danh sách skill trang bị của Snapshot để biết những skill nào **không nổ (`procced = 0`)** và tính `Snapshot Diff`. |
| `supportCardArray` (`position`, `supportCardId`, `limitBreakCount`) | **KEEP (JSON gọn)** | Phục vụ xem lại bộ thẻ đã dùng khi train Snapshot đó. |
| `factorDataArray` (`factorId`, `level`), `scenarioId`, `createTime` | **KEEP (Phase 4 Ready)** | Dung lượng rất nhỏ, mở đường trực tiếp cho module `Uma Roster / Spark Analyzer` ở Phase 4. |
| `trainer_name`, `owner_trainer_name` | **DROP (Zero-PII)** | Không bao giờ lưu tên tài khoản hay `viewer_id` vào database. |
| `singleModeRaceResultArray`, `successionCharaList`, `winSaddleIdArray`, `nickNameIdArray`, `fan_count`, `popularity*`, `race_dress_id`, `chara_color_type`, `mob_id`, `npc_type`, `isLock`, `isSaved`, `useType` | **DROP** | Chiếm >80% dung lượng JSON của `trained_chara_data` nhưng không phục vụ phân tích Team Trials. |

#### B. Giải mã Thực chứng `score_array` & `bonus_array` (Kiểm chứng trên dữ liệu live)

Qua đối chiếu toán học trực tiếp trên mẫu thực tế `TT-*.json` do `Howa` xuất ra, mỗi phần tử trong `chara_result_array[i].score_array` tuân theo đẳng thức chính xác tuyệt đối:

$$\text{base\_score} = \text{score} - \sum_{b \in \text{bonus\_array}} b.\text{bonus\_score}$$

- **Ý nghĩa các mã `score_bonus_id` trong `bonus_array`**:
  - `id = 1` (`score_rate = 1000` $\rightarrow$ `+10%`): **Ace Bonus** (chỉ xuất hiện trên `team_member_id == 1`).
  - `id = 2` (`condition_type = 3`, VD: `rate = 200000`): **Opponent Tier & Win-Streak Multiplier** (nhiễu ngoại cảnh cần loại bỏ khi chuẩn hóa!).
  - `id = 4` (`condition_type = 4`, `rate = 200` $\rightarrow$ `+2%`): **Mood / Item / Bonus phụ**.
  - `id = 8` (`condition_type = 5`): **Account Support Card Bonus** (khớp chính xác từng điểm với `root.support_card_bonus / 10000`).

- **Phân nhóm 4 hạng mục từ `raw_score_id` (lưu trực tiếp `base_score` vào `uma_race_entries`)**:
  1. **`base_score_placement`**: `raw_score_id ∈ [60..71]` (`60` = Hạng 1 `10,000`, `61` = Hạng 2 `8,000`, `62` = Hạng 3 `7,000`, `63` = Hạng 4 `6,000`, `64` = Hạng 5 `5,000`, `65` = Hạng 6 `4,000`, ...).
  2. **`base_score_unique`**: `raw_score_id ∈ {41, 42, 50, 51, 52}` (kích hoạt Unique Skill gốc / theo cấp độ).
  3. **`base_score_skills`**: `raw_score_id = 56` (Skill Vàng / Evo, `1,200` điểm gốc/lần $\rightarrow$ `rare_skills_procced = num`) và `raw_score_id = 57` (Skill Thường / Xanh, `500` điểm gốc/lần $\rightarrow$ `normal_skills_procced = num`).
  4. **`base_score_positioning`**: Các mã còn lại (`58` Good Start `1,000`, `59` Good Positioning `1,000`, `14, 17, 21, 25, 77, 85, 87` — giữ đầu, vượt người, Duel, Spurt...).

---

### 1.3. Đầu ra Giải mã `race_scenario` (Đối chiếu `hakuraku` `RaceSimulateData` & `CharaTableData`)

`hakuraku` tách việc phân tích `race_scenario` thành 2 tầng: **(A) Giải mã trực tiếp cấu trúc nhị phân từ server** (`RaceSimulateData` trong `race_data_pb.ts`) và **(B) Tái mô phỏng vật lý + dự đoán ML phía client** (`DetailedRaceSimulation.ts`, `racePrediction/`).

`UmaHowa v2` **chỉ sử dụng Tầng (A)** để giữ tốc độ ingest `< 3ms` và tính thực chứng 100%:

| Cấu trúc nguồn (`hakuraku`) | Trường | Quyết định | Cách dùng trong `UmaHowa v2` |
|---|---|---|---|
| `RaceSimulateHeaderData` | `version`, `maxLength` | **PARSE -> DROP** | Kiểm tra tương thích phiên bản struct binary. |
| `RaceSimulateFrameData[]` | `time`, `horseFrame[].distance` | **AGGREGATE -> DROP** | Tại mốc `50%` quãng đường (Mid-Race) và `66.7%` (Late-Race entry), sắp xếp `distance` 12 ngựa để lưu 2 số nguyên `mid_race_order` và `late_entry_order`. |
| `RaceSimulateHorseFrameData` | `hp` | **AGGREGATE -> DROP** | Áp dụng quy tắc `freezeHpAtFinish` của `hakuraku` (lấy mẫu tại `frame.time >= finishTimeRaw`): lưu `finish_hp` và cờ `hit_zero_hp` (`1` nếu `hp == 0` trước hoặc đúng lúc cán đích). |
| `RaceSimulateHorseFrameData` | `temptationMode` (`0..4`) | **AGGREGATE -> DROP** | Tính tổng thời gian bị Rushed (`rushed_ms`) và cờ `is_rushed`. |
| `RaceSimulateHorseFrameData` | `lanePosition`, `speed`, `blockFrontHorseIndex` | **DROP** | Chỉ dùng cho màn hình vẽ Replay 2D/3D từng khung hình như Hakuraku; không cần cho phân tích Team Trials. |
| `RaceSimulateHorseResultData` | `startDelayTime`, `lastSpurtStartDistance`, `finishTimeRaw` | **KEEP** | Lưu `start_delay_ms` (gắn cờ `is_late_start` khi `>= 80ms`), `last_spurt_start_dist`, `finish_time_ms`. |
| `RaceSimulateHorseResultData` | `gutsOrder`, `wizOrder`, `defeat`, `finishDiffTime` | **DROP** | Không dùng trong các chẩn đoán cốt lõi. |
| `RaceSimulateEventData` | `type == 3 (SKILL)` (`frameTime`, `param[0]=horseIdx`, `param[1]=skillId`) | **KEEP (Bảng con)** | Đối chiếu `frameTime` sang `distance / course_length` để xác định `trigger_phase` (`0=Early`, `1=Mid`, `2=Late/Spurt`) và ghi vào `uma_skill_activations`. |
| `RaceSimulateEventData` | `type == 5 (COMPETE_FIGHT)` | **KEEP (Cờ nhẹ)** | Đánh dấu cờ `had_duel` (`0/1`) — miễn phí khi đang duyệt mảng event. |
| `CharaTableData` (Tầng B — Re-sim / ML của Hakuraku) | `hpDeficit`, `worldTransformLoss`, `downhillModeTime`, `paceUpTime`, `skillLotteryResults`, `predictedWinProbability` | **DROP** | Đòi hỏi tái mô phỏng toàn bộ vật lý đường đua & mô hình ML — nằm ngoài phạm vi Core MVP của `UmaHowa`. |

---

## 2. Mô hình Lớp Miền (Domain Class Model)

Hệ thống tách biệt chặt chẽ **3 tầng mô hình lớp** trong Rust (`src-tauri/src/`):
1. **Ingestion DTOs** (`ingest::raw`): Ánh xạ trực tiếp từ JSON/Binary, chỉ sống trong vài mili-giây lúc ingest.
2. **Persisted Domain Entities** (`db::models`): Ánh xạ 1:1 với các bảng SQLite.
3. **Analytics Read Models** (`analytics::dto`, gắn `#[derive(Serialize, specta::Type)]`): Sinh tự động sang `src/bindings.ts` cho React 19.

```mermaid
classDiagram
    class LineupEpoch {
        +i64 id
        +String lineup_hash
        +i64 first_match_at
        +i64 last_match_at
        +u32 matches_count
    }

    class TrainedUmaSnapshot {
        +i64 trained_chara_id
        +u32 card_id
        +u32 chara_id
        +u16 speed
        +u16 stamina
        +u16 power
        +u16 guts
        +u16 wiz
        +u32 rank_score
        +u8 rarity
        +u8 talent_level
        +Vec~u8~ aptitudes
        +Vec~EquippedSkill~ equipped_skills
        +Vec~SupportCardSlot~ support_cards
        +Vec~FactorEntry~ factors
        +i64 first_seen_at
        +i64 last_seen_at
    }

    class TeamTrialMatch {
        +i64 id
        +String match_fingerprint
        +String source_filename
        +i64 captured_at
        +i64 lineup_epoch_id
        +u32 raw_total_score
        +u32 base_total_score
        +u32 adj_total_score
        +bool used_parfait
        +u16 support_card_bonus
    }

    class MatchRound {
        +i64 id
        +i64 match_id
        +u8 round_num
        +DistanceType distance_type
        +u32 race_instance_id
        +u16 course_length_m
        +u8 season
        +u8 weather
        +u8 ground_condition
        +u32 self_evaluate
        +u32 opponent_evaluate
        +u8 win_type
        +u8 consecutive_wins
        +u32 raw_round_score
        +u32 base_team_bonus
        +u32 adj_round_score
        +String style_comp_tag
    }

    class UmaRaceEntry {
        +i64 id
        +i64 round_id
        +DistanceType distance_type
        +i64 trained_chara_id
        +u32 chara_id
        +RunningStyle running_style
        +u8 same_style_count
        +bool is_ace
        +u8 motivation
        +u8 frame_order
        +u8 finish_order
        +u32 finish_time_ms
        +u8 mid_race_order
        +u8 late_entry_order
        +u16 finish_hp
        +bool hit_zero_hp
        +u16 start_delay_ms
        +bool is_late_start
        +u32 rushed_ms
        +bool had_duel
        +bool unique_procced
        +u8 rare_skills_procced
        +u8 normal_skills_procced
        +u32 raw_score_total
        +u32 base_score_placement
        +u32 base_score_unique
        +u32 base_score_skills
        +u32 base_score_positioning
        +u32 base_score_total
        +u32 adj_score_total
    }

    class UmaSkillActivation {
        +i64 entry_id
        +u32 skill_id
        +bool procced
        +Option~RacePhase~ trigger_phase
        +u8 activation_count
    }

    class AccountStaminaState {
        +u8 id
        +u16 current_tp
        +u16 max_tp
        +i64 tp_full_at
        +u8 current_rp
        +u8 max_rp
        +i64 rp_full_at
        +i64 updated_at
    }

    LineupEpoch "1" --> "0..*" TeamTrialMatch : groups
    TeamTrialMatch "1" --> "5" MatchRound : contains
    MatchRound "1" --> "3" UmaRaceEntry : player_runners
    TrainedUmaSnapshot "1" --> "0..*" UmaRaceEntry : participates_as
    UmaRaceEntry "1" --> "0..*" UmaSkillActivation : evaluates_equipped
```

---

## 3. Lược đồ SQLite Chính thức (`DDL SQL`)

Tệp migration khởi tạo (`src-tauri/migrations/001_initial_schema.sql`) chạy trên chế độ `PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;`:

```sql
-- 1. Chuỗi đợt chạy đội hình liên tiếp (Stints) theo thời gian
-- Không đặt UNIQUE trên lineup_hash để ghi nhận rõ lịch sử đổi đội A -> B -> A;
-- cửa sổ "Current Lineup" sẽ truy vấn theo lineup_hash (gộp 40 run đầu + run 42 của đội A).
CREATE TABLE lineup_epochs (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    lineup_hash     TEXT    NOT NULL, -- SHA-256 của 15 bộ bốn (distance_type, trained_chara_id, running_style, is_ace)
    lineup_json     TEXT    NOT NULL, -- Snapshot 15 cấu hình Uma trong đội hình
    first_match_at  INTEGER NOT NULL,
    last_match_at   INTEGER NOT NULL,
    matches_count   INTEGER NOT NULL DEFAULT 0
);

-- 2. Snapshot từng bản build Uma (lưu 1 lần duy nhất cho mỗi trained_chara_id)
CREATE TABLE trained_uma_snapshots (
    trained_chara_id     INTEGER PRIMARY KEY,
    card_id              INTEGER NOT NULL,
    chara_id             INTEGER NOT NULL,
    speed                INTEGER NOT NULL,
    stamina              INTEGER NOT NULL,
    power                INTEGER NOT NULL,
    guts                 INTEGER NOT NULL,
    wiz                  INTEGER NOT NULL,
    rank_score           INTEGER NOT NULL DEFAULT 0,
    rarity               INTEGER NOT NULL DEFAULT 3,
    talent_level         INTEGER NOT NULL DEFAULT 1,
    scenario_id          INTEGER NOT NULL DEFAULT 0,
    created_in_game_at   TEXT,
    aptitudes_json       TEXT    NOT NULL, -- [turf, dirt, short, mile, med, long, front, pace, late, end]
    equipped_skills_json TEXT    NOT NULL, -- [{"id": 200952, "lv": 1}, ...]
    support_cards_json   TEXT    NOT NULL, -- [{"pos": 1, "id": 30028, "lb": 4}, ...]
    factors_json         TEXT    NOT NULL, -- [{"id": 101, "lv": 3}, ...]
    first_seen_at        INTEGER NOT NULL,
    last_seen_at         INTEGER NOT NULL
);

-- 3. Lượt chạy Team Trials (1 file TT-*.json = 1 match)
CREATE TABLE matches (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    match_fingerprint    TEXT    NOT NULL UNIQUE, -- SHA-256 chống trùng lặp dual-write
    source_filename      TEXT    NOT NULL,
    captured_at          INTEGER NOT NULL,        -- Unix epoch seconds
    lineup_epoch_id      INTEGER NOT NULL REFERENCES lineup_epochs(id),
    raw_total_score      INTEGER NOT NULL,
    base_total_score     INTEGER NOT NULL,
    adj_total_score      INTEGER NOT NULL,
    used_parfait         INTEGER NOT NULL CHECK (used_parfait IN (0, 1)),
    support_card_bonus   INTEGER NOT NULL DEFAULT 0
);

-- 4. Chi tiết 5 hiệp (Sprint, Mile, Medium, Long, Dirt) trong mỗi lượt chạy
CREATE TABLE match_rounds (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    match_id             INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
    round_num            INTEGER NOT NULL CHECK (round_num BETWEEN 1 AND 5),
    distance_type        INTEGER NOT NULL CHECK (distance_type BETWEEN 1 AND 5),
    race_instance_id     INTEGER NOT NULL,
    course_length_m      INTEGER NOT NULL DEFAULT 0,
    season               INTEGER NOT NULL,
    weather              INTEGER NOT NULL,
    ground_condition     INTEGER NOT NULL,
    self_evaluate        INTEGER NOT NULL,
    opponent_evaluate    INTEGER NOT NULL,
    win_type             INTEGER NOT NULL,
    consecutive_wins     INTEGER NOT NULL,
    raw_round_score      INTEGER NOT NULL,
    base_team_bonus      INTEGER NOT NULL DEFAULT 0,
    adj_round_score      INTEGER NOT NULL,
    style_comp_tag       TEXT    NOT NULL, -- VD: "2F-1P", "1F-1P-1L"
    UNIQUE (match_id, round_num)
);

-- 5. Hiệu suất từng Uma người chơi trong mỗi hiệp (15 dòng / lượt chạy)
CREATE TABLE uma_race_entries (
    id                     INTEGER PRIMARY KEY AUTOINCREMENT,
    round_id               INTEGER NOT NULL REFERENCES match_rounds(id) ON DELETE CASCADE,
    match_id               INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
    captured_at            INTEGER NOT NULL, -- Denormalized để lọc theo thời gian không cần JOIN
    used_parfait           INTEGER NOT NULL CHECK (used_parfait IN (0, 1)),
    distance_type          INTEGER NOT NULL CHECK (distance_type BETWEEN 1 AND 5),
    trained_chara_id       INTEGER NOT NULL REFERENCES trained_uma_snapshots(trained_chara_id),
    chara_id               INTEGER NOT NULL,
    running_style          INTEGER NOT NULL CHECK (running_style BETWEEN 1 AND 4),
    same_style_count       INTEGER NOT NULL CHECK (same_style_count BETWEEN 1 AND 3),
    is_ace                 INTEGER NOT NULL CHECK (is_ace IN (0, 1)),
    motivation             INTEGER NOT NULL CHECK (motivation BETWEEN 1 AND 5),
    frame_order            INTEGER NOT NULL,
    finish_order           INTEGER NOT NULL CHECK (finish_order BETWEEN 1 AND 12),
    finish_time_ms         INTEGER NOT NULL,
    mid_race_order         INTEGER,          -- Thứ hạng tại 50% sân (từ race_scenario)
    late_entry_order       INTEGER,          -- Thứ hạng tại 66.7% sân (từ race_scenario)
    finish_hp              INTEGER,          -- HP tại thời điểm cán đích (freezeHpAtFinish)
    hit_zero_hp            INTEGER NOT NULL DEFAULT 0 CHECK (hit_zero_hp IN (0, 1)),
    start_delay_ms         INTEGER NOT NULL DEFAULT 0,
    is_late_start          INTEGER NOT NULL DEFAULT 0 CHECK (is_late_start IN (0, 1)),
    rushed_ms              INTEGER NOT NULL DEFAULT 0,
    had_duel               INTEGER NOT NULL DEFAULT 0 CHECK (had_duel IN (0, 1)),
    unique_procced         INTEGER NOT NULL CHECK (unique_procced IN (0, 1)),
    rare_skills_procced    INTEGER NOT NULL DEFAULT 0,
    normal_skills_procced  INTEGER NOT NULL DEFAULT 0,
    raw_score_total        INTEGER NOT NULL,
    base_score_placement   INTEGER NOT NULL,
    base_score_unique      INTEGER NOT NULL,
    base_score_skills      INTEGER NOT NULL,
    base_score_positioning INTEGER NOT NULL,
    base_score_total       INTEGER NOT NULL,
    adj_score_total        INTEGER NOT NULL,
    UNIQUE (round_id, trained_chara_id)
);

-- 6. Bản ghi kích hoạt cho MỌI skill trang bị trên Uma (cả procced=0 và procced=1)
CREATE TABLE uma_skill_activations (
    entry_id          INTEGER NOT NULL REFERENCES uma_race_entries(id) ON DELETE CASCADE,
    distance_type     INTEGER NOT NULL, -- Denormalized cho Archetype Playbook
    running_style     INTEGER NOT NULL,
    same_style_count  INTEGER NOT NULL,
    trained_chara_id  INTEGER NOT NULL,
    chara_id          INTEGER NOT NULL,
    skill_id          INTEGER NOT NULL,
    procced           INTEGER NOT NULL CHECK (procced IN (0, 1)),
    trigger_phase     INTEGER,          -- NULL nếu không nổ; 0=Early, 1=Mid, 2=Late/Spurt
    activation_count  INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (entry_id, skill_id)
) WITHOUT ROWID;

-- 7. Nhật ký tệp đã quét (tránh đọc lại file JSON hỏng/trùng lặp khi khởi động lại app)
CREATE TABLE ingested_files (
    filename          TEXT    PRIMARY KEY,
    file_size         INTEGER NOT NULL,
    mtime_unix        INTEGER NOT NULL,
    status            TEXT    NOT NULL CHECK (status IN ('ok', 'duplicate', 'invalid')),
    ingested_at       INTEGER NOT NULL
);

-- 8. Dự phòng cho Phase 4 (TP/RP Background Tracker — cập nhật ngay từ rp_info trong TT-*.json)
CREATE TABLE account_stamina_state (
    id                INTEGER PRIMARY KEY CHECK (id = 1),
    current_tp        INTEGER,
    max_tp            INTEGER,
    tp_full_at        INTEGER,
    current_rp        INTEGER,
    max_rp            INTEGER,
    rp_full_at        INTEGER,
    updated_at        INTEGER NOT NULL
);

-- ============================================================================
-- COMPOSITE INDEXES CHO CÁC TRUY VẤN CHỦ LỰC (< 2ms TRÊN 5,000+ TRẬN)
-- ============================================================================
CREATE INDEX idx_epochs_hash             ON lineup_epochs(lineup_hash);
CREATE INDEX idx_matches_epoch_time      ON matches(lineup_epoch_id, captured_at DESC);
CREATE INDEX idx_matches_time            ON matches(captured_at DESC);
CREATE INDEX idx_entries_snapshot_time   ON uma_race_entries(trained_chara_id, used_parfait, captured_at DESC);
CREATE INDEX idx_entries_chara_dist      ON uma_race_entries(chara_id, distance_type, trained_chara_id);
CREATE INDEX idx_entries_match           ON uma_race_entries(match_id);
CREATE INDEX idx_skills_snapshot         ON uma_skill_activations(trained_chara_id, skill_id, procced);
CREATE INDEX idx_skills_archetype        ON uma_skill_activations(distance_type, running_style, skill_id, same_style_count, procced);
```

---

## 4. Đánh giá Dung lượng & Hiệu năng Lưu trữ

Giả sử một người chơi chăm chỉ cày **`5,000` lượt chạy Team Trials** (tương đương gần 2 năm liên tục — ~`1.5 GB` tệp JSON thô nếu để nguyên):

| Bảng | Số dòng (5,000 trận) | Dung lượng ước tính |
|---|---|---|
| `matches` + `match_rounds` | `5,000` + `25,000` | `~1.8 MB` |
| `trained_uma_snapshots` | `~150` bản build | `~0.3 MB` |
| `uma_race_entries` | `75,000` dòng | `~6.5 MB` |
| `uma_skill_activations` (`WITHOUT ROWID`) | `~900,000` dòng (12 skill/Uma) | `~18–22 MB` (kèm 2 index) |
| **Tổng dung lượng `umahowa.db`** | — | **`~28–31 MB`** |

- **Tốc độ truy vấn**: Nhờ denormalize có kiểm soát 4 cột khóa nhỏ (`distance_type`, `running_style`, `same_style_count`, `trained_chara_id`) vào `uma_skill_activations` và đánh Index phủ (`Covering Index`), truy vấn **Archetype Skill Playbook** qua `1,000` trận chạy hoàn toàn bằng *Index-Only Scan* trong **`< 1.5 ms`** mà không cần đọc bảng chính hay `JOIN` ngược về `match_rounds`.
