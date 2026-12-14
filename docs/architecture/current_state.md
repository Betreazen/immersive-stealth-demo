# Архитектура: текущее состояние

Снимок рабочей копии на 14.12.2026 (ветка `main`, коммит `99ed05a` плюс незакоммиченные правки). Это
карта «как есть» перед проектированием целевой архитектуры. Код при её составлении не менялся.

Ссылки вида `файл:строка` даны от корня репозитория. Пути `rust/…/src/` сокращены: `core/` —
`rust/crates/stealth_core/src/`, `gdx/` — `rust/crates/stealth_godot/src/`.

---

## 1. Как устроено сейчас

### 1.1 Слои и сборка

| Слой | Где | Что делает |
|---|---|---|
| Ядро | `core/` (crate `stealth_core`) | Правила без Godot: настройки, зрение, слух, осведомлённость, мозг охранника, перемещения, передвижение, ощущения камеры, тихое убийство, планировщик, ГСЧ. Зависимости: `glam`, `serde`, `toml`, `thiserror` (`rust/crates/stealth_core/Cargo.toml:9-13`) |
| Слой движка | `gdx/` (crate `stealth_godot`, cdylib) | Классы Godot поверх ядра (`gdx/lib.rs:1-10`) |
| Игра | `game/` | Сцены и GDScript: композиционный корень, игрок, охрана, миссия, HUD, уровни |
| Инструменты | `tools/`, `game/levels/*/tools/`, `tools/blender/` | Сборка расширения, генераторы уровня и вариантов оформления, генератор фасадного кита в Blender |

- Рабочее пространство Cargo: два крейта, `unsafe_code = "deny"`, clippy `all = warn` (`rust/Cargo.toml:1-22`).
- `tools/cargo.sh` берёт замок `<pc-lock>\heavy.lock` и ограничивает cargo 4 потоками
  (`tools/cargo.sh:7-31`). `tools/build_extension.sh` собирает `stealth_godot` и копирует библиотеку в
  `game/bin/` (`tools/build_extension.sh:13-23`).
- Расширение объявлено как перезагружаемое для Windows, Linux и macOS (`game/stealth.gdextension:3-12`).
- Двоичные ассеты хранятся в LFS: модели, текстуры, звук, шрифты (`.gitattributes:6-22`). Сейчас в LFS
  517 файлов.
- CI нет: каталога `.github/` или другого конвейера в репозитории нет.

### 1.2 Модули ядра

| Модуль | Ответственность | Состояние |
|---|---|---|
| `config` | Схема шести доменов TOML, разбор, проверка, поиск профилей по id (`core/config.rs:17-152`) | Поля обязательны, `deny_unknown_fields` (`core/config.rs:165-166`), все ошибки собираются в один список (`core/config.rs:686-707`) |
| `vision` | Зоны зрения (ближний, дальний конус, периферия) и скорость набора подозрения (`core/vision.rs:25-81`) | Чистые функции |
| `hearing` | Слышимость шума с учётом стены (`core/hearing.rs:10-39`) | Чистые функции |
| `noise` | Классы угрозы, события, радиус приземления (`core/noise.rs:14-100`) | См. дублирование ниже |
| `awareness` | Шкала подозрения и состояния спокоен → настороже → тревога → поиск (`core/awareness.rs:19-330`) | Счётчики ревизий `focus_revision` и `alarm_revision` для опроса |
| `guard_brain` | Намерение охранника: патруль, возврат, проверка, поиск, погоня (`core/guard_brain.rs:13-140`) | Конечный автомат, режим выбирается прямо по состоянию тревоги |
| `traversal` | Телепорт, уступы, вис, забирание, ступени против трейта `SpatialQuery` (`core/traversal.rs:42-48`) | Мир в тестах — набор коробок (`core/test_support.rs:27-95`) |
| `locomotion` | Скорость по модели Source, койот, буфер прыжка, подкат, шаги, заметность (`core/locomotion.rs:107-530`) | Тело двигает Godot |
| `view_feel` | Покачивание, проседание, поле зрения, крен камеры (`core/view_feel.rs:178-398`) | Только показ |
| `takedown` | Выбор жертвы, буфер нажатия, грейс, поза (`core/takedown.rs:42-300`) | Состояние — `TakedownAssist` |
| `scheduler` | Бюджет обновлений датчиков по кругу (`core/scheduler.rs:9-37`) | |
| `rng` | PCG32 (`core/rng.rs:1-42`) | |

В ядре 143 юнит-теста: awareness 14, config 16, guard_brain 6, hearing 4, locomotion 37, noise 3,
rng 2, scheduler 3, takedown 15, traversal 25, view_feel 13, vision 5. В `stealth_godot` тестов нет.

### 1.3 Классы gdext

| Класс | Файл | Роль |
|---|---|---|
| `GameConfig` + 11 «видов» настроек | `gdx/config.rs:17-270` | Загрузка и горячая перезагрузка TOML с откатом при ошибке (`gdx/config.rs:50-65`), сигнал `reloaded` |
| `StealthDirector` | `gdx/director.rs:49-445` | Реестр датчиков и целей, очередь шумов, лучи видимости и глушения через физику Godot, обновление по бюджету |
| `StealthSensor`, `StealthTarget` | `gdx/perception_nodes.rs:15-145` | Узлы сцены. Датчик хранит `AwarenessModel` и множество найденных тел (`gdx/perception_nodes.rs:26-29`) |
| `PlayerMotor`, `ViewFeel`, `GuardBrain`, `StealthRules` | `gdx/actors.rs:25-499` | Фасады над `locomotion`, `view_feel`, `guard_brain`, `takedown::evaluate` |
| `TraversalSolver` (+ `BlinkPlanView`, `LedgeView`) | `gdx/traversal.rs:19-323` | Телепорт, уступы, ступени. `GodotSpace` реализует `SpatialQuery` на физике Godot (`gdx/traversal.rs:258-323`) |
| `TakedownSolver` | `gdx/takedown.rs:19-218` | Выбор жертвы по снимкам охранников из параллельных массивов |

Коды состояний отдаются как константы Rust (`gdx/perception_nodes.rs:37-44`, `gdx/actors.rs:35-44`,
`gdx/takedown.rs:36-47`).

### 1.4 Godot: сцены и скрипты

- **Композиционный корень** `Main` (`game/main.gd:1-68`). Загружает настройки, создаёт `TraversalSolver`
  и `GameContext`, инстанцирует уровень и игрока, запекает навмеш, раздаёт контекст охране, HUD,
  отладке и миссии (`game/main.gd:27-56`). Автозагрузок нет.
- **`GameContext`**: `config`, `stealth`, `traversal`, `player`, `guards` (`game/core/game_context.gd:8-12`).
- **Игрок** `Player` (`game/features/player/player.gd`). Состояния `ground`, `hang`, `traverse`, `locked`
  (`game/features/player/states/`), способности `BlinkAbility` и `TakedownAbility` — дочерние узлы.
  Ввод снимается в `PlayerInput.sample()` и подменяется в тестах (`game/features/player/player.gd:37-38`,
  `game/features/player/player_input.gd:22-35`).
- **Охранник** `Guard` (`game/features/guard/guard.gd`). Каждый физический кадр вызывает
  `GuardBrain.think()` и исполняет намерение через `NavigationAgent3D` (`game/features/guard/guard.gd:62-81`).
  Вид и анимации — `GuardVisual` (`game/features/guard/guard_visual.gd`).
- **Миссия**: `MissionDirector` + ресурсы `MissionDefinition` и `ObjectiveDefinition`
  (`game/features/mission/`). Два вида задач: устранить цели и дойти до эвакуации
  (`game/features/mission/objective_definition.gd:5-10`).
- **HUD** (`game/ui/hud/hud.gd`), отладка конусов и шумов (`game/features/debug/stealth_debug_view.gd`).
- **Локализация**: один CSV на ru и en (`game/localization/strings.csv`).
- **Уровни**: `demo_district` собран руками (`game/levels/demo_district/demo_district.tscn`, 6 охранников);
  `harbor_district` — генератором (8 охранников). Оба используют один скрипт корня
  `game/levels/demo_district/level.gd`.
- **Запуск**: главная сцена проекта — `play_harbor.tscn` (`game/project.godot:9`), а `main.tscn`
  по умолчанию грузит `demo_district` (`game/main.tscn:4,14`). `play_harbor.tscn` наследует `main.tscn`
  и подменяет уровень и миссию (`game/levels/harbor_district/play_harbor.tscn:7-11`).

### 1.5 Генераторы уровня и варианты оформления

- `build_harbor_district.gd` — `SceneTree`-скрипт на 902 строки: материалы, геометрия из `Block`,
  фонари, охрана и маршруты, точки миссии, переключатель вариантов. Пишет `harbor_district.tscn`
  (`game/levels/harbor_district/tools/build_harbor_district.gd:44-70`).
- Раскладка зданий — массив словарей в коде (`game/levels/harbor_district/tools/harbor_layout.gd:13-38`).
- Свет — константы и пресеты в коде (`game/levels/harbor_district/tools/harbor_lighting.gd:12-155`).
- `art_variant_builder.gd` строит шесть сцен вариантов A–E и G
  (`game/levels/harbor_district/tools/art_variant_builder.gd:33-40`).
- В игре `ArtVariantSwitcher` держит один вариант в дереве и скрывает коробки группы
  `art_replaceable`. F7 листает варианты в отладочной сборке
  (`game/features/level_kit/art_variant_switcher.gd:29-63`).
- Модульные детали ставит `KitAssembler` через `MultiMeshInstance3D` (`game/features/level_kit/kit_assembler.gd`).
- Фасадный кит `kit_original` генерирует Blender по `tools/blender/facade_kit/kit_params.json`
  (`docs/art/facade_kit.md:254-267`). Готовый `game/assets/kit_original/kit_original.glb` лежит в
  проекте, но ни одна сцена его не использует.

### 1.6 Тесты Godot

- `game/tests/run_tests.gd`: 17 интеграционных тестов на `main.tscn`, то есть на `demo_district`
  (`game/tests/run_tests.gd:7,34-56`).
- `game/tests/harbor_level_tests.gd`: 9 тестов гавани, по каждому варианту оформления. Маршруты
  проверяются теми же правилами, что и игрок (`game/tests/harbor_level_tests.gd:22-128`).
- Фреймворк свой: `extends SceneTree`, без GUT и gdUnit4.

---

## 2. Что хорошо

1. **Правила отделены от движка.** Ядро не зависит от Godot (`rust/crates/stealth_core/Cargo.toml:9-13`),
   а мир для перемещений скрыт за трейтом `SpatialQuery` (`core/traversal.rs:42-48`). Поэтому телепорт,
   уступы и ступени проверяются юнит-тестами на мире из коробок (`core/test_support.rs:27-95`).
2. **Настройки строгие.** Поля обязательны, неизвестные поля — ошибка (`core/config.rs:1-6`, `165-166`).
   Проверка собирает все проблемы сразу (`core/config.rs:686-707`), включая связи между доменами
   (`core/config.rs:77-110`). Тесты ядра грузят поставляемые TOML (`core/test_support.rs:10-22`), поэтому
   битые числа ловятся тестами.
3. **Горячая перезагрузка безопасна.** Если новые файлы не прошли проверку, остаются прежние
   (`gdx/config.rs:50-65`). Подписчики узнают о смене через сигнал `reloaded`
   (`game/features/player/player.gd:76`, `game/features/guard/guard.gd:46`).
4. **Нет повторного входа в gdext.** Директор не вызывает GDScript во время такта, а сигнал испускает
   уже после освобождения объекта (`gdx/director.rs:7-11`, `152-162`). Поведение опрашивает датчик, а
   счётчики ревизий не дают пропустить событие (`core/awareness.rs:72-86`).
5. **Бюджет восприятия.** Датчики обновляются по кругу с заданной частотой и потолком на кадр
   (`core/scheduler.rs:21-37`, `game/data/tuning/simulation.toml:3-5`). Лучи пускаются только к точкам,
   прошедшим геометрический отбор (`gdx/director.rs:414-422`).
6. **Нет синглтонов.** Сервисы приходят через `GameContext` (`game/main.gd:36-55`), ввод подменяется
   (`game/features/player/player.gd:37-38`). Это позволяет интеграционным тестам гонять настоящую сцену.
7. **Коды состояний из Rust.** GDScript сравнивает с `StealthSensor.STATE_*`, `TraversalSolver.OUTCOME_*` и
   т. п. (`gdx/perception_nodes.rs:37-44`, `game/features/player/blink_marker.gd:35-41`).
8. **Показ отделён от правил.** Физика идёт с фиксированным шагом, камера интерполирует две позы
   (`docs/architecture.md:53-58`). Ощущения камеры — модель в ядре с тестами (`core/view_feel.rs:1-10`).
9. **Геймплей и арт разделены в уровне.** Коллизии и навмеш строятся только из `Block`, а визуал
   варианта оформления их не трогает (`game/features/level_kit/art_variant.gd:1-9`,
   `docs/levels/harbor_district.md:140-142`). Арт можно менять, не ломая маршруты.
10. **Маршруты уровня проверяются правилами игрока.** `harbor_level_tests.gd` проходит каждый заявленный
    путь через `plan_blink`, `find_mantle`, `body_fits` и навмеш (`game/tests/harbor_level_tests.gd:22-128`).
11. **Генераторы детерминированы**: фиксированное зерно уровня
    (`game/levels/harbor_district/tools/build_harbor_district.gd:45`), повторяемый шум кита
    (`docs/art/facade_kit.md:420-421`).
12. **Происхождение ИИ-ассетов описано.** У каждого пропа Higgsfield есть README с пометкой «сгенерировано
    ИИ» (`game/assets/generated/higgsfield/gas_lamp/README.md:1-5`). У пакетов Poly Haven и ambientCG
    лежат `LICENSE.txt`.

---

## 3. Что не масштабируется

### 3.1 Данные и настройки

1. **`GameTuning` — монолит.** Новый домен требует правок в четырёх местах одного файла: список файлов
   (`core/config.rs:17-24`), структура (`core/config.rs:28-35`), загрузка (`core/config.rs:52-59`),
   проверка (`core/config.rs:66-73`). Файл уже 1464 строки.
2. **Проверка написана руками для каждого поля** (`core/config.rs:785-1214`). Трейт `Validate` реализован
   только у части типов (`core/config.rs:781-783`, `908`, `960`, `976`), у остальных одноимённые методы.
3. **Нет версии схемы и миграций** у TOML, ресурсов миссий и сцен уровня.
4. **Контент уровня — это код, а не данные.** Раскладка зданий — словари без типов
   (`game/levels/harbor_district/tools/harbor_layout.gd:13-38`). Маршруты охраны и их паузы — литералы в
   генераторе (`game/levels/harbor_district/tools/build_harbor_district.gd:594-618`). Свет — константы
   (`game/levels/harbor_district/tools/harbor_lighting.gd:12-155`). Новый квартал — это новый генератор
   на сотни строк.

### 3.2 Мир и ИИ

5. **Состояние мира разбросано по узлам.** Осведомлённость живёт в `StealthSensor`
   (`gdx/perception_nodes.rs:26-29`), намерение — в фасаде `GuardBrain` (`gdx/actors.rs:299-306`),
   перезарядка телепорта — в GDScript (`game/features/player/blink_ability.gd:14`), флаг «устранён» — в
   `Guard` (`game/features/guard/guard.gd:31`). Общей модели мира нет. Сохранение, повтор и сеть
   потребуют собирать состояние из десятка мест. Сериализации состояния нет: у типов ядра есть только
   `Deserialize` для настроек.
6. **Одна «цель-нарушитель».** У `Stimulus` нет источника (`core/awareness.rs:57-70`), у модели один фокус
   (`core/awareness.rs:99`). Две цели типа `intruder` будут перетягивать фокус. Гражданским, отвлечениям,
   нескольким уликам негде жить.
7. **Мозг охранника жёстко привязан к состоянию тревоги.** Режим выбирается прямым `match` по
   `AwarenessState` (`core/guard_brain.rs:127-132`). Новый тип поведения (гражданский, реплики,
   координация группы) — правка этого `match`.
8. **Восприятие растёт как датчики × цели**, без пространственного индекса (`gdx/director.rs:410-443`).
   Шумы бюджетом не ограничены: каждый шум проверяется у каждого датчика, с лучом глушения у всех в
   радиусе (`gdx/director.rs:261-301`).
9. **Мозг и навигация считаются каждый физический кадр у каждого охранника**
   (`game/features/guard/guard.gd:62-81`). Для 30–60 агентов на квартал бюджета ИИ нет.
10. **Список охраны фиксируется при старте** (`game/main.gd:49`, `game/core/game_context.gd:12`).
    Миссия подписывается на сигналы только этих охранников (`game/features/mission/mission_director.gd:20-22`).
    Появление и исчезновение персонажей (подгрузка частей уровня, подкрепление) не поддержано.
11. **Тихое убийство перебирает всю охрану каждый кадр** и передаёт её пятью параллельными массивами
    (`game/features/player/takedown_ability.gd:65-80`, `gdx/takedown.rs:67-82`).

### 3.3 Уровни и ресурсы

12. **Навмеш запекается синхронно при каждом старте, целиком** (`game/main.gd:40`,
    `game/levels/demo_district/level.gd:15-16`). Этажей, регионов и подгрузки нет.
13. **Все варианты оформления загружаются в память сразу.** Шесть сцен — `ext_resource` уровня и экспорт
    `variants` (`game/levels/harbor_district/harbor_district.tscn:53-58`, `2238`). В дереве один вариант,
    но ресурсы всех шести в памяти.
14. **Нет потока сцен.** Перезапуск — `reload_current_scene()` (`game/main.gd:61`). Меню, загрузочного
    экрана и смены уровней нет. `Main` одновременно корень и загрузчик уровня.

### 3.4 Расширение механик

15. **Игрок знает каждую способность поимённо**: поля (`game/features/player/player.gd:14-15`, `31-35`),
    привязка (`player.gd:79-80`), кадр (`player.gd:122-127`), приоритет подсказок (`player.gd:338-349`).
    Новая способность — правки в пяти местах игрока плюс HUD (`game/ui/hud/hud.gd:27`).
16. **Нет модели способностей.** Перезарядка телепорта — в GDScript (`game/features/player/blink_ability.gd:45`,
    `65-69`). Ресурса («маны»), улучшений и условий негде описать данными.
17. **Задачи миссии — `enum` и `match` в коде** (`game/features/mission/objective_definition.gd:5-10`,
    `game/features/mission/mission_director.gd:49-56`). Цель миссии — флаг на охраннике
    (`game/features/guard/guard.gd:19`). Ветвлений, триггеров и последствий нет.
18. **Нет системы взаимодействия.** Действие `interact` (F) занято тихим убийством
    (`game/features/player/takedown_ability.gd:40`). Дверей, подбора и общей системы подсказок нет: подсказки
    собираются вручную в `Player._update_prompt()` (`game/features/player/player.gd:338-349`).

### 3.5 Ввод, интерфейс, доступность

19. **Только клавиатура и мышь.** В `[input]` нет ни одного `InputEventJoypad*` (`game/project.godot:39-…`).
20. **Клавиши зашиты в тексты** («[F] Тихое убийство», «[Пробел / W]») (`game/localization/strings.csv:4-5`).
    Переназначение клавиш сломает подсказки.
21. **Настройки доступности — экспорт узла в сцене**, а не пользовательские настройки
    (`game/features/player/first_person_camera.gd:14,16`). Сохранять их некуда.
22. **HUD привязан к конкретным узлам игрока** (`game/ui/hud/hud.gd:26-27`).

### 3.6 Сборка и проверки

23. **Нет CI.** Проверки (`cargo test`, `clippy`, два набора тестов Godot) запускаются руками
    (`README.md:101-109`).
24. **Нет бенчмарков и бюджетов кадра.** FPS вариантов мерили вручную (`docs/levels/harbor_district.md:160-171`).

---

## 4. Где связность слишком высокая

1. **Тихое убийство размазано по трём скриптам и двум крейтам.** Выбор — `TakedownAbility` →
   `TakedownSolver` (`game/features/player/takedown_ability.gd:28-55`). Исполнение — `Player.start_takedown`
   вызывает `guard.receive_takedown()` и шлёт шум (`game/features/player/player.gd:257-266`). Последствия —
   `Guard.receive_takedown` выключает датчик, включает цель «тело» и шлёт `body_fall`
   (`game/features/guard/guard.gd:108-121`). Игрок знает тип `Guard` напрямую.
2. **Правила в слое gdext, хотя слой заявлен «без логики»** (`gdx/lib.rs:10`). Директор решает, что в
   погоне тела не замечают и что тело засчитывается один раз (`gdx/director.rs:431-440`), что неизвестный шум
   считается мажорным (`gdx/director.rs:225-239`), что источник не слышит себя (`gdx/director.rs:275`).
   Эти правила не покрыты юнит-тестами.
3. **Правила в GDScript.** Перезарядка телепорта (`game/features/player/blink_ability.gd:45,65-69`), выбор
   заметности по состоянию (`game/features/player/states/hang_state.gd:33`, `traverse_state.gd:27`,
   `locked_state.gd:16`), задачи миссии (`game/features/mission/mission_director.gd:49-56`).
4. **Сигнатуры из позиционных аргументов.** `PlayerMotor.step` — 9 аргументов (`gdx/actors.rs:58-69`),
   `ViewFeel.step` — 8 (`gdx/actors.rs:221-231`), `TakedownSolver.step` — 13
   (`gdx/takedown.rs:67-82`). Любое новое поле меняет сигнатуру на обеих сторонах.
5. **`ViewFeel` берёт настройки забирания** (`gdx/actors.rs:249-254`): слой показа зависит от способности.
6. **Генераторы связаны с тестами через комментарии.** Пропы варианта G поставлены «вне маршрутов» вручную
   (`game/levels/harbor_district/tools/art_variant_builder.gd:46-49`). Машинной проверки пересечений с
   `ROUTES` нет.
7. **`ArtVariantSwitcher` сам строит интерфейс и ловит ввод**
   (`game/features/level_kit/art_variant_switcher.gd:30-33`, `66-82`): узел уровня знает об UI.
8. **Внешний вид охранника зашит путями к ассетам** (`game/features/guard/guard_visual.gd:11,13`) и
   собирается в рантайме: голова пересаживается с другого персонажа.

---

## 5. Где дублирование

1. **Виды шума описаны в четырёх местах.** Строки в GDScript (`game/features/player/states/ground_state.gd:92,95,98`,
   `game/features/player/player.gd:259,277`, `game/features/guard/guard.gd:120`), константа
   `BODY_NOISE_KINDS` (`core/noise.rs:80`), перечисление `NoiseEvent` с ключами (`core/noise.rs:43-67`),
   таблицы `[events]` и `[threat]` в `noise.toml`.
2. **Маски физики — голые числа.** `traversal_body_mask = 5`, `vision_mask = 1` (`game/main.tscn:16-17,21-22`),
   `collision_layer = 16`, `collision_mask = 2` в генераторе
   (`game/levels/harbor_district/tools/build_harbor_district.gd:653-654`). Имена слоёв в
   `game/project.godot:124-128` нигде в коде не используются.
3. **Две проверки тихого убийства.** `StealthRules.takedown_block` (`gdx/actors.rs:459-498`) и
   `TakedownSolver` (`gdx/takedown.rs`). Первая без луча «грудь — грудь» и используется только в тестах через
   `Guard.can_be_taken_down_from` (`game/features/guard/guard.gd:85-91`, `game/tests/run_tests.gd:386`,
   `game/tests/harbor_level_tests.gd:304`). Тесты проверяют более слабое правило, чем в игре. Коды
   блокировок объявлены дважды (`gdx/actors.rs:465-472`, `gdx/takedown.rs:42-47`).
4. **Виды настроек — ручные подмножества полей ядра** (`gdx/config.rs:186-270`). Новое поле, нужное
   GDScript, — правка в двух крейтах.
5. **Маршруты охраны в трёх местах**: генератор (`game/levels/harbor_district/tools/build_harbor_district.gd:597-613`),
   таблица в документе (`docs/levels/harbor_district.md:98-107`), число охранников в тестах
   (`game/tests/harbor_level_tests.gd:16`, `game/tests/run_tests.gd:86`).
6. **Помощники тестов скопированы** между раннерами: `_boot`, `_teardown`, `_guard`, `_place_player`,
   `_frames`, `_wait_for`, `_check` (`game/tests/run_tests.gd:436-538`, `game/tests/harbor_level_tests.gd:402-449`).
7. **Два текста справки**, из них используется один: `HUD_HELP` и `HUD_HELP_CONTROLS`
   (`game/localization/strings.csv:10,15`, `game/ui/hud/hud.tscn:125`).
8. **Две миссии почти одинаковы** (`game/features/mission/demo_mission.tres`,
   `game/levels/harbor_district/harbor_mission.tres`), отличаются только ключами строк.
9. **Два способа собрать уровень**: руками (`demo_district.tscn`) и генератором (`harbor_district`). Правила
   для левел-дизайнера описывают только первый (`docs/architecture.md:137-139`).

---

## 6. Где расходятся документы и код

| # | Документ | Код | Расхождение |
|---|---|---|---|
| 1 | «ядро: 121 юнит-тест» (`README.md:103`) | 143 `#[test]` в `stealth_core` | Число устарело |
| 2 | «Анимаций … пока нет» (`README.md:144`) | `AnimationTree` и анимация смерти у охраны (`game/features/guard/guard_visual.gd:24,81`) | Устарело |
| 3 | `level_kit/` — «Block — коробка» (`README.md:132`), в структуре только `demo_district` (`README.md:134`) | В `level_kit` ещё `ArtVariant`, `ArtVariantSwitcher`, `KitAssembler`, `KitPiece`, `LampPreset`, `PropFixture`; есть `harbor_district` | Структура устарела |
| 4 | Миссия «смотритель Грейвз» описана как основная (`README.md:62-74`) | Главная сцена проекта — гавань (`game/project.godot:9`) | Неясно, какой уровень основной |
| 5 | «Слой gdext не содержит правил» (`docs/architecture.md:23-24`, `gdx/lib.rs:10`) | Правила обнаружения тел и класс неизвестного шума в директоре (`gdx/director.rs:225-239,431-440`) | Принцип нарушен |
| 6 | «Новый уровень — собрать сцену из Block» (`docs/architecture.md:137-139`) | Гавань собирается генератором, ручные правки перезаписываются (`docs/levels/harbor_district.md:200-201`) | Путь через генератор в архитектуре не описан |
| 7 | В схеме слоёв нет инструментов и вариантов оформления (`docs/architecture.md:5-21`) | Генераторы, `ArtVariantSwitcher`, Blender-кит | Схема неполная |
| 8 | ГСЧ: «своё зерно у каждого охранника: поведение воспроизводимо в тестах и повторах» (`core/rng.rs:3`) | Зерно — `get_instance_id()` (`game/features/guard/guard.gd:54`), он разный от запуска к запуску | Точки поиска не воспроизводятся |
| 10 | Вариант F `kit_original` «в работе» (`docs/open_questions.md:63`); кит описан как готовый для Godot (`docs/art/facade_kit.md:266`) | `kit_original.glb` не используется ни одной сценой, в списке вариантов его нет (`art_variant_builder.gd:33-40`) | Интеграция не начата |
| 11 | «У каждой генерации есть `provenance.json`» (`docs/research/higgsfield_pipeline.md:39-41`) | Файлы лежат в `<staging>/higgsfield/models/*/` вне git (`.gitignore:8-9`). В репозитории только README ассета | Полное происхождение не версионируется |
| 12 | Проверка скриптов `check_scripts.sh` (`docs/research/movement.md:737`, `docs/research/higgsfield_pipeline.md:144`) | В репозитории нет, лежит в скилле `gdscript-knowledge` | Проверка не воспроизводима из репозитория |
| 13 | Разделы «что у нас сейчас» в `docs/research/dishonored-design.md` (например, присед 2,1 м/с на строке 115, конус и `gain` на строках 37-39) | Числа в TOML уже другие | Исследование описывает код до правок |
| 14 | «Числа маршрутов привязаны к текущим правилам» (`docs/levels/harbor_district.md:226-228`) | Привязка держится только тестом, а пропы G — комментарием (`art_variant_builder.gd:46-49`) | См. раздел 4, п. 6 |

---

## 7. Вопросы, которые появились

Для этапа 2. Часть из них — решения владельца (задам через AskUserQuestion), часть зависит от
`docs/design/mechanics_decisions.md`.

1. **Какой уровень основной** и что делать с `demo_district`: поддерживать, заморозить или удалить
   (раздел 6, п. 4; раздел 5, п. 9)?
2. **Источник истины для уровней.** Остаётся ли генератор кодом, или раскладка, маршруты и свет уходят в
   данные (TOML или ресурсы), которые генератор только читает (раздел 3.1, п. 4)?
3. **Детерминизм.** Нужны ли повторы, боты-плейтестеры или сеть? От этого зависит, держать ли всё
   состояние мира в ядре и с фиксированным тактом (раздел 3.2, п. 5; раздел 6, п. 8).
4. **Масштаб мира**: один квартал или несколько, нужна ли подгрузка частей и интерьеры с этажами
   (`docs/open_questions.md:72-86`)? От ответа зависят навмеш и варианты оформления (раздел 3.3).
5. **Варианты оформления после выбора стиля**: оставить механизм для A/B-сравнений или свести к одному
   оформлению и не грузить лишнее (раздел 3.3, п. 13)?
6. **Платформы и ввод**: геймпад и переназначение клавиш в демо (раздел 3.5)?
7. **Моды**: нужна ли загрузка контента без перекомпиляции, и если да, только TOML или и сцены?
8. **CI**: есть ли удалённый репозиторий (`docs/open_questions.md:110`)? Без него CI негде запускать.
9. **Фреймворк тестов Godot**: оставить свой раннер или перейти на GUT или gdUnit4 (раздел 5, п. 6)?

## 8. Ответы владельца (14.12.2026)

Это исходные данные для ADR этапа 2, а не сами ADR.

| # | Решение | Что из этого следует для архитектуры |
|---|---|---|
| 1 | Основной уровень — «Солёная гавань»: её правили последней (22:26 против 18:57 у `demo_district`). `demo_district` заменяется **тестовым полигоном**: маленьким уровнем со стендами механик (лестница, бордюр, забор, низкий потолок, уступы). После этого `demo_district` удаляется | Тесты механик не зависят от контента. Тесты гавани проверяют контент |
| 2 | «Как правильно в большом проекте» | Источник истины для уровня — данные. Генератор их только читает и не хранит литералов (раздел 3.1, п. 4). Формат выбирается в ADR |
| 3 | Повтор нужен только как **схема прохождения**: как игрок двигался по уровню. Смотреть в двух видах: схема сверху (HTML или PNG) и 3D-линия поверх уровня в отладочном режиме. Сеть не нужна, концепции сетевой игры нет | Полный детерминированный повтор не нужен. Нужна запись трека: позиция, состояние, события в JSONL. Эти же данные служат телеметрией плейтестов |
| 4 | Масштаб обсуждается с сессией механик | Её ответ: демо — один квартал ≈ 90 × 100 м; 7 из 10 зданий с интерьерами, все этажи (до 3–4) и крыши; охрана ходит по этажам; интерьер — отдельная сцена, которую генератор не перезаписывает; 15–25 охранников; гражданских нет; сохранения сериализуют состояние мира через ядро; FPS ≥ 150 при 1280×720. Масштаб полной игры не решён. Источник — `docs/design/mechanics_decisions.md`, разд. 4 (Р1–Р25), `docs/design/demo_backlog.md` |
| 5 | После выбора стиля остаётся только он | `ArtVariantSwitcher` и шесть вариантов — временный инструмент сравнения. Целевая архитектура его не включает (раздел 3.3, п. 13) |
| 6 | Геймпада нет | Ввод только с клавиатуры и мыши. Переназначение клавиш — отдельный вопрос этапа 2 |
| 7 | Моды — только если расширяем саму демку | Поддержки модов нет. Контент добавляется данными без перекомпиляции |
| 8 | Удалённого репозитория нет. Решено завести **публичный GitHub с облачными раннерами** (обычные раннеры для публичных репозиториев бесплатны; бесплатный LFS даёт 10 ГиБ хранения и 10 ГиБ трафика в месяц) | Сначала `tools/check.sh` и pre-commit хук, CI вызывает тот же скрипт. Перед публикацией: кэш LFS в Actions, проверка истории и документов на то, что нельзя показывать (внутренние материалы; пути ПК; ИИ-ассеты), почта коммитов на noreply. Создание репозитория и публикацию делает оркестратор с подтверждения владельца |
| 9 | GUT 9.7.x | Переход со своего раннера на GUT. Общие помощники — в одном месте (раздел 5, п. 6) |
