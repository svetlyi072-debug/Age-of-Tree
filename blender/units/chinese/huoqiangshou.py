r"""Хоцяншоу (Китайцы, Императорская казарма): огненное копьё.

Запуск: .\blender\run.ps1 blender\units\chinese\huoqiangshou.py
GDD: 80 HP, 15–20 рубящего/осадного и 13–16 колющего, дальность 4 клетки, точность 90%, скорость 2.
Образ: копьё с бамбуковой трубой, примотанной к древку, тёмный стёганый доспех с латунными заклёпками,
мешочек с порохом на поясе, лицо в копоти, широкий железный шлем.
Выстрел: из трубы бьёт струя огня и дыма (кость flame, в остальных клипах спрятана).
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V, HIDDEN

ARMOR, BAMBOO, SOOT = "#3a3634", "#8f8a4a", "#3a3230"
FIRE_O, FIRE_Y, SMOKE = "#f07a1e", "#ffd24a", "#9a9590"

u = aot.Unit("huoqiangshou", "chinese")
u.view_center, u.view_scale = V((0, -0.35, 1.0)), 3.4
BUTT, TIP = V((-0.08, 0.40, 0.98)), V((0.05, -1.60, 1.18))
L = (TIP - BUTT).length
P = cn.two_hand_points(BUTT, TIP, 0.12, 0.42, (-0.30, 0.15, 1.10), (0.28, -0.25, 1.12))
F = aot.tool_frame(BUTT, TIP - BUTT, (1, 0, 0))
MOUTH = F @ V((0, 0.05, L * 0.86))
cn.rig(u, P, {"weapon": (BUTT, TIP, "hand.L"), "flame": (MOUTH, MOUTH + (TIP - BUTT).normalized() * 0.3, "weapon")})
u.default_pose = {"scale": {"flame": HIDDEN}}

cn.body(u, P, torso=ARMOR, robe=ARMOR, trousers="#4a4d48", belt=cn.BRASS, upper_arm=ARMOR, lower_arm=ARMOR)
for i in range(16):  # латунные заклёпки на доспехе, два ряда
    a, z = 2 * math.pi * i / 8, (1.05 if i < 8 else 1.24)
    k = math.sqrt(1 - ((z - 1.17) / 0.26) ** 2)
    u.ellipsoid(f"stud{i}", (0.015, 0.015, 0.015), (0.22 * k * math.cos(a), 0.16 * k * math.sin(a), z), cn.BRASS, "spine",
                u=8, v=6, rough=0.35)
cn.helmet(u, "wide", color=cn.IRON, trim=cn.LACQUER)
for s, x in (("L", 0.08), ("R", -0.08)):
    u.ellipsoid(f"soot.{s}", (0.04, 0.01, 0.03), (x, -0.145, 1.55), SOOT, "head", u=8, v=6)
u.ellipsoid("powder_bag", (0.07, 0.05, 0.08), (0.20, -0.06, 0.86), cn.LEATHER, "hips")
u.limb("powder_tie", V((0.20, -0.06, 0.94)), V((0.20, -0.06, 0.97)), 0.03, cn.RED, "hips", overlap=0.1, u=8, v=6)
# огненное копьё: древко, наконечник, бамбуковая труба с железными обоймами
cn.spear(u, "lance", F, "weapon", length=L, tassel=None)
u.limb("tube", F @ V((0, 0.05, L * 0.68)), MOUTH, 0.045, BAMBOO, "weapon", overlap=0.1)
for i, t in enumerate((0.70, 0.78, 0.85)):
    u.ellipsoid(f"tube_band{i}", (0.05, 0.05, 0.012), F @ V((0, 0.05, L * t)), cn.IRON, "weapon",
                rot=(0, 0, 0), u=12, v=4)
# струя огня и дыма (видна только при выстреле)
d = (TIP - BUTT).normalized()
u.cone("flame_outer", MOUTH, MOUTH + d * 0.65, 0.13, FIRE_O, "flame", segs=10)
u.cone("flame_inner", MOUTH, MOUTH + d * 0.45, 0.07, FIRE_Y, "flame", segs=8)
for i, (t, r) in enumerate(((0.75, 0.10), (0.95, 0.13), (1.15, 0.11))):
    u.ellipsoid(f"smoke{i}", (r, r, r), MOUTH + d * t + V((0, 0, 0.06 * i)), SMOKE, "flame", rough=1.0)

u.stage()
u.renders(closeup_center=(0, -0.10, 1.32))
G = aot.merge
FL = lambda s: {"scale": {"flame": s}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6), loop=True)
u.clip("attack", [
    (0, {}),
    (4, G(FL(0.35), {"rot": {"spine": (2, 0, 0)}})),                                # поджёг фитиля
    (6, G(FL(1.0), aot.arms_x(6), {"rot": {"spine": (-5, 0, 0)}, "loc": {"hips": (0, 0.05, 0)}})),  # залп и отдача
    (12, G(FL(1.0), aot.arms_x(3), {"rot": {"spine": (-3, 0, 0)}})),
    (16, G(FL(HIDDEN), {"rot": {"spine": (2, 0, 0)}})),
], loop=True, end=22)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
