# План работ демо «Солёная гавань»

> **Для исполнителей-агентов.** Это главный план (бэклог): задачи по порядку зависимостей с
> файлами, интерфейсами, тестами и критериями приёмки. Перед началом каждого блока (К1…Н3) по нему
> пишется подробный пошаговый план с кодом и тестами (скилл `superpowers:writing-plans`) в
> `docs/superpowers/plans/ГГГГ-ММ-ДД-<блок>.md`, затем он исполняется через
> `superpowers:subagent-driven-development` или `superpowers:executing-plans`. Задачи отмечаются
> флажками `- [ ]`.

**Цель:** довести стелс-демо «Солёная гавань» до вертикального среза на 15–25 минут по решениям
Р1–Р62.

**Архитектура:** правила — в Rust-ядре `stealth_core` с юнит-тестами; тонкие фасады — в
`stealth_godot` (gdext); исполнение и показ — в Godot-сценах; числа — в `game/data/tuning/*.toml`.
Сначала весь код (блоки К1–К4) на текущей гавани и тестовых сценах из серых коробок, потом контент
(Н1–Н3).

**Стек:** Godot 4.7.2, Rust 1.94+, gdext 0.5.5, serde + toml, GDScript.

**Спецификация:** [mechanics_decisions.md](mechanics_decisions.md) — решения Р1–Р62, раздел 6
(приоритеты). Исполнитель читает её вместе с этим планом.

## Зоны ответственности

Договорённость с архитектурной сессией (2026-12-14). Этот план отвечает за **«что и зачем»**:
поведение механик, правила словами, числа и диапазоны в TOML, критерии приёмки, тесты поведения,
ручные проверки, приоритеты и порядок задач. **«Как»** — модули ядра и их границы, файлы и классы,
API ядро ↔ gdext ↔ Godot, форматы данных и схемы, сохранения, сервисы `GameContext`, тестовая
инфраструктура — решает архитектура (`docs/architecture/target.md`, `docs/adr/`).

Строки «Ядро», «Слой gdext», «Godot» и схемы «TOML» в карточках ниже **предварительные**. После
выхода ADR они заменяются ссылками на ADR и `target.md`: правку готовит архитектура, сессия
механик проверяет, что поведение и приёмка не изменились, коммитит оркестратор.

## Общие ограничения

Действуют для каждой задачи, даже если в карточке не повторены.

- Числа — только в TOML. Значений по умолчанию в коде нет. Загрузчик — `deny_unknown_fields`, новые
  поля проверяет `GameTuning::validate()`, ошибки собираются одним списком.
- Правила — в `stealth_core` с юнит-тестами, без зависимости от Godot. Тесты ядра читают
  **поставляемые** TOML.
- `stealth_godot` переводит типы и даёт ядру доступ к физике, но правил не содержит. Коды
  состояний — `#[constant]` из Rust.
- Зависимости — через `GameContext` (`game/core/game_context.gd`), без автозагрузок и синглтонов.
  Любая сцена запускается в тесте с подменёнными сервисами.
- Новый шум — вариант в `NoiseEvent` + радиус в `noise.toml [events]` + класс в `[threat]`.
- Строки интерфейса — ключи в `game/localization/strings.csv` (ru, en).
- Сложность одна (Р33), но числа TOML должны допускать пресеты сложности поверх базовых файлов с той
  же проверкой — не закладывать решений, которые это исключают.
- Имена, персонажи, тексты и арт серии Dishonored не переносятся.
- Сборка Rust — только через `tools/cargo.sh` (общий замок ПК, вид `cpu`, без предела потоков).
- Проверка перед коммитом: `tools/cargo.sh test --workspace`, `tools/cargo.sh clippy --workspace
  --all-targets`, `godot --headless --path game --import`, `godot --headless --path game -s
  res://tests/run_tests.gd`, `godot --headless --path game -s res://tests/harbor_level_tests.gd`.
- Коммиты — `feat:`, `fix:`, `test:`, `docs:`, `refactor:`, `chore:` по-русски, одна задача — один
  или несколько коммитов, ветка не `main`.
- Ручные проверки каждой задачи добавляются строками в [open_questions.md](../open_questions.md).

## Размеры и приоритеты

Размер: **S** — до 1 дня, **M** — 2–4 дня, **L** — 1–2 недели, **XL** — больше 2 недель.
Приоритет (раздел 6 решений): **обяз.** — обязательно, **желат.** — желательно, **время** — если
останется время.

## Сводка

| # | Задача | Блок | Размер | Приоритет | Зависит от |
| --- | --- | --- | --- | --- | --- |
| Т33 | Перемещение (Р40, Р52, Р53) | К1 | L | готово (`bdd3a30`) | — |
| Т34 | Шум забирания и перемахивания (Р46) | К1 | S | обяз. | Т33 |
| Т01 | Подкат: довести и закоммитить | К1 | S | обяз. | — |
| Т02 | Слабый взгляд вверх | К1 | S | обяз. | — |
| Т03 | Удар сверху (убийство и оглушение) | К1 | M | обяз. | — |
| Т04 | Перемахнуть и низкие проёмы | К1 | S | готово в Т33, кроме шума (Т34) | — |
| Т05 | Значок тревоги с фазами | К1 | S | желат. | — |
| Т06 | След (последняя известная позиция) | К1 | S | желат. | — |
| Т07 | Сохранения: автоточки и одно ручное | К1 | M | обяз. | — |
| Т08 | Счёт миссии и экран итога | К1 | S | обяз. | Т03 |
| Т09 | Удушение | К2 | M | обяз. | Т03 |
| Т10 | Тела: правила (ядро) | К2 | M | обяз. | Т09 |
| Т11 | Тела: перенос и прятки (Godot) | К2 | L | обяз. | Т10 |
| Т12 | Бросок для отвлечения | К2 | M | обяз. | — |
| Т13 | Система звука и шаги по поверхностям | К2 | M | обяз. | — |
| Т14 | Шум гавани (маскировка) | К2 | M | желат. | Т13 |
| Т15 | Система реплик охраны | К2 | M | обяз. | Т13 |
| Т16 | Подслушиваемые разговоры | К2 | M | обяз. (Р57) | Т15 |
| Т17 | Тьма как бонус и индикатор | К3 | L | обяз. | Т10 |
| Т18 | Двери | К3 | M | обяз. | Т13 |
| Т19 | Этажи и контракт интерьера | К3 | L | обяз. | Т18 |
| Т20 | Пожарные лестницы | К3 | M | обяз. (Р59) | Т19 |
| Т21 | Ключи, записки и сейф | К3 | M | обяз. (Р57) | Т18 |
| Т22 | Тревожный колокол | К3 | M | обяз. (Р59) | Т15 |
| Т23 | Облава | К3 | M | обяз. (Р59) | Т06 |
| Т24 | Маркер цели | К3 | S | желат. | — |
| Т35 | Субтитры реплик и разговоров | К2 | S | обяз. (П29) | Т15, Т16 |
| Т32 | Цель уходит в укрытие при тревоге | К3 | M | обяз. | Т18 |
| Т25 | Здоровье | К4 | S | обяз. | Т07 |
| Т26 | Бой: правила (ядро) | К4 | L | обяз. | Т25 |
| Т27 | Бой: исполнение (Godot, анимации) | К4 | L | обяз. | Т26 |
| Т28 | Запас сил и флаконы | К4 | M | обяз. | — |
| Т29 | Чутьё | К4 | M | обяз. | Т28 |
| Т30 | Замедления времени: Пауза прицела и Секунда | К4 | S | время | Т28 |
| Т31 | Урон от падения | К4 | S | обяз. (Р53) | Т25 |
| Н01 | Интерьеры 7 зданий | Н1 | XL | обяз. | Т19, Т18, Т17 |
| Н02 | Расстановка по уровню | Н1 | M | обяз. | Н01 |
| Н03 | Побочная цель | Н1 | S | желат. | Т21, Н01 |
| Н04 | Несчастный случай для цели: авария лебёдки | Н1 | M | обяз. (Р59) | Н01 |
| Н05 | Обучение уровнем | Н1 | M | обяз. | Н02 |
| Н06 | Звуки | Н2 | L | обяз. | Т13 |
| Н07 | Реплики и разговоры: текст и ИИ-голоса | Н2 | M | обяз. | Т15, Т16 |
| Н08 | Полировка и плейтест | Н3 | M | обяз. | всё |

Обязательные задачи кода: 7 S + 16 M + 6 L (с Т31, Т32, Т33, Т34, Т35; по Р57 — Т16, Т21; по Р59 — Т20,
Т22, Т23). Из них готово: Т01, Т33 (и Т04 без шума). Контент: XL + 5 M + L (по Р59 — Н04).

---

## Блок К1. Стелс-ядро

### Т33. Перемещение — L, готово (`bdd3a30`)

**Статус (2026-12-15):** закоммичено `bdd3a30`; ядро 181 тест, игра 25, гавань 6 вариантов × 9 —
всё зелёное. Итоговые числа: скорости 2,0 / 4,0 / 6,6 м/с, присед 2,9; разгон ≈ 0,2 с
(`ground_accel_rate` = 10, а не 5 по спецификации: при трении 8 значение 5 не выводит на целевую
скорость); штраф направления — вбок с 70°, назад с 140°; прыжок 1,98 м (g 15, v 7,7); подкат ≈ 9 м за
1,9 с, шум 6 м каждые 2,0 м пути; урон от падения 8 / 17 м; телепорт — подъём до 5 м, выше — вис,
перезарядка 1 с; подъём на уступ 1,25 / 1,6 / 2,0 м; низкие проёмы 1,26 × 0,9 м (Р52); крен
выглядывания 7,5°.

**Ждут других систем:** урон от падения шлёт сигнал, но здоровья нет (Т31, Т25, С11 реестра);
удар сверху — признак «приземлился на цель» пока всегда «нет» (Т03); перенос тел — признак «несёт
тело» пока всегда «нет» (Т11); шум забирания (Р46) не сделан (Т34).

Решения Р40 (десять изменений) и Р53 (уточнения). Делает агент перемещения сейчас, до миграции и до остальных задач К1;
итоговые числа из кода оркестратор пришлёт сессии механик, расхождения с Р40/Р53 правятся здесь.

- **Поведение:** три режима скорости (медленный шаг ≈ 2,0, ход ≈ 4,0 по умолчанию, рывок 6,6 м/с;
  присед 2,9); мягкий разгон и плавный сброс предела скорости; штраф за движение вбок и назад;
  прыжок около 2,0 м; три типа подъёма на уступ и зацеп в падении; телепорт — подъём до 5 м,
  перезарядка 0,8–1,0 с; урон от падения с 8 м, смерть с 17 м; подкат около 9 м за ≈ 1,9 с с
  доворотом ±45° и скатыванием по склонам; перемахивание до 1,25 м; тело — радиус 0,4 м, ступень
  0,5 м, присед 1,2 м; выглядывание с пружиной, крен 7–8°; поле зрения 85°.
- **Шум (Р61, Р62):** шаги — медленный шаг 1,0 м, ход 3,5 м, рывок 9 м, присед 0; приземление — по
  высоте падения от 2,5 м, 1,5 м на метр сверх порога, до 15 м.
- **TOML:** `player.toml` (`[body]`, `[locomotion]`, `[slide]`, `[steps]`, урон от падения),
  `abilities.toml` (`[blink]`, `[mantle]`), `noise.toml` (`[footsteps]`, `[slide]`, `[landing]`).
- **Тесты:** юнит ядра на каждый пункт поведения (скорости режимов, штраф направления, высота
  прыжка, типы подъёма, зацеп в падении, подъём и перезарядка телепорта, пороги урона, длина и
  доворот подката, шум приземления по высоте); интеграция — все маршруты гавани в
  `harbor_level_tests.gd` (`ROUTES`) проходимы с новыми числами.
- **Приёмка:** все проверки «Общих ограничений» зелёные; маршруты гавани проходимы; ручная проверка
  ощущений (В5 реестра, разделы 1–2 `open_questions.md`). Шум подката — 6 м каждые 2,0 м пути
  (B2 закрыт).

### Т34. Шум забирания и перемахивания — S, обяз.

Решение Р46; в Т33 не сделано.

- **Поведение:** забирание на уступ (любого из трёх типов) и в низкий проём (Р52) — минорный шум
  1,5 м; перемахивание на бегу — минорный, 2 м; удар сверху (Т03) шума забирания и приземления не
  даёт.
- **TOML:** `noise.toml [events]` — `mantle`, `vault` + классы в `[threat]` (`minor`).
- **Тесты:** юнит `mantle_emits_minor_noise`, `vault_emits_minor_noise`,
  `low_opening_mantle_emits_minor_noise`; интеграция `test_mantle_noise_turns_nearby_guard` (охранник
  в 1,2 м оборачивается, в 2 м — нет).
- **Приёмка:** забраться на ящик за спиной охранника в 1 м — он оборачивается, но не ищет.

### Т01. Подкат: довести и закоммитить — S, обяз.

**Статус (2026-12-14, по данным оркестратора):** реализовано и проверено — 143 юнит-теста ядра, демо 17/17, гавань 54/54 на 6 вариантах, включая подкат в охранника с 3,2 м. Коммит делает оркестратор вместе с накопленным. Остаётся ручная проверка 1.9.

**Р53:** подкат меняется (около 9 м за ≈ 1,9 с, вход ≈ 7 м/с, выход ≈ 2,5 м/с, доворот ±45°,
скатывание по склонам) — сделано в Т33 (`bdd3a30`); шум — 6 м каждые 2,0 м пути, около 5 шумов;
устранение с подката — с 3,2 м.

Подкат уже реализован в рабочей копии (не закоммичен): `Gait::Slide` и `update_slide` в
`locomotion.rs`, `[slide]` в `player.toml` и `noise.toml`, `slide_engage_distance` в
`abilities.toml [takedown]`, тест `test_slide_outruns_sneak_and_stays_under_low_ceiling`.

- **Ядро:** `rust/crates/stealth_core/src/locomotion.rs`, `takedown.rs`, `config.rs`, `view_feel.rs` —
  проверить и закоммитить.
- **Godot:** `game/features/player/states/ground_state.gd` (шум подката).
- **TOML:** без новых разделов.
- **Тесты:** юнит `slide_*` в `locomotion.rs` (есть); интеграция — добавить
  `test_slide_into_guard_back_opens_takedown` в `game/tests/run_tests.gd`: игрок в подкате сзади
  охранника на 3,0 м → кандидат на устранение есть (на 3,0 м без подката — нет).
- **Ассеты:** звук скрежета (заглушка, итог — Н06).
- **Приёмка:** все проверки из «Общих ограничений» зелёные; ручная проверка 1.9 в
  `open_questions.md` отмечена.

### Т02. Слабый взгляд вверх — S, обяз.

- **Ядро:** `vision.rs`, `zone_gain`: если угол точки над горизонтальной плоскостью взгляда больше
  `overhead_angle_deg`, усиление умножается на `overhead_factor`. Конфиг — `VisionTuning` в
  `config.rs`, валидатор: `0 < overhead_factor ≤ 1`, `0 < overhead_angle_deg < 90`.
- **TOML:** `perception.toml [profiles.guard.vision]` и `[profiles.noble.vision]`:
  `overhead_angle_deg`, `overhead_factor` (стартовые 25 и 0,35 [наша оценка]).
- **Интерфейсы:** сигнатура `zone_gain(tuning, eye, point) -> f32` не меняется.
- **Тесты:** юнит `overhead_target_gains_slower`, `overhead_factor_one_is_neutral`,
  `target_below_horizon_is_not_penalised`; интеграция `test_player_overhead_spotted_slower`
  (игрок на коробке 3,5 м над охранником замечается дольше, чем на земле на той же дальности).
- **Приёмка:** на эстакаде двора крана над `AlleyWatch` игрок стоя не замечен минимум 3 с
  (руками, F3).

### Т03. Удар сверху — M, обяз.

**Связь с Т33:** движение уже отдаёт признак «приземлился на цель», но он пока всегда «нет» — его
включает эта задача.

- **Ядро:** `takedown.rs`:
  - `pub enum EliminationKind { Kill, KnockOut }` — общий для всех устранений (Т09, Т26 его
    используют);
  - `pub fn evaluate_drop(t: &TakedownDropTuning, attacker_feet: Vec3, fall_height: f32,
    victims: &[VictimSnapshot]) -> Option<DropHit>`, где `DropHit { victim: usize, landing: Vec3 }`;
  - удар сверху работает в состояниях `unaware`, `suspicious` и `searching` (сверху не ждут).
- **Слой gdext:** `TakedownSolver.evaluate_drop(...)`, константы `KIND_KILL`, `KIND_KNOCKOUT`.
- **Godot:** `ground_state.gd`/`traverse_state.gd` — в падении луч вниз; нажатие устранения
  (клавиши по Р66: убить — ЛКМ при подсказке устранения, оглушить — V; действие
  `takedown_nonlethal`) с буфером
  `input_buffer_time`; при попадании шум приземления не испускается, урона нет.
- **TOML:** `abilities.toml [takedown_drop]`: `min_fall_height`, `radius`, `allowed_states`.
- **Тесты:** юнит `drop_hits_victim_under_feet`, `drop_needs_min_height`,
  `drop_misses_outside_radius`, `drop_works_on_searching_victim`; интеграция
  `test_drop_takedown_from_boathouse_roof` (гавань: с крыши лодочного сарая на `BoathouseGuard`).
- **Ассеты:** падение жертвы — `Death01` есть; звук удара (заглушка).
- **Приёмка:** прыжок с крыши без нажатия не устраняет; с нажатием за 0,2 с до приземления —
  устраняет.

### Т04. Перемахнуть и низкие проёмы — S, готово в Т33, кроме шума

**Статус (2026-12-15):** перемахивание на бегу (до 1,25 м) и низкие проёмы в приседе (Р52) сделаны в
Т33 (`bdd3a30`); шум — Т34. Пункты ниже — исходная спецификация, по ней проверять.

- **Ядро:** `traversal.rs`: `pub fn plan_vault(world: &impl SpatialQuery, rules: &TraversalRules,
  feet: Vec3, forward: Vec3, speed: f32) -> Option<MantlePlan>` на основе `find_mantle`.
- **Godot:** `ground_state.gd` вызывает на бегу без нажатия прыжка; скорость после перелезания
  сохраняется (`carry_momentum` уже есть в логике забирания).
- **TOML:** `abilities.toml [mantle]`: `auto_vault_max_height`, `auto_vault_min_speed`. Перемахивание до
  1,25 м (Р53).
- **Тесты:** юнит `vault_over_waist_high_crate_at_run`, `no_vault_when_walking`,
  `no_vault_over_tall_wall`; интеграция `test_run_vaults_over_crate_without_jump`.
- **Шум (Р46):** перемахивание — минорный, 2 м; заодно забирание на уступ (`traversal`, есть) —
  минорный, 1,5 м. Тесты `vault_emits_minor_noise`, `mantle_emits_minor_noise`.
- **Низкий проём (Р52):** забирание в окно или лаз ниже роста стоя кончается в приседе; проём не
  ниже `crouch_height + mantle.clearance` и не уже диаметра тела + 0,1 м (стандарт уровня по Р53 —
  1,3 × 0,9 м); в 1,5 раза медленнее обычного забирания; шум минорный, 1,5 м; не на бегу сам и не с
  телом; телепорт в низкий проём — прибытие в приседе. Тесты `mantle_into_low_opening_ends_crouched`,
  `opening_below_crouch_height_is_refused`, `no_low_opening_vault_at_run`,
  `carry_forbids_mantle`, `blink_into_low_opening_arrives_crouched`.
- **Приёмка:** бег в ящик 1 м — перелез без остановки; ходьба в ящик — упор.

### Т05. Значок тревоги с фазами — S, желат.

- **Ядро:** `awareness.rs`: `pub enum IndicatorPhase { Hidden, Noticing, Checking, Alarmed }` и
  `pub fn indicator_phase(s: &AwarenessSnapshot) -> IndicatorPhase` (белое заполнение — проверяет,
  красное — тревога).
- **Godot:** `game/features/guard/awareness_indicator.gd` читает фазу и заполнение; цвета — в сцене.
- **TOML:** без новых полей (пороги уже в `[profiles.*.awareness]`).
- **Тесты:** юнит `phase_follows_thresholds`; интеграция — значок виден при `Suspicious`.

### Т06. След — S, желат.

- **Ядро:** `awareness.rs`: `AwarenessSnapshot.last_seen: Option<Vec3>` — позиция последнего
  **видимого** контакта; сохраняется, пока охранник в `Searching`/`Alerted`; сбрасывается в покое.
  `guard_brain.rs`: поиск после потери контакта стартует от `last_seen`.
- **Godot:** `game/features/player/last_known_marker.gd` — силуэт игрока в `last_seen` ближайшего
  ищущего охранника (только показ).
- **TOML:** без новых полей.
- **Тесты:** юнит `last_seen_survives_loss_of_sight`, `last_seen_cleared_when_calm`,
  `search_starts_at_last_seen`; интеграция `test_lost_contact_search_goes_to_last_seen`.
- **Приёмка:** уйти телепортом на крышу → охрана идёт к силуэту внизу.

### Т07. Сохранения — M, обяз.

- **Ядро:** новый модуль `save.rs`:
  - `#[derive(Serialize, Deserialize)]` для состояния `AwarenessModel`, `GuardBrain`, `Pcg32`,
    `LocomotionModel` (только изменяемое состояние, без настроек);
  - `pub struct SaveGame { pub version: u32, pub player: PlayerSave, pub guards: Vec<GuardSave>,
    pub mission: MissionSave }`;
  - `pub fn can_quicksave(any_guard_alerted: bool, in_combat: bool) -> bool`.
- **Слой gdext:** `SaveCodec.encode(...) -> PackedByteArray`, `decode(...)`.
- **Godot:** `game/features/save/save_service.gd` (в `GameContext`), `checkpoint_zone.gd` (Area3D,
  срабатывает один раз). Клавиши: быстрое сохранение — F5, загрузка — F9; перечитывание TOML
  переносится на Ctrl+F5 (только отладка). Смерть → загрузка последнего сохранения (поимки
  как провала нет — обнаружение ведёт к бою, Р2).
- **TOML:** новый `game/data/tuning/mission.toml` → `[saves] quicksave_slots = 1`,
  `autosave_slots`.
- **Автоточки (Р71):** не срабатывают в бою и 1 с после него.
- **Тесты:** юнит `roundtrip_keeps_brain_decisions` (сохранили → загрузили → следующий `think`
  совпадает), `quicksave_refused_during_alarm`, `rng_state_roundtrip`; интеграция
  `test_checkpoint_restores_guards_and_player`, `test_quicksave_refused_when_guard_alerted`.
- **Приёмка:** загрузка воспроизводит позиции, состояния тревоги и маршруты охраны.

### Т08. Счёт миссии и экран итога — S, обяз.

- **Ядро:** новый модуль `mission_score.rs`: `pub struct MissionStats { detections, bodies_found,
  kills, knockouts, alarms_raised, time_s, route }`, `pub fn rank(s: &MissionStats, t:
  &ScoreTuning) -> Rank` (`Ghost` — ни одного обнаружения; `CleanHands` — ни одного убийства, кроме
  цели; и т. д.).
- **Godot:** `game/features/mission/mission_director.gd` собирает события;
  `game/ui/summary/summary_screen.tscn`; запись строки JSONL в `user://playtest/runs.jsonl` (итог
  прохождения; формат согласовать с записью трека из ответа владельца А3 в
  `docs/coordination/registry.md` — схема прохождения и телеметрия одним потоком) по схеме
  `genres.md` §23 скилла (`detected`, `detect_cause`, `alerts`, `reloads`, `time_s`, `approach`).
- **TOML:** `mission.toml [score]` — пороги званий.
- **Тесты:** юнит `ghost_requires_zero_detections`, `clean_hands_ignores_target_kill`; интеграция
  — дополнить `test_full_mission_by_takedown_and_extraction` проверкой статистики.
- **Приёмка:** после эвакуации экран итога и строка в JSONL.

---

## Блок К2. Тела, отвлечение, звук

### Т09. Удушение — M, обяз.

- **Ядро:** `takedown.rs`: длительность по `EliminationKind`; оглушение срывается, если жертву
  увидел другой охранник (это правило, тест).
- **Godot:** `locked_state.gd` — длительность из ядра; действие `takedown_nonlethal` (V, Р66).
- **TOML:** `abilities.toml [takedown]`: `duration` → `kill_duration`, `knockout_duration`
  (≈ 2,5 с [наша оценка]); шум `noise.toml [events] knockout` + `[threat] knockout = "major"`.
- **Тесты:** юнит `knockout_takes_longer_than_kill`, `knockout_produces_unconscious_body`;
  интеграция `test_knockout_leaves_unconscious_body`.
- **Ассеты:** анимация удушения пары — нет у нас; запасной вариант — камера и падение `Death01`
  (`Collapse`); звук борьбы.
- **Приёмка:** 2,5 с ощущаются как риск (руками).

### Т10. Тела: правила — M, обяз.

- **Ядро:** новый модуль `body.rs`: `pub enum BodyState { Corpse, Unconscious }`
  (оглушённые не приходят в себя никогда — Р28; любая вода прячет тело — Р32),
  `pub fn body_exposure(hidden_in: Option<HideKind>, light: f32, t: &BodyTuning) -> f32`;
  скорость с ношей; запреты при ноше (телепорт, подкат, бег, забирание на уступы и в проёмы —
  Р52).
- **TOML:** `player.toml [carry]` (`speed_factor`, `pickup_time`, `drop_time`); `perception.toml
  [targets.body]` — множители для укрытий; `noise.toml [events] body_drop_soft`, `body_throw`
  + классы угрозы.
- **Поведение и числа (Р42, Р43, Р48):**
  - тело опустить в воду — `body_water_soft`, минорный, 3 м; бросить в воду — как `body_throw`,
    мажорный, 6 м; тело в любой воде спрятано;
  - шаги с телом: радиус ходьбы ×1,3; присед с телом разрешён, шаг 1,5 м (не бесшумно); бег,
    телепорт и подкат запрещены;
  - находка тела несёт вид тела (убит или оглушён); на поведение охраны вид не влияет — только
    на реплику и счёт.
- **Тесты:** юнит `hidden_body_is_invisible`, `body_in_shadow_is_dimmer`, `carry_forbids_blink`,
  `thrown_body_is_major_noise`, `body_lowered_into_water_is_minor_noise`,
  `carry_steps_are_louder`, `crouch_carry_is_not_silent`, `body_found_reports_kind`.

### Т11. Тела: перенос и прятки — L, обяз.

**Связь с Т33:** движение уже читает признак «несёт тело» (запрет рывка, подъёма, телепорта), но он
пока всегда «нет» — его включает эта задача.

- **Клавиши (Р64, Р66):** поднять тело — F; положить тихо — F; бросить — ЛКМ.
- **Godot:** `game/features/body/body.gd` (узел тела, цель восприятия, поза), состояние
  `game/features/player/states/carry_state.gd`, укрытия `game/features/body/hide_spot.gd` (Area3D,
  виды: `boat`, `water`, `niche`).
- **Тесты:** интеграция `test_carry_body_into_boat_hides_it`, `test_dropped_body_found_by_patrol`,
  `test_carry_blocks_blink`.
- **Ассеты:** поза тела на плече перед камерой (меш охранника в позе), звуки подъёма и броска.
- **Приёмка:** тело не застревает в стенах при броске (руками, 10 попыток у стен гавани).

### Т12. Бросок для отвлечения — M, обяз.

- **Ядро:** `noise.rs`: `NoiseThreat::Lure`; `awareness.rs`: приманка ставит фокус и поднимает
  подозрение не выше `lure_cap`, до поиска не доводит; `guard_brain.rs`: идёт проверить точку.
- **Клавиши (Р64, Р66):** подобрать — F; держать ЛКМ — дуга, отпустить — бросок; F — положить тихо.
- **Godot:** `game/features/throwable/throwable.gd` (RigidBody3D, подбор),
  `game/features/player/throw_ability.gd`, дуга `throw_arc.gd`.
- **TOML:** `noise.toml [events] impact_glass`, `impact_stone`, `[threat] … = "lure"`;
  `perception.toml [profiles.*.hearing] lure_cap`; `abilities.toml [throw]` (`speed`, `max_carry`).
- **Приманка пуста (Р49):** дойдя до точки, охранник осматривается `lure_inspect_time` = 3 с; не
  увидел игрока — событие «пусто», реплика, возврат к патрулю, подозрение спадает обычным путём.
  Поле — `guards.toml [behaviours.*] lure_inspect_time`.
- **Тесты:** юнит `lure_never_starts_search`, `lure_sends_guard_to_impact`,
  `empty_lure_returns_to_patrol`; интеграция `test_bottle_lures_gate_sentry`.
- **Ассеты:** бутылка, камень (CC0 или свои), звуки разбития.

### Т13. Система звука и шаги по поверхностям — M, обяз.

- **Ядро:** `noise.rs`: `pub enum Surface { Stone, Wood, Metal, Slate, Water, Carpet }`,
  `footstep_radius(gait, surface, t)` — поверхность меняет радиус шага (правило!).
- **Базовые радиусы шагов на камне (Р62):** медленный шаг 1,0 м, ход 3,5 м, рывок 9 м, присед 0.
- **Поведение и числа (Р44, Р45, Р46, звук за стеной):**
  - множитель радиуса шага: камень 1,0; дерево 1,1; металл 1,4; шифер 0,9; вода 1,2; ковёр 0,5;
    шаг по пожарной лестнице — как ходьба по металлу;
  - музыка «подозрение» — только от охранников ближе 30 м по прямой (`audio.toml
    music_suspicion_radius`); тревога и поиск — от любого; найденное тело → «поиск» без удара
    «замечен»;
  - звук за стеной для игрока качественно совпадает с глушением слуха охраны (тот же
    `occlusion_factor`).
- **Тесты (добавить):** `carpet_is_quietest`, `far_suspicious_guard_does_not_start_tension_music`,
  `body_found_goes_to_search_music_without_spotted_sting`.
- **Godot:** `game/features/audio/audio_service.gd` (в `GameContext`), шины `Master/SFX/Ambience/
  Voice/Music` (`game/default_bus_layout.tres`), ресурс `SoundBank` (событие → набор вариантов),
  `music_director.gd` (музыка по наивысшей тревоге); у `Block` экспорт `surface`.
- **TOML:** `noise.toml [surfaces.*] radius_factor`; новый `audio.toml` (громкости шин, кроссфейд
  музыки, разброс высоты тона).
- **Тесты:** юнит `metal_is_louder_than_slate`, `water_step_radius`; интеграция
  `test_footstep_plays_surface_sound`, `test_alarm_music_follows_alert`.
- **Ассеты:** заглушки (итог — Н06).

### Т14. Шум гавани — M, желат.

- **Ядро:** `hearing.rs`: `MaskingSource { position, radius, period, active_time }`; шаги в зоне
  активного источника глушатся на `mask_factor`.
- **Godot:** `game/features/audio/masking_source.gd` (кран, удар часов башни, прибой) со звуком и
  видимым циклом.
- **TOML:** `noise.toml [masking.*]`.
- **Поведение и числа (Р51):** фазы предупреждение → работа → покой — события ядра, звук идёт по
  ним; глушит только в фазе работы и только минорный шум. Кран: 3 / 12 / 30 с, зона 14 м. Часы
  башни: 2 / 11 с, раз в 90 с, зона 35 м. Прибой: 1 / 2 с, волна каждые 7–9 с по заданному списку,
  зона 8 м от кромки.
- **Тесты:** юнит `footsteps_masked_while_active`, `not_masked_between_cycles`,
  `major_noise_not_masked`, `warning_phase_does_not_mask`, `surf_sequence_is_deterministic`;
  интеграция `test_running_under_crane_is_not_heard`.

### Т15. Система реплик охраны — M, обяз.

- **Ядро:** новый модуль `barks.rs`: на `Transition` → `BarkRequest { kind, guard }`; задержки на
  охранника и общая, без повторов подряд, приоритет тревоги.
- **Godot:** `game/features/guard/bark_player.gd` (AudioStreamPlayer3D), субтитры
  `game/ui/hud/subtitles.gd`.
- **TOML:** `guards.toml [barks]` (`per_guard_cooldown`, `global_cooldown`, `chance`, `radius_quiet`,
  `radius_normal`, `radius_loud` — 8 / 15 / 28 м, Р70); класс громкости — у каждого вида реплики в
  данных.
- **Поведение (Р47, Р48, Р50):** запрос реплики знает причину перехода (зрение, минорный звук,
  приманка, крик союзника, найденное тело, бой, колокол) и вид найденного тела; реплика
  выбирается по причине, без строки для причины — общая. «Проверь крыши!» — только при облаве с
  пометкой «к крышам» (Т23). У субтитров — стрелка направления на говорящего.
- **Тесты:** юнит `bark_on_suspicious_transition`, `no_repeat_same_line`, `cooldown_respected`,
  `bark_uses_cause_specific_line`, `falls_back_to_generic_line`, `roof_line_only_on_roof_sweep`;
  интеграция `test_suspicious_guard_shows_subtitle`.
- **Строки:** ключи `BARK_*` в `strings.csv` (текст — Н07).

### Т16. Подслушиваемые разговоры — M, обяз. (Р57)

- **Ядро:** `conversation.rs`: машина состояний (сходятся → ждёт всех → реплика i → прервано
  тревогой); прерванный разговор не возобновляется.
- **Поведение (Р56):** точка разговора — обычная точка маршрута или поста у каждого участника;
  разговор начинается, когда все в пределах 2 м от точки и спокойны; партнёр не пришёл за 15 с —
  пришедший возвращается к маршруту без подозрения; к месту идут скоростью патруля.
- **Поведение (Р58):** пока идёт разговор, ожидание участника на точке (и у цели) продлевается до
  конца разговора; каждый разговор звучит один раз за прохождение, отметка «прозвучал» входит в
  сохранение; `CONV_WINCH` — запуск, когда цель дошла до точки, где стоит часовой.
- **Godot:** `game/features/dialogue/conversation.gd` (два охранника, зона слышимости, субтитры).
- **TOML:** `guards.toml [conversations] hear_radius, line_gap, meet_radius, meet_timeout`.
- **Тесты:** юнит `alarm_interrupts_conversation`, `starts_only_when_all_arrived_and_calm`,
  `partner_missing_returns_to_route_without_suspicion`, `participant_waits_until_conversation_ends`,
  `conversation_plays_once_per_run`, `played_flag_survives_load`; интеграция
  `test_conversation_plays_in_range`, `test_participant_walks_to_meeting_point`.

### Т35. Субтитры реплик и разговоров — S, обяз. (П29)

По П29 реестра в демо только английская озвучка, русский язык — субтитрами. Правила текста — сессии
звука (`docs/audio/barks.md` §4), показ и локализация — ADR-0017 и ADR-0019 у архитектуры.

- **Поведение:**
  - субтитры у реплик охраны (Т15) и подслушиваемых разговоров (Т16): «Говорящий: текст»,
    говорящий без имени («Стражник», «Сержант», «Вейн»); звуки усилия без субтитров;
  - **честно:** субтитр показывается, только если герой слышит эту реплику (в радиусе слышимости, с
    учётом стен) — субтитры не дают знания, которого нет у слуха; радиусы реплик — 8 / 15 / 28 м
    по громкости (Р70), разговоров — `hear_radius` у разговора в данных расстановки; решает ядро
    (поле события `heard_by_player`);
  - говорящий вне экрана — стрелка направления (Р47 и Т15);
  - на экране не больше двух строк, новая снизу; время показа — не меньше 1,5 с и не меньше длины
    показанной строки / 15 знаков в секунду (русская строка длиннее английской — время по ней);
    числа — `min_time` и `chars_per_second` в `game/data/settings/subtitles.cfg`;
  - в погоне читаемость важнее полноты: тёмная подложка, крупный кегль, строки тревоги вытесняют
    старые.
- **Настройка игрока** (состав — механики, устройство — архитектура): «Субтитры: все / только
  разговоры / выкл», размер «обычный / крупный». По умолчанию — «все»; если язык интерфейса не
  совпадает с языком озвучки (русский в демо), выключить их можно, но по умолчанию они включены.
- **Связь с подсказками:** код сейфа из разговора `CONV_SAFE` продублирован запиской (З2 у
  уровня) — подсказка не теряется при выключенных субтитрах.
- **Тесты:** `subtitle_hidden_when_line_not_heard`, `subtitle_duration_respects_min_and_length`,
  `max_two_lines_newest_bottom`, `setting_off_hides_all`, `setting_conversations_only`.
- **Приёмка:** на бегу в погоне реплику успевают прочитать (плейтест В5); русские строки
  помещаются в две строки на 1280 × 720.

---

## Блок К3. Мир и охрана

### Т17. Тьма как бонус и индикатор — L, обяз.

- **Ядро:** `vision.rs`: `light_factor(illumination, distance, t)`; ближе `always_seen_distance`
  тьма не помогает. Тела (Т10) берут тот же множитель.
- **Godot:** `game/features/stealth/light_field.gd` (в `GameContext`): источники берутся из
  готовых светильников уровня — `PropFixture.get_light()` (`game/features/level_kit/prop_fixture.gd`)
  с настройками `LampPreset`, плюс группа `stealth_light` для прочих; освещённость точки =
  затухание по дальности × луч тени; бюджет лучей за кадр;
  индикатор `game/ui/hud/light_indicator.gd`.
- **TOML:** `perception.toml [light]` (`dark_threshold`, `dark_factor`, `always_seen_distance`);
  `simulation.toml [light] max_rays_per_tick`.
- **Тесты:** юнит `darkness_slows_detection`, `point_blank_ignores_darkness`; интеграция
  `test_player_in_shadow_spotted_slower`, `test_light_budget_respected`.
- **Приёмка:** FPS с включённым светом не ниже −5 % от текущего (F3, пять точек гавани).

### Т18. Двери — M, обяз.

- **Ядро:** `noise.rs` события `door_open`, `door_slam`; правило «присевший открывает тихо».
- **Godot:** `game/features/world/door.gd` (AnimatableBody3D, `locked`, `key_id`); охрана проходит
  двери сама (открыть → пройти → закрыть через `auto_close_after`), навигация — NavigationLink3D.
- **TOML:** новый `world.toml [doors]` (`open_time`, `auto_close_after`); `noise.toml`.
- **Тесты:** интеграция `test_guard_walks_through_closed_door`, `test_crouched_door_is_quiet`.

### Т19. Этажи и контракт интерьера — L, обяз.

Закладывает Р18: ручные интерьеры сейчас, генератор потом.

- **Godot:**
  - `game/features/level_kit/interior.gd` — корень интерьера: области навигации этажей, входы
    `InteriorEntrance` (вид: `door`, `window`, `hatch`, `roof`), окклюдеры;
  - `harbor_layout.gd` — данные `building_id → путь к сцене интерьера`; генератор гавани ставит
    сцену интерьера внутрь оболочки и **не перезаписывает** её;
  - лестницы между этажами — навмешь, люки — NavigationLink3D;
  - тестовая сцена `game/levels/test_interior/test_interior.tscn` (3 этажа, серые коробки).
- **TOML:** без новых.
- **Тесты:** интеграция `test_guard_patrols_across_floors`, `test_interior_entrances_reachable`,
  `test_generator_preserves_interior_scene`.
- **Приёмка:** FPS в тестовом здании не ниже, чем на улице гавани.

### Т20. Пожарные лестницы — M, обяз. (Р59)

- **Ядро:** `traversal.rs`: правила лестницы (захват, скорость, выход наверху и внизу).
- **Godot:** состояние `climb_state.gd`, `game/features/world/ladder.gd`; коллизия у лестниц
  варианта E. Охрана не лазает (крыши — убежище, Р7).
- **TOML:** `abilities.toml [ladder]`.
- **Тесты:** юнит `ladder_exit_on_top`, интеграция `test_climb_fire_escape_to_roof`.

### Т21. Ключи, записки и сейф — M, обяз. (Р57)

- **Ядро:** `inventory.rs` (ключи по `key_id`, коды), правило «кража ключа с пояса» (со спины,
  незамеченным).
- **Godot:** `key_pickup.gd`, `note.gd` (текст из `strings.csv`), `safe.gd` + `game/ui/safe_dial/`.
- **TOML:** `abilities.toml [pickpocket]`.
- **Тесты:** юнит `locked_door_needs_key`, `pickpocket_needs_unaware_victim`; интеграция
  `test_key_opens_door`.

### Т22. Тревожный колокол — M, обяз. (Р59)

- **Ядро:** `guard_brain.rs`: режим `RaiseAlarm` — заметивший охранник, если игрок не рядом, бежит к
  ближайшему колоколу; по прибытии — событие тревоги и подкрепления.
- **Godot:** `game/features/world/alarm_bell.gd`, точки подкреплений.
- **TOML:** `guards.toml [alarm]` (`ring_time`, `reinforcements`, `max_run_distance`).
- **Тесты:** юнит `alerted_guard_runs_to_bell`, `interrupted_runner_does_not_ring`; интеграция
  `test_bell_rings_and_reinforcements_arrive`.

### Т23. Облава — M, обяз. (Р59)

- **Ядро:** новый модуль `search_coordinator.rs`: делит точки поиска между ищущими охранниками без
  повторов, включает точки у подъёмов на крыши.
- **Слой gdext:** фасад `GuardSquad` (через `GameContext`).
- **TOML:** `guards.toml [search] points_per_guard, min_spacing`.
- **Облава у воды (Р67):** если последняя известная позиция в воде — точки у выходов из воды
  (ступени у пирса, ящик у стенки канала, ящик в бассейне сарая); охрана в воду не заходит. Тест
  `water_sweep_covers_exits`.
- **Облава к крышам (Р50):** если последняя известная позиция выше земли на 2 м и больше или
  контакт потерян сразу после телепорта вверх — точки у подъёмов на крыши и пометка «к крышам»
  (по ней звучит «Проверь крыши!», Т15).
- **Тесты:** юнит `two_guards_get_different_points`, `points_include_roof_access`,
  `roof_sweep_when_last_seen_high`, `no_roof_sweep_on_ground_contact`; интеграция
  `test_search_spreads_guards`.

### Т24. Маркер цели — S, желат.

- **Godot:** `game/ui/hud/objective_marker.gd`; по умолчанию выключен; настройка игрока в
  `user://settings.cfg` (не баланс).
- **Тесты:** интеграция `test_marker_hidden_by_default`.

### Т32. Цель уходит в укрытие при тревоге — M, обяз.

Решение Р27.

**Что отправляет цель в укрытие (Р63):** прозвонил колокол; цель сама увидела героя или бой;
услышала крик тревоги (28 м); найдено тело ближе 30 м. Не отправляют: подозрение, приманка,
далёкая находка тела, поиск без тревоги.

- **Ядро:** `guard_brain.rs`: режим `Flee` для архетипа `noble` — при `Alerted` (или найденном
  теле рядом) идёт к точке укрытия, запирается, остаётся там до конца миссии; поиск не ведёт.
- **Godot:** точка укрытия и запираемая дверь — данные уровня (`RefugePoint` в `%Actors`), дверь из
  Т18 с `key_id`.
- **TOML:** `guards.toml [behaviours.noble]`: `flee_speed`, `flee_on_body_found`.
- **Тесты:** юнит `noble_flees_when_alerted`, `noble_stays_in_refuge`; интеграция
  `test_target_runs_to_refuge_on_alarm` (тестовая сцена; в гавани — после Н01).
- **Приёмка:** после тревоги цель в укрытии, миссия не провалена, в укрытие ведут минимум два пути
  (ключ, окно или люк — требование к Н01).

---

## Блок К4. Бой и способности

Перед Т26 пройти скилл `enemy-design` (телеграфы атак, окна наказания, правила групповой атаки).

### Т25. Здоровье — S, обяз.

- **Ядро:** `health.rs`: урон, смерть, без самовосстановления.
- **Godot:** HUD-полоска; смерть → загрузка (Т07).
- **TOML:** `player.toml [health] max`.
- **Тесты:** юнит `health_does_not_regenerate`; интеграция `test_death_loads_last_save`.

### Т26. Бой: правила — L, обяз.

- **Ядро:** новый модуль `combat.rs`: фазы удара (замах, удар, восстановление), блок, окно
  парирования, открытый охранник → добивание (`EliminationKind::Kill`) или удушение
  (`KnockOut`), токены атаки (одновременно бьют не больше `max_attackers`), попадание по дальности
  и углу (без физических хитбоксов).
- **TOML:** новый `combat.toml`: `[player]`, `[guards.guard.attacks.fast]`,
  `[guards.guard.attacks.heavy]`, `[parry]`, `[tokens]`.
- **Числа и поведение (Р71, Р72):** парирование — окно 0,2 с, затем блок держится сам 0,3 с,
  охранник открыт 1 с; быстрый удар 1,7–2,5 м, ±40°, пауза 0,3–0,5 с, блокируется; сильный (выпад)
  3–5 м, упреждение 0,8 с, пауза 0,5–1 с, не блокируется — только парировать или отойти (до решения
  о пинке, раздел 4.8 решений); бьют не больше 2, в ближнем кольце не больше 3, остальные до 8 м;
  общие паузы отряда — быстрые 2 с, сильные 1 с; серия 2–3 удара, отдых 2,5–3,5 с; здоровье героя
  70, охранника 40; клинок 10, удар охраны 15; блок гасит быстрый удар и отталкивает героя; охранник
  блокирует удар спереди (±60°) с шансом 0,3, без контратаки.
- **Шум боя (Р41):** `combat_clash` — мажорный, 12 м, при блоке, парировании и попадании
  клинком; замах и промах не шумят.
- **Тесты:** юнит `parry_in_window_opens_guard`, `late_parry_takes_damage`,
  `block_stops_fast_attack`, `heavy_attack_breaks_block`, `parry_holds_block_after_window`,
  `only_max_attackers_strike`, `squad_cooldown_closes_attack_kind`, `series_then_rest`,
  `guard_blocks_frontal_strike_sometimes`, `guard_never_blocks_from_behind`,
  `opened_guard_accepts_finisher`, `clash_emits_major_noise`, `whiff_is_silent`.
- **Приёмка:** симуляция в тесте «1×1 по скрипту парирования — игрок выживает; 1×3 — нет».

### Т27. Бой: исполнение — L, обяз.

- **Клавиши (Р66):** удар — клик ЛКМ; блок — держать R; парирование — R в окне; добить — ЛКМ, задушить
  — V.
- **Godot:** `game/features/player/states/combat_state.gd`, вид рук с саблей
  `game/features/player/viewmodel/`, режим охранника «ближний бой» из погони.
- **Ассеты:** руки с коротким клинком от первого лица (Р29; нет — найти CC0 или сделать),
  анимации атак охраны
  (проверить наличие в наборе Quaternius), звуки ударов и блоков.
- **Тесты:** интеграция `test_guard_attacks_in_reach`, `test_parry_then_finisher`.
- **Приёмка:** удар читается до попадания (руками); доля прохождений «напролом» в плейтесте ≤ ⅓
  (Р6).

### Т28. Запас сил и флаконы — M, обяз.

- **Ядро:** новый модуль `resource.rs`: `EnergyPool` (трата, самовосстановление до `regen_cap`,
  пауза `regen_delay`); валидатор: `regen_cap ≥ blink.cost`.
- **Godot:** полоска в HUD, `game/features/pickups/elixir.gd`. Выпить флакон — 1 (Р66).
- **TOML:** `abilities.toml [resource]` (`max`, `regen_rate`, `regen_cap`, `regen_delay`),
  `[blink] cost`, `[pickups] elixir_amount`.
- **Тесты:** юнит `regen_stops_at_cap`, `cannot_blink_without_energy`, `elixir_fills_above_cap`;
  интеграция `test_blink_spends_energy`.

### Т29. Чутьё — M, обяз.

- **Клавиша (Р64):** клик колёсиком мыши.
- **Ядро:** новый модуль `sense.rs`: импульс (длительность, перезарядка, радиус, цена), список
  видимых сквозь стены и их конусы.
- **Godot:** шейдер обводки сквозь стены `game/materials/shaders/sense_outline.gdshader`, конусы
  взгляда (переиспользовать из `stealth_debug_view.gd`).
- **TOML:** `abilities.toml [sense]`.
- **Тесты:** юнит `pulse_reveals_only_in_radius`, `pulse_spends_energy`, `pulse_has_cooldown`;
  интеграция `test_sense_outlines_guard_behind_wall`.

### Т30. Пауза прицела и Секунда — S, время

- **Ядро:** `time_scale.rs`: `combine(sources) -> f32` — берётся сильнейшее замедление; Секунда
  открывает окно устранения заметившего.
- **Godot:** `Engine.time_scale`; мышь не замедляется.
- **TOML:** `abilities.toml [blink] aim_time_scale, aim_still_speed`; `[reflex] scale, duration,
  cooldown`.
- **Тесты:** юнит `slowdowns_do_not_stack`, `reflex_allows_takedown_of_spotter`.

### Т31. Урон от падения — S, обяз. (Р53)

**Статус (2026-12-15):** правило урона по высоте (8 / 17 м) сделано в Т33 (`bdd3a30`): движение шлёт
сигнал урона, но здоровья пока нет. Остаётся — здоровье и смерть с откатом (Т25); раньше блока К4
или нет — вопрос архитектуры (С11 реестра).

- **Поведение (Р53):** урон с высоты падения 8 м, смерть с 17 м; удар сверху гасит урон ниже
  смертельной высоты; смерть — откат к сохранению (Т07).
- **Ядро:** `locomotion.rs` отдаёт высоту и скорость удара → `health.rs`.
- **TOML:** `player.toml [fall_damage]` (`damage_height`, `lethal_height`, кривая урона между
  ними).
- **Тесты:** юнит `no_damage_below_8m`, `damage_between_8_and_17m`, `death_from_17m`,
  `drop_takedown_negates_fall_damage`, `drop_takedown_from_17m_still_kills`; интеграция
  `test_fall_from_tower_loads_last_save`.

---

## Блок Н1. Уровень

Ведёт отдельная **сессия уровня** (Р30); проектирование на бумаге (брифы зданий, метрики) может
начаться раньше кода.

### Н01. Интерьеры 7 зданий — XL, обяз.

**Этап 2 уровня (сборка в Godot) — после архитектуры** (П18 реестра): нужны контракт интерьера
(Т19) и формат данных уровня (С3).

**Размеры зданий и этажей зафиксированы.** *(Изменено 2026-12-15: было «пока предварительные».)*

Особняк цели (L), таможенный склад (L), доходный дом (L), трактир (M), рыбный склад (M), лодочный
сарай (M), каретный сарай (M). Все этажи, вручную, по контракту Т19.

- **Godot:** сцены `game/levels/harbor_district/interiors/<id>.tscn`; ссылки в `harbor_layout.gd`.
- **Тесты:** `harbor_level_tests.gd`: у каждого здания все входы достижимы, все этажи на навмеши,
  новые маршруты в `ROUTES`.
- **Приёмка:** средний FPS по пяти точкам съёмки не ниже 150 при 1280 × 720 без VSync (та же методика, что у вариантов оформления в harbor_district.md) [наша оценка];
  каждое здание сквозное (вход и выход в разные стороны или на крышу).

### Н02. Расстановка по уровню — M, обяз.

Охрана в интерьерах (окна и патрули по этажам), флаконы, бросаемые предметы, ключи, записки,
укрытия для тел, источники света, автоточки, колокол, источники шума гавани. Обновить
[harbor_district.md](../levels/harbor_district.md) (карта, окна патрулей).


### Н03. Побочная цель — S, желат.

Таможенная книга в сейфе начальника порта. `ObjectiveDefinition.Kind.COLLECT_OPTIONAL`,
проверка в `MissionDirector._is_satisfied()`, строки в `strings.csv`. Тест — проходимость и счёт.

### Н04. Несчастный случай — M, обяз. (Р59)

Авария лебёдки: груз над точкой, где стоит цель (о нём подсказывает разговор `CONV_WINCH`, Р58).
`EliminationCause::Accident` в `mission_score.rs` (считается убийством, не обнаружением). Тест —
механизм устраняет цель.

Шум (Р65): действие героя — минорный, 2 м; срыв поддона (за ≈ 1 с до удара) — минорный, 8 м; удар о
террасу — мажорный, 20 м (охрана находит тело цели; героя не видели — не обнаружение).

### Н05. Обучение уровнем — M, обяз.

Безопасная первая встреча с каждой механикой на пути от пирса (скилл, О9); подсказки клавиш
`game/ui/hud/hint_prompt.gd` один раз за прохождение. Приёмка — плейтест: игрок применил каждую
механику без внешней подсказки.

## Блок Н2. Звук и голос

Ведёт отдельная **сессия звука** (Р30).

### Н06. Звуки — L, обяз.

40–80 звуков: шаги по 6 поверхностям (Р44), способности, бой, тела, двери, атмосфера гавани, музыка
тревоги. Источники — CC0 и генерация (скилл `sound-effects`); лицензии — в
`docs/art/audio_licenses.md`. Приёмка — направление шага охранника различимо на слух.

### Н07. Реплики и разговоры — M, обяз.

10–20 реплик × 2–3 голоса, 3–5 разговоров; озвучка только английская, русский — субтитрами (Т35,
П29); ИИ-синтез; запись о раскрытии ИИ-контента в
[open_questions.md](../open_questions.md) п. 8.4. Приёмка — состояние охранника понятно по фразе с
закрытыми глазами.

## Блок Н3. Полировка и плейтест

### Н08. Полировка и плейтест — M, обяз.

Кто играет (П22): сначала владелец, затем знакомые и друзья — файл телеметрии (Т08) и анкета.
Сборки демо пока нигде не публикуются (П20).

План плейтеста по шаблону скилла; коридоры [наша оценка]: «напролом» ≤ ⅓ прохождений и не быстрее
стелса по медиане; `felt_unfair` ≤ 1 из 5; доля тревог от минорного звука ≈ 0; ни один маршрут к
цели не берут больше 60 % тестеров. Разбор — `design_metrics.py`, `metrics_compare.py`.

---

## С чего начать

**Т33 готова** (`bdd3a30`, перемещение по Р40, Р52, Р53). Маленький хвост — **Т34** (шум забирания);
его можно сделать до миграции или первым в К1.

**Затем — миграция кода на целевую архитектуру** (решение владельца с архитектурной сессией:
вся миграция идёт до блока К1; план — `docs/architecture/migration_plan.md`). Потом блок К1:

1. **Т01** — готово (коммит `3549f60`); остаётся ручная проверка подката после Т33.
2. **Т02** — слабый взгляд вверх (S, одна функция ядра).
3. **Т03** — удар сверху: вводит `EliminationKind`, на который опираются Т08, Т09, Т26.
4. **Т07** — сохранения: от них зависят здоровье и бой, а сериализацию проще заложить, пока ядро
   меньше.
5. **Т08** — экран итога и JSONL: телеметрия нужна для каждого следующего плейтеста.
