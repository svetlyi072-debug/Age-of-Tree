r"""Общее для юнитов Китайцев: палитра, позы, тело с халатом, ламеллярный доспех, шлемы и оружие.

Палитра императорская: красный, золото, нефрит, чёрный лак, железо, белая штукатурка.
Тело строится по ключевым точкам P (как у Ацтеков); dz/dy сдвигают туловище и голову (всадник в седле).
"""
import math

import aot
from aot import V

SKIN, SKIN_DARK, HAIR = "#e8b48c", "#cf9470", "#16120f"
RED, RED_DARK, GOLD, JADE = "#b0302a", "#7e1f1b", "#d9a83a", "#3f9a6a"
LACQUER, IRON, IRON_DARK, BRASS = "#24211f", "#7d838a", "#5a6067", "#b8923a"
BLUE, GREY, GREEN, WHITE, STRAW = "#3b5a8a", "#8a8d86", "#3f6a4a", "#efe8d8", "#d7b56a"
WOOD, WOOD_DARK, LEATHER, BLACK_CLOTH = "#8a5a2e", "#5e3a1c", "#5a3a22", "#2a2724"
DARK, FUR = "#1d1410", "#8a6a4a"
LR = ("L", "R")


def warrior_points():
    return dict(
        SH={"L": V((0.26, 0.0, 1.37)), "R": V((-0.26, 0.0, 1.37))},
        EL={"L": V((0.36, -0.08, 1.12)), "R": V((-0.37, -0.06, 1.14))},
        HA={"L": V((0.24, -0.26, 1.16)), "R": V((-0.33, -0.24, 1.28))},
        HIP={"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))},
        KN={"L": V((0.15, -0.10, 0.48)), "R": V((-0.15, 0.06, 0.47))},
        AN={"L": V((0.16, -0.12, 0.12)), "R": V((-0.16, 0.10, 0.12))},
    )


def legs_stance():
    return dict(HIP={"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))},
                KN={"L": V((0.15, -0.10, 0.48)), "R": V((-0.15, 0.06, 0.47))},
                AN={"L": V((0.16, -0.12, 0.12)), "R": V((-0.16, 0.10, 0.12))})


def two_hand_points(butt, tip, t_rear, t_front, el_rear, el_front):
    """Позы с древковым оружием в двух руках: правая сзади (t_rear), левая спереди (t_front)."""
    line = lambda t: V(butt).lerp(V(tip), t)
    P = dict(SH={"L": V((0.25, 0.0, 1.37)), "R": V((-0.25, 0.0, 1.37))},
             EL={"L": V(el_front), "R": V(el_rear)},
             HA={"L": line(t_front), "R": line(t_rear)})
    P.update(legs_stance())
    return P


def rig(u, P, extra=None, **kw):
    bones = aot.humanoid_bones(P["SH"], P["EL"], P["HA"], P["HIP"], P["KN"], P["AN"], **kw)
    bones.update(extra or {})
    u.rig(bones)


def body(u, P, *, torso=BLUE, torso_r=(0.22, 0.16, 0.26), robe=None, trousers=GREY, boots=BLACK_CLOTH, belt=LEATHER,
         upper_arm=None, lower_arm=None, hands=SKIN, head=True, hair=True, mustache=False, dz=0.0, dy=0.0,
         quilting=None, legs=True):
    """Тело: штаны, халат (или куртка), пояс, руки, сапоги, голова с пучком волос на макушке."""
    up = V((0, dy, dz))
    ua, la = upper_arm or torso, lower_arm or torso
    u.ellipsoid("pelvis", (0.17, 0.13, 0.11), V((0, 0, 0.86)) + up, trousers, "hips")
    u.ellipsoid("torso", torso_r, V((0, 0, 1.17)) + up, torso, "spine")
    if quilting:
        for i, z in enumerate((1.02, 1.14, 1.26)):
            k = math.sqrt(max(0.0, 1 - ((z - 1.17) / torso_r[2]) ** 2))
            u.ellipsoid(f"quilt{i}", (torso_r[0] * k + 0.004, torso_r[1] * k + 0.004, 0.012), V((0, 0, z)) + up,
                        quilting, "spine", u=20, v=6)
    if robe:  # полы халата до середины бедра
        u.ellipsoid("robe_skirt", (0.235, 0.18, 0.17), V((0, 0, 0.84)) + up, robe, "hips")
    u.ellipsoid("belt", (0.20, 0.15, 0.035), V((0, 0, 0.96)) + up, belt, "hips", u=18)
    if head:
        u.ellipsoid("head", (0.15, 0.145, 0.165), V((0, -0.02, 1.58)) + up, SKIN, "head")
        u.ellipsoid("nose", (0.028, 0.03, 0.035), V((0, -0.162, 1.565)) + up, SKIN_DARK, "head", u=10, v=8)
        for s, x in (("L", 0.055), ("R", -0.055)):
            u.ellipsoid(f"eye.{s}", (0.022, 0.01, 0.012), V((x, -0.15, 1.60)) + up, DARK, "head", u=8, v=6)
            u.rbox(f"brow.{s}", (0.06, 0.016, 0.014), V((x, -0.155, 1.635)) + up, HAIR, "head",
                   rot=(0, -10 if x > 0 else 10, 0), roundness=0.6)
            u.ellipsoid(f"ear.{s}", (0.022, 0.035, 0.045), V((x * 2.7, 0.0, 1.57)) + up, SKIN, "head", u=10, v=8)
            if mustache:
                u.limb(f"mustache.{s}", V((x * 0.25, -0.16, 1.525)) + up, V((x * 1.4, -0.14, 1.47)) + up, 0.012, HAIR,
                       "head", overlap=0.2, u=6, v=4)
    if hair:
        u.ellipsoid("hair_cap", (0.158, 0.153, 0.11), V((0, 0.005, 1.655)) + up, HAIR, "head")
        u.ellipsoid("hair_bun", (0.055, 0.055, 0.05), V((0, 0.02, 1.79)) + up, HAIR, "head")
        u.limb("hairpin", V((-0.08, 0.02, 1.80)) + up, V((0.08, 0.02, 1.80)) + up, 0.008, GOLD, "head", overlap=0.0, u=6, v=4)
    for s in LR:
        u.ellipsoid(f"deltoid.{s}", (0.08, 0.08, 0.08), P["SH"][s], ua, f"upperarm.{s}")
        u.limb(f"upperarm.{s}", P["SH"][s], P["EL"][s], 0.065, ua, f"upperarm.{s}", overlap=0.4)
        u.ellipsoid(f"elbow.{s}", (0.058, 0.058, 0.058), P["EL"][s], la, f"forearm.{s}")
        u.limb(f"forearm.{s}", P["EL"][s], P["HA"][s], 0.058, la, f"forearm.{s}", overlap=0.4)
        u.ellipsoid(f"fist.{s}", (0.052, 0.052, 0.052), P["HA"][s], hands, f"hand.{s}")
        if legs:
            u.limb(f"thigh.{s}", P["HIP"][s], P["KN"][s], 0.082, trousers, f"thigh.{s}", overlap=0.4)
            u.ellipsoid(f"knee.{s}", (0.068, 0.068, 0.068), P["KN"][s], trousers, f"shin.{s}")
            u.limb(f"shin.{s}", P["KN"][s], P["AN"][s], 0.066, trousers, f"shin.{s}", overlap=0.4)
            u.limb(f"boot_top.{s}", P["KN"][s].lerp(P["AN"][s], 0.45), P["AN"][s], 0.072, boots, f"shin.{s}", overlap=0.3)
            u.rbox(f"boot.{s}", (0.11, 0.24, 0.10), P["AN"][s] + V((0, -0.05, -0.06)), boots, f"foot.{s}", roundness=0.6)


def lamellar(u, color, trim, torso_r=(0.22, 0.16, 0.26), dz=0.0, dy=0.0, shoulders=None, skirt=True):
    """Ламеллярный доспех: ряды пластин поверх торса (полосы с тёмными швами), наплечники, набедренная юбка."""
    up = V((0, dy, dz))
    for i, z in enumerate((0.99, 1.08, 1.17, 1.26)):
        k = math.sqrt(max(0.0, 1 - ((z - 1.17) / torso_r[2]) ** 2))
        u.ellipsoid(f"lamellar{i}", (torso_r[0] * k + 0.012, torso_r[1] * k + 0.012, 0.045), V((0, 0, z)) + up, color,
                    "spine", u=24, v=6, rough=0.5)
        u.ellipsoid(f"lamellar_seam{i}", (torso_r[0] * k + 0.016, torso_r[1] * k + 0.016, 0.008), V((0, 0, z - 0.045)) + up,
                    trim, "spine", u=24, v=4)
    for s, sh in (shoulders or {}).items():
        u.ellipsoid(f"pauldron.{s}", (0.10, 0.10, 0.06), sh + V((0, 0, 0.03)), color, f"upperarm.{s}", rough=0.5)
        u.ellipsoid(f"pauldron_trim.{s}", (0.104, 0.104, 0.012), sh + V((0, 0, 0.0)), trim, f"upperarm.{s}", u=16, v=4)
    if skirt:
        u.ellipsoid("tassets", (0.24, 0.185, 0.12), V((0, 0, 0.83)) + up, color, "hips", rough=0.5)
        u.ellipsoid("tassets_trim", (0.245, 0.19, 0.012), V((0, 0, 0.72)) + up, trim, "hips", u=24, v=4)


def helmet(u, kind, color=IRON, plume=RED, trim=GOLD, dz=0.0, dy=0.0):
    up = V((0, dy, dz))
    if kind in ("pointed", "crest", "wide"):
        u.ellipsoid("helm_bowl", (0.168, 0.163, 0.115), V((0, -0.01, 1.665)) + up, color, "head", rough=0.45)
        u.ellipsoid("helm_rim", (0.172, 0.167, 0.02), V((0, -0.01, 1.63)) + up, trim, "head", u=20, v=4, rough=0.4)
        u.ellipsoid("neck_guard", (0.17, 0.12, 0.10), V((0, 0.07, 1.55)) + up, color, "head", rough=0.5)
    if kind == "pointed":
        u.cone("helm_spike", V((0, -0.01, 1.76)) + up, V((0, -0.01, 1.92)) + up, 0.03, trim, "head", segs=8)
        u.ellipsoid("plume", (0.05, 0.05, 0.09), V((0, 0.03, 1.86)) + up, plume, "head", rot=(-25, 0, 0))
    elif kind == "crest":
        u.slab("helm_crest", [(-0.0, 0.0), (0.20, 0.03), (0.26, 0.22), (0.05, 0.12)], 0.02, trim, "head",
               aot.Matrix.Translation(V((0, 0.0, 1.74)) + up) @ aot.rot_m((0, 0, 90)) @ aot.Matrix.Translation((0, 0, 0)))
        u.ellipsoid("plume", (0.05, 0.05, 0.12), V((0, 0.10, 1.90)) + up, plume, "head", rot=(-30, 0, 0))
        for s, x in (("L", 0.13), ("R", -0.13)):
            u.cone(f"helm_wing.{s}", V((x, -0.02, 1.68)) + up, V((x * 1.9, 0.02, 1.86)) + up, 0.03, trim, "head", segs=5)
    elif kind == "wide":
        u.disc("helm_brim", V((0, -0.01, 1.64)) + up, (0, 0, 1), 0.25, 0.018, color, "head", sides=24, rough=0.45)
        u.ellipsoid("helm_knob", (0.03, 0.03, 0.03), V((0, -0.01, 1.785)) + up, trim, "head", u=8, v=6)
    elif kind == "soft":  # мягкая шапка с красной кистью
        u.ellipsoid("cap", (0.165, 0.16, 0.10), V((0, 0.0, 1.67)) + up, color, "head")
        u.ellipsoid("cap_band", (0.168, 0.163, 0.02), V((0, 0.0, 1.62)) + up, trim, "head", u=20, v=4)
        u.cone("tassel", V((0, 0.0, 1.76)) + up, V((0, 0.06, 1.66)) + up, 0.05, plume, "head", segs=8)
    elif kind == "felt":  # войлочная шапка с коротким плюмажем
        u.limb("cap", V((0, 0.0, 1.62)) + up, V((0, 0.0, 1.76)) + up, 0.16, color, "head", overlap=0.3)
        u.ellipsoid("plume", (0.035, 0.035, 0.07), V((0, 0.02, 1.82)) + up, plume, "head")
    elif kind == "fur":  # меховая шапка конника
        u.ellipsoid("cap_fur", (0.175, 0.17, 0.06), V((0, 0.0, 1.64)) + up, FUR, "head")
        u.cone("cap_top", V((0, 0.0, 1.66)) + up, V((0, 0.02, 1.84)) + up, 0.13, color, "head", segs=12)
    elif kind == "straw":  # широкая коническая соломенная шляпа
        u.cone("straw_hat", V((0, -0.01, 1.66)) + up, V((0, -0.01, 1.86)) + up, 0.34, STRAW, "head", segs=20)
        u.ellipsoid("straw_band", (0.16, 0.155, 0.02), V((0, -0.01, 1.665)) + up, WOOD_DARK, "head", u=20, v=4)


def dao(u, prefix, frame, bone, length=0.72, blade="#c9cfd6"):
    """Сабля дао: рукоять, гарда, изогнутый клинок (локальная Z вдоль клинка, X — сторона лезвия)."""
    u.prism(f"{prefix}_grip", 0.02, -0.14, 0.0, 8, LACQUER, bone, frame)
    u.ellipsoid(f"{prefix}_pommel", (0.025, 0.025, 0.025), frame @ V((0, 0, -0.15)), GOLD, bone, u=8, v=6)
    u.disc(f"{prefix}_guard", frame @ V((0, 0, 0.01)), frame.to_3x3() @ V((0, 0, 1)), 0.045, 0.015, GOLD, bone, sides=10)
    u.slab(f"{prefix}_blade", [(-0.018, 0.02), (0.022, 0.02), (0.042, length * 0.6), (0.05, length * 0.86), (0.015, length),
                               (-0.008, length * 0.85), (-0.018, length * 0.4)], 0.012, blade, bone, frame, rough=0.3)


def spear(u, prefix, frame, bone, length=2.6, head=0.22, tassel=RED, shaft=WOOD):
    """Копьё: древко по локальной Z от 0 до length, листовидный наконечник и красная кисть под ним."""
    u.prism(f"{prefix}_shaft", 0.02, 0.0, length, 8, shaft, bone, frame)
    u.slab(f"{prefix}_head", [(-0.035, 0.0), (0.035, 0.0), (0.04, head * 0.4), (0.0, head), (-0.04, head * 0.4)], 0.014,
           "#c9cfd6", bone, frame @ aot.Matrix.Translation((0, 0, length)), rough=0.3)
    if tassel:
        u.ellipsoid(f"{prefix}_tassel", (0.05, 0.05, 0.08), frame @ V((0, 0, length - 0.06)), tassel, bone)
    u.cone(f"{prefix}_butt", frame @ V((0, 0, 0.02)), frame @ V((0, 0, -0.08)), 0.022, IRON, bone, segs=6)


def round_shield(u, prefix, center, normal, radius, bone, colors=(STRAW, "#a8823f"), boss=IRON):
    """Круглый плетёный щит из ротанга: концентрические кольца плетения и железный умбон."""
    n = V(normal).normalized()
    c = V(center)
    for i, r in enumerate((1.0, 0.78, 0.56, 0.34)):
        u.disc(f"{prefix}_ring{i}", c + n * (0.006 * i), n, radius * r, 0.03, colors[i % 2], bone, sides=24)
    u.ellipsoid(f"{prefix}_boss", (0.05, 0.05, 0.05), c + n * 0.035, boss, bone, rough=0.4)


def bow(u, prefix, top, grip, bottom, bone, color=LACQUER, string_to=None, string="#d8c8a0", width=0.02):
    """Составной лук с загнутыми концами; тетива к string_to (натянута) или прямо между концами."""
    top, grip, bottom = V(top), V(grip), V(bottom)
    mid_t, mid_b = grip.lerp(top, 0.5), grip.lerp(bottom, 0.5)
    fwd = (grip - (top + bottom) / 2) * 0.6
    pts = [top + fwd * -0.5, mid_t + fwd, grip, mid_b + fwd, bottom + fwd * -0.5]
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        u.limb(f"{prefix}{i}", a, b, width, color, bone, overlap=0.3, u=8, v=6)
    u.ellipsoid(f"{prefix}_grip_wrap", (width * 1.6, width * 1.6, 0.06), grip, GOLD, bone, u=8, v=6)
    tip = string_to if string_to is not None else None
    if tip is None:
        u.limb(f"{prefix}_string", pts[0], pts[-1], 0.005, string, bone, overlap=0.0, u=6, v=4)
    else:
        for i, end in enumerate((pts[0], pts[-1])):
            u.limb(f"{prefix}_string{i}", end, V(tip), 0.005, string, bone, overlap=0.0, u=6, v=4)


def chop_keys():
    return [
        (0, {}),
        (5, {"rot": {"upperarm.R": (-90, 0, 0), "forearm.R": (-15, 0, 0), "spine": (-6, 0, -15), "hips": (0, 0, -6)}}),
        (9, {"rot": {"upperarm.R": (-25, 0, 0), "forearm.R": (55, 0, 0), "spine": (16, 0, 12), "hips": (0, 0, 6),
                     "thigh.L": (-12, 0, 0), "shin.L": (15, 0, 0)}, "loc": {"hips": (0, 0, -0.05)}}),
        (14, {"rot": {"upperarm.R": (-5, 0, 0), "forearm.R": (15, 0, 0), "spine": (5, 0, 3)}, "loc": {"hips": (0, 0, -0.015)}}),
    ]


def thrust_keys():
    """Укол древковым оружием двумя руками: отвести назад, выпад вперёд, возврат."""
    G = aot.merge
    return [
        (0, {}),
        (5, G(aot.arms_x(12), {"rot": {"spine": (-8, 0, -6)}, "loc": {"hips": (0, 0.08, 0)}})),
        (9, G(aot.arms_x(-14), {"rot": {"spine": (18, 0, 4), "thigh.L": (-22, 0, 0), "shin.L": (18, 0, 0)},
                                "loc": {"hips": (0, -0.16, -0.05)}})),
        (14, G(aot.arms_x(-4), {"rot": {"spine": (6, 0, 0)}, "loc": {"hips": (0, -0.04, -0.01)}})),
    ]


def figure(u, prefix, base, body_color, helm_color, bone, facing=V((0, -1, 0)), height=1.0, extra=None):
    """Маленькая фигурка члена экипажа на корабле (одна кость): ноги, туловище, голова, шлем."""
    b = V(base)
    for s, x in (("L", 0.08), ("R", -0.08)):
        u.limb(f"{prefix}_leg.{s}", b + V((x, 0, 0.78)) * height, b + V((x * 1.1, 0, 0.08)) * height, 0.07 * height,
               GREY, bone)
    u.ellipsoid(f"{prefix}_torso", (0.17 * height, 0.12 * height, 0.23 * height), b + V((0, 0, 1.02)) * height,
                body_color, bone)
    u.ellipsoid(f"{prefix}_head", (0.11 * height, 0.105 * height, 0.12 * height), b + V((0, -0.01, 1.37)) * height, SKIN, bone)
    u.ellipsoid(f"{prefix}_helm", (0.118 * height, 0.113 * height, 0.08 * height), b + V((0, -0.01, 1.43)) * height,
                helm_color, bone, rough=0.45)
    u.cone(f"{prefix}_spike", b + V((0, -0.01, 1.48)) * height, b + V((0, -0.01, 1.60)) * height, 0.02, GOLD, bone, segs=6)
