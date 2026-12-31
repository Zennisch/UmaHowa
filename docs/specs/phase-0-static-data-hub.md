# Spec — Phase 0: Kho Dữ liệu Tĩnh `uma-howa-data` & Bộ Từ điển Skill

- **Trạng thái**: `Approved`
- **Kho lưu trữ mục tiêu (Data Hub)**: `D:\05_Project\uma-howa-data`
- **Tài liệu tham chiếu**: [04-static-data-hub-and-asset-pipeline.md](../04-static-data-hub-and-asset-pipeline.md)

---

## 1. Mục tiêu & Phạm vi

Xây dựng hoàn chỉnh kho dữ liệu tĩnh vệ tinh **`uma-howa-data`** triển khai trên **GitHub Pages (`/v1/*`)**, đóng vai trò cầu nối dữ liệu gọn nhẹ, minh bạch và tự động cập nhật cho ứng dụng desktop `UmaHowa v2`.

### Trong phạm vi (In-Scope)
1. **Bộ công cụ đồng bộ & biên dịch dữ liệu (`Node.js 22+ ESM` + `sharp`)**:
   - Đọc manifest `umamusume.json` từ GameTora, đối chiếu đúng 4 mã hash (`characters`, `character-cards`, `evolutions`, `skills`).
   - Hỗ trợ **2 chế độ chạy**:
     - `Online Sync Mode` (mặc định trên GitHub Actions): Chỉ tải tệp JSON khi hash đổi và chỉ tải bổ sung các tệp ảnh `.png` mới chưa có trong kho Pages rồi nén sang `.webp`.
     - `Local Fixture Mode` (`--local-dir`): Chạy biên dịch & kiểm thử hoàn toàn offline từ thư mục JSON mẫu (VD: `references/GameTora`) mà không cần gọi mạng.
2. **Biên dịch đầu ra chuẩn hóa tại `dist/v1/`**:
   - `catalog.json`: Gộp 4 bảng dữ liệu, áp override `loc.en` cho Global Steam, giữ toàn bộ skill `unreleased` của JP, gắn `evolved_from` trực tiếp vào skill Evo, và trải phẳng toàn bộ `gene_version` (`9xxxxx`) thành bản ghi độc lập.
   - `skill-dictionary.json`: Bảng từ điển tĩnh dịch 100% các khóa điều kiện (`condition`/`precondition`), hiệu ứng (`effects.type`), mục tiêu (`target`), và hệ số đặc biệt (`value_scale`) sang tiếng Anh tự nhiên cho chế độ `Natural` của `Skill Hover Tooltip`.
   - `manifest.json`: Khai báo `catalog_sha256`, `dictionary_sha256`, `source_hashes`, danh sách ID ảnh hiện có và thời điểm sinh dữ liệu.
   - `compat.json`: Tệp cấu hình tĩnh do maintainer quản lý thủ công trong repo để phát thông báo tương thích / khuyến nghị nâng cấp `Howa.dll`.
   - `icons/chara/{card_id}.webp` & `icons/skills/{icon_id}.webp`: Kho ảnh `.webp` chuẩn, minh bạch (không obfuscate binary).
3. **Bộ kiểm toán độ phủ tự động (`Dictionary Coverage Audit`)** & **Unit Tests**.
4. **GitHub Actions Workflow** tự động chạy mỗi 12 giờ (`0 */12 * * *`) + chạy thủ công (`workflow_dispatch`) và xuất lên GitHub Pages.

### Ngoài phạm vi (Non-Goals)
- Không chứa mã nguồn Rust/React của ứng dụng `UmaHowa`.
- Không obfuscate / XOR mã hóa ảnh nhị phân trên GitHub Pages.
- Không đánh giá điều kiện kích hoạt skill runtime trên replay.

---

## 2. Baseline Kiểm toán Thực tế từ Dữ liệu GameTora

Kết quả quét trực tiếp trên bộ dữ liệu mẫu [references/GameTora](file:///d:/05_Project/Project_Howa_Research/references/GameTora) (`skills.79164a62.json`, `characters.36e2ee15.json`, `character-cards.25530cd9.json`, `evolutions.7d35ecf5.json`) xác định các hằng số thiết kế sau:

| Hạng mục | Số lượng thực tế | Ghi chú kỹ thuật |
|---|---|---|
| Tổng số `skills` gốc | **1,993** | Trong đó có **818** skill có nhánh override `loc.en`. |
| Tổng số `gene_version` (`9xxxxx`) | **300** | Sau khi trải phẳng: tổng cộng **2,293** bản ghi skill trong `catalog.json`. |
| Số `characters` / `character-cards` | **175** / **278** | Cung cấp `color_main` / `color_sub`, `title_en_gl` và `aptitude`. |
| Số bản ghi `evolutions` | **287** | Dùng để ánh xạ ngược `new_skill_id -> old_skill_id` (`evolved_from`). |
| Số `iconid` skill duy nhất | **128** | Chỉ cần 128 tệp `.webp` dùng chung cho cả 2,293 skill. |
| Số `condition_groups` tối đa (`maxTriggers`) | **3** | Khớp hoàn toàn với thiết kế 1-Trigger và Multi-Trigger (tối đa 3 nhóm). |
| Các giá trị `rarity` | `[1, 2, 3, 4, 5, 6]` | `1`=`normal`, `2`=`rare`, `3/4/5`=`unique`, `6`=`evolved`. |
| Các giá trị `activation` | `[0, 1]` | `0`=`guaranteed`, `1`=`wit_check`. |
| Các trường trong `effects[]` | 6 khóa | `type`, `value`, `target`, `target_details`, `value_scale`, `additional_activation`. |
| Số biến điều kiện duy nhất (`condVars`) | **138** | Bao phủ toàn bộ lịch sử skill Global + JP tính đến hiện tại. |
| Số mã `effects.type` / `target` / `value_scale` | **29** / **13** / **31** | Đều là tập hữu hạn nhỏ, có thể ánh xạ 100% trong `skill-dictionary.json`. |

---

## 3. Đặc tả Định dạng Đầu ra (`dist/v1/`)

### 3.1. `dist/v1/catalog.json`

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
    "1004": {
      "name": "Maruzensky",
      "color_main": "#EA504A",
      "color_sub": "#FFCD00"
    }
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
    "110031": {
      "icon_id": 20013,
      "name": "Certain Victory",
      "desc": "If you're chasing after another girl in the front during the Final Corner or beyond, your speed on the Final Straight will increase",
      "rarity": "unique",
      "inherited": false,
      "unreleased_en": false,
      "evolved_from": null,
      "parent_skill_id": null,
      "activation": "guaranteed",
      "cost": null,
      "triggers": [
        {
          "precondition": "is_finalcorner==1&is_overtake==1&order<=5&order_rate<=50&overtake_target_no_order_up_time>=2",
          "condition": "is_finalcorner==1&corner==0",
          "base_time": 50000,
          "effects": [
            {
              "type": 27,
              "value": 4500,
              "target": null,
              "target_details": null,
              "value_scale": null,
              "additional_activation": null
            }
          ]
        }
      ]
    }
  }
}
```

#### Quy tắc Biên dịch Dữ liệu Chi tiết
1. **Tên hiển thị (`name`)**: Ưu tiên `loc.en.name_en` $\rightarrow$ `name_en` $\rightarrow$ `enname` $\rightarrow$ `jpname`.
2. **Mô tả (`desc`)**: Ưu tiên `endesc` (mô tả chi tiết dễ hiểu) $\rightarrow$ `desc_en` $\rightarrow$ `jpdesc`.
3. **Override Global EN (`loc.en`)**:
   - Nếu `loc.en.condition_groups` tồn tại: sử dụng `loc.en.condition_groups` làm `triggers` chính thức (khớp với bản Global Steam hiện hành).
   - Nếu `unreleased` chứa `"en"`: đặt `unreleased_en: true` và dùng `condition_groups` gốc của JP.
4. **Trải phẳng `gene_version` (`9xxxxx`)**:
   - Khi một skill có trường `gene_version`: sinh thêm một bản ghi độc lập `skills[String(gene_version.id)]` với `inherited: true`, `parent_skill_id: parent.id`, `rarity: "normal"`, `activation: gene_version.activation === 0 ? "guaranteed" : "wit_check"`, `cost: gene_version.cost ?? null`.
   - Tên bản kế thừa: dùng `gene_version.name_en ?? parent.name` (UI có thể gắn tag `INHERITED` dựa trên `inherited: true`).
   - Override `loc.en.gene_version.condition_groups` (nếu có) được ưu tiên giống skill gốc.
5. **Ánh xạ `evolutions` $\rightarrow$ `evolved_from`**:
   - Duyệt toàn bộ `evolutions[].evolutions[]`, xây dựng map `new_id -> old_id`. Khi biên dịch skill có `id` nằm trong map (hoặc `rarity == 6`), gắn `evolved_from = old_id`.
6. **Chuẩn hóa mã màu nhân vật**:
   - Đảm bảo `color_main` và `color_sub` luôn có tiền tố `#` hợp lệ (VD: `"EA504A"` $\rightarrow$ `"#EA504A"`).

---

### 3.2. `dist/v1/skill-dictionary.json`

Đóng gói toàn bộ bảng ánh xạ tĩnh để phía Rust (`UmaHowa`) đọc và dịch chuỗi điều kiện sang chế độ **`Natural`** mà không phải hardcode dài dòng trong code ứng dụng:

```json
{
  "schema_version": 1,
  "condition_vars": {
    "distance_type": { "label": "Distance", "kind": "enum", "values": { "1": "Sprint", "2": "Mile", "3": "Medium", "4": "Long" } },
    "ground_type": { "label": "Surface", "kind": "enum", "values": { "1": "Turf", "2": "Dirt" } },
    "order_rate": { "label": "Rank", "kind": "tt12_order_rate" },
    "phase": { "label": "Phase", "kind": "enum", "values": { "0": "Early-Race", "1": "Mid-Race", "2": "Late-Race", "3": "Last Spurt" } }
  },
  "effect_types": {
    "9":  { "label": "Stamina Recovery", "unit": "percent_hp", "scale": 10000, "kind": "heal" },
    "21": { "label": "Current Speed",    "unit": "m_per_s",    "scale": 10000, "kind": "speed" },
    "27": { "label": "Target Speed",     "unit": "m_per_s",    "scale": 10000, "kind": "speed" },
    "31": { "label": "Acceleration",     "unit": "m_per_s2",   "scale": 10000, "kind": "accel" }
  },
  "target_types": {
    "4":  "All Enemies",
    "9":  "All Enemies Ahead",
    "10": "All Enemies Behind"
  },
  "value_scales": {
    "42": "Special Scaling"
  }
}
```

- **Quy tắc Kiểm toán Độ phủ (`Coverage Audit`)**:
  - Mỗi lần build, công cụ đối chiếu 100% các khóa xuất hiện trong `catalog.json` với `skill-dictionary.json`.
  - Ở **Phase 0 (Baseline hiện tại)**: Bắt buộc đạt **100% coverage** (`0` khóa chưa map trên cả 138 `condVars`, 29 `effTypes`, 13 `targetTypes`, 31 `valueScales`).
  - Ở **GitHub Actions định kỳ về sau**: Nếu một bản update JP trong tương lai thêm biến thứ `139`, workflow ghi cảnh báo rõ ràng vào *GitHub Actions Job Summary* (và không làm hỏng quá trình xuất `catalog.json` để người dùng vẫn nhận được tên/ảnh Uma mới ngay lập tức).

---

### 3.3. `dist/v1/manifest.json` & `dist/v1/compat.json`

- **`manifest.json`** (sinh tự động):
  ```json
  {
    "schema_version": 1,
    "generated_at": "2026-12-31T12:00:00Z",
    "source_hashes": { "characters": "...", "character_cards": "...", "evolutions": "...", "skills": "..." },
    "files": {
      "catalog": { "path": "v1/catalog.json", "sha256": "...", "bytes": 480000 },
      "dictionary": { "path": "v1/skill-dictionary.json", "sha256": "...", "bytes": 18000 }
    },
    "icons": {
      "chara": [100101, 100102],
      "skills": [20011, 20013]
    }
  }
  ```
- **`compat.json`** (lưu trong `static/compat.json` của repo và copy nguyên sang `dist/v1/compat.json`):
  ```json
  {
    "schema_version": 1,
    "updated_at": "2026-12-31T12:00:00Z",
    "howa": {
      "latest_version": "0.1.0",
      "min_supported_version": "0.1.0",
      "status": "ok",
      "advisory_message": null,
      "release_url": "https://github.com/Zennisch/Howa/releases/latest"
    }
  }
  ```

---

## 4. Kiến trúc Quy trình Đồng bộ Ảnh & GitHub Actions

### 4.1. Quy tắc Tải Ảnh Incremental (Lịch sự & An toàn)
- Nguồn ảnh khi thiếu trong kho hiện có:
  - Chara Thumbnail: `https://gametora.com/images/umamusume/characters/chara_stand_{char_id}_{card_id}.png` $\rightarrow$ nén WebP `128×128` (`quality: 82`) lưu tại `icons/chara/{card_id}.webp`.
  - Skill Icon: `https://media.gametora.com/umamusume/skills/icon/{icon_id}.png` $\rightarrow$ nén WebP `64×64` (`quality: 85`) lưu tại `icons/skills/{icon_id}.webp`.
- **Rate-limit lịch sự**: Tối đa `4` kết nối đồng thời, có độ trễ nhẹ giữa các batch, retry exponential backoff tối đa `3` lần cho lỗi `429/5xx`, nếu một ảnh `404` (VD: nhân vật JP chưa có sprite trên CDN) thì log warning và tiếp tục chứ không làm fail toàn bộ pipeline.
- **Lưu trữ bền vững ảnh giữa các lần chạy**: Workflow kéo bản cache ảnh đã deploy trước đó (từ nhánh `data-cache` hoặc tải từ chính GitHub Pages live / GitHub Actions Cache) để chỉ tải đúng các ID ảnh **chưa từng tồn tại**.

### 4.2. Workflow `.github/workflows/sync-pages.yml`
- **Triggers**:
  - `schedule`: `cron: "0 */12 * * *"` (mỗi 12 tiếng).
  - `workflow_dispatch`: tham số `force_rebuild` (`boolean`, mặc định `false`) và `skip_icons` (`boolean`, mặc định `false`).
- **Permissions**: `contents: write` (lưu `state/sync-state.json` & cache ảnh nếu cần), `pages: write`, `id-token: write`.
- **Luồng thực thi**:
  1. Kiểm tra `umamusume.json` (`12 KB`) đối chiếu 4 hash với `state/sync-state.json`. Nếu không đổi và `!force_rebuild` $\rightarrow$ thoát sớm (`0` commit, `0` deploy).
  2. Tải JSON thay đổi + tải ảnh mới thiếu + nén `.webp`.
  3. Chạy `npm run build-catalog` + `npm test` (xác nhận schema, số lượng bản ghi tối thiểu, và kiểm toán từ điển).
  4. Lưu lại `state/sync-state.json` (chỉ commit khi có thay đổi thực) và deploy thư mục `dist/` lên GitHub Pages qua `actions/upload-pages-artifact@v3` + `actions/deploy-pages@v4`.

---

## 5. Tiêu chí Nghiệm thu (Acceptance Criteria — Exit Gate 0)

1. Chạy lệnh build ở chế độ **offline** (`--local-dir d:/05_Project/Project_Howa_Research/references/GameTora --skip-icons`) sinh thành công `dist/v1/catalog.json`, `dist/v1/skill-dictionary.json`, `dist/v1/manifest.json`, và `dist/v1/compat.json` với `0` lỗi.
2. Kiểm toán tự động xác nhận:
   - `catalog.json` chứa đủ `175` characters, `278` cards, `2,293` flattened skills (`1,993` gốc + `300` `gene_version`).
   - `skill-dictionary.json` đạt **100% độ phủ** trên toàn bộ `138` condition variables, `29` effect types, `13` target types, và `31` value scales hiện hành.
3. Unit test xác minh chính xác dữ liệu biên dịch của **6 skill chuẩn kiểm chứng**:
   - `110031` & `910031` (`Certain Victory` — kiểm tra áp `loc.en` + trải phẳng `gene_version` + `precondition`).
   - `100591` (`Moving Past, and Beyond` — kiểm tra 2 nhánh `@`).
   - `110061` (`Festive Miracle` — kiểm tra 3 `effects` cùng lúc).
   - `100401111` (`Revved Up Red-Hot` — kiểm tra `rarity: "evolved"` và `evolved_from: 201051`).
   - `201651` (`Keen Eye` — kiểm tra debuff `target` và `cost: 160`).
   - `100751` & `900751` (`Crown of Drifting Snow` — kiểm tra `unreleased_en: true`, 3 `triggers`, `value_scale: 42` trên bản gốc và `null` trên bản kế thừa).
4. Sao chép bản `catalog.json` + `skill-dictionary.json` sạch sang `D:\05_Project\uma-howa\src-tauri\assets\` làm baseline offline cho Phase 1.
