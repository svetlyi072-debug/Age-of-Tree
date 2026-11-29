r"""Окружение пустынного биома (Теночтитлан): мескитовые деревья, финиковая пальма, пень, горы из песчаника,
опунция с плодами (еда).

Запуск: .\blender\run.ps1 blender\environment\desert.py -TimeoutSec 3000   (выборочно: $env:AOT_ONLY = "...")
Результат: godot/assets/models/environment/desert/<модель>/<модель>.glb
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import env
from aot import V

B = "desert"
SAND = "#d8bd8a"
BARK, BARK_DARK = "#6b4a30", "#4e3522"
OLIVE, OLIVE_DARK, OLIVE_LIGHT = "#7a8a45", "#5f6f36", "#93a356"
STONE, STONE_DARK, STONE_LIGHT, STONE_TOP = "#b5774a", "#8f5a38", "#cf9562", "#e0b47e"
CACTUS, CACTUS_DARK, FRUIT, SPINE = "#5f8f4e", "#4a7440", "#b8324f", "#e8dcc0"


def mesquite(name, h, seed):
    """Мескитовое дерево: кривой раздвоенный ствол, раскидистые ветви, редкая плоская крона."""
    u = env.prop(name, B, (0, 0, h * 0.45), h * 1.35)
    rnd = random.Random(seed)
    trunk = [V((0, 0, -0.1)), V((0.10, 0.05, h * 0.18)), V((0.05, -0.05, h * 0.34))]
    env.branch_chain(u, "trunk", trunk, 0.22, 0.17, BARK)
    for k in range(4):
        a = 2 * math.pi * k / 4 + rnd.uniform(-0.4, 0.4)
        d = V((math.cos(a), math.sin(a), 0))
        p1 = trunk[-1] + d * h * 0.20 + V((0, 0, h * 0.18))
        p2 = p1 + d * h * 0.18 + V((0, 0, h * 0.14))
        env.branch_chain(u, f"branch{k}_", [trunk[-1], p1, p2], 0.11, 0.06, BARK_DARK if k % 2 else BARK)
        env.crown(u, f"crown{k}", (p2.x, p2.y, p2.z + 0.15), (h * 0.20, h * 0.20, h * 0.08),
                  (OLIVE, OLIVE_DARK, OLIVE_LIGHT), rnd, blobs=4, spread=0.7)
    u.ellipsoid("sand_mound", (0.6, 0.6, 0.08), (0, 0, 0), SAND, "root", u=12, v=6)
    env.finish(u, radius=h * 0.6, closeup_center=(0, 0, h * 0.5), closeup_scale=h * 0.9, ground=SAND)


def mesquite_a():
    mesquite("mesquite_a", 4.6, 31)


def mesquite_b():
    mesquite("mesquite_b", 3.8, 32)


def desert_palm():
    env.palm("desert_palm", B, 6.5, 33, trunk="#8a6a48", band="#6e5236", frond="#6f8f3a", frond_dark="#587a2e",
             fruit="#8a4a1e", ground=SAND)


def stump():
    env.stump("stump", B, bark=BARK, cut="#d2ad74", ring="#b08752", ground=SAND)


SANDSTONE = [(0.0, STONE_DARK), (0.22, STONE), (0.45, STONE_LIGHT), (0.62, STONE), (0.80, STONE_TOP)]


def mountain_a():
    env.mountain("mountain_a", B, 3, 4.6, 1, 41, SANDSTONE, boulders=(STONE, STONE_LIGHT), ground=SAND)


def mountain_b():
    env.mountain("mountain_b", B, 4, 6.4, 2, 42, SANDSTONE, boulders=(STONE, STONE_LIGHT), ground=SAND)


def mountain_c():
    env.mountain("mountain_c", B, 5, 8.6, 3, 43, SANDSTONE, boulders=(STONE, STONE_LIGHT), ground=SAND)


def prickly_pear():
    """Опунция: плоские листья-лепёшки ярусами, на краях красные плоды (еда)."""
    u = env.prop("prickly_pear", B, (0, 0, 0.6), 2.6)
    rnd = random.Random(51)
    pads = []

    def pad(k, c, a, tilt, s):
        u.ellipsoid(f"pad{k}", (0.26 * s, 0.07 * s, 0.32 * s), c, CACTUS if k % 2 == 0 else CACTUS_DARK, "root",
                    rot=(0, tilt, math.degrees(a)), u=12, v=8)
        pads.append((V(c), a, s))

    pad(0, (0, 0, 0.30), 0.0, 0, 1.1)
    k = 1
    for a, tilt in ((0.3, 35), (2.0, -30), (3.6, 25), (5.0, -40)):
        base = V((0.20 * math.cos(a), 0.20 * math.sin(a), 0.62))
        pad(k, base, a + 1.5, tilt, 0.85)
        k += 1
        top = base + V((0.12 * math.cos(a), 0.12 * math.sin(a), 0.40))
        if rnd.random() < 0.7:
            pad(k, top, a + 1.2, -tilt * 0.6, 0.65)
            k += 1
    for j, (c, a, s) in enumerate(pads[1:]):
        for f in range(3):
            q = c + V((0.18 * s * math.cos(a + 1.57) * (f - 1), 0.18 * s * math.sin(a + 1.57) * (f - 1), 0.28 * s))
            u.ellipsoid(f"fruit{j}_{f}", (0.06, 0.06, 0.08), q, FRUIT, "root", u=8, v=6, rough=0.4)
    for j in range(14):
        c, a, s = pads[j % len(pads)]
        q = c + V((rnd.uniform(-0.15, 0.15), rnd.uniform(-0.15, 0.15), rnd.uniform(-0.2, 0.2) * s))
        u.cone(f"spine{j}", q, q + V((rnd.uniform(-0.1, 0.1), rnd.uniform(-0.1, 0.1), 0.06)), 0.008, SPINE, "root", segs=3)
    u.ellipsoid("sand_mound", (0.55, 0.55, 0.07), (0, 0, 0), SAND, "root", u=12, v=6)
    env.finish(u, radius=1.2, closeup_center=(0, 0, 0.6), closeup_scale=1.8, ground=SAND)


env.run({f.__name__: f for f in (mesquite_a, mesquite_b, desert_palm, stump, mountain_a, mountain_b, mountain_c,
                                 prickly_pear)})
