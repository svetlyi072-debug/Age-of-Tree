r"""Теночтитлан (GDD §8): пустыня, крупное озеро в центре (с островом), горы по краям; мало дерева и ещё меньше еды.

350×350 клеток (700×700 м), 4 старта. Нужны модели: blender\environment\desert.py, snow.py (рыбное место), animals\deer.py.
Запуск: .\blender\run.ps1 blender\maps\tenochtitlan.py -TimeoutSec 5400
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("tenochtitlan", "Теночтитлан", N, "desert", seed=2207)
STARTS = [(70, 70), (280, 70), (70, 280), (280, 280)]
DESERT = lambda i, j: "desert"


def lake_r(i, j):
    a = math.atan2(j - C, i - C)
    return 56 + 8 * fbm(math.cos(a) * 1.5, math.sin(a) * 1.5, 4, 3)


def height(i, j):
    e = edge_dist(i, j, N, 60)
    h = 1.5 + 1.2 * fbm(i * 0.012, j * 0.012, 2, 4) + 0.3 * fbm(i * 0.06, j * 0.06, 3, 2)
    h += 5.5 * smoothstep(38, 4, e)  # гряда по краям
    r, R = math.hypot(i - C, j - C), lake_r(i, j)
    h += (-3.8 - 1.5 * smoothstep(R - 6, 0, r) - h) * smoothstep(R + 5, R - 6, r)
    h += (1.6 - h) * smoothstep(16, 10, r)  # остров посреди озера
    for si, sj in STARTS:
        h += (1.5 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.find_shallow(lo=-3.6, hi=-0.7, accept=lambda i, j: math.hypot(i - C, j - C) < 80)
P.start_kits(DESERT, fish_radius=140)
P.ranges(14, DESERT, accept=lambda i, j: edge_dist(i, j, N, 60) < 42, length=(6, 12))
P.singles(160, DESERT, accept=lambda i, j: edge_dist(i, j, N, 60) < 46)


def tree_prob(i, j):
    r, R = math.hypot(i - C, j - C), lake_r(i, j)
    shore = smoothstep(R + 22, R + 8, r) * smoothstep(R + 2, R + 6, r)
    clumps = max(0.0, fbm(i * 0.03, j * 0.03, 9, 3) - 0.22) * 1.5
    return 0.9 * shore + 0.6 * clumps


P.forests(tree_prob, DESERT, target=2600)
P.bush_patches(14, DESERT)
P.herds(8, DESERT)
P.fish_all(34, spacing=10)
m.meta.update(liquid="water", sky="#c9b89a", sun="#fff0d8")

SAND, DUNE, RED, GRASS = srgb("#d9bf8c"), srgb("#c9ab78"), srgb("#b98258"), srgb("#8c9a58")
WET, BED, DEEP, TRAMPLED = srgb("#a08c6a"), srgb("#5f7d70"), srgb("#3d6466"), srgb("#c7ad7e")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return mix(BED, DEEP, smoothstep(-0.3, -5.0, h))
    c = mix(SAND, DUNE, smoothstep(-0.25, 0.35, fbm(i * 0.04, j * 0.04, 5, 3)))
    c = mix(c, RED, smoothstep(2.6, 5.5, h))
    r, R = math.hypot(i - C, j - C), lake_r(i, j)
    c = mix(c, GRASS, 0.55 * smoothstep(R + 18, R + 4, r))
    if P.d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.5 * smoothstep(9, 5, P.d_start(i, j)))
    return mix(mix(WET, SAND, smoothstep(-0.3, 0.8, h)), c, smoothstep(0.8, 1.25, h))


P.finish(vertex_color, palette={"tree": srgb("#6f7f3e")}, liquids=[("lake", "water", 200, 500, 200, 500)],
         shots=[("lake", (C + 50, C + 10), 170)])
