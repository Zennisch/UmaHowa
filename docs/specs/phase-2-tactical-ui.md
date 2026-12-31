# Spec — Phase 2: Giao diện Team Trials Tactical UI (`1600 × 900`) & `Skill Hover Tooltip`

- **Trạng thái**: `Approved`
- **Kho lưu trữ mục tiêu**: `D:\05_Project\uma-howa` (`src/` + cấu hình cửa sổ/bridge trong `src-tauri/`)
- **Tài liệu & Thiết kế tham chiếu**:
  - [Figma — UmaHowa v2 Tactical Squad Concept](https://www.figma.com/design/Pl8qtTjuGJZ53Wl8AKHiWm)
  - [01-product-requirements-and-ux.md](../01-product-requirements-and-ux.md)
  - [02-system-architecture-and-tech-stack.md](../02-system-architecture-and-tech-stack.md)
  - [src/bindings.ts](../../src/bindings.ts) (xuất từ Phase 1 qua `tauri-specta`)

---

## 1. Mục tiêu & Phạm vi

Hiện thực hóa toàn bộ giao diện **Team Trials Tactical UI (`1600 × 900`, 100% English, hệ màu `Tracen Daylight`)** bằng **React 19 + TypeScript 6 + Tailwind CSS v4 + Custom SVG**, kết nối 100% an toàn kiểu với Rust Core Phase 1 qua `src/bindings.ts`, và tích hợp sẵn **`tauri-plugin-mcp-bridge` (dev-only)** để thực hiện **Visual QA trực tiếp** trên cửa sổ WebView2 thực tế bằng MCP `tauri`.

### Trong phạm vi (In-Scope)
1. **Cấu hình Cửa sổ Tauri v2, Asset Protocol & Dev Visual QA Bridge (`src-tauri/`)**:
   - Đặt kích thước cửa sổ chính `1600 × 900` (`minWidth: 1280`, `minHeight: 720`, tiêu đề `"UmaHowa"`).
   - Bật `assetProtocol` trong `tauri.conf.json` (scope tới `$APPLOCALDATA/UmaHowa/cache/icons/**`) để WebView2 hiển thị trực tiếp ảnh `.webp` cache cục bộ qua `convertFileSrc` mà không cần đọc base64 qua IPC.
   - Thêm `tauri-plugin-mcp-bridge` vào `Cargo.toml` và đăng ký **chỉ trong bản dev (`#[cfg(debug_assertions)]`)** kèm `"withGlobalTauri": true` và quyền `"mcp-bridge:default"` trong `capabilities/default.json` (bảo đảm bản release sạch hoàn toàn bridge debug).
2. **Hệ thống Design Tokens (`Tracen Daylight`) & Typography (`src/styles/tokens.css`)**:
   - Ánh xạ 1:1 bảng màu ngữ nghĩa từ tài liệu 01 (Surface `#F2F6F0`, Turf `#EBF7EE`, Dirt `#FBF1E8`, 5 Distance Badges, 5 Stat/Score Breakdown colors, 4 Skill Rarity tiers, 4 Team Form colors).
   - Font chữ: `Nunito` (UI), `Outfit` (số liệu/huy hiệu), `JetBrains Mono` (cú pháp `Raw` DSL).
3. **4 Component Biểu đồ SVG Thuần Nhẹ (`src/components/charts/`)**:
   - `RangeCapsuleStrip`: Tự động vẽ từng cột lẻ bo tròn khi `mode === "individual"` ($N \le 45$, tách màu `HighRoll` Vàng / `Normal` Xanh / `Bust` Đỏ / `Parfait` Tím `#A855F7`), và tự động chuyển sang **40 `Range Capsules` (`P10–P90` + chấm `Mean`)** khi `mode === "buckets"` ($N > 45$), kèm hover tooltip chi tiết từng cột/cụm.
   - `SpreadMeter12`: Thanh 12 đốt thể hiện vị trí dải `P10–P90` và điểm `Mean` trên thang `25k–95k`, tô màu theo trạng thái `Carry / Solid / Volatile / Underperforming`.
   - `BimodalBarsAndHistogram`: Tự động hiển thị cột từng trận Xanh/Đỏ (Unique procced vs missed) khi $N \le 45$ và **14-Bin Score Distribution Histogram** khi $N > 45$, có nút chuyển nhanh `[Runs | Histogram]` cho người dùng.
   - `StackedScoreBar`: Thanh ngang 4 khúc chuẩn màu (`Placement` `#DB2777`, `Unique` `#2563EB`, `Normal Skills` `#F59E0B`, `Positioning` `#16A34A`) đọ công bằng 1v1 giữa 3 đồng đội cùng cự ly.
4. **`AssetImage` Component (`src/components/layout/AssetImage.tsx`)**:
   - Gọi `commands.resolveAssetIcon(kind, id)` được cache bằng React Query (`staleTime: Infinity`), chuyển đường dẫn local qua `convertFileSrc`, và hiển thị khung **Silhouette** tô màu `color_main` (Uma) hoặc khung viền Rarity (Skill) mượt mà khi chưa tải xong hoặc offline.
5. **Screen 1 — `Squad Overview` (`src/features/squad-overview/`)**:
   - `TopCompanionBar` (`52px`): Logo `UmaHowa`, tab `Team Trials` (Active), 2 tab placeholder `TP / RP` và `Uma Roster` (khóa nhẹ gắn nhãn `Phase 4`), bộ chọn `SampleWindow` (`Current Lineup` | `Last 30` | `Last 100` | `All Time`), nút toggle `Focus Issues (K)`, nút `Rescan` thủ công và pill trạng thái `Howa` (placeholder sẵn cho Phase 3).
   - `TeamFormBanner` (`114px`): Điểm trung bình chuẩn hóa, delta so với nửa cửa sổ trước, dải `P10–P90`, chú thích 4 màu (`High Roll`, `P10–P90`, `Bust`, `Parfait`), và `RangeCapsuleStrip`.
   - Lưới **5 Cột Dọc (`SPRINT`, `MILE`, `MEDIUM`, `LONG`, `DIRT`) × 3 Thẻ `CharaSquadCard`**: Không hiển thị `Slot X`, không hiển thị Rank `UG/UF`; hỗ trợ chế độ `Focus Issues` làm mờ thẻ ổn định và làm nổi bật thẻ `Underperforming` / `Volatile`.
   - **Empty State**: Khi database chưa có trận nào (`has_data === false`), hiển thị hướng dẫn gọn gàng vị trí thư mục `captures/Team trials` + nút `Rescan Captures` (không hiện màn hình trống lỗi).
6. **Screen 2 — `Uma & Archetype Deep-Dive` (`src/features/uma-deep-dive/`)**:
   - `DrillDownBar` (`52px`): Nút `< Back to Squad`, huy hiệu cự ly, **3 nút chuyển nhanh đồng đội cùng cự ly** (tên + điểm TB), và nhãn Snapshot đang xem (`Snapshot #ID · N races`).
   - **Cột 1 (`484px`)**: `UmaProfileCard` (ảnh `56×56`, Aptitudes, delta vs Distance Avg, 5 pill `SPD/STA/POW/GUTS/WIT`), `ScoreTrendCard` (`P10/Avg/P90`, `BimodalBarsAndHistogram`, khối `Data Observations` nền `#F5F7F5`), và `ScoreBreakdownCard` (`StackedScoreBar` cho cả 3 đồng đội).
   - **Cột 2 (`536px`)**: `CurrentBuildSkillAudit` (duy nhất 1 con số `%` mỗi hàng ở badge bên phải; dòng phụ thuần số liệu thực chứng) và `ArchetypeSkillPlaybook` (bộ lọc `[All | Solo | Multi-Style]`, gắn dấu `Equipped` cho skill đang mang).
   - **Cột 3 (`508px`)**: `SnapshotHistoryCard` (click chọn bất kỳ snapshot cũ nào để đối chiếu) và `AutomatedSnapshotDiffCard` (gọi `compareSnapshots`, hiển thị hiệu 5 stat, hiệu điểm/skill/lối chạy, `Dropped Reliable Skills`, `Added Low-Proc Skills`).
7. **`Skill Hover Tooltip` (`src/components/skill/SkillHoverTooltip.tsx`)**:
   - Định vị bằng `@floating-ui/react` (`offset`, `flip`, `shift`, `autoUpdate`), độ rộng `372px`, tự động lật hướng không tràn mép `1600×900`.
   - Gọi `commands.getSkillHover(skillId)` theo nhu cầu và cache bằng React Query.
   - Bố cục thích ứng: **1-Trigger** (khối `EFFECTS` + `Base Duration` + `CONDITIONS`) vs **Multi-Trigger** (các hộp tự chứa `TRIGGER 1..3` kèm `Base Duration`, `Conditions`, `Effects` riêng từng chặng).
   - Công tắc **`[Natural | Raw]`** lưu toàn cục trong `localStorage` (`umahowa.conditionMode`), đảm bảo tách bạch 100% không pha trộn biến code vào chế độ `Natural`.
8. **Đồng bộ Realtime**:
   - Lắng nghe sự kiện Tauri `"captures:ingested"` tại `AppRoot` → tự động gọi `queryClient.invalidateQueries()` để Screen 1 & Screen 2 tự nhảy số ngay khi có trận Team Trials mới.

### Ngoài phạm vi (Non-Goals trong Phase 2)
- Không triển khai `howa_manager` (Steam VDF, PE check, SAC Probe, cài/gỡ `Howa.dll`) — thuộc Phase 3.
- Không triển khai System Tray `Close-to-Tray` hay bộ cài NSIS/MSI — thuộc Phase 3.
- Không triển khai logic chi tiết của tab `TP / RP` hay `Uma Roster` — thuộc Phase 4+.

---

## 2. Quy ước Giao diện & Bố cục Chi tiết (`1600 × 900`)

### 2.1. Bảng màu Ngữ nghĩa (`Tracen Daylight`)

| Token | Giá trị Hex | Phạm vi sử dụng |
|---|---|---|
| `--bg-canvas` | `#F2F6F0` | Nền chính toàn ứng dụng |
| `--bg-card` | `#FFFFFF` | Card chuẩn |
| `--bg-subtle` | `#F5F7F5` | Khối phụ (`Data Observations`, ô `P10/Avg/P90`) |
| `--border-soft` | `#DCE6DF` | Viền card & đường kẻ phân tách |
| `--lane-turf` | `#EBF7EE` | Nền cột `SPRINT`, `MILE`, `MEDIUM`, `LONG` |
| `--lane-dirt` | `#FBF1E8` | Nền cột `DIRT` |
| `--dist-sprint` | `#E84393` | Badge `SPRINT` |
| `--dist-mile` | `#22A85A` | Badge `MILE` |
| `--dist-medium` | `#F39C12` | Badge `MEDIUM` |
| `--dist-long` | `#2574C7` | Badge `LONG` |
| `--dist-dirt` | `#A85832` | Badge `DIRT` |
| `--stat-spd` / `--score-unique` / `--rarity-unique` | `#2563EB` (bg `#EFF6FF`) | `SPD`, khúc `Unique`, tag `UNIQUE` |
| `--stat-sta` / `--status-danger` | `#E11D48` (bg `#FFF1F2`) | `STA`, cảnh báo `0 HP` / `Underperforming` |
| `--stat-pow` / `--score-skills` / `--rarity-rare` | `#F59E0B` (bg `#FFFBEB`) | `POW`, khúc `Normal Skills`, tag `RARE` |
| `--stat-guts` / `--score-placement` | `#DB2777` (bg `#FDF2F8`) | `GUTS` (viết đủ), khúc `Placement` |
| `--stat-wit` / `--score-positioning` | `#16A34A` (bg `#F0FDF4`) | `WIT`, khúc `Positioning` |
| `--rarity-evolved` | `#EC4899` (bg `#FCE7F3`) | Tag & viền `EVOLVED` (tách biệt với `UNIQUE`) |
| `--rarity-normal` | `#64748B` (bg `#F1F5F9`) | Tag & viền `NORMAL` / `INHERITED` |
| `--run-highroll` | `#EAB308` | Cột High Roll (`> P90`) |
| `--run-normal` | `#22A85A` | Cột trong dải `P10–P90` |
| `--run-bust` | `#EF4444` | Cột Bust (`< P10`) |
| `--run-parfait` | `#A855F7` | Cột `Parfait Boosted` |

### 2.2. Quản lý Trạng thái & Query Keys (`@tanstack/react-query`)
- `["squad-overview", window]` → `commands.getSquadOverview(window)`
- `["uma-deep-dive", trainedCharaId, distanceType, playbookFilter]` → `commands.getUmaDeepDive(...)`
- `["snapshot-diff", currentId, compareId, distanceType]` → `commands.compareSnapshots(...)`
- `["skill-hover", skillId]` → `commands.getSkillHover(skillId)` (`staleTime: 1000 * 60 * 30`)
- `["asset-icon", kind, id]` → `commands.resolveAssetIcon(kind, id)` (`staleTime: Infinity`)
- `["app-data-status"]` → `commands.getAppDataStatus()`
- Khi nhận sự kiện `"captures:ingested"`: vô hiệu hóa các key `["squad-overview"]`, `["uma-deep-dive"]`, `["snapshot-diff"]`, `["app-data-status"]`.

---

## 3. Quy trình Visual QA bằng MCP `tauri` & Tiêu chí Nghiệm thu (Exit Gate 2)

Phase 2 chỉ được đánh dấu hoàn thành khi đạt **100% các tiêu chí sau**:

1. **Build & Kiểm tra Tĩnh**:
   - `pnpm exec tsc --noEmit` đạt `0 errors`.
   - `pnpm build` (`vite build`) tạo bundle production sạch không cảnh báo lỗi.
   - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` đạt `100% PASS`.
2. **Visual QA trực tiếp trên cửa sổ `1600 × 900` qua MCP `tauri`**:
   - Khởi chạy `pnpm tauri dev` với ít nhất 1 file `TT-*.json` thực tế trong thư mục captures (có thể copy từ mẫu `TT-20260710_081736_661.json`).
   - Kết nối MCP `tauri` (`driver_session`), kiểm tra `read_logs` xác nhận **0 lỗi console / JS exception / IPC error**.
   - Chụp ảnh **`webview_screenshot`** và kiểm tra trực quan:
     - **Screen 1 (`Squad Overview`)**: Khung `1600×900` khít 5 cột × 3 thẻ không tràn/vỡ layout, đúng màu `Tracen Daylight`, nút `Focus Issues` hoạt động, ảnh `.webp` hoặc Silhouette hiển thị sắc nét.
     - **Screen 2 (`Uma Deep-Dive`)**: Tương tác click vào 1 thẻ Uma qua `webview_interact`, kiểm tra 3 cột (`Profile + Consistency + Breakdown` | `Skill Audit + Playbook` | `Snapshot History + Diff`), chuyển nhanh đồng đội trên `DrillDownBar`, lọc `PlaybookStyleFilter`.
     - **`Skill Hover Tooltip`**: Rê chuột / kích hoạt tooltip trên skill ở Cột 2, chụp kiểm tra cả chế độ **`Natural`** và **`Raw`**, xác nhận tooltip không bị cắt xén ở sát mép màn hình.
3. **An toàn bản Release**:
   - Kiểm tra cấu hình `#[cfg(debug_assertions)]` đảm bảo `tauri-plugin-mcp-bridge` không được biên dịch vào profile `--release`.
