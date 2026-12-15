# М0. Одна команда проверки и GUT — план исполнения

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** одна команда `tools/check.sh` прогоняет все нынешние проверки ядра и Godot, GUT 9.7.1 установлен и запускается без окна, общие помощники тестов вынесены из `run_tests.gd`.

**Architecture:** shell-скрипт поверх существующих команд (`tools/cargo.sh`, `tools/build_extension.sh`, Godot CLI); тяжёлые шаги Godot — под общим замком ПК через `tools/heavy.sh cpu`. GUT — аддон в `game/addons/gut`, тесты GUT — в `game/tests/gut/`. Старые раннеры (`run_tests.gd`, `harbor_level_tests.gd`) работают как раньше.

**Tech Stack:** bash (Git Bash на Windows, bash на Linux), Godot 4.7.2, GUT 9.7.1, Rust (cargo через `tools/cargo.sh`).

**Spec:** `docs/architecture/migration_plan.md` (шаг М0), `docs/adr/0021-build-ci-assets.md` (раздел «Одна команда проверки»).

## Global Constraints

- Поведение игры не меняется. Код ядра не трогается (кроме чисто форматных правок `cargo fmt`, если `--check` не проходит — отдельным коммитом).
- **Не трогать файлы гавани:** `game/tests/harbor_level_tests.gd`, `game/levels/harbor_district/**` — их сейчас правит другой агент (ворота, О4).
- Тяжёлое — только через `tools/heavy.sh cpu "<что>" -- <команда>`; cargo — через `tools/cargo.sh` (он сам берёт замок). Не вкладывать `heavy.sh` внутрь `heavy.sh`.
- Godot на этом ПК: `<tools>/godot-4.7.2/Godot_v4.7.2-stable_win64_console.exe`. В скриптах путь берётся из переменной `GODOT`, по умолчанию `godot` (так будет в CI на Linux).
- Ничего не коммитить: по итогу — список файлов и вывод проверок оркестратору (П10).
- Писать по-русски в комментариях и документах, идентификаторы — по-английски.
- GUT: без флага `-d` (иначе при ошибке разбора Godot зависает в `debug>`); у каждого запуска Godot есть таймаут.

---

### Task 1: проверка скриптов в репозитории

**Files:**
- Create: `tools/check_scripts.sh` (копия `%USERPROFILE%/.claude/skills/gdscript-knowledge/scripts/check_scripts.sh`)
- Create: `tools/check_scripts.gd` (копия `.../scripts/check_scripts.gd`)

**Interfaces:**
- Produces: `GODOT=<путь> tools/check_scripts.sh` — компилирует все `.gd` проекта `game/`, код выхода 0 при успехе.

- [ ] **Step 1:** Прочитать оба файла скилла целиком, понять, как они находят проект и скрипт `.gd`.
- [ ] **Step 2:** Скопировать в `tools/`, поправить пути так, чтобы скрипт работал из корня репозитория для проекта `game/` (путь к `check_scripts.gd` — рядом со скриптом; проект — `game`). В шапке — комментарий-источник: «из скилла gdscript-knowledge, проверено на Godot 4.7.2».
- [ ] **Step 3:** Запустить: `GODOT=<tools>/godot-4.7.2/Godot_v4.7.2-stable_win64_console.exe tools/heavy.sh cpu "check_scripts" -- tools/check_scripts.sh`. Ожидается код 0 и число скриптов (было 40).
- [ ] **Step 4:** Проверить, что ошибка ловится: временно добавить в новый файл `game/_tmp_broken.gd` строку `var x: int = "a"`, запустить — ожидается ненулевой код и сообщение об ошибке; удалить файл.

### Task 2: `tools/check.sh`

**Files:**
- Create: `tools/check.sh`

**Interfaces:**
- Consumes: `tools/cargo.sh`, `tools/build_extension.sh`, `tools/heavy.sh`, `tools/check_scripts.sh`.
- Produces: `tools/check.sh` (полный прогон) и `tools/check.sh --quick` (fmt, clippy, проверка скриптов); код выхода — первый упавший шаг.

- [ ] **Step 1: Написать скрипт**

```bash
#!/usr/bin/env bash
# Одна команда проверки проекта (ADR-0021). Тот же скрипт — локально, в хуке и в CI.
#
#   tools/check.sh           все шаги
#   tools/check.sh --quick   fmt, clippy, проверка скриптов (для хука перед коммитом)
#
# Godot берётся из $GODOT (по умолчанию `godot`). Тяжёлые шаги идут под общим замком ПК
# (tools/heavy.sh cpu); cargo берёт замок сам через tools/cargo.sh.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
GODOT="${GODOT:-godot}"
GODOT_TIMEOUT="${GODOT_TIMEOUT:-900}"
QUICK=0
[[ "${1:-}" == --quick ]] && QUICK=1

step() { printf '\n=== %s ===\n' "$1"; }
godot_run() {  # godot_run "<что>" <аргументы Godot...>
  local what="$1"; shift
  tools/heavy.sh cpu "$what" -- timeout "$GODOT_TIMEOUT" "$GODOT" --headless --path game "$@"
}

step "cargo fmt --check"
tools/cargo.sh fmt --all --check

step "cargo clippy -D warnings"
tools/cargo.sh clippy --workspace --all-targets -- -D warnings

if (( QUICK == 0 )); then
  step "cargo test"
  tools/cargo.sh test --workspace

  step "сборка расширения"
  tools/build_extension.sh

  step "импорт Godot"
  godot_run "godot import" --import
fi

step "проверка скриптов"
GODOT="$GODOT" tools/heavy.sh cpu "check_scripts" -- tools/check_scripts.sh

if (( QUICK == 0 )); then
  step "тесты игры (run_tests.gd)"
  godot_run "run_tests" -s res://tests/run_tests.gd

  step "тесты гавани (harbor_level_tests.gd)"
  godot_run "harbor_level_tests" -s res://tests/harbor_level_tests.gd

  step "GUT"
  godot_run "gut" -s addons/gut/gut_cmdln.gd -gconfig=res://.gutconfig.json -gexit
fi

printf '\nВсе проверки пройдены%s.\n' "$([[ $QUICK == 1 ]] && echo ' (быстрые)' || true)"
```

- [ ] **Step 2:** `chmod +x tools/check.sh`. Проверить, что `tools/build_extension.sh` и `tools/cargo.sh` сами по себе не требуют аргументов, которые скрипт не передаёт (прочитать их); если `build_extension.sh` уже идёт под замком — оставить как есть, если нет — обернуть его вызов в `tools/heavy.sh cpu "сборка расширения" --`.
- [ ] **Step 3:** Проверить, что `timeout` есть в Git Bash (`command -v timeout`). Если нет — заменить на запуск без таймаута и записать это в отчёт.
- [ ] **Step 4:** Шаг GUT появится после Task 3; до него временно запускать скрипт с закомментированным шагом GUT или выполнять Task 3 раньше прогона.

### Task 3: GUT 9.7.1

**Files:**
- Create: `game/addons/gut/**` (из релиза)
- Create: `game/.gutconfig.json`
- Create: `game/tests/gut/test_smoke.gd`
- Modify: `game/project.godot` (`[editor_plugins]`)
- Modify: `.gitignore` (`game/reports/`)

**Interfaces:**
- Produces: GUT-тесты в `res://tests/gut/` (с подпапками) запускаются `-s addons/gut/gut_cmdln.gd -gconfig=res://.gutconfig.json -gexit`, JUnit — `res://reports/gut-junit.xml`.

- [ ] **Step 1:** Скачать релиз GUT **v9.7.1** с GitHub (`bitwes/Gut`, Releases) в отдельную пустую временную папку в scratchpad; распаковать; убедиться, что внутри `addons/gut/plugin.cfg` версии 9.7.1 и лицензия MIT. Скопировать только `addons/gut` в `game/addons/gut`. Тесты самого GUT не копировать.
- [ ] **Step 2:** Проверка аддона скриптом скилла: `GODOT=... bash %USERPROFILE%/.claude/skills/gdscript-knowledge/scripts/addon_smoke.sh <путь к распакованной папке или git-url@v9.7.1>` (прочитать скрипт, чтобы передать аргумент правильно). Ожидается успех.
- [ ] **Step 3:** Включить плагин в `game/project.godot`: в `[editor_plugins] enabled=PackedStringArray(...)` добавить `"res://addons/gut/plugin.cfg"` (сохранить уже включённые). Проверить `_enable_plugin()` в `addons/gut/gut_plugin.gd`: если он регистрирует автозагрузки — **не** добавлять их в `[autoload]` (у проекта правило «без автозагрузок»), а записать в отчёт, нужны ли они раннеру командной строки.
- [ ] **Step 4:** `game/.gutconfig.json`:

```json
{
  "dirs": ["res://tests/gut/"],
  "include_subdirs": true,
  "prefix": "test_",
  "suffix": ".gd",
  "junit_xml_file": "res://reports/gut-junit.xml",
  "junit_xml_timestamp": false,
  "log_level": 1,
  "should_exit": true
}
```

  Сверить имена ключей с `-gprint_gutconfig_sample` установленной версии и поправить, если отличаются.
- [ ] **Step 5: Написать тест**

```gdscript
extends GutTest
## Проверка, что GUT запускается и расширение stealth_godot загружено.


func test_gut_runs() -> void:
	assert_true(true, "GUT работает")


func test_extension_classes_available() -> void:
	assert_true(ClassDB.class_exists(&"GameConfig"), "класс GameConfig из расширения доступен")
```

- [ ] **Step 6:** Запустить: `GODOT=... tools/heavy.sh cpu "gut" -- timeout 600 $GODOT --headless --path game -s addons/gut/gut_cmdln.gd -gconfig=res://.gutconfig.json -gexit`. Ожидается: 2 теста прошли, код 0, `game/reports/gut-junit.xml` создан.
- [ ] **Step 7:** Проверить, что падение ловится: временно `assert_true(false)` → код 1; вернуть.
- [ ] **Step 8:** Добавить `game/reports/` в `.gitignore`.

### Task 4: общие помощники тестов

**Files:**
- Create: `game/tests/support/scene_helpers.gd`
- Modify: `game/tests/run_tests.gd` (только помощники: `_boot`, `_teardown`, `_guard`, `_place_player`, `_frames`, `_wait_for`, `_check` и подобные; номера строк — `docs/architecture/current_state.md` §5 п. 6)

**Interfaces:**
- Produces: `class_name SceneHelpers` (`extends RefCounted`) со статическими функциями, первым аргументом получающими `SceneTree` (и где нужно — `Main`); сигнатуры повторяют нынешние помощники `run_tests.gd`. Позже ими пользуются GUT-тесты (М1, М12) и `harbor_level_tests.gd` (М11в).

- [ ] **Step 1:** Прочитать помощники в `run_tests.gd` и в `harbor_level_tests.gd` (только чтение!), выписать общее и различия.
- [ ] **Step 2:** Перенести общие помощники в `scene_helpers.gd` без изменения логики. В `run_tests.gd` оставить тонкие обёртки или заменить вызовы на `SceneHelpers.*`.
- [ ] **Step 3:** Прогнать `run_tests.gd` — ожидается 25/25, как до правки.
- [ ] **Step 4:** В `scene_helpers.gd` комментарием отметить, что `harbor_level_tests.gd` переедет на эти помощники в М11в (сейчас его не трогаем — его правит другой агент).

### Task 5: хук и документация

**Files:**
- Create: `tools/hooks/pre-commit`
- Modify: `README.md` (раздел «Тесты»)

- [ ] **Step 1:** `tools/hooks/pre-commit`:

```bash
#!/usr/bin/env bash
# Быстрые проверки перед коммитом. Включить: git config core.hooksPath tools/hooks
exec "$(git rev-parse --show-toplevel)/tools/check.sh" --quick
```

  `chmod +x`. **Не** включать хук (`git config`) — это решит оркестратор.
- [ ] **Step 2:** В `README.md` раздел «Тесты»: первой строкой — `tools/check.sh` (и `--quick`), переменная `GODOT`, как включить хук; список ручных команд оставить ниже как справку. Число тестов ядра — по факту прогона.

### Task 6: полный прогон и отчёт

- [ ] **Step 1:** `GODOT=<tools>/godot-4.7.2/Godot_v4.7.2-stable_win64_console.exe tools/check.sh` — все шаги зелёные. Если `cargo fmt --check` не проходит на нынешнем коде — выполнить `tools/cargo.sh fmt --all`, убедиться, что diff только форматный, и отметить это отдельным пунктом отчёта (оркестратор сделает отдельный коммит).
- [ ] **Step 2:** `tools/check.sh --quick` — зелёный.
- [ ] **Step 3:** Сверить числа тестов с ручным прогоном: ядро (`#[test]`), `run_tests.gd` 25, гавань 9 (× вариантов), GUT 2.
- [ ] **Step 4:** Отчёт: список созданных и изменённых файлов; вывод итоговых строк каждого шага; что не удалось и почему; отличия от плана.
