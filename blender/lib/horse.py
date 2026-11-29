r"""Общий конь для всадников (из Ярла): скелет, модель, анимации покоя, галопа, привставания и падения на бок.

Конь смотрит в -Y. Кости: horse, horse_neck, horse_head, horse_tail,
leg_front_upper/lower.L/.R, leg_back_upper/lower.L/.R. Всадник садится на кость horse.
"""
import math

import aot
from aot import V

BODY_C = V((0, 0, 1.20))
NECK_A, NECK_B = V((0, -0.60, 1.38)), V((0, -0.86, 1.80))
HEAD_A, HEAD_B = V((0, -0.86, 1.80)), V((0, -1.18, 1.55))
TAIL_A, TAIL_B = V((0, 0.74, 1.34)), V((0, 0.92, 1.00))
LEG = {}
for _s, _x in (("L", 0.17), ("R", -0.17)):
    LEG[f"front.{_s}"] = (V((_x, -0.52, 1.05)), V((_x, -0.54, 0.55)), V((_x, -0.54, 0.09)))
    LEG[f"back.{_s}"] = (V((_x, 0.50, 1.08)), V((_x, 0.57, 0.56)), V((_x, 0.50, 0.09)))
UP = V((0, 0.05, 0.82))  # сдвиг стоячей фигуры в седло


def rider_points(SH, EL, HA):
    """Ноги всадника обхватывают коня; руки задаются юнитом."""
    return dict(SH=SH, EL=EL, HA=HA,
                HIP={"L": V((0.13, 0.05, 1.68)), "R": V((-0.13, 0.05, 1.68))},
                KN={"L": V((0.31, -0.18, 1.42)), "R": V((-0.31, -0.18, 1.42))},
                AN={"L": V((0.32, -0.10, 1.08)), "R": V((-0.32, -0.10, 1.08))})


def bones(P, extra=None):
    b = {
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
        for part in ("front", "back"):
            top, joint, hoof = LEG[f"{part}.{s}"]
            b[f"leg_{part}_upper.{s}"] = (top, joint, "horse")
            b[f"leg_{part}_lower.{s}"] = (joint, hoof, f"leg_{part}_upper.{s}")
        b[f"upperarm.{s}"] = (P["SH"][s], P["EL"][s], "spine")
        b[f"forearm.{s}"] = (P["EL"][s], P["HA"][s], f"upperarm.{s}")
        b[f"hand.{s}"] = (P["HA"][s], P["HA"][s] + (P["HA"][s] - P["EL"][s]).normalized() * 0.08, f"forearm.{s}")
        b[f"thigh.{s}"] = (P["HIP"][s], P["KN"][s], "hips")
        b[f"shin.{s}"] = (P["KN"][s], P["AN"][s], f"thigh.{s}")
        b[f"foot.{s}"] = (P["AN"][s], P["AN"][s] + V((0, -0.18, -0.03)), f"shin.{s}")
    b.update(extra or {})
    return b


def build(u, coat="#7a4b2a", dark="#5e3a20", mane="#2e1d12", muzzle="#4e3220", hoof="#2a1d14", feather="#d8c8a8",
          cloth="#b0302a", cloth_border="#d9a83a", saddle="#3a2a1e", leather="#3a2414", stud="#d9a83a",
          face_guard=None, barding=None, barding_trim=None, metal="#8d949c"):
    """Конь. face_guard — цвет налобника; barding — цвет полной брони (шея, грудь, круп, голова)."""
    u.ellipsoid("horse_body", (0.30, 0.78, 0.32), BODY_C, coat, "horse", u=20, v=12)
    u.ellipsoid("horse_chest", (0.28, 0.25, 0.30), (0, -0.55, 1.22), coat, "horse")
    u.ellipsoid("horse_rump", (0.30, 0.30, 0.30), (0, 0.52, 1.25), coat, "horse")
    u.limb("horse_neck", NECK_A, NECK_B, 0.16, coat, "horse_neck")
    u.limb("mane_ridge", NECK_A + V((0, 0.09, 0.13)), NECK_B + V((0, 0.06, 0.12)), 0.055, mane, "horse_neck", overlap=0.4)
    for i in range(4):
        p = NECK_A.lerp(NECK_B, 0.15 + 0.22 * i) + V((0.07, 0.06, 0.06))
        u.ellipsoid(f"mane_lock{i}", (0.035, 0.07, 0.09), p, mane, "horse_neck", rot=(-35, 0, 15))
    u.limb("horse_head", HEAD_A, HEAD_B, 0.13, coat, "horse_head")
    u.ellipsoid("muzzle", (0.10, 0.11, 0.10), (0, -1.20, 1.52), muzzle, "horse_head")
    for s, x in (("L", 0.05), ("R", -0.05)):
        u.ellipsoid(f"nostril.{s}", (0.018, 0.015, 0.02), (x, -1.29, 1.53), "#1d1410", "horse_head", u=8, v=6)
        u.ellipsoid(f"horse_eye.{s}", (0.012, 0.025, 0.025), (x * 2.3, -0.98, 1.74), "#1d1410", "horse_head", u=8, v=6)
        u.cone(f"horse_ear.{s}", (x * 1.2, -0.86, 1.90), (x * 1.5, -0.84, 2.03), 0.035, dark, "horse_head", segs=5)
    u.cone("forelock", (0, -0.90, 1.92), (0, -1.02, 1.82), 0.045, mane, "horse_head", segs=5)
    u.ellipsoid("bridle_nose", (0.112, 0.022, 0.112), (0, -1.12, 1.585), leather, "horse_head", rot=(38, 0, 0), u=20)
    u.ellipsoid("bridle_brow", (0.125, 0.022, 0.13), (0, -0.92, 1.80), leather, "horse_head", rot=(38, 0, 0), u=20)
    for s, x in (("L", 0.11), ("R", -0.11)):
        u.ellipsoid(f"bridle_stud.{s}", (0.02, 0.02, 0.02), (x, -1.13, 1.58), stud, "horse_head", u=8, v=6, rough=0.35)
        u.limb(f"rein.{s}", V((x * 0.9, -1.13, 1.56)), V((x * 0.6, -0.30, 1.62)), 0.012, leather, "horse_neck",
               overlap=0.05, u=6, v=4)
    u.limb("tail_root", TAIL_A, TAIL_B, 0.075, mane, "horse_tail")
    u.cone("tail_tip", TAIL_B - V((0, 0.02, -0.04)), TAIL_B + V((0, 0.08, -0.30)), 0.085, mane, "horse_tail", segs=7)
    for s in ("L", "R"):
        for part in ("front", "back"):
            top, joint, hf = LEG[f"{part}.{s}"]
            u.limb(f"{part}_upper.{s}", top, joint, 0.105 if part == "front" else 0.125, coat, f"leg_{part}_upper.{s}",
                   overlap=0.4)
            u.ellipsoid(f"{part}_joint.{s}", (0.07, 0.075, 0.075), joint, coat, f"leg_{part}_lower.{s}")
            u.limb(f"{part}_lower.{s}", joint, hf, 0.06, coat, f"leg_{part}_lower.{s}")
            u.ellipsoid(f"{part}_feather.{s}", (0.075, 0.075, 0.06), hf + V((0, 0, 0.07)), feather, f"leg_{part}_lower.{s}")
            u.ellipsoid(f"{part}_hoof.{s}", (0.07, 0.08, 0.05), hf - V((0, 0.01, 0.04)), hoof, f"leg_{part}_lower.{s}")
    if cloth:  # попона с каймой
        u.ellipsoid("blanket_border", (0.312, 0.36, 0.30), (0, 0.02, 1.265), cloth_border, "horse", u=24, v=12)
        u.ellipsoid("blanket", (0.318, 0.335, 0.292), (0, 0.02, 1.275), cloth, "horse", u=24, v=12)
    u.rbox("saddle", (0.30, 0.42, 0.09), (0, 0.04, 1.555), saddle, "horse", roundness=0.6)
    u.rbox("saddle_cantle", (0.28, 0.06, 0.12), (0, 0.24, 1.62), saddle, "horse", roundness=0.6)
    u.rbox("saddle_pommel", (0.16, 0.06, 0.10), (0, -0.17, 1.61), saddle, "horse", roundness=0.6)
    if face_guard:  # налобник
        u.rbox("face_guard", (0.13, 0.30, 0.03), (0, -1.03, 1.71), face_guard, "horse_head", rot=(38, 0, 0), roundness=0.4,
               rough=0.45)
    if barding:  # полная конская броня: пластины поверх шеи, груди, корпуса, крупа и головы
        trim = barding_trim or cloth_border
        u.limb("bard_neck", NECK_A + V((0, -0.01, 0.0)), NECK_B, 0.175, barding, "horse_neck", overlap=0.2)
        for i in range(4):
            p = NECK_A.lerp(NECK_B, 0.12 + 0.25 * i)
            u.ellipsoid(f"bard_neck_band{i}", (0.18, 0.03, 0.18), p, trim, "horse_neck", rot=(-55, 0, 0), u=16, v=6)
        u.ellipsoid("bard_chest", (0.30, 0.27, 0.32), (0, -0.56, 1.20), barding, "horse")
        u.ellipsoid("bard_body", (0.32, 0.62, 0.31), (0, 0.05, 1.18), barding, "horse", u=20, v=12)
        u.ellipsoid("bard_rump", (0.315, 0.31, 0.31), (0, 0.53, 1.24), barding, "horse")
        for i, y in enumerate((-0.45, -0.15, 0.15, 0.45)):
            u.ellipsoid(f"bard_band{i}", (0.325, 0.025, 0.315), (0, y, 1.18), trim, "horse", u=20, v=8)
        u.rbox("bard_face", (0.15, 0.34, 0.035), (0, -1.03, 1.71), barding, "horse_head", rot=(38, 0, 0), roundness=0.4)
        u.cone("bard_horn", (0, -0.95, 1.83), (0, -1.02, 1.98), 0.03, trim, "horse_head", segs=6)
        for s in ("L", "R"):  # юбка брони над ногами
            for part, y in (("front", -0.52), ("back", 0.50)):
                x = 0.20 if s == "L" else -0.20
                u.rbox(f"bard_skirt_{part}.{s}", (0.05, 0.36, 0.22), (x * 1.45, y, 0.95), barding, "horse", roundness=0.4)
                u.rbox(f"bard_skirt_trim_{part}.{s}", (0.055, 0.37, 0.03), (x * 1.46, y, 0.84), trim, "horse", roundness=0.4)


def legs(fu, fl, bu, bl):
    return {"rot": {"leg_front_upper.L": (fu, 0, 0), "leg_front_upper.R": (fu, 0, 0),
                    "leg_front_lower.L": (fl, 0, 0), "leg_front_lower.R": (fl, 0, 0),
                    "leg_back_upper.L": (bu, 0, 0), "leg_back_upper.R": (bu, 0, 0),
                    "leg_back_lower.L": (bl, 0, 0), "leg_back_lower.R": (bl, 0, 0)}}


def idle_keys():
    return [
        (0, {}),
        (12, {"rot": {"horse_neck": (3, 0, 0), "horse_head": (4, 0, 0), "horse_tail": (0, 0, 10), "spine": (2, 0, 0)},
              "loc": {"horse": (0, 0, -0.008)}}),
        (24, {"rot": {"horse_neck": (5, 0, 0), "horse_head": (2, 0, 0), "horse_tail": (0, 0, -6), "spine": (3, 0, 0)},
              "loc": {"horse": (0, 0, -0.012)}}),
        (36, {"rot": {"horse_neck": (1, 0, 0), "horse_tail": (0, 0, 4), "spine": (1, 0, 0)}}),
    ]


def gallop_keys(step=2, rider=None):
    """Галоп: 8 поз, ноги со сдвигом фаз. rider(p) — дополнительные повороты всадника."""
    phase = {"front.L": 0.0, "front.R": 0.4 * math.pi, "back.L": math.pi, "back.R": 1.4 * math.pi}
    keys = []
    for i in range(8):
        p = 2 * math.pi * i / 8
        rot = {}
        for key, ph in phase.items():
            part, s = key.split(".")
            q = p + ph
            rot[f"leg_{part}_upper.{s}"] = (-28 * math.cos(q), 0, 0)
            rot[f"leg_{part}_lower.{s}"] = (10 + 50 * max(0.0, math.sin(q)), 0, 0)
        rot.update({"horse": (4 * math.sin(p), 0, 0), "horse_neck": (-6 * math.sin(p), 0, 0),
                    "horse_head": (3 * math.sin(p), 0, 0), "horse_tail": (12 * math.cos(p), 0, 0),
                    "hips": (-3 * math.sin(p), 0, 0), "spine": (8, 0, 0), "head": (-5, 0, 0)})
        if rider:
            rot.update(rider(p))
        keys.append((i * step, {"rot": rot, "loc": {"horse": (0, 0, 0.04 * math.cos(p)), "hips": (0, 0, -0.02 * math.cos(p))}}))
    return keys


def death_keys():
    G = aot.merge
    return [
        (0, {}),
        (4, G(legs(-35, 70, 5, 0), {"rot": {"horse": (-14, 0, 0), "horse_neck": (-10, 0, 0), "spine": (-15, 0, 0),
                                             "head": (-10, 0, 0)}})),
        (9, G(legs(25, 40, -10, 20), {"rot": {"horse": (6, 0, 0), "spine": (10, 0, 0)}, "loc": {"horse": (0, 0, -0.15)}})),
        (14, G(legs(30, 50, -20, 30), aot.arms_x(20), {"rot": {"root": (0, 30, 0), "horse": (4, 0, 0)},
                                                        "loc": {"horse": (0, 0, -0.25)}})),
        (20, G(legs(-10, 20, 10, 15), aot.arms_x(40), {"rot": {"root": (0, 72, 0), "horse_neck": (10, 0, 0)},
                                                        "loc": {"root": (0, 0, 0.20)}})),
        (26, G(legs(-15, 10, 15, 10), aot.arms_x(50), {"rot": {"root": (0, 82, 0), "horse_neck": (15, 0, 0),
                                                                "horse_head": (10, 0, 0), "spine": (5, 0, 0)},
                                                        "loc": {"root": (0, 0, 0.27)}})),
    ]


def setup_view(u):
    u.view_center, u.view_scale = V((0, -0.15, 1.30)), 3.9
    u.death_view = dict(center=(0.75, -0.35, 0.50), scale=5.4)
