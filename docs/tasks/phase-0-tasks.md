# Tasks — Phase 0: Kho Dữ liệu Tĩnh `uma-howa-data`

- **Plan tham chiếu**: [phase-0-implementation-plan.md](../plans/phase-0-implementation-plan.md)
- **Lưu ý vận hành**: Không rẽ nhánh feature trong Phase 0. Commit tài liệu thiết kế bên `D:\05_Project\uma-howa` trước khi bắt đầu Implement bên `D:\05_Project\uma-howa-data`.

---

## Nhóm 0 — Chuẩn bị & Commit Tài liệu (Repo `uma-howa`)
- [ ] **T0.1** Kiểm tra trạng thái Git và commit toàn bộ bộ tài liệu nền tảng + SDD Phase 0 (`docs/`) vào repo `D:\05_Project\uma-howa`.

## Nhóm 1 — Khởi tạo Khung Dự án `uma-howa-data`
- [ ] **T0.2** Khởi tạo `package.json` (`"type": "module"`, dependency duy nhất `sharp`, scripts `sync`, `build:local`, `audit`, `test`), `.gitignore`, `static/compat.json`, `state/sync-state.json`, và `README.md` tại `D:\05_Project\uma-howa-data`.
- [ ] **T0.3** Cài đặt dependencies (`npm install`) và xác nhận `sharp` hoạt động bình thường trên môi trường Windows.

## Nhóm 2 — Bộ Từ điển Skill Toàn tập (`100% Coverage`)
- [ ] **T0.4** Xây dựng `config/skill-dictionary.json` bao phủ đầy đủ `138` `condition_vars`, `29` `effect_types`, `13` `target_types`, và `31` `value_scales` (tách biệt rạch ròi cho chế độ `Natural`, có `tt12_order_rate`).
- [ ] **T0.5** Viết `scripts/lib/dictionary.mjs` và `scripts/audit.mjs` để tự động kiểm toán độ phủ của từ điển trên bất kỳ bản `catalog.json` nào.

## Nhóm 3 — Bộ Đồng bộ & Biên dịch Dữ liệu (`catalog.json` & `.webp`)
- [ ] **T0.6** Viết `scripts/lib/compiler.mjs` thực hiện gộp 4 file JSON (`characters`, `character-cards`, `evolutions`, `skills`), áp `loc.en`, giữ skill JP `unreleased`, gắn `evolved_from`, trải phẳng `gene_version` (`9xxxxx`) và sinh `manifest.json` kèm SHA-256.
- [ ] **T0.7** Viết `scripts/lib/gametora.mjs` (check hash `umamusume.json`, tải có retry/backoff) và `scripts/lib/icons.mjs` (tải incremental ảnh mới, khôi phục từ cache/Pages live, nén `.png -> .webp` bằng `sharp`).
- [ ] **T0.8** Viết CLI entrypoint `scripts/sync.mjs` hỗ trợ đủ các cờ `--local-dir`, `--skip-icons`, `--force`, `--out-dir` và xuất `dist/v1/{catalog.json, skill-dictionary.json, manifest.json, compat.json, icons/*}`.

## Nhóm 4 — Kiểm thử, CI/CD GitHub Pages & Xuất Baseline
- [ ] **T0.9** Viết `tests/compiler.test.mjs` (`node --test`) kiểm chứng toàn bộ số liệu tổng (`175` chars, `278` cards, `2,293` skills), `100%` độ phủ từ điển, và đúng 6 skill chuẩn kiểm chứng (`Certain Victory`, `Moving Past, and Beyond`, `Festive Miracle`, `Revved Up Red-Hot`, `Keen Eye`, `Crown of Drifting Snow`).
- [ ] **T0.10** Viết `.github/workflows/sync-pages.yml` (cron `0 */12 * * *` + `workflow_dispatch`, `actions/cache`, kiểm tra hash thoát sớm, xuất Job Summary nếu có khóa mới, deploy GitHub Pages).
- [ ] **T0.11** Chạy kiểm chứng toàn diện local (`npm run build:local`, `npm run audit`, `npm test`), sao chép bản `catalog.baseline.json` và `skill-dictionary.baseline.json` sang `D:\05_Project\uma-howa\src-tauri\assets\`, và commit sạch trên `uma-howa-data`.
