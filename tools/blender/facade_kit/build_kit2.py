"""Генератор набора фасадов v2 (Ф5): вставки проёмов и обрамления -> GLB + манифест + .blend для превью.

Запуск (лучше через run_locked.sh build2 — под общим замком ПК):
    blender --background --factory-startup --python-exit-code 1 --python tools/blender/facade_kit/build_kit2.py
Аргументы после "--": --params <json>  --modules <json>. Пути GLB, манифеста и .blend — kit2_params.json -> export.

Все числа — kit2_params.json, список модулей — kit2_modules.json. Плоскости стен здесь не строятся:
их строит Godot (FacadeSurfaceBuilder, ADR-0022). Материалы в GLB — только имена и плоский цвет;
Godot подменяет их по имени на .tres (Ф7). Генератор падает при превышении бюджета треугольников,
числа материалов и без вершинного цвета.
"""
import json
import math
import os
import struct
import sys
import time

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from kit_lib import geo, materials, v2_openings, vcolor  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
PARAMS = os.path.join(HERE, "kit2_params.json")
MODULES = os.path.join(HERE, "kit2_modules.json")
GENERATOR = "tools/blender/facade_kit/build_kit2.py"


class KitError(RuntimeError):
    """Деталь нарушила правило набора (бюджет, материалы, вершинный цвет)."""


def load_json(path: str) -> dict:
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def kit_context(P: dict) -> geo.KitContext:
    """KitContext v1 (geo.py без изменений) из разделов v2: повтор box-UV — kit_materials.<имя>.tile_m."""
    tiling = {n: {"tile_m": m["tile_m"]} for n, m in P["kit_materials"].items()
              if not n.startswith("_") and "tile_m" in m}
    return geo.KitContext({"texel": P["texel"], "trim_sheet": P["trim_sheet"], "shading": P["shading"],
                           "tiling_materials": tiling})


def make_materials(P: dict) -> dict:
    return {n: materials.flat_material(n, m["stub"]) for n, m in P["kit_materials"].items() if not n.startswith("_")}


def node_name(P: dict, name: str) -> str:
    """Имя узла после импорта в Godot: недопустимые в имени узла символы -> «_»."""
    return "".join("_" if ch in P["export"]["node_name_invalid"] else ch for ch in name)


# ------------------------------------------------------------------ метрики детали
def tri_count(mesh) -> int:
    mesh.calc_loop_triangles()
    return len(mesh.loop_triangles)


def texel_density(mesh, P: dict) -> dict:
    """Средняя по площади плотность текселей (px/м) по каждому материалу, у которого есть uv_px."""
    uv = mesh.uv_layers.active.data
    acc = {}
    for poly in mesh.polygons:
        mat = mesh.materials[poly.material_index].name
        px = P["kit_materials"][mat].get("uv_px")
        if not px or poly.area < 1e-9:
            continue
        pts = [uv[i].uv for i in poly.loop_indices]
        a_uv = 0.5 * abs(sum(p.x * q.y - q.x * p.y for p, q in zip(pts, pts[1:] + pts[:1])))
        dens = math.sqrt(a_uv * px * px / poly.area)
        s, a = acc.get(mat, (0.0, 0.0))
        acc[mat] = (s + dens * poly.area, a + poly.area)
    return {m: round(s / a, 1) for m, (s, a) in acc.items()}


def extents(mesh, tol: float) -> dict:
    co = [v.co for v in mesh.vertices]
    proj = [c.z for c in co if c.y > tol]
    return {
        "x": (min(c.x for c in co), max(c.x for c in co)),
        "z": (min(c.z for c in co), max(c.z for c in co)),
        "projection": max(0.0, max(c.y for c in co)),
        "projecting_z": [round(min(proj), 4), round(max(proj), 4)] if proj else None,
    }


def _r(v):
    return round(v, 4)


def manifest_entry(P: dict, row: dict, info: dict, obj, mesh) -> dict:
    ext = extents(mesh, P["export"]["projection_tol_m"])
    mats = [m.name for m in mesh.materials]
    glazed = P["openings"]["common"]["glass_material"] in mats
    is_opening = info["family"] == "opening"
    size = info["size_m"] if is_opening else [_r(ext["x"][1] - ext["x"][0]), _r(ext["z"][1] - ext["z"][0]),
                                               _r(ext["projection"])]
    e = {
        "id": row["id"], "name": obj.name, "node": node_name(P, obj.name), "family": info["family"],
        "builder": row["builder"], "budget": row["budget"], "tris": tri_count(mesh),
        "size_m": size, "anchor": info["anchor"], "mount": info["mount"],
        "x_extent_m": [_r(ext["x"][0]), _r(ext["x"][1])],
        "projection_m": _r(ext["projection"]), "projecting_z_m": ext["projecting_z"],
        "top_m": _r(ext["z"][1]), "bottom_m": _r(ext["z"][0]),
        "materials": mats, "glazed": glazed, "texel_px_per_m": texel_density(mesh, P),
        "stack_h_m": None, "run_m": None,
    }
    if is_opening:
        e.update(opening_m=info["opening_m"], arch_rise_m=info["arch_rise_m"], reveal=info["reveal"],
                 reveal_depth_m=info["reveal_depth_m"], surrounds=row["surrounds"])
    return e


def check_rules(P: dict, e: dict) -> None:
    budget = P["budgets"][e["budget"]]
    if e["tris"] > budget:
        raise KitError("%s: %d треугольников, бюджет %s = %d" % (e["name"], e["tris"], e["budget"], budget))
    lim = P["materials_per_module"]["glazed" if e["glazed"] else "plain"]
    if len(e["materials"]) > lim:
        raise KitError("%s: материалов %d (%s), можно %d" % (e["name"], len(e["materials"]), e["materials"], lim))


# ------------------------------------------------------------------ сборка
def build_module(P: dict, row: dict, ctx, mats: dict, coll):
    name = P["export"]["prefix"] + row["id"]
    mb = geo.MeshBuilder(name, ctx)
    info = v2_openings.BUILDERS[row["builder"]](mb, P, row)
    geo.jitter(mb.bm, P, info["seams"], info["jitter"])
    geo.finalize_shading(mb.bm, P)
    mesh = bpy.data.meshes.new(name)
    mb.bm.normal_update()
    mb.bm.to_mesh(mesh)
    mb.bm.free()
    for mname in mb.mat_names:
        mesh.materials.append(mats[mname])
    vcolor.paint(mesh, P["vcolor"]["rules"], info["frame"], P["export"]["vertex_color"])
    obj = bpy.data.objects.new(name, mesh)
    coll.objects.link(obj)
    mod = obj.modifiers.new("WeightedNormal", "WEIGHTED_NORMAL")
    mod.mode = "FACE_AREA"
    mod.weight = P["shading"]["weighted_normal_weight"]
    mod.keep_sharp = True
    e = manifest_entry(P, row, info, obj, mesh)
    check_rules(P, e)
    return obj, e


def reset_scene() -> None:
    """Пустая сцена: повторная сборка в той же сессии не плодит KF_Trim.001 и двойные коллекции."""
    for coll in (bpy.data.objects, bpy.data.meshes, bpy.data.materials, bpy.data.collections):
        for item in list(coll):
            coll.remove(item)


def build(P: dict, modules: dict, out=None) -> list:
    """Собирает все модули в сцене; out — путь GLB (None — без экспорта). Возвращает [(obj, запись манифеста)]."""
    reset_scene()
    mats = make_materials(P)
    ctx = kit_context(P)
    coll = bpy.data.collections.new("KitV2")
    bpy.context.scene.collection.children.link(coll)
    built = [build_module(P, row, ctx, mats, coll) for row in modules["openings"] + modules["surrounds"]]
    if out:
        export_glb(P, [o for o, _ in built], out)
    return built


def export_glb(P: dict, objs: list, path: str) -> None:
    """Пишет GLB во временный файл и заменяет им path только после проверки COLOR_0."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tmp = path + ".tmp.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(
        filepath=tmp, export_format="GLB", use_selection=True, export_apply=True, export_yup=True,
        export_texcoords=True, export_normals=True, export_tangents=False, export_materials="EXPORT",
        export_vertex_color="ACTIVE", export_all_vertex_colors=False,
        export_cameras=False, export_lights=False, export_extras=False, export_animations=False,
        export_copyright=P["export"]["copyright"])
    try:
        check_glb_colors(tmp, len(objs))
    except KitError:
        os.remove(tmp)
        raise
    os.replace(tmp, path)


def check_glb_colors(path: str, expected_meshes: int) -> None:
    """Каждый примитив GLB несёт COLOR_0 (иначе Godot подставит белый и износ ляжет везде)."""
    with open(path, "rb") as fh:
        data = fh.read()
    (json_len,) = struct.unpack_from("<I", data, 12)
    gltf = json.loads(data[20:20 + json_len])
    meshes = gltf.get("meshes", [])
    if len(meshes) != expected_meshes:
        raise KitError("GLB: мешей %d, ожидалось %d" % (len(meshes), expected_meshes))
    for m in meshes:
        for prim in m["primitives"]:
            if "COLOR_0" not in prim["attributes"]:
                raise KitError("GLB: у меша %s нет COLOR_0" % m.get("name"))


def write_manifest(P: dict, entries: list, path: str) -> None:
    doc = {"generator": GENERATOR, "wall_thickness_m": P["grid"]["wall_thickness"],
           "mount_depth_m": P["grid"]["mount_depth"], "vertex_color": P["export"]["vertex_color"],
           "modules": entries}
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        json.dump(doc, fh, ensure_ascii=False, indent=1)
        fh.write("\n")


def parse_args() -> dict:
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    opts = {"params": PARAMS, "modules": MODULES}
    for i in range(0, len(argv), 2):
        key = argv[i].lstrip("-")
        if key not in opts or i + 1 >= len(argv):
            raise SystemExit("неизвестный аргумент: %s" % argv[i])
        opts[key] = argv[i + 1]
    return opts


def main() -> None:
    t0 = time.time()
    opts = parse_args()
    P = load_json(opts["params"])
    M = load_json(opts["modules"])
    out = os.path.join(ROOT, P["export"]["glb"])
    built = build(P, M, out)
    entries = [e for _, e in built]
    write_manifest(P, entries, os.path.join(ROOT, P["export"]["manifest"]))
    blend = os.path.join(ROOT, P["export"]["blend"])
    os.makedirs(os.path.dirname(blend), exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=blend)
    for e in entries:
        print("[kit2] %-34s %4d tris  выступ %.3f  %s  %s" % (
            e["name"], e["tris"], e["projection_m"], ",".join(e["materials"]),
            " ".join("%s=%.0f" % kv for kv in e["texel_px_per_m"].items())))
    print("[kit2] %d модулей, %d треугольников, %s за %.1f с" % (
        len(entries), sum(e["tris"] for e in entries), out, time.time() - t0))


if __name__ == "__main__":
    main()
