r"""Гном (Скандинавы, Большая хижина): добытчик.

Запуск: .\blender\run.ps1 blender\units\scandinavians\gnome.py
GDD: 60 HP, 4–5 рубящего, скорость 1. Самый низкий юнит (около 2/3 человеческого роста).
Образ: огромная заплетённая седовато-русая борода до пояса, красный остроконечный колпак,
некрашеная льняная рубаха, кожаный фартук, тяжёлые сапоги, сумка с инструментами.

Три инструмента в правой руке, у каждого своя кость:
  tool_axe   — топор: покой, ходьба, атака, смерть, добыча дерева;
  tool_knife — нож: добыча еды;
  tool_pick  — кирка: добыча камня и руды.
Лишние инструменты в каждом клипе сжаты до масштаба HIDDEN, поэтому в Godot показывать или
прятать их кодом не нужно: это делает сама анимация.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V, HIDDEN

u = aot.Unit("gnome", "scandinavians")

SKIN, NOSE = "#f2b49a", "#e58a78"
BEARD, BEARD_DARK, CAP, CAP_BAND = "#a8977f", "#8a7a64", "#c0392b", "#8e2a20"
TUNIC, APRON, TROUSERS, LEATHER, BOOT = "#d3c29a", "#7a5230", "#6b5a45", "#4a2e1a", "#3d2817"
METAL, METAL_EDGE, WOOD, DARK = "#8d949c", "#d5dade", "#8a5a2e", "#1d1410"

# ---------------------------------------------------------------- ключевые точки позы (рост около 1.3 м с колпаком)
SH = {"L": V((0.20, 0.0, 0.76)), "R": V((-0.20, 0.0, 0.76))}
EL = {"L": V((0.25, 0.0, 0.60)), "R": V((-0.25, -0.02, 0.60))}
HA = {"L": V((0.24, -0.06, 0.47)), "R": V((-0.22, -0.14, 0.50))}
HIP = {"L": V((0.09, 0.0, 0.44)), "R": V((-0.09, 0.0, 0.44))}
KN = {"L": V((0.10, -0.02, 0.25)), "R": V((-0.10, -0.02, 0.25))}
AN = {"L": V((0.10, 0.0, 0.08)), "R": V((-0.10, 0.0, 0.08))}
TOOL_DIR = V((0, -0.25, 1)).normalized()  # инструменты торчат из кулака вверх и чуть вперёд

bones = {
    "root": ((0, 0, 0), (0, 0, 0.08), None),
    "hips": ((0, 0, 0.42), (0, 0, 0.52), "root"),
    "spine": ((0, 0, 0.52), (0, 0, 0.76), "hips"),
    "neck": ((0, 0, 0.76), (0, 0, 0.80), "spine"),
    "head": ((0, 0, 0.80), (0, 0, 1.10), "neck"),
}
for s in ("L", "R"):
    bones[f"upperarm.{s}"] = (SH[s], EL[s], "spine")
    bones[f"forearm.{s}"] = (EL[s], HA[s], f"upperarm.{s}")
    bones[f"hand.{s}"] = (HA[s], HA[s] + (HA[s] - EL[s]).normalized() * 0.06, f"forearm.{s}")
    bones[f"thigh.{s}"] = (HIP[s], KN[s], "hips")
    bones[f"shin.{s}"] = (KN[s], AN[s], f"thigh.{s}")
    bones[f"foot.{s}"] = (AN[s], AN[s] + V((0, -0.15, -0.03)), f"shin.{s}")
for tool in ("tool_axe", "tool_knife", "tool_pick"):
    bones[tool] = (HA["R"], HA["R"] + TOOL_DIR * 0.3, "hand.R")
u.rig(bones)
u.default_pose = {"scale": {"tool_knife": HIDDEN, "tool_pick": HIDDEN}}  # по умолчанию в руке топор
u.view_center, u.view_scale = V((0, 0, 0.62)), 1.9  # Гном маленький: камеру ближе

# ---------------------------------------------------------------- тело
u.ellipsoid("torso", (0.21, 0.17, 0.21), (0, 0, 0.62), TUNIC, "spine")
u.ellipsoid("tunic_skirt", (0.20, 0.17, 0.08), (0, 0, 0.47), TUNIC, "hips")
u.ellipsoid("pelvis", (0.17, 0.14, 0.09), (0, 0, 0.45), TROUSERS, "hips")
u.rbox("apron", (0.26, 0.04, 0.30), (0, -0.165, 0.55), APRON, "spine", rot=(4, 0, 0), roundness=0.5)
u.ellipsoid("belt", (0.205, 0.17, 0.03), (0, 0, 0.55), LEATHER, "hips", u=20)
u.rbox("buckle", (0.06, 0.02, 0.05), (0, -0.19, 0.55), METAL, "hips", rough=0.45)
u.rbox("pouch", (0.08, 0.06, 0.09), (0.18, -0.08, 0.50), LEATHER, "hips", roundness=0.6)
u.rbox("pouch_flap", (0.085, 0.065, 0.03), (0.18, -0.08, 0.545), APRON, "hips", roundness=0.6)
u.rbox("sheath", (0.035, 0.03, 0.13), (-0.19, -0.05, 0.47), LEATHER, "hips", rot=(0, 10, 0), roundness=0.6)

# голова: большой нос, кустистые брови, колпак
u.ellipsoid("head", (0.15, 0.14, 0.15), (0, -0.01, 0.93), SKIN, "head")
u.ellipsoid("nose", (0.048, 0.048, 0.045), (0, -0.155, 0.915), NOSE, "head", u=12, v=8)
for s, x in (("L", 0.055), ("R", -0.055)):
    u.ellipsoid(f"eye.{s}", (0.018, 0.01, 0.018), (x, -0.13, 0.965), DARK, "head", u=8, v=6)
    u.ellipsoid(f"brow.{s}", (0.045, 0.022, 0.02), (x, -0.135, 1.0), BEARD, "head", rot=(0, -12 if x > 0 else 12, 0))
    u.ellipsoid(f"ear.{s}", (0.025, 0.04, 0.05), (x * 2.65, 0.0, 0.94), SKIN, "head")

# огромная борода: основная масса, усы, бакенбарды, коса до пояса
u.ellipsoid("beard", (0.14, 0.085, 0.13), (0, -0.115, 0.815), BEARD, "head")
u.ellipsoid("mustache", (0.11, 0.045, 0.03), (0, -0.155, 0.88), BEARD, "head")
for s, x in (("L", 0.12), ("R", -0.12)):
    u.ellipsoid(f"whiskers.{s}", (0.04, 0.07, 0.08), (x, -0.06, 0.87), BEARD, "head")
braid = [V((0, -0.19, 0.72)), V((0, -0.205, 0.665)), V((0, -0.21, 0.61)), V((0, -0.21, 0.56))]
for i, (p, r) in enumerate(zip(braid, (0.05, 0.045, 0.04, 0.035))):
    u.ellipsoid(f"braid{i}", (r, r * 0.8, r * 0.9), p, BEARD_DARK if i % 2 else BEARD, "head")
u.limb("braid_ring", V((0, -0.21, 0.535)), V((0, -0.21, 0.515)), 0.03, METAL, "head", overlap=0.1)
u.ellipsoid("braid_end", (0.03, 0.025, 0.04), (0, -0.21, 0.49), BEARD, "head")

u.ellipsoid("cap_band", (0.16, 0.155, 0.045), (0, -0.005, 1.02), CAP_BAND, "head", u=20)
u.cone("cap", (0, 0.0, 1.02), (0, 0.11, 1.33), 0.152, CAP, "head", segs=14)
u.ellipsoid("cap_tip", (0.03, 0.03, 0.03), (0, 0.11, 1.33), CAP, "head", u=8, v=6)

# руки: рукава рубахи, большие кулаки
for s in ("L", "R"):
    u.ellipsoid(f"shoulder.{s}", (0.07, 0.07, 0.07), SH[s], TUNIC, f"upperarm.{s}")
    u.limb(f"upperarm.{s}", SH[s], EL[s], 0.055, TUNIC, f"upperarm.{s}")
    u.limb(f"forearm.{s}", EL[s], HA[s], 0.048, SKIN, f"forearm.{s}")
    u.limb(f"cuff.{s}", EL[s].lerp(HA[s], 0.0), EL[s].lerp(HA[s], 0.25), 0.058, TUNIC, f"forearm.{s}", overlap=0.1)
    u.ellipsoid(f"fist.{s}", (0.05, 0.05, 0.05), HA[s], SKIN, f"hand.{s}")

# ноги: короткие и крепкие, тяжёлые сапоги
for s in ("L", "R"):
    u.limb(f"thigh.{s}", HIP[s], KN[s], 0.068, TROUSERS, f"thigh.{s}")
    u.limb(f"shin.{s}", KN[s], AN[s], 0.06, TROUSERS, f"shin.{s}")
    u.ellipsoid(f"boot_top.{s}", (0.07, 0.07, 0.05), AN[s] + V((0, 0, 0.06)), BOOT, f"shin.{s}")
    u.rbox(f"boot.{s}", (0.12, 0.21, 0.09), AN[s] + V((0, -0.04, -0.04)), BOOT, f"foot.{s}", roundness=0.7)

# ---------------------------------------------------------------- инструменты в правой руке
TOOL = aot.tool_frame(HA["R"], TOOL_DIR, (0, -1, 0))  # локальная Z вдоль рукояти, X вперёд
# топор
u.prism("axe_handle", 0.016, -0.06, 0.36, 8, WOOD, "tool_axe", TOOL)
u.slab("axe_blade", [(0.015, 0.04), (0.09, 0.05), (0.13, 0.07), (0.145, 0.0), (0.13, -0.065), (0.08, -0.04), (0.015, -0.03)],
       0.022, METAL, "tool_axe", TOOL @ aot.Matrix.Translation((0, 0, 0.31)))
u.slab("axe_edge", [(0.12, 0.068), (0.148, 0.0), (0.13, -0.068), (0.115, -0.06), (0.13, 0.0), (0.108, 0.06)],
       0.018, METAL_EDGE, "tool_axe", TOOL @ aot.Matrix.Translation((0, 0, 0.31)), rough=0.3)
u.rbox("axe_cap", (0.04, 0.04, 0.05), (0, 0, 0.33), METAL, "tool_axe", matrix=TOOL, roundness=0.5)
# нож
u.rbox("knife_handle", (0.028, 0.028, 0.09), (0, 0, 0.0), WOOD, "tool_knife", matrix=TOOL, roundness=0.6)
u.rbox("knife_guard", (0.05, 0.03, 0.012), (0, 0, 0.05), METAL, "tool_knife", matrix=TOOL, roundness=0.5)
u.slab("knife_blade", [(-0.016, 0.055), (0.022, 0.055), (0.018, 0.22), (-0.016, 0.27)], 0.012, METAL_EDGE,
       "tool_knife", TOOL, rough=0.3)
# кирка
u.prism("pick_handle", 0.016, -0.06, 0.52, 8, WOOD, "tool_pick", TOOL)
u.rbox("pick_collar", (0.045, 0.045, 0.06), (0, 0, 0.48), METAL, "tool_pick", matrix=TOOL, roundness=0.4)
u.cone("pick_front", TOOL @ V((0.0, 0, 0.48)), TOOL @ V((0.21, 0, 0.42)), 0.022, METAL, "tool_pick", segs=6)
u.cone("pick_back", TOOL @ V((0.0, 0, 0.48)), TOOL @ V((-0.17, 0, 0.44)), 0.02, METAL, "tool_pick", segs=6)

# ---------------------------------------------------------------- рендер позы покоя
u.stage()
u.renders(closeup_center=(0, -0.05, 0.80))

# ---------------------------------------------------------------- анимации
G = aot.merge
SHOW = lambda tool: {"scale": {"tool_axe": HIDDEN, "tool_knife": HIDDEN, "tool_pick": HIDDEN, tool: 1.0}}

u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=28, knee=45, bob=0.022, lean=4,
                             upper=lambda p: {"upperarm.R": (10 * math.cos(p), 0, 0),
                                              "upperarm.L": (-12 * math.cos(p), 0, 0)}), loop=True)
u.clip("attack", [  # слабый удар топором
    (0, {}),
    (5, {"rot": {"upperarm.R": (-80, 0, 0), "forearm.R": (-10, 0, 0), "spine": (-4, 0, -10)}}),
    (9, {"rot": {"upperarm.R": (-20, 0, 0), "forearm.R": (50, 0, 0), "spine": (12, 0, 10)}, "loc": {"hips": (0, 0, -0.03)}}),
    (14, {"rot": {"upperarm.R": (-5, 0, 0), "forearm.R": (12, 0, 0), "spine": (4, 0, 2)}}),
], loop=True)
u.clip("death", aot.death_keys(), loop=False)

# добыча дерева: топором по стволу перед собой на уровне груди (6 поз)
WOOD_STANCE = {"rot": {"thigh.L": (-10, 0, 0), "thigh.R": (8, 0, 0)}}
u.clip("gather_wood", [
    (0, G(WOOD_STANCE, SHOW("tool_axe"), {"rot": {"spine": (5, 0, 0), "upperarm.R": (-30, 0, 0), "forearm.R": (-20, 0, 0)}})),
    (4, G(WOOD_STANCE, SHOW("tool_axe"), {"rot": {"spine": (-6, 0, -25), "upperarm.R": (-100, 0, -35), "forearm.R": (-20, 0, 0)}})),
    (8, G(WOOD_STANCE, SHOW("tool_axe"), {"rot": {"spine": (4, 0, -5), "upperarm.R": (-60, 0, 0), "forearm.R": (10, 0, 0)}})),
    (11, G(WOOD_STANCE, SHOW("tool_axe"), {"rot": {"spine": (10, 0, 15), "upperarm.R": (-45, 0, 25), "forearm.R": (25, 0, 0)},
                                           "loc": {"hips": (0, 0, -0.02)}})),                 # удар по стволу
    (15, G(WOOD_STANCE, SHOW("tool_axe"), {"rot": {"spine": (6, 0, 8), "upperarm.R": (-50, 0, 15), "forearm.R": (5, 0, 0)}})),
    (19, G(WOOD_STANCE, SHOW("tool_axe"), {"rot": {"spine": (5, 0, 0), "upperarm.R": (-40, 0, 0), "forearm.R": (-15, 0, 0)}})),
], loop=True)

# добыча камня и руды: кирка из-за головы вниз, в камень перед собой (6 поз)
MINE_STANCE = {"rot": {"thigh.L": (-8, 0, 0), "thigh.R": (6, 0, 0)}}
u.clip("gather_mine", [
    (0, G(MINE_STANCE, SHOW("tool_pick"), {"rot": {"spine": (5, 0, 0), "upperarm.R": (-30, 0, 0), "forearm.R": (-30, 0, 0)}})),
    (5, G(MINE_STANCE, SHOW("tool_pick"), {"rot": {"spine": (-10, 0, 0), "upperarm.R": (-120, 0, 0), "forearm.R": (-30, 0, 0)}})),
    (9, G(MINE_STANCE, SHOW("tool_pick"), {"rot": {"spine": (-12, 0, 0), "upperarm.R": (-150, 0, 0), "forearm.R": (-10, 0, 0)}})),
    (13, G(SHOW("tool_pick"), aot.legs(-15, 20), {"rot": {"spine": (25, 0, 0), "upperarm.R": (-20, 0, 0), "forearm.R": (40, 0, 0)},
                                                   "loc": {"hips": (0, 0, -0.04)}})),         # удар
    (16, G(SHOW("tool_pick"), aot.legs(-12, 16), {"rot": {"spine": (22, 0, 0), "upperarm.R": (-30, 0, 0), "forearm.R": (30, 0, 0)},
                                                   "loc": {"hips": (0, 0, -0.035)}})),        # отдача
    (21, G(MINE_STANCE, SHOW("tool_pick"), {"rot": {"spine": (10, 0, 0), "upperarm.R": (-60, 0, 0), "forearm.R": (-10, 0, 0)}})),
], loop=True)

# добыча еды: присел и режет ножом перед собой (куст, туша, рыба), левая рука придерживает (6 поз)
CROUCH = G(SHOW("tool_knife"), aot.legs(-65, 100, -35),
           {"rot": {"spine": (38, 0, 0), "head": (-25, 0, 0), "upperarm.L": (-30, 0, 0), "forearm.L": (-20, 0, 0)},
            "loc": {"hips": (0, 0, -0.15)}})
u.clip("gather_food", [
    (0, G(CROUCH, {"rot": {"upperarm.R": (-40, 0, 5), "forearm.R": (-10, 0, 0)}})),
    (4, G(CROUCH, {"rot": {"upperarm.R": (-50, 0, -10), "forearm.R": (-25, 0, 0)}})),                     # тянется
    (8, G(CROUCH, {"rot": {"upperarm.R": (-35, 0, 15), "forearm.R": (5, 0, 0)}})),                        # режет к себе
    (12, G(CROUCH, {"rot": {"upperarm.R": (-30, 0, 20), "forearm.R": (10, 0, 0)}})),
    (16, G(CROUCH, {"rot": {"upperarm.R": (-38, 0, 10), "forearm.R": (0, 0, 0),
                            "upperarm.L": (-35, 0, 0), "forearm.L": (-30, 0, 0)}})),                      # левая рука забирает
    (20, G(CROUCH, {"rot": {"upperarm.R": (-42, 0, 5), "forearm.R": (-8, 0, 0)}})),
], loop=True)

u.thumbnails()
u.save_and_export()
