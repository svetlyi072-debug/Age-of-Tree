r"""Общее для юнитов Ацтеков: палитра, позы, тело, макуауитль, щит чимал, перья, пятна и чешуя костюмов.

Стиль тот же мягкий low-poly, что у Скандинавов, но палитра тёплая и яркая:
смуглая кожа, чёрные волосы, хлопок, бирюза, нефрит, терракота, золото, обсидиан.
"""
import math
import random

import aot
from aot import V

SKIN, SKIN_DARK, HAIR = "#c98b62", "#a96e4c", "#1a1412"
COTTON, COTTON_SHADE, QUILT = "#e9dfc6", "#d8c9a3", "#bfae86"
TURQ, JADE, TERRA, GOLD = "#2fa6a0", "#3f9a6a", "#c4623a", "#d4a63a"
RED, BLUE, GREEN, WHITE = "#a8302a", "#2f5fa8", "#4f8a4a", "#efe8d8"
OBSIDIAN, WOOD, WOOD_DARK, LEATHER = "#1b1820", "#8a5a2e", "#5e3a1c", "#6b4a2a"
FEATHERS = ("#2e8a5a", "#c0392b", "#e0b030", "#2fa6a0")
DARK, FANG, YELLOW = "#1d1410", "#efeadf", "#e8c040"

LR = ("L", "R")


def warrior_points():
    """Боевая стойка: левая рука со щитом впереди, правая с оружием поднята, левая нога впереди."""
    return dict(
        SH={"L": V((0.27, 0.0, 1.37)), "R": V((-0.27, 0.0, 1.37))},
        EL={"L": V((0.37, -0.08, 1.12)), "R": V((-0.38, -0.06, 1.14))},
        HA={"L": V((0.24, -0.26, 1.16)), "R": V((-0.34, -0.24, 1.28))},
        HIP={"L": V((0.11, 0.0, 0.84)), "R": V((-0.11, 0.0, 0.84))},
        KN={"L": V((0.15, -0.10, 0.48)), "R": V((-0.15, 0.06, 0.47))},
        AN={"L": V((0.16, -0.12, 0.12)), "R": V((-0.16, 0.10, 0.12))},
    )


def neutral_points():
    """Спокойная стойка: руки вдоль тела, правая чуть вперёд (держит инструмент)."""
    return dict(
        SH={"L": V((0.24, 0.0, 1.36)), "R": V((-0.24, 0.0, 1.36))},
        EL={"L": V((0.29, 0.02, 1.10)), "R": V((-0.29, 0.0, 1.10))},
        HA={"L": V((0.28, -0.04, 0.88)), "R": V((-0.28, -0.14, 0.92))},
        HIP={"L": V((0.10, 0.0, 0.84)), "R": V((-0.10, 0.0, 0.84))},
        KN={"L": V((0.11, -0.02, 0.47)), "R": V((-0.11, -0.02, 0.47))},
        AN={"L": V((0.11, 0.0, 0.12)), "R": V((-0.11, 0.0, 0.12))},
    )


def rig(u, P, extra=None, **kw):
    bones = aot.humanoid_bones(P["SH"], P["EL"], P["HA"], P["HIP"], P["KN"], P["AN"], **kw)
    bones.update(extra or {})
    u.rig(bones)


def body(u, P, *, torso=COTTON_SHADE, torso_r=(0.23, 0.165, 0.26), pelvis=COTTON, belt=TERRA,
         upper_arm=SKIN, lower_arm=SKIN, thigh=SKIN, shin=SKIN, loincloth=COTTON, sandals=True,
         head=True, hair=True, quilting=None, arm_colors=None, dz=0.0, dy=0.0):
    """Тело ацтека. arm_colors={"L": (верх, низ), "R": (...)} — раскрашенные руки (Кучикве).
    dz, dy — сдвиг туловища и головы (руки и ноги берутся из точек P как есть)."""
    up = V((0, dy, dz))
    u.ellipsoid("pelvis", (0.17, 0.13, 0.11), V((0, 0, 0.86)) + up, pelvis, "hips")
    u.ellipsoid("torso", torso_r, V((0, 0, 1.17)) + up, torso, "spine")
    if quilting:  # стёганый хлопковый доспех: горизонтальные швы
        for i, z in enumerate((1.02, 1.14, 1.26)):
            k = math.sqrt(max(0.0, 1 - ((z - 1.17) / torso_r[2]) ** 2))
            u.ellipsoid(f"quilt{i}", (torso_r[0] * k + 0.004, torso_r[1] * k + 0.004, 0.012), V((0, 0, z)) + up,
                        quilting, "spine", u=20, v=6)
    u.ellipsoid("waist", (0.18, 0.135, 0.03), V((0, 0, 0.92)) + up, belt, "hips", u=18)
    if loincloth:
        u.rbox("loin_front", (0.13, 0.025, 0.24), V((0, -0.145, 0.76)) + up, loincloth, "hips", rot=(6, 0, 0), roundness=0.5)
        u.rbox("loin_back", (0.13, 0.025, 0.20), V((0, 0.14, 0.78)) + up, loincloth, "hips", rot=(-6, 0, 0), roundness=0.5)
    if head:
        u.ellipsoid("head", (0.15, 0.145, 0.165), V((0, -0.02, 1.58)) + up, SKIN, "head")
        u.ellipsoid("nose", (0.032, 0.036, 0.042), V((0, -0.165, 1.565)) + up, SKIN_DARK, "head", u=10, v=8)
        for s, x in (("L", 0.055), ("R", -0.055)):
            u.ellipsoid(f"eye.{s}", (0.02, 0.011, 0.018), V((x, -0.15, 1.60)) + up, DARK, "head", u=8, v=6)
            u.rbox(f"brow.{s}", (0.06, 0.018, 0.016), V((x, -0.155, 1.64)) + up, HAIR, "head",
                   rot=(0, -12 if x > 0 else 12, 0), roundness=0.6)
            u.ellipsoid(f"ear.{s}", (0.022, 0.035, 0.045), V((x * 2.7, 0.0, 1.57)) + up, SKIN, "head", u=10, v=8)
    if hair:
        u.ellipsoid("hair_cap", (0.158, 0.153, 0.11), V((0, 0.005, 1.655)) + up, HAIR, "head")
        u.ellipsoid("hair_back", (0.145, 0.07, 0.13), V((0, 0.09, 1.56)) + up, HAIR, "head")
    for s in LR:
        ua, la = (arm_colors or {}).get(s, (upper_arm, lower_arm))
        u.ellipsoid(f"deltoid.{s}", (0.08, 0.08, 0.08), P["SH"][s], ua, f"upperarm.{s}")
        u.limb(f"upperarm.{s}", P["SH"][s], P["EL"][s], 0.065, ua, f"upperarm.{s}", overlap=0.4)
        u.ellipsoid(f"elbow.{s}", (0.058, 0.058, 0.058), P["EL"][s], la, f"forearm.{s}")  # суставы без «перетяжек»
        u.limb(f"forearm.{s}", P["EL"][s], P["HA"][s], 0.055, la, f"forearm.{s}", overlap=0.4)
        u.ellipsoid(f"fist.{s}", (0.052, 0.052, 0.052), P["HA"][s], SKIN, f"hand.{s}")
        u.limb(f"thigh.{s}", P["HIP"][s], P["KN"][s], 0.08, thigh, f"thigh.{s}", overlap=0.4)
        u.ellipsoid(f"knee.{s}", (0.068, 0.068, 0.068), P["KN"][s], shin, f"shin.{s}")
        u.limb(f"shin.{s}", P["KN"][s], P["AN"][s], 0.065, shin, f"shin.{s}", overlap=0.4)
        u.ellipsoid(f"ankle.{s}", (0.05, 0.055, 0.05), P["AN"][s] + V((0, 0, -0.03)), SKIN, f"foot.{s}")
        u.ellipsoid(f"foot.{s}", (0.055, 0.12, 0.04), P["AN"][s] + V((0, -0.07, -0.075)), SKIN, f"foot.{s}")
        if sandals:
            u.rbox(f"sole.{s}", (0.11, 0.25, 0.02), P["AN"][s] + V((0, -0.06, -0.11)), LEATHER, f"foot.{s}", roundness=0.6)
            u.ellipsoid(f"sandal_strap.{s}", (0.07, 0.07, 0.02), P["AN"][s] + V((0, 0, -0.03)), LEATHER, f"shin.{s}", u=12, v=6)


def headband(u, color, feathers=(WHITE,), dz=0.0, tall=0.26, dy=0.0):
    """Повязка на голове и перья, торчащие сзади вверх."""
    u.ellipsoid("headband", (0.157, 0.152, 0.024), V((0, -0.01 + dy, 1.62 + dz)), color, "head", u=20, v=6)
    n = len(feathers)
    for i, c in enumerate(feathers):
        x = (i - (n - 1) / 2) * 0.05
        u.cone(f"head_feather{i}", V((x, 0.12 + dy, 1.66 + dz)),
               V((x * 1.8, 0.20 + dy, 1.66 + dz + tall - 0.03 * abs(i - (n - 1) / 2))), 0.025, c, "head", segs=5)


def macuahuitl(u, prefix, frame, bone, length=0.72, width=0.11, handle=0.16, teeth=6):
    """Деревянная плоская дубина с обсидиановыми лезвиями по обеим кромкам.
    Локальная Z вдоль оружия (0 — у кулака), плоскость клинка — локальная XZ."""
    w = width / 2
    u.prism(f"{prefix}_grip", 0.022, -handle, 0.02, 8, WOOD_DARK, bone, frame)
    u.slab(f"{prefix}_body", [(-w * 0.8, 0.0), (w * 0.8, 0.0), (w, length * 0.85), (w * 0.7, length), (-w * 0.7, length),
                              (-w, length * 0.85)], 0.03, WOOD, bone, frame, rough=0.7)
    step = length * 0.8 / teeth
    for k in range(teeth):
        z = length * 0.12 + k * step
        for side in (-1, 1):
            u.slab(f"{prefix}_tooth{k}_{'r' if side > 0 else 'l'}",
                   [(side * w * 0.9, z), (side * (w + 0.035), z + step * 0.35), (side * w * 0.9, z + step * 0.8)],
                   0.012, OBSIDIAN, bone, frame, rough=0.15)


def chimalli(u, prefix, center, normal, radius, field, pattern, bone, fringe=(RED, JADE), ring=GOLD):
    """Круглый щит: поле, роспись, золотой обод-кольцо, бахрома из перьев по нижнему краю."""
    n = V(normal).normalized()
    c = V(center)
    u.disc(f"{prefix}", c, n, radius, 0.034, field, bone, sides=24)
    u.disc(f"{prefix}_pattern", c + n * 0.019, n, radius * 0.62, 0.006, pattern, bone, sides=24)
    u.disc(f"{prefix}_eye", c + n * 0.024, n, radius * 0.25, 0.006, ring, bone, sides=16)
    t1 = n.cross(V((0, 0, 1))).normalized()
    t2 = n.cross(t1)  # «вниз» в плоскости щита
    if t2.z > 0:
        t2 = -t2
    for k in range(9):
        a = math.radians(-70 + 140 * k / 8)
        d = (t2 * math.cos(a) + t1 * math.sin(a)).normalized()
        base = c + d * radius * 0.92
        # перо: вытянутый уплощённый эллипсоид, свисающий от обода
        u.limb(f"{prefix}_fringe{k}", base, base + d * 0.15 + V((0, 0, -0.04)), 0.032, fringe[k % len(fringe)], bone,
               overlap=0.15, u=8, v=6)


def spots(u, prefix, center, radii, n, colors, bone, size=(0.024, 0.024, 0.02), seed=1, zmin=-1.0, zmax=1.0):
    """Пятна или «чешуйки» на поверхности эллипсоида (розетки ягуара, перья орла)."""
    rnd = random.Random(seed)
    c, r = V(center), V(radii)
    for i in range(n):
        while True:
            d = V((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1)))
            if 0.2 < d.length <= 1 and zmin <= d.normalized().z <= zmax:
                break
        d.normalize()
        p = c + V((d.x * r.x, d.y * r.y, d.z * r.z))
        u.ellipsoid(f"{prefix}{i}", size, p, colors[i % len(colors)], bone, u=8, v=6)


def limb_spots(u, prefix, a, b, r, n, colors, bone, size=(0.02, 0.02, 0.018), seed=1):
    """Пятна по поверхности руки или ноги."""
    rnd = random.Random(seed)
    a, b = V(a), V(b)
    d = (b - a).normalized()
    t1 = d.orthogonal().normalized()
    t2 = d.cross(t1)
    for i in range(n):
        t, ang = rnd.uniform(0.1, 0.9), rnd.uniform(0, 2 * math.pi)
        p = a.lerp(b, t) + (t1 * math.cos(ang) + t2 * math.sin(ang)) * r
        u.ellipsoid(f"{prefix}{i}", size, p, colors[i % len(colors)], bone, u=8, v=6)


def chop_keys():
    """Одноручный рубящий удар сверху правой рукой, щит в левой остаётся выставленным."""
    return [
        (0, {}),
        (5, {"rot": {"upperarm.R": (-90, 0, 0), "forearm.R": (-15, 0, 0), "spine": (-6, 0, -15), "hips": (0, 0, -6),
                     "head": (0, 0, 8)}}),
        (9, {"rot": {"upperarm.R": (-25, 0, 0), "forearm.R": (55, 0, 0), "spine": (16, 0, 12), "hips": (0, 0, 6),
                     "head": (-10, 0, -6), "thigh.L": (-12, 0, 0), "shin.L": (15, 0, 0)}, "loc": {"hips": (0, 0, -0.05)}}),
        (14, {"rot": {"upperarm.R": (-5, 0, 0), "forearm.R": (15, 0, 0), "spine": (5, 0, 3)}, "loc": {"hips": (0, 0, -0.015)}}),
    ]
