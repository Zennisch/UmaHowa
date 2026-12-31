# 04 — Kho Dữ liệu Tĩnh (`uma-howa-data` GitHub Pages), `catalog.json` & Từ điển Skill

---

## 1. Mục tiêu Thiết kế

Ứng dụng `UmaHowa` cần hiển thị tên tiếng Anh chính xác, màu sắc đại diện nhân vật (`color_main`), ảnh đại diện Uma, ảnh icon Skill và bảng thông số `Skill Hover Tooltip` đầy đủ (bao gồm cả các cơ chế mới từ máy chủ Nhật Bản trước khi cập nhật lên Global) mà vẫn đảm bảo **4 yêu cầu khắt khe**:

1. **Không phụ thuộc vào bộ cài đặt game trên máy**: Người dùng mở `UmaHowa` trên một máy tính không cài game vẫn xem được đầy đủ phân tích và hình ảnh từ thư mục `captures/`.
2. **Không giải mã phức tạp `UnityFS` / `SQLCipher` ở client**: Loại bỏ gánh nặng bảo trì khóa mã hóa `meta` và giải nén GPU Texture (`BC7`/`ASTC`) trong Rust.
3. **Kho mã nguồn `uma-howa` sạch bản quyền 100%**: Không commit bất kỳ tệp hình ảnh sprite nào trích xuất từ game vào kho mã nguồn ứng dụng chính hay nhúng cứng ảnh vào bộ cài `.exe`.
4. **Không ăn ké băng thông (hotlink) hay phụ thuộc trực tiếp vào bên thứ ba lúc runtime**: Máy người dùng không bao giờ bắn request trực tiếp vào `gametora.com`.

Giải pháp được chốt là xây dựng một kho lưu trữ tĩnh vệ tinh **`uma-howa-data`** triển khai trên **GitHub Pages (Fastly CDN)**, tự động cập nhật định kỳ qua **GitHub Actions** dựa trên đối chiếu mã băm manifest.

---

## 2. Kiến trúc Đồng bộ Định kỳ trên `uma-howa-data` (GitHub Actions)

```mermaid
flowchart LR
    CRON["GitHub Actions Cron<br/>(Every 12 Hours: 0 */12 * * *)"]
    MAN["GET gametora.com/.../umamusume.json<br/>(~12 KB Manifest)"]
    DIFF{"Any of 4 hashes changed?<br/>(characters, character-cards,<br/>evolutions, skills)"}
    STOP["Exit cleanly in < 1s<br/>(0 extra bandwidth)"]
    FETCH["Fetch ONLY changed JSON(s)<br/>+ ONLY missing new PNG icons"]
    BUILD["1. Convert new PNGs -> WebP<br/>2. Join & trim 4 JSONs -> catalog.json (~260 KB)<br/>3. Validate Skill DSL dictionary coverage"]
    DEPLOY["Publish to GitHub Pages (/v1/*)<br/>manifest.json + catalog.json + icons/*.webp + compat.json"]

    CRON --> MAN --> DIFF
    DIFF -- "No (95% of runs)" --> STOP
    DIFF -- "Yes (New game update)" --> FETCH --> BUILD --> DEPLOY
```

### 2.1. Quy trình Incremental Diff Lịch sự & Tiết kiệm
1. Mỗi `12 giờ`, workflow tải duy nhất tệp manifest `https://gametora.com/data/manifests/umamusume.json` (`~12 KB`) và đọc đúng 4 khóa:
   - `"characters"` (VD: `"36e2ee15"`)
   - `"character-cards"` (VD: `"25530cd9"`)
   - `"evolutions"` (VD: `"7d35ecf5"`)
   - `"skills"` (VD: `"79164a62"`)
2. So sánh 4 mã hash này với `state.json` của lần build trước:
   - **Nếu khớp hoàn toàn**: Dừng workflow ngay lập tức, không tạo commit rác, không tốn băng thông nguồn.
   - **Nếu có khóa thay đổi**: Chỉ tải tệp JSON tương ứng (`https://gametora.com/data/umamusume/<key>.<hash>.json`).
3. Từ danh sách `character-cards` (`char_id`, `card_id`) và `skills` (`iconid`), kiểm tra đối chiếu với thư mục ảnh hiện có trên nhánh dữ liệu và **chỉ tải bổ sung những ảnh mới chưa từng tồn tại**:
   - Ảnh chân dung Uma: `chara_stand_{char_id}_{card_id}.png` $\rightarrow$ nén chuẩn sang **`.webp`** (`icons/chara/{card_id}.webp`).
   - Ảnh biểu tượng Skill: `{iconid}.png` $\rightarrow$ nén chuẩn sang **`.webp`** (`icons/skills/{iconid}.webp`).

> [!WARNING]
> **Quy tắc Minh bạch Định dạng (Không Obfuscate Binary)**: Tuyệt đối lưu trữ ảnh dưới định dạng `.webp` chuẩn, **không** XOR hay làm hỏng header nhị phân trên GitHub Pages. Việc đẩy tự động hàng loạt tệp nhị phân bị làm mờ lên GitHub Pages để một tệp `.exe` tải về giải mã rất dễ kích hoạt nhầm bộ lọc chống Malware/Dropper tự động của *GitHub Trust & Safety* trong khi không mang lại giá trị bảo vệ pháp lý thực tế nào cho một dự án mã nguồn mở. Toàn bộ kho ảnh `.webp` của cả trò chơi chỉ nặng dưới **`1.9 MB`**.

### 2.2. Cấu trúc Endpoints Tĩnh trên GitHub Pages (`/v1/`)
- `/v1/manifest.json`: Chứa `catalog_sha256`, `generated_at`, danh sách ID ảnh hiện có để client kiểm tra cập nhật trong vài trăm byte.
- `/v1/catalog.json`: Toàn bộ dữ liệu tra cứu Uma, Card và Skill đã được sơ chế gọn sạch (`~260 KB` gốc, truyền qua HTTPS nén Gzip chỉ khoảng **`~55 KB`**).
- `/v1/icons/chara/{card_id}.webp` & `/v1/icons/skills/{icon_id}.webp`: Kho ảnh tĩnh phục vụ qua CDN.
- `/v1/compat.json`: Kênh thông báo trạng thái tương thích và phiên bản mới nhất của **`Howa.dll`** (giúp `UmaHowa` biết ngay nếu một bản cập nhật game lớn vừa phát hành cần nâng cấp `Howa`).

---

## 3. Đặc tả Sơ chế & Lược đồ `catalog.json`

Thay vì bắt client tải và tự nối 4 tệp JSON thô nặng hơn `3.05 MB` (chứa nhiều ngôn ngữ `ko/zh_tw/ja`, tiểu sử ngựa đời thực, cây nhiệm vụ Career...), script build trên `uma-howa-data` gộp tất cả thành **một tệp nguyên tử (atomic) `catalog.json`**:

1. **Gộp `characters` (`121 KB` $\rightarrow$ `~5 KB`)**: Chỉ giữ `char_id -> { name, color_main, color_sub }`.
2. **Gộp `character-cards` (`251 KB` $\rightarrow$ `~25 KB`)**: Chỉ giữ `card_id -> { char_id, title, rarity, aptitude, stat_bonus, unique_skills }` (ưu tiên `title_en_gl`, fallback sang `title`).
3. **Hấp thụ hoàn toàn `evolutions` (`114 KB` $\rightarrow$ `0 KB`)**: Quét cặp ánh xạ `new -> old` và gắn trực tiếp trường `"evolved_from": <old_skill_id>` vào bản ghi của skill tiến hóa tương ứng.
4. **Chuẩn hóa & Trải phẳng `skills` (`2.55 MB` $\rightarrow$ `~230 KB`)**:
   - **Ưu tiên bản địa hóa Global EN**: Nếu skill có nhánh `loc.en.condition_groups`, sử dụng `loc.en.condition_groups` làm thông số điều kiện chính thức cho người chơi Global Steam; đồng thời vẫn giữ nguyên toàn bộ các skill mới chỉ phát hành tại Nhật (`"unreleased": [..., "en"]` dùng `enname` và `endesc`).
   - **Mô tả chuẩn**: Chọn một trường mô tả rõ nghĩa duy nhất theo thứ tự ưu tiên `endesc ?? desc_en`.
   - **Trải phẳng `gene_version` (`9xxxxx`)**: Tách mọi đối tượng con `gene_version` thành một bản ghi cấp cao nhất độc lập trong `skills["9xxxxx"]` (gắn cờ `"inherited": true`, `"parent_id": 1xxxxx`) để lúc runtime Rust chỉ cần tra cứu băm `O(1)` theo `skill_id` mà không cần rẽ nhánh tìm skill cha.

### Mẫu JSON chuẩn của `catalog.json`

```json
{
  "schema_version": 1,
  "generated_at": "2026-12-31T12:00:00Z",
  "source_hashes": {
    "characters": "36e2ee15",
    "character_cards": "25530cd9",
    "evolutions": "7d35ecf5",
    "skills": "79164a62"
  },
  "characters": {
    "1004": { "name": "Maruzensky", "color_main": "#EA504A", "color_sub": "#FFCD00" }
  },
  "cards": {
    "100401": {
      "char_id": 1004,
      "title": "[Formula R]",
      "rarity": 3,
      "aptitude": ["A", "D", "B", "A", "B", "C", "A", "E", "G", "G"],
      "unique_skills": [100041]
    }
  },
  "skills": {
    "100751": {
      "icon_id": 20013,
      "name": "Crown of Drifting Snow",
      "desc": "Turf · Your speed will slightly increase three times (at the start of the second half of the Middle Leg, halfway through the race, and at the start of the Last Spurt); the effect is stronger in Mile and Medium races.",
      "rarity": "unique",
      "inherited": false,
      "unreleased_en": true,
      "evolved_from": null,
      "activation": "guaranteed",
      "cost": null,
      "triggers": [
        {
          "precondition": null,
          "condition": "phase_laterhalf==1&ground_type==1",
          "base_time": 30000,
          "effects": [{ "type": 27, "value": 2500, "target": null, "value_scale": 42 }]
        },
        {
          "precondition": null,
          "condition": "is_activate_other_skill_detail==1&distance_rate>=50&distance_rate<=51",
          "base_time": 30000,
          "effects": [{ "type": 27, "value": 2500, "target": null, "value_scale": 42 }]
        },
        {
          "precondition": null,
          "condition": "is_activate_other_skill_detail==2&phase==3",
          "base_time": 30000,
          "effects": [{ "type": 27, "value": 2500, "target": null, "value_scale": 42 }]
        }
      ]
    }
  }
}
```

---

## 4. Pipeline Quét Unique Keys & Bộ Từ điển Tĩnh Dịch Skill (`Natural` vs `Raw`)

Để phục vụ `Skill Hover Tooltip` mà không bao giờ phải đoán mò hay trộn lẫn cú pháp:

1. **Công cụ Kiểm toán Toàn tập (`Dictionary Coverage Extractor`)**:
   - Trong kho `uma-howa-data` (và bộ test của `uma-howa`), một script kiểm toán quét toàn bộ hàng nghìn skill (cả Global lẫn JP mới nhất) để trích xuất tập hợp duy nhất (Unique Set) của:
     - Tất cả tên biến vế trái trong `precondition` và `condition` (tách bởi `@` cho nhánh `OR` và `&` cho mệnh đề `AND`, ví dụ: `phase`, `phase_laterhalf`, `phase_laterhalf_random`, `distance_type`, `distance_rate`, `order`, `order_rate`, `is_finalcorner`, `corner`, `temptation_count`, `activate_count_heal`, `is_activate_other_skill_detail`, `blocked_side_continuetime`, `overtake_target_time`...).
     - Tất cả mã `effects.type` (VD: `1..5` Passive Stats, `9` Stamina Recovery, `21` Current Speed, `27` Target Speed, `28` Lane Move, `31` Acceleration...).
     - Tất cả mã mục tiêu `target` và hệ số `value_scale`.
2. **Quy tắc Dịch hai Chế độ Thuần khiết trong `catalog::skill_dict`**:
   - **Chế độ `Natural` (Mặc định)**:
     - Tra bảng từ điển tĩnh để biến mỗi cụm điều kiện (hoặc cặp gộp khoảng như `order_rate>=50 & order_rate<=70`) thành nhãn tiếng Anh tự nhiên hoàn chỉnh (`Rank 6th–8th (50–70%)` — tính sẵn trên quy mô **12 ngựa của Team Trials** theo công thức $\text{round}(\text{rate} \times 12 / 100)$).
     - **Fallback bất tử**: Nếu một bản cập nhật JP trong tương lai giới thiệu biến điều kiện mới chưa kịp bổ sung vào từ điển, bộ dịch tự động hiển thị biến đó dưới dạng chuỗi sạch (thay `_` bằng khoảng trắng hoặc in biểu thức gốc) và ghi cảnh báo ở CI của `uma-howa-data` để bảo trì viên cập nhật thêm 1 dòng vào từ điển — ứng dụng của người dùng không bao giờ bị crash.
   - **Chế độ `Raw`**:
     - Giữ nguyên chuỗi DSL gốc (`distance_type==2`, `&order_rate>50`), chỉ bổ sung chú thích nhỏ `(TT: Rank > 6)` bên cạnh các mệnh đề `order_rate` để tiện nhẩm cho Team Trials.

---

## 5. Chiến lược Offline Baseline & Cache trên `UmaHowa` Client

Thay vì viết nhánh code fallback kết nối trực tiếp sang `gametora.com` từ máy người dùng (vừa phải bảo trì 2 bộ parser khác nhau, vừa dễ bị chặn bởi Cloudflare), `UmaHowa` đảm bảo khả năng hoạt động bền bỉ qua **3 lớp lưu trữ**:

1. **Lớp 1 — `Bundled Baseline` (Nhúng trong `.exe` lúc biên dịch)**:
   - Tệp văn bản `src-tauri/assets/catalog.baseline.json` (`~260 KB`, **0 hình ảnh**) được nhúng thẳng vào binary lúc đóng gói bản phát hành `UmaHowa`.
   - Ngay cả khi người dùng cài và mở `UmaHowa` lần đầu trên một máy tính **không có Internet** (hoặc khi GitHub Pages đang bảo trì), 100% tên nhân vật, viền màu `color_main`, tên kỹ năng và toàn bộ nội dung `Skill Hover Tooltip` vẫn hiển thị đầy đủ; các ô ảnh sẽ hiển thị khung **Silhouette Placeholder** phối đúng màu đại diện của nhân vật đó.
2. **Lớp 2 — `Persistent Disk Cache` (`%LOCALAPPDATA%\UmaHowa\cache\`)**:
   - Mọi bản cập nhật `catalog.json` mới hơn bản baseline và mọi tệp ảnh `.webp` đã tải về từ GitHub Pages đều được lưu bền vững trên ổ đĩa cục bộ và phục vụ qua custom asset protocol/local path với độ trễ `0ms`.
3. **Lớp 3 — `Background Incremental Sync` (Có thể đổi Mirror URL)**:
   - Khi khởi động có mạng, `UmaHowa` kiểm tra nhẹ `/v1/manifest.json` từ `uma-howa-data` ở luồng nền. Nếu có `catalog_sha256` mới hơn bản đang cache, tải `catalog.json` mới (`~55 KB` gzip) ghi nguyên tử xuống cache; các ảnh `.webp` chỉ tải khi chưa có trong thư mục cache local (và cho phép cấu hình `Custom Data Hub URL` trong Settings nếu cần đổi sang mirror dự phòng).
