# Аудит М3: мёртвое, лишнее, дубли

Шаг М3 плана миграции (`docs/architecture/migration_plan.md`). Источники: проход `ponytail-audit` по
всему репозиторию (Rust, GDScript, инструменты) и анализ агента `refactor-cleaner` в режиме «только
анализ». Проверки — `grep` по `game/` (без `addons/` и `.godot/`), `rust/`, `tools/`, `docs/`; ссылки
на ресурсы — по `res://` и `uid://`. В этом шаге **ничего не удалено**: таблица — вход для следующих
шагов.

Уверенность: **высокая** — ссылок нет и динамической загрузки рядом нет; **средняя** — ссылок нет, но
имя может собираться на лету или нужно для будущей работы; **низкая** — ресурсы грузятся по префиксу,
`grep` их не видит.

## Находки

Порядок — по пользе (сколько уходит и насколько это снимает путаницу).

| # | Что | Где | Что сделать | Шаг | Уверенность |
|---|---|---|---|---|---|
| 1 | Две проверки тихого убийства. `StealthRules.takedown_block` без луча «грудь — грудь» зовут только тесты через `Guard.can_be_taken_down_from`; игра выбирает жертву через `TakedownSolver`. Коды `TAKEDOWN_TOO_FAR`, `TAKEDOWN_NOT_BEHIND`, `TAKEDOWN_VICTIM_ALERTED` нигде не читаются | `rust/crates/stealth_godot/src/actors.rs:515-560`, `game/features/guard/guard.gd:85-91`, `game/tests/run_tests.gd:676`, `game/tests/harbor_level_tests.gd:344` | Перевести тесты на `TakedownSolver`, затем удалить `StealthRules.takedown_block`, `can_be_taken_down_from` и коды | М1 (тесты), удаление — М13 | высокая |
| 2 | Виды настроек, которые читают только тесты: `MantleTuningView` (с полями зацепа и проёма), `FallDamageTuningView`, большая часть `LocomotionTuningView` | `rust/crates/stealth_godot/src/config.rs:197-299`; чтение — `game/tests/run_tests.gd` | Заменить ручные виды на `GameConfig.get`/`section` | М9г | высокая |
| 3 | Помощники тестов гавани — копия `SceneHelpers`: `_teardown`, `_guard`, `_frames`, `_wait_for`, `_check` (`_boot` и `_place_player` свои) | `game/tests/harbor_level_tests.gd:500-531` против `game/tests/support/scene_helpers.gd` | Перевести гавань на `SceneHelpers`, свои `_boot` и `_place_player` оставить | М11в | высокая |
| 4 | Методы gdext, которых не зовёт ни игра, ни тесты: `PlayerMotor.jumped`, `gait`, `stride_phase`, `stride_parity`, `landing_impact`; `StealthDirector.unregister_target`; `sees_intruder`, `get_archetype_id` у узлов восприятия | `rust/crates/stealth_godot/src/actors.rs:151-179`, `director.rs:146`, `perception_nodes.rs:73,78` | Не удалять сразу: часть — заготовка под анимацию шага. Решить при переносе игрока и восприятия в `World` | М15в (восприятие), М16в (игрок) | средняя |
| 5 | Гравитация игрока в двух местах: модель ядра и `locked_state` с той же формулой и пределом `max_fall_speed` | `rust/crates/stealth_core/src/locomotion.rs:381-388`, `game/features/player/states/locked_state.gd:26-29` | Гравитацию `locked` — в ядро | М16а | высокая |
| 6 | Две почти одинаковые миссии: отличаются только `title_key` | `game/features/mission/demo_mission.tres`, `game/levels/harbor_district/harbor_mission.tres` | Уходят вместе с `MissionDefinition` в `mission.toml` | М17 | высокая |
| 7 | Ключ `HUD_HELP` не используется, живой — `HUD_HELP_CONTROLS` (коммит `bdd3a30` правил оба) | `game/localization/strings.csv:11` | Удалить строку и пересобрать перевод | удалить сразу (или М19, где клавиши уходят из `strings.csv`) | высокая |
| 8 | Пустой материал без ссылок: `[resource]` без свойств, ни путь, ни имя нигде не встречаются (в сценах стоит `noble_coat.tres`) | `game/materials/guard_coat.tres` | Удалить | удалить сразу | высокая |
| 9 | Тонкие обёртки в `run_tests.gd`, которые только пересылают вызов в `SceneHelpers` | `game/tests/run_tests.gd:728-741`, `849-855` | Уходят при переезде тестов на GUT | М1, М12 | высокая |
| 10 | GDScript-функции без вызовов: `ArtVariantSwitcher.variant_count`, `PropFixture.get_light` | `game/features/level_kit/art_variant_switcher.gd:36`, `game/features/level_kit/prop_fixture.gd:47` | `variant_count` — удалить при переносе переключателя в отладку. `get_light` оставить: описан в `docs/levels/harbor_district.md` для проверки «игрок на свету» | М18 (`variant_count`), М11г / ADR-0004 (`get_light`) | средняя |
| 11 | Анимации `UAL2_Standard.glb` без ссылок; рабочая библиотека — UAL1 (`guard_visual.gd:11`). В `docs/research/assets.md` описана как запас | `game/assets/third_party/quaternius/universal_animation_library_2/` | Решить при учёте происхождения ассетов: нужна ли | М4 | средняя |
| 12 | Сторонние ассеты без прямых ссылок: причёски и `Female_*` из `universal_base_characters`, часть `fantasy_props_megakit`, `medieval_village_megakit`, `modular_character_outfits_fantasy`, `polyhaven/models/{modular_wooden_pier,wooden_barrels_01,wooden_crate_01}` | `game/assets/third_party/**` | Грузятся по префиксам (`build_harbor_district.gd:16-17`, `art_variant_builder.gd:24`), `grep` их не видит. Перед чисткой — прогон сборщиков с журналом загруженных путей | М4 | низкая |
| 13 | Виды шума строками в GDScript и `BODY_NOISE_KINDS` в ядре (известное, `current_state.md` §5 п. 1) | `ground_state.gd:101,104,107`, `player.gd:289,307`, `guard.gd:120`, `core/noise.rs:80` | Ядро порождает шумы из `NoiseEvent` | М15а | высокая |

## Проверено и оставлено

| Что | Почему остаётся |
|---|---|
| `game/assets/kit_original/kit_original.glb` и текстуры `kit_original_KO_*` | Живые: вариант F (`art/kit_original.tscn`, подключён в `harbor_district.tscn:59`; `kit_original_dresser.gd:21`; `art_variant_builder.gd`). Текстуры тянет сам glb |
| `levels/harbor_district/materials/quay.tres` | Материал выбирается по имени `&"quay"` (`build_harbor_district.gd:79`, `harbor_lighting.gd:47`) |
| Коды состояний без чтения в GDScript: `GAIT_*`, `MODE_*`, `FALL_NONE`, `HINT_NONE`, `OUTCOME_STAND`, `STATE_UNAWARE` | Полные перечисления: убирать часть значений — ломать симметрию |
| `GameConfig.has_archetype`, `StealthDirector.sensor_count` | API для тестов |
| `Pcg32` своими руками (`core/rng.rs`) | Детерминизм и ноль зависимостей; 65 строк |
| Трейт `SpatialQuery` | Две реализации: физика Godot и коробки в тестах |
| Зависимости Rust (`glam`, `serde`, `toml`, `thiserror`, `godot`) | Каждая используется; лишних нет |
| `block.collision_mask = 0` в генераторе гавани | Не слой, а «коробка ничего не сканирует» |
| `tools/cargo.sh`, `tools/blender/facade_kit/run_locked.sh` | Обёртки над общим замком ПК (`tools/heavy.sh`), у каждой свой смысл |

## Итог

Сразу можно удалить два пункта (7, 8) — около 2 строк данных и одного файла. Основной объём лишнего
(пункты 1–6, 9) уходит вместе с шагами миграции, которые и так переписывают эти места: удалять
раньше — делать работу дважды. Зависимостей лишних нет.
