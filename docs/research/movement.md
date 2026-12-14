# Исследование: живое передвижение от первого лица

Дата: 14.12.2026. Стек: Godot 4.7.2 (Jolt), Rust через gdext 0.5.5. Документ — исследование и спецификация,
код проекта не менялся.

Жалоба пользователя: «движение деревянное, нет жизни и динамики». Плюс два бага: телепорт однажды
забросил игрока высоко в воздух; тихое убийство требует «пиксель-хантинга».

## 0. Коротко

- **Рекомендация: писать своё поверх `LocomotionModel`, а алгоритмы переносить из открытых проектов
  с лицензиями MIT/CC0.** Готовые контроллеры для Godot (COGITO, Jeh3no, expressobits, majikayogames,
  Brackeys) — это монолитные `CharacterBody3D` на GDScript с `@export`-константами. Логика у них в
  GDScript, чисел в TOML нет, свои машины состояний несовместимы с нашими `ground/hang/traverse/locked`,
  нет шума и заметности. Встраивание сломало бы все три правила архитектуры. Брать у них стоит формулы
  и приёмы, а не код.
- **Главная причина «деревянности» — не скорость, а камера.** Камера двигается рывками с частотой
  физики (интерполяция физики выключена). Нет покачивания головы, проседания при приземлении,
  изменения FOV на бегу, крена при стрейфе. Присед, подъём на уступ и телепорт идут по линейным
  кривым, а поворот к уступу и к жертве происходит мгновенно. Ступенек нет: бордюр выше 0,1–0,15 м
  останавливает игрока, а забраться можно только на 0,5 м и выше. Нет «времени койота» и буфера прыжка.
- **Баг телепорта:** при прицеле в небо `plan_blink` ставит *ступни* в точку `eye + aim * 12 м`, и
  игрок падает с высоты до ~13,6 м. Тест `blink_into_sky_falls_at_max_range` закрепляет это поведение
  как правильное. Исправление: при прибытии в воздух в точку прицела ставятся *глаза*, а подъём
  ступней ограничен `max_air_rise` (≈ высота прыжка, 1 м). Под точкой ищется пол, к которому игрок
  «доводится». Прицел почти вертикально вверх даёт «телепорт невозможен».
- **Баг тихого убийства:** окно дальности 0,7–1,7 м между ступнями (3D-дистанция, капсулы не дают
  подойти ближе 0,7 м). Нажатие засчитывается только в том кадре, когда условия выполнены: буфера
  ввода нет. Выбор цели не учитывает, куда смотрит игрок. Подсказка мигает на границе. И главное:
  всё окно лежит внутри «чувства спиной» охранника (`peripheral_range = 1.6`). Пока игрок
  подбирается, охранник становится подозрительным и разворачивается, и убийство блокируется.
  Исправление: выбор по конусу взгляда и горизонтальной дистанции до 2,4 м, «магнетизм» (рывок
  игрока в позу за 0,18 с), буфер ввода 0,2 с, «грейс» 0,15 с, гистерезис, проверка стены между
  игроком и жертвой (сейчас её нет: убить можно через забор).
- **Порядок работ:** интерполяция и камера в `_process` → два бага → слой ощущений камеры (Rust
  `view_feel`) → трение, койот и буфер в `locomotion` → ступени → кривые подъёма и телепорта.

---

## 1. Диагноз: почему движение «мёртвое»

| # | Причина | Где в коде | Эффект |
|---|---|---|---|
| 1 | `physics/common/physics_interpolation` выключена, камера — дочерний узел тела | `game/project.godot`, `player.tscn` | На мониторе 120/144 Гц позиция камеры обновляется 60 раз в секунду. Это постоянное мелкое дрожание (judder), его воспринимают как «деревянность». Godot рекомендует включить интерполяцию ([Jitter, stutter and input lag](https://docs.godotengine.org/en/stable/tutorials/rendering/jitter_stutter.html)) |
| 2 | Камера неподвижна относительно тела: нет покачивания головы, покачивания в простое, проседания при приземлении и толчка при прыжке | `first_person_camera.gd` | Нет обратной связи о шагах и весе. Это главная претензия «нет жизни» |
| 3 | FOV меняется только при телепорте | `first_person_camera.gd::kick_fov` | Бег не ощущается быстрее ходьбы |
| 4 | Нет крена при стрейфе и ускорении (есть только крен при выглядывании) | `first_person_camera.gd` | Камера «едет на рельсах» |
| 5 | Высота глаз при приседе меняется линейно (`move_toward`) | `update_view` | Механический переход без смягчения |
| 6 | Разгон и торможение — `move_toward` с постоянным ускорением 45/35 м/с². Ходьба набирается за 0,076 с, остановка с бега — за 0,19 с, без «хвоста» | `locomotion.rs::step` | Резко и одинаково на всех скоростях. Ощущения массы нет |
| 7 | Нет времени койота и буфера прыжка | `locomotion.rs`, `ground_state.gd` | Прыжок «съедается» у края и перед приземлением |
| 8 | Нет подъёма на ступени, `floor_snap_length` по умолчанию 0,1 м | `ground_state.gd`, `player.tscn` | Бордюр 0,2–0,45 м — стена (подъём на уступ начинается с `min_height = 0.5`). При спуске по ступеням тело «летит» |
| 9 | Подъём на уступ — путь из двух отрезков с постоянной скоростью | `player.gd::start_mantle`, `traverse_state.gd` | Робот: строго вверх, строго вперёд |
| 10 | Телепорт — линейная интерполяция за 0,14 с | `traverse_state.gd` | Нет «рывка» в начале и мягкого прибытия |
| 11 | `face_direction()` поворачивает тело мгновенно (вис, тихое убийство) | `player.gd`, `hang_state.gd` | Резкий скачок взгляда |
| 12 | После жёсткого приземления горизонтальная скорость не теряется | `locomotion.rs` | Падение с крыши ощущается так же, как шаг |
| 13 | Нет звука шагов (только шум для ИИ) | — | Половина ощущения шага отсутствует (вне рамок этой спецификации, но важно) |

Хорошее, что уже есть и на что опирается спецификация:

- `LocomotionModel` уже считает `stride_progress`, то есть фазу шага. На ней строится покачивание
  головы, синхронное с шумом шагов.
- `detect_landing` уже знает скорость удара о землю. На ней строится проседание камеры.
- Трейт `SpatialQuery` (луч и проверка «помещается ли капсула») достаточен для подъёма на ступени
  без новых примитивов.

---

## 2. Готовые решения: обзор

Звёзды и даты получены через GitHub API и Codeberg API 14.12.2026.

### 2.1. Контроллеры от первого лица для Godot 4

| Проект | Лицензия | ★ / активность | Что внутри | Что взять | Совместимость с нашей архитектурой |
|---|---|---|---|---|---|
| [COGITO](https://codeberg.org/Phazorknight/Cogito) (Codeberg) | MIT | 78 ★ на Codeberg; 1.2.0 от 10.10.2026, коммиты 12.2026 | Шаблон immersive sim. `cogito_player_advanced.gd` — 2269 строк: ступени (алгоритм из GodotStairs), покачивание головы по состояниям, подъём на уступ, лестницы, звук приземления по скорости | Значения покачивания (ходьба 0,03 при частоте 12, бег 0,05 при 16, присед 0,08 при 8), звук приземления по скорости | **Низкая.** Шаблон проекта, а не модуль: свой инвентарь, сохранения, statecharts. Каталог скилла: «начинайте проект с шаблона, а не встраивайте» |
| [Jeh3no Advanced FPC](https://github.com/Jeh3no/Godot-Advanced-State-Machine-First-Person-Controller) | MIT | 240 ★, коммиты 11.2026 | FSM, каждое состояние — отдельный `.gd`; камера: FOV по состояниям, крен при стрейфе, покачивание (pitch/roll) | Таблица «FOV по состоянию» (бег +10° при базе 90), крен при стрейфе со сглаживанием | Средняя как образец, низкая как код: числа в `@export`, логика в GDScript |
| [expressobits/character-controller](https://github.com/expressobits/character-controller) | MIT | 440 ★, коммиты 3.2026 | Модульные «способности»: присед, спринт, плавание, подъём на ступень (`climb_step_ability_3d.gd`); `head_bob.gd` — покачивание по пройденному пути с интервалом шага, отдельная кривая для прыжка | Покачивание, привязанное к **пройденному расстоянию / длине шага** (а не ко времени) — ровно наш `stride_progress` | Идея «способностей» близка к нашим состояниям, но код в GDScript |
| [majikayogames/SimpleFPSController](https://github.com/majikayogames/SimpleFPSController) | CC0 | 198 ★, коммиты 2.2026 | Source-подобное движение (ускорение, трение, air cap), ступени вверх и вниз через `test_move`, узел `CameraSmooth` сглаживает рывок камеры на ступени | Алгоритм ступеней и сглаживание камеры по Y. Лицензия CC0: можно переносить буквально | Алгоритм переносим в ядро через `SpatialQuery` |
| [Brackeys Proto Controller](https://github.com/Brackeys/brackeys-proto-controller) | CC0 | 466 ★, 1.2025 | Минимальный контроллер в одном скрипте | Ничего нового | В каталоге скилла — `[устарело]` |
| [Whimfoome/godot-FirstPersonStarter](https://github.com/Whimfoome/godot-FirstPersonStarter) | MIT | 1046 ★, 5.2024 (Godot 4.2) | Шаблон: ускорение, сглаженный поворот камеры | — | `[устарело]` по каталогу скилла |
| [eucomoareia/ImmersiveSimGodotController](https://github.com/eucomoareia/ImmersiveSimGodotController) | MIT | 25 ★, 10.2025 | Immersive sim: двери, инвентарь, лестницы | — | Маленький, общего назначения |
| [Btan2/Q_Move](https://github.com/Btan2/Q_Move) | **GPL-3.0** | 129 ★, 2.2024 | Порт движения Quake | Только читать для понимания. Переносить код **нельзя** (GPL) | — |
| [ratmarrow/GoldGdt](https://github.com/ratmarrow/GoldGdt) | MIT | 170 ★, **архив** | Движение GoldSrc | Формулы Accelerate/Friction | Заброшен |
| [DinkeyKing/Improved-KCC](https://github.com/DinkeyKing/Improved-KCC) | MIT | 95 ★, 9.2026 | Своя замена `CharacterBody3D` на GDScript по образцу Jolt `CharacterVirtual`: ступени, правильный floor snap | Описание проблем `CharacterBody3D` | Замена тела — слишком глубокое вмешательство для демо |

### 2.2. Ступени

| Проект | Лицензия | ★ / активность | Подход |
|---|---|---|---|
| [mrezai/GodotStairs](https://github.com/mrezai/GodotStairs) | MIT | 174 ★, 7.2024 | `PhysicsServer3D.body_test_motion`: вверх на высоту ступени (2 пробы), вперёд, вниз. Камера сглаживается в `_process` по `Engine.get_physics_interpolation_fraction()`. Этот алгоритм взят в COGITO |
| [Andicraft/stairs-character](https://github.com/Andicraft/stairs-character) | MIT | 31 ★, 2.2024 | Класс `StairsCharacter` (есть в Asset Library) |
| [majikayogames/godot-character-controller-stairs](https://github.com/majikayogames/godot-character-controller-stairs) | CC0 | 12 ★, 12.2023 | Тот же алгоритм, что в SimpleFPSController |
| [Статья dresswithpockets, «Godot stair stepping»](https://dresswithpockets.github.io/2025/03/19/godot-stair-stepping.html) | — | 3.2025 | Подъём перед `move_and_slide` (горизонтальная проба → вверх → вперёд → вниз), спуск после. С Jolt разделяет горизонтальное и вертикальное движение. Камера: сигнал `stepped(dy)`, смещение камеры по Y гасится экспонентой с затуханием 20 1/с |
| [Godot PR #114447](https://github.com/godotengine/godot/pull/114447) «Add step handling to CharacterBody3D» | MIT | открыт, milestone 4.x | Встроенные ступени (up-forward-down) со сглаживанием. **В 4.7.2 их нет.** Предложение [godot-proposals#2751](https://github.com/godotengine/godot-proposals/issues/2751) открыто, 88 комментариев |

### 2.3. Rust-контроллеры (образцы для ядра)

| Проект | Лицензия | ★ / активность | Что взять |
|---|---|---|---|
| [rapier `KinematicCharacterController`](https://github.com/dimforge/rapier/blob/master/src/control/character_controller.rs) | Apache-2.0 | 6,3 тыс. ★, 11.2026 | `CharacterAutostep { max_height, min_width }`: ступень должна быть не только невысокой, но и достаточно глубокой. Также `snap_to_ground`, `max_slope_climb_angle` |
| [bevy-tnua](https://github.com/idanarye/bevy-tnua) | Apache-2.0 / MIT | 494 ★, 11.2026 | Не зависит от физического движка, «basis + actions» на Rust. Значения по умолчанию: `coyote_time = 0.15`, `input_buffer_time = 0.2`, `acceleration = 60`, `air_acceleration = 20`. Тот же подход, что у нашего ядра: модель считает желаемое, движок исполняет |

### 2.4. Статьи и доклады о «game feel»

| Источник | Что взять |
|---|---|
| Steve Swink, *Game Feel* (2008) | Словарь: отклик, контекст, «полировка» (эффекты, подчёркивающие действие) |
| [Squirrel Eiserloh, «Juicing Your Cameras With Math», GDC 2016](https://gdcvault.com/play/1023146/Math-for-Game-Programmers-Juicing) | Сглаживание камеры, тряска через шум и «травму», независимые от FPS экспоненты |
| Kyle Pittman, «Math for Game Programmers: Building a Better Jump», GDC 2016 | Прыжок, заданный высотой и временем до вершины, а не начальной скоростью. Повышенная гравитация на спуске |
| [Maddy Thorson, «Celeste and Forgiveness»](https://maddythorson.medium.com/celeste-and-forgiveness-97e1b2fb4d3b) | Время койота, буфер прыжка, «прощение» на краях. Та же идея — в магнетизме тихого убийства |
| Valve Developer Community / Source SDK `gamemovement.cpp` (Friction, Accelerate) | Модель «трение + ускорение, пропорциональное целевой скорости»: экспоненциальный хвост торможения, `stopspeed` |
| [Godot docs: Physics interpolation](https://docs.godotengine.org/en/stable/tutorials/physics/interpolation/using_physics_interpolation.html) | Логика в `_physics_process`, камера с mouse-look — `physics_interpolation_mode = OFF` и ручная интерполяция в `_process` по `get_global_transform_interpolated()`. После телепорта — `reset_physics_interpolation()` |
| [Accessibility: Game Accessibility Guidelines](https://gameaccessibilityguidelines.com/) + практика ESO, Roblox-форумы | Покачивание головы и FOV-эффекты должны регулироваться и отключаться: укачивание |
| Dishonored (Arkane): [вики Blink](https://breezewiki.discard.no/dishonored/wiki/Blink), [Edge: «How Arkane granted players mastery of space»](https://www.pressreader.com/australia/edge/20180301/282797831857814) | Телепорт с автоподъёмом на уступ. Вертикальная дальность заметно меньше горизонтальной (её расширяет отдельная способность Agility) `[не проверено: точные числа Arkane не публиковала]` |

---

## 3. Рекомендация: своё поверх `LocomotionModel`

**Решение: не встраивать готовый контроллер. Дописать ядро (`locomotion`, новый `view_feel`,
`traversal`, `takedown`) и тонкий слой показа в `first_person_camera.gd`. Формулы и приёмы взять из
источников выше.**

Почему:

1. **Архитектура.** Все готовые контроллеры держат логику и числа в GDScript (`@export`, `const`).
   У нас правило: числа только в TOML с валидацией в Rust, логика в ядре. Пришлось бы переписать
   их целиком, то есть это та же «своя» работа, только с чужой структурой.
2. **Связь с системами стелса.** Скорость, походка, шаги, приземление и заметность уже идут из
   `LocomotionModel` в шум и восприятие. Чужой контроллер разорвал бы эту цепочку. Покачивание
   головы, построенное на той же `stride_progress`, наоборот, бесплатно синхронизируется с шумом шагов.
3. **Машина состояний.** У нас `ground/hang/traverse/locked` и решатель `TraversalSolver`. У COGITO —
   statecharts, у Jeh3no — свой FSM. Совместить их дороже, чем добавить ощущения к нашим.
4. **Тестируемость.** Перенос формул в Rust даёт приёмку числами в `cargo test`: время разгона,
   глубина проседания, отсутствие застревания на ступени. Готовые контроллеры тестов не имеют.
5. **Лицензии позволяют переносить алгоритмы.** CC0 (majikayogames, Brackeys) и MIT (GodotStairs,
   expressobits, Jeh3no, COGITO) — с указанием источника в комментарии. GPL (Q_Move) — только читать.
6. **Нативные ступени (PR #114447) не вошли в 4.7.2.** Если войдут в 4.8, наш подъём на ступени
   в ядре заменяется одним флагом. Решение в ядре изолировано и легко удаляется.

Что **не** брать: Phantom Camera. Она сильна для камер от третьего лица и кат-сцен, а для FP нам
нужны только смещения головы. Аддон добавил бы зависимость 0.x с меняющимся API.

---

## 4. Баг: телепорт выбрасывает высоко в воздух

### 4.1. Диагноз

`rust/crates/stealth_core/src/traversal.rs::plan_blink`:

```rust
let end = eye + aim * rules.blink.max_range;          // 12 м по прицелу
let plan = match world.cast_ray(eye, end) {
    None => settle(world, rules, end, eye)?,          // небо: цель = конец луча
    ...
```

`settle` → `fit_or_back_off` находит, что капсула в воздухе помещается, и возвращает `spot = end`.
Луч к полу длиной `ground_snap_distance = 1.0` ничего не находит, исход `Fall`, `feet = spot`.

- В точку прицела ставятся **ступни**, а не глаза. Глаза окажутся ещё на 1,62 м выше.
- Прицел вертикально вверх: ступни на `1,62 + 12 = 13,6 м`. Падение даёт удар
  `√(2·9,8·13,6) ≈ 16,3 м/с`, шум приземления — максимальные 15 м.
- Прицел на 45° вверх: ступни на ~10,1 м.
- Тот же эффект в двух других ветках. Потолок высокого зала: `below = hit - (height + skin)`, игрок
  висит под потолком и падает. Стена: `plan_wall` при неудаче зовёт `settle(at_wall)` на высоте
  точки попадания. Прицел в 10-метровую стену на высоте 9 м — падение с 9 м.
- Тест `blink_into_sky_falls_at_max_range` закрепляет поведение как правильное.

Траектория в `traverse_state.gd` линейная, после неё `_land()` обнуляет скорость. Игрок «взлетает»
за 0,14 с и падает с полной высоты.

### 4.2. Правильный дизайн

Принципы:

1. **Подъём есть только туда, где можно встать или повиснуть.** Исходы `Stand` и `Hang` (крыша,
   уступ) поднимают на любую высоту в пределах `max_range` и правил уступов: это и есть смысл
   телепорта.
2. **Прибытие в воздух не поднимает выше прыжка.** Для исхода `Fall` ступни не выше
   `feet.y + max_air_rise`. `max_air_rise = 1.0` ≈ вершина прыжка (`4,6² / (2·9,8) = 1,08 м`).
   Телепорт в пустоту — это «прыжок вдаль», а не катапульта.
3. **В воздухе в точку прицела ставятся глаза.** `air_feet = P(t) − eye_offset`, где
   `eye_offset = eye − feet` (передаётся из Godot, учитывает присед). Прицел горизонтально над
   пропастью переносит на той же высоте, как и ожидает игрок.
4. **Доводка к полу.** Из точки в воздухе луч вниз длиной `air_ground_probe = 2.0`. Если пол найден и
   капсула помещается, исход `Stand` на полу. Так прыжок с крыши «к земле» прощает неточный прицел.
5. **Почти вертикальный прицел — телепорт невозможен.** Из (2) и (3): при `aim.y > 0` луч
   укорачивается до `t ≤ max_air_rise / aim.y`. Вертикально вверх это `t ≤ 1` м, горизонтального
   смещения нет, срабатывает `min_range`, план `None`, метка скрыта. При 30° вверх: `t ≤ 2`,
   смещение 1,73 м, подъём 1 м. При 10°: смещение 5,7 м.
6. **Метка честно показывает падение.** Для `Fall` метка рисуется в точке приземления (луч вниз до
   `fall_preview_distance`), а `BlinkPlanView.fall_height` позволяет показать высоту падения или
   предупреждение.

Алгоритм `plan_blink` (новый):

```text
aim = normalize(aim); eye_offset = eye - feet
hit = cast_ray(eye, eye + aim * max_range)
plan = match hit:
    floor  -> settle(hit.point)                       // как сейчас
    wall   -> plan_wall(...)                          // Stand/Hang как сейчас; при неудаче — air_arrival(точка у стены)
    ceiling-> air_arrival(hit.point)                  // вместо "встать под потолком на его высоте"
    none   -> air_arrival(eye + aim * max_range)
air_arrival(p):
    t_cap = if aim.y > 0 { max_air_rise / aim.y } else { ∞ }
    p = eye + aim * min(|p - eye|, t_cap)             // укоротить по лучу
    feet_air = p - eye_offset
    feet_air.y = min(feet_air.y, feet.y + max_air_rise)   // страховка для веток стены/потолка
    spot = fit_or_back_off(feet_air)
    floor = cast_ray(spot + skin, spot - air_ground_probe), нормаль-пол, тело помещается
    -> floor ? Stand(floor) : Fall(spot, marker = точка падения, fall_height)
return plan if |plan.feet - feet| >= min_range
```

Инвариант для property-теста: **для любого прицела, если исход `Fall`, то
`plan.feet.y ≤ feet.y + max_air_rise + 1e-3`.**

Сопутствующее: `TraversalSolver.plan_blink` в gdext вызывает `rules(&tuning, false)` — тело всегда
стоячее, даже в приседе. Это верно: после рывка игрок встаёт. Но `eye_offset` нужно брать
фактический (передаётся из Godot как разница `eye - feet`).

---

## 5. Баг: тихое убийство требует «пиксель-хантинга»

### 5.1. Диагноз

`takedown.rs::evaluate`, `takedown_ability.gd::_find_candidate`, `guard.gd::can_be_taken_down_from`,
`abilities.toml [takedown]`:

1. **Узкое окно дальности.** `attacker.distance(victim) ≤ 1.7` — 3D-дистанция между **ступнями**.
   Капсулы игрока и охранника по 0,35 м, ближе 0,7 м не подойти. Рабочая полоса — 1 м. Камера
   «видит» спину охранника с 2,5 м и обещает досягаемость, правило её не даёт. Перепад высоты
   (ступенька, рампа) тоже съедает дистанцию.
2. **Окно внутри «чувства спиной».** `perception.toml`: `peripheral_range = 1.6`,
   `peripheral_gain = 0.7`. Почти вся полоса 0,7–1,7 м — зона, где охранник «чувствует» игрока под
   любым углом. Стоя (заметность 1,0) он доходит до подозрения (0,2) за ~0,3 с, в приседе (0,5) — за
   ~0,6 с. Подозрительный охранник поворачивается на звук или касание (`turn_speed_deg = 300`). Пока
   игрок «ловит пиксель», жертва разворачивается, и срабатывает `NotBehind`. Ходьба (радиус шума
   3,5 м) делает то же самое ещё раньше.
3. **Нет буфера ввода.** `interact_pressed` проверяется в том же кадре, что и условия. Нажатие за
   50 мс до входа в окно теряется.
4. **Нет гистерезиса.** На границе 1,7 м или угла 70° подсказка мигает каждый кадр.
5. **Выбор не учитывает взгляд.** Берётся ближайший охранник по ступням. Игрок может смотреть на
   одного, а подсказка относится к другому, в том числе за спиной игрока.
6. **Нет проверки препятствия.** Между игроком и жертвой не пускается луч, убить можно через тонкий
   забор или стену.
7. **Нет обратной связи о причине.** `TakedownBlock` (`TooFar`, `NotBehind`, `VictimAlerted`)
   вычисляется, но в HUD не показывается.
8. **Резкий поворот.** `face_direction()` мгновенно поворачивает тело к жертве.

### 5.2. Дизайн «прощающего» тихого убийства

1. **Выбор по конусу взгляда.** Кандидаты: горизонтальная дистанция до ступней жертвы
   ≤ `engage_distance = 2.4` (за пределами `peripheral_range`), перепад высоты ≤ `max_height_delta = 0.7`,
   угол между горизонтальным взглядом камеры и направлением на грудь жертвы ≤ `aim_half_angle_deg = 40`.
   Оценка `score = aim_score_weight · angle / aim_half_angle + distance_score_weight · dist / engage_distance`,
   берётся минимальная.
2. **Щедрый угол «со спины».** `behind_half_angle_deg = 100`: игрок должен быть не ближе 80° к
   направлению взгляда охранника. Это шире конуса зрения (`near_half_angle_deg = 50`) с запасом 30°.
   Состояние жертвы (`Unaware`, `Suspicious`) по-прежнему решает главное.
3. **Видимость.** Луч от груди игрока к груди жертвы не должен задевать геометрию
   (`SpatialQuery::cast_ray`, маска геометрии).
4. **Магнетизм.** По нажатию игрок за `snap_time = 0.18` с перемещается в позу
   `pose_feet = victim_feet + flat(player_feet − victim_feet).normalize() · pose_distance` (0,9 м —
   вдоль линии подхода). Тело в позе должно помещаться (`body_fits`), иначе кандидат отклоняется.
   Поворот к жертве плавный, за то же время. Путь проходит через `traverse_state` (готов) с
   ease-out кривой.
5. **Буфер ввода.** Нажатие помнится `input_buffer_time = 0.2` с. Если в этот срок появился
   кандидат, убийство выполняется.
6. **Грейс (койот для убийства).** Кандидат остаётся допустимым ещё `grace_time = 0.15` с после
   потери геометрических условий (охранник начал поворот). Состояние `Alerted` отменяет его сразу.
7. **Гистерезис.** Текущий кандидат меняется на другого, только если оценка лучше на
   `switch_margin = 0.2`.
8. **Подсказка причины.** Если охранник в конусе взгляда и в `engage_distance`, но блокирован,
   HUD показывает `HUD_PROMPT_TAKEDOWN_NOT_BEHIND` или `HUD_PROMPT_TAKEDOWN_ALERTED` (тусклая
   подсказка без клавиши).
9. **Логика в ядре.** Отбор, оценка, буфер, грейс, гистерезис и поза — в `takedown.rs`
   (`TakedownAssist`). GDScript передаёт снимки охранников и исполняет результат.

---

## 6. Спецификация реализации

### 6.0. Этап 0: интерполяция физики и камера в `_process`

Самый дешёвый и самый заметный выигрыш. Делается первым и отдельно.

- `game/project.godot`: `[physics] common/physics_interpolation=true`. Тики остаются 60.
- `player.tscn`: у `Camera3D` поставить `top_level = true` и `physics_interpolation_mode = OFF`.
  Узлы `Head` и `Lean` остаются для геймплея: точка глаз, прицел, выглядывание.
- `first_person_camera.gd`: новая функция `_process(delta)` собирает трансформ камеры каждый кадр.
  - Начало: `head.get_global_transform_interpolated().origin`, плюс смещение выглядывания и смещение
    ощущений из `ViewFeel`. Смещение ощущений интерполируется между двумя последними физическими
    кадрами по `Engine.get_physics_interpolation_fraction()`.
  - Базис: рыскание из **текущего** `player.global_rotation.y` (мышь применяется мгновенно, без
    задержки на тик), тангаж `_pitch` + тангаж ощущений, крен выглядывания + крен ощущений.
  - FOV: `fov_deg + feel.fov_add + blink_kick`.
- **Геймплей не видит ощущений.** `eye_position()` и `aim_direction()` для телепорта и тихого
  убийства берут неинтерполированный `Head` без покачивания (рыскание тела × тангаж). Метка телепорта
  не дрожит в такт шагам, решения детерминированы.
- После внешних перемещений (рестарт F9, спавн) вызывать `player.reset_physics_interpolation()`.
  `traverse_state` двигает тело в `_physics_process`, сброс не нужен.
- Твин в `guard.gd::_collapse` двигает `_visual`. С интерполяцией он должен работать в физическом
  кадре: `tween.set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)`. То же для `kick_fov` в камере.

### 6.1. TOML: новые и изменённые поля

Все поля обязательны (`deny_unknown_fields`). Значения — стартовые. Рядом — правила валидатора.

#### `game/data/tuning/player.toml`

```toml
[locomotion]
walk_speed = 3.4
run_speed = 6.6
crouch_speed = 2.1
# УДАЛЕНЫ: ground_acceleration, ground_deceleration (смена модели, не тихая смена смысла)
ground_accel_rate = 12.0      # Source-модель: прибавка скорости за секунду = rate × целевая скорость
ground_friction = 8.0         # 1/с: на земле скорость теряет max(скорость, stop_speed) × friction × dt
stop_speed = 1.5              # м/с: ниже этого трение действует как постоянное торможение (короткий хвост)
air_acceleration = 6.0        # м/с², как было
jump_velocity = 4.6
max_fall_speed = 40.0
coyote_time = 0.12            # с: прыжок разрешён после схода с края
jump_buffer_time = 0.15       # с: нажатие до касания земли засчитывается при приземлении
landing_brake_min_impact = 5.5 # м/с: удар сильнее — теряется часть горизонтальной скорости
landing_brake = 0.4           # доля горизонтальной скорости, теряемая при таком ударе

[steps]
max_height = 0.4              # автоподъём на ступень не выше этого
min_depth = 0.12              # площадка ступени не мельче этого (как rapier min_width)
probe_ahead = 0.1             # насколько перед капсулой искать верх ступени
snap_down = 0.45              # floor_snap_length: прилипание при спуске по ступеням

[camera]
fov_deg = 85.0
mouse_sensitivity = 0.0022
pitch_limit_deg = 85.0
lean_distance = 0.5
lean_roll_deg = 10.0
lean_speed = 10.0
snap_turn_time = 0.12         # плавный поворот тела к уступу и жертве вместо мгновенного

[view]                        # слой ощущений камеры (только показ, на геймплей не влияет)
walk_bob_vertical = 0.03      # м, провал в момент шага
walk_bob_lateral = 0.018      # м, боковое раскачивание (цикл — два шага)
walk_bob_roll_deg = 0.4
run_bob_vertical = 0.05
run_bob_lateral = 0.03
run_bob_roll_deg = 0.8
sneak_bob_vertical = 0.02
sneak_bob_lateral = 0.026     # крадущийся шаг раскачивается в стороны сильнее
sneak_bob_roll_deg = 0.5
bob_blend_rate = 8.0          # 1/с, плавное появление и исчезновение покачивания
idle_sway = 0.004             # м, «дыхание» в покое
idle_sway_hz = 0.22
landing_min_impact = 2.0      # м/с, слабее — без проседания
landing_dip_per_impact = 0.015 # м проседания на 1 м/с удара
landing_dip_max = 0.18
landing_pitch_per_impact_deg = 0.35
landing_pitch_max_deg = 4.0
landing_spring_hz = 2.8       # пружина проседания: собственная частота
landing_damping = 0.65        # коэффициент затухания, строго 0 < ζ < 1 (лёгкий отскок)
jump_dip = 0.025              # м, толчок вниз при отрыве
hang_catch_dip = 0.06         # м, «повис на руках»
step_smoothing_rate = 18.0    # 1/с, гашение рывка камеры на ступени
step_smoothing_min = 0.03     # м, меньшие скачки по Y не сглаживаются
run_fov_add_deg = 6.0         # при полной скорости бега
crouch_fov_add_deg = -2.0
fov_rate = 5.0                # 1/с
strafe_roll_deg = 1.2         # крен при стрейфе со скоростью ходьбы
tilt_rate = 8.0               # 1/с
```

Правила `validate()`:

- `positive`: `ground_accel_rate`, `ground_friction`, `stop_speed`, `steps.*`, все `*_rate`, `*_hz`,
  `snap_turn_time`. Неотрицательные: все амплитуды, `coyote_time`, `jump_buffer_time`, `landing_*`.
- `0 < landing_brake < 1`, `0 < landing_damping < 1` (формула импульса рассчитана на недодемпфированную
  пружину).
- `ground_accel_rate > ground_friction`: иначе целевая скорость не достигается (на скорости `w` за
  секунду прибавляется `rate·w`, а трение отнимает `friction·w`).
- Перекрёстные (`validate_cross_references`): `steps.max_height < abilities.mantle.min_height`
  (между ступенью и уступом нет «ничьей» зоны больше прыжка: `mantle.min_height − steps.max_height ≤
  jump_velocity² / (2·g)`), `steps.snap_down ≥ steps.max_height`.

#### `game/data/tuning/abilities.toml`

```toml
[blink]
max_range = 12.0
min_range = 1.0
cooldown = 0.5
travel_time = 0.14
travel_ease_power = 3.0       # ease-out: 1 − (1 − t)^p, рывок в начале, мягкое прибытие
fov_kick_deg = 10.0
ground_snap_distance = 1.0
climb_allowance = 1.2
backoff_step = 0.25
max_backoff_steps = 16
max_air_rise = 1.0            # НОВОЕ: прибытие в воздух не поднимает ступни выше этого
air_ground_probe = 2.0        # НОВОЕ: из воздуха ищем пол вниз на это расстояние и встаём на него
fall_preview_distance = 25.0  # НОВОЕ: как далеко вниз искать точку падения для метки

[mantle]
forward_reach = 0.7
min_height = 0.5
max_height = 2.0
duration = 0.32
from_hang_duration = 0.45
rise_fraction = 0.55          # НОВОЕ: доля времени на подъём, остальное — шаг вперёд
rise_ease_power = 2.5         # НОВОЕ: ease-out подъёма
clearance = 0.06              # НОВОЕ: запас над кромкой, чтобы капсула не цепляла край
pitch_nod_deg = 5.0           # НОВОЕ: кивок камеры вниз на вершине подъёма

[takedown]
# УДАЛЕНО: max_distance (смысл меняется на горизонтальную дальность выбора)
engage_distance = 2.4         # горизонтальная дальность выбора и подсказки
max_height_delta = 0.7
behind_half_angle_deg = 100.0
aim_half_angle_deg = 40.0     # жертва в этом конусе от горизонтального взгляда
aim_score_weight = 1.0
distance_score_weight = 1.0
switch_margin = 0.2
input_buffer_time = 0.2
grace_time = 0.15
pose_distance = 0.9           # где встаёт игрок: от центра жертвы вдоль линии подхода
snap_time = 0.18
duration = 1.1
allowed_states = ["unaware", "suspicious"]
```

Правила: `max_air_rise ≥ 0`, `air_ground_probe ≥ ground_snap_distance`, `travel_ease_power ≥ 1`,
`0 < rise_fraction < 1`, `0 < behind_half_angle_deg ≤ 180`, `0 < aim_half_angle_deg ≤ 90`,
`pose_distance < engage_distance`. Перекрёстное: `pose_distance ≥ 2 · player.body.radius +
ledge.surface_skin`. Радиус охранника — данные сцены, его проверяет интеграционный тест.

### 6.2. Rust: `stealth_core`

#### `config.rs`

- `LocomotionTuning`: поля из 6.1. Новые структуры `StepTuning` (`player.steps`) и `ViewTuning`
  (`player.view`). `CameraTuning.snap_turn_time`.
- `BlinkTuning`, `MantleTuning`, `TakedownTuning` — новые поля, у `TakedownTuning` удалён
  `max_distance`.
- Правила валидатора из 6.1. Тест: поставляемые TOML загружаются и проходят валидацию (как сейчас).

#### `locomotion.rs`

Изменения в `LocomotionModel::step`:

1. **Трение и ускорение (Source-модель).** Отдельные функции `apply_friction(h, l, dt)` и
   `accelerate(h, wish_dir, wish_speed, rate, dt)`:
   ```text
   на земле и не в кадре прыжка:
       drop = max(|h|, stop_speed) * ground_friction * dt
       h *= max(|h| - drop, 0) / |h|
   current = h · wish_dir
   add = wish_speed - current
   если add > 0: h += wish_dir * min(ground_accel_rate * wish_speed * dt, add)
   в воздухе: как сейчас, move_toward с air_acceleration
   ```
   Ожидаемые времена при 60 Гц (посчитаны симуляцией): 90 % скорости ходьбы и бега — ~0,12 с,
   приседа — ~0,13 с. Остановка с ходьбы — ~0,23 с, с бега — ~0,30 с (было 0,10 и 0,19 с без хвоста).
2. **Время койота.** Поле `time_since_floor`. Прыжок разрешён при `on_floor || time_since_floor ≤
   coyote_time` и только если с момента схода не было прыжка (`coyote_spent`).
3. **Буфер прыжка.** Поле `jump_buffer_left`: при `input.jump` = `jump_buffer_time`, уменьшается на
   `dt`. Прыжок срабатывает, когда `jump_buffer_left > 0` и прыжок разрешён. После прыжка буфер
   обнуляется.
4. **Торможение при приземлении.** Если `landed && impact ≥ landing_brake_min_impact`,
   горизонтальная скорость умножается на `1 − landing_brake`.
5. **Фаза шага для показа.** `LocomotionStep` получает поля:
   - `stride_phase: f32` ∈ [0, 1) = `stride_progress / stride` текущей походки;
   - `stride_parity: bool` — меняется на каждом шаге (левая или правая нога);
   - `landing_impact: Option<f32>` — скорость удара (сейчас наружу отдаётся только радиус шума);
   - `jumped` уже есть.
   Шаг с шумом и переход фазы через 1 происходят **в одном кадре** — по построению, из того же
   `advance_stride`.
6. **`reset_motion`** сбрасывает новые поля (`time_since_floor`, буфер, фазу).

#### Новый модуль `view_feel.rs`

Чистая модель «как должна сместиться камера», без Godot. Работает с фиксированным шагом
физического кадра. Камера интерполирует две последние позы.

```rust
pub struct ViewFeelInput {
    pub gait: Gait, pub on_floor: bool, pub crouching: bool,
    pub horizontal_speed: f32, pub local_velocity: Vec3,   // в осях тела: x — вправо
    pub stride_phase: f32, pub stride_parity: bool,
    pub landing_impact: Option<f32>, pub jumped: bool,
    pub vertical_snap: f32,      // скачок тела по Y от ступени или прилипания (из Godot)
    pub event: Option<ViewEvent>,// HangCatch, MantleNod{progress}, BlinkArrive
}
pub struct ViewPose { pub offset: Vec3, pub pitch: f32, pub roll: f32, pub fov_add: f32, pub eye_height: f32 }
pub struct ViewFeel { /* веса, пружины, время, высота глаз */ }
impl ViewFeel { pub fn step(&mut self, t: &PlayerTuning, input: &ViewFeelInput, dt: f32) -> ViewPose }
```

Формулы (`A_v`, `A_l`, `R` — амплитуды текущей походки из `[view]`; `φ` — `stride_phase`;
`p` — 0 или 1 по `stride_parity`):

- **Вес покачивания:** цель `w* = clamp(speed / gait_speed, 0, 1)` на земле при движении, иначе 0.
  Сглаживание `w += (w* − w)(1 − e^{−bob_blend_rate·dt})`.
- **Вертикаль:** `y = −A_v · w · (1 + cos 2πφ) / 2`. Нижняя точка при `φ = 0`, то есть в момент
  шага и шума.
- **Бок и крен:** `x = A_l · w · sin(π(φ + p))`, `roll = R · w · sin(π(φ + p))`. Один цикл на два шага.
- **Дыхание:** `y += idle_sway · (1 − w) · sin(2π · idle_sway_hz · t)`.
- **Проседание при приземлении** — недодемпфированная пружина `(x, v)` по Y и вторая по тангажу.
  `ω = 2π · landing_spring_hz`, `ζ = landing_damping`, `ω_d = ω√(1−ζ²)`. Шаг полунеявным Эйлером
  с внутренними подшагами ≤ 1/240 с:
  `a = −ω²x − 2ζωv; v += a·dt; x += v·dt`.
  Глубина `d = min(landing_dip_per_impact · impact, landing_dip_max)` при `impact ≥ landing_min_impact`.
  Импульс, дающий пик ровно `d`: `t* = atan(√(1−ζ²)/ζ) / ω_d`, `v₀ = −d · ω · e^{ζ ω t*}`. При
  ζ = 0,65 и 2,8 Гц дно через ~0,09 с, перелёт ~7 %.
  Тангаж: та же формула с `landing_pitch_per_impact_deg` и потолком `landing_pitch_max_deg`.
  `jump_dip` и `hang_catch_dip` — импульсы в ту же пружину.
- **Ступени:** `snap_offset −= vertical_snap` при `|vertical_snap| ≥ step_smoothing_min`, затем
  `snap_offset *= e^{−step_smoothing_rate·dt}`. Камера едет плавно, тело уже на ступени.
- **FOV:** цель `run_fov_add_deg · clamp((speed − walk)/(run − walk), 0, 1) + (crouching ?
  crouch_fov_add_deg : 0)`, сглаживание экспонентой с `fov_rate`. Зависит от фактической скорости,
  а не от кнопки: упёрся в стену на бегу — FOV не растёт.
- **Крен при стрейфе:** цель `−strafe_roll_deg · clamp(local_velocity.x / walk_speed, −1, 1)`,
  сглаживание с `tilt_rate`.
- **Высота глаз:** переход между стойками по smoothstep `3s² − 2s³` за `body.stance_transition_time`
  вместо линейного `move_toward`.
- **Кивок при подъёме на уступ:** `pitch += −pitch_nod_deg · sin(π · progress)`.

#### `traversal.rs`

1. **`plan_blink`** — алгоритм из 4.2. Новые параметры: `eye_offset` берётся как `eye − feet`
   (сигнатура не меняется). Новое поле `BlinkPlan.fall_height: f32`, а `marker` для `Fall` — точка
   падения.
2. **Подъём на ступень** — новая функция на существующих примитивах `SpatialQuery`:
   ```rust
   pub struct StepUp { pub rise: f32 }
   pub fn plan_step_up(world, rules: &TraversalRules, steps: &StepTuning,
                       feet: Vec3, horizontal_motion: Vec3) -> Option<StepUp>
   ```
   ```text
   dir = normalize(flat(motion)); если |motion| ≈ 0 → None
   для трёх точек: центр и ±0,7·radius вбок:
       probe = feet + dir * (radius + probe_ahead) + side + Y * (max_height + skin)
       top = cast_ray(probe, probe - Y * (max_height + skin))
       нужна поверхность-пол (normal.y ≥ floor_min_normal_y), rise = top.y - feet.y ∈ (skin*2, max_height]
   rise = максимум найденных
   глубина: cast_ray вниз в точке probe + dir * min_depth тоже даёт пол на той же высоте (±skin)
   свобода: body_fits(feet + motion + Y*(rise + skin)) и body_fits(feet + Y*(rise + skin))  // нет потолка
   → Some(StepUp { rise })
   ```
   Спуск отдаётся движку: `floor_snap_length = steps.snap_down` (см. 6.4).
3. **Подъём на уступ — кривая.** `pub fn mantle_point(start, ledge, mantle, progress) -> Vec3`.
   Подъём до `top_feet.y + clearance` идёт за `rise_fraction` по ease-out `1 − (1−s)^rise_ease_power`,
   затем горизонталь до `top_feet` по smoothstep с опусканием на `clearance`. Godot только сэмплирует.
4. **Телепорт — кривая.** `pub fn blink_point(from, to, blink, progress) -> Vec3` с ease-out
   `travel_ease_power`.

Тесты: `blink_into_sky_falls_at_max_range` **заменить** (см. 7.1). `blink_low_on_tall_wall_falls_beside_it`
переименовать в `blink_low_on_tall_wall_stands_at_its_base`: глаза в точке попадания, ступни у пола,
исход `Stand`.

#### `takedown.rs`

- `evaluate()` остаётся для кодов причин, но дистанция в нём горизонтальная плюс
  `max_height_delta`, а угол — `behind_half_angle_deg`.
- Новое:
  ```rust
  pub struct Attacker { pub feet: Vec3, pub chest: Vec3, pub look: Vec3 }
  pub struct Victim  { pub feet: Vec3, pub chest: Vec3, pub forward: Vec3, pub state: AwarenessState }
  pub struct TakedownPlan { pub index: usize, pub pose_feet: Vec3, pub face: Vec3 }
  pub enum TakedownHint { None, Ready(usize), Blocked(usize, TakedownBlock) }

  pub fn select(world: &impl SpatialQuery, t: &TakedownTuning, body: BodyShape,
                a: &Attacker, victims: &[Victim]) -> (Option<(usize, f32 /*score*/)>, TakedownHint)

  pub struct TakedownAssist { current: Option<usize>, grace_left: f32, buffer_left: f32 }
  impl TakedownAssist {
      /// Возвращает план, если пора выполнять (буфер + кандидат).
      pub fn step(&mut self, world, t, body, a, victims, pressed: bool, dt: f32)
          -> (TakedownHint, Option<TakedownPlan>)
  }
  ```
  `select` проверяет состояние, горизонтальную дальность, перепад, угол «со спины», конус взгляда,
  луч грудь → грудь и `body_fits(pose_feet)`. `TakedownAssist` добавляет гистерезис
  (`switch_margin`), грейс (`grace_time`; `Alerted` обрывает сразу) и буфер (`input_buffer_time`).

### 6.3. Rust: `stealth_godot` (тонкий слой)

- `config.rs`: виды `StepTuningView` (`snap_down`, `max_height`), в `CameraTuningView` добавить
  `snap_turn_time`, в `BlinkTuningView` — `travel_ease_power`, в `MantleTuningView` — новые поля.
  `ViewTuning` в GDScript не нужен: им пользуется только Rust-класс `ViewFeel`.
- `actors.rs`, `PlayerMotor`: `#[func] stride_phase()`, `stride_parity()`, `landing_impact()`.
  Метод `step` не меняется: койот и буфер живут внутри модели, а `jump` = «нажато в этом кадре».
- `actors.rs`, новый `ViewFeel` (`RefCounted`): `create(config)`,
  `step(motor: Gd<PlayerMotor>, local_velocity, vertical_snap, event_code, event_value, delta)`,
  геттеры `offset()`, `pitch()`, `roll()`, `fov_add()`, `eye_height()`. Коды событий — `#[constant]`
  (`EVENT_HANG_CATCH`, `EVENT_MANTLE`, `EVENT_BLINK_ARRIVE`).
- `traversal.rs`, `TraversalSolver`: `plan_step_up(world, feet, motion, crouching, exclude) -> float`
  (0 — ступени нет), `mantle_point(start, ledge, progress)`, `blink_point(from, to, progress)`.
  `BlinkPlanView.fall_height`.
- Новый `TakedownSolver` (`RefCounted`, по образцу `TraversalSolver`, держит `GodotSpace` и
  `TakedownAssist`). `step(world, attacker_feet, attacker_chest, look, victims_feet:
  PackedVector3Array, victims_chest, victims_forward, victims_state: PackedInt32Array, pressed,
  delta, exclude)`. Геттеры: `hint_kind()`, `hint_index()`, `hint_block()`, `has_plan()`,
  `plan_index()`, `plan_pose()`, `plan_face()`. `StealthRules.takedown_block` остаётся для тестов.

### 6.4. GDScript и сцены

| Файл | Изменения |
|---|---|
| `project.godot` | `physics/common/physics_interpolation=true` |
| `player.tscn` | `Camera3D`: `top_level = true`, `physics_interpolation_mode = 2` (OFF). Значения тела не трогать: перезаписываются из TOML |
| `player.gd` | `_apply_tuning`: `floor_snap_length = steps.snap_down`, `floor_max_angle = acos(ledge.floor_min_normal_y)` (одна правда о «что такое пол»), `floor_constant_speed = true`. Владеет `view_feel: ViewFeel`. `face_direction()` заменить на `turn_towards(direction, snap_turn_time)`: твин рыскания в физическом кадре. `start_mantle` и `start_blink` передают в `traverse_state` функцию-сэмплер (`TraversalSolver.mantle_point` / `blink_point`), а не ломаную. `start_takedown(guard, pose, face)`: traverse к `pose` за `snap_time`, поворот, затем `locked_state`. Событие `EVENT_BLINK_ARRIVE` для `ViewFeel` в `_finish_blink` |
| `first_person_camera.gd` | Новая `_process` (см. 6.0). Хранит две последние `ViewPose` (prev и curr) и интерполирует их. `update_view` (физика) больше не двигает узлы напрямую, а только обновляет выглядывание и позы. Высота глаз из `ViewFeel.eye_height()`. `kick_fov` — твин в физическом кадре, складывается с `fov_add`. `eye_position()`/`aim_direction()` — без ощущений |
| `states/ground_state.gd` | Перед `move_and_slide`: если на земле (или в койот-окне) и `velocity.y ≤ 0`, то `rise = traversal.plan_step_up(...)`; при `rise > 0` поднять `global_position.y += rise`. После `move_and_slide`: `vertical_snap` = фактический Δy − `velocity.y·delta` при `on_floor` до и после. Затем `view_feel.step(...)` |
| `states/traverse_state.gd` | Принимает `Callable` сэмплер `progress → позиция` вместо ломаной. Передаёт прогресс в `ViewFeel` (событие кивка при подъёме) |
| `states/hang_state.gd` | `enter()`: `turn_towards(-wall_normal)` вместо мгновенного поворота, событие `EVENT_HANG_CATCH` |
| `states/locked_state.gd` | Без изменений (поза и поворот делаются до входа) |
| `blink_ability.gd` | Без изменений логики. Подсказка о высоте падения берётся из `plan.fall_height` (опционально) |
| `blink_marker.gd` | Для `Fall` — метка в точке падения. Цвет, как сейчас, задаётся в сцене |
| `takedown_ability.gd` | Вместо `_find_candidate`: собрать снимки живых охранников, вызвать `TakedownSolver.step(...)`. `candidate` = охранник из `hint_index` при `Ready`. При плане — `player.start_takedown(guard, pose, face)`. Наружу отдавать `hint` для HUD |
| `guard.gd` | Геттеры для снимка: `chest_position()`, `awareness_code()`. `can_be_taken_down_from()` оставить для тестов. Твин `_collapse` перевести в физический режим |
| HUD | Ключи `HUD_PROMPT_TAKEDOWN_NOT_BEHIND`, `HUD_PROMPT_TAKEDOWN_ALERTED` в локализации (ru, en) |
| Настройки игрока (не TOML баланса) | `head_bob_scale` 0..1 и флажок `fov_effects`: доступность и укачивание. Множитель применяется в камере к `offset`/`roll` и `fov_add` |

### 6.5. Порядок этапов

1. **Интерполяция и камера в `_process`** (6.0). Проверка: тесты зелёные, ручной прогон на 144 Гц.
2. **Баг телепорта** (`traversal.rs` + TOML + тесты).
3. **Тихое убийство** (`takedown.rs` + `TakedownSolver` + `takedown_ability.gd` + HUD).
4. **`view_feel.rs`** + `ViewFeel` + камера: покачивание, проседание, FOV, крен, высота глаз.
5. **Трение, койот, буфер, торможение при приземлении** (`locomotion.rs`).
6. **Ступени** (`plan_step_up`, `floor_snap_length`, сглаживание камеры). Тестовая лестница в уровне
   (сейчас ступеней нет нигде) и в `BoxWorld`.
7. **Кривые подъёма и телепорта, плавные повороты.**

Каждый этап — отдельная ветка: тест, код, `cargo test`, `cargo clippy -- -D warnings`, проверка
скриптов, `run_tests.gd`, ревью.

---

## 7. Критерии приёмки (без человека)

### 7.1. `cargo test` (ядро, dt = 1/60, поставляемые TOML)

**Передвижение**

- Разгон с места до 90 % скорости ходьбы — 0,08–0,16 с; бега — 0,08–0,16 с.
- Остановка (скорость < 0,01) с ходьбы — 0,18–0,28 с; с бега — 0,24–0,36 с. Скорость при торможении
  убывает монотонно.
- Установившаяся скорость равна `walk/run/crouch_speed` ± 1e-3 (существующие тесты остаются).
- Койот: сход с края, нажатие через 0,10 с → `jumped`; через 0,20 с → нет. После прыжка в
  койот-окне повторный прыжок в воздухе невозможен.
- Буфер: нажатие за 0,10 с до касания → прыжок в кадре приземления; за 0,25 с → нет.
- Удар ≥ `landing_brake_min_impact` → горизонтальная скорость в кадре приземления × (1 − 0,4) ± 1e-3.
- Шаг с шумом (`footstep_radius.is_some()`) ⇔ `stride_phase` в этом кадре перешла через 1.
  Проверяется на 10 с ходьбы, бега и приседа.

**Ощущения камеры (`view_feel`)**

- Устойчивая ходьба: размах вертикального покачивания = `walk_bob_vertical` ± 5 %, бокового =
  `walk_bob_lateral` ± 5 %. Бег и присед — их амплитуды.
- Нижняя точка вертикали совпадает с кадром шага (± 1 кадр).
- Остановка: через 0,4 с после `Idle` |offset.x|, |offset.y + idle| < 2 мм. Нет скачка больше 5 мм
  за кадр ни в одном переходе (старт, стоп, смена походки, приземление).
- Приземление с ударом 6 м/с: пик проседания = `min(0.015·6, 0.18) = 0.09` ± 5 %, время до дна
  0,06–0,12 с, перелёт вверх ≤ 15 % глубины, через 0,6 с |offset.y| < 5 мм. Удар 1,5 м/с — проседания
  нет. Удар 20 м/с — ровно `landing_dip_max`.
- Независимость от частоты: подшаги дают расхождение позы < 1 мм между прогонами 1 с при
  `dt = 1/60` и `dt = 1/30`.
- FOV: устойчивый бег → `run_fov_add_deg` ± 0,1; ходьба → 0 ± 0,1; бег в стену (скорость 0) → 0.
- Стрейф со скоростью ходьбы → крен `strafe_roll_deg` ± 0,05°, знак противоположен направлению.
- Скачок ступени 0,3 м: смещение камеры сразу −0,3, через 0,2 с |смещение| < 0,01.

**Телепорт**

- Прицел вертикально вверх на ровном полу → `None`.
- Прицел 45° вверх в небо → `None` или `Fall` с `feet.y ≤ 1.0 + 1e-3`.
- Прицел горизонтально над пропастью (пол на −10 м) → `Fall`, `feet.y` = 0 ± 1e-3, горизонтальное
  смещение 12 м − отступы, `marker.y` = −10 ± 1e-3, `fall_height` = 10 ± 1e-3.
- Пропасть с полом на −1,5 м → `Stand` на нижнем полу (доводка `air_ground_probe`).
- Высокий потолок 8 м, прицел в потолок → `feet.y ≤ 1.0`.
- Стена 10 м, прицел на 2 м → `Stand` у основания стены, перед её гранью.
- Property-тест: 2000 случайных направлений прицела × 4 тестовых мира. Для каждого `Fall`
  `feet.y ≤ start.y + max_air_rise + 1e-3`. Для каждого плана `body_fits(feet)`.
- Существующие тесты на крышу, вис, забор и отступ проходят без изменений.

**Ступени (`plan_step_up`, BoxWorld)**

- Ступень 0,25 и 0,4 м перед игроком при движении на неё → `rise` = высота ± 1e-3; 0,45 м → `None`.
- Ступень с потолком на высоте `рост + 0,2` над ней → `None`.
- Площадка глубиной 0,08 (< `min_depth`) → `None`.
- Движение вдоль ступени (параллельно кромке) → `None`.
- Подход под углом 45° к кромке → `rise` найден (боковые пробы).

**Тихое убийство**

- Охранник спиной на 2,3 м по горизонтали, в конусе взгляда → `Ready`; на 2,5 м → нет.
- Два охранника: ближний (1,5 м) вне конуса взгляда, дальний (2,2 м) в центре взгляда → выбран
  дальний.
- Угол «со спины» 95° → допустимо; 105° → `Blocked(NotBehind)`.
- Стена между игроком и жертвой → не выбран.
- Буфер: нажатие за 0,15 с до входа в `engage_distance` → план в кадре входа; за 0,25 с → нет.
- Грейс: охранник поворачивается лицом, кандидат держится 0,15 с ± 1 кадр, затем пропадает.
  `Alerted` → пропадает в том же кадре.
- Гистерезис: два охранника с разницей оценок 0,1 → выбор не переключается; при 0,3 → переключается.
- Поза: |горизонтальное расстояние(pose_feet, victim_feet)| = `pose_distance` ± 1e-3, тело в позе
  помещается. Жертва у стены, поза не помещается → нет плана.

**Конфигурация**

- Поставляемые TOML проходят `validate()`. Тест на каждое новое правило: битое значение даёт ошибку
  с именем поля (`landing_damping = 1.0`, `steps.max_height = 0.6` при `mantle.min_height = 0.5`,
  `pose_distance = 0.5`).

### 7.2. Godot headless (`godot --headless --path game -s res://tests/run_tests.gd`)

- `ProjectSettings.get_setting("physics/common/physics_interpolation") == true`;
  `camera.physics_interpolation_mode == PHYSICS_INTERPOLATION_MODE_OFF`.
- **Лестница** (тестовая сцена или фрагмент уровня: 6 ступеней по 0,25 м, глубина 0,3 м). Вход
  «вперёд» 3 с с подменённым вводом: подъём ≥ 1,4 м; горизонтальная скорость после первой ступени
  ни разу не падает ниже 50 % `walk_speed` больше чем на 2 кадра подряд. Спуск: `is_on_floor()`
  в ≥ 95 % кадров, максимальная вертикальная скорость вниз < 3 м/с (нет «полёта»).
- **Бордюр 0,3 м:** ходьба на него без прыжка → игрок на нём за ≤ 0,5 с.
- **Телепорт в небо в демо-уровне:** `plan_blink` с прицелом `(0, 1, 0)` и `(0, 0.7, −0.7)` из точки
  спавна → `null` или `feet.y ≤ spawn.y + 1.0`.
- **Тихое убийство:** игрок в 2,2 м за патрулирующим охранником, смотрит на него, ввод «interact»
  за 0,1 с до входа в зону → охранник `is_incapacitated()` не позже `snap_time + duration + 2` кадров.
  Игрок за забором (геометрия между) → не выполняется. Радиус капсулы охранника из сцены +
  радиус игрока ≤ `pose_distance`.
- **Полная миссия** (`test_full_mission_by_takedown_and_extraction`) проходит.
- `cargo clippy -- -D warnings`, `check_scripts.sh` (без новых предупреждений), `gdscript-formatter --check`.

---

## 8. Что может оценить только человек

Прогон на мониторе 120/144 Гц и на 60 Гц, мышь и геймпад:

1. Плавность камеры после включения интерполяции: нет ли задержки мыши, нет ли дрожания при беге
   вдоль стены.
2. Покачивание головы: заметно, но не укачивает. Присед «крадётся», бег «тяжелее» ходьбы. Особенно
   проверить на 15+ минутах игры.
3. Проседание при приземлении: прыжок на месте — лёгкое, с крыши — весомое. Нет «пружинистости».
4. FOV на бегу: ощущается скорость, нет искажений на широком мониторе.
5. Разгон и торможение: «масса» есть, но у края крыши остановиться можно. Не скользко.
6. Ступени и бордюры: камера идёт плавно, без ступенчатых рывков.
7. Подъём на уступ и вис: кривая читается как «подтянулся и шагнул», кивок не раздражает.
8. Телепорт: рывок с мягким прибытием. Прицел в небо не «ломает» ожидания. Понятно, когда телепорт
   невозможен.
9. Тихое убийство: подход «со спины» больше не требует точности. Магнетизм не выглядит телепортом
   (0,18 с — на глаз). Подсказки о причине блокировки понятны.
10. Звук шагов (вне этой спецификации): без него покачивание будет ощущаться наполовину.

---

## 9. Источники

Код и проекты:

- COGITO — https://codeberg.org/Phazorknight/Cogito (MIT, 1.2.0 от 10.10.2026)
- Jeh3no Advanced FPC — https://github.com/Jeh3no/Godot-Advanced-State-Machine-First-Person-Controller (MIT)
- expressobits/character-controller — https://github.com/expressobits/character-controller (MIT)
- majikayogames/SimpleFPSController — https://github.com/majikayogames/SimpleFPSController (CC0)
- Brackeys Proto Controller — https://github.com/Brackeys/brackeys-proto-controller (CC0)
- Whimfoome/godot-FirstPersonStarter — https://github.com/Whimfoome/godot-FirstPersonStarter (MIT)
- eucomoareia/ImmersiveSimGodotController — https://github.com/eucomoareia/ImmersiveSimGodotController (MIT)
- Btan2/Q_Move — https://github.com/Btan2/Q_Move (GPL-3.0, только для чтения)
- ratmarrow/GoldGdt — https://github.com/ratmarrow/GoldGdt (MIT, архив)
- DinkeyKing/Improved-KCC — https://github.com/DinkeyKing/Improved-KCC (MIT)
- mrezai/GodotStairs — https://github.com/mrezai/GodotStairs (MIT)
- Andicraft/stairs-character — https://github.com/Andicraft/stairs-character (MIT)
- majikayogames/godot-character-controller-stairs — https://github.com/majikayogames/godot-character-controller-stairs (CC0)
- Godot PR #114447 (ступени в CharacterBody3D) — https://github.com/godotengine/godot/pull/114447
- godot-proposals #2751 — https://github.com/godotengine/godot-proposals/issues/2751
- rapier `character_controller.rs` — https://github.com/dimforge/rapier/blob/master/src/control/character_controller.rs (Apache-2.0)
- bevy-tnua — https://github.com/idanarye/bevy-tnua
- Phantom Camera — https://github.com/ramokz/phantom-camera (рассмотрен, не рекомендован)

Статьи и доклады:

- dresswithpockets, «Godot stair stepping» (2025) — https://dresswithpockets.github.io/2025/03/19/godot-stair-stepping.html
- Godot docs: Physics interpolation — https://docs.godotengine.org/en/stable/tutorials/physics/interpolation/using_physics_interpolation.html
- Godot docs: Jitter, stutter and input lag — https://docs.godotengine.org/en/stable/tutorials/rendering/jitter_stutter.html
- Squirrel Eiserloh, «Juicing Your Cameras With Math», GDC 2016 — https://gdcvault.com/play/1023146/Math-for-Game-Programmers-Juicing
- Maddy Thorson, «Celeste and Forgiveness» — https://maddythorson.medium.com/celeste-and-forgiveness-97e1b2fb4d3b
- Kyle Pittman, «Building a Better Jump», GDC 2016 (Math for Game Programmers)
- Steve Swink, *Game Feel*, 2008
- Dishonored Blink (вики) — https://breezewiki.discard.no/dishonored/wiki/Blink
- Edge, «How Arkane granted players mastery of space» — https://www.pressreader.com/australia/edge/20180301/282797831857814
- PC Gamer о покачивании головы — https://www.pcgamer.com/games/rpg/i-didnt-realize-how-important-headbob-was-until-i-played-an-rpg-without-it
- Game Accessibility Guidelines — https://gameaccessibilityguidelines.com/
- Скилл `gdscript-knowledge`: `physics-navigation.md` (CharacterBody, интерполяция, Jolt), `addons.md` §2 (контроллеры), `addons-content.md` (COGITO)
