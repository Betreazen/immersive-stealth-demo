# М4. Происхождение ассетов, лицензия проекта, раздел ИИ-контента — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** у каждой группы ассетов в `game/assets/` есть машиночитаемый `PROVENANCE.toml`, `tools/check.sh` проверяет покрытие и разрешённые лицензии; в корне — `LICENSE` («все права защищены»), в README — разделы «ИИ-контент» и «Сторонние ассеты».

**Architecture:** один `PROVENANCE.toml` на группу (папку), действует на все файлы этой папки и вложенных, пока ниже не встретится свой. Проверка — bash-скрипт `tools/check_provenance.sh` (без Python: он работает и в Git Bash, и на Linux CI).

**Spec:** `docs/adr/0021-build-ci-assets.md` («Ассеты и происхождение»), `docs/architecture/migration_plan.md` (М4), решения П25 (лицензия: все права защищены; сторонние ассеты — под своими лицензиями), Р20, Р-3 (раскрытие ИИ-контента).

## Global Constraints

- Работа в своём git worktree (П24); в конце — коммит в ветку worktree (не main, без push), последней строкой `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; хуки не обходить.
- Ассеты (файлы моделей, текстур) не менять, не переименовывать, не удалять.
- `<staging>/` в git не входит (`.gitignore`). Его `provenance.json` читать только из основного дерева `<repo>\assets_staging\` (только чтение) и переносить нужное в `PROVENANCE.toml`.
- В `LICENSE` и README — без имени и почты владельца, только логин GitHub `Betreazen`.
- Тексты — по-русски, кроме `LICENSE` (английский текст из П25).

---

### Task 1: формат

`PROVENANCE.toml`:

```toml
# Происхождение группы ассетов. Действует на все файлы этой папки и вложенных,
# пока ниже не встретится свой PROVENANCE.toml.
source = "Poly Haven"                       # откуда: сайт, генератор, «своё»
url = "https://polyhaven.com/a/wooden_crate_01"
author = "…"                               # автор или студия, как в источнике
license = "CC0-1.0"                         # SPDX-идентификатор или одно из: "proprietary-own", "higgsfield-terms"
license_file = "LICENSE.txt"                # если файл лицензии лежит рядом; иначе убрать строку
date = "2026-12-14"                         # когда взято или сгенерировано
ai_generated = false
# только при ai_generated = true:
# tool = "Higgsfield / Rodin 2.5 fast"
# prompt = "…"                              # из provenance.json
# disclosure = "Сгенерировано ИИ (Higgsfield)"
```

Разрешённые лицензии (список — в начале `tools/check_provenance.sh`): `CC0-1.0`, `CC-BY-4.0`, `MIT`, `OFL-1.1`, `proprietary-own` (сделано в проекте: `kit_original`, свои звуки), `higgsfield-terms` (ИИ-генерация Higgsfield по условиям сервиса).

### Task 2: файлы по группам

- [ ] **Step 1:** Пройти `game/assets/` и выделить группы: каждая папка с `LICENSE.txt` или `README.md` (Poly Haven, Poly Haven v2, ambientCG, Quaternius-наборы, Higgsfield-предметы, `kit_original`), плюс всё, что лежит вне них (например, `game/assets/audio/**`, если есть). Прочитать их `LICENSE.txt` и `README.md`.
- [ ] **Step 2:** Для каждой группы — `PROVENANCE.toml` по данным из этих файлов. Для Higgsfield — `tool`, `prompt`, дату из `<staging>/higgsfield/models/<предмет>/<модель>/provenance.json` той модели, что лежит в игре (сверить по README предмета). Для `kit_original` — `proprietary-own`, источник — «свой набор, Blender, `tools/blender/facade_kit`».
- [ ] **Step 3:** Если у группы не удаётся установить лицензию — **не выдумывать**: `license = "UNKNOWN"` и запись в отчёт (проверка на ней упадёт — это правильно, решит оркестратор).

### Task 3: проверка

- [ ] **Step 1:** `tools/check_provenance.sh`: для каждого файла в `game/assets/` (кроме `*.import`, `*.uid`, `PROVENANCE.toml`, `LICENSE*`, `README*`) ищет ближайший `PROVENANCE.toml` вверх по папкам до `game/assets/`; нет — ошибка с путём. Для каждого `PROVENANCE.toml`: есть поля `source`, `license`, `date`, `ai_generated`; `license` из списка; при `ai_generated = true` есть `tool` и `disclosure`. Код выхода 1 при любой ошибке, вывод — список проблем и итог «проверено N файлов, M групп». Читать TOML построчно `grep`/`sed` (ключ = значение) — поля простые.
- [ ] **Step 2:** Подключить в `tools/check.sh` шагом «происхождение ассетов» и в `--quick` (он быстрый). Вызов — через `bash` (как остальные шаги).
- [ ] **Step 3:** Проверить, что ловит: временно переименовать один `PROVENANCE.toml` → проверка падает с путём файла; вернуть. Временно `license = "WTFPL"` → падает; вернуть.

### Task 4: LICENSE и README

- [ ] **Step 1:** Корневой `LICENSE`:

```text
Copyright (c) 2026 Betreazen. All rights reserved.

Third-party assets in game/assets/ are distributed under their own licenses;
see PROVENANCE.toml next to each asset group.
```

- [ ] **Step 2:** В `README.md` два раздела:
  - **«Лицензия и сторонние ассеты»** — код и собственные ассеты: все права защищены (`LICENSE`); сторонние ассеты — под своими лицензиями (CC0, CC-BY и т. д.), список и источники — в `PROVENANCE.toml` у каждой группы; проверка — `tools/check_provenance.sh`.
  - **«ИИ-контент»** — какие ассеты сделаны генеративным ИИ (предметы Higgsfield: перечислить группы; синтез голосов охраны — когда появится, Р20), что это отмечено полем `ai_generated` и `disclosure` в `PROVENANCE.toml` и в README предмета. Текст раскрытия для страницы игры — `docs/audio/barks.md` §6.3 (ссылкой).

### Task 5: проверки и коммит

- [ ] **Step 1:** `bash tools/check.sh --quick` (сначала сборка расширения и импорт в worktree, если ещё не сделаны: `bash tools/build_extension.sh`, затем импорт Godot через `tools/heavy.sh cpu`).
- [ ] **Step 2:** Коммит в ветку worktree: `chore: происхождение ассетов, лицензия проекта, раздел ИИ-контента (М4)`.
- [ ] **Step 3:** Отчёт: ветка, хеш, список групп с лицензиями, найденные `UNKNOWN`, вывод проверок.
