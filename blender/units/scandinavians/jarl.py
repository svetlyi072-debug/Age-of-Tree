r"""Ярл (Скандинавы, Конюшня): всадник.

Запуск: .\blender\run.ps1 blender\units\scandinavians\jarl.py
GDD: 175 HP, 17–21 рубящего, +9 против лучников, скорость 3.5.
Образ: ярл на крепком гнедом коне. Длинная кольчуга, конический шлем с наносником, красный плащ
с золотой фибулой, круглый расписной щит, длинная датская секира. Конь: кожаная уздечка,
шерстяная попона с тканой каймой, светлые «щётки» над копытами.

Конь и всадник на одном скелете: кости всадника (hips и ниже) — дети кости коня horse,
поэтому всадник качается вместе с конём. Кости коня: horse, horse_neck, horse_head, horse_tail,
leg_front_upper/lower.L/.R, leg_back_upper/lower.L/.R.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "lib"))
import math

import aot
from aot import V

u = aot.Unit("jarl", "scandinavians")
u.view_center, u.view_scale = V((0, -0.15, 1.30)), 3.9
u.death_view = dict(center=(0.75, -0.35, 0.50), scale=5.4)

HORSE, HORSE_DARK, MUZZLE, MANE, HOOF, FEATHER = "#7a4b2a", "#5e3a20", "#4e3220", "#2e1d12", "#2a1d14", "#d8c8a8"
BLANKET, BORDER, LEATHER, SADDLE = "#2f4f8a", "#d9a73a", "#4a2e1a", "#5e3a20"
SKIN, SKIN_DARK, BEARD = "#eeb091", "#d8917a", "#b48a4a"
MAIL, MAIL_DARK, HELM, HELM_BAND = "#878d94", "#6a7077", "#9aa1a8", "#6b6f75"
CLOAK, GOLD, TROUSERS, BOOT = "#9e2b25", "#d4a63a", "#4d5a48", "#4a2e1a"
WOOD, SHIELD_FIELD, SHIELD_PAINT = "#8a5a2e", "#d9a73a", "#2f4f8a"
METAL, METAL_EDGE, DARK = "#8d949c", "#d5dade", "#1d1410"

# ---------------------------------------------------------------- конь: ключевые точки (смотрит в -Y)
BODY_C = V((0, 0, 1.20))
NECK_A, NECK_B = V((0, -0.60, 1.38)), V((0, -0.86, 1.80))
HEAD_A, HEAD_B = V((0, -0.86, 1.80)), V((0, -1.18, 1.55))
TAIL_A, TAIL_B = V((0, 0.74, 1.34)), V((0, 0.92, 1.00))
LEG = {}  # (верх, сустав, копыто)
for s, x in (("L", 0.17), ("R", -0.17)):
    LEG[f"front.{s}"] = (V((x, -0.52, 1.05)), V((x, -0.54, 0.55)), V((x, -0.54, 0.09)))
    LEG[f"back.{s}"] = (V((x, 0.50, 1.08)), V((x, 0.57, 0.56)), V((x, 0.50, 0.09)))

# ---------------------------------------------------------------- всадник: ключевые точки (верх тела как у пехоты, поднят в седло)
UP = V((0, 0.05, 0.82))
SH = {"L": V((0.26, 0.0, 1.37)) + UP, "R": V((-0.26, 0.0, 1.37)) + UP}
EL = {"L": V((0.38, -0.07, 1.14)) + UP, "R": V((-0.38, 0.05, 1.14)) + UP}
HA = {"L": V((0.30, -0.27, 1.13)) + UP, "R": V((-0.36, -0.17, 1.24)) + UP}
HIP = {"L": V((0.13, 0.05, 1.68)), "R": V((-0.13, 0.05, 1.68))}
KN = {"L": V((0.31, -0.18, 1.42)), "R": V((-0.31, -0.18, 1.42))}   # колени обхватывают коня
AN = {"L": V((0.32, -0.10, 1.08)), "R": V((-0.32, -0.10, 1.08))}
AXE_DIR = V((0, 0.12, 1)).normalized()
AXE_BASE = HA["R"] - AXE_DIR * 0.55
AXE_LEN = 1.55

bones = {
    "root": ((0, 0, 0), (0, 0, 0.12), None),
    "horse": (BODY_C, BODY_C + V((0, -0.5, 0)), "root"),
    "horse_neck": (NECK_A, NECK_B, "horse"),
    "horse_head": (HEAD_A, HEAD_B, "horse_neck"),
    "horse_tail": (TAIL_A, TAIL_B, "horse"),
    "hips": (V((0, 0.05, 1.62)), V((0, 0.05, 1.80)), "horse"),
    "spine": (V((0, 0.05, 1.80)), V((0, 0.05, 2.18)), "hips"),
    "neck": (V((0, 0.05, 2.18)), V((0, 0.05, 2.26)), "spine"),
    "head": (V((0, 0.05, 2.26)), V((0, 0.05, 2.62)), "neck"),
}
for s in ("L", "R"):
    top, joint, hoof = LEG[f"front.{s}"]
    bones[f"leg_front_upper.{s}"] = (top, joint, "horse")
    bones[f"leg_front_lower.{s}"] = (joint, hoof, f"leg_front_upper.{s}")
    top, joint, hoof = LEG[f"back.{s}"]
    bones[f"leg_back_upper.{s}"] = (top, joint, "horse")
    bones[f"leg_back_lower.{s}"] = (joint, hoof, f"leg_back_upper.{s}")
    bones[f"upperarm.{s}"] = (SH[s], EL[s], "spine")
    bones[f"forearm.{s}"] = (EL[s], HA[s], f"upperarm.{s}")
    bones[f"hand.{s}"] = (HA[s], HA[s] + (HA[s] - EL[s]).normalized() * 0.08, f"forearm.{s}")
    bones[f"thigh.{s}"] = (HIP[s], KN[s], "hips")
    bones[f"shin.{s}"] = (KN[s], AN[s], f"thigh.{s}")
    bones[f"foot.{s}"] = (AN[s], AN[s] + V((0, -0.18, -0.03)), f"shin.{s}")
bones["weapon"] = (AXE_BASE, AXE_BASE + AXE_DIR * AXE_LEN, "hand.R")
bones["shield"] = (HA["L"], HA["L"] + V((0.6, -0.8, 0)).normalized() * 0.12, "forearm.L")
u.rig(bones)

# ================================================================= конь
u.ellipsoid("horse_body", (0.30, 0.78, 0.32), BODY_C, HORSE, "horse", u=20, v=12)
u.ellipsoid("horse_chest", (0.28, 0.25, 0.30), (0, -0.55, 1.22), HORSE, "horse")
u.ellipsoid("horse_rump", (0.30, 0.30, 0.30), (0, 0.52, 1.25), HORSE, "horse")
u.limb("horse_neck", NECK_A, NECK_B, 0.16, HORSE, "horse_neck")
# грива: мягкий гребень по верху шеи и пряди, свисающие на левый бок
u.limb("mane_ridge", NECK_A + V((0, 0.09, 0.13)), NECK_B + V((0, 0.06, 0.12)), 0.055, MANE, "horse_neck", overlap=0.4)
for i in range(4):
    p = NECK_A.lerp(NECK_B, 0.15 + 0.22 * i) + V((0.07, 0.06, 0.06))
    u.ellipsoid(f"mane_lock{i}", (0.035, 0.07, 0.09), p, MANE, "horse_neck", rot=(-35, 0, 15))
u.limb("horse_head", HEAD_A, HEAD_B, 0.13, HORSE, "horse_head")
u.ellipsoid("muzzle", (0.10, 0.11, 0.10), (0, -1.20, 1.52), MUZZLE, "horse_head")
for s, x in (("L", 0.05), ("R", -0.05)):
    u.ellipsoid(f"nostril.{s}", (0.018, 0.015, 0.02), (x, -1.29, 1.53), DARK, "horse_head", u=8, v=6)
    u.ellipsoid(f"horse_eye.{s}", (0.012, 0.025, 0.025), (x * 2.3, -0.98, 1.74), DARK, "horse_head", u=8, v=6)
    u.cone(f"horse_ear.{s}", (x * 1.2, -0.86, 1.90), (x * 1.5, -0.84, 2.03), 0.035, HORSE_DARK, "horse_head", segs=5)
u.cone("forelock", (0, -0.90, 1.92), (0, -1.02, 1.82), 0.045, MANE, "horse_head", segs=5)
# уздечка: ремень вокруг морды, налобный ремень, поводья к луке седла
u.ellipsoid("bridle_nose", (0.112, 0.022, 0.112), (0, -1.12, 1.585), LEATHER, "horse_head", rot=(38, 0, 0), u=20)
u.ellipsoid("bridle_brow", (0.125, 0.022, 0.13), (0, -0.92, 1.80), LEATHER, "horse_head", rot=(38, 0, 0), u=20)
for s, x in (("L", 0.11), ("R", -0.11)):
    u.ellipsoid(f"bridle_stud.{s}", (0.02, 0.02, 0.02), (x, -1.13, 1.58), GOLD, "horse_head", u=8, v=6, rough=0.35)
    u.limb(f"rein.{s}", V((x * 0.9, -1.13, 1.56)), V((x * 0.6, -0.30, 1.62)), 0.012, LEATHER, "horse_neck", overlap=0.05)
# хвост
u.limb("tail_root", TAIL_A, TAIL_B, 0.075, MANE, "horse_tail")
u.cone("tail_tip", TAIL_B - V((0, 0.02, -0.04)), TAIL_B + V((0, 0.08, -0.30)), 0.085, MANE, "horse_tail", segs=7)
# ноги, щётки, копыта
for s in ("L", "R"):
    for part in ("front", "back"):
        top, joint, hoof = LEG[f"{part}.{s}"]
        u.limb(f"{part}_upper.{s}", top, joint, 0.105 if part == "front" else 0.125, HORSE, f"leg_{part}_upper.{s}", overlap=0.4)
        u.ellipsoid(f"{part}_joint.{s}", (0.07, 0.075, 0.075), joint, HORSE, f"leg_{part}_lower.{s}")
        u.limb(f"{part}_lower.{s}", joint, hoof, 0.06, HORSE, f"leg_{part}_lower.{s}")
        u.ellipsoid(f"{part}_feather.{s}", (0.075, 0.075, 0.06), hoof + V((0, 0, 0.07)), FEATHER, f"leg_{part}_lower.{s}")
        u.ellipsoid(f"{part}_hoof.{s}", (0.07, 0.08, 0.05), hoof - V((0, 0.01, 0.04)), HOOF, f"leg_{part}_lower.{s}")
# попона с каймой и седло
u.ellipsoid("blanket_border", (0.312, 0.36, 0.30), (0, 0.02, 1.265), BORDER, "horse", u=24, v=12)
u.ellipsoid("blanket", (0.318, 0.335, 0.292), (0, 0.02, 1.275), BLANKET, "horse", u=24, v=12)
u.rbox("saddle", (0.30, 0.42, 0.09), (0, 0.04, 1.555), SADDLE, "horse", roundness=0.6)
u.rbox("saddle_cantle", (0.28, 0.06, 0.12), (0, 0.24, 1.62), SADDLE, "horse", roundness=0.6)
u.rbox("saddle_pommel", (0.16, 0.06, 0.10), (0, -0.17, 1.61), SADDLE, "horse", roundness=0.6)
for s in ("L", "R"):
    u.rbox(f"stirrup.{s}", (0.09, 0.16, 0.025), AN[s] + V((0, -0.06, -0.075)), METAL, f"foot.{s}", roundness=0.5)

# ================================================================= всадник
u.ellipsoid("pelvis", (0.18, 0.15, 0.10), (0, 0.05, 1.68), TROUSERS, "hips")
u.ellipsoid("torso", (0.25, 0.18, 0.27), (0, 0.05, 1.99), MAIL, "spine", rough=0.55)
u.ellipsoid("mail_skirt", (0.25, 0.21, 0.13), (0, 0.05, 1.70), MAIL, "hips", rough=0.55)
u.ellipsoid("belt", (0.22, 0.165, 0.035), (0, 0.05, 1.80), LEATHER, "hips", u=20)
u.rbox("buckle", (0.07, 0.03, 0.06), (0, -0.115, 1.80), GOLD, "hips", rough=0.35)
# красный плащ с золотой фибулой
u.ellipsoid("cloak_mantle", (0.36, 0.24, 0.09), (0, 0.07, 2.22), CLOAK, "spine")
u.rbox("cloak", (0.50, 0.07, 0.62), (0, 0.30, 1.86), CLOAK, "spine", rot=(18, 0, 0), roundness=0.5)  # ниспадает на круп
u.ellipsoid("brooch", (0.035, 0.02, 0.035), (0.17, -0.13, 2.17), GOLD, "spine", u=10, v=8, rough=0.35)
# голова: конический шлем с наносником, длинная светло-русая борода
u.ellipsoid("head", (0.15, 0.145, 0.165), (0, 0.03, 2.40), SKIN, "head")
u.ellipsoid("helmet_band", (0.162, 0.158, 0.03), (0, 0.035, 2.45), HELM_BAND, "head", u=20, rough=0.45)
u.cone("helmet", (0, 0.035, 2.445), (0, 0.04, 2.70), 0.16, HELM, "head", segs=12)
u.rbox("nasal", (0.028, 0.022, 0.10), (0, -0.118, 2.405), HELM_BAND, "head", roundness=0.5, rough=0.45)
u.ellipsoid("nose", (0.03, 0.035, 0.04), (0, -0.115, 2.375), SKIN_DARK, "head", u=10, v=8)
for s, x in (("L", 0.055), ("R", -0.055)):
    u.ellipsoid(f"eye.{s}", (0.02, 0.011, 0.018), (x, -0.10, 2.415), DARK, "head", u=8, v=6)
u.ellipsoid("mustache", (0.10, 0.035, 0.025), (0, -0.11, 2.335), BEARD, "head")
u.ellipsoid("beard", (0.12, 0.07, 0.09), (0, -0.08, 2.28), BEARD, "head")
u.cone("beard_tip", (0, -0.12, 2.25), (0, -0.16, 2.08), 0.08, BEARD, "head")
# руки
for s in ("L", "R"):
    u.ellipsoid(f"deltoid.{s}", (0.085, 0.085, 0.085), SH[s], MAIL, f"upperarm.{s}", rough=0.55)
    u.limb(f"upperarm.{s}", SH[s], EL[s], 0.07, MAIL, f"upperarm.{s}")
    u.limb(f"forearm.{s}", EL[s], HA[s], 0.06, CLOAK, f"forearm.{s}")
    u.limb(f"bracer.{s}", EL[s].lerp(HA[s], 0.45), EL[s].lerp(HA[s], 0.9), 0.068, LEATHER, f"forearm.{s}", overlap=0.1)
    u.ellipsoid(f"fist.{s}", (0.055, 0.055, 0.055), HA[s], SKIN, f"hand.{s}")
# ноги в стременах
for s in ("L", "R"):
    u.limb(f"thigh.{s}", HIP[s], KN[s], 0.085, TROUSERS, f"thigh.{s}")
    u.limb(f"shin.{s}", KN[s], AN[s], 0.07, BOOT, f"shin.{s}")
    u.rbox(f"boot.{s}", (0.11, 0.22, 0.10), AN[s] + V((0, -0.05, -0.04)), BOOT, f"foot.{s}", roundness=0.6)
# длинная датская секира в правой руке, лезвие вперёд
AXE = aot.tool_frame(AXE_BASE, AXE_DIR, (0, -1, 0))
hz = aot.Matrix.Translation((0, 0, AXE_LEN - 0.14))
u.prism("axe_handle", 0.022, 0.0, AXE_LEN + 0.03, 8, WOOD, "weapon", AXE)
u.rbox("axe_collar", (0.06, 0.06, 0.12), (0, 0, AXE_LEN - 0.12), METAL, "weapon", matrix=AXE, roundness=0.4)
u.slab("axe_blade", [(0.02, 0.10), (0.14, 0.13), (0.27, 0.20), (0.31, 0.06), (0.29, -0.08), (0.30, -0.22),
                     (0.18, -0.16), (0.08, -0.06), (0.02, -0.05)], 0.03, METAL, "weapon", AXE @ hz)
u.slab("axe_edge", [(0.25, 0.20), (0.32, 0.06), (0.30, -0.08), (0.31, -0.23), (0.27, -0.21), (0.26, -0.08),
                    (0.28, 0.06), (0.23, 0.17)], 0.026, METAL_EDGE, "weapon", AXE @ hz, rough=0.3)
# круглый щит на левой руке: золотое поле, синяя роспись, умбон
n = V((0.6, -0.8, 0)).normalized()
c = HA["L"] + n * 0.08
u.disc("shield_rim", c - n * 0.006, n, 0.27, 0.026, METAL, "shield", sides=24, rough=0.5)
u.disc("shield", c, n, 0.26, 0.036, SHIELD_FIELD, "shield", sides=24)
u.disc("shield_paint", c + n * 0.02, n, 0.17, 0.008, SHIELD_PAINT, "shield", sides=24)
u.ellipsoid("shield_boss", (0.06, 0.06, 0.06), c + n * 0.03, METAL, "shield", rough=0.4)

# ---------------------------------------------------------------- рендер позы покоя
u.stage()
u.renders(closeup_center=(0, -0.05, 2.12))

# ---------------------------------------------------------------- анимации (GDD §7: покой 4, бег 8, атака 4, смерть 6)
G = aot.merge


def horse_legs(fu, fl, bu, bl):
    """Одинаково для обеих передних (fu, fl) и задних (bu, bl) ног."""
    return {"rot": {"leg_front_upper.L": (fu, 0, 0), "leg_front_upper.R": (fu, 0, 0),
                    "leg_front_lower.L": (fl, 0, 0), "leg_front_lower.R": (fl, 0, 0),
                    "leg_back_upper.L": (bu, 0, 0), "leg_back_upper.R": (bu, 0, 0),
                    "leg_back_lower.L": (bl, 0, 0), "leg_back_lower.R": (bl, 0, 0)}}


u.clip("idle", [  # конь дышит, кивает, машет хвостом; всадник дышит
    (0, {}),
    (12, {"rot": {"horse_neck": (3, 0, 0), "horse_head": (4, 0, 0), "horse_tail": (0, 0, 10), "spine": (2, 0, 0)},
          "loc": {"horse": (0, 0, -0.008)}}),
    (24, {"rot": {"horse_neck": (5, 0, 0), "horse_head": (2, 0, 0), "horse_tail": (0, 0, -6), "spine": (3, 0, 0)},
          "loc": {"horse": (0, 0, -0.012)}}),
    (36, {"rot": {"horse_neck": (1, 0, 0), "horse_tail": (0, 0, 4), "spine": (1, 0, 0)}}),
], loop=True)

gallop = []  # галоп: 8 поз за 16 кадров; ноги со сдвигом фаз, корпус качается вперёд-назад
PHASE = {"front.L": 0.0, "front.R": 0.4 * math.pi, "back.L": math.pi, "back.R": 1.4 * math.pi}
for i in range(8):
    p = 2 * math.pi * i / 8
    rot = {}
    for key, ph in PHASE.items():
        part, s = key.split(".")
        q = p + ph
        rot[f"leg_{part}_upper.{s}"] = (-28 * math.cos(q), 0, 0)
        rot[f"leg_{part}_lower.{s}"] = (10 + 50 * max(0.0, math.sin(q)), 0, 0)
    rot.update({"horse": (4 * math.sin(p), 0, 0), "horse_neck": (-6 * math.sin(p), 0, 0),
                "horse_head": (3 * math.sin(p), 0, 0), "horse_tail": (12 * math.cos(p), 0, 0),
                "hips": (-3 * math.sin(p), 0, 0), "spine": (8, 0, 0), "head": (-5, 0, 0)})
    gallop.append((i * 2, {"rot": rot, "loc": {"horse": (0, 0, 0.04 * math.cos(p)), "hips": (0, 0, -0.02 * math.cos(p))}}))
u.clip("walk", gallop, loop=True)

u.clip("attack", [  # конь привстаёт, всадник рубит секирой вниз-вперёд
    (0, {}),
    (6, G(horse_legs(-30, 60, 8, 5), {"rot": {"horse": (-7, 0, 0), "horse_neck": (-8, 0, 0),
                                               "upperarm.R": (150, 0, -10), "spine": (-10, 0, -20), "upperarm.L": (-20, 0, 0)}})),
    (10, G(horse_legs(15, 15, -5, 5), {"rot": {"horse": (5, 0, 0), "horse_neck": (6, 0, 0),
                                                "upperarm.R": (-60, 0, 10), "forearm.R": (35, 0, 0),
                                                "spine": (22, 0, 18), "head": (-12, 0, -6)},
                                       "loc": {"horse": (0, 0, -0.03)}})),
    (15, G(horse_legs(5, 10, 0, 5), {"rot": {"horse": (2, 0, 0), "upperarm.R": (-20, 0, 5), "forearm.R": (15, 0, 0),
                                              "spine": (8, 0, 6)}})),
], loop=True)

u.clip("death", [  # конь встаёт на дыбы, подгибает ноги и заваливается на левый бок вместе с всадником
    (0, {}),
    (4, G(horse_legs(-35, 70, 5, 0), {"rot": {"horse": (-14, 0, 0), "horse_neck": (-10, 0, 0), "spine": (-15, 0, 0),
                                               "head": (-10, 0, 0)}})),
    (9, G(horse_legs(25, 40, -10, 20), {"rot": {"horse": (6, 0, 0), "spine": (10, 0, 0)}, "loc": {"horse": (0, 0, -0.15)}})),
    (14, G(horse_legs(30, 50, -20, 30), aot.arms_x(20), {"rot": {"root": (0, 30, 0), "horse": (4, 0, 0)},
                                                           "loc": {"horse": (0, 0, -0.25)}})),
    (20, G(horse_legs(-10, 20, 10, 15), aot.arms_x(40), {"rot": {"root": (0, 72, 0), "horse_neck": (10, 0, 0)},
                                                           "loc": {"root": (0, 0, 0.20)}})),
    (26, G(horse_legs(-15, 10, 15, 10), aot.arms_x(50), {"rot": {"root": (0, 82, 0), "horse_neck": (15, 0, 0),
                                                                  "horse_head": (10, 0, 0), "spine": (5, 0, 0)},
                                                           "loc": {"root": (0, 0, 0.27)}})),
], loop=False)

u.thumbnails()
u.save_and_export()
