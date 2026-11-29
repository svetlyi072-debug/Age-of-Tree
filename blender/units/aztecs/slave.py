r"""Раб (Ацтеки, Пирамида): добытчик.

Запуск: .\blender\run.ps1 blender\units\aztecs\slave.py
GDD: 60 HP, 4–5 рубящего, скорость 1.
Образ: худощавый, в простой некрашеной набедренной повязке, за спиной узел, ремень-налобник
через лоб, босой, короткие чёрные волосы, без украшений.
Инструменты в правой руке, у каждого своя кость (как у Гнома): tool_axe — каменный топор,
tool_knife — обсидиановый нож, tool_pick — кирка с каменным острием.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as az
from aot import V, HIDDEN

STONE, STONE_DARK, BUNDLE, ROPE = "#8f8a82", "#6a665f", "#a07850", "#c8b48a"

u = aot.Unit("slave", "aztecs")
P = az.neutral_points()
TOOL_DIR = V((0, -0.25, 1)).normalized()
HR = P["HA"]["R"]
az.rig(u, P, {t: (HR, HR + TOOL_DIR * 0.3, "hand.R") for t in ("tool_axe", "tool_knife", "tool_pick")})
u.default_pose = {"scale": {"tool_knife": HIDDEN, "tool_pick": HIDDEN}}

az.body(u, P, torso=az.SKIN, torso_r=(0.20, 0.14, 0.24), pelvis=az.COTTON, belt=az.COTTON, loincloth=az.COTTON,
        sandals=False)
# узел за спиной на ремне-налобнике
u.ellipsoid("bundle", (0.18, 0.12, 0.20), (0, 0.22, 1.13), BUNDLE, "spine")
u.ellipsoid("bundle_tie", (0.185, 0.125, 0.02), (0, 0.22, 1.13), ROPE, "spine", u=16, v=6)
u.ellipsoid("tumpline", (0.158, 0.153, 0.022), (0, -0.01, 1.655), ROPE, "head", u=20, v=6)
u.limb("tumpline_l", V((0.13, 0.05, 1.60)), V((0.13, 0.20, 1.30)), 0.012, ROPE, "spine", overlap=0.05, u=6, v=4)
u.limb("tumpline_r", V((-0.13, 0.05, 1.60)), V((-0.13, 0.20, 1.30)), 0.012, ROPE, "spine", overlap=0.05, u=6, v=4)

TOOL = aot.tool_frame(HR, TOOL_DIR, (0, -1, 0))
# каменный топор
u.prism("axe_handle", 0.016, -0.06, 0.40, 8, az.WOOD, "tool_axe", TOOL)
u.slab("axe_head", [(0.0, 0.03), (0.08, 0.04), (0.14, 0.02), (0.15, -0.03), (0.08, -0.05), (0.0, -0.03)], 0.04, STONE,
       "tool_axe", TOOL @ aot.Matrix.Translation((0, 0, 0.33)), rough=0.8)
u.ellipsoid("axe_lashing", (0.03, 0.03, 0.04), TOOL @ V((0, 0, 0.33)), az.LEATHER, "tool_axe", u=8, v=6)
# обсидиановый нож
u.rbox("knife_handle", (0.028, 0.028, 0.09), (0, 0, 0.0), az.WOOD, "tool_knife", matrix=TOOL, roundness=0.6)
u.slab("knife_blade", [(-0.018, 0.05), (0.022, 0.05), (0.016, 0.20), (-0.016, 0.25)], 0.012, az.OBSIDIAN,
       "tool_knife", TOOL, rough=0.15)
# кирка с каменным острием
u.prism("pick_handle", 0.016, -0.06, 0.55, 8, az.WOOD, "tool_pick", TOOL)
u.ellipsoid("pick_lashing", (0.035, 0.035, 0.05), TOOL @ V((0, 0, 0.50)), az.LEATHER, "tool_pick", u=8, v=6)
u.cone("pick_point", TOOL @ V((0.0, 0, 0.50)), TOOL @ V((0.22, 0, 0.44)), 0.03, STONE_DARK, "tool_pick", segs=6)
u.cone("pick_back", TOOL @ V((0.0, 0, 0.50)), TOOL @ V((-0.12, 0, 0.47)), 0.025, STONE_DARK, "tool_pick", segs=6)

u.stage()
u.renders(closeup_center=(0, 0.0, 1.30))
SHOW = lambda tool: {"scale": {"tool_axe": HIDDEN, "tool_knife": HIDDEN, "tool_pick": HIDDEN, tool: 1.0}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=20, lean=8, upper=lambda p: {"upperarm.L": (-10 * math.cos(p), 0, 0),
                                                                 "upperarm.R": (8 * math.cos(p), 0, 0)}), loop=True)
u.clip("attack", [
    (0, {}),
    (5, {"rot": {"upperarm.R": (-80, 0, 0), "forearm.R": (-10, 0, 0), "spine": (-4, 0, -10)}}),
    (9, {"rot": {"upperarm.R": (-20, 0, 0), "forearm.R": (50, 0, 0), "spine": (12, 0, 10)}, "loc": {"hips": (0, 0, -0.03)}}),
    (14, {"rot": {"upperarm.R": (-5, 0, 0), "forearm.R": (12, 0, 0), "spine": (4, 0, 2)}}),
], loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.clip("gather_wood", aot.gather_keys("wood", SHOW("tool_axe")), loop=True)
u.clip("gather_mine", aot.gather_keys("mine", SHOW("tool_pick")), loop=True)
u.clip("gather_food", aot.gather_keys("food", SHOW("tool_knife"), drop=0.28), loop=True)
u.thumbnails()
u.save_and_export()
