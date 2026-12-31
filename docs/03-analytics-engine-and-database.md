# 03 — Mô hình Dữ liệu SQLite, Giải mã `race_scenario` & Thuật toán Thống kê Thực chứng

---

## 1. Luồng Ingest Một Lần (`Single-Pass Ingestion Pipeline`)

Để giao diện luôn phản hồi dưới `2ms` ngay cả khi người chơi tích lũy hàng nghìn lượt chạy Team Trials, `UmaHowa` **không bao giờ đọc lại các file `TT-*.json` hay giải mã lại chuỗi `race_scenario` lúc người dùng mở UI**. Mọi công đoạn trích xuất được thực hiện **đúng một lần duy nhất** ngay khi file xuất hiện.

```mermaid
sequenceDiagram
    participant Howa as Howa (version.dll)
    participant FS as captures/Team trials/
    participant Watcher as Rust Ingest Worker
    participant Decoder as race_scenario Binary Decoder
    participant DB as SQLite (umahowa.db WAL)
    participant UI as React View

    Howa->>FS: Atomic rename (.tmp -> TT-YYYYMMDD_HHMMSS_mmm.json)
    FS-->>Watcher: notify event (or startup catch-up scan)
    Watcher->>Watcher: Compute match fingerprint (dedup against horseACT dual-write)
    Watcher->>Decoder: Base64 decode -> Gzip inflate (flate2) -> Read LE structs (5 rounds)
    Decoder-->>Watcher: Phase ranks, skill proc IDs & phases, min HP / 0-HP flag, start delay, rushed
    Watcher->>DB: Single SQLite Transaction (insert snapshot, match, 5 rounds, 15 entries, skill procs)
    Watcher-->>UI: Emit "captures:ingested" Tauri event
```

### 1.1. Cơ chế Chống Trùng Lặp Dữ liệu (`Dual-Write Deduplication`)
Khi người dùng chạy song song cả `Howa` và `horseACT`, một lượt chạy Team Trials có thể sinh ra 2 file `TT-*.json` cách nhau vài mili-giây. Thay vì chỉ kiểm tra tên file, `ingest` tạo mã **`match_fingerprint` (`SHA-256`)** dựa trên tập `(round, race_instance_id, random_seed, team_total_score)` của cả 5 hiệp trong file. Nếu `match_fingerprint` đã tồn tại trong bảng `matches`, file trùng sẽ được đánh dấu đã quét và bỏ qua an toàn.

### 1.2. Giải mã Nhị phân `race_scenario` (`Base64 -> Gzip -> Little-Endian`)
Trường `race_scenario` trong mỗi phần tử của `race_result_array` là một chuỗi Base64 bọc luồng nén Gzip chứa các bản ghi nhị phân Little-Endian tuần tự (tham chiếu cấu trúc từ `hakuraku`):

| Khối nhị phân | Định dạng Little-Endian | Dữ liệu rút trích lưu vào SQLite |
|---|---|---|
| **Header** | `i32 max_length, i32 version` (`8 bytes`) | Kiểm tra tính hợp lệ và phân nhánh kích thước struct theo phiên bản. |
| **Frames (`0..F`)** | `f32 time` + `12 × HorseFrame` (`f32 distance, u16 lane, u16 speed, u16 hp, i8 temptation_mode, i8 block_front_idx`) | Xác định **thứ hạng tức thời** của từng Uma người chơi tại mốc giữa chặng (`Mid-Race`, `50%` quãng đường) và đầu khúc cua cuối (`Late-Race entry`, `66.7%` quãng đường); ghi nhận cờ **Rushed (`temptation_mode > 0`)** và **cờ cạn bình `hp == 0`** trước vạch đích. |
| **Horse Results (`12`)** | `i32 finish_order, f32 finish_time, f32 diff, f32 start_delay, ... f32 last_spurt_start_dist` | Ghi nhận `start_delay_ms` (cờ **Late Start** khi `> 80ms`) và khoảng cách bắt đầu `Last Spurt`. |
| **Events (`0..E`)** | `f32 frame_time, i8 event_type, i8 param_count, i32 params[N]` | Với sự kiện kích hoạt kỹ năng (`event_type == 3`), trích xuất `horse_idx` (`param[0]`), `skill_id` (`param[1]`), đối chiếu `frame_time` sang quãng đường để phân loại chặng kích hoạt (`0 = Early`, `1 = Mid`, `2 = Late/Spurt`). |

> [!TIP]
> Sau khi rút trích xong các chỉ số trên vào bảng SQLite, `UmaHowa` **không lưu chuỗi `race_scenario` thô vào trong `umahowa.db`** (file JSON gốc vẫn nằm nguyên vẹn trên ổ đĩa nếu người dùng muốn mở bằng Hakuraku). Nhờ vậy cơ sở dữ liệu của `5,000` trận Team Trials chỉ nặng chưa tới **`15 MB`**.

---

## 2. Thiết kế Lược đồ SQLite (`umahowa.db`)

```mermaid
erDiagram
    LINEUP_EPOCHS ||--o{ MATCHES : "groups"
    MATCHES ||--|{ MATCH_ROUNDS : "contains 5"
    TRAINED_UMA_SNAPSHOTS ||--o{ UMA_RACE_ENTRIES : "runs as"
    MATCH_ROUNDS ||--|{ UMA_RACE_ENTRIES : "has 3 player umas"
    UMA_RACE_ENTRIES ||--o{ UMA_SKILL_ACTIVATIONS : "triggers"

    LINEUP_EPOCHS {
        INTEGER id PK
        TEXT lineup_hash UK "Hash of 15 (distance_type, trained_chara_id)"
        INTEGER first_match_at
        INTEGER last_match_at
        INTEGER matches_count
    }

    TRAINED_UMA_SNAPSHOTS {
        INTEGER trained_chara_id PK
        INTEGER card_id
        INTEGER chara_id
        INTEGER speed
        INTEGER stamina
        INTEGER power
        INTEGER guts
        INTEGER wiz
        INTEGER rank_score
        TEXT aptitudes_json
        TEXT equipped_skills_json "Array of skill_id"
        TEXT support_cards_json
        TEXT factors_json
        INTEGER first_seen_at
        INTEGER last_seen_at
    }

    MATCHES {
        INTEGER id PK
        TEXT match_fingerprint UK
        TEXT source_filename
        INTEGER captured_at
        INTEGER lineup_epoch_id FK
        INTEGER raw_total_score
        INTEGER adjusted_total_score
        INTEGER used_parfait "1 if mood/parfait item used"
        INTEGER support_card_bonus "e.g. 1304 = +13.04%"
    }

    MATCH_ROUNDS {
        INTEGER id PK
        INTEGER match_id FK
        INTEGER round_num "1..5"
        INTEGER distance_type "1=Sprint,2=Mile,3=Med,4=Long,5=Dirt"
        INTEGER race_instance_id
        INTEGER weather
        INTEGER ground_condition
        INTEGER self_evaluate
        INTEGER opponent_evaluate
        INTEGER consecutive_wins
        INTEGER raw_round_score
        INTEGER adjusted_round_score
        TEXT style_comp_tag "e.g. 1F-2P or 2F-1P"
    }

    UMA_RACE_ENTRIES {
        INTEGER id PK
        INTEGER round_id FK
        INTEGER distance_type
        INTEGER trained_chara_id FK
        INTEGER chara_id
        INTEGER running_style "1=Front,2=Pace,3=Late,4=End"
        INTEGER same_style_count "1=Solo, 2=Dual, 3=Triple in round"
        INTEGER is_ace "1 if team_member_id == 1"
        INTEGER motivation "1..5"
        INTEGER finish_order "1..12"
        INTEGER mid_race_order "1..12 at 50% track"
        INTEGER late_entry_order "1..12 at 66.7% track"
        INTEGER survived_hp_zero "1 if HP hit 0 before finish"
        INTEGER is_late_start "1 if start_delay >= 0.08s"
        INTEGER is_rushed "1 if temptation_mode > 0"
        INTEGER unique_procced "0 or 1"
        INTEGER normal_skills_procced
        INTEGER raw_score_total
        INTEGER adj_score_placement
        INTEGER adj_score_unique
        INTEGER adj_score_skills
        INTEGER adj_score_positioning
        INTEGER adj_score_total
    }

    UMA_SKILL_ACTIVATIONS {
        INTEGER entry_id FK
        INTEGER skill_id
        INTEGER procced "0 or 1 (stored for every equipped skill)"
        INTEGER trigger_phase "NULL if missed; 0=Early, 1=Mid, 2=Late"
    }
```

> [!NOTE]
> Lưu cả các skill `procced = 0` và `procced = 1` trong `UMA_SKILL_ACTIVATIONS` cho mỗi trận của người chơi (khoảng `12 skill × 15 Uma = 180 dòng số nguyên nhỏ/trận`) giúp mọi câu truy vấn tỷ lệ nổ của **Current Build** lẫn **Archetype Playbook** (`800+` trận) chỉ cần chạy một lệnh ` AVG(procced), SUM(procced), COUNT(*) ... GROUP BY skill_id` đơn giản trên Composite Index `(distance_type, running_style, skill_id)` trong **`< 1ms`**!

---

## 3. Các Công thức & Quy tắc Thống kê Thực chứng

### 3.1. Chuẩn hóa Điểm số (`Adjusted Score`)
Điểm hiển thị trong game (`score` + `bonus_array` trong `chara_result_array` và `team_score_array`) bị nhân phồng bởi nhiều hệ số ngoại cảnh không phản ánh sức mạnh nội tại của bản build:
- Hệ số sức mạnh đội đối thủ (`Opponent Bonus` — phụ thuộc người chơi chọn đội trên, giữa hay dưới).
- Hệ số chuỗi thắng liên tiếp (`Consecutive Win Bonus`).
- Hệ số thẻ hỗ trợ tài khoản (`Support Card Bonus` — tăng dần theo thời gian chơi của tài khoản).
- Hệ số chủ lực (`Ace Bonus` `×1.1` trên `team_member_id == 1`).

**Quy tắc chuẩn hóa của `UmaHowa`**:
1. Mỗi mục điểm gốc (`raw_score_id` trong `score_array`) của từng Uma đã chứa trường `score` cơ sở trước khi cộng các phần tử nhân ngoại cảnh trong `bonus_array` (hoặc cho phép tách riêng từng `score_bonus_id`).
2. **`Adjusted Individual Score`** được tính từ tổng điểm cơ sở theo 4 nhóm (`Placement`, `Unique`, `Normal Skills`, `Positioning/Other`) nhân với hệ số `Support Card Bonus` hiện tại của tài khoản (và hệ số `Ace ×1.1` khi xem đóng góp thực trong đội hình, hoặc bỏ `Ace ×1.1` khi đọ công bằng 1v1 giữa 3 đồng đội cùng cự ly), đồng thời **khử bỏ biến thiên từ bậc đối thủ và chuỗi thắng**.
3. Các lượt chạy có sử dụng vật phẩm tăng Mood/Parfait (`use_item_id_array` không rỗng) được đánh dấu `used_parfait = 1`, hiển thị nổi bật bằng màu **Tím Berry (`#A855F7`)** trên biểu đồ nhưng **loại ra khỏi mẫu tính `Avg Adjusted` và `P10–P90` mặc định** để không làm sai lệch đường chuẩn.

### 3.2. Nhận diện Kỷ nguyên Đội hình (`Lineup Epoch` & `lineup_hash`)
- Mỗi đội hình được định danh bằng `lineup_hash` băm từ 15 bộ bốn **`(distance_type, trained_chara_id, running_style, is_ace)`** — nghĩa là thay bản train mới, đổi lối chạy (`FRONT` $\leftrightarrow$ `PACE`) hay đổi cờ `ACE` đều tạo ra một `lineup_hash` mới.
- Bảng `lineup_epochs` lưu chuỗi các đợt chạy liên tiếp theo thời gian (`Stints`, không đặt `UNIQUE` trên `lineup_hash`). Khi người chơi chạy 40 trận với đội A $\rightarrow$ thử 1 trận đội B (run 41) $\rightarrow$ lắp lại đúng đội A cũ (run 42), cửa sổ **`Current Lineup`** trên Screen 1 truy vấn theo `lineup_hash` hiện tại nên sẽ gom đúng **40 trận đầu + trận 42 (`41` trận)** mà không bị mất lịch sử.
- **Độc lập phạm vi trên Screen 2 (`Uma Deep-Dive`)**: Mọi thống kê chi tiết của một Uma (`Score Trend`, `Skill Audit`, `Snapshot History`, `Archetype Playbook`) truy vấn trực tiếp theo `trained_chara_id` / `(chara_id, distance_type)` / `(distance_type, running_style)` — **hoàn toàn không bị reset hay phụ thuộc vào việc người chơi thay đổi các Uma ở cự ly khác**.

### 3.3. Đo lường Biến thiên & Biểu diễn Biểu đồ Cỡ mẫu Lớn (`500 – 5,000+` trận)
Với tập điểm chuẩn hóa $S = \{s_1, s_2, \dots, s_N\}$:
- **`Floor (P10)`**: Phân vị thứ 10 của $S$.
- **`Ceiling (P90)`**: Phân vị thứ 90 của $S$.
- **`Relative Swing (%)`**:
  $$\text{Swing} = \frac{P_{90} - P_{10}}{2 \times \text{Mean}(S)} \times 100\%$$
  - Một Uma được gắn cờ **`Volatile / Boom-or-Bust`** ngay cả khi `Mean` cao nếu $\text{Swing} \ge 25\%$ (hoặc tỷ lệ trận rớt khỏi Top 5 $\ge 45\%$ kèm khoảng cách $(P_{90} - P_{10})$ lớn).

**Quy tắc vẽ biểu đồ không thất thoát độ biến thiên (chống lỗi làm phẳng của Mean và nhiễu giả của LTTB)**:
1. **Trên `Team Form Banner` (Screen 1 — trục thời gian)**:
   - Nếu $N \le 45$: Vẽ $N$ cột đơn lẻ.
   - Nếu $N > 45$: Chia chuỗi thời gian $N$ trận thành $B = 40$ cụm liên tiếp ($\approx \lceil N / 40 \rceil$ trận/cụm). Với mỗi cụm $b \in [1..40]$, trả về bộ ba `(p10_b, mean_b, p90_b)` để vẽ **40 viên nang nổi (`Range Capsules`)** kèm chấm `Mean`.
2. **Trên `Uma Score Consistency` (Screen 2 — bản build cố định)**:
   - Nếu $N \le 45$: Vẽ cột từng trận tô màu theo trạng thái nổ Unique (Xanh) vs xịt Unique (Đỏ).
   - Nếu $N > 45$ (hoặc khi người dùng chọn tab `Distribution`): Gom nhóm vào **14 cột `Score Distribution Histogram`** cố định (mỗi cột rộng `5,000 pts` từ `< 30k` đến `>= 90k`), tách tỷ lệ nổ/xịt Unique chồng màu trong từng cột để thấy rõ hình chuông 1 đỉnh hay phân phối 2 đỉnh Bimodal.

### 3.4. Quy tắc Sinh `Data Observations` & `Automated Snapshot Diff`
Chỉ phát sinh nhận xét từ tập luật thống kê xác định (Deterministic Rules) khi cỡ mẫu đạt ngưỡng tối thiểu ($N \ge 10$):

1. **`Style Overlap` (`DUAL FRONT` / `TRIPLE PACE`...)**: Khi `same_style_count >= 2`, tính tỷ lệ `%` số trận mỗi Uma trong nhóm trùng lối chạy giữ vị trí dẫn đầu nhóm ở `mid_race_order`.
2. **`Unique Miss Impact` (`UNIQUE MISS`)**: Khi tỷ lệ nổ Unique $< 60\%$, tính hiệu số `AVG(adj_score_total | unique_procced = 1) - AVG(adj_score_total | unique_procced = 0)` và sự sụt giảm `AVG(finish_order)`.
3. **`Stamina Depletion` (`0 HP DRAIN`)**: Khi `AVG(survived_hp_zero) >= 0.20` (từ `20%` số trận trở lên bị về `0 HP` trước đích — đặc biệt phổ biến trên sân `Long 3000m–3200m` hoặc khi bị `Rushed`).
4. **`Automated Snapshot Diff` (So sánh Snapshot $A$ và Snapshot $B$)**:
   - Đọ chênh lệch trực tiếp 5 chỉ số (`SPD`, `STA`, `POW`, `GUTS`, `WIT`), tổng số skill mang theo, và mode của `style_comp_tag` (`Solo Front` vs `Dual Front`).
   - Đọ chênh lệch đóng góp điểm từ Unique (`adj_score_unique`).
   - Tìm tập hiệu đối xứng của danh sách skill (`Dropped Skills` có tỷ lệ nổ $\ge 60\%$ ở bản tốt hơn, và `Added Skills` có tỷ lệ nổ $< 15\%$ ở bản kém hơn gây lãng phí SP).

---

## 4. Ranh giới Thuật toán Cố định (Explicit Algorithmic Non-Goals)

Để giữ mã nguồn luôn gọn sạch và không bao giờ đưa ra thông tin sai lệch cho người dùng, các mục sau bị **loại bỏ chủ đích**:

| Hạng mục KHÔNG làm | Lý do kỹ thuật |
|---|---|
| **Machine Learning / Dự đoán điểm bằng AI** | Tốn tài nguyên, hộp đen không giải thích được và không cần thiết khi thống kê phân vị `P10–P90` trên SQLite đã chỉ ra chính xác điểm yếu thực tế. |
| **Giả lập ngược DSL điều kiện skill để đoán lý do skill xịt** | Luồng `race_scenario` không lưu biến raycast/collision nội bộ của server (`overtake_target_time`, `blocked_side_continuetime`) và không lưu kết quả roll xúc xắc `Wit check`. Mọi phỏng đoán đều có xác suất sai và tạo gánh nặng bảo trì khổng lồ. |
| **Phát biểu nhân quả chủ quan không kiểm chứng được** *(VD: "Tranh đầu thua đồng đội A")* | Trên sân có 9 Uma của đối thủ/NPC cùng cạnh tranh. Hệ thống chỉ in số liệu quan sát khách quan (*"A đứng hạng 1 ở Mid-race 62% trận, B chỉ 19%"*). |
