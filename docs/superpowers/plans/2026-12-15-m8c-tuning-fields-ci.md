# М8в. Поля Р76, профили маскировки, свежесть расширения в хуке, версии CI — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** включить отложенные проверки ниши окна (числа Р76), профили маскировки в `noise.toml` и ссылку на них из данных уровня; убрать дубль перевода в `Variant`; хук сам пересобирает устаревшее расширение; действия CI — на актуальных версиях.

**Spec:** ADR-0001 (данные уровня), ADR-0006 (настройки), ADR-0013 (маскировка), ADR-0021 (CI); решение механик Р76; находки оркестратора о хуке.

## Global Constraints

- Свой git worktree (П24): `git lfs checkout`, `tools/local.env` из основного дерева. Начинать после слияния М9 (модули `data/player.rs`, `data/noise.rs`, `GameConfig.value`).
- Числа — только в TOML, значений по умолчанию в коде нет, неизвестное поле — ошибка, новое поле обязательно и проверяется.
- Поведение игры не меняется (маскировка как механика — Т14, здесь только данные и их проверка).
- Коммиты в ветку worktree по задачам, хук не обходить, последняя строка — `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 0: земля и уличные лестницы (вопросы уровня после А1)

ADR-0001, разделы «Кто строит землю» и «outdoor.toml» — уже дополнены.

- [ ] `level.toml`: обязательное `base_y` — нижняя отметка уровня. Проверка: ниже всех `elevation` зон и дна всей воды.
- [ ] `[[zones]]`: обязательное `support: solid | slab`; `slab_thickness: Option<f32>` — обязательно ровно при `slab`, `positive`.
- [ ] `outdoor.toml [[stairs]]`: `id`, `kind: steps | ramp`, `bottom`, `top`, `width`, `step_count: Option<u32>` (обязательно ровно при `steps`). Проверки: `top.y > bottom.y`; у `steps` подъём одной ступени ≤ предельной ступени игрока (`player.toml [steps]`, найти поле); у `ramp` уклон ≤ предела хождения (найти поле в настройках тела или передвижения; если его нет — не вводить, а отложить тест, как было с нишей). Концы лестницы — в `bounds`.
- [ ] `zone_at` уже различает зоны по высоте — добавить тест «терраса 4,5 над аркадой 0, один прямоугольник».
- [ ] Обновить фикстуры и **данные уровня `game/data/levels/harbor/`**: новые обязательные поля (`base_y`, `support`) — иначе загрузка уровня упадёт. Блоки, которые уровень положил вместо зон, земли или лестниц, не удалять — это решит сессия уровня; в отчёте перечислить, какие кажутся лишними (например, `canal_head`).

### Task 1: ниша окна (Р76)

- [ ] `game/data/tuning/player.toml`, новая секция:

```toml
[openings]
window_niche_min_depth = 0.5   # м: тело в приседе (радиус 0,4) помещается в нишу с запасом 0,1
window_sill_min_height = 0.6   # м: подоконник над полом комнаты изнутри; ниже — это ступень
window_sill_max_height = 1.5   # м: выше — выход изнутри неудобен
# Снаружи подоконник 0,5–2,0 м — правила подъёма (Р52), не это поле.
```

- [ ] `data/player.rs`: `OpeningsTuning` с doc-комментариями, `impl Validate`: все `positive`, `ordered(min, max)`.
- [ ] Включить два теста `#[ignore]` в `tests/level/` и убрать `TODO(М8)`: `shell.wall_thickness ≥ window_niche_min_depth` у зданий с окнами-входами; подоконник окна-входа (`base.y`) над `floor_y` комнаты `leads_to` — в `[window_sill_min_height, window_sill_max_height]`. Тесты: хорошее значение проходит, оба края нарушения дают ошибку с путём поля.
- [ ] Фикстуры (`rust/crates/stealth_core/tests/fixtures/levels/minimal/`, `game/tests/fixtures/levels/minimal/`) — поправить, если перестанут проходить.

### Task 2: профили маскировки (Р76, Р51)

- [ ] `game/data/tuning/noise.toml`:

```toml
[masking.crane]
warning_time = 3.0
active_time = 12.0
rest_times = [30.0]
radius = 14.0

[masking.clock]
warning_time = 2.0
active_time = 11.0
rest_times = [77.0]
radius = 35.0

[masking.surf]
warning_time = 1.0
active_time = 2.0
rest_times = [5.0, 4.0, 6.0, 5.0, 6.0, 4.0]   # по кругу
radius = 8.0   # от кромки воды; форму источника задаёт уровень
```

- [ ] `data/noise.rs`: `masking: BTreeMap<String, MaskingProfile>`, `impl Validate`: времена и радиус `positive`, `rest_times` не пуст и все `positive`. Правило «глушится только минорный шум» — в ядре (Т14), не поле.
- [ ] Данные уровня: проверка, что `masking_sources[].profile` есть в `noise.toml [masking]` — по `GameTuning` (как архетипы). Тест на неизвестный профиль.

### Task 3: один перевод в `Variant`

- [ ] В `stealth_godot` два перевода `serde → toml::Value → Variant`: `variant_convert.rs` (М9) и функция в `level.rs` (М8б). Оставить один (`variant_convert.rs`), `level.rs` переиспользует. GUT-тест `test_level_data.gd` и тест путей настроек — зелёные.

### Task 4: свежесть расширения в хуке

Находка: после слияния ветки с новым gdext-классом хук упал — `--import` не помогает, когда библиотека в `game/bin` старая.

- [ ] В `tools/check.sh --quick` (в начале, до проверки скриптов) и в самопочинке `tools/check_scripts.sh`: если любой файл в `rust/crates/*/src/**`, `rust/Cargo.toml`, `rust/Cargo.lock` или `rust/crates/*/Cargo.toml` новее библиотеки `game/bin/<stealth_godot>.(dll|so)` (или её нет) — печатать «расширение устарело — сборка» и выполнять `bash tools/build_extension.sh`, затем `--import`, затем проверку. Сравнение — `find … -newer` (есть в Git Bash и Linux), без Python.
- [ ] Если копирование библиотеки упало (файл занят запущенным Godot) — понятное сообщение «закрой редактор или игру и повтори», код 1.
- [ ] Проверка: `touch` одного `.rs` → `bash tools/check.sh --quick` сам собирает и проходит; без изменений — сборка не запускается (время `--quick` не растёт).

### Task 5: версии действий CI

- [ ] `.github/workflows/ci.yml`: `actions/checkout`, `actions/cache`, `actions/upload-artifact` — на мажорные версии, которые работают на Node 24 (предупреждение о Node 20 в первом прогоне). Сверить по страницам релизов этих действий (только чтение документации). `dtolnay/rust-toolchain` и `Swatinem/rust-cache` — проверить, нет ли такого же предупреждения.
- [ ] Ключ кэша LFS не менять (`lfs-v1-`).

### Task 6: проверки и отчёт

- [ ] Полный `bash tools/check.sh`; отчёт: ветка, хеши, вывод, какие версии действий и откуда взяты.
