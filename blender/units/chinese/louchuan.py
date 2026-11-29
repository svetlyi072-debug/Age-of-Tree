r"""Лоучуань (Китайцы, Порт): башенный корабль.

Запуск: .\blender\run.ps1 blender\units\chinese\louchuan.py
GDD: 250 HP, 15–20 колющего, дальность 8 клеток, точность 70%, скорость 3.5.
Образ: широкий корпус, на нём ярусная башня из трёх палуб с красными перилами и зубчатыми парапетами,
на верху павильон под черепичной крышей с загнутыми углами, арбалетчики на средней палубе, красные и
жёлтые знамёна, два паруса с бамбуковыми рейками, вёсла по бортам.
Выстрел: болты арбалетчиков прячутся, летит модель chinese/crossbow_bolt/crossbow_bolt.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V, HIDDEN

HULL, HULL_IN, WALL, ROOF, SAIL, BATTEN = "#6e4426", "#8a5a34", "#5a3a22", "#3f6a5a", "#c9a86a", "#6e5a30"
L, BEAM, GUN, KEEL = 4.6, 1.6, 0.30, -0.30


def sec(t):
    return aot.hull_section(t, BEAM, GUN, KEEL, 0.30, keel_rise=0.4)


u = aot.Unit("louchuan", "chinese")
u.view_center, u.view_scale = V((0, 0, 1.2)), 6.8
u.death_view = dict(center=(0, 0, 0.3), scale=7.0)
OAR_T = (-0.45, -0.15, 0.15, 0.45)
OARS = {}
for s, sx in (("L", 1), ("R", -1)):
    for i, t in enumerate(OAR_T):
        w, zg, _ = sec(t)
        OARS[f"{s}{i}"] = (V((sx * w, t * L / 2, zg - 0.12)), V((sx * (w + 1.3), t * L / 2 + 0.15, -0.05)))
CREW = [V((0.28, -0.45, 1.20)), V((-0.28, -0.15, 1.20))]  # на крыше второго яруса
bones = {"root": ((0, 0, 0), (0, 0, 0.1), None), "ship": ((0, 0, 0), (0, -0.5, 0), "root"),
         "tower": ((0, 0.1, 0.35), (0, 0.1, 1.9), "ship"),
         "sails": ((0, 0, 0.35), (0, 0, 2.8), "ship")}
for k, (a, b) in OARS.items():
    bones[f"oar.{k}"] = (a, b, "ship")
for n, b in enumerate(CREW):
    bones[f"crew{n}"] = (b, b + V((0, 0, 1.0)), "tower")
    bones[f"crew{n}_bolt"] = (b + V((0.05, -0.30, 1.22)), b + V((0.05, -0.70, 1.22)), f"crew{n}")
u.rig(bones)

# корпус и главная палуба
u.hull("hull", L, BEAM, GUN, KEEL, HULL, "ship", inner_color=HULL_IN, sheer=0.30, keel_rise=0.4, stations=24,
       strake_color=cn.WOOD_DARK, strakes=(0.2, 0.4))
u.rbox("deck", (1.25, 3.7, 0.05), (0, 0.0, 0.30), cn.WOOD, "ship", roundness=0.3)
u.rbox("bow_board", (0.7, 0.08, 0.35), (0, -2.15, 0.48), HULL, "ship", rot=(-20, 0, 0), roundness=0.3)
u.ellipsoid("bow_eye.L", (0.02, 0.07, 0.07), (0.33, -1.95, 0.42), cn.WHITE, "ship", u=10, v=6)
u.ellipsoid("bow_eye.R", (0.02, 0.07, 0.07), (-0.33, -1.95, 0.42), cn.WHITE, "ship", u=10, v=6)
# ярусная башня
LEVELS = [((1.30, 2.60, 0.45), (0, 0.10, 0.55)), ((1.00, 1.80, 0.40), (0, 0.25, 1.00)), ((0.70, 1.00, 0.35), (0, 0.40, 1.38))]
for i, (size, c) in enumerate(LEVELS):
    u.rbox(f"level{i}", size, c, WALL, "tower", roundness=0.15)
    top = c[2] + size[2] / 2
    u.rbox(f"rail{i}", (size[0] + 0.04, size[1] + 0.04, 0.05), (c[0], c[1], top - 0.10), cn.RED, "tower", roundness=0.3)
    if i < 2:  # зубчатый парапет
        nx, ny = 4, 8 if i == 0 else 6
        for j in range(nx):
            x = -size[0] / 2 + (j + 0.5) * size[0] / nx
            for y in (c[1] - size[1] / 2, c[1] + size[1] / 2):
                u.rbox(f"merlon{i}_x{j}_{int(y * 100)}", (0.10, 0.06, 0.10), (x, y, top + 0.05), cn.RED_DARK, "tower", roundness=0.3)
        for j in range(ny):
            y = c[1] - size[1] / 2 + (j + 0.5) * size[1] / ny
            for x in (-size[0] / 2, size[0] / 2):
                u.rbox(f"merlon{i}_y{j}_{'l' if x > 0 else 'r'}", (0.06, 0.10, 0.10), (x, y, top + 0.05), cn.RED_DARK, "tower",
                       roundness=0.3)
# павильон наверху: красные столбы, черепичная крыша с загнутыми углами
pc = V((0, 0.40, 1.55))
for ix in (-1, 1):
    for iy in (-1, 1):
        u.limb(f"pillar{ix}{iy}", pc + V((0.28 * ix, 0.40 * iy, 0)), pc + V((0.28 * ix, 0.40 * iy, 0.40)), 0.03, cn.RED, "tower",
               overlap=0.1, u=8, v=6)
        u.cone(f"roof_corner{ix}{iy}", pc + V((0.40 * ix, 0.55 * iy, 0.45)), pc + V((0.52 * ix, 0.70 * iy, 0.58)), 0.04, ROOF,
               "tower", segs=6)
u.rbox("roof", (0.92, 1.20, 0.12), pc + V((0, 0, 0.47)), ROOF, "tower", roundness=0.4)
u.rbox("roof_ridge", (0.10, 0.90, 0.08), pc + V((0, 0, 0.57)), cn.GOLD, "tower", roundness=0.5)
# знамёна
for i, (x, y, col) in enumerate(((0.62, -0.95, cn.RED), (-0.62, -0.95, cn.GOLD), (0.62, 1.20, cn.GOLD), (-0.62, 1.20, cn.RED))):
    u.limb(f"flag_pole{i}", V((x, y, 1.0)), V((x, y, 1.85)), 0.015, cn.LACQUER, "tower", overlap=0.05, u=8, v=6)
    u.slab(f"flag{i}", [(0.0, 0.0), (0.28, 0.02), (0.26, 0.30), (0.0, 0.32)], 0.01, col, "tower",
           aot.Matrix.Translation((x, y, 1.50)) @ aot.rot_m((0, 0, 90 if x > 0 else -90)), rough=0.9)
# два паруса с бамбуковыми рейками
for m, (y, h) in enumerate(((-1.55, 2.4), (1.55, 2.0))):
    u.limb(f"mast{m}", V((0, y, 0.3)), V((0, y, 0.3 + h + 0.2)), 0.045, cn.WOOD_DARK, "sails", overlap=0.05)
    u.rbox(f"sail{m}", (1.0, 0.02, h * 0.62), (0, y + 0.06, 0.3 + h * 0.62), SAIL, "sails", roundness=0.2, rough=0.9)
    for k in range(5):
        z = 0.3 + h * 0.31 + k * h * 0.62 / 4
        u.limb(f"batten{m}_{k}", V((-0.52, y + 0.08, z)), V((0.52, y + 0.08, z)), 0.012, BATTEN, "sails", overlap=0.05, u=6, v=4)
# вёсла
for k, (a, b) in OARS.items():
    d = (b - a).normalized()
    u.limb(f"oar_shaft.{k}", a - d * 0.3, b - d * 0.25, 0.022, cn.WOOD, f"oar.{k}", overlap=0.1, u=8, v=6)
    u.slab(f"oar_blade.{k}", [(-0.05, -0.30), (0.05, -0.30), (0.07, 0.02), (-0.07, 0.02)], 0.016, cn.WOOD, f"oar.{k}",
           aot.tool_frame(b, d, (0, 0, 1)), rough=0.7)
# арбалетчики на средней палубе
for n, b in enumerate(CREW):
    cn.figure(u, f"crew{n}", b, cn.RED, cn.IRON, f"crew{n}")
    xb = aot.tool_frame(b + V((0.05, -0.05, 1.22)), (0, -1, 0), (1, 0, 0))
    u.rbox(f"crew{n}_xb", (0.04, 0.04, 0.50), (0, 0, 0.22), cn.WOOD, f"crew{n}", matrix=xb, roundness=0.4)
    u.limb(f"crew{n}_prod", xb @ V((-0.22, 0, 0.42)), xb @ V((0.22, 0, 0.42)), 0.015, cn.LACQUER, f"crew{n}", overlap=0.1, u=8, v=6)
    u.limb(f"crew{n}_bolt", b + V((0.05, -0.30, 1.22)), b + V((0.05, -0.70, 1.22)), 0.01, cn.WOOD, f"crew{n}_bolt",
           overlap=0.05, u=6, v=4)

u.stage(radius=10.0, water=True)
u.renders(closeup_center=(0, 0.1, 1.5))
G = aot.merge


def bob(p, amp=1.0):
    return {"rot": {"ship": (0.8 * amp * math.sin(p), 1.4 * amp * math.cos(p), 0), "sails": (1.5 * amp * math.sin(2 * p), 0, 0)},
            "loc": {"ship": (0, 0, 0.03 * amp * math.sin(2 * p))}}


def oars(sweep, dip):
    return {"rot": {f"oar.{k}": ((0, dip, sweep) if k[0] == "L" else (0, -dip, -sweep)) for k in OARS}}


def crew(rx, bolts=True):
    pose = {"rot": {f"crew{n}": (rx, 0, 0) for n in range(len(CREW))}, "scale": {}}
    if not bolts:
        pose["scale"] = {f"crew{n}_bolt": HIDDEN for n in range(len(CREW))}
    return pose


u.clip("idle", [(i * 12, bob(2 * math.pi * i / 4)) for i in range(4)], loop=True)
u.clip("walk", [(i * 3, G(bob(2 * math.pi * i / 8, 0.7), oars(-20 * math.cos(2 * math.pi * i / 8), 9 * math.sin(2 * math.pi * i / 8))))
                for i in range(8)], loop=True)
u.clip("attack", [
    (0, {}),
    (5, G(bob(0.5, 0.4), crew(-6))),
    (8, G(bob(0.9, 0.4), crew(-3))),
    (9, G(bob(1.0, 0.4), crew(-3, False))),
    (15, G(bob(1.6, 0.4), crew(10, False))),
], loop=True, end=20)
u.clip("death", [
    (0, {}),
    (4, {"rot": {"ship": (0, 8, 0), "sails": (0, 6, 0)}, "loc": {"ship": (0, 0, -0.08)}}),
    (9, {"rot": {"ship": (3, 16, 0), "sails": (0, 18, 0)}, "loc": {"ship": (0, 0, -0.40)}}),
    (14, {"rot": {"ship": (6, 24, 0), "sails": (0, 32, 0)}, "loc": {"ship": (0, 0, -0.95)}}),
    (20, {"rot": {"ship": (9, 28, 0), "sails": (0, 40, 0)}, "loc": {"ship": (0, 0, -1.80)}}),
    (26, {"rot": {"ship": (10, 30, 0), "sails": (0, 42, 0)}, "loc": {"ship": (0, 0, -3.00)}}),
], loop=False)
u.thumbnails()
u.save_and_export()
