#!/usr/bin/env bash
# Запуск cargo в рабочем пространстве rust/ с соблюдением правил этого ПК:
# тяжёлая работа — только под общим замком HEAVY_LOCK и не больше CARGO_JOBS потоков.
# Пример: tools/cargo.sh test --workspace
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOCK="${HEAVY_LOCK:-<pc-lock>/heavy.lock}"
JOBS="${CARGO_JOBS:-4}"
WAIT_SECONDS="${HEAVY_LOCK_WAIT:-600}"

acquire() {
  local waited=0
  while ! (set -o noclobber; printf 'кто: game-engine (Claude, %s)\nчто: cargo %s\nкогда: %s\n' \
      "$$" "$*" "$(date '+%Y-%m-%d %H:%M:%S')" > "$LOCK") 2>/dev/null; do
    if (( waited >= WAIT_SECONDS )); then
      echo "Замок $LOCK занят дольше ${WAIT_SECONDS} с:" >&2
      cat "$LOCK" >&2 || true
      exit 75
    fi
    sleep 5
    waited=$((waited + 5))
  done
  trap 'rm -f "$LOCK"' EXIT INT TERM
}

if [[ -d "$(dirname "$LOCK")" ]]; then
  acquire "$@"
fi

cd "$ROOT/rust"
cargo "$@" -j "$JOBS"
