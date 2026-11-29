r"""Ульфсарк (Скандинавы, Большая хижина): лёгкая пехота, воин в волчьей шкуре.

Запуск: .\blender\run.ps1 blender\units\scandinavians\ulfsark.py
GDD: 55 HP, 7–10 рубящего, +10 против всадников, скорость 2.5.
Образ: волчья голова на капюшоне, кожаная куртка, голые предплечья с синей раскраской,
одноручная бородовидная секира в правой руке, круглый деревянный щит на левой.
Поза покоя: лёгкая агрессивная стойка, левая нога впереди, щит выставлен, секира поднята.
Легче и стройнее Берсерка, чтобы силуэты не путались.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V

u = aot.Unit("ulfsark", "scandinavians")

SKIN, SKIN_DARK = "#f0b394", "#d9937a"
WOLF, WOLF_DARK, WOLF_LIGHT = "#8b8d90", "#5e6064", "#c9c6bd"
JERKIN, LEATHER, TROUSERS, WRAPS = "#6e4a2a", "#3a2414", "#55606f", "#9a8a6e"
BLOND, BLUE = "#c9a05a", "#2f5fa8"
WOOD, SHIELD_PAINT = "#8a5a2e", "#2f5fa8"
METAL, METAL_EDGE, DARK, FANG, YELLOW = "#8d949c", "#d5dade", "#1d1410", "#efeadf", "#e8c040"

# ---------------------------------------------------------------- ключевые точки позы
SH = {"L": V((0.27, 0.0, 1.37)), "R": V((-0.27, 0.0, 1.37))}
EL = {"L": V((0.37, -0.08, 1.12)), "R": V((-0.38, -0.06, 1.14))}
HA = {"L": V((0.24, -0.26, 1.16)),   # щит выставлен вперёд
      "R": V((-0.34, -0.24, 1.28))}  # секира поднята
HIP = {"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))}
KN = {"L": V((0.15, -0.10, 0.48)), "R": V((-0.15, 0.06, 0.47))}   # левая нога впереди
AN = {"L": V((0.16, -0.12, 0.12)), "R": V((-0.16, 0.10, 0.12))}
AXE_DIR = V((-0.05, 0.12, 1.0)).normalized()
AXE_BOTTOM = HA["R"] - AXE_DIR * 0.14
AXE_LEN = 0.66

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
bones["weapon"] = (AXE_BOTTOM, AXE_BOTTOM + AXE_DIR * AXE_LEN, "hand.R")
bones["shield"] = (HA["L"], HA["L"] + V((0.3, -1, 0)).normalized() * 0.12, "forearm.L")
u.rig(bones)

# ---------------------------------------------------------------- тело
u.ellipsoid("pelvis", (0.18, 0.13, 0.12), (0, 0, 0.86), TROUSERS, "hips")
u.ellipsoid("torso", (0.25, 0.17, 0.27), (0, 0, 1.17), JERKIN, "spine")
u.ellipsoid("jerkin_hem", (0.22, 0.16, 0.07), (0, 0, 0.92), JERKIN, "hips")
u.ellipsoid("belt", (0.215, 0.155, 0.04), (0, 0, 0.98), LEATHER, "hips", u=20)
u.rbox("buckle", (0.07, 0.03, 0.06), (0, -0.155, 0.98), METAL, "hips", rough=0.45)
for i, z in enumerate((1.08, 1.17, 1.26)):  # шнуровка куртки
    u.rbox(f"lace{i}", (0.09, 0.015, 0.012), (0, -0.168 + 0.004 * i, z), LEATHER, "spine", roundness=0.6)

# волчья шкура: капюшон с головой волка, мантия на плечах, плащ, хвост
u.ellipsoid("hood", (0.175, 0.175, 0.12), (0, 0.01, 1.66), WOLF, "head")
u.ellipsoid("wolf_head", (0.12, 0.15, 0.08), (0, -0.04, 1.79), WOLF, "head")
u.ellipsoid("wolf_snout", (0.055, 0.10, 0.045), (0, -0.19, 1.75), WOLF_LIGHT, "head")
u.ellipsoid("wolf_nose", (0.025, 0.02, 0.02), (0, -0.29, 1.765), DARK, "head", u=8, v=6)
for s, x in (("L", 0.05), ("R", -0.05)):
    u.ellipsoid(f"wolf_eye.{s}", (0.018, 0.012, 0.012), (x, -0.15, 1.815), YELLOW, "head", u=8, v=6, rough=0.3)
    u.cone(f"wolf_ear.{s}", (x * 1.4, 0.0, 1.84), (x * 1.8, 0.02, 1.95), 0.035, WOLF_DARK, "head", segs=5)
    u.cone(f"wolf_fang.{s}", (x * 0.6, -0.24, 1.725), (x * 0.6, -0.245, 1.68), 0.012, FANG, "head", segs=5)
u.ellipsoid("wolf_mantle", (0.37, 0.23, 0.10), (0, 0.03, 1.42), WOLF, "spine")
u.rbox("wolf_cape", (0.46, 0.08, 0.60), (0, 0.18, 1.18), WOLF, "spine", rot=(-6, 0, 0), roundness=0.5)
for i, x in enumerate((-0.16, -0.05, 0.06, 0.17)):
    u.cone(f"cape_tuft{i}", (x, 0.20, 0.90), (x + 0.01, 0.21, 0.80), 0.05, WOLF, "spine", segs=5)
u.cone("wolf_tail", (0, 0.22, 0.95), (0.03, 0.27, 0.60), 0.065, WOLF_DARK, "spine", segs=7)
for s, x in (("L", 0.30), ("R", -0.30)):  # лапы шкуры свисают на плечах
    u.ellipsoid(f"wolf_paw.{s}", (0.05, 0.05, 0.08), (x, -0.06, 1.33), WOLF, "spine")

# голова
u.ellipsoid("head", (0.15, 0.145, 0.165), (0, -0.02, 1.58), SKIN, "head")
u.ellipsoid("nose", (0.03, 0.035, 0.04), (0, -0.165, 1.565), SKIN_DARK, "head", u=10, v=8)
for s, x in (("L", 0.055), ("R", -0.055)):
    u.ellipsoid(f"eye.{s}", (0.02, 0.011, 0.018), (x, -0.15, 1.605), DARK, "head", u=8, v=6)
    u.rbox(f"brow.{s}", (0.065, 0.02, 0.018), (x, -0.155, 1.645), BLOND, "head",
           rot=(0, -15 if x > 0 else 15, 0), roundness=0.6)
    u.rbox(f"cheek_paint.{s}", (0.055, 0.012, 0.016), (x * 1.45, -0.135, 1.565), BLUE, "head",
           rot=(0, -10 if x > 0 else 10, 0), roundness=0.6)
    u.ellipsoid(f"hair_side.{s}", (0.03, 0.08, 0.09), (x * 2.7, 0.03, 1.56), BLOND, "head")
u.ellipsoid("mustache", (0.09, 0.035, 0.025), (0, -0.16, 1.515), BLOND, "head")
u.ellipsoid("beard", (0.12, 0.07, 0.08), (0, -0.13, 1.46), BLOND, "head")

# руки: плечи в куртке, предплечья голые с синими полосами
for s in ("L", "R"):
    u.ellipsoid(f"deltoid.{s}", (0.085, 0.085, 0.085), SH[s], JERKIN, f"upperarm.{s}")
    u.limb(f"upperarm.{s}", SH[s], EL[s], 0.07, JERKIN, f"upperarm.{s}")
    u.limb(f"forearm.{s}", EL[s], HA[s], 0.06, SKIN, f"forearm.{s}")
    for i, (t0, t1) in enumerate(((0.20, 0.28), (0.38, 0.46))):
        u.limb(f"forearm_paint{i}.{s}", EL[s].lerp(HA[s], t0), EL[s].lerp(HA[s], t1), 0.063, BLUE,
               f"forearm.{s}", overlap=0.05)
    u.limb(f"wrist_wrap.{s}", EL[s].lerp(HA[s], 0.72), EL[s].lerp(HA[s], 0.92), 0.068, LEATHER, f"forearm.{s}", overlap=0.1)
    u.ellipsoid(f"fist.{s}", (0.055, 0.055, 0.055), HA[s], SKIN, f"hand.{s}")

# ноги
for s in ("L", "R"):
    u.limb(f"thigh.{s}", HIP[s], KN[s], 0.085, TROUSERS, f"thigh.{s}")
    u.limb(f"shin.{s}", KN[s], AN[s], 0.07, WRAPS, f"shin.{s}")
    for i, t in enumerate((0.3, 0.6)):
        u.limb(f"shin_strap{i}.{s}", KN[s].lerp(AN[s], t), KN[s].lerp(AN[s], t + 0.05), 0.073, LEATHER,
               f"shin.{s}", overlap=0.05)
    u.ellipsoid(f"boot_cuff.{s}", (0.085, 0.085, 0.04), AN[s] + V((0, 0, 0.05)), WOLF, f"shin.{s}")
    u.rbox(f"boot.{s}", (0.12, 0.24, 0.11), AN[s] + V((0, -0.05, -0.06)), LEATHER, f"foot.{s}", roundness=0.6)

# одноручная бородовидная секира, лезвие вперёд
AXE = aot.tool_frame(AXE_BOTTOM, AXE_DIR, (0, -1, 0))
hz = aot.Matrix.Translation((0, 0, AXE_LEN - 0.10))
u.prism("axe_handle", 0.022, -0.03, AXE_LEN + 0.03, 8, WOOD, "weapon", AXE)
u.rbox("axe_pommel", (0.05, 0.05, 0.05), (0, 0, -0.03), METAL, "weapon", matrix=AXE, roundness=0.6)
u.rbox("axe_collar", (0.06, 0.06, 0.10), (0, 0, AXE_LEN - 0.09), METAL, "weapon", matrix=AXE, roundness=0.4)
u.slab("axe_blade", [(0.02, 0.06), (0.12, 0.07), (0.21, 0.10), (0.23, 0.02), (0.19, -0.06),
                     (0.21, -0.17), (0.13, -0.14), (0.07, -0.05), (0.02, -0.03)], 0.028, METAL, "weapon", AXE @ hz)
u.slab("axe_edge", [(0.20, 0.10), (0.24, 0.02), (0.20, -0.06), (0.22, -0.18), (0.18, -0.17),
                    (0.17, -0.06), (0.20, 0.02), (0.17, 0.08)], 0.024, METAL_EDGE, "weapon", AXE @ hz, rough=0.3)

# круглый щит на левом предплечье: дерево, синяя роспись, железный обод и умбон
n = V((0.3, -1, 0)).normalized()
c = HA["L"] + n * 0.08  # кулак держит щит изнутри и не просвечивает сквозь роспись
u.disc("shield_rim", c - n * 0.006, n, 0.25, 0.026, METAL, "shield", sides=24, rough=0.5)
u.disc("shield", c, n, 0.24, 0.036, WOOD, "shield", sides=24)
u.disc("shield_paint", c + n * 0.02, n, 0.165, 0.008, SHIELD_PAINT, "shield", sides=24)
for i in range(4):  # белые «клыки» по краю росписи
    a = math.pi / 4 + i * math.pi / 2
    t1 = n.cross(V((0, 0, 1))).normalized()
    t2 = n.cross(t1)
    p = c + n * 0.022 + (t1 * math.cos(a) + t2 * math.sin(a)) * 0.13
    u.cone(f"shield_fang{i}", p + (t1 * math.cos(a) + t2 * math.sin(a)) * 0.04, p - (t1 * math.cos(a) + t2 * math.sin(a)) * 0.03,
           0.03, FANG, "shield", segs=3)
u.ellipsoid("shield_boss", (0.055, 0.055, 0.055), c + n * 0.03, METAL, "shield", rough=0.4)

# ---------------------------------------------------------------- рендер позы покоя
u.stage()
u.renders(closeup_center=(0, -0.05, 1.35))

# ---------------------------------------------------------------- анимации (GDD §7: покой 4, ходьба 8, атака 4, смерть 6)
u.clip("idle", aot.idle_keys(), loop=True)
u.clip("walk", aot.walk_keys(stride=26, knee=45, lean=8,
                             upper=lambda p: {"upperarm.R": (8 * math.cos(p), 0, 0),
                                              "upperarm.L": (-4 * math.cos(p), 0, 0)}), loop=True)
u.clip("attack", [  # одноручный рубящий удар сверху; щит остаётся выставленным
    (0, {}),
    (5, {"rot": {"upperarm.R": (-90, 0, 0), "forearm.R": (-15, 0, 0), "spine": (-6, 0, -15),
                 "hips": (0, 0, -6), "head": (0, 0, 8)}}),                                          # замах за голову
    (9, {"rot": {"upperarm.R": (-25, 0, 0), "forearm.R": (55, 0, 0), "spine": (16, 0, 12),
                 "hips": (0, 0, 6), "head": (-10, 0, -6), "thigh.L": (-12, 0, 0), "shin.L": (15, 0, 0)},
         "loc": {"hips": (0, 0, -0.05)}}),                                                          # удар вниз-вперёд
    (14, {"rot": {"upperarm.R": (-5, 0, 0), "forearm.R": (15, 0, 0), "spine": (5, 0, 3)},
          "loc": {"hips": (0, 0, -0.015)}}),                                                        # возврат
], loop=True)
u.clip("death", aot.death_keys(), loop=False)
u.thumbnails()
u.save_and_export()
