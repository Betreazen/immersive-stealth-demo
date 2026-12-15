# М2. Эталонные трассы перемещения — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** зафиксировать нынешнее поведение перемещения (код `bdd3a30`) эталонными трассами в ядре, чтобы перенос в `World` (М16) не мог незаметно его поменять.

**Architecture:** модуль тестов `stealth_core::golden` (только `#[cfg(test)]`). Каждая трасса — сценарий: лента ввода по тактам → модели ядра (`LocomotionModel`, `traversal`, `view_feel`) → простой интегратор тела с полом и миром из коробок (`test_support::BoxWorld`) → строки состояния по тактам. Результат сравнивается с файлом-эталоном с допуском 1e-4. Эталоны пишутся один раз на нынешнем коде.

**Tech Stack:** Rust (только `std`, `glam` и то, что уже есть в крейте; новых зависимостей нет).

**Spec:** `docs/architecture/migration_plan.md` (шаг М2), риск Р-11 реестра, `docs/adr/0007-world-model.md` (такт игрока).

## Global Constraints

- Код правил ядра не меняется. Только новые тестовые файлы и подключение модуля в `lib.rs` под `#[cfg(test)]`.
- Новых зависимостей нет (JSON не нужен: формат эталона — простой текст).
- Числа берутся из **поставляемых** TOML через `test_support::tuning()`.
- Cargo — только через `tools/cargo.sh` (общий замок, вид `cpu`).
- Не трогать `game/levels/harbor_district/**` и `game/tests/harbor_level_tests.gd` (их правит другой агент).
- Ничего не коммитить: по итогу — список файлов и вывод проверок оркестратору.
- Комментарии по-русски, идентификаторы по-английски.
- `cargo clippy --workspace --all-targets -- -D warnings` и `cargo fmt --check` — чистые.

---

### Task 1: каркас трасс

**Files:**
- Create: `rust/crates/stealth_core/src/golden/mod.rs` — интегратор, запись строк, сравнение с эталоном
- Create: `rust/crates/stealth_core/src/golden/traces/` — по файлу-эталону на сценарий (`*.trace`)
- Modify: `rust/crates/stealth_core/src/lib.rs` — `#[cfg(test)] mod golden;`

**Interfaces:**
- Produces:
  - `fn run_trace(name: &str, scenario: &Scenario) -> Vec<TraceRow>`;
  - `fn assert_trace(name: &str, rows: &[TraceRow])` — сравнивает с `traces/<name>.trace`, допуск `1e-4` по каждому числу; если задана переменная среды `UPDATE_GOLDEN=1` — перезаписывает файл и не падает;
  - `struct TraceRow { tick: u32, pos: Vec3, vel: Vec3, state: String }` — `state` — имя режима шага, подката, падения или перемещения (из `Debug`-представления нынешних типов);
  - формат строки файла: `tick x y z vx vy vz state` через пробел, числа — `{:.6}`.

- [ ] **Step 1:** Прочитать `src/locomotion.rs` (`LocomotionInput`, `BodyContext`, `LocomotionModel::step`, `LocomotionStep`), `src/traversal.rs` (`find_mantle`, `plan_blink`, `mantle_point`, `blink_point`, `find_ledge`, `hang_position`), `src/view_feel.rs` (пружина выглядывания), `src/test_support.rs` (`tuning`, `BoxWorld`). Понять, что модель возвращает и что делает с этим Godot (`game/features/player/player.gd`, `ground_state.gd` — только чтение).
- [ ] **Step 2:** Интегратор тела: шаг `dt = 1/60`; позиция += скорость × dt; пол — верх ближайшей коробки `BoxWorld` под телом или `y = 0`; `on_floor`, `feet_height`, `floor_normal` (для наклонных стендов — нормаль из сценария); `can_stand = true`, кроме сценариев низкого потолка. Это упрощённая замена `move_and_slide`: цель — зафиксировать решения модели, а не физику Godot. Отметить это комментарием.
- [ ] **Step 3:** `assert_trace` и `UPDATE_GOLDEN`. Тест самого каркаса: трасса покоя (нулевой ввод 60 тактов) пишется и сверяется.

### Task 2: сценарии передвижения

Каждый сценарий — отдельный `#[test]`, длина 1–3 с:

- [ ] `walk_accel` — ход вперёд с места 2 с.
- [ ] `run_accel`, `slow_walk`, `crouch_walk` — то же для рывка, медленного шага, приседа.
- [ ] `run_to_walk_limit` — рывок 1 с, затем отпустить рывок: плавный сброс предела.
- [ ] `strafe_penalty`, `backpedal_penalty` — бег вбок (90°) и назад (180°) от взгляда.
- [ ] `jump_flat` — прыжок на месте и с хода: высота и время в воздухе.
- [ ] `coyote_and_buffer` — сход с края и прыжок через 3 такта; нажатие прыжка за 3 такта до приземления.
- [ ] `fall_8m`, `fall_12m`, `fall_17m` — падение с коробок: урон и смерть (сигналы шага).
- [ ] `landing_noise_3m` — приземление с 3 м: шум по Р61.
- [ ] `slide_flat`, `slide_slope_20` — подкат с бега на ровном и на склоне 20°.

### Task 3: сценарии перемещений и камеры

- [ ] `mantle_low_1_2`, `mantle_mid_1_6`, `mantle_high_2_0` — подъём на коробки 1,2 / 1,6 / 2,0 м: тип подъёма и траектория по `mantle_point`.
- [ ] `vault_at_run_1_0` — перемахивание коробки 1,0 м на бегу.
- [ ] `low_opening_crouch` — проём 1,3 × 0,9 м: подъём в приседе.
- [ ] `blink_roof_4m`, `blink_rise_7m_hang` — телепорт на крышу 4 м и на 7 м (вис); исходы `plan_blink`.
- [ ] `lean_spring` — выглядывание влево и возврат: крен по тактам.

Для сценариев перемещений строка трассы — точка траектории и стадия (`state`).

### Task 4: эталоны и проверка

- [ ] **Step 1:** `UPDATE_GOLDEN=1 tools/cargo.sh test -p stealth_core golden` — записать эталоны.
- [ ] **Step 2:** `tools/cargo.sh test -p stealth_core golden` дважды подряд — зелёные (повторяемость).
- [ ] **Step 3:** Проверка, что трасса ловит изменение — **без правки файлов TOML** (их параллельно читают другие агенты): отдельный тест `golden_detects_change` берёт `tuning()`, меняет в памяти скорость хода на +0,1 м/с, прогоняет сценарий `walk_accel` и проверяет, что сравнение с эталоном **не проходит** (функция сравнения возвращает список расхождений, а `assert_trace` — обёртка, которая падает по нему). Сообщение расхождения содержит такт, поле, «ожидалось», «получено».
- [ ] **Step 4:** `tools/cargo.sh test --workspace`, `tools/cargo.sh clippy --workspace --all-targets -- -D warnings`, `tools/cargo.sh fmt --all --check` — зелёные.
- [ ] **Step 5:** Записать хеш текущего коммита как «сборка до миграции» в шапку `src/golden/mod.rs` и в отчёт (экспорт игры с него соберём для сравнения «на ощупь» при М15–М16).
- [ ] **Step 6:** Отчёт: файлы, число сценариев и строк эталона, вывод проверок, отличия от плана (например, сценарий, который не удалось воспроизвести без Godot, — с причиной).
