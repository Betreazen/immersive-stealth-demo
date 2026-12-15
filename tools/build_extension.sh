#!/usr/bin/env bash
# Собирает GDExtension и кладёт библиотеку туда, где её ищет game/stealth.gdextension.
# Использование: tools/build_extension.sh [debug|release]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${1:-debug}"
case "$PROFILE" in
  debug) FLAGS=() ;;
  release) FLAGS=(--release) ;;
  *) echo "Профиль: debug или release" >&2; exit 64 ;;
esac

bash "$ROOT/tools/cargo.sh" build -p stealth_godot "${FLAGS[@]}"

case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) LIB="stealth_godot.dll" ;;
  Darwin) LIB="libstealth_godot.dylib" ;;
  *) LIB="libstealth_godot.so" ;;
esac

mkdir -p "$ROOT/game/bin"
# Одинаковую библиотеку не копируем: на Windows её держит любой запущенный Godot, и cp упал бы.
if cmp -s "$ROOT/rust/target/$PROFILE/$LIB" "$ROOT/game/bin/$LIB"; then
  echo "Готово: game/bin/$LIB ($PROFILE) уже актуальна"
  exit 0
fi
cp "$ROOT/rust/target/$PROFILE/$LIB" "$ROOT/game/bin/$LIB"
echo "Готово: game/bin/$LIB ($PROFILE)"
