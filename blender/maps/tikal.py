r"""Тикаль (GDD §8): джунгли со сбалансированным (нормальным) количеством всех ресурсов.

350×350 клеток (700×700 м), 4 старта, морской берег и два озера в глубине; рыба у берега и в озёрах.
Нужны модели: blender\environment\jungle.py, snow.py (рыбное место), animals\boar.py, deer.py.
Запуск: .\blender\run.ps1 blender\maps\tikal.py -TimeoutSec 5400
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("tikal", "Тикаль", N, "jungle", seed=5507)
STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
JUNGLE = lambda i, j: "jungle"
PONDS = [(C - 45, C + 20, 11.0), (C + 50, C - 25, 10.0)]


def height(i, j):
    e = edge_dist(i, j, N, 70)
    shore = 26 + 9 * fbm(i * 0.018, j * 0.018, 1, 3)
    land = max(0.9, 1.5 + 1.8 * fbm(i * 0.011, j * 0.011, 2, 4) + 0.35 * fbm(i * 0.07, j * 0.07, 3, 2))
    sea = -1.6 - 5.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 4, shore + 6, e)
    for pi, pj, pr in PONDS:
        h += (-2.6 - h) * smoothstep(pr + 3, pr - 3, math.hypot(i - pi, j - pj))
    for si, sj in STARTS:
        h += (1.5 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.find_shallow()
P.start_kits(JUNGLE)
P.ranges(12, JUNGLE)
P.singles(130, JUNGLE)
P.forests(lambda i, j: max(0.0, fbm(i * 0.022, j * 0.022, 9, 4) + 0.1), JUNGLE, target=9000)
P.bush_patches(34, JUNGLE)
P.herds(18, JUNGLE)
P.fish_all(50, spacing=12)
m.meta.update(liquid="water", sky="#a8c4c8", sun="#fff4dc")

FLOOR, FLOOR_DARK, GRASS, MUD = srgb("#66873f"), srgb("#4e7032"), srgb("#7f9a48"), srgb("#7a6a44")
SAND, WET, BED, DEEP, TRAMPLED = srgb("#c9b483"), srgb("#8a7a58"), srgb("#4b6470"), srgb("#2b4250"), srgb("#8a8456")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return mix(BED, DEEP, smoothstep(-0.3, -5.0, h))
    c = mix(FLOOR, FLOOR_DARK, smoothstep(-0.2, 0.4, fbm(i * 0.05, j * 0.05, 5, 3)))
    c = mix(c, GRASS, 0.6 * smoothstep(0.2, 0.4, fbm(i * 0.03, j * 0.03, 6, 3)))
    if P.kind_at.get((i, j)) == "tree" or P.kind_at.get((i - 1, j - 1)) == "tree":
        c = mix(c, FLOOR_DARK, 0.4)
    if P.d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.6 * smoothstep(9, 5, P.d_start(i, j)))
    return mix(mix(WET, SAND, smoothstep(-0.3, 0.8, h)), c, smoothstep(0.8, 1.25, h))


P.finish(vertex_color, palette={"tree": srgb("#2a5a2e")}, liquids=[("water", "water", -350, 1050, -350, 1050)],
         shots=[("center", (C, C), 170)])
