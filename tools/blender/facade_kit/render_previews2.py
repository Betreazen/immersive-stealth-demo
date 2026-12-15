"""Превью набора фасадов v2: каталог вставок перед плоской стеной KF_Brick_Red (Ф5, шаг 7).

    tools/blender/facade_kit/run_locked.sh render2 [out_dir] [shots]
    blender --background --factory-startup --python-exit-code 1 --python render_previews2.py -- --out <dir> --shots catalog_openings

Модули собираются заново (build_kit2.build без экспорта). Стена-заглушка — тот же geo.Part.wall_grid,
отверстия чуть шире проёма, чтобы её откосы не мерцали с облицовкой вставок. Кадр «catalog_openings»
пишет два файла: двери и ворота (с люками на земле) и окна; на вставку надето первое обрамление и подоконник.
"""
import math
import os
import sys

import bpy
from mathutils import Euler, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import build_kit2  # noqa: E402
from kit_lib import geo  # noqa: E402



def args() -> dict:
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    o = {"out": os.path.join(HERE, "_build", "shots"), "shots": "catalog_openings"}
    for i in range(0, len(argv), 2):
        o[argv[i].lstrip("-")] = argv[i + 1]
    unknown = [s for s in o["shots"].split(",") if s not in SHOTS]
    if unknown:
        raise SystemExit("неизвестные кадры %s; есть: %s" % (unknown, ", ".join(SHOTS)))
    return o


def place(src, loc, rot=(0.0, 0.0, 0.0)):
    o = src.copy()
    o.hide_render = False
    o.location = loc
    o.rotation_euler = rot
    bpy.context.scene.collection.objects.link(o)
    return o


def wall_with_holes(P, ctx, mats, holes, W, H, name):
    mb = geo.MeshBuilder(name, ctx)
    with mb.part("KF_Brick_Red", ("box",)) as p:
        p.wall_grid(W, H, P["grid"]["wall_thickness"], holes)
    mesh = bpy.data.meshes.new(name)
    mb.bm.to_mesh(mesh)
    mb.bm.free()
    mesh.materials.append(mats["KF_Brick_Red"])
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def lay_row(P, ctx, mats, objs, entries, rows, sill_z, name):
    """Ставит вставки в ряд вдоль X, режет под них стену и надевает первое обрамление каждой ширины."""
    pv = P["preview"]
    pad = pv["hole_pad_m"]
    x = pv["wall_margin_m"]
    holes = []
    for row in rows:
        e = entries[row["id"]]
        w, h = e["opening_m"]
        rise = e["arch_rise_m"] or 0.0
        z = sill_z(row)
        place(objs[row["id"]], (x, 0.0, z))
        hole = dict(x0=x - pad, x1=x + w + pad, z0=max(z - pad, 0.0), z1=z + h)
        if rise:
            hole.update(rise=rise, zt=z + h + rise + pad)
        holes.append(hole)
        fams = row["surrounds"][:1] + [f for f in row["surrounds"][1:] if f == "sill_stone"]
        for fam in fams:
            sid = "%s_%.1fx%.1f" % (fam, w, h) if fam == "surround_stone" else "%s_%.1f" % (fam, w)
            if sid in objs:
                top = entries[sid]["anchor"] != "opening_bottom_left_on_wall_face"
                place(objs[sid], (x, 0.0, z + (h if top else 0.0)))
        x += w + pv["gap_m"]
    W = x - pv["gap_m"] + pv["wall_margin_m"]
    wall_with_holes(P, ctx, mats, holes, W, pv["wall_h_m"], name)
    return W


def setup(P):
    pv = P["preview"]
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.eevee.taa_render_samples = pv["eevee_samples"]
    sc.render.resolution_x, sc.render.resolution_y = pv["resolution"]
    sc.render.image_settings.file_format = "PNG"
    sc.view_settings.view_transform = "AgX"
    sc.view_settings.exposure = pv["exposure"]
    world = bpy.data.worlds.new("Catalog")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs["Strength"].default_value = pv["world_strength"]
    sc.world = world
    sun = bpy.data.objects.new("Sun", bpy.data.lights.new("Sun", "SUN"))
    sun.data.energy = pv["sun_strength"]
    sun.rotation_euler = [math.radians(a) for a in pv["sun_angle_deg"]]
    sc.collection.objects.link(sun)
    ground = bpy.data.meshes.new("Ground")
    x0, y0, x1, y1 = pv["ground_rect_m"]
    ground.from_pydata([(x0, y0, 0), (x1, y0, 0), (x1, y1, 0), (x0, y1, 0)], [], [(0, 1, 2, 3)])
    sc.collection.objects.link(bpy.data.objects.new("Ground", ground))


def shoot(P, out, name, W, H):
    sc = bpy.context.scene
    cam = bpy.data.objects.new("Cam_" + name, bpy.data.cameras.new("Cam_" + name))
    cam.data.type = "ORTHO"
    pv = P["preview"]
    cam.data.ortho_scale = W * pv["ortho_margin"]
    rot = Euler([math.radians(a) for a in pv["camera_euler_deg"]])
    cam.rotation_euler = rot
    fwd = rot.to_matrix() @ Vector((0.0, 0.0, -1.0))
    cam.location = Vector((W / 2, 0.0, H / 2)) - fwd * pv["camera_dist_m"]
    sc.collection.objects.link(cam)
    sc.camera = cam
    sc.render.filepath = os.path.join(out, name + ".png")
    bpy.ops.render.render(write_still=True)
    print("[preview2] записан", sc.render.filepath)


def catalog_openings(P, M, out):
    built = build_kit2.build(P, M, out=None)
    objs = {e["id"]: o for o, e in built}
    entries = {e["id"]: e for _, e in built}
    for o in objs.values():
        o.hide_render = True  # исходники; в кадре — копии
    setup(P)
    walls = [r for r in M["openings"] if r["mount"] == "wall"]
    doors = [r for r in walls if r["budget"] != "window"]
    windows = [r for r in walls if r["budget"] == "window"]
    H = P["preview"]["wall_h_m"]
    # двери и ворота — от земли; на земле перед стеной — люки (+Y модуля -> вверх)
    W = lay_row(P, build_kit2.kit_context(P), build_kit2.make_materials(P), objs, entries, doors,
                lambda r: 0.0, "WallDoors")
    hr = P["preview"]["hatch_row"]
    x = hr["x0"]
    for r in M["openings"]:
        if r["mount"] != "wall":
            place(objs[r["id"]], (x, hr["y"], 0.0), (math.radians(90), 0.0, 0.0))
            x += r["w"] + hr["gap"]
    shoot(P, out, "catalog_openings_doors", W, H)
    for o in list(bpy.context.scene.collection.objects):
        if o.type == "MESH" and o.name not in ("Ground",):
            bpy.data.objects.remove(o)
    sill = P["preview"]["window_sill_m"]
    W = lay_row(P, build_kit2.kit_context(P), build_kit2.make_materials(P), objs, entries, windows,
                lambda r: sill, "WallWindows")
    shoot(P, out, "catalog_openings_windows", W, H)


SHOTS = {"catalog_openings": catalog_openings}


def main():
    o = args()
    P = build_kit2.load_json(build_kit2.PARAMS)
    M = build_kit2.load_json(build_kit2.MODULES)
    os.makedirs(o["out"], exist_ok=True)
    for name in o["shots"].split(","):
        SHOTS[name](P, M, o["out"])


main()
