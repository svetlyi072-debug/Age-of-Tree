r"""Общее для моделей окружения (ресурсы карт): заготовка модели, рендер, скалы, деревья, кусты.

Модель окружения — Unit с одной костью root, GLB в godot/assets/models/environment/<биом>/<модель>/.
Цвет "!rrggbb" светится (см. aot.Unit.mat): лава, угли.
"""
import math
import os
import random

import bpy

import aot
from aot import V


def prop(name, biome, view_center, view_scale, rig=True):
    u = aot.Unit(name, "environment")
    u.out = aot.REPO / "blender" / "renders" / "environment" / biome / name
    u.glb = aot.REPO / "godot" / "assets" / "models" / "environment" / biome / name / f"{name}.glb"
    u.blend = aot.REPO / "blender" / "models" / "environment" / f"{biome}_{name}.blend"
    u.view_center, u.view_scale = V(view_center), view_scale
    if rig:
        u.single_bone_rig()
    return u


def finish(u, radius, closeup_center, closeup_scale, ground="#7a8a6a", water=False):
    u.stage(radius=radius, water=water)
    if not water:
        bpy.data.objects["ground"].data.materials[0] = u.mat(ground, 0.9)
    u.renders(closeup_center=closeup_center, closeup_scale=closeup_scale, back=False)
    if u.clips:
        u.thumbnails()
    u.save_and_export()


def run(props):
    """Собирает модели из словаря {имя: функция}; $env:AOT_ONLY="a,b" — только перечисленные."""
    only = [s.strip() for s in os.environ.get("AOT_ONLY", "").split(",") if s.strip()]
    for name, fn in props.items():
        if only and name not in only:
            continue
        fn()
        print("built:", name)


# ====================================================================== скалы и горы
def rock_mass(u, name, cx, cy, rx, ry, h, rnd, bands, rings=5, segs=11, base=-0.4, bone="root"):
    """Скальный массив: кольца с неровным радиусом и вершина, грани плоские.
    bands: [(доля высоты, цвет), ...] по возрастанию — грань красится цветом полосы, в которую попал её центр
    (снежная шапка, слои песчаника, мох)."""
    rot0 = rnd.uniform(0, 2 * math.pi)
    rows = []
    for i in range(rings):
        t = i / rings
        z = base + (h - base) * t
        shrink = (1.0 - t) ** 0.85
        row = []
        for k in range(segs):
            a = rot0 + 2 * math.pi * (k + rnd.uniform(-0.25, 0.25)) / segs + 0.35 * t
            jit = rnd.uniform(0.80, 1.15)
            row.append((cx + rx * shrink * jit * math.cos(a), cy + ry * shrink * jit * math.sin(a),
                        z + rnd.uniform(-0.12, 0.12) * h * (0 < i)))
        rows.append(row)
    apex = (cx + rnd.uniform(-0.15, 0.15) * rx, cy + rnd.uniform(-0.15, 0.15) * ry, h)
    verts = [p for row in rows for p in row] + [apex]
    ai = len(verts) - 1
    faces = []
    for i in range(rings - 1):
        for k in range(segs):
            faces.append((i * segs + k, i * segs + (k + 1) % segs, (i + 1) * segs + (k + 1) % segs, (i + 1) * segs + k))
    top = (rings - 1) * segs
    for k in range(segs):
        faces.append((top + k, top + (k + 1) % segs, ai))
    groups = {}
    for f in faces:
        zc = sum(verts[i][2] for i in f) / len(f) + rnd.uniform(-0.06, 0.06) * h
        color = bands[0][1]
        for frac, col in bands:
            if zc >= frac * h:
                color = col
        groups.setdefault(color, []).append(f)
    groups.setdefault(bands[0][1], []).append(tuple(reversed(range(segs))))  # дно
    for k, (color, fs) in enumerate(groups.items()):
        used = sorted({i for f in fs for i in f})
        remap = {old: new for new, old in enumerate(used)}
        u.poly(f"{name}_{k}", [verts[i] for i in used], [tuple(remap[i] for i in f) for f in fs], color, bone)


def mountain(name, biome, cells, h, peaks, seed, bands, spur_bands=None, boulders=("#7b7f87", "#9a9ea6"),
             boulder_cap=None, ground="#7a8a6a", extra=None):
    """Гора на cells×cells клеток (клетка 2 м): основной массив, отроги, валуны у подножия.
    extra(u, half, h, rnd) — добавить детали биома (лавовые трещины, лианы)."""
    half = cells
    u = prop(name, biome, (0, 0, h * 0.40), max(half * 2.6, h * 1.6))
    rnd = random.Random(seed)
    rock_mass(u, "main", 0, 0, half * 0.80, half * 0.74, h, rnd, bands, rings=6, segs=12)
    a = rnd.uniform(0, 2 * math.pi)
    for p in range(peaks):
        a += rnd.uniform(2.0, 3.5) if p else 0.0
        d = half * rnd.uniform(0.40, 0.52)
        rock_mass(u, f"spur{p}", d * math.cos(a), d * math.sin(a), half * 0.48, half * 0.44, h * rnd.uniform(0.45, 0.65),
                  rnd, spur_bands or bands, rings=4, segs=9)
    for k in range(7):
        a = rnd.uniform(0, 2 * math.pi)
        d = half * rnd.uniform(0.75, 0.95)
        s = rnd.uniform(0.25, 0.55) * (1 + 0.1 * cells)
        c = V((d * math.cos(a), d * math.sin(a), 0))
        u.rbox(f"boulder{k}", (s, s * rnd.uniform(0.7, 1.2), s * 0.7), c + V((0, 0, s * 0.2)), boulders[k % len(boulders)],
               "root", rot=(rnd.uniform(-20, 20), rnd.uniform(-20, 20), rnd.uniform(0, 90)), roundness=0.45)
        if boulder_cap and k % 2 == 0:
            u.ellipsoid(f"boulder{k}_cap", (s * 0.42, s * 0.42, s * 0.14), c + V((0, 0, s * 0.55)), boulder_cap, "root",
                        u=10, v=6)
    if extra:
        extra(u, half, h, rnd)
    finish(u, radius=half * 1.35, closeup_center=(0, 0, h * 0.4), closeup_scale=max(half * 1.8, h * 1.1), ground=ground)


# ====================================================================== деревья
def branch_chain(u, name, pts, r0, r1, color, bone="root"):
    """Изогнутая ветвь/ствол из отрезков с убывающей толщиной."""
    n = len(pts) - 1
    for k in range(n):
        r = r0 + (r1 - r0) * k / max(1, n - 1)
        u.limb(f"{name}{k}", pts[k], pts[k + 1], r, color, bone, overlap=0.35, u=6, v=4)


def crown(u, name, center, radii, colors, rnd, blobs=5, spread=0.6, bone="root"):
    """Крона из нескольких сплюснутых эллипсоидов вокруг центра."""
    cx, cy, cz = center
    rx, ry, rz = radii
    # сегментов немного: деревьев на карте тысячи (крона из 5 сфер по 8×5 ≈ 400 треугольников)
    u.ellipsoid(f"{name}_core", (rx * 0.8, ry * 0.8, rz), (cx, cy, cz), colors[0], bone, u=9, v=6)
    for k in range(blobs):
        a = 2 * math.pi * k / blobs + rnd.uniform(-0.3, 0.3)
        d = spread * rnd.uniform(0.7, 1.0)
        s = rnd.uniform(0.55, 0.75)
        u.ellipsoid(f"{name}_{k}", (rx * s, ry * s, rz * s * 0.9),
                    (cx + rx * d * math.cos(a), cy + ry * d * math.sin(a), cz + rz * rnd.uniform(-0.35, 0.25)),
                    colors[k % len(colors)], bone, u=8, v=5)


def palm(name, biome, h, seed, trunk="#8a6a48", band="#6e5236", frond="#4f7d34", frond_dark="#3d6428", fruit="#7a4a22",
         ground="#7a8a6a"):
    """Пальма: изогнутый ствол с кольцами, веер листьев, гроздья плодов."""
    u = prop(name, biome, (0, 0, h * 0.5), h * 1.3)
    rnd = random.Random(seed)
    lean = V((rnd.uniform(0.4, 0.8), rnd.uniform(-0.3, 0.3), 0))
    pts = [V((0, 0, -0.1)) + lean * ((t / 6) ** 2) * h * 0.25 + V((0, 0, h * t / 6)) for t in range(7)]
    branch_chain(u, "trunk", pts, 0.2, 0.13, trunk)
    for k in range(1, 6):
        u.disc(f"band{k}", pts[k], (pts[k + 1] - pts[k - 1]).normalized(), 0.19 - 0.012 * k, 0.05, band, "root", sides=10)
    top = pts[-1]
    for k in range(9):
        a = 2 * math.pi * k / 9 + rnd.uniform(-0.15, 0.15)
        d = V((math.cos(a), math.sin(a), 0))
        ln = h * rnd.uniform(0.38, 0.48)
        mid = top + d * ln * 0.5 + V((0, 0, ln * 0.18))
        tip = top + d * ln + V((0, 0, -ln * 0.35))
        col = frond if k % 2 == 0 else frond_dark
        for s, (p0, p1) in enumerate(((top, mid), (mid, tip))):
            side = V((-d.y, d.x, 0)) * (0.42 if s == 0 else 0.28) * ln * 0.35
            u.poly(f"frond{k}_{s}", [p0 + side * 0.4, p1 + side, p1 - side, p0 - side * 0.4], [(0, 1, 2, 3)], col, "root")
    for k in range(3):
        a = 2 * math.pi * k / 3 + 0.5
        u.ellipsoid(f"fruit{k}", (0.16, 0.16, 0.22), top + V((0.25 * math.cos(a), 0.25 * math.sin(a), -0.25)), fruit, "root",
                    u=10, v=6)
    finish(u, radius=h * 0.45, closeup_center=(0, 0, h * 0.75), closeup_scale=h * 0.7, ground=ground)


def stump(name, biome, bark="#5a3e2a", cut="#c9a36e", ring="#a9824f", cap=None, ground="#7a8a6a", moss=None):
    """Пень на месте срубленного дерева. cap — шапка (снег), moss — мох у корней."""
    u = prop(name, biome, (0, 0, 0.3), 2.2)
    m = aot.Matrix.Identity(4)
    u.prism("stump_bark", 0.30, -0.1, 0.42, 10, bark, "root", m, smooth=False)
    u.disc("stump_cut", (0, 0, 0.43), (0, 0, 1), 0.27, 0.02, cut, "root", sides=10)
    u.ring("stump_rings", (0, 0, 0.445), 0.15, 0.012, ring, "root", segs=10)
    for k, a in enumerate((20, 140, 260)):
        r = math.radians(a)
        u.limb(f"stump_root{k}", (0.22 * math.cos(r), 0.22 * math.sin(r), 0.12),
               (0.45 * math.cos(r), 0.45 * math.sin(r), -0.02), 0.07, bark, "root", overlap=0.2, u=8, v=6)
    if cap:
        u.ellipsoid("stump_cap", (0.50, 0.50, 0.08), (0, 0, 0.0), cap, "root", u=12, v=6)
    if moss:
        for k, a in enumerate((80, 200, 320)):
            r = math.radians(a)
            u.ellipsoid(f"moss{k}", (0.16, 0.12, 0.06), (0.32 * math.cos(r), 0.32 * math.sin(r), 0.08), moss, "root", u=8, v=6)
    u.ellipsoid("chips", (0.10, 0.06, 0.02), (0.45, -0.2, 0.05), cut, "root", rot=(0, 0, 30), u=8, v=4)
    finish(u, radius=1.0, closeup_center=(0, 0, 0.25), closeup_scale=1.5, ground=ground)


def leaf(u, name, base, direction, length, width, color, droop=0.35, bone="root"):
    """Широкий лист из двух четырёхугольников (банан, агава, папоротник)."""
    d = V(direction).normalized()
    side = V((-d.y, d.x, 0)).normalized() if abs(d.z) < 0.95 else V((1, 0, 0))
    base = V(base)
    mid = base + d * length * 0.5 + V((0, 0, length * 0.10))
    tip = base + d * length + V((0, 0, -length * droop))
    u.poly(name, [base + side * width * 0.15, mid + side * width * 0.5, tip, mid - side * width * 0.5,
                  base - side * width * 0.15], [(0, 1, 2, 3, 4)], color, bone)
