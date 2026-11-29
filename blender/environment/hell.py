r"""Окружение адского биома (Хельхейм, жаркая половина Нараки): обугленные деревья с тлеющими углями, пень,
базальтовые горы с лавовыми трещинами, огненный куст с горящими ягодами (еда).

Запуск: .\blender\run.ps1 blender\environment\hell.py -TimeoutSec 3000   (выборочно: $env:AOT_ONLY = "...")
Результат: godot/assets/models/environment/hell/<модель>/<модель>.glb
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import env
from aot import V

B = "hell"
ASH = "#4a3a36"
CHAR, CHAR_LIGHT = "#2a2220", "#3e322e"
EMBER, LAVA, LAVA_HOT = "!ff6a1a", "!ff4a10", "!ffb040"
BASALT, BASALT_DARK, BASALT_RED = "#3e3438", "#2c2428", "#5e3a34"
THORN, THORN_RED = "#3a2a28", "#6a2a22"


def dead_tree(name, h, seed, branches):
    """Обугленное дерево: чёрный кривой ствол, голые ветви, тлеющие угли в трещинах."""
    u = env.prop(name, B, (0, 0, h * 0.45), h * 1.3)
    rnd = random.Random(seed)
    trunk = [V((0, 0, -0.1)), V((0.12, 0.0, h * 0.25)), V((-0.05, 0.08, h * 0.5)), V((0.06, 0.02, h * 0.68))]
    env.branch_chain(u, "trunk", trunk, 0.24, 0.12, CHAR)
    for k in range(branches):
        a = 2 * math.pi * k / branches + rnd.uniform(-0.4, 0.4)
        d = V((math.cos(a), math.sin(a), 0))
        start = trunk[1 + k % 3]
        p1 = start + d * h * 0.16 + V((0, 0, h * 0.14))
        p2 = p1 + d * h * 0.14 + V((rnd.uniform(-0.3, 0.3), rnd.uniform(-0.3, 0.3), h * 0.12))
        env.branch_chain(u, f"branch{k}_", [start, p1, p2], 0.09, 0.04, CHAR_LIGHT if k % 2 else CHAR)
        u.cone(f"twig{k}", p2, p2 + d * 0.5 + V((0, 0, 0.4)), 0.035, CHAR, "root", segs=4)
    for k in range(7):  # угли в трещинах коры
        t = rnd.uniform(0.1, 0.9)
        seg = int(t * 3)
        p = trunk[seg].lerp(trunk[seg + 1], t * 3 - seg)
        a = rnd.uniform(0, 2 * math.pi)
        r = 0.22 - 0.08 * t
        u.ellipsoid(f"ember{k}", (0.05, 0.05, 0.12), p + V((r * math.cos(a), r * math.sin(a), 0)), EMBER, "root",
                    u=8, v=6)
    u.ellipsoid("ash_mound", (0.6, 0.6, 0.08), (0, 0, 0), ASH, "root", u=12, v=6)
    env.finish(u, radius=h * 0.55, closeup_center=(0, 0, h * 0.5), closeup_scale=h * 0.85, ground=ASH)


def dead_tree_a():
    dead_tree("dead_tree_a", 5.0, 91, 5)


def dead_tree_b():
    dead_tree("dead_tree_b", 3.8, 92, 4)


def stump():
    env.stump("stump", B, bark=CHAR, cut="#5a4038", ring=EMBER, ground=ASH)


BASALT_BANDS = [(0.0, BASALT_DARK), (0.3, BASALT), (0.65, BASALT_RED), (0.88, BASALT_DARK)]


def lava(u, half, h, rnd):
    """Лавовые трещины по склону, светящееся жерло на вершине, лавовая лужа у подножия."""
    for k in range(5):
        a = rnd.uniform(0, 2 * math.pi)
        top = V((half * 0.15 * math.cos(a), half * 0.15 * math.sin(a), h * 0.75))
        bot = V((half * 0.70 * math.cos(a + 0.2), half * 0.70 * math.sin(a + 0.2), 0.3))
        mid = top.lerp(bot, 0.5) * 1.12
        env.branch_chain(u, f"crack{k}_", [top, mid, bot], 0.09, 0.07, LAVA)
    u.ellipsoid("crater_glow", (half * 0.12, half * 0.12, 0.12), (0, 0, h * 0.97), LAVA_HOT, "root", u=12, v=6)
    a = rnd.uniform(0, 2 * math.pi)
    u.ellipsoid("lava_pool", (half * 0.30, half * 0.22, 0.06), (half * 0.95 * math.cos(a), half * 0.95 * math.sin(a), 0.02),
                LAVA, "root", u=14, v=6)


def mountain_a():
    env.mountain("mountain_a", B, 3, 4.6, 1, 101, BASALT_BANDS, boulders=(BASALT, BASALT_RED), ground=ASH, extra=lava)


def mountain_b():
    env.mountain("mountain_b", B, 4, 6.4, 2, 102, BASALT_BANDS, boulders=(BASALT, BASALT_RED), ground=ASH, extra=lava)


def mountain_c():
    env.mountain("mountain_c", B, 5, 8.6, 3, 103, BASALT_BANDS, boulders=(BASALT, BASALT_RED), ground=ASH, extra=lava)


def ember_bush():
    """Огненный куст: колючие тёмно-красные ветки, светящиеся ягоды (еда)."""
    u = env.prop("ember_bush", B, (0, 0, 0.45), 2.4)
    rnd = random.Random(111)
    for k, ((x, y, z), r) in enumerate((((0, 0, 0.32), 0.45), ((0.32, 0.14, 0.24), 0.32), ((-0.30, 0.18, 0.24), 0.34),
                                         ((0.08, -0.32, 0.22), 0.30))):
        u.ellipsoid(f"bush{k}", (r, r, r * 0.8), (x, y, z), THORN if k % 2 == 0 else THORN_RED, "root", u=12, v=8)
    for k in range(18):
        a = rnd.uniform(0, 2 * math.pi)
        base = V((0.3 * math.cos(a), 0.3 * math.sin(a), rnd.uniform(0.2, 0.5)))
        u.cone(f"thorn{k}", base, base + V((0.25 * math.cos(a), 0.25 * math.sin(a), rnd.uniform(0.05, 0.3))), 0.025,
               THORN, "root", segs=4)
    for k in range(20):
        a = rnd.uniform(0, 2 * math.pi)
        p = V((0.42 * math.cos(a), 0.42 * math.sin(a), rnd.uniform(0.2, 0.6)))
        u.ellipsoid(f"berry{k}", (0.045, 0.045, 0.045), p, EMBER if k % 3 else LAVA_HOT, "root", u=8, v=6)
    u.ellipsoid("ash_mound", (0.7, 0.7, 0.07), (0, 0, 0), ASH, "root", u=12, v=6)
    env.finish(u, radius=1.2, closeup_center=(0, 0, 0.35), closeup_scale=1.6, ground=ASH)


env.run({f.__name__: f for f in (dead_tree_a, dead_tree_b, stump, mountain_a, mountain_b, mountain_c, ember_bush)})
