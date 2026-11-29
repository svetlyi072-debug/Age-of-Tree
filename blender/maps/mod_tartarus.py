r"""Тартар — римский ад, карта тестового мода «Римляне» (не входит в игру, собирается в папку мода).

350×350 клеток (700×700 м), 4 старта. Вокруг лавовое море, середину кольцом обходит огненная река Флегетон,
внутри кольца — крепость Дит: много гор. Пепел с лиловым отливом, мёртвые деревья, огненные кусты, адские кабаны.
Воды нет (порт не построить). Мосты через Флегетон — четыре перешейка по диагоналям.
Запуск (файлы — в mods_src\romans\):
  $env:AOT_MAP_OUT = "D:\Age_of_Tree\mods_src\romans"; .\blender\run.ps1 blender\maps\mod_tartarus.py -TimeoutSec 5400
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("tartarus", "Тартар", N, "hell", seed=666)
STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
HELL = lambda i, j: "hell"
RING_R = 62


def height(i, j):
    e = edge_dist(i, j, N, 70)
    shore = 24 + 8 * fbm(i * 0.018, j * 0.018, 1, 3)
    land = max(0.9, 1.5 + 2.2 * fbm(i * 0.014, j * 0.014, 2, 4) + 0.45 * fbm(i * 0.07, j * 0.07, 3, 2))
    sea = -1.6 - 4.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 4, shore + 6, e)
    # Флегетон: кольцо лавы вокруг середины, с четырьмя перешейками по диагоналям
    r = math.hypot(i - C, j - C)
    a = math.atan2(j - C, i - C)
    bridge = min(abs(math.remainder(a - math.pi / 4, math.pi / 2)) * r, 99)
    river = smoothstep(7.0, 3.5, abs(r - RING_R - 4 * fbm(a * 2, 0.5, 4, 2))) * smoothstep(5, 9, bridge)
    h += (-1.8 - h) * river
    # Дит в середине — приподнят
    h += 1.2 * smoothstep(RING_R - 10, RING_R - 30, r)
    for si, sj in STARTS:
        h += (1.6 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.start_kits(HELL)
P.ranges(14, HELL, length=(6, 12))
P.ranges(10, HELL, length=(4, 8), accept=lambda i, j: math.hypot(i - C, j - C) < RING_R - 12)
P.singles(200, HELL)
P.forests(lambda i, j: max(0.0, fbm(i * 0.025, j * 0.025, 9, 3) - 0.1), HELL, target=2400)
P.bush_patches(28, HELL)
P.herds(18, HELL)
m.meta.update(liquid="lava", sky="#2a1830", sun="#ff9a70")

ASH, ASH_LIGHT, PURPLE, BLACK = srgb("#433a48"), srgb("#5a4e5e"), srgb("#5e3450"), srgb("#231c26")
SCORCH, GLOW_BED, TRAMPLED = srgb("#8a2e1e"), srgb("#ff5a14"), srgb("#5a4c56")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return GLOW_BED
    c = mix(ASH, ASH_LIGHT, smoothstep(-0.2, 0.4, fbm(i * 0.05, j * 0.05, 5, 3)))
    c = mix(c, PURPLE, 0.7 * smoothstep(0.2, 0.45, fbm(i * 0.03, j * 0.03, 6, 3)))
    c = mix(c, BLACK, 0.6 * smoothstep(0.3, 0.5, fbm(i * 0.08, j * 0.08, 7, 2)))
    if P.d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.5 * smoothstep(9, 5, P.d_start(i, j)))
    return mix(mix(GLOW_BED, SCORCH, smoothstep(-0.3, 0.6, h)), c, smoothstep(0.7, 1.3, h))


P.finish(vertex_color, palette={"tree": srgb("#1a1418"), "bush": srgb("#ff6a1a")},
         liquids=[("lava", "lava", -350, 1050, -350, 1050)], shots=[("dis", (C, C), 170)])
