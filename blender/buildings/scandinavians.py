r"""Здания Скандинавов (GDD §4): дерево, дёрн и солома, камень, железо, драконьи головы, круглые щиты.

Запуск всех зданий фракции:  .\blender\run.ps1 blender\buildings\scandinavians.py
Только некоторых:            $env:AOT_ONLY = "house,tower"; .\blender\run.ps1 blender\buildings\scandinavians.py
Результат: godot/assets/models/buildings/scandinavians/<здание>/<здание>.glb, рендеры в blender/renders/buildings/.
"""
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import math

import aot
import buildings as bd
from aot import V

WOOD, WOOD_DARK, LOG, PLANK = "#8a5a2e", "#5e3a1c", "#7a5230", "#a5764a"
THATCH, TURF, TURF_LIGHT = "#b8954a", "#5f7a3a", "#7a9a4a"
STONE, STONE_DARK, STONE_LIGHT = "#8f8a82", "#6a665f", "#a9a49a"
RED, BLUE, YELLOW, METAL, IRON, DARK = "#9e2b25", "#2f4f8a", "#d9a73a", "#8d949c", "#5a5f66", "#2a1d14"
SHIELDS = (RED, YELLOW, BLUE, "#e9e2cf")
B, R = "building", "roof"


def shields_row(u, name, x, ys, z, out):
    for i, y in enumerate(ys):
        c = V((x, y, z))
        u.disc(f"{name}{i}", c, (out, 0, 0), 0.32, 0.05, SHIELDS[i % 4], B, sides=18)
        u.ellipsoid(f"{name}{i}_boss", (0.07, 0.07, 0.07), c + V((out * 0.03, 0, 0)), METAL, B, u=8, v=6)


def dragon_gable(u, name, y, z, out):
    """Скрещённые резные доски над торцом крыши с драконьими головами."""
    for s in (1, -1):
        a, b = V((0, y, z)), V((s * 0.55, y + out * 0.15, z + 0.75))
        u.limb(f"{name}_board{s}", a, b, 0.08, WOOD_DARK, R, overlap=0.1, u=8, v=6)
        u.ellipsoid(f"{name}_head{s}", (0.12, 0.10, 0.10), b + V((s * 0.05, 0, 0.05)), WOOD_DARK, R)
        u.cone(f"{name}_snout{s}", b + V((s * 0.08, 0, 0.05)), b + V((s * 0.28, out * 0.04, 0.02)), 0.06, WOOD_DARK, R, segs=6)
        u.rbox(f"{name}_tongue{s}", (0.12, 0.03, 0.02), b + V((s * 0.22, out * 0.03, -0.02)), RED, R, roundness=0.6)


def great_hut():
    b = bd.Building("great_hut", "scandinavians", (8, 8), 5.4, fires=[(0.6, -2.0, 4.0), (-0.5, 0.5, 4.1), (0.7, 2.5, 4.0)],
                    roof=(0, 0, 2.1))
    u = b.u
    u.rbox("foundation", (4.4, 7.0, 0.3), (0, 0, 0.15), STONE, B, roundness=0.3)
    u.rbox("walls", (4.0, 6.6, 1.8), (0, 0, 1.2), WOOD, B, roundness=0.1)
    for i, y in enumerate((-2.4, -1.2, 0.0, 1.2, 2.4)):
        for s in (1, -1):
            u.rbox(f"beam{i}{s}", (0.06, 0.12, 1.8), (s * 2.02, y, 1.2), WOOD_DARK, B, roundness=0.4)
    shields_row(u, "shield_l", 2.05, (-1.8, 0.0, 1.8), 1.55, 1)
    shields_row(u, "shield_r", -2.05, (-1.8, 0.0, 1.8), 1.55, -1)
    u.rbox("door", (1.2, 0.08, 1.4), (0, -3.32, 1.0), DARK, B, roundness=0.2)
    for s in (1, -1):
        u.limb(f"door_post{s}", V((s * 0.75, -3.4, 0.3)), V((s * 0.75, -3.4, 2.0)), 0.1, WOOD_DARK, B, overlap=0.05)
        u.ellipsoid(f"hinge{s}", (0.12, 0.03, 0.04), (s * 0.4, -3.37, 1.3), IRON, B, u=8, v=6)
    bd.gable(u, "roof", (0, 0, 2.1), 4.0, 6.6, 2.6, THATCH, R, oh=0.35)
    u.rbox("roof_ridge", (0.5, 7.3, 0.18), (0, 0, 4.66), TURF, R, roundness=0.5)
    dragon_gable(u, "front", -3.65, 4.7, -1)
    dragon_gable(u, "back", 3.65, 4.7, 1)
    for i, a in enumerate(range(0, 360, 45)):  # кострище у входа
        p = V((2.6 + 0.45 * math.cos(math.radians(a)), -3.6 + 0.45 * math.sin(math.radians(a)), 0.08))
        u.ellipsoid(f"pit_stone{i}", (0.13, 0.11, 0.09), p, STONE_DARK, B, u=8, v=6)
    bd.log_pile(u, "pit_logs", (2.6, -3.6, 0.0), 0.6, rows=1, bone=B, r=0.07)
    u.rbox("cart_bed", (0.9, 1.4, 0.35), (-2.7, -3.2, 0.55), PLANK, B, roundness=0.2)
    for s in (1, -1):
        u.disc(f"cart_wheel{s}", (-2.7 + s * 0.5, -3.2, 0.35), (1, 0, 0), 0.32, 0.06, WOOD_DARK, B, sides=14)
    b.finish()


def house():
    b = bd.Building("house", "scandinavians", (4, 4), 3.0, fires=[(0.4, -0.6, 2.1), (-0.3, 0.7, 2.2)], roof=(0, 0, 1.4))
    u = b.u
    u.rbox("foundation", (2.8, 3.2, 0.2), (0, 0, 0.1), STONE, B, roundness=0.3)
    u.rbox("walls", (2.6, 3.0, 1.3), (0, 0, 0.85), PLANK, B, roundness=0.1)
    for s in (1, -1):
        for t in (1, -1):
            u.limb(f"corner{s}{t}", V((s * 1.3, t * 1.5, 0.2)), V((s * 1.3, t * 1.5, 1.5)), 0.09, WOOD_DARK, B, overlap=0.05)
    u.rbox("door", (0.6, 0.06, 1.0), (0, -1.52, 0.7), DARK, B, roundness=0.2)
    u.rbox("window", (0.35, 0.06, 0.3), (1.32, 0.4, 1.0), DARK, B, rot=(0, 0, 90), roundness=0.3)
    bd.gable(u, "roof", (0, 0, 1.45), 2.6, 3.0, 1.4, TURF, R, oh=0.3)
    u.rbox("roof_ridge", (0.3, 3.6, 0.12), (0, 0, 2.8), TURF_LIGHT, R, roundness=0.5)
    bd.log_pile(u, "firewood", (1.7, 0.3, 0.0), 1.2, rows=3, along="y", bone=B, r=0.08)
    b.finish()


def wood_iron_storehouse():
    b = bd.Building("wood_iron_storehouse", "scandinavians", (4, 4), 2.9, fires=[(0.6, 0.0, 2.5), (-0.6, 0.0, 2.5)],
                    roof=(0, 0, 2.0))
    u = b.u
    u.rbox("floor", (3.2, 2.8, 0.1), (0, 0, 0.05), PLANK, B, roundness=0.2)
    bd.posts(u, "post", [(s * 1.5, t * 1.3) for s in (1, -1) for t in (1, -1)], 0.0, 2.0, 0.1, WOOD_DARK, B)
    bd.gable(u, "roof", (0, 0, 2.0), 3.2, 2.8, 0.8, WOOD_DARK, R, oh=0.3, along="x")
    bd.log_pile(u, "logs", (-0.75, 0.0, 0.1), 2.2, rows=3, along="y", bone=B, r=0.13)
    for i in range(5):  # железные слитки
        u.rbox(f"ingot{i}", (0.32, 0.12, 0.08), (0.65 + 0.15 * (i % 2), -0.6 + 0.0 * i, 0.15 + 0.09 * i), IRON, B,
               rot=(0, 0, 90 * (i % 2)), roundness=0.3, rough=0.5)
    u.rbox("anvil_base", (0.25, 0.25, 0.35), (0.8, 0.6, 0.28), WOOD_DARK, B, roundness=0.3)
    u.rbox("anvil", (0.4, 0.18, 0.14), (0.8, 0.6, 0.52), IRON, B, roundness=0.3, rough=0.4)
    u.cone("anvil_horn", (1.0, 0.6, 0.53), (1.2, 0.6, 0.53), 0.06, IRON, B, segs=6)
    for i, (x, y) in enumerate(((1.15, -0.1), (0.4, 0.15))):
        u.ellipsoid(f"ore_basket{i}", (0.22, 0.22, 0.16), (x, y, 0.2), THATCH, B)
        for k in range(3):
            u.ellipsoid(f"ore{i}_{k}", (0.08, 0.08, 0.07), (x + 0.07 * (k - 1), y, 0.36), "#6b4a3a", B, u=8, v=6)
    b.finish()


def stone_storehouse():
    b = bd.Building("stone_storehouse", "scandinavians", (4, 4), 2.5, fires=[(0.4, 0.2, 2.0)], roof=(0, 0, 1.4),
                    rubble=(STONE, STONE_DARK, WOOD_DARK))
    u = b.u
    u.rbox("walls", (3.0, 2.8, 1.4), (0, 0.2, 0.7), STONE, B, roundness=0.15)
    for i in range(14):
        a = i * 0.55
        u.ellipsoid(f"wall_stone{i}", (0.18, 0.04, 0.12), (-1.3 + (i % 7) * 0.43, -1.21, 0.3 + (i // 7) * 0.6), STONE_LIGHT, B,
                    u=8, v=6)
    u.rbox("doorway", (0.7, 0.06, 1.0), (0.6, -1.22, 0.5), DARK, B, roundness=0.2)
    bd.gable(u, "roof", (0, 0.2, 1.4), 3.0, 2.8, 1.0, TURF, R, oh=0.25)
    for i, (x, y, z) in enumerate(((-1.0, -1.6, 0.18), (-0.55, -1.6, 0.18), (-0.8, -1.6, 0.52), (-1.4, -1.3, 0.18))):
        u.rbox(f"block{i}", (0.42, 0.34, 0.34), (x, y, z), STONE_LIGHT, B, roundness=0.2)
    u.limb("crane_post", V((1.5, -1.4, 0.0)), V((1.5, -1.4, 2.0)), 0.08, WOOD_DARK, B, overlap=0.05)
    u.limb("crane_boom", V((1.5, -1.4, 1.9)), V((1.0, -1.85, 2.0)), 0.06, WOOD_DARK, B, overlap=0.1)
    u.limb("crane_rope", V((1.0, -1.85, 2.0)), V((1.0, -1.85, 1.1)), 0.012, "#d8c8a0", B, overlap=0.0, u=6, v=4)
    u.cone("crane_hook", (1.0, -1.85, 1.12), (1.0, -1.85, 0.98), 0.03, IRON, B, segs=5)
    b.finish()


def barn():
    b = bd.Building("barn", "scandinavians", (4, 4), 3.4, fires=[(0.3, 0.0, 3.0)], roof=(0, 0, 2.2))
    u = b.u
    for s in (1, -1):
        for t in (1, -1):
            u.limb(f"stilt{s}{t}", V((s * 0.9, t * 0.9, 0.0)), V((s * 0.9, t * 0.9, 0.85)), 0.11, WOOD_DARK, B, overlap=0.05)
            u.ellipsoid(f"pad{s}{t}", (0.2, 0.2, 0.08), (s * 0.9, t * 0.9, 0.04), STONE, B, u=10, v=6)
    u.rbox("granary", (2.2, 2.2, 1.4), (0, 0, 1.55), PLANK, B, roundness=0.1)
    u.rbox("granary_sill", (2.4, 2.4, 0.12), (0, 0, 0.88), WOOD_DARK, B, roundness=0.2)
    u.rbox("door", (0.55, 0.06, 0.9), (0, -1.12, 1.4), DARK, B, roundness=0.2)
    bd.gable(u, "roof", (0, 0, 2.25), 2.2, 2.2, 1.1, WOOD_DARK, R, oh=0.3)
    for t in (1, -1):
        u.cone(f"beam_end{t}", (0, t * 1.5, 3.3), (0, t * 1.65, 3.6), 0.07, WOOD_DARK, R, segs=6)
    bd.stairs(u, "stair", (0, -2.0, 0.0), (0, 1, 0), 4, 0.55, 0.21, 0.22, PLANK, B)
    bd.sack(u, "sack0", (0.7, -1.7, 0.0))
    bd.sack(u, "sack1", (1.05, -1.5, 0.0))
    u.limb("rack_post0", V((1.7, 0.2, 0)), V((1.7, 0.2, 1.3)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_post1", V((1.7, 1.4, 0)), V((1.7, 1.4, 1.3)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_bar", V((1.7, 0.2, 1.25)), V((1.7, 1.4, 1.25)), 0.035, WOOD_DARK, B, overlap=0.05)
    for k in range(5):
        u.ellipsoid(f"dry_fish{k}", (0.04, 0.025, 0.14), (1.7, 0.35 + 0.24 * k, 1.05), "#b9c3cc", B, u=8, v=6, rough=0.4)
    b.finish()


def longhouse():
    b = bd.Building("longhouse", "scandinavians", (6, 6), 4.0, fires=[(0.5, -1.5, 3.0), (-0.5, 1.3, 3.0)], roof=(0, 0, 1.8))
    u = b.u
    u.rbox("foundation", (3.4, 5.8, 0.2), (0, 0, 0.1), STONE, B, roundness=0.3)
    u.rbox("walls", (3.0, 5.4, 1.6), (0, 0, 1.0), WOOD, B, roundness=0.1)
    bd.gable(u, "roof", (0, 0, 1.8), 3.0, 5.4, 2.0, TURF, R, oh=0.35)
    u.rbox("roof_ridge", (0.35, 6.1, 0.14), (0, 0, 3.78), TURF_LIGHT, R, roundness=0.5)
    shields_row(u, "shield_l", 1.55, (-2.0, -1.0, 0.0, 1.0, 2.0), 1.45, 1)
    shields_row(u, "shield_r", -1.55, (-2.0, -1.0, 0.0, 1.0, 2.0), 1.45, -1)
    u.rbox("door", (0.9, 0.08, 1.25), (0, -2.72, 0.85), DARK, B, roundness=0.2)
    for s in (1, -1):
        u.limb(f"door_post{s}", V((s * 0.6, -2.8, 0.2)), V((s * 0.6, -2.8, 1.7)), 0.09, WOOD_DARK, B, overlap=0.05)
        u.ellipsoid(f"beast{s}", (0.12, 0.16, 0.11), (s * 0.6, -2.92, 1.8), WOOD_DARK, B)
        u.cone(f"beast_snout{s}", (s * 0.6, -3.0, 1.8), (s * 0.6, -3.18, 1.76), 0.07, WOOD_DARK, B, segs=6)
    # стойка с оружием и соломенное чучело
    u.limb("rack_a", V((1.9, -2.2, 0)), V((1.9, -2.2, 1.2)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_b", V((2.6, -2.2, 0)), V((2.6, -2.2, 1.2)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("rack_bar", V((1.9, -2.2, 1.1)), V((2.6, -2.2, 1.1)), 0.04, WOOD_DARK, B, overlap=0.05)
    for k in range(3):
        x = 2.0 + 0.25 * k
        u.limb(f"rack_spear{k}", V((x, -2.05, 0.0)), V((x, -2.3, 1.7)), 0.025, WOOD, B, overlap=0.05, u=6, v=4)
        u.cone(f"rack_spear_tip{k}", (x, -2.3, 1.68), (x, -2.32, 1.9), 0.04, METAL, B, segs=5)
    u.limb("dummy_post", V((-2.2, -2.5, 0)), V((-2.2, -2.5, 1.5)), 0.06, WOOD_DARK, B, overlap=0.05)
    u.limb("dummy_arms", V((-2.65, -2.5, 1.2)), V((-1.75, -2.5, 1.2)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.ellipsoid("dummy_body", (0.25, 0.2, 0.32), (-2.2, -2.5, 1.0), THATCH, B)
    u.ellipsoid("dummy_head", (0.15, 0.15, 0.16), (-2.2, -2.5, 1.55), THATCH, B)
    b.finish()


def stable():
    b = bd.Building("stable", "scandinavians", (6, 6), 3.6, fires=[(0.5, 0.4, 2.9), (-1.2, 0.4, 2.9)], roof=(0, 0.3, 1.9))
    u = b.u
    u.rbox("floor", (4.5, 3.0, 0.1), (0, 0.3, 0.05), THATCH, B, roundness=0.2)
    u.rbox("back_wall", (4.5, 0.16, 1.85), (0, 1.75, 0.93), PLANK, B, roundness=0.1)
    for s in (1, -1):
        u.rbox(f"side_wall{s}", (0.16, 3.0, 1.85), (s * 2.25, 0.3, 0.93), PLANK, B, roundness=0.1)
        u.limb(f"front_post{s}", V((s * 2.25, -1.2, 0)), V((s * 2.25, -1.2, 1.9)), 0.1, WOOD_DARK, B, overlap=0.05)
    for i, x in enumerate((-1.1, 0.0, 1.1)):
        u.rbox(f"stall{i}", (0.08, 2.2, 1.1), (x, 0.55, 0.55), WOOD_DARK, B, roundness=0.2)
    bd.gable(u, "roof", (0, 0.3, 1.9), 4.5, 3.0, 1.5, WOOD_DARK, R, oh=0.35, along="x")
    u.ellipsoid("horse_carving", (0.16, 0.1, 0.18), (2.95, 0.3, 3.2), WOOD, R)
    u.cone("horse_carving_snout", (3.05, 0.3, 3.2), (3.25, 0.3, 3.08), 0.07, WOOD, R, segs=6)
    for i, (x, y) in enumerate(((-1.6, 0.1), (-1.6, 0.8), (-1.6, 0.45))):
        u.rbox(f"hay{i}", (0.7, 0.45, 0.4), (x, y, 0.2 + 0.4 * (i == 2)), "#d9b85a", B, roundness=0.3)
    u.rbox("trough", (0.9, 0.35, 0.3), (0.55, 1.2, 0.15), WOOD, B, roundness=0.3)
    bd.fence(u, "paddock", [(-2.8, -1.6), (-2.8, -2.8), (2.8, -2.8), (2.8, -1.6)], 1.0, WOOD_DARK, B)
    u.ellipsoid("saddle", (0.22, 0.3, 0.1), (-0.5, -2.8, 0.95), "#6b3a1e", B)
    b.finish()


def siege_workshop():
    b = bd.Building("siege_workshop", "scandinavians", (6, 6), 3.6, fires=[(0.4, -0.5, 2.9), (-0.4, 0.8, 2.9)], roof=(0, 0, 2.1))
    u = b.u
    u.rbox("floor", (4.4, 3.4, 0.1), (0, 0, 0.05), PLANK, B, roundness=0.2)
    bd.posts(u, "post", [(s * 2.1, t * 1.6) for s in (1, -1) for t in (1, 0, -1)], 0.0, 2.1, 0.11, WOOD_DARK, B)
    bd.gable(u, "roof", (0, 0, 2.1), 4.4, 3.4, 1.4, WOOD, R, oh=0.3)
    for k in range(6):  # ряды дранки
        z = 2.15 + k * 0.22
        w = (1 - k / 6.4) * 2.5
        for s in (1, -1):
            u.rbox(f"shingle{k}{s}", (0.06, 4.0, 0.05), (s * w, 0, z), WOOD_DARK, R, rot=(0, s * -31, 0), roundness=0.4)
    u.rbox("ballista_bed", (0.9, 1.8, 0.2), (-0.4, 0.2, 0.45), WOOD, B, roundness=0.2)
    for s in (1, -1):
        for t in (1, -1):
            u.disc(f"ballista_wheel{s}{t}", (-0.4 + s * 0.55, 0.2 + t * 0.6, 0.3), (1, 0, 0), 0.28, 0.06, WOOD_DARK, B, sides=14)
        u.limb(f"ballista_post{s}", V((-0.4 + s * 0.3, -0.5, 0.55)), V((-0.4 + s * 0.3, -0.5, 1.3)), 0.06, WOOD, B, overlap=0.05)
    bd.log_pile(u, "beams", (1.4, 0.4, 0.1), 2.4, rows=2, along="y", bone=B, r=0.11)
    u.prism("winch", 0.12, -0.4, 0.4, 10, WOOD, B, aot.Matrix.Translation((-1.6, -1.0, 0.6)) @ aot.rot_m((0, 90, 0)))
    for s in (1, -1):
        u.rbox(f"winch_stand{s}", (0.08, 0.2, 0.6), (-1.6 + s * 0.45, -1.0, 0.3), WOOD_DARK, B, roundness=0.3)
    b.finish()


def wall():
    b = bd.Building("wall", "scandinavians", (2, 1), 2.6, fires=[(0.0, 0.0, 1.9)], rubble=(LOG, WOOD_DARK, STONE))
    u = b.u
    u.rbox("base", (2.0, 0.8, 0.35), (0, 0, 0.175), STONE, B, roundness=0.3)
    for i in range(8):
        x = -0.875 + i * 0.25
        u.prism(f"log{i}", 0.12, 0.3, 2.2, 8, LOG, B, aot.Matrix.Translation((x, 0, 0)))
        u.cone(f"log_tip{i}", (x, 0, 2.18), (x, 0, 2.55), 0.12, LOG, B, segs=8)
    for k, z in enumerate((1.1, 1.85)):
        u.rbox(f"lashing{k}", (2.02, 0.27, 0.07), (0, 0, z), "#4a3a2a", B, roundness=0.4)
    u.disc("shield", (0.0, -0.14, 1.45), (0, -1, 0), 0.28, 0.05, RED, B, sides=16)
    b.finish()


def wall_post():
    b = bd.Building("wall_post", "scandinavians", (1.4, 1.4), 3.3, fires=[(0.0, 0.0, 2.8)], rubble=(LOG, WOOD_DARK, STONE))
    u = b.u
    u.rbox("base", (1.4, 1.4, 0.4), (0, 0, 0.2), STONE, B, roundness=0.3)
    for s in (1, -1):
        for t in (1, -1):
            u.prism(f"log{s}{t}", 0.26, 0.35, 2.8, 10, LOG, B, aot.Matrix.Translation((s * 0.33, t * 0.33, 0)))
            u.cone(f"log_tip{s}{t}", (s * 0.33, t * 0.33, 2.78), (s * 0.33, t * 0.33, 3.3), 0.26, LOG, B, segs=10)
    u.disc("shield", (0.0, -0.62, 1.8), (0, -1, 0), 0.34, 0.05, BLUE, B, sides=16)
    u.ellipsoid("shield_boss", (0.08, 0.08, 0.08), (0.0, -0.66, 1.8), METAL, B, u=8, v=6)
    b.finish()


def tower():
    b = bd.Building("tower", "scandinavians", (4, 4), 6.8, fires=[(0.4, 0.2, 5.9), (0.0, 0.0, 4.9)], roof=(0, 0, 4.7))
    u = b.u
    u.rbox("base", (2.4, 2.4, 0.9), (0, 0, 0.45), STONE, B, roundness=0.2)
    for i in range(10):
        u.ellipsoid(f"base_stone{i}", (0.18, 0.04, 0.13), (-1.0 + (i % 5) * 0.5, -1.21, 0.25 + (i // 5) * 0.4), STONE_LIGHT, B, u=8, v=6)
    corners = [(s * 0.85, t * 0.85) for s in (1, -1) for t in (1, -1)]
    bd.posts(u, "leg", corners, 0.9, 4.6, 0.13, WOOD_DARK, B)
    for i, ((x0, y0), (x1, y1)) in enumerate((((0.85, 0.85), (-0.85, 0.85)), ((0.85, -0.85), (-0.85, -0.85)),
                                              ((0.85, 0.85), (0.85, -0.85)), ((-0.85, 0.85), (-0.85, -0.85)))):
        u.limb(f"brace{i}", V((x0, y0, 1.2)), V((x1, y1, 3.9)), 0.06, WOOD, B, overlap=0.05)
    u.rbox("platform", (2.6, 2.6, 0.15), (0, 0, 4.6), PLANK, B, roundness=0.2)
    for i, (sz, c) in enumerate((((2.6, 0.08, 0.7), (0, -1.28, 5.0)), ((2.6, 0.08, 0.7), (0, 1.28, 5.0)),
                                 ((0.08, 2.6, 0.7), (1.28, 0, 5.0)), ((0.08, 2.6, 0.7), (-1.28, 0, 5.0)))):
        u.rbox(f"rail{i}", sz, c, PLANK, B, roundness=0.2)
    for i, x in enumerate((-0.7, 0.0, 0.7)):
        u.disc(f"rail_shield{i}", (x, -1.34, 5.0), (0, -1, 0), 0.26, 0.04, SHIELDS[i], B, sides=16)
    bd.posts(u, "roof_post", corners, 4.65, 5.45, 0.07, WOOD_DARK, R)
    bd.hip(u, "roof", (0, 0, 5.45), 2.4, 2.4, 1.3, WOOD_DARK, R, oh=0.25)
    for i in range(6):  # лестница на передней стороне
        u.limb(f"rung{i}", V((-0.3, -1.0, 1.1 + i * 0.55)), V((0.3, -1.0, 1.1 + i * 0.55)), 0.03, WOOD, B, overlap=0.05, u=6, v=4)
    for s in (1, -1):
        u.limb(f"ladder_side{s}", V((s * 0.3, -1.0, 0.9)), V((s * 0.3, -1.0, 4.55)), 0.04, WOOD, B, overlap=0.05)
    u.limb("beacon_pole", V((1.1, 1.1, 4.65)), V((1.1, 1.1, 6.2)), 0.05, WOOD_DARK, R, overlap=0.05)
    u.ellipsoid("beacon_bowl", (0.22, 0.22, 0.12), (1.1, 1.1, 6.25), IRON, R, rough=0.5)
    b.finish(closeup_center=(0, 0, 5.0), closeup_scale=3.4)


def port():
    b = bd.Building("port", "scandinavians", (6, 6), 2.8, fires=[(0.6, 2.0, 2.3), (1.0, -0.6, 0.8)], water=True)
    u = b.u
    u.rbox("deck", (1.8, 5.6, 0.12), (0.6, 0, 0.45), PLANK, B, roundness=0.2)
    for i in range(6):
        y = -2.6 + i * 1.05
        for s in (1, -1):
            u.limb(f"pile{i}{s}", V((0.6 + s * 0.8, y, -0.9)), V((0.6 + s * 0.8, y, 0.5)), 0.09, WOOD_DARK, B, overlap=0.05)
    u.rbox("shed", (1.6, 1.3, 1.2), (0.6, 2.0, 1.1), PLANK, B, roundness=0.1)
    u.rbox("shed_door", (0.5, 0.05, 0.85), (0.6, 1.34, 0.95), DARK, B, roundness=0.2)
    bd.gable(u, "shed_roof", (0.6, 2.0, 1.7), 1.6, 1.3, 0.8, TURF, B, oh=0.2)
    for i, (x, y) in enumerate(((1.1, 0.8), (1.25, 0.35), (0.85, 0.5))):
        bd.barrel(u, f"barrel{i}", (x, y, 0.51), r=0.2, h=0.45)
    u.ellipsoid("rope_coil", (0.22, 0.22, 0.06), (0.15, -1.2, 0.56), "#d8c8a0", B, u=14, v=6)
    u.limb("crane_post", V((1.3, -1.9, 0.5)), V((1.3, -1.9, 2.4)), 0.08, WOOD_DARK, B, overlap=0.05)
    u.limb("crane_boom", V((1.3, -1.9, 2.3)), V((2.0, -1.9, 2.5)), 0.06, WOOD_DARK, B, overlap=0.1)
    u.limb("crane_rope", V((2.0, -1.9, 2.5)), V((2.0, -1.9, 1.2)), 0.012, "#d8c8a0", B, overlap=0.0, u=6, v=4)
    u.hull("boat", 2.6, 0.8, 0.18, -0.2, WOOD, B, inner_color=PLANK, sheer=0.2, strake_color=WOOD_DARK, strakes=(0.3,),
           offset=(-0.9, -0.5, 0.0))
    b.finish()


def farm():
    b = bd.Building("farm", "scandinavians", (6, 6), 1.8, fires=[(-1.0, -1.0, 0.3), (1.2, 0.4, 0.3), (-2.2, 2.2, 1.3)],
                    rubble=("#5a4030", THATCH, WOOD_DARK))
    u = b.u
    u.rbox("soil", (5.4, 5.4, 0.12), (0, 0, 0.06), "#5a4030", B, roundness=0.1)
    for r_ in range(6):
        y = -2.1 + r_ * 0.8
        u.rbox(f"furrow{r_}", (4.6, 0.38, 0.08), (0.2, y, 0.14), "#6e5038", B, roundness=0.5)
        for k in range(8):
            x = -1.9 + k * 0.6
            col = "#c9b24a" if r_ % 2 == 0 else "#6e9a3a"
            u.cone(f"crop{r_}_{k}", (x, y, 0.16), (x, y, 0.52), 0.09, col, B, segs=5)
    pts = [(-2.7, -2.7), (2.7, -2.7), (2.7, 2.7), (-2.7, 2.7), (-2.7, -2.7)]
    bd.fence(u, "fence", pts, 0.8, WOOD_DARK, B)
    u.limb("scare_post", V((1.9, 1.9, 0)), V((1.9, 1.9, 1.6)), 0.05, WOOD_DARK, B, overlap=0.05)
    u.limb("scare_arms", V((1.45, 1.9, 1.25)), V((2.35, 1.9, 1.25)), 0.04, WOOD_DARK, B, overlap=0.05)
    u.rbox("scare_shirt", (0.45, 0.2, 0.5), (1.9, 1.9, 1.1), RED, B, roundness=0.4)
    u.ellipsoid("scare_head", (0.14, 0.14, 0.15), (1.9, 1.9, 1.55), THATCH, B)
    u.cone("scare_hat", (1.9, 1.9, 1.65), (1.9, 1.9, 1.85), 0.18, "#4a3a2a", B, segs=10)
    u.rbox("shed", (0.9, 0.9, 0.9), (-2.2, 2.2, 0.45), PLANK, B, roundness=0.15)
    bd.gable(u, "shed_roof", (-2.2, 2.2, 0.9), 0.9, 0.9, 0.55, TURF, B, oh=0.15)
    b.finish(closeup_center=(0, 0, 0.6), closeup_scale=4.0)


def gate():
    """Ворота в стене (одна клетка): два толстых бревенчатых столба, перекладина с драконьими головами,
    распахнутые внутрь дощатые створки — проход для своих."""
    b = bd.Building("gate", "scandinavians", (2, 1), 3.9, fires=[(0.8, 0.0, 3.3)], rubble=(LOG, WOOD_DARK, STONE))
    u = b.u
    for s in (1, -1):
        x = s * 0.82
        u.rbox(f"footing{s}", (0.6, 1.0, 0.4), (x, 0, 0.2), STONE, B, roundness=0.3)
        for t in (1, -1):
            u.prism(f"post{s}{t}", 0.17, 0.35, 3.4, 10, LOG, B, aot.Matrix.Translation((x, t * 0.22, 0)))
            u.cone(f"post_tip{s}{t}", (x, t * 0.22, 3.38), (x, t * 0.22, 3.85), 0.17, LOG, B, segs=10)
        # створка, распахнутая внутрь (+Y): петли у столба, повёрнута почти поперёк стены
        hinge = V((s * 0.62, 0.15, 0))
        leaf = aot.Matrix.Translation(hinge) @ aot.rot_m((0, 0, s * 70)) @ aot.Matrix.Translation((-s * 0.3, 0, 0))
        u.rbox(f"leaf{s}", (0.6, 0.08, 2.5), (0, 0, 1.3), PLANK, B, roundness=0.2, matrix=leaf)
        for k, z in enumerate((0.5, 1.3, 2.1)):
            u.rbox(f"leaf_band{s}{k}", (0.62, 0.1, 0.07), (0, 0, z), IRON, B, roundness=0.4, matrix=leaf)
    u.rbox("lintel", (2.3, 0.5, 0.32), (0, 0, 3.25), WOOD_DARK, B, roundness=0.3)
    u.rbox("lintel_cap", (2.4, 0.6, 0.12), (0, 0, 3.46), LOG, B, roundness=0.3)
    for s in (1, -1):
        p = V((s * 1.15, -0.05, 3.3))
        u.ellipsoid(f"dragon{s}", (0.14, 0.12, 0.12), p, WOOD_DARK, B)
        u.cone(f"dragon_snout{s}", p + V((s * 0.08, -0.04, 0.02)), p + V((s * 0.36, -0.08, 0.06)), 0.07, WOOD_DARK, B, segs=6)
        u.rbox(f"dragon_tongue{s}", (0.14, 0.03, 0.02), p + V((s * 0.3, -0.1, -0.02)), RED, B, roundness=0.6)
    u.disc("shield", (0.0, -0.27, 3.25), (0, -1, 0), 0.26, 0.05, RED, B, sides=16)
    u.ellipsoid("shield_boss", (0.07, 0.07, 0.07), (0.0, -0.31, 3.25), METAL, B, u=8, v=6)
    b.finish(closeup_center=(0, 0, 2.0), closeup_scale=3.2)

BUILDINGS = {f.__name__: f for f in (great_hut, house, wood_iron_storehouse, stone_storehouse, barn, longhouse, stable,
                                    siege_workshop, wall, wall_post, gate, tower, port, farm)}
only = [s.strip() for s in os.environ.get("AOT_ONLY", "").split(",") if s.strip()]
for name, fn in BUILDINGS.items():
    if only and name not in only:
        continue
    fn()
    print("built:", name)
