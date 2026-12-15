# М9. Конвейер настроек — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `config.rs` (≈ 1850 строк) разделён на модули доменов с общим трейтом `Validate`; повторяющиеся проверки — помощники `Scope`; GDScript читает настройки по пути (`GameConfig.get`/`section`) вместо ручных «видов». Поведение, числа и тексты ошибок не меняются.

**Spec:** `docs/adr/0006-data-pipeline.md` (версий схемы в файлах нет; пресетов сложности в миграции нет — только формат их не исключает; F6 — перечитать в отладке), `docs/architecture/migration_plan.md` (М9).

## Global Constraints

- Свой git worktree (П24): первым шагом `git lfs checkout`; `tools/local.env` из основного дерева.
- Поведение, числа, состав полей TOML и **тексты ошибок** не меняются. Поставляемые TOML не трогать.
- Путь `crate::config::{Validator, Scope, GameTuning, …}` и `stealth_core::config::…` сохраняется реэкспортом: параллельно шаг М8 пишет `level/` и ссылается на `crate::config::{Validator, Scope}`. Не трогать `src/level/` и `stealth_godot/src/level.rs`, если они появятся в main.
- Все 222+ теста ядра, эталоны `golden` (39) и эталон стелса GUT (21) зелёные после каждого коммита.
- Cargo — `bash tools/cargo.sh`; Godot — через `tools/heavy.sh cpu`.
- Коммиты в ветку worktree по задачам, хук не обходить, последняя строка — `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 1 (М9а): эталон текстов ошибок

- [ ] Тест `data/error_texts.rs` (под `#[cfg(test)]`): набор испорченных копий поставляемых TOML (в памяти: прочитать файл, заменить одну строку, разобрать) — по одному случаю на каждый вид ошибки: неизвестное поле, нет поля, не число, `positive`, `non_negative`, `ordered`, нарушение связи доменов (например, `regen_cap` против цены телепорта — найти фактические связи в `GameTuning::validate_links` или аналоге), неизвестный профиль. Ожидаемый текст ошибки — фактический, снятый на нынешнем коде, записать константами.
- [ ] Коммит: `test(core): эталон текстов ошибок настроек (М9а)`.

### Task 2 (М9б): `Validator`, `Scope`, трейт

- [ ] Перенести `Validator`, `Scope` и трейт `Validate` в `data/validate.rs`; трейт сделать `pub(crate)`; `config` реэкспортирует их по прежним путям.
- [ ] Помощники `Scope`: те, что есть (`positive`, `non_negative`, `ordered`, …), плюс недостающие, которые реально повторяются в нынешних ручных проверках (`in_range`, `at_least` и т. п. — добавлять только при втором случае использования). Отдельные `if` в проверках, которые повторяют помощник, заменить вызовом.
- [ ] `impl Validate` у **всех** типов настроек, у которых сейчас одноимённые методы без трейта.
- [ ] Эталон текстов ошибок и все тесты — зелёные. Коммит: `refactor(core): общий Validate и помощники Scope (М9б)`.

### Task 3 (М9в): домены по файлам

- [ ] Каждый файл `game/data/tuning/<domain>.toml` → модуль `data/<domain>.rs` со своими типами и `impl Validate`. `data/config.rs` остаётся только с `GameTuning` (список доменов, загрузка, проверка связей) и реэкспортами — цель: новый домен = один модуль + строка в структуре + строка в списке (ADR-0006).
- [ ] Ни один файл не больше ~600 строк; публичные пути (`stealth_core::config::PlayerTuning` и т. п.) сохранены реэкспортом, чтобы `stealth_godot` и остальное ядро не менялись в этой задаче.
- [ ] `git diff -M` показывает перенос кода, а не переписывание. Все тесты и эталоны зелёные. Коммит: `refactor(core): настройки по модулям доменов (М9в)`.

### Task 4 (М9г): доступ к настройкам из GDScript по пути

- [ ] В `stealth_godot/src/config.rs`: `#[func] fn get(path: GString) -> Variant` и `#[func] fn section(path: GString) -> Dictionary` — значение и раздел по пути `"player.locomotion.walk_speed"`, через общий перевод `serde` → `toml::Value` → `Variant` (если М8б уже в main — переиспользовать его функцию перевода; если нет — написать в `stealth_godot/src/variant_convert.rs`, а М8б потом переиспользует). Неизвестный путь — `push_error` с путём и `Variant::nil()`.
- [ ] Найти в GDScript все обращения к ручным «видам» настроек (`*TuningView`, `config.player()`, `vision_of`, … — список в `docs/architecture/current_state.md` §5 п. 4 и в `docs/architecture/audit_m3.md`), заменить на `get`/`section` с путями-константами вверху скрипта (`const WALK_SPEED_PATH := "player.locomotion.walk_speed"`).
- [ ] GUT-тест `game/tests/gut/core/test_config_paths.gd`: собирает все константы `*_PATH` из скриптов `game/**/*.gd` (кроме `addons/`) простым разбором текста и проверяет, что `GameConfig.get` по каждому возвращает не `nil`.
- [ ] Удалить ручные виды из `stealth_godot/src/config.rs`, которые больше никто не читает (проверить поиском и `audit_m3.md`). Вид, который ещё нужен Rust-коду gdext, оставить.
- [ ] Полный `bash tools/check.sh` зелёный. Коммит: `refactor: настройки в GDScript по пути вместо ручных видов (М9г)`.

### Task 5: перечитывание — F6

- [ ] Действие `debug_reload_tuning` в `game/core/input_actions.gd` и в `project.godot [input]` — **F6**, только в отладочной сборке (ADR-0006, ADR-0012, С1). Проверить, что сейчас перечитывание висит на F5 (`main.gd`, `InputActions.RELOAD_TUNING`), и перевесить на F6; F5 освободить под быстрое сохранение (само сохранение — Т07, не здесь). README — строка про F6.
- [ ] Коммит: `chore: перечитывание настроек — F6 в отладке (С1)`.

### Task 6: отчёт

Ветка и хеши; размеры файлов до и после; список удалённых видов и заменённых обращений в GDScript; вывод `cargo test`, `golden`, GUT, полного `check.sh`.
