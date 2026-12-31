# 01 — Đặc tả Yêu cầu Sản phẩm (PRD) & Thiết kế UX/UI

> **Tham chiếu thiết kế trực quan**: [Figma — UmaHowa v2 Tactical Squad Concept](https://www.figma.com/design/Pl8qtTjuGJZ53Wl8AKHiWm)  
> **Ngôn ngữ giao diện (UI Locale)**: **100% Tiếng Anh (English)**  
> **Tỉ lệ khung cửa sổ mục tiêu**: **`16:9` (`1600 × 900` logical px, hỗ trợ co giãn responsive trên màn hình lớn hơn)**

---

## 1. Chân dung Người dùng & Bài toán Cốt lõi

Khác với hướng BI Dashboard cũ, người chơi mở `UmaHowa` sau các lượt chạy Team Trials không quan tâm tới thứ hạng bảng xếp hạng hiện tại (vốn xem trực tiếp trong game), mà cần câu trả lời tức thì cho **5 câu hỏi thực chiến**:

1. **Phong độ đội hình gần đây ra sao?** Điểm thực chất (sau khi loại bỏ nhiễu từ bậc đối thủ và trận cắn item `Parfait`) đang đi lên, đứng yên hay tụt dốc? Biên độ dao động của cả đội có đầm không?
2. **Mắt xích nào đang kéo tụt đội hình?** Không chỉ con Uma có điểm trung bình bét bảng (*Low Output*), mà cả con Uma có điểm trung bình nhìn tưởng ổn nhưng **biến thiên cực mạnh (*Boom-or-Bust*)** — lúc ăn may nổ hết skill thì điểm vọt cao, lúc xịt thì thủng đáy phá hỏng lượt săn High Score của cả đội.
3. **Vì sao con Uma đó mất điểm?** Nó mất điểm ở khâu *Về đích (Placement)*, *Nổ Unique*, *Số lượng Skill thường*, hay *Giữ vị trí (Positioning)* khi đặt cạnh 2 đồng đội cùng cự ly? Có bị kẹt do xếp trùng lối chạy (ví dụ 2 Front Runner cùng hàng) hay bị cạn sạch Stamina (`0 HP`) ở cự ly dài không?
4. **Build lại hoặc thay người khác vào vị trí đó thì nên lấy Skill gì?** Trên bản build hiện tại skill nào đang nổ đều, skill nào `0%` phí SP? Và nhìn rộng ra toàn bộ lịch sử hàng trăm trận từng chạy ở tổ hợp `Distance × Running Style` đó (VD: `Mile · Front`), những skill nào đã được chứng minh nổ >85% để tự tin mua lại cho con Uma kế nhiệm?
5. **Bản train mới có thực sự tốt hơn bản cũ không?** Khi thay một bản train mới (`trained_chara_id` mới) vào đội, điểm tăng hay giảm bao nhiêu so với các snapshot trước đó, và sự chênh lệch ấy đến từ thay đổi chỉ số/skill/đội hình nào?

---

## 2. Hệ thống Thị giác & Design Tokens (`Tracen Daylight`)

### 2.1. Typography
- **UI & Nội dung chính**: `Nunito` (`SemiBold`, `Bold`, `ExtraBold`, `Black`) — nét bo tròn hiện đại, mang cảm giác gần gũi của giao diện game Nhật Bản, dễ đọc ở kích thước nhỏ.
- **Số liệu, Huy hiệu & Tiêu đề khối**: `Outfit` (`Bold`, `ExtraBold`) — hình học sắc gọn giúp các con số điểm (`1,048,250`), chỉ số (`1,588`) và nhãn cự ly nổi bật rõ ràng.
- **Cú pháp điều kiện kỹ thuật (`Raw` DSL)**: `JetBrains Mono` (`Medium`).

### 2.2. Bảng màu Ngữ nghĩa Đồng nhất (Unified Semantic Palette)

> [!IMPORTANT]
> Toàn bộ ứng dụng tuân thủ nghiêm ngặt quy ước màu dưới đây để người chơi không bao giờ bị nhầm lẫn ý nghĩa màu sắc giữa các màn hình.

1. **Nền & Bề mặt Sân đấu (`Surfaces`)**:
   - Canvas nền chính: `#F2F6F0` (trắng ngà pha xanh lá mạ dịu mắt, xóa cảm giác xám lạnh văn phòng).
   - Card tiêu chuẩn: `#FFFFFF`, viền mềm `#DCE6DF`, khối phụ bên trong card `#F5F7F5`.
   - Nền cột cự ly sân cỏ (`Turf Lanes` — Sprint, Mile, Medium, Long): `#EBF7EE`.
   - Nền cột cự ly sân đất (`Dirt Lane` — Dirt): `#FBF1E8`.

2. **Huy hiệu 5 Cự ly (`Distance Badges` — Tối giản, không ghi kèm chữ Turf/Dirt thừa)**:
   - `SPRINT`: `#E84393` (Hồng đậm)
   - `MILE`: `#22A85A` (Xanh lá tươi)
   - `MEDIUM`: `#F39C12` (Cam hổ phách)
   - `LONG`: `#2574C7` (Xanh dương đậm)
   - `DIRT`: `#A85832` (Nâu đất nung)

3. **Hệ màu 5 Chỉ số (`Stats`) & Tái sử dụng trên Thanh Cơ cấu Điểm (`Score Breakdown`)**:
   - **`SPD` — True Blue (`#2563EB`, nền `#EFF6FF`)** $\leftrightarrow$ Tái sử dụng cho khúc điểm **`Unique`** trên thanh `Score Breakdown`.
   - **`STA` — Crimson Red (`#E11D48`, nền `#FFF1F2`)** $\leftrightarrow$ Dùng cho trạng thái cảnh báo đỏ / cạn HP.
   - **`POW` — Amber Gold (`#F59E0B`, nền `#FFFBEB`)** $\leftrightarrow$ Tái sử dụng cho khúc điểm **`Normal Skills`**.
   - **`GUTS` — Deep Pink (`#DB2777`, nền `#FDF2F8`, viết đủ `GUTS`, không viết tắt `GUT`)** $\leftrightarrow$ Tái sử dụng cho khúc điểm **`Placement`**.
   - **`WIT` — Emerald Green (`#16A34A`, nền `#F0FDF4`)** $\leftrightarrow$ Tái sử dụng cho khúc điểm **`Positioning`**.

4. **Phân hạng Skill (`Skill Tiers` — Tránh nhầm lẫn giữa Unique và Evolved)**:
   - **`UNIQUE`**: **Xanh dương (`#2563EB` / nền `#DBEAFE`)** — áp dụng xuyên suốt từ viền ô Skill Thumbnail, thanh `Score Breakdown` tới badge trong bảng `Snapshot Diff`.
   - **`EVOLVED`**: **Hồng (`#EC4899` / nền `#FCE7F3`)** — dành riêng cho kỹ năng tiến hóa (Evo skill).
   - **`RARE` (Gold)**: **Vàng cam (`#F59E0B` / nền `#FEF3C7`)**.
   - **`NORMAL` / `INHERITED`**: **Xám lam (`#64748B` / nền `#F1F5F9`)**.

5. **Biểu đồ Phong độ Đội (`Team Form Strip`)**:
   - **`High Roll` (`> P90`)**: Vàng kim (`#EAB308`) — mang cảm giác "nổ hũ / kỷ lục điểm cao".
   - **`In P10–P90 Band`**: Xanh lục sân cỏ (`#22A85A`) — chiếm đa số trận bình thường, tạo sự êm mắt.
   - **`Bust` (`< P10`)**: Đỏ (`#EF4444`) — báo hiệu trận rớt đáy bất thường.
   - **`Parfait Boosted`**: **Tím Berry (`#A855F7`)** — đánh dấu nổi bật lượt chạy có dùng vật phẩm tăng Mood (được tách riêng khỏi phép tính điểm trung bình chuẩn hóa để không gây ảo tưởng phong độ).

---

## 3. Kiến trúc Màn hình Hai Tầng (`1600 × 900`)

Để không nhồi nhét thông tin phân tích sâu của một Uma vào một ngăn kéo hẹp `1/3` màn hình (vừa thiếu chỗ vừa tạo khoảng trống chết bên dưới đội hình trên khung `16:9`), luồng trải nghiệm Team Trials được tách thành **2 màn hình toàn khung `1600 × 900`**.

```mermaid
flowchart LR
    S1["Screen 1: Squad Overview (1600x900)<br/>5 Vertical Distance Columns x 3 Uma Cards"]
    S2["Screen 2: Uma & Archetype Deep-Dive (1600x900)<br/>Variance + Skill Audit & Playbook + Snapshot Diff"]
    TT["Popover: Static Skill Hover Tooltip<br/>Adaptive 1-Trigger vs Multi-Trigger | Natural vs Raw"]

    S1 -- "Click any Uma Card" --> S2
    S2 -- "'< Back to Squad' button" --> S1
    S2 -- "1-Click Teammate Pills in Top Bar" --> S2
    S2 -. "Hover any Skill Row" .-> TT
```

---

### 3.1. Screen 1 — `Squad Overview` (`1600 × 900`)

#### A. Top Companion Header (`52px`)
- **Cụm trái**: Logo `UmaHowa` + các tab chuyển nhanh module dạng viên thuốc (`Team Trials` [Active], `TP / RP` hiển thị nhanh chỉ số hiện tại khi module mở, `Uma Roster`).
- **Cụm phải**:
  - **Bộ chọn cửa sổ mẫu (`Sample Window Selector`)**: `Current Lineup (N)` *(mặc định — tính từ thời điểm đội hình thay đổi bất kỳ `trained_chara_id` nào)* | `Last 50` | `Last 100` | `All`.
  - **Nút lọc `Focus Issues (K)`**: Làm nổi bật viền đỏ/cam cho các thẻ Uma đang bị phát hiện là mắt xích yếu hoặc dao động quá lớn.
  - **Trạng thái kết nối `Howa`**: Pill xanh `Howa v0.1.0 Live` (hoặc vàng/đỏ nếu `status.json` báo `degraded` / chưa cài đặt).

#### B. Team Form & Stability Banner (`114px`)
- **Khối tóm tắt bên trái**:
  - Nhãn ngữ cảnh: số trận trong epoch hiện tại & trạng thái chuẩn hóa (`NORMALIZED FOR OPPONENT TIER & PARFAIT`).
  - Điểm trung bình chuẩn hóa toàn đội (`avg adj pts`) + pill so sánh với epoch đội hình liền trước (`+28,400 vs prev lineup · Trending Up`).
  - Dải ổn định `P10–P90 Band` (kèm `%` biên độ dao động toàn đội) và thông báo ngắn gọn nếu có snapshot mới vừa thay vào đang cải thiện điểm.
- **Khối biểu đồ bên phải (Thích ứng tự động theo số trận `N`)**:
  - Khi **`N <= 45` trận**: Hiển thị từng cột bo tròn đại diện cho từng lượt chạy theo thứ tự thời gian.
  - Khi **`N > 45` trận** (ví dụ `100`, `500`, `1,000+` trận): Tự động chuyển sang **40 cột `P10–P90 Range Capsules + Mean Dot`** (chia `N` trận thành 40 cụm thời gian; mỗi cột vẽ đoạn thẳng từ đáy `P10` tới đỉnh `P90` kèm chấm `Mean`), đảm bảo luôn giữ trọn thông tin cả xu hướng lẫn độ biến thiên mà không làm phẳng dữ liệu.

#### C. Bàn Đội Hình 5 Cột Dọc (`5-Column Squad Formation`)
- Chia đều chiều ngang thành **5 cột dọc**: `SPRINT`, `MILE`, `MEDIUM`, `LONG`, `DIRT` — lấp khít khung `16:9` không dư khoảng trống.
- **Đỉnh mỗi cột**: Huy hiệu cự ly, nhãn đánh giá nhanh của cột (`Top Carry`, `1 Weak Link`, `1 High-RNG Build`...) và điểm trung bình chuẩn hóa của cự ly đó.
- **3 Thẻ `Chara Squad Card` xếp dọc trong mỗi cột** (tổng 15 thẻ, **không** hiển thị nhãn `Slot 2 / Slot 3`, **không** hiển thị Rank chữ `UG/UF` vô nghĩa):
  1. **Định danh**: Khung ảnh **Uma Thumbnail** (`44×44`, viền mang màu `color_main` của nhân vật; fallback hình bóng Silhouette khi chưa có ảnh) + Tên Uma + Lối chạy (`FRONT`, `PACE`, `LATE`, `END`, chỉ đính kèm `· ACE` cho vị trí chủ lực nhận hệ số Ace) + Điểm trung bình chuẩn hóa cá nhân (`avg adj`).
  2. **Thanh 12 đốt Độ ổn định (`12-Segment P10–P90 Spread Meter`)**:
     - Hiển thị khoảng điểm `P10–P90` và nhãn độ lệch (`Stable (±8%)` vs `Volatile (±37%)` / `Busts 52%`).
     - Bóc tách trực quan 2 loại vấn đề: con Uma điểm thấp đều (vệt màu nằm tụt hẳn về bên trái) và con Uma **Boom-or-Bust** (điểm trung bình khá nhưng vệt màu cam/đỏ bè rộng khắp thanh 12 đốt).
  3. **Diagnostic Status Pill**: 1 dòng tóm tắt thực chứng ngắn gọn ở chân thẻ (VD: `Lowest Avg · Unique procs 33%`, `Boom-or-Bust · Avg hides busts`, `0 HP Drain in 45% of Long runs`, hoặc nhãn xanh dương `New Snapshot (+9,400 vs #3,846)`).

---

### 3.2. Screen 2 — `Uma & Archetype Deep-Dive` (`1600 × 900`)

Mở ra khi người dùng click vào bất kỳ thẻ Uma nào ở Screen 1.

#### Thanh Điều hướng Nhanh (`Drill-Down Bar` — `52px`)
- Nút `< Back to Squad` + Huy hiệu cự ly hiện tại (`MILE`) + **3 nút chuyển nhanh giữa 3 đồng đội cùng cự ly** (hiển thị tên + điểm TB của từng người để nhảy qua lại đối chiếu trong 1 click) + Nhãn Snapshot đang xem (`Viewing: Snapshot #3,853 · Current · 42 races`).

#### Cột 1 (`484px` — Trái): Hồ sơ, Biến thiên Điểm & Đọ Cơ cấu Điểm
1. **Thẻ Hồ sơ Nhân vật (`Auto-hug height`)**:
   - Ảnh **Uma Thumbnail** (`56×56`), Tên Uma, Lối chạy + Aptitudes (`Turf A · Mile A · Front A`), huy hiệu chênh lệch so với trung bình cự ly (`-18.9k vs Mile Avg`).
   - Dải **5 pill chỉ số chuẩn màu**: `SPD`, `STA`, `POW`, `GUTS`, `WIT`.
2. **Thẻ `Score Trend & Consistency`**:
   - 3 ô chỉ số phân vị: **`FLOOR (P10)`** (kèm `%` số trận sập hầm), **`AVG ADJUSTED`** (kèm hạng về đích trung bình), **`CEILING (P90)`**.
   - **Biểu đồ thích ứng**:
     - Khi ít trận (`N <= 45`): Biểu đồ cột từng trận phân tách màu rõ rệt (ví dụ các trận nổ Unique màu xanh vs xịt Unique màu đỏ để phơi bày phân phối 2 đỉnh Bimodal).
     - Khi nhiều trận (`N > 45`, hoặc qua nút chuyển chế độ xem): **Biểu đồ Phân phối Điểm (`Score Distribution Histogram` — 12–15 cột theo bậc `5,000 pts`)** — cố định số cột với mọi cỡ mẫu kể cả `5,000` trận, nhìn ngay ra hình chuông 1 đỉnh (ổn định) hay 2 đỉnh tách rời (Boom-or-Bust).
   - **Khối `Data Observations`**: Đặt trên nền xám dịu `#F5F7F5` hài hòa với card, nhấn mạnh bằng các tag màu (`DUAL FRONT`, `UNIQUE MISS`, `0 HP DRAIN`) và câu thống kê thực chứng ngắn gọn (VD: `1st at Mid-race: Suzuka 62% vs Maruzensky 19%`, `Avg finish drops 2.1 -> 9.4 (-34.3k pts in 67% runs)`).
3. **Thẻ `Score Breakdown vs Teammates`**:
   - Đặt cả 3 Uma cùng cự ly lên 3 thanh ngang xếp chồng 4 khúc màu (`Placement` Hồng đậm, `Unique` Xanh dương, `Normal Skills` Cam vàng, `Positioning` Xanh lục) kèm dòng số liệu chi tiết từng hạng mục và tỷ lệ vào Podium (`Top 3`) ngay dưới mỗi thanh.

#### Cột 2 (`536px` — Giữa): Kiểm chứng Skill Hiện tại & Cẩm nang Archetype
1. **Nửa trên — `Current Build Skill Audit`**:
   - Liệt kê các skill đang trang bị trên Snapshot hiện tại: ô **Skill Icon Thumbnail** (`32×32`, viền màu theo đúng phân hạng Unique/Evolved/Rare/Normal) + Tên tiếng Anh.
   - **Quy tắc chống nhiễu `%`**: Mỗi hàng **chỉ có duy nhất 1 con số `%` ở badge bên phải** là **Tỷ lệ kích hoạt thực tế** (`33.3% · Low`, `85.7% · Reliable`, `0.0% · 0 Procs`).
   - Dòng phụ bên trái chỉ hiển thị dữ liệu thực chứng từ SQLite: `14 / 42 races · Procced: 72.4k avg | Missed: 38.1k avg` hoặc `36 / 42 races · Most active in Mid-Race` — tuyệt đối không chứa văn mẫu phỏng đoán lý do tạch điều kiện.
2. **Nửa dưới — `Archetype Skill Playbook` (VD: `Mile · Front · 810 Historical Races`)**:
   - Tổng hợp tỷ lệ nổ lịch sử của toàn bộ các skill từng được bất kỳ Uma nào mang vào chạy ở đúng tổ hợp `Distance × Running Style` đó trên tài khoản người dùng.
   - Phụ đề thuần số liệu thống kê SQLite: số lần nổ / tổng số trận, số lượng snapshots & số lượng Umas đã kiểm chứng (`Recorded across 6 snapshots (4 Umas)`), hoặc tự động tách tỷ lệ nổ giữa `Solo Front` vs `Multi-Front` khi dữ liệu có cả 2 ngữ cảnh đội hình.

#### Cột 3 (`508px` — Phải): Lịch sử Snapshot & So sánh Tự động (`Build Diff`)
1. **Nửa trên — `Snapshot History`**:
   - Danh sách các phiên bản `trained_chara_id` của Uma đó từng tham chiến ở cự ly này (`CURRENT`, `BEST`, `ARCHIVED`).
   - Mỗi thẻ hiển thị khoảng thời gian sử dụng, tổng số trận, `avg adj` (kèm chênh lệch so với bản hiện tại), `Avg Finish`, dải 5 chỉ số, tổng số skill và cấu trúc lối chạy của đội lúc đó (`Solo Front` vs `Dual Front`). Người dùng có thể click chọn bất kỳ snapshot cũ nào để đối chiếu.
2. **Nửa dưới — `Automated Snapshot Diff` (`Why #Old Beat/Lost to Current`)**:
   - Dải chip tóm tắt thay đổi nền tảng: độ lệch các chỉ số chính (`WIT: 1165 -> 1023 (-142)`), độ lệch tổng số skill (`Skills: 14 -> 11 (-3)`), và thay đổi ngữ cảnh đồng đội (`Solo Front -> Dual Front`).
   - Danh sách các nhân tố tạo ra chênh lệch điểm được sắp xếp theo mức độ ảnh hưởng: thay đổi tỷ lệ nổ Unique, các skill hiệu quả cao ở bản cũ bị lược bỏ ở bản mới, và các skill mới thêm vào nhưng nổ `0%` gây lãng phí SP.

---

## 4. Đặc tả Component `Skill Hover Tooltip`

Khi người dùng rê chuột vào bất kỳ hàng skill nào ở Cột 2 hoặc Cột 3, một Popover tĩnh (`372px` rộng, tự động lật hướng tránh tràn mép cửa sổ nhờ `Floating UI`) hiển thị thông tin tra cứu từ `catalog.json`:

### 4.1. Các trường thông tin được tinh lọc
1. **Header**:
   - `Skill Icon Thumbnail` (`40×40`, viền màu theo Rarity) + Tên tiếng Anh của skill.
   - Dải tag định tính:
     - Phân hạng: `UNIQUE` (Xanh dương) | `EVOLVED` (Hồng) | `RARE` (Vàng cam) | `NORMAL` / `INHERITED` (Xám lam).
     - Cơ chế kích hoạt: `GUARANTEED` (bỏ qua kiểm tra Wit) | `WIT CHECK` (phụ thuộc chỉ số Wit).
     - Chi phí gốc (nếu có): `160 SP`, `200 SP`... *(tự động ẩn trên Unique gốc và Evolved skill)*.
     - Nhãn máy chủ (nếu skill mới chỉ có ở JP): `JP · UNRELEASED EN`.
   - Với `EVOLVED` skill: hiển thị thêm dòng nguồn gốc `Evolved from: <Tên Gold Skill gốc>`.
2. **Mô tả chữ (`1 đoạn duy nhất`)**:
   - Sử dụng trường mô tả chi tiết dễ hiểu (`endesc` từ dữ liệu GameTora, fallback sang `desc_en`), loại bỏ việc in lặp 2 đoạn mô tả văn hoa dài dòng.

### 4.2. Quy tắc Bố cục Thích ứng theo Số lượng Trigger (`condition_groups`)
- **Trường hợp 1 — Skill 1 nhóm điều kiện (`triggers.length == 1`, chiếm >90% skill)**:
  - **Khối `EFFECTS`** (tiêu đề trái `EFFECTS`, góc phải `Base Duration: X.Xs`): Danh sách hàng dọc co giãn hiển thị 1, 2 hoặc 3+ hiệu ứng cùng lúc:
    - Hiệu ứng tăng chỉ số/tốc độ/gia tốc: nền xanh lá nhạt (`#EBF7EE`), số dương màu xanh đậm (`+0.45`).
    - Hiệu ứng hồi thể lực tức thời: nền xanh dương nhạt (`#EFF6FF`), đính tag `Instant` / `Instant · Self` (`+3.5%`, `+5.5%`).
    - Hiệu ứng Debuff lên đối thủ: nền hồng đỏ (`#FFF1F2`), đính tag mục tiêu **`All Enemies Ahead`** / tương ứng và số âm màu đỏ (`-0.20`).
  - **Khối `CONDITIONS (12-RUNNER TT)`**: Tách rõ nhãn `PRECONDITION` (nếu có) và `TRIGGER`, hoặc tách `EITHER` / `OR` khi điều kiện chứa toán tử nhánh `@`.
- **Trường hợp 2 — Skill đa chặng / đa tầng điều kiện (`triggers.length > 1`, phổ biến trên các Unique đời mới tại JP)**:
  - Gom thành các hộp tự chứa **`TRIGGER 1`**, **`TRIGGER 2`**, **`TRIGGER 3`**.
  - **Mỗi hộp `TRIGGER N`** hiển thị trọn gói: `Base Duration` riêng của chặng đó ở góc phải + `Conditions` của chặng đó + dòng `Effect` riêng của chặng đó (đính kèm nhãn **`Special Scaling`** màu vàng cam khi hiệu ứng có hệ số `value_scale`).

### 4.3. Hai Chế độ Hiển thị Điều kiện Thuần khiết: `[Natural | Raw]`
Công tắc `[Natural | Raw]` trên tiêu đề điều kiện (đồng bộ với User Preference toàn cục) đảm bảo **không bao giờ pha trộn nửa chữ tự nhiên nửa tên biến code**:
- **`Natural` (Mặc định)**: Dịch 100% sang các chip tiếng Anh tự nhiên dễ hiểu (`Mile`, `Second Half of Mid-Race`, `Never Rushed`, `Rank 6th–8th (50–70%)`), trong đó mọi điều kiện `order_rate` được quy đổi sẵn sang thứ hạng thực tế trên **đường đua 12 ngựa của Team Trials**.
- **`Raw` (Dành cho người chơi kỳ cựu)**: Hiển thị nguyên bản cú pháp điều kiện của game bằng font `JetBrains Mono` (`distance_type==2`, `&phase_laterhalf_random==0`, `&order_rate>50 (TT: Rank > 6)`).

---

## 5. Phạm vi Ngoài Team Trials (Khung UX Mở rộng)

1. **System Tray & Background Behavior**:
   - Đóng cửa sổ chính (`X`) mặc định thu gọn ứng dụng xuống khay hệ thống Windows (có tùy chọn đổi thành thoát hẳn trong Settings, và menu chuột phải ở Tray gồm: `Open UmaHowa`, `Howa Status: Active/Idle`, `Quit`).
   - Khi nằm dưới Tray, ứng dụng vẫn âm thầm ingest ngay lập tức mọi file `TT-*.json` mới mà `Howa` ghi ra đĩa.
2. **Màn hình Quản lý `Howa.dll` & Settings (Modal / Drawer gọn từ Top Bar)**:
   - Bấm vào viên pill `Howa Status` trên Top Bar mở bảng kiểm soát `Howa`: đường dẫn thư mục game Steam, phiên bản `Howa` đang cài, trạng thái đồng hành cùng `Hachimi Edge` (nếu có), nút `Install / Update / Remove Howa`, kết quả kiểm tra `SAC Pre-Flight`, và nút mở nhanh thư mục log/captures.
3. **Placeholder sẵn trên Top Bar cho Phase mở rộng**:
   - Viên pill `TP / RP` và `Uma Roster` được thiết kế sẵn vị trí trên thanh điều hướng đỉnh để khi `Howa.dll` bổ sung module xuất dữ liệu tương ứng, giao diện mở rộng tự nhiên mà không cần thay đổi khung sườn ứng dụng.
