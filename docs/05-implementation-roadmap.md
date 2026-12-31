# 05 — Lộ trình Triển khai theo Phase (SDD Workflow) & Khung Mở rộng

---

## 1. Quy trình Phát triển & Kỷ luật Kỹ thuật

Toàn bộ quá trình hiện thực hóa `UmaHowa v2` tuân thủ cùng tiêu chuẩn kỹ thuật nghiêm ngặt đã áp dụng thành công trên `Howa.dll`:

1. **Spec-Driven Development (SDD)**: Mỗi Phase đi qua đủ 4 bước tuần tự:
   - `docs/specs/phase-X-*.md` (Đặc tả chi tiết & tiêu chí nghiệm thu — chờ duyệt)
   - `docs/plans/phase-X-*.md` (Thiết kế kỹ thuật chi tiết tới từng file/struct)
   - `docs/tasks/phase-X-*.md` (Chia nhỏ tác vụ kiểm chứng được — chờ duyệt)
   - Triển khai trên nhánh tính năng riêng (`feature/phase-X-...`) với các **Atomic Commits** theo chuẩn *Conventional Commits* (`feat(ingest): ...`, `feat(ui): ...`).
2. **Kiểm chứng Tự động Trước Khi Qua Phase (Exit Gates)**:
   - Rust (`src-tauri`): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`.
   - Frontend (`src`): `tsc --noEmit`, kiểm tra khớp kiểu `bindings.ts` từ `tauri-specta`, và build production `vite build`.

---

## 2. Lộ trình Triển khai Core MVP (`Phase 0` $\rightarrow$ `Phase 3`)

```mermaid
flowchart LR
    P0["Phase 0<br/>Static Data Hub<br/>(uma-howa-data)"]
    P1["Phase 1<br/>SQLite, Ingest &<br/>Analytics Core"]
    P2["Phase 2<br/>1600x900 Tactical UI<br/>& Skill Tooltips"]
    P3["Phase 3<br/>Howa 1-Click Manager,<br/>System Tray & CI"]
    P4["Phase 4+ (Co-Evolution)<br/>TP/RP Tray Notifications<br/>& Uma Roster"]

    P0 --> P1 --> P2 --> P3 --> P4
```

---

### Phase 0 — Kho Dữ liệu Tĩnh `uma-howa-data` & Kiểm toán Từ điển Skill
**Mục tiêu**: Khóa chặt nguồn dữ liệu tĩnh `catalog.json` và bộ từ điển dịch điều kiện/hiệu ứng Skill trước khi viết code ứng dụng.

- **Hạng mục triển khai**:
  1. Thiết lập cấu trúc kho `uma-howa-data` và script đồng bộ manifest `umamusume.json` từ GameTora (so khớp 4 hash `characters`, `character-cards`, `evolutions`, `skills`).
  2. Xây dựng bộ biên dịch `catalog.json` (gộp 4 bảng, áp `loc.en`, giữ skill JP `unreleased`, trải phẳng `gene_version` `9xxxxx`) và quy trình chuyển đổi ảnh mới `.png` $\rightarrow$ `.webp`.
  3. Viết script quét toàn bộ `skills.json` để trích xuất 100% unique condition keys, `effects.type`, `target`, `value_scale`; hoàn thiện bảng ánh xạ từ điển cho chế độ `Natural` (quy đổi sẵn `order_rate` sang hệ 12 ngựa Team Trials).
  4. Cấu hình GitHub Actions chạy định kỳ `12h/lần` xuất lên GitHub Pages (`/v1/manifest.json`, `/v1/catalog.json`, `/v1/compat.json`, `/v1/icons/...`) và trích xuất bản `catalog.baseline.json` đầu tiên đưa vào `uma-howa`.
- **Exit Gate 0**: GitHub Pages phục vụ thành công `catalog.json` + `.webp`; script kiểm toán xác nhận 100% các khóa hiện hành trong `skills.json` đều được map hoặc xử lý sạch mà không có lỗi parse.

---

### Phase 1 — Nền tảng Dữ liệu Rust, Giải mã `race_scenario` & Analytics Engine
**Mục tiêu**: Hoàn thiện toàn bộ "bộ não" Backend trong `src-tauri` và xuất đầy đủ `bindings.ts` qua `tauri-specta`.

- **Hạng mục triển khai**:
  1. Thiết lập `rusqlite` (`bundled`, `WAL mode`) và bộ migrations khởi tạo lược đồ `umahowa.db` (`lineup_epochs`, `trained_uma_snapshots`, `matches`, `match_rounds`, `uma_race_entries`, `uma_skill_activations`).
  2. Hiện thực hóa `catalog` module trong Rust: nạp `catalog.baseline.json`, đồng bộ nền từ GitHub Pages, cache `.webp` xuống `%LOCALAPPDATA%\UmaHowa\cache\`, và bộ format dữ liệu `SkillHoverDto` cho cả hai chế độ `Natural` và `Raw` (hỗ trợ cả 1-Trigger lẫn Multi-Trigger).
  3. Hiện thực hóa `ingest::parser` đọc `TT-*.json`, tính `match_fingerprint` chống trùng lặp, và giải mã nhị phân `Base64 -> Gzip -> Little-Endian` của `race_scenario` (thứ hạng các chặng, skill kích hoạt, `0 HP`, `Late Start`, `Rushed`).
  4. Hiện thực hóa `ingest::watcher` (`notify`) quét bù khi mở app và ingest tức thì khi có file mới.
  5. Hiện thực hóa `analytics` queries: `Adjusted Score` (tách `Parfait`), `Lineup Epoch`, `P10 / Mean / P90`, `40-Bucket Range Capsules`, `14-Bin Score Histogram`, `Data Observations` thực chứng, `Archetype Skill Playbook` (`Solo` vs `Multi-style`), và `Automated Snapshot Diff`.
  6. Xuất toàn bộ Tauri Commands có gắn `#[specta::specta]` sang `src/bindings.ts`.
- **Exit Gate 1**: Toàn bộ unit & integration tests chạy xanh trên các file `TT-*.json` thực tế (xác nhận tốc độ ingest `< 5ms/file` và truy vấn tổng hợp `< 2ms`).

---

### Phase 2 — Giao diện Team Trials Tactical UI (`1600 × 900`)
**Mục tiêu**: Hiện thực hóa chính xác thiết kế Figma `Tracen Daylight` trên cửa sổ `1600 × 900` bằng React 19 + Tailwind CSS v4 + Custom SVG.

- **Hạng mục triển khai**:
  1. Thiết lập hệ thống CSS Variables `Tracen Daylight`, font chữ (`Nunito`, `Outfit`, `JetBrains Mono`), và cấu hình cửa sổ Tauri chuẩn `1600 × 900` (`minWidth` / responsive scaling).
  2. Xây dựng bộ component biểu đồ SVG thuần nhẹ: `RangeCapsuleStrip` (tự chuyển từ cột lẻ sang 40 capsules khi `N > 45`), `SpreadMeter12`, `BimodalBarsAndHistogram`, và `StackedScoreBar`.
  3. Xây dựng `AssetImage` component (hiển thị ảnh `.webp` từ cache local, tự động fallback về khung Silhouette tô màu `color_main` của nhân vật khi chưa có ảnh).
  4. Hiện thực hóa **Screen 1 (`Squad Overview`)**: `TopCompanionBar` (chọn cửa sổ mẫu, nút lọc `Focus Issues`), `Team Form Banner`, và lưới **5 Cột Dọc × 3 Thẻ Uma**.
  5. Hiện thực hóa **Screen 2 (`Uma & Archetype Deep-Dive`)**: Thanh chuyển nhanh 3 đồng đội cùng cự ly, Cột 1 (Hồ sơ 5 chỉ số màu + Biến thiên điểm + `Data Observations` + `Score Breakdown`), Cột 2 (`Current Build Skill Audit` + `Archetype Skill Playbook`), Cột 3 (`Snapshot History` + `Automated Snapshot Diff`).
  6. Hiện thực hóa **`Skill Hover Tooltip`** định vị bằng `@floating-ui/react`, tự động chuyển đổi bố cục 1-Trigger / Multi-Trigger và công tắc `[Natural | Raw]`.
- **Exit Gate 2**: Chạy thực tế cùng game đang mở với `Howa.dll` — vừa đá xong 1 lượt Team Trials trong game là UI `UmaHowa` tự động nảy số liệu mới tức thì, không giật lag, đúng màu sắc và tỉ lệ `16:9` trên Figma.

---

### Phase 3 — Quản lý `Howa.dll` 1-Click, System Tray & CI/CD Phát hành
**Mục tiêu**: Biến `UmaHowa` thành sản phẩm hoàn chỉnh sẵn sàng đóng gói tới tay người dùng phổ thông mà không cần cài đặt thủ công bất kỳ thành phần phụ nào.

- **Hạng mục triển khai**:
  1. Hiện thực hóa `howa_manager`: tự dò thư mục game qua Steam `libraryfolders.vdf`, đọc PE `ProductName`/`FileVersion` của `version.dll` (bảo vệ tương thích với `Hachimi Edge`), chạy tiến trình thử `SAC Pre-Flight Probe` trên Windows 11, màn hình `Informed Consent`, tải/kiểm tra `SHA-256` từ GitHub Releases của `Howa`, và đồng bộ `howa/config.json`.
  2. Theo dõi realtime `<GameDir>\howa\status.json` và đối chiếu `/v1/compat.json` để cập nhật viên pill trạng thái `Howa` trên Top Bar + Modal quản lý chi tiết.
  3. Hoàn thiện vòng đời **System Tray & Low-RAM Background**: `tauri-plugin-single-instance`, đóng cửa sổ thu gọn xuống Tray (giải phóng WebView2 để giữ RAM nền `< 15 MB`, mở lại nhanh từ Tray).
  4. Thiết lập GitHub Actions CI & Release cho `uma-howa` (kiểm tra Rust + TypeScript, đóng gói bộ cài NSIS/MSI nhẹ trên Windows kèm `SHA256SUMS.txt`).
- **Exit Gate 3**: Kiểm thử trọn vòng đời người dùng cuối từ lúc cài mới `UmaHowa` $\rightarrow$ bấm 1-Click cài `Howa.dll` $\rightarrow$ mở game chạy Team Trials $\rightarrow$ đóng cửa sổ xuống Tray kiểm tra RAM `< 15 MB` $\rightarrow$ mở lại xem phân tích.

---

## 3. Lộ trình Phát triển Song song Về sau (`Phase 4+` — Co-Evolution với `Howa.dll`)

Nhờ kiến trúc tách module ở Rust và thiết kế sẵn thanh điều hướng trên `TopCompanionBar`, các tính năng tiếp theo sẽ được phát triển theo từng cặp module độc lập giữa `Howa.dll` và `UmaHowa`:

1. **Module `TP / RP Background Stamina Tracker`**:
   - *Phía `Howa.dll`*: Bổ sung module nhẹ đọc thông tin `tp_info` / `rp_info` (thể lực hiện tại, tối đa, mốc Unix timestamp hồi đầy `max_recovery_time`) mỗi khi người dùng vào Home / tiêu hao thể lực, ghi atomic ra `howa/stamina.json` (hoặc tái sử dụng `rp_info` đã có sẵn trong file `TT-*.json`).
   - *Phía `UmaHowa`*: Bộ hẹn giờ nền trong Rust tính ngược giây hồi từng điểm TP/RP ngay cả khi game đã tắt và cửa sổ `UmaHowa` đã đóng xuống Tray, bắn **OS Toast Notification** qua `tauri-plugin-notification` khi sắp đầy hoặc vừa đầy bình.
2. **Module `Account Uma Roster Analyzer`**:
   - *Phía `Howa.dll`*: Tận dụng luồng hook `WorkTrainedCharaData.UpdateAll` đã có sẵn để tùy chọn xuất snapshot danh sách Veteran Umas ra file atomic `roster.json` (đã lọc sạch `viewer_id`).
   - *Phía `UmaHowa`*: Mở tab `Uma Roster` trên Top Bar để lọc, tìm kiếm nhân tố kế thừa (Sparks/Factors), gợi ý ứng viên sáng giá trong kho để đắp vào các vị trí đang bị gắn cờ yếu bên tab `Team Trials`.
