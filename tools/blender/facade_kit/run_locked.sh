#!/usr/bin/env bash
# Build the facade kit and/or render previews under this PC's shared heavy lock (tools/heavy.sh).
#   tools/blender/facade_kit/run_locked.sh build            # textures + meshes + GLB (light, no lock needed)
#   tools/blender/facade_kit/run_locked.sh render [out_dir] [shots]   # kind "cpu": runs alongside other jobs, not during measurements
# Env: BLENDER (default <tools>/blender-5.3/blender.exe), PREVIEW_ENGINE, PREVIEW_SCALE, HEAVY_WHO.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
BLENDER="${BLENDER:-<tools>/blender-5.3/blender.exe}"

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
    "$ROOT/tools/heavy.sh" cpu "blender render previews" -- \
      "$BLENDER" --background "$HERE/_build/kit.blend" --python "$HERE/render_previews.py" -- --scale "${PREVIEW_SCALE:-100}" \
      --out "$out" --engine "${PREVIEW_ENGINE:-EEVEE}" "${extra[@]}"
    ;;
  *)
    echo "usage: $0 build|render [out_dir] [shots]" >&2
    exit 64
    ;;
esac
