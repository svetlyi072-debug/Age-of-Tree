r"""Здания Китайцев (GDD §4): красные колонны, черепичные крыши с загнутыми углами (серые, зелёные,
золотые), белая штукатурка, мрамор, кирпич, фонари, знамёна.

Запуск:  .\blender\run.ps1 blender\buildings\chinese.py      (выборочно: $env:AOT_ONLY = "palace,house")
"""
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import math

import aot
import buildings as bd
from aot import V

RED, RED_DARK, GOLD, JADE, LACQUER = "#b0302a", "#7e1f1b", "#d9a83a", "#3f9a6a", "#24211f"
ROOF_GREY, ROOF_GREEN, ROOF_GOLD = "#5a5f63", "#3f6a5a", "#d9a83a"
WHITE, MARBLE, BRICK, BRICK_DARK = "#efe8d8", "#e8e4da", "#9a9690", "#7a7670"
WOOD, WOOD_DARK, BAMBOO, STRAW, BRONZE = "#8a5a2e", "#4e3016", "#b8a35a", "#d7b56a", "#8a6a3a"
WATER, PADDY, SOIL, DARK, IRON = "#3f8fa0", "#7fa88a", "#6a5038", "#2a1d14", "#6a7076"
B, R = "building", "roof"


def tile_roof(u, name, center, w, l, h, color, bone, oh=0.4, ridge=RED_DARK):
    """Вальмовая черепичная крыша с загнутыми углами и коньком."""
    c = V(center)
    bd.hip(u, name, c, w, l, h, color, bone, oh=oh)
    bd.upturned(u, f"{name}_corner", c, w, l, color, bone, oh=oh)
    ln = abs(l - w) if abs(l - w) > 0.05 else 0.3
    along_y = l >= w
    size = (0.14, ln + 0.3, 0.12) if along_y else (ln + 0.3, 0.14, 0.12)
    u.rbox(f"{name}_ridge", size, c + V((0, 0, h + 0.04)), ridge, bone, roundness=0.5)
    for s in (1, -1):  # фигурки на концах конька
        p = c + (V((0, s * (ln / 2 + 0.15), h + 0.12)) if along_y else V((s * (ln / 2 + 0.15), 0, h + 0.12)))
        u.cone(f"{name}_beast{s}", p, p + V((0, 0, 0.25)), 0.07, GOLD, bone, segs=6)


def lantern(u, name, p, bone=B):
    p = V(p)
    u.limb(f"{name}_cord", p, p - V((0, 0, 0.18)), 0.01, LACQUER, bone, overlap=0.0, u=6, v=4)
    u.ellipsoid(name, (0.13, 0.13, 0.16), p - V((0, 0, 0.32)), RED, bone)
    for k, dz in enumerate((-0.17, -0.47)):
        u.ellipsoid(f"{name}_cap{k}", (0.08, 0.08, 0.03), p + V((0, 0, dz)), GOLD, bone, u=10, v=4)


def columns(u, name, xs, y, z0, z1, bone=B, r=0.11):
    for i, x in enumerate(xs):
        u.limb(f"{name}{i}", V((x, y, z0)), V((x, y, z1)), r, RED, bone, overlap=0.05, u=10, v=6)
        u.disc(f"{name}{i}_base", (x, y, z0 + 0.05), (0, 0, 1), r * 1.6, 0.1, MARBLE, bone, sides=12)


def palace():
    b = bd.Building("palace", "chinese", (8, 8), 6.3, fires=[(1.2, -0.5, 4.3), (-1.0, 0.5, 4.6), (0.0, 0.0, 5.0)],
                    roof=(0, 0.2, 3.2), rubble=(MARBLE, RED, ROOF_GOLD))
    u = b.u
    u.rbox("terrace0", (7.6, 7.6, 0.6), (0, 0, 0.3), MARBLE, B, roundness=0.1)
    u.rbox("terrace1", (6.4, 6.0, 0.6), (0, 0.3, 0.9), MARBLE, B, roundness=0.1)
    for i in range(12):  # балюстрада
        x = -3.0 + i * (6.0 / 11)
        u.rbox(f"baluster{i}", (0.1, 0.1, 0.35), (x, -2.65, 1.37), WHITE, B, roundness=0.4)
    u.rbox("rail", (6.1, 0.1, 0.06), (0, -2.65, 1.56), WHITE, B, roundness=0.4)
    bd.stairs(u, "stair", (0, -3.85, 0.0), (0, 1, 0), 6, 1.8, 0.2, 0.2, MARBLE, B)
    u.rbox("stair_ramp", (0.6, 1.2, 0.08), (0, -3.25, 0.65), GOLD, B, rot=(-45, 0, 0), roundness=0.3)
    u.rbox("hall", (4.8, 2.6, 2.0), (0, 0.4, 2.2), RED_DARK, B, roundness=0.05)
    columns(u, "column", (-2.2, -1.3, -0.45, 0.45, 1.3, 2.2), -1.15, 1.2, 3.2)
    u.rbox("doors", (1.4, 0.05, 1.5), (0, -0.92, 1.95), GOLD, B, roundness=0.2)
    for k in range(3):
        u.rbox(f"door_stud{k}", (1.3, 0.03, 0.04), (0, -0.96, 1.5 + 0.4 * k), RED, B, roundness=0.4)
    tile_roof(u, "roof_low", (0, 0.2, 3.2), 5.6, 3.6, 0.7, ROOF_GOLD, R)
    u.rbox("roof_drum", (4.0, 2.2, 0.5), (0, 0.2, 4.0), RED_DARK, R, roundness=0.1)
    tile_roof(u, "roof_high", (0, 0.2, 4.2), 4.2, 2.4, 1.3, ROOF_GOLD, R)
    for i, x in enumerate((-1.8, -0.6, 0.6, 1.8)):
        lantern(u, f"lantern{i}", (x, -1.45, 3.15), bone=R)
    for s in (1, -1):  # каменные львы у лестницы
        c = V((s * 1.4, -3.9, 0.0))
        u.rbox(f"lion_plinth{s}", (0.6, 0.6, 0.35), c + V((0, 0, 0.175)), MARBLE, B, roundness=0.3)
        u.ellipsoid(f"lion_body{s}", (0.2, 0.3, 0.25), c + V((0, 0.05, 0.55)), BRICK, B)
        u.ellipsoid(f"lion_head{s}", (0.2, 0.18, 0.2), c + V((0, -0.15, 0.85)), BRICK, B)
        u.ellipsoid(f"lion_mane{s}", (0.24, 0.12, 0.24), c + V((0, -0.08, 0.82)), BRICK_DARK, B)
        bd.banner(u, f"banner{s}", (s * 3.4, -3.4, 0.0), 2.8, ROOF_GOLD, B, pole=LACQUER, width=0.4, cloth_h=0.9, finial=GOLD)
    b.finish(closeup_center=(0, -0.6, 3.2), closeup_scale=4.0)


def house():
    b = bd.Building("house", "chinese", (4, 4), 3.0, fires=[(0.4, 0.2, 2.2)], roof=(0, 0, 1.55), rubble=(WHITE, ROOF_GREY, WOOD_DARK))
    u = b.u
    u.rbox("plinth", (2.9, 2.7, 0.15), (0, 0, 0.075), BRICK, B, roundness=0.2)
    u.rbox("walls", (2.6, 2.4, 1.4), (0, 0, 0.85), WHITE, B, roundness=0.05)
    for s in (1, -1):
        for t in (1, -1):
            u.rbox(f"frame{s}{t}", (0.1, 0.1, 1.4), (s * 1.3, t * 1.2, 0.85), WOOD_DARK, B, roundness=0.3)
    u.rbox("frame_band", (2.64, 2.44, 0.08), (0, 0, 1.2), WOOD_DARK, B, roundness=0.3)
    u.rbox("door", (0.7, 0.05, 1.05), (0, -1.22, 0.68), RED, B, roundness=0.2)
    u.rbox("window", (0.45, 0.05, 0.4), (0.85, -1.22, 1.0), WOOD_DARK, B, roundness=0.3)
    tile_roof(u, "roof", (0, 0, 1.55), 2.6, 2.4, 1.0, ROOF_GREY, R, oh=0.35, ridge=LACQUER)
    lantern(u, "lantern", (-0.6, -1.45, 1.55), bone=R)
    u.ellipsoid("pot", (0.2, 0.2, 0.18), (-1.0, -1.55, 0.18), "#a8603a", B)
    u.ellipsoid("pot_tree", (0.28, 0.28, 0.32), (-1.0, -1.55, 0.65), JADE, B)
    b.finish()


def storehouse():
    b = bd.Building("storehouse", "chinese", (4, 4), 3.0, fires=[(0.4, 0.3, 2.3)], roof=(0, 0.3, 1.6),
                    rubble=(WOOD, ROOF_GREY, WOOD_DARK))
    u = b.u
    u.rbox("floor", (3.0, 2.6, 0.12), (0, 0.3, 0.06), BRICK, B, roundness=0.2)
    u.rbox("back_wall", (3.0, 0.14, 1.5), (0, 1.55, 0.85), WOOD, B, roundness=0.1)
    for s in (1, -1):
        u.rbox(f"side_wall{s}", (0.14, 2.6, 1.5), (s * 1.5, 0.3, 0.85), WOOD, B, roundness=0.1)
        u.limb(f"front_post{s}", V((s * 1.5, -0.95, 0.1)), V((s * 1.5, -0.95, 1.6)), 0.09, RED, B, overlap=0.05)
    tile_roof(u, "roof", (0, 0.3, 1.6), 3.0, 2.6, 0.9, ROOF_GREY, R, oh=0.3, ridge=LACQUER)
    for i, (x, y, z) in enumerate(((-0.8, 0.8, 0.12), (-0.35, 0.8, 0.12), (-0.6, 0.8, 0.57), (0.9, 0.9, 0.12))):
        bd.crate(u, f"crate{i}", (x, y, z), s=0.45)
    bd.log_pile(u, "logs", (0.6, 0.0, 0.12), 1.4, rows=2, along="y", bone=B, r=0.1)
    for k in range(2):
        bd.sack(u, f"ore_sack{k}", (-0.9 + 0.4 * k, -0.4, 0.12), color="#8a7a68")
    for i in range(3):  # бамбуковые леса сбоку
        u.limb(f"scaffold_v{i}", V((1.75, -0.6 + i * 0.8, 0)), V((1.75, -0.6 + i * 0.8, 2.0)), 0.03, BAMBOO, B, overlap=0.05, u=6, v=4)
    for k in range(3):
        u.limb(f"scaffold_h{k}", V((1.75, -0.7, 0.6 + k * 0.6)), V((1.75, 1.1, 0.6 + k * 0.6)), 0.025, BAMBOO, B, overlap=0.05, u=6, v=4)
    u.limb("sign_pole", V((-1.8, -1.4, 0)), V((-1.8, -1.4, 2.2)), 0.04, LACQUER, B, overlap=0.05)
    u.ellipsoid("sign_tassel", (0.08, 0.08, 0.14), (-1.8, -1.4, 2.1), RED, B)
    b.finish()


def imperial_barracks():
    b = bd.Building("imperial_barracks", "chinese", (6, 6), 4.0, fires=[(1.0, 0.9, 2.9), (-1.2, 0.9, 2.9)], roof=(0, 0.9, 2.1),
                    rubble=(BRICK, ROOF_GREEN, RED))
    u = b.u
    u.rbox("platform", (5.4, 2.8, 0.25), (0, 0.9, 0.125), BRICK, B, roundness=0.2)
    u.rbox("hall", (4.8, 2.2, 1.7), (0, 1.0, 1.1), WHITE, B, roundness=0.05)
    columns(u, "column", (-2.2, -1.1, 0.0, 1.1, 2.2), -0.25, 0.25, 2.1)
    u.rbox("door", (0.9, 0.05, 1.3), (0, -0.11, 0.9), RED, B, roundness=0.2)
    tile_roof(u, "roof", (0, 0.9, 2.1), 5.0, 2.8, 1.2, ROOF_GREEN, R, oh=0.4)
    u.rbox("yard", (5.4, 2.4, 0.04), (0, -1.6, 0.02), BRICK, B, roundness=0.2)
    for k in range(4):  # стойки с копьями
        x = -2.4 + 0.3 * k
        u.limb(f"spear{k}", V((x, -1.6, 0.0)), V((x, -1.75, 2.0)), 0.025, WOOD, B, overlap=0.05, u=6, v=4)
        u.cone(f"spear_tip{k}", (x, -1.75, 1.98), (x, -1.76, 2.22), 0.04, IRON, B, segs=5)
        u.ellipsoid(f"spear_tassel{k}", (0.05, 0.05, 0.07), (x, -1.75, 1.92), RED, B, u=8, v=6)
    u.limb("rack_bar", V((-2.5, -1.65, 1.2)), V((-1.4, -1.65, 1.2)), 0.04, LACQUER, B, overlap=0.05)
    u.limb("drum", V((1.9, -1.7, 0.95)), V((1.9, -1.15, 0.95)), 0.42, RED, B, overlap=0.0, u=16, v=8)
    for s in (1, -1):
        u.disc(f"drum_skin{s}", (1.9, -1.425 + s * 0.29, 0.95), (0, s, 0), 0.4, 0.02, STRAW, B, sides=18)
        u.limb(f"drum_leg{s}", V((1.9 + s * 0.35, -1.42, 0)), V((1.9 + s * 0.2, -1.42, 0.7)), 0.04, LACQUER, B, overlap=0.05)
    for s in (1, -1):  # ворота
        u.limb(f"gate_post{s}", V((s * 0.8, -2.8, 0)), V((s * 0.8, -2.8, 2.2)), 0.1, RED, B, overlap=0.05)
    u.rbox("gate_beam", (2.0, 0.2, 0.2), (0, -2.8, 2.2), LACQUER, B, roundness=0.3)
    tile_roof(u, "gate_roof", (0, -2.8, 2.3), 1.8, 0.5, 0.35, ROOF_GREEN, B, oh=0.2)
    u.rbox("gate_plaque", (0.7, 0.05, 0.3), (0, -2.92, 1.95), GOLD, B, roundness=0.3)
    for s in (1, -1):
        bd.banner(u, f"banner{s}", (s * 2.6, -2.7, 0), 2.6, ROOF_GOLD, B, pole=LACQUER, width=0.4, cloth_h=0.8, finial=GOLD)
    b.finish()


def imperial_cavalry_stable():
    b = bd.Building("imperial_cavalry_stable", "chinese", (6, 6), 3.6, fires=[(0.8, 1.0, 2.6), (-1.0, 1.0, 2.6)], roof=(0, 1.0, 1.9),
                    rubble=(WOOD, ROOF_GREY, BRICK))
    u = b.u
    u.rbox("floor", (5.0, 2.4, 0.1), (0, 1.0, 0.05), STRAW, B, roundness=0.2)
    u.rbox("back_wall", (5.0, 0.15, 1.8), (0, 2.15, 0.9), WOOD, B, roundness=0.1)
    for s in (1, -1):
        u.rbox(f"side_wall{s}", (0.15, 2.4, 1.8), (s * 2.5, 1.0, 0.9), WOOD, B, roundness=0.1)
    columns(u, "column", (-2.5, -1.25, 0.0, 1.25, 2.5), -0.2, 0.1, 1.9, r=0.09)
    for i, x in enumerate((-1.25, 0.0, 1.25)):
        u.rbox(f"stall{i}", (0.08, 1.8, 1.1), (x, 1.1, 0.55), WOOD_DARK, B, roundness=0.2)
    tile_roof(u, "roof", (0, 1.0, 1.9), 5.0, 2.4, 1.0, ROOF_GREY, R, oh=0.35, ridge=LACQUER)
    for i in range(10):  # манеж: кольцо столбиков
        a = 2 * math.pi * i / 10
        u.limb(f"ring_post{i}", V((1.3 * math.cos(a) - 0.8, 1.0 * math.sin(a) - 1.6, 0)),
               V((1.3 * math.cos(a) - 0.8, 1.0 * math.sin(a) - 1.6, 0.7)), 0.04, WOOD_DARK, B, overlap=0.05, u=6, v=4)
    c = V((1.9, -1.9, 0.0))  # бронзовый конь на постаменте
    u.rbox("statue_plinth", (0.9, 1.3, 0.5), c + V((0, 0, 0.25)), BRICK, B, roundness=0.2)
    u.ellipsoid("statue_body", (0.2, 0.42, 0.2), c + V((0, 0, 1.05)), BRONZE, B, rough=0.4)
    u.limb("statue_neck", c + V((0, -0.3, 1.1)), c + V((0, -0.5, 1.45)), 0.09, BRONZE, B, overlap=0.2)
    u.limb("statue_head", c + V((0, -0.5, 1.45)), c + V((0, -0.7, 1.35)), 0.08, BRONZE, B, overlap=0.2)
    for s in (1, -1):
        for t in (1, -1):
            u.limb(f"statue_leg{s}{t}", c + V((s * 0.1, t * 0.3, 0.95)), c + V((s * 0.1, t * 0.3, 0.5)), 0.05, BRONZE, B, overlap=0.1)
    for i, (x, y) in enumerate(((-2.4, -0.6), (-2.0, -0.9))):
        u.limb(f"hitch{i}", V((x, y, 0)), V((x, y, 1.0)), 0.05, RED, B, overlap=0.05)
        u.ellipsoid(f"hitch_tassel{i}", (0.06, 0.06, 0.09), (x, y, 1.0), RED, B, u=8, v=6)
    u.ellipsoid("hay", (0.5, 0.4, 0.4), (2.2, 1.0, 0.4), "#d9b85a", B)
    b.finish()


def siege_workshop():
    b = bd.Building("siege_workshop", "chinese", (6, 6), 3.8, fires=[(0.5, 0.0, 3.0)], roof=(0, 0, 2.2), rubble=(WOOD, ROOF_GREY, RED))
    u = b.u
    u.rbox("floor", (4.6, 3.4, 0.12), (0, 0, 0.06), BRICK, B, roundness=0.2)
    columns(u, "post_f", (-2.1, 0.0, 2.1), -1.6, 0.1, 2.2, r=0.1)
    columns(u, "post_b", (-2.1, 0.0, 2.1), 1.6, 0.1, 2.2, r=0.1)
    tile_roof(u, "roof", (0, 0, 2.2), 4.4, 3.4, 1.0, ROOF_GREY, R, oh=0.35, ridge=LACQUER)
    for s in (1, -1):  # недостроенный требушет
        u.limb(f"tb_leg_f{s}", V((-0.5 + s * 0.45, -0.6, 0.1)), V((-0.5 + s * 0.4, 0.0, 1.9)), 0.07, RED, B, overlap=0.1)
        u.limb(f"tb_leg_b{s}", V((-0.5 + s * 0.45, 0.6, 0.1)), V((-0.5 + s * 0.4, 0.0, 1.9)), 0.07, RED, B, overlap=0.1)
    u.limb("tb_arm", V((-0.5, -0.9, 1.6)), V((-0.5, 1.3, 2.05)), 0.05, RED_DARK, B, overlap=0.1)
    for i in range(3):
        u.limb(f"bamboo_v{i}", V((1.3, -1.0 + i * 0.9, 0.1)), V((1.3, -1.0 + i * 0.9, 2.0)), 0.03, BAMBOO, B, overlap=0.05, u=6, v=4)
    for k in range(3):
        u.limb(f"bamboo_h{k}", V((1.3, -1.1, 0.6 + k * 0.6)), V((1.3, 0.9, 0.6 + k * 0.6)), 0.025, BAMBOO, B, overlap=0.05, u=6, v=4)
    for k in range(3):
        u.ellipsoid(f"rope_coil{k}", (0.22, 0.22, 0.06), (1.8, 1.0, 0.18 + 0.1 * k), "#d8c8a0", B, u=14, v=6)
    bd.log_pile(u, "beams", (-1.6, 0.8, 0.12), 1.6, rows=2, along="x", bone=B, r=0.1)
    b.finish()


def wall():
    b = bd.Building("wall", "chinese", (2, 1.2), 2.9, fires=[(0.0, 0.0, 2.4)], rubble=(BRICK, BRICK_DARK, SOIL))
    u = b.u
    u.rbox("body", (2.0, 1.1, 2.3), (0, 0, 1.15), BRICK, B, roundness=0.05)
    for k in range(5):
        z = 0.35 + k * 0.42
        for s in (1, -1):
            u.rbox(f"course{k}{s}", (2.02, 0.02, 0.03), (0, s * 0.555, z), BRICK_DARK, B, roundness=0.3)
    u.rbox("walkway", (2.0, 1.15, 0.08), (0, 0, 2.34), BRICK_DARK, B, roundness=0.3)
    for i in range(4):
        x = -0.75 + i * 0.5
        u.rbox(f"merlon{i}", (0.3, 0.2, 0.42), (x, -0.48, 2.59), BRICK, B, roundness=0.15)
    u.rbox("back_parapet", (2.0, 0.15, 0.3), (0, 0.5, 2.53), BRICK, B, roundness=0.2)
    b.finish()


def wall_post():
    b = bd.Building("wall_post", "chinese", (1.6, 1.6), 4.0, fires=[(0.0, 0.0, 3.3)], roof=(0, 0, 2.9),
                    rubble=(BRICK, BRICK_DARK, ROOF_GREY))
    u = b.u
    u.rbox("body", (1.6, 1.6, 2.9), (0, 0, 1.45), BRICK, B, roundness=0.05)
    for k in range(6):
        u.rbox(f"course{k}", (1.62, 1.62, 0.03), (0, 0, 0.35 + k * 0.42), BRICK_DARK, B, roundness=0.3)
    u.rbox("window", (0.3, 0.05, 0.5), (0, -0.81, 2.1), DARK, B, roundness=0.3)
    tile_roof(u, "roof", (0, 0, 2.95), 1.6, 1.6, 0.8, ROOF_GREY, R, oh=0.3, ridge=LACQUER)
    bd.banner(u, "banner", (0.75, -0.75, 2.9), 1.2, RED, R, pole=LACQUER, width=0.35, cloth_h=0.5, finial=GOLD)
    b.finish(closeup_center=(0, 0, 2.6), closeup_scale=3.0)


def tower():
    b = bd.Building("tower", "chinese", (4, 4), 7.0, fires=[(0.6, 0.0, 2.3), (-0.4, 0.3, 4.2), (0.0, 0.0, 5.9)],
                    roof=(0, 0, 2.0), rubble=(BRICK, ROOF_GREY, RED))
    u = b.u
    u.rbox("base", (2.6, 2.6, 2.0), (0, 0, 1.0), BRICK, B, roundness=0.05)
    for k in range(4):
        u.rbox(f"course{k}", (2.62, 2.62, 0.03), (0, 0, 0.4 + k * 0.45), BRICK_DARK, B, roundness=0.3)
    u.rbox("gate", (0.7, 0.05, 1.1), (0, -1.31, 0.55), DARK, B, roundness=0.2)
    tile_roof(u, "roof1", (0, 0, 2.0), 2.8, 2.8, 0.6, ROOF_GREY, R, oh=0.35, ridge=LACQUER)
    u.rbox("tier2", (1.9, 1.9, 1.3), (0, 0, 3.15), RED, R, roundness=0.05)
    for s in (1, -1):
        for t in (1, -1):
            u.limb(f"pillar{s}{t}", V((s * 0.95, t * 0.95, 2.5)), V((s * 0.95, t * 0.95, 3.8)), 0.07, RED_DARK, R, overlap=0.05)
    for k, (x, y) in enumerate(((0, -0.96), (0, 0.96), (0.96, 0), (-0.96, 0))):
        u.rbox(f"loophole{k}", (0.3 if y else 0.05, 0.05 if y else 0.3, 0.4), (x, y, 3.2), DARK, R, roundness=0.3)
    tile_roof(u, "roof2", (0, 0, 3.8), 2.1, 2.1, 0.55, ROOF_GREY, R, oh=0.3, ridge=LACQUER)
    u.rbox("tier3", (1.3, 1.3, 1.0), (0, 0, 4.85), RED, R, roundness=0.05)
    tile_roof(u, "roof3", (0, 0, 5.35), 1.5, 1.5, 1.0, ROOF_GREY, R, oh=0.3, ridge=LACQUER)
    u.cone("finial", (0, 0, 6.35), (0, 0, 6.85), 0.08, GOLD, R, segs=8)
    lantern(u, "lantern", (0.9, -0.9, 3.75), bone=R)
    b.finish(closeup_center=(0, 0, 4.2), closeup_scale=4.0)


def port():
    b = bd.Building("port", "chinese", (6, 6), 3.2, fires=[(0.6, 1.4, 2.6), (0.4, -1.6, 0.8)], water=True, roof=(0.6, 1.4, 2.1),
                    rubble=(BRICK, WOOD, RED))
    u = b.u
    u.rbox("stone_base", (2.2, 5.6, 0.6), (0.6, 0, -0.1), BRICK, B, roundness=0.1)
    u.rbox("deck", (2.0, 5.4, 0.12), (0.6, 0, 0.25), WOOD, B, roundness=0.2)
    for k in range(4):
        u.rbox(f"step{k}", (0.8, 0.3, 0.15), (1.95, -2.4 + 0.3 * k, 0.15 - 0.15 * k), BRICK_DARK, B, roundness=0.2)
    columns(u, "pav_col", (0.0, 1.2), 0.8, 0.3, 2.1, r=0.08)
    columns(u, "pav_col_b", (0.0, 1.2), 2.0, 0.3, 2.1, r=0.08)
    tile_roof(u, "pav_roof", (0.6, 1.4, 2.1), 1.5, 1.5, 0.7, ROOF_GREEN, R, oh=0.3)
    lantern(u, "lantern0", (0.0, 0.6, 2.05), bone=R)
    lantern(u, "lantern1", (1.2, 0.6, 2.05), bone=R)
    for k in range(4):
        u.limb(f"bamboo{k}", V((0.0 + 0.1 * k, -1.2, 0.35)), V((0.6 + 0.1 * k, -2.3, 0.35)), 0.04, BAMBOO, B, overlap=0.05, u=6, v=4)
    u.hull("sampan", 2.2, 0.8, 0.15, -0.17, WOOD, B, inner_color="#9a6a3c", sheer=0.12, keel_rise=0.4,
           strake_color=WOOD_DARK, strakes=(0.25,), offset=(-1.1, -0.6, 0.0))
    u.ellipsoid("sampan_canopy", (0.3, 0.4, 0.22), (-1.1, -0.6, 0.12), STRAW, B, rough=0.9)
    b.finish()


def farm():
    b = bd.Building("farm", "chinese", (6, 6), 2.2, fires=[(-1.2, -1.2, 0.3), (1.2, 0.8, 0.3)], rubble=(SOIL, "#7a9a4a", WOOD_DARK))
    u = b.u
    u.rbox("paddy", (5.2, 5.2, 0.06), (0, 0, 0.08), PADDY, B, roundness=0.1, rough=0.3)
    for i, (sz, c) in enumerate((((5.6, 0.3, 0.2), (0, -2.75, 0.1)), ((5.6, 0.3, 0.2), (0, 2.75, 0.1)),
                                 ((0.3, 5.6, 0.2), (2.75, 0, 0.1)), ((0.3, 5.6, 0.2), (-2.75, 0, 0.1)))):
        u.rbox(f"bank{i}", sz, c, SOIL, B, roundness=0.4)
    for r_ in range(7):
        for k in range(7):
            x, y = -2.1 + k * 0.7, -2.1 + r_ * 0.7
            u.cone(f"rice{r_}_{k}", (x, y, 0.1), (x, y, 0.42), 0.08, "#6ea84a", B, segs=5)
    c = V((2.95, -1.2, 0.6))  # водяное колесо для полива
    u.disc("wheel", c, (1, 0, 0), 0.55, 0.08, WOOD, B, sides=16)
    for k in range(8):
        a = 2 * math.pi * k / 8
        u.rbox(f"paddle{k}", (0.12, 0.25, 0.05), c + V((0.0, 0.58 * math.cos(a), 0.58 * math.sin(a))), WOOD_DARK, B,
               rot=(math.degrees(a), 0, 0), roundness=0.3)
    for s in (1, -1):
        u.limb(f"wheel_post{s}", V((2.95, -1.2 + s * 0.7, 0)), V((2.95, -1.2 + s * 0.2, 0.65)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("scare_post", V((-1.9, 1.9, 0)), V((-1.9, 1.9, 1.6)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("scare_arms", V((-2.35, 1.9, 1.25)), V((-1.45, 1.9, 1.25)), 0.04, WOOD_DARK, B, overlap=0.05)
    u.rbox("scare_coat", (0.45, 0.2, 0.5), (-1.9, 1.9, 1.1), "#5f748c", B, roundness=0.4)
    u.ellipsoid("scare_head", (0.14, 0.14, 0.15), (-1.9, 1.9, 1.55), STRAW, B)
    u.cone("scare_hat", (-1.9, 1.9, 1.62), (-1.9, 1.9, 1.85), 0.32, STRAW, B, segs=14)
    b.finish(closeup_center=(0, 0, 0.6), closeup_scale=4.0)


def gate():
    """Ворота в стене (одна клетка): кирпичные пилоны, черепичная крыша над проходом,
    распахнутые красные лакированные створки с золотыми гвоздями."""
    b = bd.Building("gate", "chinese", (2, 1.2), 4.3, fires=[(0.0, 0.0, 3.6)], roof=(0, 0, 3.3),
                    rubble=(BRICK, BRICK_DARK, ROOF_GREY))
    u = b.u
    for s in (1, -1):
        x = s * 0.8
        u.rbox(f"pier{s}", (0.45, 1.2, 3.3), (x, 0, 1.65), BRICK, B, roundness=0.05)
        for k in range(6):
            u.rbox(f"course{s}{k}", (0.47, 1.22, 0.03), (x, 0, 0.35 + k * 0.48), BRICK_DARK, B, roundness=0.3)
        hinge = V((s * 0.56, 0.3, 0))
        leaf = aot.Matrix.Translation(hinge) @ aot.rot_m((0, 0, s * 75)) @ aot.Matrix.Translation((-s * 0.28, 0, 0))
        u.rbox(f"leaf{s}", (0.56, 0.08, 2.7), (0, 0, 1.4), RED, B, roundness=0.2, matrix=leaf)
        for r in range(3):
            for c in range(2):
                p = leaf @ V((-0.12 + c * 0.24, -0.05, 0.8 + r * 0.6))
                u.ellipsoid(f"stud{s}{r}{c}", (0.035, 0.035, 0.035), p, GOLD, B, u=6, v=4)
    u.rbox("beam", (2.1, 1.2, 0.35), (0, 0, 3.15), RED_DARK, B, roundness=0.1)
    u.rbox("plaque", (0.7, 0.05, 0.3), (0, -0.62, 2.75), LACQUER, B, roundness=0.2)
    u.rbox("plaque_text", (0.5, 0.02, 0.16), (0, -0.65, 2.75), GOLD, B, roundness=0.2)
    tile_roof(u, "roof", (0, 0, 3.35), 2.2, 1.4, 0.85, ROOF_GREY, R, oh=0.3, ridge=RED)
    b.finish(closeup_center=(0, 0, 2.2), closeup_scale=3.4)

BUILDINGS = {f.__name__: f for f in (palace, house, storehouse, imperial_barracks, imperial_cavalry_stable, siege_workshop,
                                    wall, wall_post, gate, tower, port, farm)}
only = [s.strip() for s in os.environ.get("AOT_ONLY", "").split(",") if s.strip()]
for name, fn in BUILDINGS.items():
    if only and name not in only:
        continue
    fn()
    print("built:", name)
