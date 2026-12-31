# Implementation Plan — Phase 2: Team Trials Tactical UI (`1600 × 900`) & Visual QA

- **Spec tham chiếu**: [phase-2-tactical-ui.md](../specs/phase-2-tactical-ui.md) (`Approved`)
- **Kho lưu trữ**: `D:\05_Project\uma-howa`
- **Nhánh triển khai dự kiến**: `feature/phase-2-tactical-ui`

---

## 1. Cấu trúc Thư mục Frontend & Cấu hình Tauri (`src/` + `src-tauri/`)

```text
src-tauri/
├── Cargo.toml                         # + tauri-plugin-mcp-bridge (optional/dev) + protocol-asset feature trên tauri
├── tauri.conf.json                    # 1600x900, min 1280x720, withGlobalTauri: true, assetProtocol scope
├── capabilities/
│   └── default.json                   # + "mcp-bridge:default"
└── src/
    └── lib.rs                         # Đăng ký tauri_plugin_mcp_bridge::init() trong #[cfg(debug_assertions)]

src/
├── main.tsx                           # QueryClientProvider + font imports + tokens.css
├── App.tsx                            # AppRoot: điều hướng Screen 1 <-> Screen 2, listener "captures:ingested"
├── bindings.ts                        # Auto-generated từ tauri-specta (KHÔNG sửa tay)
├── styles/
│   └── tokens.css                     # Tailwind CSS v4 (@import "tailwindcss") + biến màu Tracen Daylight
├── hooks/
│   ├── useTeamTrials.ts               # React Query hooks bọc commands.* từ bindings.ts
│   └── useConditionMode.ts            # Context / localStorage hook cho công tắc [Natural | Raw]
├── lib/
│   └── format.ts                      # Định dạng số điểm, phần trăm, timestamp, aptitudes (S/A/B..G)
├── components/
│   ├── layout/
│   │   ├── TopCompanionBar.tsx        # Thanh 52px Screen 1 (tabs, SampleWindow, Focus Issues, Rescan, Howa pill)
│   │   └── AssetImage.tsx             # Tải lười .webp qua convertFileSrc + fallback Silhouette theo color_main
│   ├── charts/
│   │   ├── RangeCapsuleStrip.tsx      # SVG: Individual bars (<=45) vs 40 Range Capsules (>45) + tooltip
│   │   ├── SpreadMeter12.tsx          # SVG/CSS: Thanh 12 đốt P10-P90 + chấm Mean
│   │   ├── BimodalBarsAndHistogram.tsx# SVG: Cột Xanh/Đỏ (<=45) vs 14-Bin Histogram (>45) + toggle
│   │   └── StackedScoreBar.tsx        # SVG: 4 khúc màu (Placement, Unique, Normal Skills, Positioning)
│   └── skill/
│       ├── SkillThumbnail.tsx         # Ô 32x32 / 40x40 viền màu theo Rarity (Unique=Blue, Evolved=Pink, Rare=Amber)
│       └── SkillHoverTooltip.tsx      # @floating-ui/react popover (1-Trigger vs Multi-Trigger, [Natural | Raw])
└── features/
    ├── squad-overview/
    │   ├── SquadOverviewScreen.tsx    # Screen 1: TopBar + TeamFormBanner + 5-Column Formation + EmptyState
    │   ├── TeamFormBanner.tsx         # Banner 114px + chú thích 4 màu + RangeCapsuleStrip
    │   └── CharaSquadCard.tsx         # Thẻ Uma (không Slot X, không Rank UG/UF, SpreadMeter12, Status Pill)
    └── uma-deep-dive/
        ├── UmaDeepDiveScreen.tsx      # Screen 2: DrillDownBar + lưới 3 cột (484 / 536 / 508)
        ├── DrillDownBar.tsx           # "< Back to Squad" + Distance Badge + 3 nút đồng đội + Snapshot label
        ├── ProfileAndTrendColumn.tsx  # Cột 1: Profile 5 stat + Consistency + Observations + Score Breakdown
        ├── SkillAuditColumn.tsx       # Cột 2: Current Build Skill Audit + Archetype Skill Playbook
        └── SnapshotHistoryColumn.tsx  # Cột 3: Snapshot History + Automated Snapshot Diff
```

---

## 2. Danh mục Dependencies Mới (`package.json` & `Cargo.toml`)

### Frontend (`pnpm add`)
| Package | Mục đích |
|---|---|
| `tailwindcss` + `@tailwindcss/vite` | Tailwind CSS v4 tích hợp gốc vào Vite 8 (không cần `tailwind.config.js` cũ) |
| `@tanstack/react-query` | Cache & đồng bộ hóa toàn bộ lệnh Tauri IPC |
| `@floating-ui/react` | Định vị thông minh cho `SkillHoverTooltip` (`flip`, `shift`, `offset`) |
| `lucide-react` | Icon nét mảnh tối giản cho nút điều hướng/lọc (`ArrowLeft`, `RefreshCw`, `Filter`, `AlertTriangle`, `Sparkles`, ...) |
| `@fontsource-variable/nunito`, `@fontsource-variable/outfit`, `@fontsource-variable/jetbrains-mono` | Nhúng sẵn 3 font chữ offline, đảm bảo hiển thị giống hệt Figma không phụ thuộc mạng |

### Backend (`src-tauri/Cargo.toml`)
- Bật feature `protocol-asset` trên crate `tauri`: `tauri = { version = "2", features = ["protocol-asset"] }` để `convertFileSrc` phục vụ ảnh `.webp` từ `%LOCALAPPDATA%\UmaHowa\cache\icons\`.
- Thêm `tauri-plugin-mcp-bridge` (bọc `#[cfg(debug_assertions)]` trong `lib.rs` để không chạy trong bản release; đặt dưới `[target.'cfg(debug_assertions)'.dependencies]` hoặc dependency thường nhưng chỉ `init()` khi `debug_assertions` — dùng `cfg` trong `lib.rs` an toàn nhất với `tauri-build` capabilities).

---

## 3. Thiết kế Chi tiết Kỹ thuật

### 3.1. Cấu hình `tauri.conf.json` & `vite.config.ts`
- `src-tauri/tauri.conf.json`:
  - `productName`: `"UmaHowa"`
  - `app.withGlobalTauri`: `true`
  - `app.windows[0]`: `title: "UmaHowa"`, `width: 1600`, `height: 900`, `minWidth: 1280`, `minHeight: 720`, `center: true`
  - `app.security.assetProtocol`: `{ "enable": true, "scope": ["$APPLOCALDATA/UmaHowa/cache/icons/**"] }`
- `vite.config.ts`: Thêm plugin `tailwindcss()` từ `@tailwindcss/vite` vào mảng `plugins`.

### 3.2. `AssetImage` & Cơ chế Fallback
- Nhận `kind: "chara" | "skill"`, `id: number`, `colorMain?: string`, `rarity?: string`, `size: number`.
- Gọi `useQuery({ queryKey: ["asset-icon", kind, id], queryFn: () => commands.resolveAssetIcon(kind, id), staleTime: Infinity, enabled: id > 0 })`.
- Khi có đường dẫn local `path`, chuyển sang URL hiển thị bằng `convertFileSrc(path)` từ `@tauri-apps/api/core`.
- Nếu `path === null` hoặc ảnh `onError`, render SVG Silhouette tối giản mang màu `colorMain` (với `chara`) hoặc biểu tượng sao nhỏ mang màu Rarity (với `skill`).

### 3.3. 4 Biểu đồ SVG Thuần Nhẹ
1. **`RangeCapsuleStrip.tsx`** (`height: 68px`, responsive `viewBox`):
   - `mode === "individual"`: Vẽ `N` thanh bo tròn (`rx="4"`), chiều cao chuẩn hóa theo `[min * 0.92, max * 1.03]`, tô màu `Parfait` (`#A855F7`) ưu tiên cao nhất → `HighRoll` (`#EAB308`) → `Bust` (`#EF4444`) → `Normal` (`#22A85A`).
   - `mode === "buckets"`: Vẽ `40` viên nang dọc (`line` từ `y(p10)` tới `y(p90)` với `strokeLinecap="round"`, kèm `circle` tại `y(mean)`), chấm tím nhỏ ở đỉnh nếu `parfait_count > 0`.
2. **`SpreadMeter12.tsx`**:
   - Thang chuẩn cố định `30,000 → 90,000` chia thành 12 đốt (`5,000 pts`/đốt).
   - Các đốt nằm trong `[p10_score, p90_score]` được tô theo màu trạng thái (`Carry/Solid` Xanh lá, `Volatile` Cam vàng, `Underperforming` Đỏ hồng), kèm đốt chứa `avg_adjusted_score` đậm hơn để nhận diện nhanh cả vị trí lẫn độ rộng phân tán.
3. **`BimodalBarsAndHistogram.tsx`**:
   - Chế độ `Runs` (mặc định khi `total_runs <= 45`): Vẽ tối đa 45 cột gần nhất — Xanh lục (`#16A34A`) nếu `unique_procced`, Đỏ hồng (`#E11D48`) nếu xịt Unique.
   - Chế độ `Histogram` (mặc định khi `total_runs > 45`): Vẽ cố định 14 cột xếp chồng (`missed_count` Đỏ hồng ở đáy, `procced_count` Xanh lục ở trên), có nhãn trục X `<30k`, `50k`, `70k`, `90k+`.
4. **`StackedScoreBar.tsx`**:
   - Chuẩn hóa chiều rộng theo `maxTotal` của 3 đồng đội cùng cự ly.
   - 4 khúc màu cố định: `Placement` (`#DB2777`), `Unique` (`#2563EB`), `Normal Skills` (`#F59E0B`), `Positioning` (`#16A34A`), kèm dòng chi tiết điểm và `Podium XX%`.

### 3.4. `SkillHoverTooltip.tsx` (`@floating-ui/react`)
- Bọc mọi hàng skill trong `SkillAuditColumn` và `SnapshotHistoryColumn` bằng `<SkillHoverTrigger skillId={...}>`.
- Dùng `useFloating({ open, onOpenChange, placement: "right-start", middleware: [offset(10), flip(), shift({ padding: 12 })], whileElementsMounted: autoUpdate })` kết hợp `useHover(context, { delay: { open: 140, close: 100 }, handleClose: safePolygon() })` để người dùng có thể di chuột **vào bên trong tooltip để bấm công tắc `[Natural | Raw]`** mà tooltip không bị tắt!
- Render thích ứng:
  - `triggers.length === 1`: Header → Desc → Khối `EFFECTS` (`Base Duration: X.Xs` hoặc `Passive`) → Khối `CONDITIONS (12-RUNNER TT)` + công tắc `[Natural | Raw]` (tách `PRECONDITION` / `TRIGGER`, tách nhánh `EITHER` / `OR` khi `condition_natural.length > 1`).
  - `triggers.length > 1`: Header → Desc → Thanh tiêu đề `TRIGGERS (N)` + công tắc `[Natural | Raw]` → Danh sách hộp `TRIGGER 1..N` tự chứa (mỗi hộp có `Base Duration`, `Conditions`, và `Effects` riêng).

### 3.5. Quy trình Visual QA bằng MCP `tauri`
1. Copy file mẫu `TT-20260710_081736_661.json` vào `%LOCALAPPDATA%\UmaHowa\captures\Team trials\` (nếu thư mục đang trống) để cửa sổ có dữ liệu thực tế ngay khi mở.
2. Khởi chạy `pnpm tauri dev` nền (IsDaemon=true) và chờ app sẵn sàng.
3. Gọi MCP `tauri`:
   - `driver_session` (`action: "start"`) kết nối bridge.
   - `read_logs` kiểm tra **0 lỗi console / JS / IPC**.
   - `webview_screenshot` chụp **Screen 1 (`Squad Overview`)**, kiểm tra bằng mắt bố cục 5 cột × 3 thẻ trên `1600×900`, bấm `Focus Issues` qua `webview_interact` để xác nhận lọc.
   - Dùng `webview_interact` click vào 1 thẻ Uma mở **Screen 2 (`Uma Deep-Dive`)**, chụp `webview_screenshot` kiểm tra 3 cột (`Profile + Consistency + Breakdown` | `Skill Audit + Playbook` | `Snapshot History + Diff`).
   - Kích hoạt `SkillHoverTooltip` trên một skill, chụp `webview_screenshot` cả chế độ **`Natural`** lẫn **`Raw`** để xác nhận hiển thị sắc nét và không bị cắt mép.
4. Dừng `pnpm tauri dev` sạch sẽ sau khi QA đạt 100%.
