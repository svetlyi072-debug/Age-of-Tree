r"""Рим — карта тестового мода «Римляне» (не входит в игру, собирается в папку мода).

350×350 клеток (700×700 м), 4 старта. Средиземноморье: на западе море, через карту с севера на юг петляет Тибр
(рыба в реке и у берега; три брода — на севере, в середине и на юге), восточнее реки — семь холмов. Кипарисы (ели) рощами, оливы (мескит) и пинии (пальмы)
вперемешку, виноград (ягодные кусты), кабаны и олени, горы — охристый камень.
Запуск (файлы — в mods_src\romans\):
  $env:AOT_MAP_OUT = "D:\Age_of_Tree\mods_src\romans"; .\blender\run.ps1 blender\maps\mod_rome.py -TimeoutSec 5400
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import Placer, edge_dist, fbm, mix, smoothstep, srgb

N, C = 350, 175
m = maps.Map("rome", "Рим", N, "desert", seed=753)
STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
FORDS = [70, 178, 284]
HILLS = [(C + 28, C - 40), (C + 52, C - 18), (C + 30, C + 2), (C + 58, C + 22), (C + 24, C + 34), (C + 50, C + 52), (C + 10, C - 12)]


def river_i(j):
    """Ось Тибра: петляет с севера на юг через середину карты."""
    return C - 18 + 26 * math.sin(j * 0.021) + 9 * math.sin(j * 0.057 + 1.3)


def height(i, j):
    # море только на западе (берег — плавная кривая), с других сторон — суша до края
    west = i + 10 * fbm(j * 0.02, 0.3, 1, 3)
    e = min(edge_dist(i, j, N, 70) + 40, west)
    shore = 26
    land = max(0.9, 1.4 + 1.4 * fbm(i * 0.012, j * 0.012, 2, 4) + 0.3 * fbm(i * 0.07, j * 0.07, 3, 2))
    for hi, hj in HILLS:
        land += 3.2 * smoothstep(16, 4, math.hypot(i - hi, j - hj))
    sea = -1.6 - 5.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 4, shore + 6, e)
    d = abs(i - river_i(j))
    # три брода (мелко, можно перейти пешком): на севере, в середине и на юге
    ford = max(smoothstep(9, 4, abs(j - fj)) for fj in FORDS)
    h += (-2.4 - h) * smoothstep(6.5, 3.0, d) * (1.0 - ford)
    for si, sj in STARTS:
        h += (1.5 - h) * smoothstep(18, 11, math.hypot(i - si, j - sj))
    return h


m.set_heights(height)
P = Placer(m, STARTS)
P.find_shallow()
TREES = lambda i, j: "snow" if fbm(i * 0.03, j * 0.03, 21, 3) > 0.15 else "desert"  # кипарисы рощами, оливы и пинии
STONE = lambda i, j: "desert"
GRAPES = lambda i, j: "snow"
GAME = lambda i, j: "jungle"
P.start_kits(STONE)
P.ranges(10, STONE)
P.singles(120, STONE)
P.forests(lambda i, j: max(0.0, fbm(i * 0.022, j * 0.022, 9, 4) + 0.02), TREES, target=6500)
P.bush_patches(34, GRAPES)
P.herds(18, GAME)
P.fish_all(46, spacing=12)
m.meta.update(liquid="water", sky="#b4cde0", sun="#fff2d6")

GRASS, GRASS_DRY, OCHRE, TERRA = srgb("#7d8c46"), srgb("#a49a5a"), srgb("#b08a52"), srgb("#9a6a44")
SAND, WET, BED, DEEP, TRAMPLED = srgb("#d2bf8c"), srgb("#8f7f5c"), srgb("#4d6a72"), srgb("#2c4a58"), srgb("#a8946a")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return mix(BED, DEEP, smoothstep(-0.3, -5.0, h))
    c = mix(GRASS, GRASS_DRY, smoothstep(-0.2, 0.4, fbm(i * 0.04, j * 0.04, 5, 3)))
    c = mix(c, OCHRE, 0.55 * smoothstep(0.2, 0.45, fbm(i * 0.03, j * 0.03, 6, 3)))
    c = mix(c, TERRA, 0.5 * smoothstep(2.6, 4.2, h))  # холмы — красноватая земля
    if P.d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.6 * smoothstep(9, 5, P.d_start(i, j)))
    return mix(mix(WET, SAND, smoothstep(-0.3, 0.8, h)), c, smoothstep(0.8, 1.25, h))


P.finish(vertex_color, palette={"tree": srgb("#3e5a2c")}, liquids=[("water", "water", -350, 1050, -350, 1050)],
         shots=[("tiber", (C, C), 170)])
