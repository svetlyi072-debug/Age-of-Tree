r"""Здания Ацтеков (GDD §4): камень, саман, побелка, соломенные крыши, бирюза, красный, золото, перья.
Стены и конюшни у Ацтеков нет. Осадная мастерская есть, хотя осадных юнитов в GDD у них пока нет.

Запуск:  .\blender\run.ps1 blender\buildings\aztecs.py      (выборочно: $env:AOT_ONLY = "pyramid,house")
"""
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import math

import aot
import buildings as bd
from aot import V

SAND, SAND_DARK, ADOBE, WHITE = "#d9c29a", "#b89f74", "#e3d3b5", "#ece4d2"
RED, BLUE, TURQ, GOLD, JADE = "#a8302a", "#2f6fa8", "#2fa6a0", "#d4a63a", "#3f9a6a"
THATCH, WOOD, WOOD_DARK, CLAY, MAIZE = "#c9a35a", "#8a5a2e", "#5e3a1c", "#c08a5a", "#e0b84a"
GREEN, LEAF, WATER, SOIL, DARK, EMBER = "#4f8a4a", "#5f9a3a", "#3f8fa0", "#5a4030", "#2a1d14", "#ff8a2a"
B, R = "building", "roof"


def stepped_merlons(u, name, cx, cy, w, l, z, color, bone, step=0.55, size=0.22):
    """Декоративные ступенчатые зубцы по краю плоской крыши."""
    nx, ny = max(2, int(w / step)), max(2, int(l / step))
    for i in range(nx):
        x = cx - w / 2 + (i + 0.5) * w / nx
        for y in (cy - l / 2, cy + l / 2):
            u.rbox(f"{name}_x{i}_{'f' if y < cy else 'b'}", (size, size * 0.7, size), (x, y, z + size / 2), color, bone, roundness=0.2)
    for j in range(1, ny - 1):
        y = cy - l / 2 + (j + 0.5) * l / ny
        for x in (cx - w / 2, cx + w / 2):
            u.rbox(f"{name}_y{j}_{'r' if x < cx else 'l'}", (size * 0.7, size, size), (x, y, z + size / 2), color, bone, roundness=0.2)


def feather_banner(u, name, base, h, bone=B):
    bd.banner(u, name, base, h, GREEN, bone, pole=WOOD_DARK, width=0.35, cloth_h=0.6, finial=GOLD)
    b = V(base)
    for k, c in enumerate((RED, JADE, GOLD)):
        u.cone(f"{name}_plume{k}", b + V((0, 0, h)), b + V((0.06 * (k - 1), 0.05, h + 0.35)), 0.04, c, bone, segs=5)


def pyramid():
    b = bd.Building("pyramid", "aztecs", (8, 8), 6.4, fires=[(0.75, 0.3, 5.7), (-0.75, 0.3, 5.7), (2.3, -1.0, 2.3)],
                    roof=(0, 0.3, 4.4), rubble=(SAND, SAND_DARK, RED))
    u = b.u
    for i, (s, z) in enumerate(((7.4, 0.55), (6.0, 1.65), (4.6, 2.75), (3.2, 3.85))):
        u.rbox(f"tier{i}", (s, s, 1.1), (0, 0, z), SAND, B, roundness=0.08)
        u.rbox(f"tier_band{i}", (s + 0.04, s + 0.04, 0.12), (0, 0, z + 0.45), RED if i % 2 == 0 else BLUE, B, roundness=0.2)
    bd.stairs(u, "stair", (0, -3.75, 0.0), (0, 1, 0), 12, 1.4, 0.367, 0.175, SAND_DARK, B)
    for s in (1, -1):
        u.limb(f"balustrade{s}", V((s * 0.8, -3.75, 0.3)), V((s * 0.8, -1.6, 4.5)), 0.13, RED, B, overlap=0.05)
        c = V((s * 0.85, -3.95, 0.32))
        u.ellipsoid(f"serpent_head{s}", (0.22, 0.32, 0.22), c, JADE, B)
        u.ellipsoid(f"serpent_eye{s}", (0.05, 0.03, 0.05), c + V((s * 0.12, -0.2, 0.1)), GOLD, B, u=8, v=6)
        for k in (-1, 1):
            u.cone(f"serpent_fang{s}{k}", c + V((k * 0.08, -0.28, -0.05)), c + V((k * 0.08, -0.3, -0.18)), 0.03, WHITE, B, segs=5)
    # два святилища наверху: красное и синее
    for s, col, top in ((1, RED, GOLD), (-1, BLUE, WHITE)):
        c = V((s * 0.75, 0.3, 4.95))
        u.rbox(f"shrine{s}", (1.2, 1.4, 1.1), c, col, R, roundness=0.08)
        u.rbox(f"shrine_door{s}", (0.45, 0.05, 0.7), c + V((0, -0.71, -0.15)), DARK, R, roundness=0.2)
        u.rbox(f"shrine_roof{s}", (1.35, 1.55, 0.2), c + V((0, 0, 0.65)), top, R, roundness=0.2)
        stepped_merlons(u, f"shrine_crest{s}", c.x, c.y, 1.2, 1.4, 5.75, top, R, step=0.4, size=0.18)
    for s in (1, -1):  # жаровни на краях площадки
        p = V((s * 1.35, -1.3, 4.4))
        u.ellipsoid(f"brazier{s}", (0.22, 0.22, 0.12), p + V((0, 0, 0.18)), CLAY, R)
        u.ellipsoid(f"brazier_coals{s}", (0.18, 0.18, 0.04), p + V((0, 0, 0.28)), EMBER, R, rough=0.4)
        feather_banner(u, f"banner{s}", (s * 1.45, 1.4, 4.4), 1.6, bone=R)
    b.finish(closeup_center=(0, 0, 4.6), closeup_scale=4.2)


def house():
    b = bd.Building("house", "aztecs", (4, 4), 2.2, fires=[(0.3, 0.2, 1.85)], roof=(0, 0, 1.6), rubble=(ADOBE, THATCH, WOOD_DARK))
    u = b.u
    u.rbox("walls", (2.8, 2.8, 1.6), (0, 0, 0.8), ADOBE, B, roundness=0.08)
    u.rbox("roof", (3.1, 3.1, 0.14), (0, 0, 1.67), WOOD_DARK, R, roundness=0.2)
    for i, (sz, c) in enumerate((((3.3, 0.28, 0.16), (0, -1.5, 1.74)), ((3.3, 0.28, 0.16), (0, 1.5, 1.74)),
                                 ((0.28, 3.3, 0.16), (1.5, 0, 1.74)), ((0.28, 3.3, 0.16), (-1.5, 0, 1.74)))):
        u.rbox(f"roof_thatch_rim{i}", sz, c, THATCH, R, roundness=0.6)  # соломенная кромка по краю плоской крыши
    u.rbox("doorway", (0.6, 0.05, 1.1), (0, -1.41, 0.55), DARK, B, roundness=0.2)
    u.rbox("mat_curtain", (0.62, 0.03, 0.8), (0, -1.45, 0.75), "#c8a45a", B, roundness=0.3)
    u.rbox("paint_band", (2.84, 2.84, 0.12), (0, 0, 1.25), TURQ, B, roundness=0.2)
    for i, (x, y) in enumerate(((0.7, -1.7), (0.95, -1.55))):
        u.ellipsoid(f"jar{i}", (0.18, 0.18, 0.24), (x, y, 0.22), CLAY, B)
    u.limb("rack_post0", V((-1.6, -0.6, 0)), V((-1.6, -0.6, 1.2)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_post1", V((-1.6, 0.6, 0)), V((-1.6, 0.6, 1.2)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_bar", V((-1.6, -0.6, 1.15)), V((-1.6, 0.6, 1.15)), 0.035, WOOD_DARK, B, overlap=0.05)
    for k in range(5):
        u.ellipsoid(f"maize{k}", (0.05, 0.05, 0.13), (-1.6, -0.45 + 0.22 * k, 0.98), MAIZE, B, u=8, v=6)
    b.finish()


def materials_storehouse():
    b = bd.Building("materials_storehouse", "aztecs", (4, 4), 3.0, fires=[(0.4, 0.0, 2.5)], roof=(0, 0, 2.0),
                    rubble=(SAND, THATCH, WOOD_DARK))
    u = b.u
    u.rbox("platform", (3.4, 3.0, 0.2), (0, 0, 0.1), SAND_DARK, B, roundness=0.2)
    bd.posts(u, "post", [(s * 1.5, t * 1.3) for s in (1, -1) for t in (1, -1)], 0.2, 2.0, 0.09, WOOD_DARK, B)
    bd.hip(u, "roof", (0, 0, 2.0), 3.2, 2.8, 1.0, THATCH, R, oh=0.3)
    for i, (x, y, z) in enumerate(((-1.0, -0.6, 0.38), (-0.55, -0.6, 0.38), (-0.8, -0.6, 0.72), (-1.0, 0.2, 0.38),
                                   (-0.55, 0.2, 0.38))):
        u.rbox(f"block{i}", (0.42, 0.36, 0.34), (x, y, z), SAND, B, roundness=0.15)
    bd.log_pile(u, "timber", (0.75, 0.2, 0.2), 1.8, rows=2, along="y", bone=B, r=0.1)
    for k in range(3):
        bd.sack(u, f"lime{k}", (0.6 + 0.4 * k, -1.0, 0.2), color=WHITE)
    b.finish()


def granary():
    b = bd.Building("granary", "aztecs", (4, 4), 3.4, fires=[(0.4, 0.2, 2.6)], roof=(0, 0, 2.0), rubble=(CLAY, THATCH, WOOD_DARK))
    u = b.u
    u.disc("base", (0, 0, 0.1), (0, 0, 1), 1.15, 0.2, SAND_DARK, B, sides=24)
    u.limb("body", V((0, 0, 0.2)), V((0, 0, 2.1)), 1.0, CLAY, B, overlap=0.15, u=20, v=10)
    u.ellipsoid("band", (1.07, 1.07, 0.1), (0, 0, 1.25), BLUE, B, u=24, v=6)
    u.cone("roof", (0, 0, 1.95), (0, 0, 3.4), 1.3, THATCH, R, segs=18)
    u.rbox("hatch", (0.4, 0.05, 0.45), (0, -0.98, 1.7), WOOD_DARK, B, roundness=0.2)
    for s in (1, -1):
        u.limb(f"ladder{s}", V((s * 0.2, -1.4, 0.0)), V((s * 0.2, -1.05, 1.6)), 0.035, WOOD_DARK, B, overlap=0.05)
    for k in range(4):
        z = 0.35 + k * 0.33
        u.limb(f"ladder_rung{k}", V((-0.2, -1.4 + 0.08 * k + 0.02, z)), V((0.2, -1.4 + 0.08 * k + 0.02, z)), 0.025, WOOD_DARK, B,
               overlap=0.05, u=6, v=4)
    for k in range(9):  # початки кукурузы у основания
        a = math.radians(200 + k * 14)
        u.ellipsoid(f"maize{k}", (0.06, 0.06, 0.15), (1.25 * math.cos(a), 1.25 * math.sin(a), 0.1), MAIZE, B,
                    rot=(80, 0, k * 20), u=8, v=6)
    b.finish()


def young_house():
    b = bd.Building("young_house", "aztecs", (6, 6), 2.6, fires=[(-1.2, 0.6, 2.0), (1.3, 0.6, 2.0)], roof=(0, 0.6, 1.8),
                    rubble=(ADOBE, RED, WOOD_DARK))
    u = b.u
    u.rbox("platform", (5.4, 3.0, 0.25), (0, 0.6, 0.125), SAND_DARK, B, roundness=0.2)
    u.rbox("walls", (5.0, 2.6, 1.6), (0, 0.6, 1.05), ADOBE, B, roundness=0.06)
    for k, (col, z) in enumerate(((RED, 1.0), (BLUE, 1.25), (RED, 1.5))):
        u.rbox(f"mural{k}", (5.04, 2.64, 0.1), (0, 0.6, z), col, B, roundness=0.2)
    u.rbox("roof", (5.2, 2.8, 0.12), (0, 0.6, 1.9), WHITE, R, roundness=0.2)
    stepped_merlons(u, "crest", 0, 0.6, 5.2, 2.8, 1.96, RED, R)
    u.rbox("doorway", (0.8, 0.05, 1.2), (0, -0.71, 0.85), DARK, B, roundness=0.2)
    u.disc("emblem", (0, -0.72, 1.62), (0, -1, 0), 0.28, 0.04, GOLD, B, sides=18)
    u.disc("emblem_eagle", (0, -0.75, 1.62), (0, -1, 0), 0.16, 0.02, RED, B, sides=12)
    u.rbox("yard", (5.0, 1.8, 0.04), (0, -1.75, 0.02), SAND, B, roundness=0.2)
    u.limb("rack_a", V((1.8, -1.4, 0)), V((1.8, -1.4, 1.1)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_b", V((2.5, -1.4, 0)), V((2.5, -1.4, 1.1)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_bar", V((1.8, -1.4, 1.0)), V((2.5, -1.4, 1.0)), 0.04, WOOD_DARK, B, overlap=0.05)
    for k in range(3):
        x = 1.9 + 0.25 * k
        u.rbox(f"club{k}", (0.09, 0.03, 0.75), (x, -1.32, 0.55), WOOD, B, rot=(-8, 0, 0), roundness=0.3)
    for k, x in enumerate((-2.2, -1.6)):
        u.disc(f"practice_shield{k}", (x, -1.3, 0.55), (0, -1, 0.3), 0.3, 0.04, (TURQ, RED)[k], B, sides=16)
    feather_banner(u, "banner_l", (2.5, -2.5, 0), 2.2)
    feather_banner(u, "banner_r", (-2.5, -2.5, 0), 2.2)
    b.finish()


def siege_workshop():
    b = bd.Building("siege_workshop", "aztecs", (6, 6), 3.6, fires=[(0.5, 0.0, 2.9)], roof=(0, 0, 2.3), rubble=(SAND, THATCH, WOOD_DARK))
    u = b.u
    u.rbox("platform", (4.6, 3.6, 0.35), (0, 0, 0.175), SAND_DARK, B, roundness=0.2)
    bd.posts(u, "post", [(s * 2.1, t * 1.6) for s in (1, -1) for t in (1, 0, -1)], 0.35, 2.3, 0.1, WOOD_DARK, B)
    bd.hip(u, "roof", (0, 0, 2.3), 4.4, 3.4, 1.2, THATCH, R, oh=0.3)
    bd.log_pile(u, "beams", (1.2, 0.3, 0.35), 2.4, rows=2, along="y", bone=B, r=0.11)
    for k in range(3):
        u.ellipsoid(f"rope_coil{k}", (0.22, 0.22, 0.06), (-1.4, -1.0, 0.41 + 0.1 * k), "#c8b48a", B, u=14, v=6)
    for s in (1, -1):
        u.limb(f"frame_leg{s}", V((-0.4 + s * 0.6, 0.6, 0.35)), V((-0.4, 0.6, 2.0)), 0.07, WOOD, B, overlap=0.1)
    u.limb("frame_beam", V((-0.4, 0.6, 1.9)), V((-0.4, -0.6, 1.2)), 0.06, WOOD, B, overlap=0.1)
    b.finish()


def tower():
    b = bd.Building("tower", "aztecs", (4, 4), 5.2, fires=[(0.3, 0.2, 4.5), (0.6, -0.6, 2.6)], roof=(0, 0, 4.2),
                    rubble=(SAND, SAND_DARK, RED))
    u = b.u
    for i, (s, z) in enumerate(((2.6, 0.7), (2.1, 2.1), (1.7, 3.5))):
        u.rbox(f"tier{i}", (s, s, 1.4), (0, 0, z), SAND, B, roundness=0.08)
        u.rbox(f"tier_band{i}", (s + 0.04, s + 0.04, 0.16), (0, 0, z + 0.4), (RED, WHITE, RED)[i], B, roundness=0.2)
    c = V((0, -1.06, 1.5))
    u.ellipsoid("serpent", (0.25, 0.2, 0.22), c, JADE, B)
    for s in (1, -1):
        u.ellipsoid(f"serpent_eye{s}", (0.05, 0.03, 0.05), c + V((s * 0.12, -0.15, 0.1)), GOLD, B, u=8, v=6)
    stepped_merlons(u, "parapet", 0, 0, 1.7, 1.7, 4.2, RED, R, step=0.4, size=0.2)
    u.ellipsoid("brazier", (0.25, 0.25, 0.13), (0, 0, 4.35), CLAY, R)
    u.ellipsoid("brazier_coals", (0.2, 0.2, 0.04), (0, 0, 4.46), EMBER, R, rough=0.4)
    for s in (1, -1):
        feather_banner(u, f"banner{s}", (s * 0.7, 0.7, 4.2), 1.2, bone=R)
    b.finish(closeup_center=(0, 0, 3.4), closeup_scale=3.4)


def port():
    b = bd.Building("port", "aztecs", (6, 6), 2.6, fires=[(1.4, 2.0, 1.9), (-0.2, 0.0, 0.7)], water=True,
                    rubble=(WOOD, THATCH, WOOD_DARK))
    u = b.u
    for i in range(9):  # настил из связанных брёвен
        x = -0.6 + i * 0.22
        u.limb(f"log{i}", V((x, -2.6, 0.38)), V((x, 2.6, 0.38)), 0.11, WOOD, B, overlap=0.0, u=10, v=6)
    for k, y in enumerate((-2.2, -0.8, 0.6, 2.0)):
        u.limb(f"lashing{k}", V((-0.75, y, 0.48)), V((1.3, y, 0.48)), 0.03, "#c8b48a", B, overlap=0.05, u=6, v=4)
        for s in (-0.6, 1.2):
            u.limb(f"pile{k}{s}", V((s, y, -0.8)), V((s, y, 0.38)), 0.08, WOOD_DARK, B, overlap=0.05)
    for i, (x, y) in enumerate(((1.4, 2.0), (-0.1, 2.3))):  # тростниковые хижины
        u.limb(f"hut{i}", V((x, y, 0.45)), V((x, y, 1.35)), 0.6, "#b8a46a", B, overlap=0.0, u=16, v=8)
        u.cone(f"hut_roof{i}", (x, y, 1.25), (x, y, 2.15), 0.75, THATCH, B, segs=14)
        u.rbox(f"hut_door{i}", (0.35, 0.05, 0.55), (x, y - 0.6, 0.75), DARK, B, roundness=0.3)
    for i, xo in enumerate((-1.6, 2.2)):
        u.hull(f"canoe{i}", 2.4, 0.55, 0.12, -0.15, WOOD, B, inner_color="#9a6a3c", sheer=0.08, keel_rise=0.3,
               strake_color=BLUE, strakes=(0.12,), offset=(xo, -0.8 + i * 0.6, 0.0))
    for s in (1, -1):
        u.limb(f"net_pole{s}", V((0.3 + s * 0.5, -2.4, 0.45)), V((0.3 + s * 0.5, -2.4, 1.8)), 0.04, WOOD_DARK, B, overlap=0.05)
    u.rbox("net", (1.0, 0.03, 0.9), (0.3, -2.4, 1.25), "#b9ab88", B, roundness=0.2)
    b.finish()


def farm():
    b = bd.Building("farm", "aztecs", (6, 6), 2.6, fires=[(-0.8, -0.6, 0.9), (0.9, 0.7, 0.9)], rubble=(SOIL, MAIZE, WOOD_DARK))
    u = b.u
    u.rbox("canal", (5.8, 5.8, 0.04), (0, 0, 0.02), WATER, B, roundness=0.1, rough=0.25)
    u.rbox("island", (4.4, 4.4, 0.3), (0, 0, 0.17), SOIL, B, roundness=0.2)
    for r_ in range(4):
        y = -1.5 + r_ * 1.0
        for k in range(5):
            x = -1.6 + k * 0.8
            u.limb(f"maize{r_}_{k}", V((x, y, 0.3)), V((x, y, 1.25)), 0.035, GREEN, B, overlap=0.05, u=6, v=4)
            for s in (1, -1):
                u.ellipsoid(f"leaf{r_}_{k}{s}", (0.18, 0.04, 0.04), (x + s * 0.13, y, 0.85), LEAF, B, rot=(0, s * 30, 0), u=8, v=4)
            u.ellipsoid(f"cob{r_}_{k}", (0.05, 0.05, 0.12), (x + 0.06, y, 1.0), MAIZE, B, u=8, v=6)
    for s in (1, -1):
        for t in (1, -1):
            p = V((s * 2.1, t * 2.1, 0.3))
            u.limb(f"willow{s}{t}", p, p + V((0, 0, 1.6)), 0.09, WOOD_DARK, B, overlap=0.1)
            u.ellipsoid(f"willow_crown{s}{t}", (0.55, 0.55, 0.7), p + V((0, 0, 1.9)), GREEN, B)
    b.finish(closeup_center=(0, 0, 0.8), closeup_scale=4.0)


BUILDINGS = {f.__name__: f for f in (pyramid, house, materials_storehouse, granary, young_house, siege_workshop, tower, port, farm)}
only = [s.strip() for s in os.environ.get("AOT_ONLY", "").split(",") if s.strip()]
for name, fn in BUILDINGS.items():
    if only and name not in only:
        continue
    fn()
    print("built:", name)
