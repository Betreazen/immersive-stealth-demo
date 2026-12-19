# М10. Общий сборщик уровня на тестовом полигоне — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (по агенту на задачу) или superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** любой уровень из `game/data/levels/<id>/` собирается одним сборщиком в сцену Godot с навмешем и проходит общие проверки уровня; тестовый полигон покрывает все виды схемы и заменяет `demo_district` для тестов механик.

**Architecture:** `game/tools/level/build_level.gd` (SceneTree-скрипт без окна) читает уровень через `LevelData` (М8) и пишет `game/levels/<id>/generated/<id>_world.tscn`, `<id>_nav.res`, `build_report.json`. Сцена уровня `game/levels/<id>/<id>.tscn` — корень `Level` + собранный мир. Охрана и предметы при запуске — пока узлами по `placement.toml` через `PopulationSpawner` (владельцем расстановки ядро станет в М15). Проверки уровня 1–10 — общий набор GUT по любой папке. Старая гавань `harbor_district` заморожена со своим генератором и не трогается.

**Tech Stack:** Godot 4.7.2 (GDScript, NavigationServer3D, `NavigationMeshSourceGeometryData3D`), gdext `LevelData`, GUT 9.7.1.

**Spec:** `docs/adr/0001-level-data-format.md`, `0002-interior-contract.md`, `0003-level-build-and-navigation.md` (сборщик, навигация, проверки 1–10), `0022-facades.md` §2 (функция проёмов), `0004` (окклюдеры — в М11, здесь не делать), `docs/architecture/migration_plan.md` (М10, решение 19.12).

## Global Constraints

- Свой git worktree (П24): `git lfs checkout`, `tools/local.env` из основного дерева, сборка расширения, импорт.
- Начинать после слияния М8в (поля `base_y`, `support`, уличные `[[stairs]]`, профили маскировки).
- **Не трогать** `game/levels/harbor_district/**`, `game/tests/harbor_level_tests.gd`, `play_harbor.tscn` (заморожено до Б11).
- В сборщике нет литералов ни одного уровня: id — аргумент командной строки. Числа геометрии — из данных уровня; числа геймплея (агент навигации, ступень) — из `GameConfig.value` (ADR-0006).
- Сборка повторяема (порядок обхода фиксирован), но побайтовой одинаковости не ждать (ADR-0003): свежесть — по хешу входов.
- Типизированный GDScript, файлы ≤ ~400 строк: сборщик делится по частям (`build_level.gd` — точка входа, `level_builder/outdoor.gd`, `shells.gd`, `doors.gd`, `navigation.gd`, `report.gd`, `facade_layout.gd`).
- Тяжёлое — через `tools/heavy.sh cpu`; замер — `tools/heavy.sh measure` (один на ПК).
- Коммиты в ветку worktree по задачам, файлы поимённо, хук не обходить, последняя строка — `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 0: мелочи ревью М8в (до остального)

- [ ] `level/validate/ground.rs`: у `slab` — `elevation − slab_thickness > base_y`; сравнения с `base_y` через `!(base < y)`, чтобы NaN давал ошибку; подъём ступени — с допуском `ledge.surface_skin`, как окна; ошибка площадки ступени — на поле `top`/`bottom`, а не `step_count`; комментарий поля `base_y` в `schema/mod.rs` — «ниже пола зон и дна воды; подвалы зданий отвечают за себя сами».
- [ ] `tools/ensure_extension.sh`: в `find` — ещё `rust/rust-toolchain.toml`, `rust/.cargo`, `rust/crates/*/build.rs` (несуществующие пропускать); вывод импорта при ошибке — в лог и печать лога. `build_extension.sh`: «возможно, её держит запущенный Godot».
- [ ] Тест отказа уличной ступени выше предела (если его ещё нет).

### Task 1 (М10а): полигон данными

**Files:** `game/data/levels/test_polygon/{level,outdoor,lights,placement,routes,mission,metrics}.toml`, `buildings/test_house.toml`, `buildings/test_kiosk.toml` (маленькое здание с `ground > 0` или без входа — по месту); сцена `game/levels/test_polygon/interiors/test_house.tscn` (корень `Interior`, ADR-0002).

Состав — каждое поле схемы встречается хотя бы раз:
- улица: зоны `solid` на 0 и на 1,2 (бордюр-стенд), зона `slab` (терраса 3,0) над проходом-зоной `solid` 0; вода (канал) с двумя выходами; уличные `[[stairs]]` `steps` и `ramp`; люк в мостовой, ведущий в подвал `test_house`; блоки-стенды механик: забор 1,1 (перемахнуть нельзя, если выше 1,25 — сделать 1,6), ящики 1,2 / 1,6 / 2,0 (три типа подъёма), низкий потолок 1,3 над проходом (подкат и присед), уступ 2,1–2,3 (только из виса), лестница-подъём на крышу (`ladders` `fire_escape`);
- `test_house`: подвал (0) + этажи 1–3, частичный этаж 4 (будка на крыше), галерея внутри этажа 1 (`floor_y`), атриум (`[[voids]]` до крыши с `roof_cap` `skylight`), люкарна на скате (если крыша `pitched` — иначе отдельное здание `test_kiosk` со скатной крышей и люкарной), двери: обычная, запертая с ключом у охранника, балкон с `depth`; окно-вход с нишей (стена 0,5, подоконник 0,9 над полом), окно-лаз 1,3 × 0,9 (`crawl`), ковёр в одной комнате; лестницы `open` между этажами, `service` на этаж 4;
- `placement.toml`: охранник-пост во дворе, патруль по этажам `test_house` (через запертую дверь — с ключом), точка облавы с `roof_access`, колокол с одним подкреплением, бросаемый предмет, записка, флакон, укрытие для тела (`hide_spots`), источник маскировки `surf` у воды;
- `routes.toml`: пути игрока по каждому стенду (как сейчас стенды в `run_tests.gd`) и одна линия взгляда.

- [ ] Данные проходят `bash tools/cargo.sh run -q -p stealth_core --example check_level -- test_polygon` — «ок».
- [ ] Сцена `test_house.tscn` — только геометрия по контракту ADR-0002 (без света, дверей, `Ladder`, охраны, навмеша).

### Task 2 (М10б): сборщик

- [ ] `FacadeLayout.openings(building, style) -> Array[Dictionary]` (`game/features/facade/facade_layout.gd`, ADR-0022 §2): пока только записи входов из данных (`entrance_id` не пуст); стиль — пустой словарь. Тест: проёмы совпадают с входами данных.
- [ ] Улица: коробки зон (`solid` — от `base_y` до `elevation`, `slab` — плита `slab_thickness`), вода (дно `surface_y − depth`, поверхность — площадь без коллизии, отметка «вода» для прятки тел), блоки, уличные лестницы и пандусы (ступени — `step_count`, пандус — наклонная коробка).
- [ ] Оболочки зданий: стены по пятну каждого этажа (`footprint` частичного этажа) толщиной `shell.wall_thickness` с вырезами по `FacadeLayout.openings`; ниши окон — откосы на всю толщину; перекрытия этажей строит сцена интерьера (ADR-0002), а сборщик — крышу (плоскую или скатную) с вырезами под `[[voids]]` и обвязкой `roof_cap`; у невходимого здания (без интерьера) сборщик ставит сплошную коробку объёма; плиты балконов (`depth`); люкарны (`[[dormers]]`) — коробка с проёмом в скате.
- [ ] Двери (`game/features/world/door.tscn` — минимальная: коробка-створка на петле, `AnimatableBody3D`, поле `content_id`, `key`), лестницы `Ladder` (существующая сцена/скрипт — найти; если нет — минимальная `Area3D` с данными ступеней для состояния лазания позже), вставка сцены интерьера в точку `(footprint.min.x, ground, footprint.min.z)` + тест контракта (нет `Light3D`, `Door`, `Ladder`, `NavigationRegion3D`, охраны; геометрия в пятне).
- [ ] Свет: `PropFixture` по `lights.toml` (пресет — существующие `LampPreset`).
- [ ] Навигация: один `NavigationRegion3D`; исходная геометрия — коллизия сборки при закрытых дверях (`parsed_geometry_type` — коллизии), вода — `add_projected_obstruction`; параметры агента — из `guards.toml [navigation]` (если секции нет — добавить её в TOML с нынешними числами агента охраны из `guard.tscn`/`NavigationAgent3D` и проверкой в `data/guards.rs`); `NavigationLink3D` через каждую дверь; у запертой — слой навигации ключа (бит по порядку ключей в `[[keys]]`, не больше 31). Сохранить навмеш в `<id>_nav.res`.
- [ ] `build_report.json`: SHA-256 (или FNV) конкатенации входов — все файлы папки уровня, `game/data/tuning/*.toml`, сцены интерьеров, `facade_*.json` и `kit_manifest.json` если есть (ADR-0022 §7); число узлов; время.
- [ ] Сцена уровня `game/levels/test_polygon/test_polygon.tscn`: корень `Level` (общий `game/features/level/level.gd` с полем `level_id`, без `bake_navigation()` при старте — навмеш готов), инстанс собранного мира, `PopulationSpawner` (`game/features/level/population_spawner.gd`): создаёт охрану (`guard.tscn`, маршрут из `points`, ключ), предметы — по `LevelData.to_dictionary()`.
- [ ] Команда: `tools/heavy.sh cpu "сборка уровня" -- "$GODOT" --headless --path game -s res://tools/level/build_level.gd -- test_polygon`; второй аргумент не нужен. Собранное — закоммитить.

### Task 3 (М10в): проверки уровня 1–10

`game/tests/gut/level/test_levels.gd` — параметризованный по всем папкам `game/data/levels/*/`, у которых есть собранная сцена (`harbor` пока без сцены — только проверка 1):
1. `LevelData.load` без ошибок; 2. хеш входов = хеш в `build_report.json`; 3. контракт интерьеров; 4. точки охраны, облавы, колокола, разговоров, появления — на навмеше своего этажа (допуск из `metrics.toml`); 5. соседние точки патруля связаны путём, запертая дверь — только со слоем ключа; 6. каждая дверь в проёме стены; 7. каждый вход достижим правилами игрока (`TraversalSolver`: `plan_blink`, `find_mantle`, `body_fits`) из любой достижимой точки; 8. пути `routes.toml` проходимы, линии взгляда выполнены; 9. укрытие (если есть): путь цели с ключом и ≥ 2 путей игрока; 10. навмеш не проходит через окна, лазы, люки, воду.

- [ ] Числа допусков — из `metrics.toml` уровня; общие помощники — `SceneHelpers`.
- [ ] Каждая проверка падает на специально испорченной копии полигона (тест на тест — во временной папке `user://`, поставляемые данные не трогать).

### Task 4 (М10г): тесты механик на полигон, удаление `demo_district`

- [ ] Таблица «старый тест → новый» для всех 25 тестов `run_tests.gd`: каждый переносится в GUT (`game/tests/gut/mechanics/`) на `test_polygon` (стенды данных вместо стендов, которые тест строит сам — где это проще; где тест строит стенд в коде, он может так и делать). Число и смысл проверок не меняются; эталоны М1 (свой стенд) и М2 (ядро) не трогать.
- [ ] Тест полной миссии (`test_full_mission_by_takedown_and_extraction`) — на полигон: цель, эвакуация в `mission.toml`.
- [ ] Удалить `game/levels/demo_district/**`, `game/features/mission/demo_mission.tres`, старый `run_tests.gd` (после переноса), `main.tscn` по умолчанию грузит полигон. Проверить, что ничто больше не ссылается на удалённое (`grep`).
- [ ] `tools/check.sh`: шаг `run_tests.gd` убрать (тесты теперь в GUT), шаг гавани — оставить.

### Task 5: замер и отчёт

- [ ] Полный `bash tools/check.sh` зелёный; эталоны М1 (21) и М2 (39) зелёные.
- [ ] Первый замер кадра на тестовом здании (ADR-0004, протокол): `tools/heavy.sh measure` — средний FPS и 99-й перцентиль при 1280 × 720 в трёх точках (улица, атриум, этаж 3) — в отчёт (это база для М11).
- [ ] Отчёт: ветка, хеши по задачам, таблица «старый тест → новый», вывод проверок, замер, что упрощено или отложено.
