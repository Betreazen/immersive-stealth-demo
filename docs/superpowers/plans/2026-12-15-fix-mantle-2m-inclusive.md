# Исправление: подъём на уступ ровно 2,0 м — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** край на высоте ровно `mantle.max_height` (2,0 м) берётся с земли по нажатию, без прыжка. Верхняя граница диапазона подъёма включительная (Р40, Р53), решение оркестратора 15.12.

**Architecture:** две правки в `traversal::find_mantle` (`rust/crates/stealth_core/src/traversal.rs:635-668`):
1. Луч поиска верха начинается выше предела на `ledge.surface_skin`: `search_height = (max_height − min_height) + ledge.surface_skin`. Сейчас он стартует ровно на высоте верха ящика 2,0 м и поверхность, на которой начинается, не видит (`find_ledge`, стр. 264-283).
2. Проверка `rise` терпит ошибку округления: `rise ≤ max_height + mantle.height_tolerance`. Новое поле `height_tolerance` в `abilities.toml [mantle]` — запас из данных, не числом в коде. Стартовое значение — 0.005 м: этого хватает на округление, а край 2,01 м по-прежнему не берётся.

**Tech Stack:** Rust (`stealth_core`), TOML.

**Spec:** решение оркестратора (уступ 2,0 — ошибка), Р40, Р53 в `docs/design/mechanics_decisions.md`; находка М2 в `rust/crates/stealth_core/src/golden/scenarios.rs` (комментарий у `mantle_high_2_0`).

## Global Constraints

- Числа — только в TOML, значений по умолчанию в коде нет; новое поле обязательно и проверяется в `AbilityTuning::validate` (`config.rs`): `0 ≤ height_tolerance < ledge.surface_skin`.
- `config.rs` и `abilities.toml` правятся одним заходом: их параллельно читают проверки других агентов.
- Cargo — только через `tools/cargo.sh`; Godot — `<tools>/godot-4.7.2/Godot_v4.7.2-stable_win64_console.exe` через `tools/heavy.sh cpu`.
- Не трогать `game/levels/harbor_district/**`, `game/tests/harbor_level_tests.gd` и файлы шага М0 (`tools/check*.sh`, `game/tests/support/`, `game/tests/run_tests.gd`, `game/addons/`).
- Ничего не коммитить.

---

### Task 1: тест до правки

- [ ] **Step 1:** В `traversal.rs` (модуль тестов) добавить `mantle_from_ground_onto_exactly_max_height`: `BoxWorld` с ящиком высотой ровно `mantle.max_height` из поставляемых настроек, ступни на земле вплотную к ящику, `MantleTrigger` нажатия, без скорости падения → `find_mantle` возвращает план с `MantleKind::High`.
- [ ] **Step 2:** И `no_mantle_just_above_max_height`: ящик `max_height + 0.01` → `None`.
- [ ] **Step 3:** `tools/cargo.sh test -p stealth_core mantle_from_ground_onto_exactly_max_height` — должен **упасть** (подтверждение ошибки).

### Task 2: правка

- [ ] **Step 1:** `config.rs`: поле `height_tolerance: f32` в `MantleTuning` с doc-комментарием; проверка в `validate`.
- [ ] **Step 2:** `abilities.toml [mantle]`: `height_tolerance = 0.005  # допуск округления на верхней границе подъёма; край выше max_height на большее — не берётся`.
- [ ] **Step 3:** `find_mantle`: `search_height = (mantle.max_height - mantle.min_height) + rules.ledge.surface_skin`; проверка диапазона — `rise >= mantle.min_height && rise <= mantle.max_height + mantle.height_tolerance`. Убедиться, что `MantleKind::of` на `rise` чуть больше `max_height` даёт `High`.
- [ ] **Step 4:** Проверить остальные вызовы `find_ledge` и `search_height` (вис, телепорт, перемахивание): правка не должна менять их поведение, кроме края ровно на пределе. Если меняет — остановиться и описать в отчёте.
- [ ] **Step 5:** Тесты Task 1 — зелёные; `tools/cargo.sh test --workspace` — все зелёные.

### Task 3: эталоны

- [ ] **Step 1:** `tools/cargo.sh test -p stealth_core golden` — посмотреть, какие трассы упали. Ожидается: `mantle_high_2_0` (подъём теперь сразу, без прыжка); `mantle_press_2_01` — без изменений (края выше 2,0 + допуск нет). Если упали другие — разобраться, почему, и описать.
- [ ] **Step 2:** `UPDATE_GOLDEN=1 tools/cargo.sh test -p stealth_core golden`, затем `git diff --stat rust/crates/stealth_core/src/golden/traces/` — изменились только ожидаемые файлы.
- [ ] **Step 3:** Обновить комментарий у `mantle_high_2_0` в `scenarios.rs`: ошибка исправлена, край 2,0 берётся с земли.
- [ ] **Step 4:** Добавить в список полей шапки `golden/mod.rs` ничего не нужно; проверить `golden` дважды — зелёный.

### Task 4: проверки и отчёт

- [ ] **Step 1:** `tools/cargo.sh clippy --workspace --all-targets -- -D warnings`, `tools/cargo.sh fmt --all --check`.
- [ ] **Step 2:** `tools/build_extension.sh`, затем Godot: `--import`, `-s res://tests/run_tests.gd` (25/25), `-s res://tests/harbor_level_tests.gd` (все варианты). Маршруты гавани с подъёмами не должны сломаться.
- [ ] **Step 3:** Отчёт: diff кода (кратко), новое поле, какие эталоны изменились и как (такт начала подъёма до и после), вывод всех проверок.
