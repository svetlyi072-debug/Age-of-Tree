r"""Катапульта (Китайцы, Осадная мастерская): тяговый требушет без расчёта.

Запуск: .\blender\run.ps1 blender\units\chinese\catapult.py
GDD: 20–25 осадного/рубящего, дальний бой, +10 против зданий, скорость 1.
Образ: высокая А-образная рама из красного лакированного дерева с латунными оковками, длинный метательный
рычаг: на коротком конце пучок тяговых верёвок, на длинном — праща с круглым камнем; колёсная платформа.
Кости: carriage, wheel.FL/FR/BL/BR, arm (ось вращения наверху рамы), sling, stone.
Выстрел: камень прячется в момент броска, летит отдельная модель chinese/boulder/boulder.glb.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V, HIDDEN

LACQ, LACQ_DARK, ROPE, STONE = "#9a2c22", "#6e1f18", "#d8c8a0", "#8f8a82"

u = aot.Unit("catapult", "chinese")
u.view_center, u.view_scale = V((0, 0.45, 1.15)), 4.8
u.death_view = dict(center=(0.1, 0.4, 0.6), scale=5.2)

PIVOT = V((0, 0.10, 2.0))
A = math.radians(40)
T_LONG = PIVOT + V((0, 2.2 * math.cos(A), -2.2 * math.sin(A)))
T_SHORT = PIVOT + V((0, -0.8 * math.cos(A), 0.8 * math.sin(A)))
POUCH = T_LONG + V((0, 0.55, -0.48))
WHEELS = {"FL": V((0.55, -0.65, 0.22)), "FR": V((-0.55, -0.65, 0.22)), "BL": V((0.55, 0.85, 0.22)), "BR": V((-0.55, 0.85, 0.22))}

bones = {"root": ((0, 0, 0), (0, 0, 0.1), None),
         "carriage": ((0, 0, 0.42), (0, -0.3, 0.42), "root"),
         "arm": (PIVOT, T_LONG, "carriage"),
         "sling": (T_LONG, POUCH, "arm"),
         "stone": (POUCH, POUCH + V((0, 0, 0.15)), "sling")}
for k, p in WHEELS.items():
    bones[f"wheel.{k}"] = (p, p + V((0.1 if p.x > 0 else -0.1, 0, 0)), "carriage")
u.rig(bones)

# платформа и колёса
for s, x in (("L", 0.45), ("R", -0.45)):
    u.rbox(f"beam.{s}", (0.11, 2.0, 0.14), (x, 0.10, 0.40), LACQ, "carriage", roundness=0.3)
for i, y in enumerate((-0.65, 0.10, 0.85)):
    u.rbox(f"cross{i}", (1.0, 0.11, 0.11), (0, y, 0.44), LACQ_DARK, "carriage", roundness=0.3)
    u.prism(f"axle{i}", 0.03, -0.62, 0.62, 8, cn.WOOD_DARK, "carriage", aot.Matrix.Translation((0, y, 0.22)) @ aot.rot_m((0, 90, 0))) if i != 1 else None
for k, p in WHEELS.items():
    b, out = f"wheel.{k}", V((1 if p.x > 0 else -1, 0, 0))
    u.disc(f"wheel_rim.{k}", p, out, 0.23, 0.05, cn.IRON_DARK, b, sides=18, rough=0.5)
    u.disc(f"wheel.{k}", p + out * 0.004, out, 0.205, 0.06, cn.WOOD, b, sides=18)
    for j, ang in enumerate((0, 90)):
        u.rbox(f"spoke{j}.{k}", (0.03, 0.40, 0.04), p + out * 0.035, cn.WOOD_DARK, b, rot=(ang, 0, 0), roundness=0.4)
    u.ellipsoid(f"hub.{k}", (0.05, 0.05, 0.05), p + out * 0.04, cn.BRASS, b, rough=0.4)
# А-образная рама, ось наверху
for s, x in (("L", 0.45), ("R", -0.45)):
    for i, y in enumerate((-0.60, 0.80)):
        u.limb(f"post{i}.{s}", V((x, y, 0.45)), V((x * 0.9, PIVOT.y, PIVOT.z)), 0.055, LACQ, "carriage", overlap=0.1)
    u.limb(f"brace.{s}", V((x * 0.97, -0.30, 1.05)), V((x * 0.97, 0.50, 1.05)), 0.04, LACQ_DARK, "carriage", overlap=0.1)
    u.rbox(f"pivot_cap.{s}", (0.10, 0.14, 0.14), V((x * 0.9, PIVOT.y, PIVOT.z)), cn.BRASS, "carriage", roundness=0.4, rough=0.35)
u.prism("pivot_axle", 0.045, -0.46, 0.46, 10, cn.IRON_DARK, "carriage", aot.Matrix.Translation(PIVOT) @ aot.rot_m((0, 90, 0)))
# рычаг, тяговые верёвки, праща с камнем
u.limb("arm", T_SHORT, T_LONG, 0.06, LACQ, "arm", overlap=0.1)
for i, t in enumerate((0.12, 0.3, 0.55, 0.8)):
    u.ellipsoid(f"arm_band{i}", (0.07, 0.025, 0.07), T_SHORT.lerp(T_LONG, t), cn.BRASS, "arm", rot=(50, 0, 0), u=12, v=4,
                rough=0.35)
for i in range(6):
    x = (i - 2.5) * 0.05
    top = T_SHORT + V((x, 0, 0))
    end = V((x * 2.2, T_SHORT.y - 0.25, 0.95))
    u.limb(f"pull_rope{i}", top, end, 0.01, ROPE, "arm", overlap=0.0, u=6, v=4)
    u.ellipsoid(f"pull_toggle{i}", (0.03, 0.03, 0.05), end, cn.WOOD, "arm", u=8, v=6)
for i, dx in enumerate((-0.05, 0.05)):
    u.limb(f"sling_cord{i}", T_LONG, POUCH + V((dx, 0, 0.04)), 0.01, ROPE, "sling", overlap=0.0, u=6, v=4)
u.ellipsoid("sling_pouch", (0.14, 0.10, 0.05), POUCH, cn.LEATHER, "sling")
u.ellipsoid("stone", (0.13, 0.13, 0.12), POUCH + V((0, 0, 0.08)), STONE, "stone", rough=0.9)

u.stage(radius=2.4)
u.renders(closeup_center=(0, 0.6, 1.4))
G = aot.merge
GONE = {"scale": {"stone": HIDDEN}}


def wheels(angle):
    return {"rot": {f"wheel.{k}": (angle, 0, 0) for k in WHEELS}}


u.clip("idle", [(0, {}), (12, {"rot": {"carriage": (0.3, 0, 0)}, "loc": {"carriage": (0, 0, -0.004)}}),
                (24, {"rot": {"sling": (3, 0, 0)}}), (36, {"rot": {"carriage": (-0.2, 0, 0)}})], loop=True)
roll = []
for i in range(9):
    p = 2 * math.pi * i / 8
    roll.append((i * 3, G(wheels(-90 * i / 8), {"rot": {"carriage": (1.0 * math.sin(2 * p), 0.6 * math.sin(p), 0),
                                                       "arm": (2 * math.sin(p), 0, 0)},
                                              "loc": {"carriage": (0, 0, 0.01 * abs(math.sin(2 * p)))}})))
u.clip("walk", roll, loop=True, close=False)
u.clip("attack", [  # рывок верёвок: длинное плечо взлетает, праща хлещет, камень уходит
    (0, {}),
    (5, {"rot": {"arm": (40, 0, 0), "sling": (10, 0, 0)}}),
    (9, {"rot": {"arm": (110, 0, 0), "sling": (40, 0, 0), "carriage": (-1.5, 0, 0)}}),
    (12, {"rot": {"arm": (150, 0, 0), "sling": (100, 0, 0), "carriage": (-2.5, 0, 0)}}),
    (13, G(GONE, {"rot": {"arm": (152, 0, 0), "sling": (115, 0, 0), "carriage": (-2.5, 0, 0)}})),
    (18, G(GONE, {"rot": {"arm": (120, 0, 0), "sling": (60, 0, 0), "carriage": (1.0, 0, 0)}})),
    (26, G(GONE, {"rot": {"arm": (30, 0, 0), "sling": (10, 0, 0)}})),
], loop=True, end=32)
u.clip("death", [  # рама ломается, рычаг падает, платформа оседает на сломанное колесо
    (0, {}),
    (4, {"rot": {"carriage": (0, 6, 0), "arm": (-10, 0, 8), "wheel.FL": (0, 10, 10)}}),
    (9, G(GONE, {"rot": {"carriage": (0, 12, 0), "arm": (-20, 0, 20), "wheel.FL": (0, 18, 20)},
                 "loc": {"carriage": (0, 0, -0.08), "wheel.FL": (0.06, 0, -0.03)}})),
    (14, G(GONE, {"rot": {"carriage": (0, 18, 2), "arm": (-28, 0, 30), "wheel.FL": (0, 22, 24)},
                  "loc": {"carriage": (0, 0, -0.14), "wheel.FL": (0.08, 0, -0.05)}})),
    (20, G(GONE, {"rot": {"carriage": (0, 20, 3), "arm": (-32, 0, 34), "wheel.FL": (0, 22, 26)},
                  "loc": {"carriage": (0, 0, -0.16), "wheel.FL": (0.08, 0, -0.05)}})),
    (26, G(GONE, {"rot": {"carriage": (0, 20, 3), "arm": (-33, 0, 35), "wheel.FL": (0, 22, 26)},
                  "loc": {"carriage": (0, 0, -0.16), "wheel.FL": (0.08, 0, -0.05)}})),
], loop=False)
u.thumbnails()
u.save_and_export()

p = aot.Unit("boulder", "chinese")
p.single_bone_rig()
p.ellipsoid("stone", (0.13, 0.13, 0.12), (0, 0, 0), STONE, "root", rough=0.9)
for i, d in enumerate(((0.08, 0.05, 0.06), (-0.07, -0.06, 0.04), (0.02, -0.08, -0.07))):
    p.ellipsoid(f"lump{i}", (0.06, 0.06, 0.05), d, STONE, "root", rough=0.9)
p.save_and_export()
