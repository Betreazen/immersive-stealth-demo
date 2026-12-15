# М3. Слои физики, мелкие долги, аудит — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** одна таблица слоёв физики вместо голых чисел в GDScript; закрыть расхождения документов и кода, которые не меняют поведение; получить список мёртвого и лишнего кода как вход для следующих шагов (без правок по нему).

**Spec:** `docs/architecture/migration_plan.md` (М3), `docs/adr/0002-interior-contract.md` («Слои физики»), `docs/adr/0005-layers-and-dependencies.md`, `docs/architecture/current_state.md` §5 п. 2 и §6.

## Global Constraints

- Свой git worktree (П24); в конце — коммит(ы) в ветку worktree (не main, без push), последней строкой `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; хуки не обходить.
- Поведение игры не меняется: значения масок остаются прежними, меняются только имена в коде.
- Сцены `.tscn` хранят маски числами — это формат Godot, их не трогать (в редакторе слои видны по именам из `project.godot`).
- Документы других сессий (`docs/levels/**`, `docs/audio/**`, `docs/design/**`, `docs/research/**`, `docs/coordination/**`, `docs/prompts/**`, `docs/open_questions.md`) не править — расхождения в них списком в отчёт.
- Godot — `<tools>/godot-4.7.2/Godot_v4.7.2-stable_win64_console.exe` через `tools/heavy.sh cpu`; cargo — `tools/cargo.sh`.

---

### Task 1: `PhysicsLayers`

**Files:**
- Create: `game/core/physics_layers.gd` — `class_name PhysicsLayers extends RefCounted`, константы битов по `project.godot [layer_names]`: `WORLD = 1`, `PLAYER = 2`, `ACTORS = 4`, `BODIES = 8`, `TRIGGERS = 16` (сверить с файлом), и именованные маски, которые реально используются в коде (например, геометрия для лучей телепорта, тело для проверки места, зрение, слух) — имена и значения взять из нынешних мест использования, не выдумывать новые.
- Create: `game/tests/gut/core/test_physics_layers.gd` — для каждой константы слоя: `ProjectSettings.get_setting("layer_names/3d_physics/layer_N")` совпадает с ожидаемым именем; биты не пересекаются.

- [ ] **Step 1:** `grep` по `game/**/*.gd` (без `addons/`): `collision_layer`, `collision_mask`, `set_collision_*`, `*_mask` с числами, `WORLD_LAYER_MASK`. Составить таблицу «место → число → смысл».
- [ ] **Step 2:** Написать `physics_layers.gd` и тест; тест зелёный.
- [ ] **Step 3:** Заменить числа в GDScript на константы: генератор гавани (`game/levels/harbor_district/tools/build_harbor_district.gd`, ≈ стр. 653-654), тесты (`run_tests.gd`, `harbor_level_tests.gd` — `WORLD_LAYER_MASK` → `PhysicsLayers.WORLD`), прочие скрипты из таблицы.
- [ ] **Step 4:** Убедиться, что сгенерированная сцена гавани не меняется: значения те же. Генератор **не перезапускать** (это переписало бы `harbor_district.tscn` с новыми id узлов) — достаточно сравнить значения констант с прежними числами в таблице.

### Task 2: расхождения документов и кода

- [ ] **Step 1:** Прочитать `docs/architecture/current_state.md` §6 (17 строк). Для каждой решить: (а) правится в коде или файле этой сессии без изменения поведения — правь; (б) документ другой сессии — в отчёт; (в) требует изменения поведения или большого шага — в отчёт со ссылкой на шаг миграции.
- [ ] **Step 2:** Минимум: комментарий о высоте приседа в `game/tests/run_tests.gd:16` (1,1 → по `player.toml`); `README.md` (числа тестов — по факту, структура папок); `docs/architecture.md` — схема слоёв: добавить инструменты и генераторы (ссылкой на `docs/adr/0005-layers-and-dependencies.md`), раздел «новый уровень» — ссылкой на ADR-0001…0003.
- [ ] **Step 3:** Отметить в `docs/architecture/current_state.md` §6 закрытые строки пометкой «закрыто в М3».

### Task 3: аудит (только отчёт)

- [ ] **Step 1:** Скилл `ponytail-audit` по всему репозиторию (Rust и GDScript), затем агент `refactor-cleaner` в режиме «только анализ, без правок» — мёртвый код, неиспользуемые функции и ресурсы (например, `kit_original` уже используется вариантом F — проверить), дубли.
- [ ] **Step 2:** Записать результат в `docs/architecture/audit_m3.md`: таблица «что → где (файл:строка) → что сделать → в каком шаге миграции (М7…М19) или „удалить сразу“». Ничего не удалять в этом шаге.

### Task 4: проверки и коммит

- [ ] **Step 1:** Подготовить worktree: `bash tools/build_extension.sh`, импорт Godot.
- [ ] **Step 2:** `bash tools/check.sh` (полный) — зелёный: тесты игры, гавани (все варианты), GUT.
- [ ] **Step 3:** Коммиты: `refactor: слои физики — одна таблица PhysicsLayers (М3)` и `docs: расхождения документов и кода, аудит лишнего (М3)`.
- [ ] **Step 4:** Отчёт: ветка, хеши, таблица масок, закрытые и переданные расхождения, краткая выжимка аудита, вывод проверок.
