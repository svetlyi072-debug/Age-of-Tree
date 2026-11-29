r"""Бейдзин (GDD §8): джунгли с небольшими рыбными озёрами, обилие дерева и еды, мало гор.

350×350 клеток (700×700 м), 4 старта, узкий болотистый берег. Рыба только в озёрах.
Нужны модели: blender\environment\jungle.py, snow.py (рыбное место), animals\boar.py, deer.py.
Запуск: .\blender\run.ps1 blender\maps\beidzin.py -TimeoutSec 5400
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("beidzin", "Бейдзин", N, "jungle", seed=3307)
STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
JUNGLE = lambda i, j: "jungle"

# озёра: по одному у каждого старта и несколько в глубине карты
rr = random.Random(33)
PONDS = []
for si, sj in STARTS:
    a = math.atan2(C - sj, C - si) + 0.35
    PONDS.append((si + 34 * math.cos(a), sj + 34 * math.sin(a), 7.0))
while len(PONDS) < 11:
    i, j = rr.uniform(60, N - 60), rr.uniform(60, N - 60)
    if min(math.hypot(i - a, j - b) for a, b in STARTS) > 45 and all(math.hypot(i - a, j - b) > 40 for a, b, _ in PONDS):
        PONDS.append((i, j, rr.uniform(8, 12)))


def height(i, j):
    e = edge_dist(i, j, N, 60)
    shore = 14 + 4 * fbm(i * 0.02, j * 0.02, 1, 3)
    land = max(0.9, 1.5 + 1.4 * fbm(i * 0.012, j * 0.012, 2, 4) + 0.3 * fbm(i * 0.07, j * 0.07, 3, 2))
    sea = -1.4 - 4.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 3, shore + 4, e)
    for pi, pj, pr in PONDS:
        h += (-2.6 - h) * smoothstep(pr + 3, pr - 3, math.hypot(i - pi, j - pj))
    for si, sj in STARTS:
        h += (1.5 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.find_shallow(lo=-3.0, hi=-0.6, accept=lambda i, j: edge_dist(i, j, N, 60) > 26)
P.start_kits(JUNGLE)
P.ranges(4, JUNGLE, length=(3, 6))
P.singles(45, JUNGLE)


def tree_prob(i, j):
    e = edge_dist(i, j, N, 60)
    return max(0.0, min(1.0, 0.35 + 1.2 * fbm(i * 0.02, j * 0.02, 9, 4))) + 0.6 * smoothstep(40, 22, e)


P.forests(tree_prob, JUNGLE, target=15000)
P.bush_patches(50, JUNGLE)
P.herds(26, JUNGLE)
P.fish_all(40, spacing=7)
m.meta.update(liquid="water", sky="#a8c0b0", sun="#fff4dc")

FLOOR, FLOOR_DARK, MUD, SHORE = srgb("#5e7d3c"), srgb("#486a30"), srgb("#7a6a44"), srgb("#6e6448")
BED, DEEP, TRAMPLED = srgb("#4a5a40"), srgb("#33493a"), srgb("#7d7a4e")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return mix(BED, DEEP, smoothstep(-0.3, -4.0, h))
    c = mix(FLOOR, FLOOR_DARK, smoothstep(-0.2, 0.4, fbm(i * 0.05, j * 0.05, 5, 3)))
    c = mix(c, MUD, 0.6 * smoothstep(0.3, 0.45, fbm(i * 0.03, j * 0.03, 6, 3)))
    if P.kind_at.get((i, j)) == "tree" or P.kind_at.get((i - 1, j - 1)) == "tree":
        c = mix(c, FLOOR_DARK, 0.4)
    if P.d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.6 * smoothstep(9, 5, P.d_start(i, j)))
    return mix(mix(SHORE, MUD, smoothstep(-0.3, 0.8, h)), c, smoothstep(0.8, 1.25, h))


P.finish(vertex_color, palette={"tree": srgb("#24502a")}, liquids=[("water", "water", -350, 1050, -350, 1050)],
         shots=[("jungle", (C, C), 160)])
