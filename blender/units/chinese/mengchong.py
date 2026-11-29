r"""Мэнчун (Китайцы, Порт): таранный корабль.

Запуск: .\blender\run.ps1 blender\units\chinese\mengchong.py
GDD: 400 HP, 40–50 осадного, ближний бой (таран), скорость 3.
Образ: длинный низкий корпус, целиком закрытый выпуклой бронированной крышей из сыромятных кож
с железными заклёпками, оружейные порты и вёсла по бортам, мощный железный таран на носу,
красное знамя на кормовом шесте. Атака — разгон и удар тараном.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V

HULL, HULL_IN, HIDE, HIDE_DARK = "#5a3a22", "#7a5434", "#7a5a3a", "#5e4228"
L, BEAM, GUN, KEEL = 4.2, 0.95, 0.22, -0.28


def sec(t):
    return aot.hull_section(t, BEAM, GUN, KEEL, 0.25)


u = aot.Unit("mengchong", "chinese")
u.view_center, u.view_scale = V((0, -0.2, 0.4)), 6.0
u.death_view = dict(center=(0, 0, 0.0), scale=6.2)
OAR_T = (-0.45, -0.25, -0.05, 0.15, 0.35, 0.55)
OARS = {}
for s, sx in (("L", 1), ("R", -1)):
    for i, t in enumerate(OAR_T):
        w, zg, _ = sec(t)
        OARS[f"{s}{i}"] = (V((sx * w, t * L / 2, zg - 0.08)), V((sx * (w + 1.0), t * L / 2 + 0.12, -0.05)))
bones = {"root": ((0, 0, 0), (0, 0, 0.1), None), "ship": ((0, 0, 0), (0, -0.5, 0), "root"),
         "banner": ((0, 1.95, 0.5), (0, 1.95, 1.6), "ship")}
for k, (a, b) in OARS.items():
    bones[f"oar.{k}"] = (a, b, "ship")
u.rig(bones)

u.hull("hull", L, BEAM, GUN, KEEL, HULL, "ship", inner_color=HULL_IN, sheer=0.25, stations=24, strake_color=cn.WOOD_DARK,
       strakes=(0.2, 0.4))
# бронированная крыша из кож с заклёпками и коньком
u.ellipsoid("roof", (0.50, 1.80, 0.40), (0, 0.10, 0.22), HIDE, "ship", u=24, v=14, rough=0.9)
u.rbox("roof_ridge", (0.08, 3.0, 0.06), (0, 0.10, 0.62), HIDE_DARK, "ship", roundness=0.5)
for i, y in enumerate((-1.2, -0.7, -0.2, 0.3, 0.8, 1.3)):
    k = math.sqrt(max(0.0, 1 - ((y - 0.10) / 1.80) ** 2))
    u.ellipsoid(f"roof_band{i}", (0.50 * k + 0.008, 0.02, 0.40 * k + 0.008), (0, y, 0.22), HIDE_DARK, "ship", u=20, v=8)
    for j, a in enumerate((25, 55, 90, 125, 155)):
        ar = math.radians(a)
        p = V((0.50 * k * math.cos(ar), y + 0.25, 0.22 + 0.40 * k * math.sin(ar)))
        if k > 0.3:
            u.ellipsoid(f"rivet{i}_{j}", (0.018, 0.018, 0.018), p * 1.0, cn.IRON, "ship", u=8, v=6, rough=0.45)
u.rbox("lookout", (0.30, 0.03, 0.04), (0, -1.55, 0.40), cn.DARK, "ship", rot=(-30, 0, 0), roundness=0.5)
# таран
u.cone("ram", V((0, -2.0, 0.06)), V((0, -2.60, 0.02)), 0.13, cn.IRON, "ship", segs=8)
u.ellipsoid("ram_collar", (0.15, 0.08, 0.15), (0, -2.02, 0.06), cn.IRON_DARK, "ship", rough=0.45)
u.cone("ram_beak", V((0, -2.05, 0.20)), V((0, -2.40, 0.12)), 0.05, cn.IRON_DARK, "ship", segs=6)
# оружейные порты и вёсла
for s, sx in (("L", 1), ("R", -1)):
    for i, t in enumerate((-0.35, -0.15, 0.05, 0.25, 0.45)):
        w, zg, _ = sec(t)
        u.ellipsoid(f"port{i}.{s}", (0.02, 0.06, 0.04), (sx * (w * 0.98), t * L / 2 + 0.1, zg + 0.10), cn.DARK, "ship", u=8, v=6)
for k, (a, b) in OARS.items():
    d = (b - a).normalized()
    u.limb(f"oar_shaft.{k}", a - d * 0.2, b - d * 0.22, 0.02, cn.WOOD, f"oar.{k}", overlap=0.1, u=8, v=6)
    u.slab(f"oar_blade.{k}", [(-0.045, -0.26), (0.045, -0.26), (0.06, 0.02), (-0.06, 0.02)], 0.015, cn.WOOD, f"oar.{k}",
           aot.tool_frame(b, d, (0, 0, 1)), rough=0.7)
# красное знамя на корме
u.limb("banner_pole", V((0, 1.95, 0.40)), V((0, 1.95, 1.65)), 0.02, cn.LACQUER, "banner", overlap=0.05, u=8, v=6)
u.slab("banner_cloth", [(0.0, 0.0), (0.40, 0.03), (0.38, 0.34), (0.0, 0.36)], 0.012, cn.RED, "banner",
       aot.Matrix.Translation((0.0, 1.95, 1.25)) @ aot.rot_m((0, 0, 90)), rough=0.9)
u.ellipsoid("banner_finial", (0.03, 0.03, 0.04), (0, 1.95, 1.67), cn.GOLD, "banner", u=8, v=6)

u.stage(radius=9.0, water=True)
u.renders(closeup_center=(0, -1.8, 0.4))
G = aot.merge


def bob(p, amp=1.0):
    return {"rot": {"ship": (0.9 * amp * math.sin(p), 1.6 * amp * math.cos(p), 0), "banner": (0, 0, 8 * amp * math.sin(p))},
            "loc": {"ship": (0, 0, 0.025 * amp * math.sin(2 * p))}}


def oars(sweep, dip):
    return {"rot": {f"oar.{k}": ((0, dip, sweep) if k[0] == "L" else (0, -dip, -sweep)) for k in OARS}}


u.clip("idle", [(i * 12, bob(2 * math.pi * i / 4)) for i in range(4)], loop=True)
u.clip("walk", [(i * 3, G(bob(2 * math.pi * i / 8, 0.7), oars(-22 * math.cos(2 * math.pi * i / 8), 9 * math.sin(2 * math.pi * i / 8))))
                for i in range(8)], loop=True)
u.clip("attack", [  # отход, рывок вперёд, удар тараном, отдача
    (0, {}),
    (6, G(oars(-22, -8), {"rot": {"ship": (-1.5, 0, 0)}, "loc": {"ship": (0, 0.15, 0)}})),
    (10, G(oars(22, 9), {"rot": {"ship": (3, 0, 0)}, "loc": {"ship": (0, -0.55, -0.02)}})),
    (12, G(oars(18, 6), {"rot": {"ship": (-2.5, 0, 0)}, "loc": {"ship": (0, -0.45, 0.03)}})),
    (18, G(oars(0, 0), {"rot": {"ship": (0.5, 0, 0)}, "loc": {"ship": (0, -0.10, 0)}})),
], loop=True, end=24)
u.clip("death", [
    (0, {}),
    (4, {"rot": {"ship": (0, 10, 0)}, "loc": {"ship": (0, 0, -0.08)}}),
    (9, {"rot": {"ship": (4, 22, 0)}, "loc": {"ship": (0, 0, -0.35)}}),
    (14, {"rot": {"ship": (8, 32, 0)}, "loc": {"ship": (0, 0, -0.80)}}),
    (20, {"rot": {"ship": (12, 38, 0)}, "loc": {"ship": (0, 0, -1.40)}}),
    (26, {"rot": {"ship": (14, 40, 0)}, "loc": {"ship": (0, 0, -2.10)}}),
], loop=False)
u.thumbnails()
u.save_and_export()
