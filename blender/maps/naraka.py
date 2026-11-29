r"""Нарака (GDD §8): адская карта из двух равных половин — жаркой (много животных и гор) на западе
и ледяной (много деревьев и гор) на востоке. Между ними горный хребет с тремя проходами.

350×350 клеток (700×700 м), 4 старта: два на жаркой половине, два на ледяной. Вокруг жаркой половины лава,
вокруг ледяной вода с рыбой.
Нужны модели: blender\environment\hell.py, snow.py, animals\boar.py (адский кабан), reindeer.py.
Запуск: .\blender\run.ps1 blender\maps\naraka.py -TimeoutSec 5400
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("naraka", "Нарака", N, "hell+snow", seed=6607)
STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
PASSES = (N * 0.25, N * 0.5, N * 0.75)
biome_at = lambda i, j: "hell" if i < C else "snow"
HOT = lambda i, j: i < C - 6
ICE = lambda i, j: i > C + 6


def height(i, j):
    e = edge_dist(i, j, N, 70)
    shore = 26 + 9 * fbm(i * 0.018, j * 0.018, 1, 3)
    rough = 2.2 if i < C else 1.6
    land = max(0.9, 1.5 + rough * fbm(i * 0.012, j * 0.012, 2, 4) + 0.4 * fbm(i * 0.07, j * 0.07, 3, 2))
    land += 2.5 * smoothstep(8, 2, abs(i - C)) * min(smoothstep(6, 12, abs(j - p)) for p in PASSES)  # хребет-граница
    sea = -1.6 - 5.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 4, shore + 6, e)
    for si, sj in STARTS:
        h += (1.5 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.find_shallow(accept=lambda i, j: i > C + 4)  # рыба только в воде ледяной половины
P.start_kits(biome_at)
# граница половин: цепь гор с тремя проходами
for j in range(30, N - 30, 6):
    if min(abs(j - p) for p in PASSES) > 9:
        model = P.mountain_model(biome_at(C - 3 + (j // 6) % 2 * 4, j), "b")
        P.mountain(C - 2, j, model)
P.ranges(9, biome_at, accept=HOT)
P.ranges(9, biome_at, accept=ICE)
P.singles(200, biome_at)


def tree_prob(i, j):
    f = fbm(i * 0.022, j * 0.022, 9, 4)
    return max(0.0, f + 0.15) if i > C else max(0.0, f - 0.2) * 0.4


P.forests(tree_prob, biome_at, target=7500)
P.bush_patches(14, biome_at, accept=HOT)
P.bush_patches(10, biome_at, accept=ICE)
P.herds(22, biome_at, accept=HOT)
P.herds(6, biome_at, accept=ICE)
P.fish_all(30, spacing=12)
m.meta.update(liquid="lava+water", sky="#6a5a6a", sun="#ffe0c8")

ASH, ASH_LIGHT, RED, SCORCH, GLOW = srgb("#4e3e3a"), srgb("#64504a"), srgb("#7a3e30"), srgb("#8a3a1e"), srgb("#ff6a1a")
SNOW, SNOW_BLUE, TUNDRA = srgb("#e9eef4"), srgb("#d2dde9"), srgb("#93a08a")
GRAVEL, WET, SEABED, DEEP = srgb("#78736b"), srgb("#5a5752"), srgb("#4b6470"), srgb("#2b4250")


def hot_color(i, j, h):
    if h < -0.3:
        return GLOW
    c = mix(ASH, ASH_LIGHT, smoothstep(-0.2, 0.4, fbm(i * 0.05, j * 0.05, 5, 3)))
    c = mix(c, RED, 0.7 * smoothstep(0.25, 0.45, fbm(i * 0.03, j * 0.03, 6, 3)))
    return mix(mix(GLOW, SCORCH, smoothstep(-0.3, 0.6, h)), c, smoothstep(0.7, 1.3, h))


def ice_color(i, j, h):
    if h < -0.3:
        return mix(SEABED, DEEP, smoothstep(-0.3, -5.0, h))
    c = mix(SNOW, SNOW_BLUE, smoothstep(-0.2, 0.45, fbm(i * 0.05, j * 0.05, 5, 3)))
    c = mix(c, TUNDRA, 0.65 * smoothstep(0.30, 0.45, fbm(i * 0.03, j * 0.03, 6, 3)))
    return mix(mix(WET, GRAVEL, smoothstep(-0.3, 0.8, h)), c, smoothstep(0.8, 1.25, h))


def vertex_color(i, j):
    h = m.h[j][i]
    t = smoothstep(C - 4, C + 4, i + 2.5 * fbm(i * 0.1, j * 0.1, 8, 2))
    return mix(hot_color(i, j, h), ice_color(i, j, h), t)


P.finish(vertex_color, palette={"tree": srgb("#2f5a42")},
         liquids=[("lava", "lava", -350, 350, -350, 1050), ("water", "water", 350, 1050, -350, 1050)],
         shots=[("border", (C, C), 200)])
