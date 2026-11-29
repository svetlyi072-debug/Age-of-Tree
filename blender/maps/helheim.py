r"""Хельхейм (GDD §8): жаркая адская карта — еды средне, гор много, деревьев мало.

350×350 клеток (700×700 м), 4 старта. Вокруг лавовое море, внутри лавовые озёра; воды и рыбы нет (порт не построить).
Нужны модели: blender\environment\hell.py, animals\boar.py (адский кабан).
Запуск: .\blender\run.ps1 blender\maps\helheim.py -TimeoutSec 5400
"""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("helheim", "Хельхейм", N, "hell", seed=4407)
STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
HELL = lambda i, j: "hell"

rr = random.Random(44)
POOLS = []
while len(POOLS) < 7:
    i, j = rr.uniform(60, N - 60), rr.uniform(60, N - 60)
    if min(math.hypot(i - a, j - b) for a, b in STARTS) > 45 and all(math.hypot(i - a, j - b) > 45 for a, b, _ in POOLS):
        POOLS.append((i, j, rr.uniform(6, 10)))


def height(i, j):
    e = edge_dist(i, j, N, 70)
    shore = 26 + 9 * fbm(i * 0.018, j * 0.018, 1, 3)
    land = max(0.9, 1.6 + 2.4 * fbm(i * 0.013, j * 0.013, 2, 4) + 0.45 * fbm(i * 0.07, j * 0.07, 3, 2))
    sea = -1.6 - 4.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 4, shore + 6, e)
    for pi, pj, pr in POOLS:
        h += (-1.8 - h) * smoothstep(pr + 3, pr - 2, math.hypot(i - pi, j - pj))
    for si, sj in STARTS:
        h += (1.6 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.start_kits(HELL)
P.ranges(24, HELL, length=(6, 12))
P.singles(230, HELL)
P.forests(lambda i, j: max(0.0, fbm(i * 0.025, j * 0.025, 9, 3) - 0.15), HELL, target=1500)
P.bush_patches(26, HELL)
P.herds(16, HELL)
m.meta.update(liquid="lava", sky="#3a2222", sun="#ffb080")

ASH, ASH_LIGHT, RED, BLACK = srgb("#4e3e3a"), srgb("#64504a"), srgb("#7a3e30"), srgb("#2e2422")
SCORCH, GLOW_BED, TRAMPLED = srgb("#8a3a1e"), srgb("#ff6a1a"), srgb("#5a4a44")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return GLOW_BED
    c = mix(ASH, ASH_LIGHT, smoothstep(-0.2, 0.4, fbm(i * 0.05, j * 0.05, 5, 3)))
    c = mix(c, RED, 0.7 * smoothstep(0.25, 0.45, fbm(i * 0.03, j * 0.03, 6, 3)))
    c = mix(c, BLACK, 0.6 * smoothstep(0.3, 0.5, fbm(i * 0.08, j * 0.08, 7, 2)))
    if P.d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.5 * smoothstep(9, 5, P.d_start(i, j)))
    return mix(mix(GLOW_BED, SCORCH, smoothstep(-0.3, 0.6, h)), c, smoothstep(0.7, 1.3, h))


P.finish(vertex_color, palette={"tree": srgb("#1e1616"), "bush": srgb("#ff6a1a")},
         liquids=[("lava", "lava", -350, 1050, -350, 1050)], shots=[("mountains", (C, C), 170)])
