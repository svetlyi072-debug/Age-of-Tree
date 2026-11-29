r"""Превью для музыкального видео ацтеков: воины клином к камере, пирамида на заднем плане.
Cycles (трассировка лучей): физическое небо, солнце с мягкими тенями, отражённый свет, глубина резкости.

Запуск:
    .\blender\run.ps1 blender\ui\aztec_preview.py -TimeoutSec 2400
Результат: art/video/aztec_preview_rt.png (1920×1080, без текста).
"""
import math
from pathlib import Path

import bpy
from mathutils import Vector as V

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / "godot" / "assets" / "models"
OUT = ROOT / "art" / "video" / "aztec_preview_rt.png"

# (юнит, x, y): клин к камере — главный боец впереди, по бокам и дальше остальные
LINEUP = [
    ("cuachicqueh", 0.0, 0.0),
    ("ocelotl", -1.6, 0.8),
    ("cuauhtli", 1.6, 0.8),
    ("tlauitolque", -3.1, 1.8),
    ("tematlatlaque", 3.1, 1.8),
    ("maceualtin", -4.5, 2.9),
    ("maceualtin", 4.5, 2.9),
]
CAM = V((0.3, -8.0, 1.0))
LOOK = V((0.0, 4.0, 2.2))
# направление на солнце: спереди-слева, низко («золотой час»)
SUN_DIR = V((-0.55, -0.7, 0.32)).normalized()


def clear():
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob, do_unlink=True)


def import_glb(path):
    before = set(bpy.data.objects)
    acts = set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(path))
    new = [o for o in bpy.data.objects if o not in before]
    new_acts = [a for a in bpy.data.actions if a not in acts]
    root = bpy.data.objects.new(path.stem, None)
    bpy.context.scene.collection.objects.link(root)
    for o in new:
        if o.parent is None:
            o.parent = root
    idle = next((a for a in new_acts if a.name.lower().startswith("idle")), None)
    for o in new:
        if o.type == "ARMATURE" and idle is not None:
            o.animation_data_create()
            o.animation_data.action = idle
            try:
                if getattr(idle, "slots", None) and len(idle.slots):
                    o.animation_data.action_slot = idle.slots[0]
            except Exception:
                pass
    return root


def sand_material():
    m = bpy.data.materials.new("sand")
    m.use_nodes = True
    nt = m.node_tree
    bsdf = nt.nodes.get("Principled BSDF")
    noise = nt.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 0.35
    noise.inputs["Detail"].default_value = 6.0
    ramp = nt.nodes.new("ShaderNodeValToRGB")
    ramp.color_ramp.elements[0].color = (0.52, 0.38, 0.22, 1.0)
    ramp.color_ramp.elements[1].color = (0.78, 0.63, 0.40, 1.0)
    nt.links.new(noise.outputs["Fac"], ramp.inputs["Fac"])
    nt.links.new(ramp.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = 0.92
    return m


def setup_world():
    s = bpy.context.scene
    world = bpy.data.worlds.new("World")
    s.world = world
    world.use_nodes = True
    nt = world.node_tree
    bg = nt.nodes.get("Background")
    sky = nt.nodes.new("ShaderNodeTexSky")
    ok = False
    for kind in ("NISHITA", "HOSEK_WILKIE", "PREETHAM"):
        try:
            sky.sky_type = kind
            ok = True
            break
        except Exception:
            continue
    if ok and sky.sky_type == "NISHITA":
        sky.sun_elevation = math.asin(SUN_DIR.z)
        sky.sun_rotation = math.atan2(SUN_DIR.x, SUN_DIR.y)
        bg.inputs["Strength"].default_value = 0.35
    elif ok:
        sky.sun_direction = SUN_DIR
        sky.turbidity = 2.6
        sky.ground_albedo = 0.35
        bg.inputs["Strength"].default_value = 0.55
    print("небо:", sky.sky_type if ok else "нет")
    nt.links.new(sky.outputs["Color"], bg.inputs["Color"])
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy = 4.6
    sun.data.angle = math.radians(2.0)
    sun.data.color = (1.0, 0.80, 0.60)
    s.collection.objects.link(sun)
    # свет идёт от солнца к сцене: тёплый боковой свет и длинные мягкие тени
    sun.rotation_euler = (-SUN_DIR).to_track_quat("-Z", "Y").to_euler()


def setup_render():
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = 192
    s.cycles.use_denoising = True
    s.cycles.max_bounces = 8
    s.render.resolution_x, s.render.resolution_y = 1920, 1080
    s.render.film_transparent = False
    try:
        s.view_settings.view_transform = "AgX"
        s.view_settings.look = "AgX - Medium High Contrast"
    except Exception:
        s.view_settings.view_transform = "Filmic"
    s.frame_set(1)


clear()
setup_world()
setup_render()
bpy.ops.mesh.primitive_plane_add(size=400, location=(0, 0, 0))
bpy.context.active_object.data.materials.append(sand_material())

for uid, x, y in LINEUP:
    root = import_glb(MODELS / "aztecs" / uid / f"{uid}.glb")
    root.location = (x, y, 0.0)
    d = CAM - V((x, y, 0.0))
    # модели смотрят в −Y: разворачиваем лицом к камере
    root.rotation_euler = (0, 0, math.atan2(d.x, -d.y))

pyr = import_glb(MODELS / "buildings" / "aztecs" / "pyramid" / "pyramid.glb")
pyr.location = (1.0, 45.0, 0.0)
pyr.scale = (2.4, 2.4, 2.4)
pyr.rotation_euler = (0, 0, math.radians(-8))

cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
cam.data.lens = 34
cam.data.dof.use_dof = True
cam.data.dof.focus_distance = 8.6
cam.data.dof.aperture_fstop = 5.6
bpy.context.scene.collection.objects.link(cam)
bpy.context.scene.camera = cam
cam.location = CAM
cam.rotation_euler = (LOOK - CAM).to_track_quat("-Z", "Y").to_euler()

OUT.parent.mkdir(parents=True, exist_ok=True)
bpy.context.scene.render.filepath = str(OUT)
bpy.ops.render.render(write_still=True)
print("render:", OUT)
