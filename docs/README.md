# UmaHowa v2 — Tài liệu Kiến trúc & Đặc tả Hệ thống

> **Định vị sản phẩm**: Ứng dụng Desktop Companion đa năng, gọn nhẹ, chạy nền (System Tray) dành cho người chơi **Umamusume: Pretty Derby (Global Steam)**, kết nối trực tiếp với bộ trích xuất telemetry read-only **[Howa](https://github.com/Zennisch/Howa)**.

---

## 1. Bối cảnh & Lý do Tái cấu trúc từ đầu (Greenfield Rebuild)

Phiên bản `UmaHowa v1` ban đầu được xây dựng như một công cụ phân tích dữ liệu Team Trials, nhưng trong quá trình vận hành và mở rộng đã bộc lộ ba hạn chế cốt lõi:

1. **Giao diện nặng mùi SaaS / BI Công sở**: Bố cục Left Sidebar xám kết hợp biểu đồ tròn (Pie Chart), biểu đồ đường nhiều lưới (Line Chart) và thuật ngữ phân tích dữ liệu khô khan tạo cảm giác như một phần mềm kế toán/dự toán doanh nghiệp thay vì một công cụ đồng hành khi chơi game.
2. **Backend phức tạp & Ôm đồm Machine Learning quá sớm**: Đưa các mô hình dự đoán/suy diễn phức tạp vào khi dữ liệu chưa sẵn sàng khiến mã nguồn phình to, khó kiểm chứng đúng/sai và rất tốn công bảo trì qua các bản cập nhật game.
3. **Phụ thuộc chồng chéo khi cài đặt**: Trước khi có `Howa`, người dùng phải tự cài `Hachimi Edge` + `horseACT` + sửa cấu hình thủ công. Nay `Howa` (`v0.1.0+`) đã giải quyết triệt để khâu trích xuất dữ liệu độc lập, đây là thời điểm lý tưởng để viết lại `UmaHowa v2` từ đầu (Greenfield) trên cùng hệ sinh thái **Rust (`Tauri v2`)**.

---

## 2. Tầm nhìn Sản phẩm `UmaHowa v2`

`UmaHowa v2` hướng tới trở thành **Trợ lý Huấn luyện viên (Tactical Companion App)** toàn diện cho người chơi phổ thông lẫn người chơi tối ưu đội hình:

- **Trụ cột Core (Triển khai đầu tiên)**:
  - **Team Trials Tactical Analyzer**: Theo dõi phong độ thực của toàn đội hình, chỉ ra chính xác những vị trí đang kéo tụt điểm (*Low Output*) hoặc nổ điểm thất thường do hên xui (*Boom-or-Bust / High RNG*), kiểm chứng tỷ lệ nổ skill thực chiến, tích lũy cẩm nang chọn skill theo từng `Distance × Running Style`, và tự động so sánh hiệu quả giữa các đời build (`Snapshot Diff`).
  - **1-Click `Howa.dll` Lifecycle Manager**: Tự nhận diện thư mục game Steam, cài đặt / cập nhật / gỡ cài đặt `Howa` (`version.dll`), kiểm tra tương thích với `Hachimi Edge` và Windows 11 Smart App Control (`SAC Pre-Flight Probe`), theo dõi trạng thái hoạt động trực tiếp từ `howa/status.json`.
- **Các Module Mở rộng (Phát triển song song giữa `Howa.dll` và `UmaHowa` sau Core)**:
  - **Account Stamina Tracker (`TP / RP`)**: Theo dõi thời gian hồi phục thể lực theo thời gian thực khi ứng dụng thu nhỏ dưới System Tray và bắn thông báo hệ điều hành (OS Toast Notification) ngay khi đầy bình.
  - **Account Uma Roster Analyzer**: Quản lý, lọc và đánh giá danh sách Veteran Umas (`TrainedChara`) hiện có trong tài khoản.
  - **Champions Meeting / Room Match Testing**: Mở rộng từ hạ tầng giải mã `race_scenario` sẵn có.

---

## 3. Bốn Nguyên tắc Thiết kế Bất biến (Core Design Principles)

| # | Nguyên tắc | Nội dung cam kết |
|---|---|---|
| **P1** | **Game-First Tactical UI (Anti-SaaS)** | Loại bỏ hoàn toàn Left Sidebar cây thư mục, Pie Chart và các bộ UI kit quản trị doanh nghiệp. Giao diện sử dụng tông màu sân đấu sáng ấm (`Tracen Daylight`), thẻ nhân vật trực quan, bảng màu chỉ số chuẩn trong game và bố cục khung hình chuẩn `16:9` (`1600×900`). |
| **P2** | **Empirical Telemetry Only (Zero Guesswork)** | Tuyệt đối không dùng ML hộp đen và không tự suy diễn nhân quả thiếu kiểm chứng. Không viết bộ giả lập ngược điều kiện skill để đoán "vì sao skill xịt". Mọi nhận xét trên UI đều là **thống kê thực chứng có điều kiện** truy vấn trực tiếp từ SQLite (`< 2ms`). |
| **P3** | **Rust-Heavy, Thin-View** | 100% logic đọc file, giải mã nhị phân `race_scenario`, chuẩn hóa điểm số, gom nhóm thống kê và lưu trữ SQLite nằm gọn trong Rust. React 19 chỉ đóng vai trò lớp hiển thị mỏng (stateless/query-driven) giao tiếp qua cầu nối sinh kiểu tự động `tauri-specta`. |
| **P4** | **Modular & Background-Ready** | Thiết kế tách module ngay từ ngày đầu để đóng cửa sổ là ẩn xuống System Tray với mức tiêu thụ RAM nền cực thấp (`< 15 MB`), đồng thời đảm bảo repo mã nguồn sạch bản quyền 100% (không nhúng ảnh sprite của Cygames vào Git). |

---

## 4. Liên kết Thiết kế & Chỉ mục Tài liệu

- 🎨 **Bản thiết kế UI/UX chuẩn trên Figma (`1600×900` · English)**: [UmaHowa v2 — Tactical Squad Concept](https://www.figma.com/design/Pl8qtTjuGJZ53Wl8AKHiWm)
- 🔗 **Kho lưu trữ DLL Companion**: [Zennisch/Howa](https://github.com/Zennisch/Howa)

### Danh mục tài liệu kỹ thuật

1. **[01-product-requirements-and-ux.md](./01-product-requirements-and-ux.md)** — Đặc tả Yêu cầu Sản phẩm (PRD), hệ thống `Tracen Daylight` Design Tokens, chi tiết 2 màn hình chính (`Squad Overview` & `Uma Deep-Dive`) và component `Skill Hover Tooltip` (`Natural` vs `Raw`).
2. **[02-system-architecture-and-tech-stack.md](./02-system-architecture-and-tech-stack.md)** — Kiến trúc Tauri v2, danh sách dependencies chính thức, cơ chế System Tray chạy nền, cầu nối IPC `tauri-specta` và module quản lý vòng đời `Howa.dll`.
3. **[03-analytics-engine-and-database.md](./03-analytics-engine-and-database.md)** — Pipeline giải mã `TT-*.json` + binary `race_scenario`, thiết kế bảng SQLite (`rusqlite` WAL), công thức `Adjusted Score`, `Lineup Epoch`, `P10–P90` / `Range Capsules` / `Histogram`, `Snapshot Diff` và ranh giới thuật toán.
4. **[04-static-data-hub-and-asset-pipeline.md](./04-static-data-hub-and-asset-pipeline.md)** — Kiến trúc kho dữ liệu tĩnh vệ tinh (`uma-howa-data` trên GitHub Pages), quy trình GitHub Actions đồng bộ hash từ manifest, cấu trúc `catalog.json`, bộ trích xuất từ điển Skill (Global + JP) và cơ chế cache `.webp` offline.
5. **[05-implementation-roadmap.md](./05-implementation-roadmap.md)** — Lộ trình triển khai chia theo từng Phase độc lập áp dụng quy trình Spec-Driven Development (`Spec -> Plan -> Tasks -> Implement`).
6. **[06-domain-model-and-database-schema.md](./06-domain-model-and-database-schema.md)** — Kiểm toán chi tiết từng trường (KEEP vs DROP) từ `TT-*.json` & đầu ra giải mã `race_scenario` của `hakuraku`, bảng giải mã `raw_score_id` / `score_bonus_id`, sơ đồ lớp miền (Domain Class Diagram) và lược đồ SQLite DDL chính thức.
