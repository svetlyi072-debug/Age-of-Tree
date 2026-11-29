r"""Окружение джунглей (Бейдзин, Тикаль): сейба с досковидными корнями, лиственное дерево, пальма, пень,
мшистые горы, банан с гроздью (еда).

Запуск: .\blender\run.ps1 blender\environment\jungle.py -TimeoutSec 3000   (выборочно: $env:AOT_ONLY = "...")
Результат: godot/assets/models/environment/jungle/<модель>/<модель>.glb
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import env
from aot import V

B = "jungle"
GROUND = "#5b7a3a"
BARK, BARK_LIGHT = "#6a5a48", "#8a7a64"
GREEN, GREEN_DARK, GREEN_LIGHT, GREEN_DEEP = "#3f7a34", "#2f6029", "#5a9440", "#26502a"
ROCK, ROCK_DARK, MOSS, MOSS_LIGHT = "#757a72", "#5a5f58", "#4e7a36", "#6a9644"
VINE, BANANA, BANANA_STEM = "#3a6a2a", "#e8c83a", "#7a8a3a"


def kapok():
    """Сейба: высокий ствол с досковидными корнями, широкая зонтичная крона."""
    h = 10.0
    u = env.prop("kapok", B, (0, 0, h * 0.5), h * 1.25)
    rnd = random.Random(61)
    env.branch_chain(u, "trunk", [V((0, 0, -0.1)), V((0.05, 0, h * 0.35)), V((0, 0.05, h * 0.7))], 0.38, 0.26, BARK_LIGHT)
    for k in range(5):
        a = 2 * math.pi * k / 5 + 0.3
        d = V((math.cos(a), math.sin(a), 0))
        u.poly(f"buttress{k}", [V((0, 0, 0)), d * 1.2 + V((0, 0, -0.05)), d * 0.25 + V((0, 0, 1.8)),
                                V((0, 0, 1.9)), d * 0.05], [(0, 1, 2, 3)], BARK_LIGHT, "root")
    for k in range(4):
        a = 2 * math.pi * k / 4 + rnd.uniform(-0.3, 0.3)
        d = V((math.cos(a), math.sin(a), 0))
        p = V((0, 0, h * 0.7)) + d * h * 0.22 + V((0, 0, h * 0.12))
        env.branch_chain(u, f"limb{k}_", [V((0, 0, h * 0.65)), p], 0.14, 0.09, BARK)
        env.crown(u, f"crown{k}", (p.x, p.y, p.z + 0.3), (h * 0.22, h * 0.22, h * 0.08), (GREEN, GREEN_DARK, GREEN_LIGHT),
                  rnd, blobs=4, spread=0.6)
    env.crown(u, "crown_top", (0, 0, h * 0.92), (h * 0.24, h * 0.24, h * 0.09), (GREEN_DARK, GREEN), rnd, blobs=5)
    for k in range(3):  # лианы
        a = rnd.uniform(0, 2 * math.pi)
        top = V((h * 0.25 * math.cos(a), h * 0.25 * math.sin(a), h * 0.78))
        env.branch_chain(u, f"vine{k}_", [top, top * 0.92 + V((0, 0, -h * 0.25)), top * 0.85 + V((0, 0, -h * 0.45))],
                         0.03, 0.025, VINE)
    env.finish(u, radius=h * 0.5, closeup_center=(0, 0, h * 0.4), closeup_scale=h * 0.8, ground=GROUND)


def jungle_tree():
    """Лиственное дерево подлеска: ствол и несколько круглых крон."""
    h = 7.0
    u = env.prop("jungle_tree", B, (0, 0, h * 0.5), h * 1.3)
    rnd = random.Random(62)
    env.branch_chain(u, "trunk", [V((0, 0, -0.1)), V((-0.1, 0.05, h * 0.3)), V((0.05, 0, h * 0.55))], 0.22, 0.15, BARK)
    for k, (a, z) in enumerate(((0.4, 0.62), (2.5, 0.70), (4.4, 0.66))):
        d = V((math.cos(a), math.sin(a), 0))
        p = V((0, 0, h * 0.5)) + d * h * 0.16 + V((0, 0, h * (z - 0.5)))
        env.branch_chain(u, f"limb{k}_", [V((0, 0, h * 0.48)), p], 0.10, 0.07, BARK)
        env.crown(u, f"crown{k}", (p.x, p.y, p.z + 0.4), (h * 0.17, h * 0.17, h * 0.13),
                  (GREEN_DARK, GREEN, GREEN_DEEP), rnd, blobs=4, spread=0.55)
    env.crown(u, "crown_top", (0, 0, h * 0.86), (h * 0.18, h * 0.18, h * 0.14), (GREEN, GREEN_LIGHT), rnd, blobs=4)
    for k in range(5):  # папоротники у корней
        a = 2 * math.pi * k / 5
        env.leaf(u, f"fern{k}", (0, 0, 0.05), (math.cos(a), math.sin(a), 0.6), 0.9, 0.3, GREEN_LIGHT, droop=0.6)
    env.finish(u, radius=h * 0.5, closeup_center=(0, 0, h * 0.5), closeup_scale=h * 0.8, ground=GROUND)


def jungle_palm():
    env.palm("jungle_palm", B, 7.0, 63, trunk="#7a6a52", band="#5e4e3a", frond=GREEN, frond_dark=GREEN_DARK,
             fruit="#6a4a22", ground=GROUND)


def stump():
    env.stump("stump", B, bark=BARK, cut="#c9a36e", ring="#a9824f", moss=MOSS, ground=GROUND)


MOSSY = [(0.0, ROCK_DARK), (0.25, ROCK), (0.55, MOSS), (0.8, MOSS_LIGHT)]


def vines(u, half, h, rnd):
    for k in range(6):
        a = rnd.uniform(0, 2 * math.pi)
        top = V((half * 0.35 * math.cos(a), half * 0.35 * math.sin(a), h * 0.6))
        bot = V((half * 0.78 * math.cos(a), half * 0.78 * math.sin(a), 0.2))
        env.branch_chain(u, f"vine{k}_", [top, top.lerp(bot, 0.5) + V((0, 0, 0.3)), bot], 0.06, 0.05, VINE)
    for k in range(5):
        a = rnd.uniform(0, 2 * math.pi)
        c = (half * 0.95 * math.cos(a), half * 0.95 * math.sin(a), 0.25)
        u.ellipsoid(f"bush{k}", (0.6, 0.6, 0.45), c, GREEN if k % 2 else GREEN_DARK, "root", u=10, v=6)


def mountain_a():
    env.mountain("mountain_a", B, 3, 4.6, 1, 71, MOSSY, boulders=(ROCK, ROCK_DARK), boulder_cap=MOSS, ground=GROUND,
                 extra=vines)


def mountain_b():
    env.mountain("mountain_b", B, 4, 6.4, 2, 72, MOSSY, boulders=(ROCK, ROCK_DARK), boulder_cap=MOSS, ground=GROUND,
                 extra=vines)


def mountain_c():
    env.mountain("mountain_c", B, 5, 8.6, 3, 73, MOSSY, boulders=(ROCK, ROCK_DARK), boulder_cap=MOSS, ground=GROUND,
                 extra=vines)


def banana_bush():
    """Банан: несколько ложных стволов, большие листья, жёлтая гроздь (еда)."""
    u = env.prop("banana_bush", B, (0, 0, 1.0), 3.4)
    rnd = random.Random(81)
    for s, (x, y, hh) in enumerate(((0, 0, 1.6), (0.35, 0.2, 1.2), (-0.3, 0.25, 1.0))):
        u.limb(f"stem{s}", (x, y, -0.05), (x, y, hh), 0.09 - 0.015 * s, BANANA_STEM, "root", overlap=0.1, u=10, v=6)
        for k in range(6):
            a = 2 * math.pi * k / 6 + rnd.uniform(-0.3, 0.3) + s
            env.leaf(u, f"leaf{s}_{k}", (x, y, hh - 0.05), (math.cos(a), math.sin(a), 0.35), 1.2 - 0.2 * s, 0.45,
                     GREEN if k % 2 else GREEN_LIGHT, droop=0.55)
    top = V((0.06, -0.12, 1.25))
    u.limb("bunch_stalk", top + V((0, 0, 0.3)), top + V((0.05, -0.15, -0.35)), 0.025, BANANA_STEM, "root", u=6, v=4)
    for r in range(4):
        for k in range(5):
            a = 2 * math.pi * k / 5 + r * 0.6
            c = top + V((0.05, -0.15, -0.05 - 0.08 * r)) + V((0.10 * math.cos(a), 0.10 * math.sin(a), 0))
            u.limb(f"banana{r}_{k}", c, c + V((0.08 * math.cos(a), 0.08 * math.sin(a), 0.12)), 0.022, BANANA, "root",
                   overlap=0.3, u=6, v=4)
    u.ellipsoid("purple_flower", (0.06, 0.06, 0.11), top + V((0.08, -0.18, -0.45)), "#6a2a4a", "root", u=8, v=6)
    env.finish(u, radius=1.4, closeup_center=(0, 0, 1.0), closeup_scale=2.2, ground=GROUND)


env.run({f.__name__: f for f in (kapok, jungle_tree, jungle_palm, stump, mountain_a, mountain_b, mountain_c,
                                 banana_bush)})
