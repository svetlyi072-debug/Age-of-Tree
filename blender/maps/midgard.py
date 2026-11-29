r"""Мидгард (GDD §8): снежная карта с большим количеством гор и лесов, по краям вода с источниками рыбы.

350×350 клеток по 2 м (700×700 м), 4 стартовых места по углам. Сначала нужны модели ресурсов:
    .\blender\run.ps1 blender\environment\snow.py -TimeoutSec 3000
    .\blender\run.ps1 blender\animals\reindeer.py
Запуск карты:
    .\blender\run.ps1 blender\maps\midgard.py -TimeoutSec 3600
Результат: godot/assets/maps/midgard/ (midgard.glb, midgard.json, midgard_height.bin, minimap.png),
превью в blender/renders/maps/midgard/, сцена со всеми ресурсами в blender/models/maps/midgard.blend.
"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "lib"))
import maps
from maps import FREE, fbm, mix, smoothstep, srgb

N = 350
m = maps.Map("midgard", "Мидгард", N, "snow", seed=1207)
rnd = m.rnd
ENV = "res://assets/models/environment/snow/"
for name in ("spruce_a", "spruce_b", "spruce_c", "stump", "mountain_a", "mountain_b", "mountain_c", "berry_bush",
             "fish_spot"):
    m.model(name, f"{ENV}{name}/{name}.glb")
m.model("reindeer", "res://assets/models/animals/reindeer/reindeer.glb")

STARTS = [(62, 62), (288, 62), (62, 288), (288, 288)]
R_CORNER = 70  # скругление углов береговой линии, в клетках


# ====================================================================== рельеф
def edge_dist(i, j):
    """Расстояние (в клетках) от края карты вглубь; углы скруглены."""
    hx = abs(i - N / 2) - (N / 2 - R_CORNER)
    hy = abs(j - N / 2) - (N / 2 - R_CORNER)
    outside = math.hypot(max(hx, 0.0), max(hy, 0.0))
    inside = min(max(hx, hy), 0.0)
    return R_CORNER - (outside + inside)


def height(i, j):
    e = edge_dist(i, j)
    shore = 26 + 9 * fbm(i * 0.018, j * 0.018, 1, 3)
    land = max(0.8, 1.5 + 1.8 * fbm(i * 0.011, j * 0.011, 2, 4) + 0.35 * fbm(i * 0.07, j * 0.07, 3, 2))
    sea = -1.6 - 5.0 * smoothstep(shore, 0, e)
    h = sea + (land - sea) * smoothstep(shore - 4, shore + 6, e)
    for si, sj in STARTS:  # ровные поляны под стартовую базу
        w = smoothstep(18, 11, math.hypot(i - si, j - sj))
        if w > 0:
            h += (1.5 - h) * w
    return h


m.set_heights(height)

# ====================================================================== расстановка
kind_at = {}  # клетка -> тип ресурса (для цвета снега под лесом и миникарты)
SIZE = {"mountain_a": 3, "mountain_b": 4, "mountain_c": 5}
MOUNTAINS = ["mountain_a"] * 45 + ["mountain_b"] * 35 + ["mountain_c"] * 20
SPRUCES = ["spruce_a"] * 50 + ["spruce_b"] * 30 + ["spruce_c"] * 20


def d_start(i, j):
    return min(math.hypot(i - si, j - sj) for si, sj in STARTS)


def mountain(i0, j0, variant, min_start=0.0):
    size = SIZE[variant]
    if min_start and d_start(i0 + size / 2, j0 + size / 2) < min_start:
        return False
    if not m.can_place(i0, j0, size, min_h=0.9):
        return False
    m.add("mountain", variant, i0, j0, size, floor="min", sink=0.15)
    m.keep_clear_ring(i0, j0, size)  # проход вокруг горы для добытчиков
    for c in m.area(i0, j0, size):
        kind_at[c] = "mountain"
    return True


def tree(i, j):
    if not m.can_place(i, j, 1, min_h=0.9):
        return False
    m.add("tree", rnd.choice(SPRUCES), i, j, 1, scale=rnd.uniform(0.85, 1.15), jitter=0.3)
    kind_at[(i, j)] = "tree"
    return True


def bush(i, j):
    if not m.can_place(i, j, 1, min_h=0.9):
        return False
    m.add("bush", "berry_bush", i, j, 1, scale=rnd.uniform(0.85, 1.2), jitter=0.25)
    kind_at[(i, j)] = "bush"
    return True


def patch(fn, ci, cj, radius, count=None, density=None):
    """Пятно ресурсов: либо count штук в радиусе, либо каждая клетка круга с вероятностью density."""
    placed = 0
    if density is not None:
        for j in range(int(cj - radius), int(cj + radius) + 1):
            for i in range(int(ci - radius), int(ci + radius) + 1):
                d = math.hypot(i - ci, j - cj)
                if d <= radius and rnd.random() < density * (1.0 - 0.4 * d / radius):
                    placed += fn(i, j)
        return placed
    for _ in range(count * 8):
        if placed >= count:
            break
        a, d = rnd.uniform(0, 2 * math.pi), rnd.uniform(0, radius)
        placed += fn(int(ci + d * math.cos(a)), int(cj + d * math.sin(a)))
    return placed


def herd(ci, cj, count):
    placed = 0
    for _ in range(count * 10):
        if placed >= count:
            break
        i, j = int(ci + rnd.uniform(-3, 3)), int(cj + rnd.uniform(-3, 3))
        if m.can_place(i, j, 1, min_h=0.9):  # животные ходят, клетку не занимают
            m.add("animal", "reindeer", i, j, 1, mark=False, sink=0.0)
            placed += 1
    return placed


shallow = [(i, j) for j in range(N) for i in range(N) if -3.2 < m.cell_h(i, j) < -0.7]
fish_cells = []


def fish(i, j, spacing):
    if m.get(i, j) != FREE or any(math.hypot(i - a, j - b) < spacing for a, b in fish_cells):
        return False
    m.add("fish", "fish_spot", i, j, 1, floor="water", sink=0.0)
    fish_cells.append((i, j))
    kind_at[(i, j)] = "fish"
    return True


# --- старты: у каждого одинаковый набор ресурсов рядом
for si, sj in STARTS:
    m.add_start(si, sj)
    m.reserve_disc(si, sj, 10)
for si, sj in STARTS:
    base = math.atan2(N / 2 - sj, N / 2 - si)  # направление к центру карты
    for variant, da in (("mountain_b", -0.65), ("mountain_a", 0.75)):
        for _ in range(60):
            a, d = base + da + rnd.uniform(-0.25, 0.25), rnd.uniform(16, 21)
            s = SIZE[variant]
            if mountain(int(si + d * math.cos(a) - s / 2), int(sj + d * math.sin(a) - s / 2), variant):
                break
        else:
            raise RuntimeError(f"не удалось поставить гору у старта {si, sj}")
    a = base + 1.75
    patch(tree, si + 17 * math.cos(a), sj + 17 * math.sin(a), 7, density=0.8)
    a = base - 1.75
    patch(tree, si + 19 * math.cos(a), sj + 19 * math.sin(a), 5, density=0.8)
    a = base + math.pi
    if patch(bush, si + 13 * math.cos(a), sj + 13 * math.sin(a), 2.5, count=6) < 6:
        raise RuntimeError(f"мало кустов у старта {si, sj}")
    a = base - 0.05
    herd(si + 23 * math.cos(a), sj + 23 * math.sin(a), 4)
    near = sorted(shallow, key=lambda c: math.hypot(c[0] - si, c[1] - sj))
    got = 0
    for c in near:
        got += fish(*c, spacing=6)
        if got == 2:
            break

# --- горные хребты и одиночные горы
for _ in range(18):
    for _ in range(200):
        i, j = rnd.randrange(40, N - 40), rnd.randrange(40, N - 40)
        if d_start(i, j) > 34 and m.is_land(i, j, 0.9):
            break
    heading = rnd.uniform(0, 2 * math.pi)
    for _ in range(rnd.randint(5, 11)):
        v = rnd.choice(MOUNTAINS)
        s = SIZE[v]
        mountain(int(i - s / 2), int(j - s / 2), v, min_start=26)
        if rnd.random() < 0.4:  # хребет в два ряда
            side = heading + math.pi / 2 * rnd.choice((-1, 1))
            v2 = rnd.choice(MOUNTAINS)
            mountain(int(i + (s + 1.5) * math.cos(side) - SIZE[v2] / 2), int(j + (s + 1.5) * math.sin(side) - SIZE[v2] / 2),
                     v2, min_start=26)
        step = s + rnd.uniform(1.5, 3.5)
        i, j = i + step * math.cos(heading), j + step * math.sin(heading)
        heading += rnd.uniform(-0.5, 0.5)
for _ in range(400):
    v = rnd.choice(MOUNTAINS)
    mountain(rnd.randrange(30, N - 30), rnd.randrange(30, N - 30), v, min_start=26)
    if sum(1 for e in m.entities if e["type"] == "mountain") >= 170:
        break

# --- леса по шуму: густые ельники с полянами и просеками
for j in range(N):
    for i in range(N):
        if m.get(i, j) != FREE or d_start(i, j) < 13:
            continue
        f = fbm(i * 0.022, j * 0.022, 9, 4) + 0.25 * fbm(i * 0.09, j * 0.09, 10, 2)
        p = max(0.0, min(0.78, (f - 0.08) * 3.4))
        if p > 0 and rnd.random() < p:
            tree(i, j)

# --- ягоды, олени, рыба по всей карте
for _ in range(34):
    for _ in range(100):
        i, j = rnd.randrange(30, N - 30), rnd.randrange(30, N - 30)
        if d_start(i, j) > 24 and m.can_place(i, j, 1, 0.9):
            patch(bush, i, j, 3, count=rnd.randint(4, 7))
            break
for _ in range(18):
    for _ in range(100):
        i, j = rnd.randrange(30, N - 30), rnd.randrange(30, N - 30)
        if d_start(i, j) > 30 and m.can_place(i, j, 1, 0.9):
            herd(i, j, rnd.randint(3, 5))
            break
pool = shallow[:]
rnd.shuffle(pool)
for c in pool:
    if len(fish_cells) >= 60:
        break
    fish(*c, spacing=13)

# ====================================================================== цвета рельефа
SNOW, SNOW_BLUE, TUNDRA = srgb("#e9eef4"), srgb("#d2dde9"), srgb("#93a08a")
GRAVEL, WET, SEABED, DEEP = srgb("#78736b"), srgb("#5a5752"), srgb("#4b6470"), srgb("#2b4250")
TRAMPLED, FOREST_SNOW = srgb("#cdd3d9"), srgb("#d8e0ea")


def vertex_color(i, j):
    h = m.h[j][i]
    if h < -0.3:
        return mix(SEABED, DEEP, smoothstep(-0.3, -5.0, h))
    c = mix(SNOW, SNOW_BLUE, smoothstep(-0.2, 0.45, fbm(i * 0.05, j * 0.05, 5, 3)))
    tn = fbm(i * 0.03, j * 0.03, 6, 3)
    if tn > 0.30:  # выдутые ветром проплешины тундры
        c = mix(c, TUNDRA, smoothstep(0.30, 0.45, tn) * 0.65)
    forest = sum(kind_at.get((i + di, j + dj)) == "tree" for di in (-1, 0) for dj in (-1, 0))
    if forest:
        c = mix(c, FOREST_SNOW, 0.25 * forest)
    if d_start(i, j) < 9:
        c = mix(c, TRAMPLED, 0.5 * smoothstep(9, 5, d_start(i, j)))
    shore = mix(WET, GRAVEL, smoothstep(-0.3, 0.8, h))
    return mix(shore, c, smoothstep(0.8, 1.25, h))


MINI = {"tree": srgb("#2f5a42"), "mountain": srgb("#6f737b"), "bush": srgb("#b0405a"), "fish": srgb("#d8ecf6")}


def minimap_color(i, j):
    k = kind_at.get((i, j))
    if k:
        return MINI[k]
    return mix(vertex_color(i, j), vertex_color(i + 1, j + 1), 0.5)


m.build_terrain(vertex_color)
m.build_water(color="#3d6f8c", alpha=0.82)

# --- льдины в открытом море (декор, не ресурс)
floes = 0
for _ in range(2000):
    if floes >= 55:
        break
    i, j = rnd.randrange(2, N - 2), rnd.randrange(2, N - 2)
    if m.cell_h(i, j) > -3.6 or any(math.hypot(i - a, j - b) < 5 for a, b in fish_cells):
        continue
    r = rnd.uniform(1.2, 4.5)
    k = rnd.randint(6, 9)
    cx, cy = i * maps.CELL + 1, -(j * maps.CELL + 1)
    top, bot = [], []
    for q in range(k):
        a = 2 * math.pi * q / k + rnd.uniform(-0.2, 0.2)
        rr = r * rnd.uniform(0.7, 1.1)
        top.append((cx + rr * math.cos(a), cy + rr * math.sin(a), rnd.uniform(0.18, 0.32)))
        bot.append((cx + rr * 0.85 * math.cos(a), cy + rr * 0.85 * math.sin(a), -0.5))
    faces = [tuple(range(k)), tuple(reversed(range(k, 2 * k)))]
    faces += [(q, k + q, k + (q + 1) % k, (q + 1) % k) for q in range(k)]
    m.decor_poly(f"ice_floe{floes}", top + bot, faces, "#e8f2f8" if floes % 3 else "#cfe3ee", rough=0.3)
    floes += 1

m.export(minimap_color)

# ====================================================================== превью
m.place_preview()
m.setup_render()
m.shoot("top", (N / 2, N / 2), 0, 89.9, N * maps.CELL * 1.02, res=(2000, 2000), samples=16)
m.shoot("overview", (N / 2, N / 2 + 10), 25, 40, 1000, res=(2000, 1250), samples=16)
si, sj = STARTS[2]
m.shoot("start_sw", (si + 4, sj - 4), 45, 40, 110, res=(1600, 1000), samples=32)
m.shoot("forest_mountains", (N / 2, N / 2), 45, 38, 160, res=(1600, 1000), samples=32)
m.save_blend()
