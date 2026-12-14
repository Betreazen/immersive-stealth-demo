#!/usr/bin/env bash
# Build the facade kit and/or render previews under this PC's shared heavy lock.
#   tools/blender/facade_kit/run_locked.sh build            # textures + meshes + GLB (light, no lock needed)
#   tools/blender/facade_kit/run_locked.sh render [out_dir] [shots]   # takes <pc-lock>\heavy.lock
# Env: BLENDER (default <tools>/blender-5.3/blender.exe), HEAVY_LOCK, HEAVY_LOCK_WAIT (s), PREVIEW_ENGINE.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
BLENDER="${BLENDER:-<tools>/blender-5.3/blender.exe}"
LOCK="${HEAVY_LOCK:-<pc-lock>/heavy.lock}"
WAIT_SECONDS="${HEAVY_LOCK_WAIT:-1800}"

acquire() {
  local waited=0
  while ! (set -o noclobber; printf 'кто: game-engine facade kit (Claude, pid %s)\nчто: blender %s\nкогда: %s\n' \
      "$$" "$*" "$(date '+%Y-%m-%d %H:%M:%S')" > "$LOCK") 2>/dev/null; do
    if (( waited >= WAIT_SECONDS )); then
      echo "Lock $LOCK busy for more than ${WAIT_SECONDS}s:" >&2
      cat "$LOCK" >&2 || true
      exit 75
    fi
    sleep 10
    waited=$((waited + 10))
  done
  trap 'rm -f "$LOCK"' EXIT INT TERM
}

cmd="${1:-build}"
case "$cmd" in
  build)
    "$BLENDER" --background --factory-startup --python "$HERE/build_kit.py" -- "${@:2}"
    ;;
  render)
    out="${2:-$HERE/_build/shots}"
    shots="${3:-}"
    extra=()
    [[ -n "$shots" ]] && extra=(--shots "$shots")
    [[ -d "$(dirname "$LOCK")" ]] && acquire "render previews"
    "$BLENDER" --background "$HERE/_build/kit.blend" --python "$HERE/render_previews.py" -- --scale "${PREVIEW_SCALE:-100}" \
      --out "$out" --engine "${PREVIEW_ENGINE:-EEVEE}" "${extra[@]}"
    ;;
  *)
    echo "usage: $0 build|render [out_dir] [shots]" >&2
    exit 64
    ;;
esac
