r"""Групповые портреты фракций для меню выбора фракции: все боевые юниты фракции (без добытчиков и кораблей)
вместе — пехота спереди, конница и осада сзади. Модели берутся из экспорта игры (godot/assets/models/<фракция>/<юнит>/<юнит>.glb)
в позе покоя (клип idle), фон прозрачный, тени ложатся на невидимую землю (shadow catcher).

Запуск:
    .\blender\run.ps1 blender\ui\faction_collage.py -TimeoutSec 2400
Результат: blender/renders/factions/<фракция>.png (1000×1000, прозрачный фон). Карточки меню собирает
tools/make_faction_cards.py (фон в цветах фракции) → godot/assets/ui/factions/<фракция>.png.
"""
import math
from pathlib import Path

import bpy
from mathutils import Vector as V
from bpy_extras.object_utils import world_to_camera_view

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / "godot" / "assets" / "models"
OUT = ROOT / "blender" / "renders" / "factions"

# ряды: сзади (крупные — конница и осада), спереди (пехота и стрелки); главный боец — в середине переднего ряда
FACTIONS = {
    "scandinavians": (["ballista", "jarl"], ["axe_thrower", "berserker", "ulfsark"]),
    "aztecs": (["tematlatlaque", "cuauhtli", "tlauitolque"], ["maceualtin", "cuachicqueh", "ocelotl"]),
    "chinese": (["qishe", "catapult", "beiwei", "tieqi"], ["huoqiangshou", "changqiangshou", "bubing", "noushou"]),
}
# мод: AOT_COLLAGE_MOD=<папка мода> — портрет фракции мода из её моделей (models/<юнит>/<юнит>.glb) в <папка>/_renders/factions
MOD = __import__("os").environ.get("AOT_COLLAGE_MOD")
if MOD:
    MODELS = Path(MOD) / "models"
    OUT = Path(MOD) / "_renders" / "factions"
    FACTIONS = {"romans": (["scorpio", "eques", "onager"], ["sagittarius", "princeps", "hastatus", "triarius", "veles"])}
GAP = 0.25  # зазор между соседями в ряду, м


def clear_scene():
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)
    for coll in (bpy.data.meshes, bpy.data.armatures, bpy.data.actions, bpy.data.materials, bpy.data.images, bpy.data.lights,
                 bpy.data.cameras):
        for block in list(coll):
            if block.users == 0:
                coll.remove(block)


def import_unit(faction, uid):
    """Импорт glb юнита: все его объекты под одним пустым корнем; поза — первый кадр клипа idle."""
    path = (MODELS / uid if MOD else MODELS / faction / uid) / f"{uid}.glb"
    before = set(bpy.data.objects)
    acts_before = set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(path))
    new = [ob for ob in bpy.data.objects if ob not in before]
    new_acts = [a for a in bpy.data.actions if a not in acts_before]
    root = bpy.data.objects.new(uid, None)
    bpy.context.scene.collection.objects.link(root)
    for ob in new:
        if ob.parent is None:
            ob.parent = root
    idle = next((a for a in new_acts if a.name.lower().startswith("idle")), None) or next(
        (a for a in new_acts if "idle" in a.name.lower() and "fight" not in a.name.lower()), None)
    for ob in new:
        if ob.type == "ARMATURE":
            ob.animation_data_create()
            if idle is not None:
                ob.animation_data.action = idle
                try:  # Blender 4.4+: у действия есть слоты
                    if getattr(idle, "slots", None) and len(idle.slots):
                        ob.animation_data.action_slot = idle.slots[0]
                except Exception:
                    pass
    print(f"{faction}/{uid}: объектов {len(new)}, клип {idle.name if idle else '—'}")
    return root, new


def bbox(objs):
    """Габариты меш-объектов в мире: (min, max)."""
    bpy.context.view_layer.update()
    lo, hi = V((1e9, 1e9, 1e9)), V((-1e9, -1e9, -1e9))
    for ob in objs:
        if ob.type != "MESH":
            continue
        for c in ob.bound_box:
            w = ob.matrix_world @ V(c)
            lo = V((min(lo.x, w.x), min(lo.y, w.y), min(lo.z, w.z)))
            hi = V((max(hi.x, w.x), max(hi.y, w.y), max(hi.z, w.z)))
    return lo, hi


def layout_row(units, y):
    """Ряд по ширине моделей с зазором GAP, центр ряда — x = 0; немного развёрнуты к зрителю."""
    widths = []
    for root, objs in units:
        lo, hi = bbox(objs)
        widths.append((hi.x - lo.x, (lo.x + hi.x) / 2, (lo.y + hi.y) / 2))
    total = sum(w for w, _, _ in widths) + GAP * (len(widths) - 1)
    x = -total / 2
    for (root, objs), (w, cx, cy) in zip(units, widths):
        px = x + w / 2
        root.location = V((px - cx, y - cy, 0))
        root.rotation_euler = (0, 0, -0.06 * px)
        x += w + GAP


def setup_render():
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = 64
    try:
        s.cycles.use_denoising = True
    except Exception:
        pass
    s.render.film_transparent = True
    s.view_settings.view_transform = "Standard"
    s.render.resolution_x = s.render.resolution_y = 1000
    s.frame_set(1)
    world = bpy.data.worlds.new("World")
    s.world = world
    try:
        world.use_nodes = True
    except Exception:
        pass
    bg = world.node_tree.nodes.get("Background")
    bg.inputs["Color"].default_value = (0.55, 0.58, 0.66, 1.0)
    bg.inputs["Strength"].default_value = 0.85
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 3.6
    sun.data.angle = math.radians(6)
    s.collection.objects.link(sun)
    sun.rotation_euler = V((0.35, 0.45, -1.0)).to_track_quat("-Z", "Y").to_euler()
    # контровой свет сзади-сверху: силуэты отделяются от фона
    rim = bpy.data.objects.new("rim", bpy.data.lights.new("rim", "SUN"))
    rim.data.energy = 2.2
    s.collection.objects.link(rim)
    rim.rotation_euler = V((-0.3, 0.9, -0.5)).to_track_quat("-Z", "Y").to_euler()
    # невидимая земля, на которую падают тени
    bpy.ops.mesh.primitive_plane_add(size=60, location=(0, 0, 0))
    ground = bpy.context.active_object
    ground.is_shadow_catcher = True
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type = "ORTHO"
    s.collection.objects.link(cam)
    s.camera = cam
    return cam


def frame_camera(cam, objs):
    """Ортокамера спереди-сбоку и сверху; кадр — по самим вершинам моделей (в позе), с полями 7%."""
    bpy.context.view_layer.update()
    az, el = math.radians(16), math.radians(26)
    d = V((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)))
    lo, hi = bbox(objs)
    center = (lo + hi) / 2
    cam.location = center + d * 60
    cam.rotation_euler = (center - cam.location).to_track_quat("-Z", "Y").to_euler()
    bpy.context.view_layer.update()
    inv = cam.matrix_world.inverted()
    dg = bpy.context.evaluated_depsgraph_get()
    xs, ys = [], []
    for ob in objs:
        if ob.type != "MESH":
            continue
        ev = ob.evaluated_get(dg)
        me = ev.to_mesh()
        for v in me.vertices:
            p = inv @ (ev.matrix_world @ v.co)
            xs.append(p.x)
            ys.append(p.y)
        ev.to_mesh_clear()
    cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    w, h = max(xs) - min(xs), max(ys) - min(ys)
    cam.location = cam.matrix_world @ V((cx, cy - h * 0.03, 0))
    cam.data.ortho_scale = max(w, h) * 1.14
    print(f"камера: кадр {w:.1f} × {h:.1f} м")


OUT.mkdir(parents=True, exist_ok=True)
for faction, (back, front) in FACTIONS.items():
    clear_scene()
    cam = setup_render()
    back_units = [import_unit(faction, u) for u in back]
    front_units = [import_unit(faction, u) for u in front]
    layout_row(front_units, 0.0)
    _, hi_f = bbox([o for _, objs in front_units for o in objs])
    depth = max((bbox(objs)[1].y - bbox(objs)[0].y) for _, objs in back_units) if back_units else 0
    layout_row(back_units, hi_f.y + 1.1 + depth / 2)
    all_objs = [o for _, objs in back_units + front_units for o in objs]
    frame_camera(cam, all_objs)
    bpy.context.scene.render.filepath = str(OUT / f"{faction}.png")
    bpy.ops.render.render(write_still=True)
    print("render:", OUT / f"{faction}.png")
