# М8. Данные уровня в ядре — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (или subagent-driven-development). Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** ядро читает и проверяет папку уровня `game/data/levels/<id>/` по ADR-0001 (М8а), а gdext отдаёт проверенные данные Godot (М8б). После М8а сессия уровня пишет TOML новой раскладки и проверяет его загрузчиком (её блок А).

**Architecture:** модуль `stealth_core::level` — serde-типы схемы (`deny_unknown_fields`, все поля обязательны, кроме явных `Option`), загрузчик папки, проверка ссылок и геометрии и правил игрока по `GameTuning`, запросы `room_at` / `surface_at` / `zone_at` линейным проходом. Ошибки собираются одним списком с путём до поля, как у настроек (`crate::config::{Validator, Scope}` → `ConfigError::Invalid`). gdext-класс `LevelData` — загрузка, список ошибок, перевод всего дерева в `Dictionary` одной общей функцией.

**Tech Stack:** Rust (serde, toml, glam — уже в крейте; новых зависимостей нет), gdext 0.5.5.

**Spec:** `docs/adr/0001-level-data-format.md` (главный документ — читать целиком), `docs/adr/0002-interior-contract.md`, `docs/adr/0003-level-build-and-navigation.md`, решение Р67 (вода, выходы), сверка уровня `docs/levels/harbor_adr_check.md` (все Н1–Н10 и У-1–У-6 уже внесены в ADR-0001).

## Global Constraints

- Свой git worktree (П24): первым шагом `git lfs checkout`; `tools/local.env` из основного дерева.
- Числа только в TOML; значений по умолчанию в коде нет; неизвестное поле — ошибка; ошибки — одним списком с путём (`buildings/mansion.toml: entrances[3] "mansion.v13": ...`).
- Версий схемы в файлах нет (ADR-0001, «Общие правила»).
- Координаты мировые, этажи «1 — земля», id — `snake_case`, у сущностей здания — `<building>.<local>`.
- Не трогать `data/config.rs` и остальной код ядра, кроме `lib.rs` (одна строка `pub mod level;`) — параллельно шаг М9 переносит `config.rs`. `Validator`/`Scope` брать по пути `crate::config::…` (М9 сохранит этот путь реэкспортом).
- Каждый тип и поле — doc-комментарий по-русски: это и есть документация схемы для сессии уровня.
- TDD: тест на правило проверки — до правила.
- Cargo — `bash tools/cargo.sh`. Коммиты в ветку worktree, хук не обходить, последняя строка — `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 1: схема (М8а)

**Files:**
- Create: `rust/crates/stealth_core/src/level/mod.rs`, `schema.rs` (типы), `load.rs` (чтение папки), `validate.rs` (проверки), `query.rs` (запросы).
- Modify: `rust/crates/stealth_core/src/lib.rs` — `pub mod level;`.

Типы — строго по ADR-0001 §«Что в каком файле» и примеру `buildings/<id>.toml`:

- `LevelFile` (`level.toml`): `id`, `name_key`, `bounds` (min/max XZ), `ground`, `seed`, `start` (позиция, взгляд), `extraction` (область), `ambient` (`moon_direction`, `moon_strength`, `indoor_strength`).
- `OutdoorFile`: `zones` (`id`, `rect`, `elevation`, `surface`, `kind: street|yard|roof|wall`), `blocks`, `water` (`rect`, `surface_y`, `depth`, `exits: Vec<[f32;3]>`), `ladders`.
- `BuildingFile`: `id`, `enterable`, `footprint`, `ground`, `interior: Option<String>` (есть ⇔ `enterable`), `shell` (`style`, `material`, `wall_thickness`), `roof` (`kind: flat|pitched`, `height`, `surface`), `levels` (`index`, `elevation`, `height`), `entrances` (`id`, `kind: door|opening|window|balcony|hatch|roof|crawl|ladder`, `level`, `side: north|south|east|west|top|bottom`, `base: [f32;3]`, `size: [f32;2]`, `leads_to`, `door: Option`, `depth: Option` — обязателен у `balcony`), `doors` (`id`, `base`, `size`, `facing`, `key: Option`), `rooms` (`id`, `level`, `floor_y`, `rect`, `surface`), `voids` (`id`, `rect`, `from_level`, `to_level`), `stairs` (`id`, `kind: open|service`, `from_level`, `to_level`, `bottom`, `top`), `ladders` (`id`, `kind: step|hatch|fire_escape`, `bottom`, `top`, `facing`, `surface`, `landings: Vec<String>`), `blocks` (`id`, `min`, `max`, `surface`, `walkable_top`), `water`.
- `LightsFile`: `lights` (`id`, `preset`, `position`, `in_zone` или `in_room` — ровно одно).
- `PlacementFile`: `guards` (`id`, `archetype`, `zone|room`, `kind: post|patrol`, `points` (`position`, `wait`, `facing`), `carries_key: Option`, `conversations: Vec`, `refuge: Option`, `on_alarm: Option {goto, face}`), `bells` (`id`, `position`, `runner_zones`, `reinforcements` (`spawn`, `count`, `task: guard_point|search`)), `search_points` (`id`, `zone|room`, `position`, `roof_access`), `conversations` (`id`, `speakers`, `meet_point`, `hear_radius`), `checkpoints` (`id`, `areas`, `once`), `pickups` (`id`, `kind: elixir|throwable|note|key`, `position`, `note_key: Option`, `for_guard: Option`), `keys` (`id`, `holder: guard|place`, `opens: Vec`), `safes`, `refuges`, `hazards` (`id`, `trigger`, `stages`, `impact_area`), `masking_sources`, `hide_spots` (`kind: boat|niche`, `area`).
- `RoutesFile`: `routes` (`id`, `steps` (`kind: walk|mantle|hang|blink|jump|drop|crawl|ladder`, `to: [f32;3]`)), `sightlines` (`from`, `to`, `visible: bool`).
- `MissionFile` (`mission.toml`) — пока только каркас из ADR-0015 (`id`, `title`, `objectives` (`id`, `kind: eliminate|collect|reach`, …), `triggers` — `Vec<toml::Value>` с пометкой «схема — М17»), чтобы файл уже можно было класть.
- `MetricsFile` (`metrics.toml`) — коридоры: `Vec` записей (`metric`, `min`, `max`) и параметры (`isovist_step`, `isovist_range`, `isovist_fov_deg`, `probe_points`).

Все перечисления — `enum` с `#[serde(rename_all = "snake_case")]`. Поверхность — общий `Surface { Stone, Wood, Metal, Slate, Water, Carpet }` в `level` (позже переедет в `perception`, М15).

- [ ] **Step 1:** Тест: минимальная папка-фикстура `rust/crates/stealth_core/tests/fixtures/levels/minimal/` (уровень, улица, одно здание с двумя этажами, дверь с ключом, комната с `floor_y`, пустота, лестница, один охранник-пост, путь, линия взгляда) грузится без ошибок. Фикстуры — в `tests/fixtures/` (путь от `CARGO_MANIFEST_DIR`).
- [ ] **Step 2:** Типы и `load_dir(dir) -> Result<RawLevel, ConfigError>` (чтение файлов, `buildings/*.toml` в порядке имён); `Read`/`Parse` ошибки с именем файла. Тест зелёный.
- [ ] **Step 3:** Тест на неизвестное поле и отсутствующее обязательное → ошибки с путём файла и поля.

### Task 2: проверки (М8а)

`LevelData::load(dir: &Path, tuning: &GameTuning) -> Result<LevelData, ConfigError>`. По каждому правилу — сначала тест с плохой фикстурой (можно строить данные в коде теста из минимальной и портить одно поле), затем правило:

- [ ] ссылки: уникальность id в своём виде; id сущности здания начинается с `<building>.`; `entrance.door` → дверь своего здания; `entrance.leads_to` → комната своего здания; `door.key` → `[[keys]]`; `key.holder` → охранник или место; `guard.carries_key` → ключ; `refuge` → комната и вход; `conversation.speakers` → охранники; `bell.runner_zones` → зоны; этаж в `rooms`/`entrances`/`stairs`/`voids`/`guards` есть у здания; `ladder.landings` → окна-входы; `on_alarm.goto` — точка в границах; не больше 31 ключа на уровень (ADR-0003, слои навигации);
- [ ] геометрия: `min < max`; этажи по возрастанию без наложений; `floor_y` внутри своего этажа; вход лежит на своей грани пятна (допуск — `ledge.surface_skin` из настроек) и внутри этажа по высоте; комнаты и пустоты внутри пятна; точки и позиции внутри `bounds`; у `balcony` есть `depth`; `interior` есть ровно у `enterable`;
- [ ] правила игрока из `GameTuning` (числа берутся из настроек): проём `crawl` и окно-лаз не меньше минимального проёма тела (Р52, как в `traversal`/`body_fits` — найти, как ядро считает минимум, и вызвать то же); у окна-входа `shell.wall_thickness` ≥ глубины ниши из `player.toml`; подоконник выше пола комнаты `leads_to` в коридоре из настроек. Если в `player.toml` нет нужного числа (глубина ниши, коридор подоконника) — **не вводить его в коде**: остановиться и записать в отчёт, какие поля нужны в TOML (их добавит механика через оркестратора), а проверку пометить `// TODO(М8): ждёт поля …` с тестом `#[ignore]` и причиной.
- [ ] вода: у каждой воды хотя бы один выход, выходы на кромке (Р67).

### Task 3: запросы (М8а)

- [ ] `room_at(point) -> Option<RoomRef { building, level, room }>` — комната с наибольшим `floor_y` не выше точки, прямоугольник содержит XZ, точка не в пустоте; `surface_at(point) -> Surface` — комната, иначе блок под точкой, иначе зона; `zone_at(point)`. Линейный проход. Тесты: галерея над залом (два `floor_y`), пустота-атриум, блок-навес на улице.
- [ ] Коммит М8а: `feat(core): схема и проверка данных уровня (М8а, ADR-0001)`.

### Task 4: gdext `LevelData` (М8б)

**Files:** Create `rust/crates/stealth_godot/src/level.rs`; Modify `stealth_godot/src/lib.rs` (регистрация модуля). Не трогать `stealth_godot/src/config.rs` (его меняет М9).

- [ ] `#[derive(GodotClass)] #[class(base=RefCounted, no_init)] LevelData`: `#[func] fn load(dir: GString, config: Gd<GameConfig>) -> Gd<LevelData>` (статический, путь `res://` переводится через `ProjectSettings.globalize_path`), `#[func] fn ok() -> bool`, `#[func] fn errors() -> PackedStringArray`, `#[func] fn to_dictionary() -> Dictionary`, `#[func] fn room_at(p: Vector3) -> Dictionary` (пустой, если нет), `#[func] fn surface_at(p: Vector3) -> StringName`.
- [ ] `to_dictionary` — одна общая функция: `serde` → `toml::Value` → `Variant` (таблица → `Dictionary`, массив → `Array`, числа, строки, bool); без ручных «видов» на каждое поле.
- [ ] GUT-тест `game/tests/gut/level/test_level_data.gd`: копия минимальной фикстуры в `game/tests/fixtures/levels/minimal/` грузится, `ok()`, в словаре есть здание и его входы; испорченная копия даёт `errors()` с путём поля.
- [ ] Коммит М8б: `feat(gdext): LevelData — данные уровня для Godot (М8б)`.

### Task 5: проверки и отчёт

- [ ] `bash tools/cargo.sh test --workspace`, clippy `-D warnings`, fmt, `bash tools/check.sh` полный.
- [ ] Отчёт: ветка и хеши; список типов и полей (кратко, как оглавление схемы — его получит сессия уровня); чего не хватило в `player.toml` (если было); вывод проверок.
