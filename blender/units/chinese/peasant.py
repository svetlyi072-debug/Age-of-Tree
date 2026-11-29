r"""Крестьянин (Китайцы, Дворец): добытчик.

Запуск: .\blender\run.ps1 blender\units\chinese\peasant.py
GDD: 60 HP, 4–5 рубящего, скорость 1.
Образ: широкая коническая соломенная шляпа, простая серо-синяя куртка, закатанные штаны, соломенные сандалии,
бамбуковое коромысло с корзиной на левом плече. Инструменты в правой руке (как у Гнома и Раба):
tool_axe — топор, tool_knife — серп-нож, tool_pick — мотыга-кирка.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import math

import aot
import common as cn
from aot import V, HIDDEN

JACKET, BAMBOO, BASKET = "#5f748c", "#b8a35a", "#a8823f"

u = aot.Unit("peasant", "chinese")
P = dict(
    SH={"L": V((0.24, 0.0, 1.36)), "R": V((-0.24, 0.0, 1.36))},
    EL={"L": V((0.29, 0.02, 1.10)), "R": V((-0.29, 0.0, 1.10))},
    HA={"L": V((0.28, -0.04, 0.88)), "R": V((-0.28, -0.14, 0.92))},
    HIP={"L": V((0.10, 0.0, 0.84)), "R": V((-0.10, 0.0, 0.84))},
    KN={"L": V((0.11, -0.02, 0.47)), "R": V((-0.11, -0.02, 0.47))},
    AN={"L": V((0.11, 0.0, 0.12)), "R": V((-0.11, 0.0, 0.12))},
)
TOOL_DIR = V((0, -0.25, 1)).normalized()
HR = P["HA"]["R"]
cn.rig(u, P, {t: (HR, HR + TOOL_DIR * 0.3, "hand.R") for t in ("tool_axe", "tool_knife", "tool_pick")})
u.default_pose = {"scale": {"tool_knife": HIDDEN, "tool_pick": HIDDEN}}

cn.body(u, P, torso=JACKET, torso_r=(0.21, 0.155, 0.25), robe=JACKET, trousers="#6e7b88", boots=cn.STRAW,
        belt=cn.WOOD_DARK, lower_arm=cn.SKIN, hair=True)
for s in cn.LR:  # закатанные штанины: голые голени
    u.limb(f"bare_shin.{s}", P["KN"][s].lerp(P["AN"][s], 0.35), P["AN"][s], 0.06, cn.SKIN, f"shin.{s}", overlap=0.3)
cn.helmet(u, "straw")
# коромысло через левое плечо, корзина за спиной
u.limb("pole", V((0.24, -0.42, 1.34)), V((0.27, 0.62, 1.46)), 0.022, BAMBOO, "spine", overlap=0.05, u=8, v=6)
for i, t in enumerate((0.2, 0.5, 0.8)):
    p = V((0.24, -0.42, 1.34)).lerp(V((0.27, 0.62, 1.46)), t)
    u.ellipsoid(f"pole_node{i}", (0.026, 0.026, 0.012), p, "#8f7d40", "spine", rot=(84, 0, 0), u=10, v=4)
u.ellipsoid("basket", (0.15, 0.15, 0.13), (0.27, 0.62, 1.05), BASKET, "spine")
u.ellipsoid("basket_rim", (0.155, 0.155, 0.02), (0.27, 0.62, 1.17), cn.WOOD_DARK, "spine", u=16, v=4)
for i, dx in enumerate((-0.10, 0.10)):
    u.limb(f"basket_rope{i}", V((0.27 + dx, 0.62, 1.17)), V((0.27, 0.62, 1.45)), 0.008, cn.STRAW, "spine", overlap=0.0, u=6, v=4)

TOOL = aot.tool_frame(HR, TOOL_DIR, (0, -1, 0))
u.prism("axe_handle", 0.016, -0.06, 0.40, 8, cn.WOOD, "tool_axe", TOOL)
u.slab("axe_head", [(0.0, 0.03), (0.09, 0.045), (0.14, 0.06), (0.15, -0.05), (0.08, -0.04), (0.0, -0.03)], 0.025, cn.IRON,
       "tool_axe", TOOL @ aot.Matrix.Translation((0, 0, 0.33)), rough=0.4)
u.rbox("knife_handle", (0.028, 0.028, 0.10), (0, 0, 0.0), cn.WOOD, "tool_knife", matrix=TOOL, roundness=0.6)
u.slab("knife_blade", [(-0.016, 0.05), (0.02, 0.05), (0.05, 0.18), (0.03, 0.25), (-0.012, 0.20)], 0.01, "#c9cfd6",
       "tool_knife", TOOL, rough=0.3)
u.prism("pick_handle", 0.016, -0.06, 0.55, 8, cn.WOOD, "tool_pick", TOOL)
u.rbox("pick_collar", (0.045, 0.045, 0.05), (0, 0, 0.50), cn.IRON, "tool_pick", matrix=TOOL, roundness=0.4)
u.cone("pick_point", TOOL @ V((0.0, 0, 0.50)), TOOL @ V((0.22, 0, 0.44)), 0.025, cn.IRON, "tool_pick", segs=6)
u.slab("pick_blade", [(0.0, -0.03), (-0.14, -0.05), (-0.16, 0.03), (0.0, 0.03)], 0.012, cn.IRON, "tool_pick",
       TOOL @ aot.Matrix.Translation((0, 0, 0.50)), rough=0.4)

u.stage()
u.renders(closeup_center=(0, 0.0, 1.32))
SHOW = lambda tool: {"scale": {"tool_axe": HIDDEN, "tool_knife": HIDDEN, "tool_pick": HIDDEN, tool: 1.0}}
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=20, lean=6, upper=lambda p: {"upperarm.L": (-10 * math.cos(p), 0, 0),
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
