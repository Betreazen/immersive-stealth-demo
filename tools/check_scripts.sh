#!/usr/bin/env bash
# Из скилла gdscript-knowledge (scripts/check_scripts.sh), проверено на Godot 4.7.2.
# Отличие от оригинала: запускается из любого места и проверяет проект game/ этого репозитория.
#
# Проверяет все .gd проекта game/ настоящим компилятором GDScript (через check_scripts.gd, Godot 4.5+).
# Проект должен быть импортирован (`godot --headless --path game --import`).
#   GODOT=/путь/к/godot tools/check_scripts.sh [каталог-исключение ...]
# По умолчанию исключаются .godot/ и addons/. Аргументы заменяют исключение addons/, а не дополняют его:
# `tools/check_scripts.sh addons tools` исключит оба каталога, `tools/check_scripts.sh none` проверит и аддоны.
# Код выхода 1, если хотя бы один скрипт не прошёл или проверка не смогла запуститься.
# Ошибки уровня Warn не ломают проверку: строгость задаётся уровнем Error в project.godot.
# В отличие от цикла с `--check-only`, не даёт ложных ошибок на обращения к автозагрузкам по имени.
set -u
godot="${GODOT:-godot}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
checker="$here/check_scripts.gd"
cd "$here/../game" || { echo "no game/ project next to tools/" >&2; exit 1; }
excludes=("${@:-addons}")
find_args=(. -type f -name '*.gd' -not -path './.godot/*')
for dir in "${excludes[@]}"; do
  dir=${dir#./}
  find_args+=(-not -path "./${dir%/}/*")
done

list=$(mktemp)
trap 'rm -f "$list"' EXIT
find "${find_args[@]}" -exec bash -c 'for f; do printf "res://%s\0" "${f#./}"; done' _ {} + > "$list"
total=$(tr -cd '\0' < "$list" | wc -c | tr -d ' ')
[ "$total" -gt 0 ] || { echo "no .gd files to check"; exit 0; }

# Пачки по 200 файлов, чтобы не упереться в лимит длины командной строки.
out=$(xargs -0 -n 200 "$godot" --headless --path . -s "$checker" -- < "$list" 2>/dev/null)
printf '%s\n' "$out" | grep -E '^(FAIL|    )'
checked=$(printf '%s\n' "$out" | sed -n 's/^checked \([0-9]*\) scripts.*/\1/p' | awk '{s+=$1} END {print s+0}')
failed=$(printf '%s\n' "$out" | sed -n 's/^checked [0-9]* scripts, \([0-9]*\) failed/\1/p' | awk '{s+=$1} END {print s+0}')
echo "checked $checked of $total scripts, $failed failed"
# Частая причина в быстром режиме (без импорта): кеш глобальных классов устарел.
if [ "$failed" -ne 0 ] && printf '%s\n' "$out" | grep -qE 'Identifier ("[^"]*" )?not (found|declared)|Could not find type'; then
  echo "Подсказка: новый class_name или свежий клон — запусти tools/check.sh (полный)" \
    "или godot --headless --path game --import и повтори." >&2
fi
if [ "$checked" -ne "$total" ]; then
  echo "checker did not process every file: needs Godot 4.5+ and a project imported with --import" >&2
  exit 1
fi
[ "$failed" -eq 0 ]
