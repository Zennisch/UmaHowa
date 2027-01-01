# Phase 2 QA Issues & Root-Cause Investigation Report

- **Ngày ghi nhận**: 2027-01-01
- **Nhánh hiện tại**: `feature/phase-2-tactical-ui`
- **Trạng thái**: `Resolved (Verified via MCP tauri Visual QA)`
- **Tệp dữ liệu kiểm chứng (Baseline)**: `%LOCALAPPDATA%\UmaHowa\captures\Team trials\TT-20270101_001516_525.json` + 2 ảnh chụp `Score Info` trong game + Figma `Pl8qtTjuGJZ53Wl8AKHiWm`.

---

## Tổng hợp 6 Vấn đề & Kết quả Điều tra

### Issue #1 — Tên Skill đang dùng bản dịch thô JP (`enname`) thay vì bản dịch chính thức Global (`name_en`)
- **Mức độ**: `High`
- **Biểu hiện thực tế**: Trong UI hiện `"Red Flame Gear/LP1211-M"`, `"Ruler of Mile"`, `"Archline Professor"`, `"Gear Change"` thay vì tên chính thức trên bản Global Steam là `"Red Shift/LP1211-M"`, `"Mile Maven"`, `"Professor of Curvature"`, `"Changing Gears"`.
- **Nguyên nhân gốc (đã kiểm chứng trên `skills.79164a62.json`)**:
  - Trong schema của GameTora:
    - **`name_en`** mới là tên bản dịch chính thức Global Steam (`100041` → `"Red Shift/LP1211-M"`, `200331` → `"Professor of Curvature"`, `200681` → `"Mile Maven"`, `200691` → `"Keen Eye"`, `201051` → `"Changing Gears"`, `110031` → `"Certain Victory"`).
    - **`enname`** là bản dịch thô (fan/JP translation) của GameTora (`"Red Flame Gear/LP1211-M"`, `"Archline Professor"`, `"Ruler of Mile"`, `"Gear Change"`).
  - Trong [uma-howa-data/scripts/lib/compiler.mjs](file:///D:/05_Project/uma-howa-data/scripts/lib/compiler.mjs#L43-L45), hàm `resolveSkillName` đang đặt thứ tự ưu tiên sai (`raw.enname || raw.name_en`) ở cả skill cha lẫn `gene_version`!
- **Hướng xử lý đề xuất**:
  1. Đổi lại thứ tự ưu tiên trong `uma-howa-data/scripts/lib/compiler.mjs`: `raw.loc?.en?.name_en || raw.name_en || raw.enname || raw.jpname` (tương tự cho `gene_version`: `s.loc?.en?.gene_version?.name_en || gv.name_en || s.loc?.en?.name_en || s.name_en || gv.enname || s.enname || parentName`).
  2. Tương tự kiểm tra lại `desc`: trong GameTora, `desc_en` là mô tả chính thức trong game, còn `endesc` là mô tả chi tiết ngắn gọn (giữ `endesc || desc_en` theo Spec 01 §4.1 là đúng ý định ban đầu, chỉ đảo lại `name`).
  3. Chạy lại `build:local` + `test` ở `uma-howa-data`, cập nhật `src-tauri/assets/catalog.baseline.json` (và người dùng push `uma-howa-data` để GitHub Pages cập nhật `catalog.json` mới).

---

### Issue #2 — `Raw` Condition trong `Skill Hover Tooltip` chưa đúng Contract Thiết kế Figma
- **Mức độ**: `Medium`
- **So sánh thực tế vs Figma (`frame 24:927` — `RawDslBlock`)**:
  - **Hiện tại ([SkillHoverTooltip.tsx](file:///D:/05_Project/uma-howa/src/components/skill/SkillHoverTooltip.tsx#L305-L319))**: Đang vẽ hộp nền đen `#16221C` với 1 dòng dính liền `COND: is_finalcorner==1&order<=5&order_rate<=50`, không tách dòng từng mệnh đề `&`, không có gợi ý quy đổi `(TT: Rank <= 6)`, và có nhãn `COND:` thừa.
  - **Contract Figma (`RawDslBlock`, `frame 24:968`)**:
    - Nền sáng đồng bộ với `Tracen Daylight` (`#F5F7F5` / viền `#DCE6DF`, chữ `JetBrains Mono` màu `#1E293B`), không dùng hộp đen lạc tông.
    - **Mỗi mệnh đề `&` nằm trên 1 dòng riêng** (giống GameTora):
      ```text
      is_finalcorner==1
      &order<=5
      &order_rate<=50 (TT: Rank <= 6)
      ```
    - Tự động tách nhánh `@` thành 1 dòng `@` riêng giữa các nhánh `OR`.
    - Tự động nối hậu tố `(TT: Rank ...)` cho mọi dòng chứa `order_rate`.
    - Nếu có `precondition`, hiển thị nhãn `PRECONDITION` riêng phía trên rồi mới tới `TRIGGER`.

---

### Issue #3 — `Score Trend & Consistency` chưa đúng Contract Figma & Histogram/Runs chưa tận dụng không gian
- **Mức độ**: `Medium`
- **So sánh thực tế vs Figma (`frame 13:556–13:607`) & Ảnh thực tế (464 Races)**:
  1. **Sai lệch với Contract Figma**:
     - `RaceByRaceBars` trên Figma nằm trong **1 khung bo tròn nền `#F5F7F5`** (`height: 110px`), gồm `30` cột gần nhất sát nhau (`height: 66px`, kéo giãn kín chiều ngang `428px`), và **chú thích đặt ở đáy khung** mang đầy đủ số liệu:
       - `● Unique Procced: 72.4k avg (14 races)` | `● Unique Missed: 38.1k avg (28 races)`.
     - 3 ô `FLOOR (P10) / AVG ADJUSTED / CEILING (P90)`: dòng phụ của `FLOOR (P10)` trên Figma cho thấy tỷ lệ bust (`52% races < 42k`), `CEILING (P90)` là `When Unique procs`, thay vì lặp lại `Unique missed: 3` / `Unique procced: 461` vốn đã có ở legend.
  2. **Lãng phí không gian ở `Runs` và `14-Bin Dist` (như ảnh thực tế 464 races)**:
     - **Ở tab `Runs`**: Trong [BimodalBarsAndHistogram.tsx](file:///D:/05_Project/uma-howa/src/components/charts/BimodalBarsAndHistogram.tsx#L73-L75), `maxScore` đang bị ép cứng `Math.max(..., 80_000)` nên khi điểm thực tế chỉ là `24k–37k` (do lỗi công thức Issue #6), toàn bộ 45 cột bị bẹp dí ở đáy 30% chiều cao khung! Ngay cả khi sửa công thức Issue #6, `minScore`/`maxScore` nên scale động theo `[min(runs) * 0.92, max(runs) * 1.04]` để tận dụng trọn 100% chiều cao biểu đồ.
     - **Ở tab `14-Bin Dist`**: Hiện đang cố định cứng trục X `30k → 90k+` nên mọi trận dồn hết vào 3 cột đầu, bỏ trống 11 cột bên phải!
     - **Hướng xử lý đề xuất**:
       - Khôi phục đúng khung nền `#F5F7F5` + caption dưới đáy có `Unique Procced: XX.Xk avg (N races)` & `Unique Missed: XX.Xk avg (M races)` theo Figma.
       - Với `Runs`: scale chiều cao động theo `min/max` của mẫu hiện tại, lấp đầy 100% chiều ngang.
       - Với `Histogram` (12–14 bins): đổi sang **Dynamic Range Binning** chia đều từ `floor_5k(min_score)` đến `ceil_5k(max_score)` (hoặc `floor_2k`/`ceil_2k` khi dải điểm hẹp) thành 12–14 cột kín 100% chiều ngang, có nhãn mốc giá trị trục X rõ ràng ở đáy!

---

### Issue #4 — Distance Badge & Aptitude trong Deep Dive UI chưa đúng Contract Thiết kế & Lỗi hiển thị Dirt
- **Mức độ**: `High` (có lỗi hiển thị sai dữ liệu Aptitude cho cự ly Dirt)
- **Kết quả điều tra trên ảnh `Inari One (Dirt)` & [ProfileAndTrendColumn.tsx](file:///D:/05_Project/uma-howa/src/features/uma-deep-dive/ProfileAndTrendColumn.tsx#L22-L26)**:
  1. **Kích thước Distance Pill trong `DrillDownBar`**: Pill `DIRT` bên cạnh `Back to Squad` đang có chiều cao nhỏ (`py-0.5` ≈ `20px`) bị lệch so với các nút cùng hàng (`Back to Squad` và 3 nút đồng đội đều cao `h-8` = `32px`).
  2. **Lỗi logic nghiêm trọng ở Aptitude của `Dirt` (`END · Dirt A · DIRT G · Style A`)**:
     - Trong [ProfileAndTrendColumn.tsx](file:///D:/05_Project/uma-howa/src/features/uma-deep-dive/ProfileAndTrendColumn.tsx#L25):
       ```ts
       // [0]=turf, [1]=dirt, [2]=short, [3]=mile, [4]=med, [5]=long, [6]=front, [7]=pace, [8]=late, [9]=end
       const distGrade = aptitudeGrade(profile.aptitudes[1 + profile.distance_type]);
       ```
     - Khi `distance_type === 5` (Dirt), biểu thức `1 + 5 = 6` đọc nhầm sang **`aptitudes[6]` (Front Runner = `G`)** và gán nhãn **`DIRT G`**, trong khi `Dirt` là **Surface** còn cự ly thực tế của sân Dirt trong Team Trials luôn là **`Mile`** (`aptitudes[3]`)!
  3. **Chữ viết hoa & nhãn `Style`**: `profile.distance_label` đang in hoa toàn bộ (`DIRT`, `SPRINT`) thay vì viết thường chuẩn (`Sprint`, `Mile`, `Medium`, `Long`), và đang ghi chung chung `Style A` thay vì tên lối chạy thực (`End A`, `Front A`, `Pace A`, `Late A`).
- **Hướng xử lý đề xuất**:
  - Đồng bộ chiều cao Distance Pill trên `DrillDownBar` khớp với các nút cùng hàng (`h-7` / `h-8`, `rounded-md` theo Figma).
  - Sửa mapping Aptitude: khi `distance_type === 5` → Surface = `Dirt` (`aptitudes[1]`), Distance = `Mile` (`aptitudes[3]`); các cự ly `1..4` → Surface = `Turf` (`aptitudes[0]`), Distance = `Sprint/Mile/Medium/Long` (`aptitudes[1 + distance_type]`); và in tên lối chạy thật (`Front/Pace/Late/End`) thay vì `Style`.

---

### Issue #5 — Biểu đồ `40-Bucket` ở Màn hình Chính (`TeamFormBanner`) rất khó hiểu
- **Mức độ**: `Medium`
- **Biểu hiện thực tế (ảnh chụp cuối cùng)**:
  - Khi `N > 45`, biểu đồ `RangeCapsuleStrip` biến thành 40 chấm tròn lơ lửng giữa khoảng trắng, gần như không nhìn ra đâu là cao/thấp, đâu là biên độ dao động hay xu hướng tăng/giảm!
- **Nguyên nhân gốc ([RangeCapsuleStrip.tsx](file:///D:/05_Project/uma-howa/src/components/charts/RangeCapsuleStrip.tsx#L73-L116))**:
  1. `minVal = min(p10) * 0.94` và `maxVal = max(p90) * 1.03` tạo biên độ trục Y quá rộng so với độ dao động thực của Team (`±5%`), khiến mỗi thanh `P10–P90` chỉ cao khoảng `4–8px`, bị chính chấm tròn `r=3` (đường kính `6px`) che khuất hoàn toàn!
  2. Không có đường tham chiếu trung bình toàn cửa sổ (`Avg Line`) hay đường nối xu hướng (`Mean Polyline`) và không có nền dải `P10–P90` / nhãn trục Y (`Min` / `Max`), nên mắt người xem không có mốc đối chiếu xem chấm đó đang ở trên hay dưới mức trung bình.
- **Hướng xử lý đề xuất (trực quan hơn nhiều, vẫn giữ trọn thông tin P10–P90)**:
  - Vẽ **đường nét đứt ngang đánh dấu `Team Avg`** + nhãn nhỏ `P90 / Avg / P10` ở rìa trái.
  - Scale trục Y sát theo `[min(p10) - pad, max(p90) + pad]` (với `pad = (max - min) * 0.12`) để biên độ dao động trải đầy 85% chiều cao khung.
  - Vẽ **cột bar bán trong suốt từ đáy lên `mean`** (hoặc **vùng dải `P10–P90` + đường polyline nối các `mean`** kèm chấm màu `HighRoll` Vàng / `Normal` Xanh / `Bust` Đỏ khi bucket vượt ngưỡng `P90`/`P10` toàn cục) thay vì 40 chấm đơn độc lơ lửng.

---

### Issue #6 — Công thức Tính Điểm (`Adjusted Score`) Lệch ~60% So với Kết quả Hiển thị Trong Game
- **Mức độ**: `Critical`
- **Bằng chứng đối chiếu trực tiếp trên `TT-20270101_001516_525.json` vs Ảnh `Score Info` Trong Game**:

| Uma | Cự ly | Ace | Hạng | `Score Info` (Trong Game) | `sumRaw` (JSON) | `sumBase` (JSON) | `bonus_id=1` (Ace) | `bonus_id=2` (Opp/Class) | `bonus_id=8` (Support `+27.43%`) | App Hiện Tại |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| **Aston Machan** | Sprint | Yes | #1 | **91,687** | **91,687** | 28,600 | 2,860 (+10%) | 52,378 (+183.14%) | 7,849 (+27.43%) | ~34,630 |
| **Oguri Cap** | Medium | No | #1 | **91,310** | **91,310** | 29,400 | 0 | 53,843 (+183.14%) | 8,067 (+27.43%) | ~32,501 |
| **Inari One** | Dirt | No | #1 | **85,721** | **85,721** | 27,600 | 0 | 50,547 (+183.14%) | 7,574 (+27.43%) | ~29,104 |
| **Mejiro Bright** | Long | No | #2 | **78,578** | **78,578** | 25,300 | 0 | 46,335 (+183.14%) | 6,943 (+27.43%) | ~28,679 |
| **El Condor Pasa** | Dirt | Yes | #2 | **78,542** | **78,542** | 24,500 | 2,450 (+10%) | 44,869 (+183.14%) | 6,723 (+27.43%) | ~28,308 |
| **Kitasan Black** | Long | Yes | #5 | **69,569** | **69,569** | 21,700 | 2,170 (+10%) | 39,743 (+183.14%) | 5,956 (+27.43%) | ~31,345 |
| **Maruzensky** | Mile | Yes | #2 | **68,926** | **68,926** | 21,500 | 2,150 (+10%) | 39,376 (+183.14%) | 5,900 (+27.43%) | ~31,671 |
| **Wonder Acute** | Dirt | No | #4 | **68,327** | **68,327** | 22,000 | 0 | 40,291 (+183.14%) | 6,036 (+27.43%) | ~26,273 |
| **King Halo** | Sprint | No | #2 | **67,708** | **67,708** | 21,800 | 0 | 39,925 (+183.14%) | 5,983 (+27.43%) | ~25,324 |
| **Daiwa Scarlet** | Medium | Yes | #5 | **65,401** | **65,401** | 20,400 | 2,040 (+10%) | 37,362 (+183.14%) | 5,599 (+27.43%) | ~27,047 |
| **Mayano Top Gun** | Medium | No | #4 | **64,911** | **64,911** | 20,900 | 0 | 38,276 (+183.14%) | 5,735 (+27.43%) | ~26,528 |
| **T.M. Opera O** | Long | No | #4 | **62,426** | **62,426** | 20,100 | 0 | 36,811 (+183.14%) | 5,515 (+27.43%) | ~27,547 |
| **Curren Chan** | Sprint | No | #6 | **58,935** | **58,935** | 18,500 | 0 | 35,165 (+190.08%) | 5,270 (+28.49%) | ~28,708 |
| **Vodka** | Mile | No | #5 | **49,384** | **49,384** | 15,900 | 0 | 29,120 (+183.14%) | 4,364 (+27.43%) | ~26,301 |
| **Taiki Shuttle** | Mile | No | #7 | **36,029** | **36,029** | 11,600 | 0 | 21,245 (+183.15%) | 3,184 (+27.43%) | ~25,452 |
| **Tổng 5 hiệp** | — | — | — | **1,074,726** | **1,074,726** | — | — | — | — | ~443,007 |

- **Nguyên nhân gốc (100% chính xác)**:
  1. Trong Team Trials, công thức điểm hiển thị thực tế của game là **cộng dồn hệ số (Additive Bonus Rate)**:
     $$\text{Score}_{\text{in-game}} = \text{base\_score} \times \Big(1.0 + r_{\text{opp}} + r_{\text{support}} + r_{\text{ace}} + r_{\text{streak/other}}\Big)$$
     Trong đó, **`r_opp` (`score_bonus_id = 2`)** chiếm tới **`+183%` (≈ `×2.83` lần base)** trên mọi đối thủ Class 6!
  2. Trong Phase 1 ([stats.rs](file:///D:/05_Project/uma-howa/src-tauri/src/analytics/stats.rs#L46-L49) & [parser.rs](file:///D:/05_Project/uma-howa/src-tauri/src/ingest/parser.rs#L371-L378)), chúng ta đã **xóa trắng `r_opp` về `0.0`** và chỉ nhân `base_score × (1.0 + r_support) × (1.1 if ace)`:
     - Vừa làm sai phép tính Ace (game **cộng** `+0.10` vào tổng hệ số: `1 + 1.8314 + 0.2743 + 0.10 = 3.2057`, không phải nhân chồng `×1.1`),
     - Vừa **cắt mất ~60% tổng điểm** (`91,687 → 34,630` và `1,074,726 → 443,007`), khiến toàn bộ con số mất liên hệ hoàn toàn với điểm người chơi thấy trong game và làm lệch luôn thang `SpreadMeter12` lẫn `14-Bin Histogram`!
- **Phương án Chốt — Normalized Fair In-Game Scale (Bỏ hoàn toàn `r_ace` để tránh thiên vị ghế Ace)**:
  - Công thức chuẩn hóa thống nhất 100% cho cả Screen 1 (`TeamFormBanner`, `DistanceColumn`, `CharaSquadCard`) lẫn Screen 2 (`UmaDeepDive`, `ScoreBreakdown`, `SnapshotHistory`, `SnapshotDiff`):
    $$\text{Adjusted Score} = \text{base\_score} \times \Big(1.0 + r_{\text{opp,ref}} + r_{\text{support,latest}}\Big)$$
    trong đó `r_opp,ref` là tỷ lệ `score_bonus_id = 2` của trận mới nhất trên tài khoản (VD `+1.8314`), và `r_support,latest` là `support_card_bonus` mới nhất (`+0.2743`).
  - **Kết quả kiểm chứng trên `TT-20270101_001516_525.json`**:
    - `Oguri Cap` (Non-Ace): **91,308** (khớp sát `91,310` trong game).
    - `Aston Machan` (Ace): **88,823** (trừ đúng `+2,860` điểm ưu ái ghế Ace so với `91,687`).
    - `Mayano Top Gun` (`64,909`) đứng trên `Daiwa Scarlet` (`63,356`) — hoàn toàn công bằng, không bị lệch lịch sử khi đổi người ngồi ghế Ace.
    - Tổng 3 thẻ Uma (+ team bonus) khớp 100% với tổng cột cự ly, và tổng 5 cột cự ly khớp 100% với tổng trên Banner (`~1,063,000` pts, ghi rõ `NORMALIZED FOR OPPONENT, ACE & PARFAIT`).

---

### Issue #7 — UI 5 ô Stat (`SPD / STA / POW / GUTS / WIT`) chưa đúng Contract Figma
- **Mức độ**: `Medium`
- **So sánh thực tế vs Figma (`frame 21:588`, `Stats5Row`)**:
  - **Hiện tại ([ProfileAndTrendColumn.tsx](file:///D:/05_Project/uma-howa/src/features/uma-deep-dive/ProfileAndTrendColumn.tsx#L68-L83))**: Đang dựng 5 hộp cao 2 dòng (`flex-col`, chữ trên số dưới, số không có dấu phẩy ngăn cách hàng nghìn `1356`).
  - **Contract Figma (`21:588`, `height: 28.4px`)**: 5 pill **nằm ngang 1 dòng nhỏ gọn** — bên trái là badge màu đặc chứa nhãn chữ trắng (`SPD`, `STA`, `POW`, `GUTS`, `WIT`), bên phải là con số đậm có dấu phẩy (`1,356`), đặt trong viên thuốc viền mềm đúng màu stat. Giúp tiết kiệm chiều cao cho Cột 1 và gọn mắt hơn hẳn.

---

### Issue #8 — `Automated Snapshot Diff` chưa đúng Contract Thiết kế Figma
- **Mức độ**: `Medium`
- **So sánh thực tế vs Figma (`frame 13:799`, `SnapshotDiffCard`)**:
  - **Hiện tại ([SnapshotHistoryColumn.tsx](file:///D:/05_Project/uma-howa/src/features/uma-deep-dive/SnapshotHistoryColumn.tsx#L121-L215))**: Chỉ in 1 hộp `Score Delta`, 6 chip số đơn (`SPD: +71`), rồi liệt kê phẳng danh sách tên skill + `%` trên nền đỏ nhạt — thiếu hàng phân tích `Unique` và thiếu cấu trúc thẻ 2 dòng `DiffFactorRow`.
  - **Contract Figma (`13:799`)**:
    1. **Dải `DeltaChips`**: Hiển thị rõ sự thay đổi dạng `old → new (delta)` (VD: `SPD: 1285 → 1356 (+71)`, `Skills: 14 → 14 (0)`, `1P-1L-1E → 2P-1E`).
    2. **Danh sách thẻ `DiffFactorRow`** (mỗi nhân tố là 1 card 2 dòng có **Badge trái** + **Tiêu đề & Phụ đề thực chứng phải**):
       - Hàng chênh lệch **Unique** (nếu tỷ lệ/điểm Unique thay đổi): Badge trái `+X,XXX pts` / `-X,XXX pts` + Tiêu đề `Unique proc changed XX.X% → YY.Y%` + Phụ đề ngữ cảnh lối chạy.
       - Các hàng **Dropped Reliable Skills** (`>= 60%` ở bản đối chiếu): Badge trái màu đỏ/xanh (`Missing` / `94%`) + Tiêu đề `Missing <Skill Name> (was 94.0% proc)` + Phụ đề `Triggered in N / M races on #<target_id>`.
       - Các hàng **Added Low-Proc Skills** (`< 15%` ở bản đang xem): Badge trái `Wasted SP` (Cam) + Tiêu đề `Added <Skill Name> (0.0% proc in N races)` + Phụ đề chi phí SP (nếu có trong catalog).

---

### Issue #9 — Sai lệch hiển thị `Unique 100%` ở Screen 1 vs `461/464` (3 lần miss) ở Screen 2 & Tooltip đè nút chuyển chế độ
- **Mức độ**: `Medium`
- **Kết quả điều tra trên ảnh `Mejiro Bright` & [squad_overview.rs](file:///D:/05_Project/uma-howa/src-tauri/src/analytics/squad_overview.rs#L444)**:
  1. **Nguyên nhân hiển thị `Unique 100%` dù có 3 trận xịt**:
     - Thứ nhất, [squad_overview.rs:444](file:///D:/05_Project/uma-howa/src-tauri/src/analytics/squad_overview.rs#L444) đang định dạng bằng `format!("Unique {:.0}%", c.unique_rate * 100.0)`. Với `c.unique_rate = 461/464 = 99.35%` (hoặc trên `CurrentLineup` nếu có tỷ lệ `>= 99.5%`), hàm làm tròn số nguyên `{:.0}%` **làm tròn lên thành `100%`** dù thực tế vẫn có trận miss!
     - Thứ hai, lưu ý Screen 1 (`CurrentLineup`) chỉ tính các trận thuộc đội hình hiện tại, còn Screen 2 (`464 Races`) tính toàn bộ lịch sử của snapshot `Mejiro Bright` (độc lập đội hình) — nhưng ngay cả khi ở cùng cỡ mẫu, quy tắc làm tròn `{:.0}%` vẫn sẽ làm tròn `99.5%–99.9%` thành `100%` gây hiểu nhầm nghiêm trọng.
  2. **Lỗi nhỏ vị trí Tooltip Histogram**: Trong ảnh `Mejiro Bright`, tooltip đen `30k: 111 runs (109 Unique OK, 2 Missed)` dùng `absolute -top-6 right-0` nên bị đè lên nút `[Runs | 14-Bin Dist]`.
- **Hướng xử lý đề xuất**:
  - Đổi định dạng `primary_tag` sang 1 chữ số thập phân `{:.1}%` (VD `Unique 99.4%`), và áp quy tắc **không bao giờ hiển thị `100%` / `100.0%` khi vẫn còn ít nhất 1 trận miss** (kẹp trần `99.9%` nếu `procced < total`).
  - Đặt tooltip của `BimodalBarsAndHistogram` cố định gọn vào dòng chú thích hoặc định vị không đè lên thanh công tắc `[Runs | 14-Bin Dist]`.

---

### Issue #10 — Sai lệch `-328 pts` (`71,580` trong game vs `71,252` trong app) do điểm phạt phẳng `Rushed` làm nhiễu `opp_rate` & chưa trừ vào điểm chuẩn hóa
- **Ngày ghi nhận**: 2027-01-02 (Re-opened từ Issue #6 trên `v0.2.0`)
- **Mức độ**: `Medium`
- **Tệp dữ liệu kiểm chứng**: `TT-20270101_220047_862.json` (`match_id = 1471`, Mejiro Bright `trained_chara_id = 4345`, Round 1, Long, 3rd place, non-Ace) + ảnh `Score Info` trong game (`71,580 pts`) & ảnh biểu đồ Runs (`#3 · 71,252 pts · Unique OK`).
- **Kết quả điều tra**:
  1. **Nguyên nhân gốc của `-328 pts` trên Mejiro Bright**:
     - Trong trận `#1471` (`support_card_bonus = 2743` = `+27.43%`), Mejiro Bright có `base_score_total = 23,100` và `raw_score_total = 71,580` (hệ số thực tế `71,580 / 23,100 = 3.098701` = `1.0 + 1.8244 [Opponent] + 0.2743 [Support]`).
     - Tuy nhiên, trong cùng trận `#1471`, có **3 Uma non-Ace khác bị dính Rushed** (`raw_score_id = 23` trừ phẳng `-500`, `raw_score_id = 24` trừ phẳng `-100/s`, `bonus_array = []` — game **không** nhân hệ số Opponent/Support lên điểm phạt):
       - Round 3 `3586` (Vodka): `-500` + `-800` = `-1,300`
       - Round 4 `4318` (King Halo): `-500` + `-200` = `-700`
       - Round 4 `3691` (Curren Chan): `-500` + `-500` = `-1,000`
       - Tổng điểm phạt phẳng non-Ace = **`-3,000 pts`**.
     - Ở khâu ingest ([parser.rs](file:///D:/05_Project/uma-howa/src-tauri/src/ingest/parser.rs#L46-L49), [parser.rs:342](file:///D:/05_Project/uma-howa/src-tauri/src/ingest/parser.rs#L342-L344)): `raw_score_total` cộng cả `-3,000` (`raw_sum = 651,134`), nhưng `calc_base_score()` dùng `.max(0)` nên clamp toàn bộ điểm phạt âm về `0` (`base_sum = 211,100`).
     - Hàm `latest_score_reference()` ([squad_overview.rs:19-43](file:///D:/05_Project/uma-howa/src-tauri/src/analytics/squad_overview.rs#L19-L43)) ước lượng `opp_rate` bằng `SUM(raw_score_total) / SUM(base_score_total)` gộp cả 10 Uma non-Ace → `651,134 / 211,100 = 3.084481` (thấp hơn `3.098693` đúng `-3,000 / 211,100 = -0.014211`).
     - Kết quả: `23,100 × 3.084481 = 71,251.52 → 71,252 pts`, lệch đúng **`-328 pts`** so với `71,580 pts`, đồng thời kéo tụt điểm chuẩn hóa của toàn bộ Uma trong app bất cứ khi nào trận mới nhất có Uma non-Ace bị Rushed.
  2. **Điểm phạt phẳng `Rushed` chưa phản ánh vào điểm chuẩn hóa của Uma bị Rushed**:
     - Vì `calc_base_score()` clamp số âm về `0`, các Uma bị Rushed (`3586`, `4318`, `3691`) hiện không bị trừ khoản phạt phẳng `-1,300 / -700 / -1,000` trong điểm chuẩn hóa.
- **Hướng xử lý đã chốt & triển khai (`fix/issue-10-rushed-score-normalization`)**:
  1. **Migration `003_flat_penalty_score.sql` + Ingest**: Thêm cột `flat_penalty_score INTEGER NOT NULL DEFAULT 0` cho `uma_race_entries`, backfill tự động cho dữ liệu cũ dựa theo hệ số sạch cùng `round_id`, và ghi nhận trực tiếp từ `score_array` (`score < 0 && bonus_array.is_empty()`) khi ingest mới.
  2. **Fix `opp_rate` reference**: `latest_score_reference()` loại trừ `flat_penalty_score` (`SUM(raw_score_total - flat_penalty_score) / SUM(base_score_total)`) để điểm phạt Rushed không kéo tụt hệ số quy chiếu toàn app (`Mejiro Bright`: `71,580 pts` khớp 100% game).
  3. **Chuẩn hóa điểm có trừ phạt phẳng**: `normalize_fair_score_with_penalty()` áp công thức `round(base_score * (1 + opp_rate + support_bonus / 10000)) + flat_penalty_score` xuyên suốt `squad_overview`, `uma_deep_dive`, `snapshot_diff` (`Vodka`: `53,857 pts` khớp 100% game).
  4. **UX biểu đồ `Runs` (Phương án A)**: Giữ nguyên màu cột Xanh/Đỏ cho Unique, thêm chấm tròn cam nhỏ (`#F59E0B`) dưới đáy cột bị Rushed, legend đếm `Rushed (N)` khi có trận Rushed trong 45 trận gần nhất, và hover readout hiển thị `· Rushed (-1,300)`.

---

## Bước tiếp theo
Tài liệu đã tổng hợp đầy đủ **10 issues** (từ `#1` đến `#10`). Tất cả đều đã được khắc phục và kiểm chứng bằng unit/integration tests + live DB backup.
