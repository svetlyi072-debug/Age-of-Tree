r"""Берсерк (Скандинавы, Длинный дом): тяжёлая пехота, двуручная секира.

Запуск: .\blender\run.ps1 blender\units\scandinavians\berserker.py
GDD: 150 HP, 13–15 рубящего, +12 против всадников, скорость 2.
Поза покоя: боевая стойка, секира наискосок перед телом, хват двумя руками.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V

u = aot.Unit("berserker", "scandinavians")

SKIN, SKIN_DARK = "#f2a98a", "#d98a6c"
HAIR, PAINT = "#c23a1e", "#8e1414"
FUR, PELT, LEATHER = "#5b3a1e", "#7a4a22", "#3a2414"
METAL, METAL_EDGE, WOOD, DARK = "#8d949c", "#d5dade", "#6b4421", "#1d1410"

# ---------------------------------------------------------------- ключевые точки позы
AXE_BOTTOM, AXE_TOP = V((-0.20, -0.36, 0.90)), V((0.44, -0.08, 1.86))
on_axe = lambda t: AXE_BOTTOM.lerp(AXE_TOP, t)
SH = {"L": V((0.33, 0.0, 1.36)), "R": V((-0.33, 0.0, 1.36))}
EL = {"L": V((0.36, -0.16, 1.10)), "R": V((-0.38, -0.14, 1.10))}
HA = {"L": on_axe(0.45), "R": on_axe(0.12)}  # обе кисти на древке
HIP = {"L": V((0.13, 0.0, 0.84)), "R": V((-0.13, 0.0, 0.84))}
KN = {"L": V((0.20, -0.04, 0.47)), "R": V((-0.20, -0.04, 0.47))}  # широкая стойка
AN = {"L": V((0.22, 0.0, 0.12)), "R": V((-0.22, 0.0, 0.12))}

bones = {
    "root": ((0, 0, 0), (0, 0, 0.12), None),
    "hips": ((0, 0, 0.80), (0, 0, 0.98), "root"),
    "spine": ((0, 0, 0.98), (0, 0, 1.36), "hips"),
    "neck": ((0, 0, 1.36), (0, 0, 1.44), "spine"),
    "head": ((0, 0, 1.44), (0, 0, 1.80), "neck"),
}
for s in ("L", "R"):
    bones[f"upperarm.{s}"] = (SH[s], EL[s], "spine")
    bones[f"forearm.{s}"] = (EL[s], HA[s], f"upperarm.{s}")
    bones[f"hand.{s}"] = (HA[s], HA[s] + (HA[s] - EL[s]).normalized() * 0.08, f"forearm.{s}")
    bones[f"thigh.{s}"] = (HIP[s], KN[s], "hips")
    bones[f"shin.{s}"] = (KN[s], AN[s], f"thigh.{s}")
    bones[f"foot.{s}"] = (AN[s], AN[s] + V((0, -0.20, -0.05)), f"shin.{s}")
bones["weapon"] = (AXE_BOTTOM, AXE_TOP, "hand.L")
u.rig(bones)

# ---------------------------------------------------------------- тело
u.ellipsoid("pelvis", (0.21, 0.15, 0.13), (0, 0, 0.84), FUR, "hips")
u.ellipsoid("torso", (0.30, 0.20, 0.30), (0, 0, 1.16), SKIN, "spine")
u.ellipsoid("belt", (0.25, 0.19, 0.05), (0, 0, 0.95), LEATHER, "hips", u=20)
u.rbox("buckle", (0.09, 0.03, 0.07), (0, -0.19, 0.95), METAL, "hips", rough=0.45)
for i, dx in enumerate((-0.10, 0.0, 0.10)):  # боевая раскраска лежит на поверхности груди
    z = 1.18
    y = -0.20 * math.sqrt(max(0.0, 1 - (dx / 0.30) ** 2 - ((z - 1.16) / 0.30) ** 2)) + 0.004
    u.rbox(f"paint_chest{i}", (0.03, 0.02, 0.17), (dx, y, z), PAINT, "spine", roundness=0.6)

# медвежья шкура: мантия, плащ с рваным краем, голова медведя на левом плече
u.ellipsoid("pelt_mantle", (0.47, 0.27, 0.13), (0, 0.03, 1.41), PELT, "spine")
u.rbox("pelt_cape", (0.56, 0.10, 0.56), (0, 0.21, 1.12), PELT, "spine", rot=(-8, 0, 0), roundness=0.5)
for i, x in enumerate((-0.22, -0.07, 0.08, 0.23)):
    u.cone(f"pelt_tuft{i}", (x, 0.23, 0.88), (x + 0.02, 0.25, 0.76), 0.06, PELT, "spine", segs=5)
u.ellipsoid("bear_head", (0.12, 0.13, 0.10), (0.30, -0.02, 1.50), PELT, "spine")
u.ellipsoid("bear_snout", (0.06, 0.07, 0.05), (0.30, -0.13, 1.47), FUR, "spine")
u.ellipsoid("bear_nose", (0.025, 0.02, 0.02), (0.30, -0.195, 1.48), DARK, "spine", u=8, v=6)
for i, x in enumerate((0.25, 0.35)):
    u.ellipsoid(f"bear_eye{i}", (0.015, 0.01, 0.015), (x, -0.115, 1.53), DARK, "spine", u=8, v=6)
for i, x in enumerate((0.22, 0.38)):
    u.ellipsoid(f"bear_ear{i}", (0.035, 0.025, 0.035), (x, 0.0, 1.59), FUR, "spine", u=8, v=6)

# голова
u.ellipsoid("head", (0.165, 0.155, 0.175), (0, -0.02, 1.60), SKIN, "head")
u.ellipsoid("nose", (0.035, 0.04, 0.045), (0, -0.18, 1.585), SKIN_DARK, "head", u=10, v=8)
for s, x in (("L", 0.06), ("R", -0.06)):
    u.ellipsoid(f"eye.{s}", (0.022, 0.012, 0.02), (x, -0.163, 1.63), DARK, "head", u=8, v=6)
    u.rbox(f"brow.{s}", (0.075, 0.025, 0.022), (x, -0.168, 1.672), HAIR, "head",
           rot=(0, -18 if x > 0 else 18, 0), roundness=0.6)  # сведённые брови
u.ellipsoid("mustache", (0.11, 0.04, 0.03), (0, -0.175, 1.535), HAIR, "head")
u.ellipsoid("beard", (0.13, 0.08, 0.11), (0, -0.15, 1.47), HAIR, "head")
u.cone("beard_tip", (0, -0.19, 1.44), (0, -0.25, 1.26), 0.09, HAIR, "head")
u.ellipsoid("hair_cap", (0.175, 0.17, 0.09), (0, 0.0, 1.71), HAIR, "head")
u.ellipsoid("hair_back", (0.16, 0.09, 0.15), (0, 0.10, 1.58), HAIR, "head")
for s, x in (("L", 0.16), ("R", -0.16)):
    u.ellipsoid(f"hair_side.{s}", (0.035, 0.09, 0.09), (x, 0.02, 1.62), HAIR, "head")
for i, tip in enumerate([(-0.14, 0.10, 1.86), (-0.04, 0.04, 1.90), (0.07, 0.08, 1.89), (0.16, 0.06, 1.83),
                         (-0.18, 0.16, 1.72), (0.18, 0.16, 1.72), (0.0, 0.22, 1.76)]):
    tip = V(tip)
    u.cone(f"hair_spike{i}", (tip.x * 0.5, 0.02 + tip.y * 0.4, 1.70), tip, 0.07, HAIR, "head")

# руки
for s in ("L", "R"):
    u.ellipsoid(f"deltoid.{s}", (0.10, 0.10, 0.10), SH[s], SKIN, f"upperarm.{s}")
    u.limb(f"upperarm.{s}", SH[s], EL[s], 0.085, SKIN, f"upperarm.{s}")
    u.limb(f"forearm.{s}", EL[s], HA[s], 0.075, SKIN, f"forearm.{s}")
    u.limb(f"bracer.{s}", EL[s].lerp(HA[s], 0.45), EL[s].lerp(HA[s], 0.85), 0.085, METAL, f"forearm.{s}", overlap=0.1)
    u.ellipsoid(f"fist.{s}", (0.065, 0.065, 0.065), HA[s], SKIN, f"hand.{s}")
for i, (t0, t1) in enumerate(((0.35, 0.43), (0.53, 0.61))):
    u.limb(f"paint_arm{i}", SH["L"].lerp(EL["L"], t0), SH["L"].lerp(EL["L"], t1), 0.088, PAINT, "upperarm.L", overlap=0.05)

# ноги
for s in ("L", "R"):
    u.limb(f"thigh.{s}", HIP[s], KN[s], 0.10, FUR, f"thigh.{s}")
    u.limb(f"shin.{s}", KN[s], AN[s], 0.08, PELT, f"shin.{s}")
    u.ellipsoid(f"boot_cuff.{s}", (0.095, 0.095, 0.045), AN[s] + V((0, 0, 0.05)), FUR, f"shin.{s}")
    u.rbox(f"boot.{s}", (0.14, 0.26, 0.12), AN[s] + V((0, -0.05, -0.06)), LEATHER, f"foot.{s}", roundness=0.6)

# двуручная секира: лезвие смотрит наружу от плеча и повёрнуто к RTS-камере
AXE = aot.tool_frame(AXE_BOTTOM, AXE_TOP - AXE_BOTTOM, (1, 0, 0.6))
L = (AXE_TOP - AXE_BOTTOM).length
bz = aot.Matrix.Translation((0, 0, L - 0.10))
u.prism("axe_handle", 0.03, -0.05, L + 0.06, 8, WOOD, "weapon", AXE)
u.rbox("axe_pommel", (0.07, 0.07, 0.07), (0, 0, -0.06), METAL, "weapon", matrix=AXE, roundness=0.6)
u.rbox("axe_collar", (0.08, 0.08, 0.14), (0, 0, L - 0.08), METAL, "weapon", matrix=AXE, roundness=0.4)
u.slab("axe_blade", [(0.03, 0.12), (0.16, 0.16), (0.30, 0.26), (0.40, 0.14), (0.36, -0.01),
                     (0.41, -0.16), (0.28, -0.28), (0.14, -0.16), (0.03, -0.10)], 0.035, METAL, "weapon", AXE @ bz)
u.slab("axe_edge", [(0.36, 0.25), (0.42, 0.13), (0.38, -0.01), (0.43, -0.17), (0.31, -0.29),
                    (0.28, -0.25), (0.37, -0.15), (0.33, -0.01), (0.37, 0.13), (0.31, 0.22)],
       0.03, METAL_EDGE, "weapon", AXE @ bz, rough=0.3)
u.cone("axe_spike", AXE @ V((-0.02, 0, L - 0.10)), AXE @ V((-0.15, 0, L - 0.08)), 0.035, METAL, "weapon", segs=6)

# ---------------------------------------------------------------- рендер позы покоя
u.stage()
u.renders()

# ---------------------------------------------------------------- анимации (GDD §7: покой 4, ходьба 8, атака 4, смерть 6)
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=22, lean=6), loop=True)
u.clip("attack", [  # рубящий удар: разворот корпуса + одинаковый поворот обоих плеч (хват не ломается)
    (0, {}),
    (6, aot.merge({"rot": {"spine": (-10, 0, 32), "hips": (0, 0, 10), "head": (4, 0, -14),
                           "thigh.L": (8, 0, 0), "thigh.R": (-10, 0, 0)}}, aot.arms_x(-35))),
    (10, aot.merge({"rot": {"spine": (28, 0, -30), "hips": (0, 0, -12), "head": (-18, 0, 12),
                            "thigh.R": (-20, 0, 0), "shin.R": (15, 0, 0), "thigh.L": (12, 0, 0)},
                    "loc": {"hips": (0, 0, -0.06)}}, aot.arms_x(40))),
    (15, aot.merge({"rot": {"spine": (10, 0, -10), "hips": (0, 0, -4), "head": (-6, 0, 4), "thigh.R": (-8, 0, 0)},
                    "loc": {"hips": (0, 0, -0.02)}}, aot.arms_x(12))),
], loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
