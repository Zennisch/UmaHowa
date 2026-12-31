# 02 — Kiến trúc Hệ thống Tauri v2, Tech Stack & Quản lý `Howa.dll`

---

## 1. Danh mục Tech Stack Chính thức

Bộ công nghệ của `UmaHowa v2` được lựa chọn để đồng bộ tối đa với hệ sinh thái **Rust Edition 2024** của `Howa.dll`, loại bỏ hoàn toàn các thư viện ORM nặng và UI kit kiểu doanh nghiệp.

### 1.1. Backend (`src-tauri` — Rust Edition 2024)

| Nhóm chức năng | Crate / Plugin | Lý do lựa chọn |
|---|---|---|
| **Desktop Runtime** | `tauri` (`v2`, feature `tray-icon`) | Khung ứng dụng gọn nhẹ, hỗ trợ sẵn System Tray gốc trên Windows và quản lý vòng đời WebView2 linh hoạt. |
| **Tauri Plugins** | `tauri-plugin-single-instance`, `tauri-plugin-notification`, `tauri-plugin-dialog`, `tauri-plugin-opener` | Chống chạy trùng nhiều tiến trình, bắn OS Toast Notification (cho `TP/RP` tương lai), mở hộp thoại chọn thư mục game dự phòng và mở thư mục log/captures. |
| **Type-safe IPC** | `specta`, `tauri-specta` | Tự động xuất file `bindings.ts` từ các `#[tauri::command]` và `struct` Rust — triệt tiêu 100% lỗi lệch kiểu DTO giữa Rust và TypeScript. |
| **Offline Database** | `rusqlite` (`features = ["bundled"]`), `rusqlite_migration` | Nhúng trực tiếp SQLite hiện đại vào `.exe` (bật `WAL mode`), tốc độ biên dịch nhanh gấp nhiều lần ORM, truy vấn thống kê `< 2ms`, không để lọt SQL lên tầng Frontend. |
| **File Watcher** | `notify`, `notify-debouncer-mini` | Bắt tức thì sự kiện atomic rename từ `AtomicFileSink` của `Howa` trên thư mục `captures/` và `howa/status.json` mà không cần vòng lặp polling tốn CPU. |
| **Binary & JSON** | `serde`, `serde_json`, `base64`, `flate2` | Giải mã `TT-*.json` và giải nén luồng nhị phân `Base64 -> Gzip -> Little-Endian Structs` của `race_scenario` (không cần thư viện Protobuf). |
| **Network & Crypto** | `reqwest` (`rustls-tls`, `json`), `sha2` | Tải `catalog.json` / `.webp` từ GitHub Pages `uma-howa-data`, tải bản cập nhật `Howa.dll` từ GitHub Releases và kiểm chứng toàn vẹn `SHA-256`. |
| **Win32 Integration** | `windows-sys` | Đọc thông tin PE (`GetFileVersionInfoW`) của `version.dll` trong thư mục game và thực thi `SAC Pre-Flight Probe`. |

### 1.2. Frontend (`src` — Thin React SPA)

| Nhóm chức năng | Thư viện | Lý do lựa chọn |
|---|---|---|
| **Core UI** | `React 19` + `Vite 8` + `TypeScript 6` | SPA thuần túy cực nhẹ, tốc độ build nhanh, không kéo theo độ phức tạp của các framework SSR. |
| **Async Data & Cache** | `@tanstack/react-query` (`v5`) | Quản lý dữ liệu từ Tauri IPC commands và tự động `invalidateQueries` khi nhận sự kiện realtime từ Rust watcher. |
| **Styling & Tokens** | `Tailwind CSS v4` + CSS Variables | Ánh xạ 1:1 hệ thống biến màu/khoảng cách `Tracen Daylight` từ Figma mà không bị đóng khung vào giao diện xám của các bộ component SaaS. |
| **Headless Overlay** | `@floating-ui/react` (hoặc `@radix-ui/react-tooltip`) | Định vị thông minh cho `Skill Hover Tooltip` (tự động flip/shift khi rê chuột sát mép dưới màn hình `1600×900`) mà không áp đặt CSS sẵn. |
| **Data Visualization** | **Custom Declarative SVG / CSS** | Toàn bộ thanh `12-Segment Spread`, `Stacked Score Bar`, `40-Bucket Range Capsules` và `Score Histogram` được viết trực tiếp bằng SVG nhẹ (~30 dòng/component), không dùng `Chart.js` / `Recharts` / `ECharts`. |

---

## 2. Sơ đồ Kiến trúc Tổng thể & Tổ chức Module

```mermaid
flowchart TB
    subgraph GameSpace["Game Process (UmamusumePrettyDerby.exe)"]
        HOWA["Howa (version.dll)"]
    end

    subgraph Disk["Local Filesystem"]
        CAP["%LOCALAPPDATA%/UmaHowa/captures/Team trials/TT-*.json"]
        STAT["<GameDir>/howa/status.json & config.json"]
        CACHE["%LOCALAPPDATA%/UmaHowa/cache/ (catalog.json + *.webp)"]
        SQLITE[("%LOCALAPPDATA%/UmaHowa/umahowa.db (SQLite WAL)")]
    end

    subgraph Remote["GitHub Static Infrastructure"]
        PAGES["uma-howa-data (GitHub Pages)<br/>manifest.json + catalog.json + *.webp + compat.json"]
        REL["Zennisch/Howa (GitHub Releases)<br/>version.dll + SHA256SUMS.txt"]
    end

    subgraph TauriApp["UmaHowa Desktop App (Tauri v2)"]
        subgraph RustCore["Rust Backend Core (src-tauri)"]
            WATCH["ingest::watcher (notify)"]
            PARSER["ingest::parser (TT JSON + race_scenario)"]
            DB["db + analytics (rusqlite queries)"]
            CAT["catalog::sync & skill_dict"]
            HMAN["howa_manager (Steam VDF + PE + SAC Probe)"]
            TRAY["tray & background lifecycle"]
            EXT["[Future Modules]<br/>stamina_tracker (TP/RP) | roster"]
        end

        subgraph ReactUI["Thin React 19 View (WebView2)"]
            S1["Squad Overview (1600x900)"]
            S2["Uma & Archetype Deep-Dive (1600x900)"]
            TIP["Skill Hover Tooltip (Natural / Raw)"]
            HMOD["Howa Manager & Settings Modal"]
        end
    end

    HOWA -- "AtomicFileSink" --> CAP
    HOWA -- "AtomicFileSink" --> STAT
    CAP -- "FS Event" --> WATCH
    STAT -- "FS Event" --> HMAN
    WATCH --> PARSER --> SQLITE
    DB <--> SQLITE
    CAT <--> CACHE
    PAGES -- "HTTPS Sync" --> CAT
    PAGES -- "compat.json" --> HMAN
    REL -- "HTTPS + SHA-256" --> HMAN
    RustCore <== "tauri-specta IPC + Events" ==> ReactUI
```

### Cấu trúc thư mục chuẩn của kho mã nguồn `uma-howa`

```text
uma-howa/
├── docs/                           # Bộ tài liệu kiến trúc & SDD (specs/, plans/, tasks/)
├── src/                            # Thin React 19 Frontend
│   ├── bindings.ts                 # Auto-generated bởi tauri-specta (KHÔNG sửa tay)
│   ├── styles/
│   │   └── tokens.css              # Biến màu & typography Tracen Daylight
│   ├── components/
│   │   ├── charts/                 # RangeCapsuleStrip, ScoreHistogram, StackedScoreBar, SpreadMeter12
│   │   ├── skill/                  # SkillThumbnailRow, SkillHoverTooltip
│   │   └── layout/                 # TopCompanionBar, AssetImage (với Silhouette fallback)
│   └── features/
│       ├── squad-overview/         # Screen 1 (5 cột cự ly + Team Form Banner)
│       ├── uma-deep-dive/          # Screen 2 (Variance + Audit/Playbook + Snapshot Diff)
│       └── howa-manager/           # Modal quản lý cài đặt/trạng thái Howa.dll
└── src-tauri/                      # Rust Core Backend
    ├── assets/
    │   └── catalog.baseline.json   # Bản snapshot catalog.json nhúng sẵn (0 ảnh bản quyền)
    ├── migrations/                 # Các file SQL đánh số phiên bản cho rusqlite_migration
    └── src/
        ├── db/                     # Quản lý kết nối SQLite WAL & migrations
        ├── ingest/                 # File watcher, bộ giải mã TT-*.json & binary race_scenario
        ├── analytics/              # Adjusted Score, Epoch, P10-P90, Playbook & Snapshot Diff
        ├── catalog/                # Đồng bộ GitHub Pages, cache .webp & từ điển dịch Skill DSL
        ├── howa_manager/           # Dò Steam VDF, kiểm tra PE, SAC Probe, cài/gỡ Howa.dll
        ├── tray/                   # Quản lý System Tray, vòng đời đóng/mở WebView2 & Notifications
        └── commands/               # Các hàm #[tauri::command] gắn #[specta::specta]
```

---

## 3. Vòng đời Chạy nền (System Tray) & Tối ưu RAM

Vì `UmaHowa` được định hướng mở sẵn suốt thời gian chơi game (và về sau trực chiến 24/7 để báo đầy bình `TP/RP`), việc tiết kiệm tài nguyên khi thu nhỏ là yêu cầu bắt buộc:

1. **Chế độ Đóng-xuống-Khay (`Close-to-Tray`)**:
   - Tiến trình chính của Rust (`tauri::Builder`) giữ `RunEvent::ExitRequested { api, .. }` khi không phải lệnh `Quit` chủ động từ menu Tray.
   - Khi người dùng bấm nút đóng cửa sổ (`X`), thay vì chỉ ẩn (`hide()`) giữ nguyên tiến trình `msedgewebview2.exe` ngốn `120–200 MB` RAM, ứng dụng có thể **đóng/hủy cửa sổ WebView2 (`main_window.destroy()`)** trong khi tiến trình Rust nền (`notify` file watcher + SQLite + System Tray icon + bộ đếm `TP/RP` tương lai) vẫn sống với mức tiêu thụ RAM chỉ **`~8–15 MB`** và `0% CPU`.
   - Khi người dùng click đúp vào biểu tượng `UmaHowa` dưới System Tray, Tauri khởi tạo lại cửa sổ WebView2 `1600×900` trong `< 250ms` và nạp dữ liệu tức thì từ SQLite.
2. **Đồng bộ Sự kiện Realtime khi Cửa sổ Đang Mở**:
   - Ngay khi `ingest` xử lý xong một file `TT-*.json` mới, Rust phát sự kiện Tauri `app.emit("captures:ingested", summary)`.
   - Frontend lắng nghe sự kiện này một lần ở cấp `AppRoot` và gọi `queryClient.invalidateQueries({ queryKey: ["team-trials"] })` để màn hình tự cập nhật mượt mà không cần nút Refresh thủ công.

---

## 4. Đặc tả Module Quản lý `Howa.dll` (`howa_manager`)

Module này hiện thực hóa cầu nối vận hành giữa ứng dụng Desktop và DLL trích xuất dữ liệu trong game:

### 4.1. Tự động Nhận diện Thư mục Game (`Steam Discovery`)
1. Đọc đường dẫn cài đặt Steam từ Windows Registry (`HKCU\Software\Valve\Steam\SteamPath`).
2. Parse file `<SteamPath>/steamapps/libraryfolders.vdf` để duyệt qua tất cả ổ đĩa thư viện Steam, tìm `appmanifest_3224770.acf` (AppID Global của *Umamusume: Pretty Derby*) và xác minh sự tồn tại của `UmamusumePrettyDerby.exe`.
3. Cho phép chọn đường dẫn thủ công qua `tauri-plugin-dialog` nếu người dùng lưu game ở vị trí đặc biệt.

### 4.2. Nhận diện Thông minh `version.dll` & Tương thích `Hachimi Edge`
Trước mọi thao tác cài đặt/cập nhật, `howa_manager` đọc bảng tài nguyên `VS_VERSIONINFO` của file `<GameDir>\version.dll` (nếu đang tồn tại) bằng API Win32 `GetFileVersionInfoW`:

| Trạng thái `<GameDir>\version.dll` | Hành xử của `UmaHowa` |
|---|---|
| **Chưa tồn tại** | Sẵn sàng cài đặt `Howa` ở chế độ mặc định `version.dll` (1-Click). |
| **Tồn tại & `ProductName == "Howa"`** | Nhận diện đúng `Howa` đang được cài, đọc `FileVersion` để so sánh với phiên bản mới nhất trên GitHub Releases (`Update available` hoặc `Up to date`). |
| **Tồn tại & `ProductName != "Howa"`** *(VD: `Hachimi Edge` đang chiếm `version.dll`)* | **Tuyệt đối không tự ý ghi đè** làm hỏng `Hachimi Edge` của người dùng. Hiển thị hướng dẫn/tùy chọn cài `Howa` dưới tên `howa.dll` để nạp song song hoặc chuyển đổi có xác nhận rõ ràng. |

### 4.3. Kiểm tra An toàn Windows 11 Smart App Control (`SAC Pre-Flight Probe`)
Trước khi chép `Howa` vào thư mục game:
1. Sau khi tải `version.dll` từ GitHub Releases và đối chiếu khớp mã băm `SHA256SUMS.txt` vào thư mục tạm của `UmaHowa`, `UmaHowa.exe` gọi một tiến trình con tự kiểm tra (`UmaHowa.exe --probe-dll <temp_dll_path>`) thực hiện lệnh `LoadLibraryExW` lên DLL đó.
2. Do `Howa` đã được thiết kế an toàn *non-game host no-op* (khi nạp ngoài tiến trình `UmamusumePrettyDerby.exe` thì `DllMain` trả về `TRUE` ngay lập tức mà không chạm vào IL2CPP), nếu máy người dùng đang bật **Windows 11 Smart App Control (SAC)** ở chế độ `Enforcing` chặn DLL chưa ký EV cert, lệnh `LoadLibraryExW` ở tiến trình thử sẽ trả về lỗi `ERROR_SYSTEM_INTEGRITY_POLICY_VIOLATION (4551)` ngay lập tức.
3. Nhờ đó `UmaHowa` chặn trước không chép DLL vào thư mục game (tránh làm game bị treo / không mở được) và hiện thông báo giải thích nguyên nhân rõ ràng cho người dùng.

### 4.4. Xác nhận Đồng thuận (`Informed Consent`), Đồng bộ Config & Theo dõi Sức khỏe
1. **Informed Consent lần đầu**: Trước khi kích hoạt cài đặt `Howa` lần đầu tiên, hiển thị hộp thoại ngắn gọn giải thích nguyên lý hoạt động *100% read-only, 100% offline, 0% PII* kèm xác nhận người dùng tự chịu trách nhiệm theo quy chuẩn phần mềm mã nguồn mở GPLv3.
2. **Đồng bộ `howa/config.json`**: Đảm bảo trường `output_dir` trong `<GameDir>\howa\config.json` luôn khớp chính xác với thư mục mà `ingest::watcher` của `UmaHowa` đang lắng nghe.
3. **Theo dõi `<GameDir>\howa\status.json` & `compat.json`**:
   - Đọc trực tiếp `state` (`active`, `degraded`, `disabled`, `aborted`), `resolved_tier`, trạng thái từng module và `captures_count` để hiển thị lên viên pill `Howa Live` ở góc phải Top Bar.
   - Đối chiếu phiên bản game / phiên bản `Howa` với file `compat.json` trên kho dữ liệu tĩnh `uma-howa-data` để cảnh báo sớm nếu game vừa có bản cập nhật lớn gây lệch cấu trúc (`degraded` / cần nâng cấp `Howa`).
