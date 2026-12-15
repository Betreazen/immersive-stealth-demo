# М7. Ядро по папкам — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** модули `stealth_core` разложены по папкам областей (ADR-0005), без изменения кода и без изменения публичных путей. Это делается до параллельных веток ядра, чтобы агенты М8, М9, М13, М14 не конфликтовали в `lib.rs` и путях.

**Architecture:** только `git mv` и объявления модулей. Старые пути (`stealth_core::vision`, `crate::locomotion` и т. п.) остаются рабочими через реэкспорт в `lib.rs`, поэтому ни один файл ядра, `stealth_godot` и тестов внутри не меняется.

**Spec:** `docs/adr/0005-layers-and-dependencies.md` («Модули ядра»), `docs/architecture/migration_plan.md` (М7).

## Global Constraints

- Свой git worktree (П24): первым шагом `git lfs checkout`; `tools/local.env` скопировать из основного дерева или задавать `GODOT`.
- Содержимое `.rs` файлов не меняется (кроме `lib.rs` и новых `mod.rs`). Проверка: `git diff -M --stat` показывает переименования со 100 % сходства.
- Новых зависимостей и кода нет. Cargo — `bash tools/cargo.sh`.
- Коммит в ветку worktree, хук не обходить, последняя строка — `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

### Task 1: раскладка

Текущие модули (`rust/crates/stealth_core/src/`): `config`, `vision`, `hearing`, `noise`, `awareness`, `guard_brain`, `traversal`, `locomotion`, `view_feel`, `takedown`, `scheduler`, `rng`, `test_support`, `golden` (папка, тесты).

| Папка | Модули |
|---|---|
| `data/` | `config` |
| `perception/` | `vision`, `hearing`, `noise`, `awareness` |
| `ai/` | `guard_brain` |
| `player/` | `locomotion`, `traversal`, `view_feel`, `takedown` |
| `util/` | `rng`, `scheduler`, `test_support` |
| (на месте) | `golden/` (тесты М2) |

Папки `level/`, `world/`, `combat/`, `mission/` не создавать: их создадут шаги, которые туда что-то кладут.

- [ ] **Step 1:** Прочитать `lib.rs`: какие модули `pub`, какие под `#[cfg(test)]`, какие атрибуты.
- [ ] **Step 2:** `git mv` каждого файла в свою папку; в каждой папке `mod.rs` с `pub mod …;` (видимость — как была в `lib.rs`; `test_support` — под `#[cfg(test)]`, как сейчас).
- [ ] **Step 3:** `lib.rs`: `pub mod data; pub mod perception; …` и реэкспорт прежних путей — `pub use perception::{vision, hearing, noise, awareness};` и т. д., с комментарием «старые пути сохранены реэкспортом; новые модули пишутся по новым путям (ADR-0005)». Для `#[cfg(test)]`-модулей — реэкспорт под тем же атрибутом.
- [ ] **Step 4:** Если `#[path]` или `include_str!` в модулях ссылаются на относительные файлы (например, `golden` читает эталоны, `test_support` — поставляемые TOML) — проверить, что пути строятся от `CARGO_MANIFEST_DIR` и не сломались. Если сломались — остановиться и описать.

### Task 2: проверка и коммит

- [ ] **Step 1:** `bash tools/cargo.sh test --workspace` — все 222 зелёные, включая golden; `bash tools/cargo.sh clippy --workspace --all-targets -- -D warnings`; `bash tools/cargo.sh fmt --all --check`.
- [ ] **Step 2:** `bash tools/build_extension.sh` — `stealth_godot` собирается без правок.
- [ ] **Step 3:** `git diff -M --stat --cached` — все переносы 100 %; изменены только `lib.rs` и новые `mod.rs`.
- [ ] **Step 4:** Полный `bash tools/check.sh` — зелёный.
- [ ] **Step 5:** Коммит: `refactor(core): модули ядра по папкам областей, старые пути — реэкспортом (М7)`.
- [ ] **Step 6:** Отчёт: ветка, хеш, таблица «было → стало», вывод проверок.
