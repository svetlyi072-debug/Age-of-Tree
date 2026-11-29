r"""Окружение снежного биома (Мидгард, ледяная половина Нараки): ели, пень, горы, ягодный куст, рыбное место.

Это ресурсы карты (GDD §3): деревья дают дерево, горы — камень и железо/обсидиан, кусты и рыба — еду.
Каждая модель — отдельный GLB с одной костью (у рыбного места есть клип idle: круги на воде и прыжок рыбы).

Запуск всех:     .\blender\run.ps1 blender\environment\snow.py -TimeoutSec 1800
Только некоторых: $env:AOT_ONLY = "spruce_a,stump"; .\blender\run.ps1 blender\environment\snow.py
Результат: godot/assets/models/environment/snow/<модель>/<модель>.glb, превью в blender/renders/environment/snow/.
"""
import math
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import bpy

import aot
from aot import HIDDEN, V

BIOME = "snow"
BARK, BARK_DARK, WOOD_CUT = "#5a3e2a", "#3e2a1c", "#c9a36e"
NEEDLE, NEEDLE_DARK = "#2f5a42", "#24473a"
SNOW, SNOW_SHADE = "#eef3f8", "#d5dfe9"
ROCK, ROCK_DARK, ROCK_LIGHT = "#7b7f87", "#5d6169", "#9a9ea6"
LEAF, LEAF_DARK, BERRY = "#3d5f3a", "#2e4a2e", "#c0283a"
FISH, FISH_BACK, RIPPLE = "#a9bccb", "#4f6878", "#d8ecf6"
SNOW_GROUND = "#e4ebf2"


def prop(name, view_center, view_scale):
    u = aot.Unit(name, "environment")
    u.out = aot.REPO / "blender" / "renders" / "environment" / BIOME / name
    u.glb = aot.REPO / "godot" / "assets" / "models" / "environment" / BIOME / name / f"{name}.glb"
    u.blend = aot.REPO / "blender" / "models" / "environment" / f"{BIOME}_{name}.blend"
    u.view_center, u.view_scale = V(view_center), view_scale
    return u


def finish(u, radius, closeup_center, closeup_scale, water=False):
    u.stage(radius=radius, water=water)
    if not water:
        bpy.data.objects["ground"].data.materials[0] = u.mat(SNOW_GROUND, 0.9)
    u.renders(closeup_center=closeup_center, closeup_scale=closeup_scale, back=False)
    if u.clips:
        u.thumbnails()
    u.save_and_export()


def jag_cap(u, name, z0, r, z_tip, color, bone, segs=10, jag=0.22, drop=0.25, rot=0.0, cx=0.0, cy=0.0):
    """Снежная шапка: конус с неровным краем (сосульки-«потёки» чередуются по радиусу и высоте)."""
    verts, faces = [], []
    n = segs * 2
    for k in range(n):
        a = 2 * math.pi * k / n + rot
        rr = r * (1.0 if k % 2 == 0 else 1.0 - jag)
        zz = z0 - (drop * (z_tip - z0) * 0.35 if k % 2 == 0 else 0.0)
        verts.append((cx + rr * math.cos(a), cy + rr * math.sin(a), zz))
    verts.append((cx, cy, z_tip))
    apex = len(verts) - 1
    for k in range(n):
        faces.append((k, (k + 1) % n, apex))
    faces.append(tuple(reversed(range(n))))
    u.poly(name, verts, faces, color, bone)


# ====================================================================== ели
def spruce(name, h, tiers, r0, seed):
    """Ель под снегом: ствол, ярусы хвои (конусы), на каждом ярусе снежная шапка с потёками."""
    u = prop(name, (0, 0, h * 0.45), h * 1.25)
    u.single_bone_rig()
    rnd = random.Random(seed)
    u.limb("trunk", (0, 0, -0.15), (0, 0, h * 0.40), 0.10 + 0.012 * h, BARK, "root", overlap=0.05, u=10, v=6)
    u.ellipsoid("root_flare", (0.26, 0.26, 0.12), (0, 0, 0.02), BARK_DARK, "root", u=10, v=6)
    for k in range(tiers):
        t = k / (tiers - 1)
        z = h * (0.16 + 0.60 * t)
        ch = h * (0.34 - 0.10 * t)
        r = r0 * (1.0 - 0.72 * t) * rnd.uniform(0.93, 1.07)
        if k == tiers - 1:
            ch *= 1.25
        lean = (rnd.uniform(-0.05, 0.05), rnd.uniform(-0.05, 0.05))
        u.cone(f"tier{k}", (lean[0], lean[1], z), (lean[0] * 2, lean[1] * 2, z + ch), r,
               NEEDLE if k % 2 == 0 else NEEDLE_DARK, "root", segs=9)
        f = rnd.uniform(0.30, 0.42)  # доля яруса, оставшаяся зелёной снизу
        jag_cap(u, f"snow{k}", z + ch * f, r * (1.0 - f) * 1.10, z + ch + 0.03, SNOW if k % 2 == 0 else SNOW_SHADE,
                "root", segs=9, rot=rnd.uniform(0, 1), cx=lean[0] * (1 + f), cy=lean[1] * (1 + f))
    u.ellipsoid("snow_mound", (0.55, 0.55, 0.10), (0, 0, 0.0), SNOW, "root", u=12, v=6)
    finish(u, radius=r0 + 1.2, closeup_center=(0, 0, h * 0.55), closeup_scale=h * 0.8)


def spruce_a():
    spruce("spruce_a", 6.0, 5, 1.55, 1)


def spruce_b():
    spruce("spruce_b", 4.6, 4, 1.30, 2)


def spruce_c():
    spruce("spruce_c", 7.4, 6, 1.70, 3)


def stump():
    """Пень на месте срубленной ели."""
    u = prop("stump", (0, 0, 0.3), 2.2)
    u.single_bone_rig()
    m = aot.Matrix.Identity(4)
    u.prism("stump_bark", 0.30, -0.1, 0.42, 10, BARK, "root", m, smooth=False)
    u.disc("stump_cut", (0, 0, 0.43), (0, 0, 1), 0.27, 0.02, WOOD_CUT, "root", sides=10)
    u.ring("stump_rings", (0, 0, 0.445), 0.15, 0.012, "#a9824f", "root", segs=10)
    for k, a in enumerate((20, 140, 260)):
        r = math.radians(a)
        u.limb(f"stump_root{k}", (0.22 * math.cos(r), 0.22 * math.sin(r), 0.12),
               (0.45 * math.cos(r), 0.45 * math.sin(r), -0.02), 0.07, BARK, "root", overlap=0.2, u=8, v=6)
    u.ellipsoid("stump_snow", (0.50, 0.50, 0.08), (0, 0, 0.0), SNOW, "root", u=12, v=6)
    u.ellipsoid("chips", (0.10, 0.06, 0.02), (0.45, -0.2, 0.05), WOOD_CUT, "root", rot=(0, 0, 30), u=8, v=4)
    finish(u, radius=1.0, closeup_center=(0, 0, 0.25), closeup_scale=1.5)


# ====================================================================== горы
def rock_mass(u, name, cx, cy, rx, ry, h, rnd, snow_from, rings=5, segs=11, base=-0.4):
    """Скальный массив: кольца с неровным радиусом и вершина. Верхние грани — снег (отдельная деталь)."""
    rot0 = rnd.uniform(0, 2 * math.pi)
    rows = []
    for i in range(rings):
        t = i / rings
        z = base + (h - base) * t
        shrink = (1.0 - t) ** 0.85
        row = []
        for k in range(segs):
            a = rot0 + 2 * math.pi * (k + rnd.uniform(-0.25, 0.25)) / segs + 0.35 * t
            jit = rnd.uniform(0.80, 1.15)
            row.append((cx + rx * shrink * jit * math.cos(a), cy + ry * shrink * jit * math.sin(a),
                        z + rnd.uniform(-0.12, 0.12) * h * (0 < i)))
        rows.append(row)
    apex = (cx + rnd.uniform(-0.15, 0.15) * rx, cy + rnd.uniform(-0.15, 0.15) * ry, h)
    verts = [p for row in rows for p in row] + [apex]
    ai = len(verts) - 1
    rock_f, snow_f = [], []
    for i in range(rings - 1):
        for k in range(segs):
            a, b = i * segs + k, i * segs + (k + 1) % segs
            c, d = (i + 1) * segs + (k + 1) % segs, (i + 1) * segs + k
            zc = (verts[a][2] + verts[b][2] + verts[c][2] + verts[d][2]) / 4
            rock_f.append((a, b, c, d))  # скала замкнута целиком, снег лежит поверх неё
            if zc > snow_from * h + rnd.uniform(-0.08, 0.08) * h:
                snow_f.append((a, b, c, d))
    top = (rings - 1) * segs
    for k in range(segs):
        rock_f.append((top + k, top + (k + 1) % segs, ai))
        snow_f.append((top + k, top + (k + 1) % segs, ai))
    rock_f.append(tuple(reversed(range(segs))))  # дно
    u.poly(f"{name}_rock", verts, rock_f, ROCK if rnd.random() < 0.5 else ROCK_DARK, "root")
    # снег чуть приподнят над скалой, чтобы не мерцал
    lift = [(x + (x - cx) * 0.015, y + (y - cy) * 0.015, z + 0.03) for x, y, z in verts]
    used = sorted({i for f in snow_f for i in f})
    remap = {old: new for new, old in enumerate(used)}
    u.poly(f"{name}_snow", [lift[i] for i in used], [tuple(remap[i] for i in f) for f in snow_f], SNOW, "root")


def mountain(name, cells, h, peaks, seed):
    """Гора на cells×cells клеток (клетка 2 м): основной массив, отроги, валуны у подножия."""
    half = cells  # полуширина в метрах = cells * 2 / 2
    u = prop(name, (0, 0, h * 0.40), max(half * 2.6, h * 1.6))
    u.single_bone_rig()
    rnd = random.Random(seed)
    rock_mass(u, "main", 0, 0, half * 0.80, half * 0.74, h, rnd, snow_from=0.68, rings=6, segs=12)
    for p in range(peaks):
        a = rnd.uniform(0, 2 * math.pi) if p == 0 else a + rnd.uniform(2.0, 3.5)
        d = half * rnd.uniform(0.40, 0.52)
        rock_mass(u, f"spur{p}", d * math.cos(a), d * math.sin(a), half * 0.48, half * 0.44, h * rnd.uniform(0.45, 0.65),
                  rnd, snow_from=0.72, rings=4, segs=9)
    for k in range(7):
        a = rnd.uniform(0, 2 * math.pi)
        d = half * rnd.uniform(0.75, 0.95)
        s = rnd.uniform(0.25, 0.55) * (1 + 0.1 * cells)
        u.rbox(f"boulder{k}", (s, s * rnd.uniform(0.7, 1.2), s * 0.7), (d * math.cos(a), d * math.sin(a), s * 0.2),
               ROCK_LIGHT if k % 2 else ROCK, "root", rot=(rnd.uniform(-20, 20), rnd.uniform(-20, 20), rnd.uniform(0, 90)),
               roundness=0.45)
        if k % 2 == 0:
            u.ellipsoid(f"boulder{k}_snow", (s * 0.42, s * 0.42, s * 0.14), (d * math.cos(a), d * math.sin(a), s * 0.55),
                        SNOW, "root", u=10, v=6)
    finish(u, radius=half * 1.35, closeup_center=(0, 0, h * 0.4), closeup_scale=max(half * 1.8, h * 1.1))


def mountain_a():
    mountain("mountain_a", 3, 4.6, 1, 11)


def mountain_b():
    mountain("mountain_b", 4, 6.4, 2, 12)


def mountain_c():
    mountain("mountain_c", 5, 8.6, 3, 13)


# ====================================================================== еда
def berry_bush():
    """Куст брусники под снегом: тёмная листва, снежные шапки, гроздья красных ягод."""
    u = prop("berry_bush", (0, 0, 0.35), 2.4)
    u.single_bone_rig()
    rnd = random.Random(21)
    blobs = [((0, 0, 0.30), 0.50), ((0.35, 0.15, 0.22), 0.36), ((-0.32, 0.20, 0.22), 0.38), ((0.10, -0.35, 0.20), 0.34),
             ((-0.20, -0.25, 0.24), 0.32)]
    for k, ((x, y, z), r) in enumerate(blobs):
        u.ellipsoid(f"leaves{k}", (r, r, r * 0.80), (x, y, z), LEAF if k % 2 == 0 else LEAF_DARK, "root", u=12, v=8)
        u.ellipsoid(f"snow{k}", (r * 0.70, r * 0.70, r * 0.30), (x, y, z + r * 0.62), SNOW, "root", u=12, v=6)
    for k in range(16):
        a = rnd.uniform(0, 2 * math.pi)
        x, y, z = blobs[k % 5][0]
        r = blobs[k % 5][1]
        p = V((x + r * 0.95 * math.cos(a), y + r * 0.95 * math.sin(a), z + rnd.uniform(-0.15, 0.25) * r))
        for j in range(3):
            q = p + V((rnd.uniform(-0.05, 0.05), rnd.uniform(-0.05, 0.05), rnd.uniform(-0.04, 0.04)))
            u.ellipsoid(f"berry{k}_{j}", (0.045, 0.045, 0.045), q, BERRY, "root", u=8, v=6, rough=0.35)
    u.ellipsoid("snow_mound", (0.75, 0.75, 0.08), (0, 0, 0.0), SNOW, "root", u=12, v=6)
    finish(u, radius=1.3, closeup_center=(0, 0, 0.3), closeup_scale=1.6)


def fish_spot():
    """Рыбное место: круги на воде и выпрыгивающая рыба (клип idle). Рыба без анимации спрятана."""
    u = prop("fish_spot", (0, 0, 0.2), 3.2)
    u.rig({"root": ((0, 0, 0), (0, 0, 0.1), None),
           "ripple": ((0, 0, 0.02), (0, 0, 0.12), "root"),
           "fish": ((0, 0, 0), (0, 0.2, 0), "root")})
    u.default_pose = {"scale": {"fish": HIDDEN}}
    for k, r in enumerate((0.45, 0.85, 1.25)):
        u.ring(f"ripple{k}_", (0, 0, 0.03), r, 0.025 - 0.005 * k, RIPPLE, "ripple", segs=18)
    u.ellipsoid("fish_body", (0.07, 0.22, 0.08), (0, 0, 0), FISH, "fish", u=12, v=8, rough=0.3)
    u.ellipsoid("fish_back", (0.05, 0.18, 0.04), (0, 0, 0.045), FISH_BACK, "fish", u=10, v=6, rough=0.4)
    u.cone("fish_tail", (0, -0.17, 0), (0, -0.34, 0), 0.07, FISH_BACK, "fish", segs=4)
    for s, x in (("L", 0.045), ("R", -0.045)):
        u.ellipsoid(f"fish_eye.{s}", (0.012, 0.015, 0.015), (x, 0.15, 0.02), "#1a1a1a", "fish", u=6, v=4)
    show = {"scale": {"fish": 1.0}}
    G = aot.merge
    u.clip("idle", [
        (0, {"scale": {"ripple": 1.00}, "loc": {"fish": (0, -0.6, -0.35)}}),
        (12, {"scale": {"ripple": 1.12}, "loc": {"fish": (0, -0.6, -0.35)}}),
        (18, G(show, {"scale": {"ripple": 1.05}, "loc": {"fish": (0, -0.55, -0.20)}, "rot": {"fish": (55, 0, 0)}})),
        (24, G(show, {"scale": {"ripple": 0.96}, "loc": {"fish": (0, -0.05, 0.55)}, "rot": {"fish": (5, 0, 0)}})),
        (30, G(show, {"scale": {"ripple": 1.08}, "loc": {"fish": (0, 0.55, -0.20)}, "rot": {"fish": (-55, 0, 0)}})),
        (34, {"scale": {"ripple": 1.15}, "loc": {"fish": (0, 0.6, -0.35)}}),
    ], loop=True, end=48)
    finish(u, radius=1.8, closeup_center=(0, 0, 0.2), closeup_scale=2.2, water=True)


PROPS = {f.__name__: f for f in (spruce_a, spruce_b, spruce_c, stump, mountain_a, mountain_b, mountain_c, berry_bush,
                                fish_spot)}
only = [s.strip() for s in os.environ.get("AOT_ONLY", "").split(",") if s.strip()]
for name, fn in PROPS.items():
    if only and name not in only:
        continue
    fn()
    print("built:", name)
