# Plan — Phase 0: Triển khai Kho Dữ liệu Tĩnh `uma-howa-data`

- **Spec tham chiếu**: [phase-0-static-data-hub.md](../specs/phase-0-static-data-hub.md) (`Approved`)
- **Kho lưu trữ mục tiêu**: `D:\05_Project\uma-howa-data`
- **Quy ước Git Phase 0**:
  1. Commit toàn bộ tài liệu kiến trúc & SDD trong `D:\05_Project\uma-howa` **trước khi** bắt đầu triển khai mã nguồn bên `D:\05_Project\uma-howa-data`.
  2. Triển khai trực tiếp trên nhánh chính (`master`) của `uma-howa-data` (không cần rẽ nhánh feature trong Phase 0).

---

## 1. Cấu trúc Thư mục `D:\05_Project\uma-howa-data`

```text
uma-howa-data/
├── .github/
│   └── workflows/
│       └── sync-pages.yml          # Cron 12h + workflow_dispatch -> deploy GitHub Pages
├── config/
│   └── skill-dictionary.json       # Từ điển tĩnh nguồn (138 condVars, 29 effTypes, 13 targetTypes, 31 valueScales)
├── static/
│   └── compat.json                 # Cấu hình tương thích Howa.dll do maintainer quản lý
├── state/
│   └── sync-state.json             # Lưu 4 mã hash lần đồng bộ gần nhất
├── scripts/
│   ├── lib/
│   │   ├── gametora.mjs            # Kiểm tra manifest umamusume.json & tải JSON có retry/backoff
│   │   ├── compiler.mjs            # Gộp 4 bảng -> catalog.json (loc.en, evolutions, gene_version flatten)
│   │   ├── dictionary.mjs          # Quét độ phủ 100% các khóa trong catalog.json đối chiếu skill-dictionary.json
│   │   └── icons.mjs               # Tải incremental PNG -> nén WebP (sharp, concurrency=4)
│   ├── sync.mjs                    # CLI chính (--local-dir, --skip-icons, --force, --out-dir)
│   └── audit.mjs                   # CLI kiểm toán độc lập độ phủ từ điển
├── tests/
│   └── compiler.test.mjs           # Kiểm thử bằng node:test (0 dependency test thừa)
├── .gitignore                      # Bỏ qua dist/, node_modules/, .icon-cache/
├── package.json                    # ESM thuần, chỉ phụ thuộc duy nhất `sharp`
└── README.md                       # Tài liệu endpoints /v1/* & hướng dẫn kích hoạt GitHub Pages
```

---

## 2. Thiết kế Kỹ thuật Từng Thành phần

### 2.1. Dependencies Tối giản (`package.json`)
- **Node.js 22+ ESM (`"type": "module"`)**: Tận dụng sẵn `fetch`, `node:crypto` (`SHA-256`), `node:fs/promises`, `node:test`, `node:assert/strict`.
- **Runtime dependency duy nhất**: `sharp` — dùng để resize & chuyển đổi `.png` $\rightarrow$ `.webp` (`chara`: `128×128`, `q=82`; `skills`: `64×64`, `q=85`). Không cài thêm thư viện HTTP, test runner hay bundler thừa.

### 2.2. Bộ Biên dịch `scripts/lib/compiler.mjs`
Hàm thuần (pure function) `compileCatalog({ characters, characterCards, evolutions, skills, sourceHashes, generatedAt })`:
1. **`characters`**: Map `String(char_id) -> { name: name_en ?? name_ja, color_main: ensureHex(color_main), color_sub: ensureHex(color_sub) }`.
2. **`cards`**: Map `String(card_id) -> { char_id, title: title_en_gl ?? title ?? "", rarity, aptitude, unique_skills: skills_unique ?? [] }`.
3. **`evolutions` map**: Duyệt `evolutions[].evolutions[]` tạo `evoParentByNewId.set(e.new, e.old)`.
4. **`skills` (gồm trải phẳng `gene_version`)**:
   - Hàm nội bộ `normalizeTriggers(rawGroups)` chuẩn hóa mỗi phần tử thành `{ precondition: g.precondition ?? null, condition: g.condition ?? "", base_time: g.base_time ?? 0, effects: (g.effects ?? []).map(...) }` giữ đủ 6 trường (`type`, `value`, `target`, `target_details`, `value_scale`, `additional_activation`).
   - Ánh xạ `rarity`: `1 -> "normal"`, `2 -> "rare"`, `3|4|5 -> "unique"`, `6 -> "evolved"`.
   - Ánh xạ `activation`: `0 -> "guaranteed"`, `1 -> "wit_check"`.
   - Ưu tiên `loc.en.condition_groups` nếu có; gắn `unreleased_en = Array.isArray(s.unreleased) && s.unreleased.includes("en")`.
   - Gắn `evolved_from = evoParentByNewId.get(s.id) ?? null`.
   - Nếu `s.gene_version` tồn tại: phát sinh thêm bản ghi `skills[String(gv.id)]` với `inherited: true`, `parent_skill_id: s.id`, ưu tiên `s.loc?.en?.gene_version?.condition_groups ?? gv.condition_groups`.

### 2.3. Bộ Từ điển `config/skill-dictionary.json` & Kiểm toán `scripts/lib/dictionary.mjs`
- Xây dựng đầy đủ 4 bảng ánh xạ trong `config/skill-dictionary.json`:
  - `condition_vars`: đủ **138** biến (gồm `label`, `kind`: `enum | bool | tt12_order_rate | number | seconds | distance_pct | raw`, kèm `values` cho các biến enum như `distance_type`, `ground_type`, `phase`, `running_style`, `season`, `weather`, `ground_condition`, `motivation`, `slope`, `grade`, `rotation`).
  - `effect_types`: đủ **29** mã hiệu ứng (`1..5` Passive Stats, `6` Field of View, `8` Visibility, `9` Stamina Recovery, `10` Start Delay, `13` Rushed Duration, `14` Stamina Consumption, `21` Current Speed, `22` Target Speed [alt], `27` Target Speed, `28` Lane Move Speed, `29` Rushed Chance, `31` Acceleration, `32` All Stats, `35..50`, `501..503`).
  - `target_types`: đủ **13** mã mục tiêu (`2, 4, 7, 9, 10, 11, 18..24`).
  - `value_scales`: đủ **31** mã hệ số scaling (`2..42`).
- `auditDictionaryCoverage(catalog, dict)` quét toàn bộ `catalog.skills` và trả về danh sách các khóa chưa có trong từ điển (`missingCondVars`, `missingEffTypes`, `missingTargetTypes`, `missingValueScales`).

### 2.4. Cơ chế Cache Ảnh Bền vững Không Làm Phình Git (`scripts/lib/icons.mjs`)
- Không commit file `.webp` vào nhánh `master` của Git (giữ kho Git chỉ chứa text/script cực nhẹ).
- Khi chạy trên GitHub Actions (`sync-pages.yml`):
  1. Khôi phục thư mục `.icon-cache/` bằng `actions/cache@v4` (key `uma-howa-icons-v1`).
  2. Nếu ảnh `card_id` / `icon_id` chưa có trong `.icon-cache/`, thử tải từ chính **GitHub Pages hiện hành của repo** (nếu đã từng deploy trước đó) trước khi gọi GameTora — nhờ đó kể cả khi GitHub Actions xóa cache sau 7 ngày, workflow **vẫn không cào lại ảnh cũ từ GameTora**.
  3. Chỉ những ID thực sự mới phát sinh mới tải `.png` từ GameTora (`concurrency = 4`, retry backoff `3` lần, xử lý `404` mềm), convert bằng `sharp` sang `.webp` và copy vào `dist/v1/icons/{chara,skills}/`.

### 2.5. Quy trình Kiểm thử & Xuất Baseline
- `tests/compiler.test.mjs` chạy trên bộ dữ liệu thực tế `references/GameTora`:
  - Xác nhận đúng số lượng (`175` chars, `278` cards, `2,293` skills).
  - Xác nhận **100% coverage** (`0` khóa thiếu trên cả 4 bảng từ điển).
  - Xác nhận chi tiết từng trường của **6 skill kiểm chứng** (`110031`/`910031`, `100591`, `110061`, `100401111`, `201651`, `100751`/`900751`).
  - Xác nhận tính hợp lệ của `manifest.json` (SHA-256 khớp tệp sinh ra).
- Sau khi test xanh, copy `dist/v1/catalog.json` và `dist/v1/skill-dictionary.json` vào `D:\05_Project\uma-howa\src-tauri\assets\` (`catalog.baseline.json` và `skill-dictionary.baseline.json`).
