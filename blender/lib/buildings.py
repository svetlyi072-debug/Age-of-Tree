r"""Здания Age of Tree: общий каркас, архитектурные детали, огонь, дым, обломки и анимации по GDD §7.

Здание строится так:
    b = Building("great_hut", "scandinavians", size=(8, 8), height=5.0, fires=[...], roof=(0, 0, 2.0))
    ... детали на кости "building" (стены) и "roof" (крыша, если задана) ...
    b.finish()

Кости: root; building (всё сооружение); roof (крыша, падает первой); char (обугленные пятна);
fire0..N и smoke0..N (языки огня и дым над точками fires); rubble (груда обломков на земле).
Клипы: idle (покой), burning (горение, цикл; при потере >50% прочности), destroyed (разрушение;
последняя поза неподвижна — игра держит её 3 с и удаляет здание). Размер клетки 2 м, здание стоит
центром основания в начале координат, «фасад» смотрит в -Y.
"""
import math
import os
import random

import aot
from aot import V, HIDDEN

CELL = 2.0
FIRE_O, FIRE_Y, FIRE_R = "#f07a1e", "#ffd24a", "#d8401c"
SMOKE, SMOKE_DARK, CHAR, EMBER = "#8f8a86", "#5c5856", "#2a221e", "#ff8a2a"


# ====================================================================== архитектурные детали
def gable(u, name, center, w, l, h, color, bone, oh=0.25, along="y"):
    """Двускатная крыша (сплошная треугольная призма). Конёк вдоль оси along."""
    c = V(center)
    m = aot.Matrix.Translation(c)
    if along == "x":
        m = m @ aot.rot_m((0, 0, 90))
        w, l = l, w
    return u.slab(name, [(-w / 2 - oh, 0.0), (w / 2 + oh, 0.0), (0.0, h)], l + 2 * oh, color, bone, m, rough=0.85)


def hip(u, name, center, w, l, h, color, bone, oh=0.25):
    """Вальмовая крыша (четырёхскатная); при w == l — шатровая с одной вершиной."""
    c = V(center)
    x, y = w / 2 + oh, l / 2 + oh
    base = [c + V((-x, -y, 0)), c + V((x, -y, 0)), c + V((x, y, 0)), c + V((-x, y, 0))]
    if abs(w - l) < 1e-3:
        verts = base + [c + V((0, 0, h))]
        faces = [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)]
    elif l > w:
        r = (l - w) / 2
        verts = base + [c + V((0, -r, h)), c + V((0, r, h))]
        faces = [(0, 1, 4), (1, 2, 5, 4), (2, 3, 5), (3, 0, 4, 5), (3, 2, 1, 0)]
    else:
        r = (w - l) / 2
        verts = base + [c + V((-r, 0, h)), c + V((r, 0, h))]
        faces = [(0, 1, 5, 4), (1, 2, 5), (2, 3, 4, 5), (3, 0, 4), (3, 2, 1, 0)]
    return u.poly(name, verts, faces, color, bone, rough=0.85)


def upturned(u, name, center, w, l, color, bone, oh=0.25, rise=0.35):
    """Загнутые вверх углы китайской крыши."""
    c = V(center)
    for i, (sx, sy) in enumerate(((1, 1), (1, -1), (-1, 1), (-1, -1))):
        p = c + V((sx * (w / 2 + oh), sy * (l / 2 + oh), 0.0))
        u.cone(f"{name}{i}", p - V((sx * 0.25, sy * 0.25, 0.02)), p + V((sx * 0.18, sy * 0.18, rise)), 0.09, color, bone, segs=5)


def posts(u, name, points, z0, z1, r, color, bone):
    for i, p in enumerate(points):
        u.limb(f"{name}{i}", V((p[0], p[1], z0)), V((p[0], p[1], z1)), r, color, bone, overlap=0.05, u=8, v=6)


def fence(u, name, points, h, color, bone, r=0.05):
    """Изгородь: столбы в точках и две жерди между соседними точками."""
    pts = [V((p[0], p[1], p[2] if len(p) > 2 else 0.0)) for p in points]
    posts(u, f"{name}_post", pts, 0.0, h, r, color, bone)
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        for k, z in enumerate((h * 0.45, h * 0.85)):
            u.limb(f"{name}_rail{i}_{k}", a + V((0, 0, z)), b + V((0, 0, z)), r * 0.6, color, bone, overlap=0.05, u=6, v=4)


def stairs(u, name, start, direction, steps, width, rise, run, color, bone):
    """Лестница вверх по направлению direction (по земле), ступени — скруглённые плиты."""
    s, d = V(start), V(direction).normalized()
    for i in range(steps):  # каждая ступень — сплошной блок от земли, лестница без щелей снизу
        top = rise * (i + 1)
        p = s + d * (run * (i + 0.5)) + V((0, 0, top / 2))
        size = (width, run * 1.05, top) if abs(d.y) > abs(d.x) else (run * 1.05, width, top)
        u.rbox(f"{name}{i}", size, p, color, bone, roundness=0.08)


def banner(u, name, base, h, color, bone, pole="#3a2a1e", width=0.45, cloth_h=0.7, finial="#d4a63a"):
    b = V(base)
    u.limb(f"{name}_pole", b, b + V((0, 0, h)), 0.03, pole, bone, overlap=0.05, u=8, v=6)
    u.slab(f"{name}_cloth", [(0.0, 0.0), (width, 0.04), (width * 0.95, cloth_h), (0.0, cloth_h + 0.03)], 0.02, color, bone,
           aot.Matrix.Translation(b + V((0, 0, h - cloth_h - 0.1))), rough=0.9)
    u.ellipsoid(f"{name}_finial", (0.05, 0.05, 0.06), b + V((0, 0, h + 0.03)), finial, bone, u=8, v=6)


def barrel(u, name, p, color="#7a5230", hoop="#4a4a48", r=0.22, h=0.5, bone="building"):
    p = V(p)
    u.limb(name, p, p + V((0, 0, h)), r, color, bone, overlap=0.0, u=12, v=8)
    for k, t in enumerate((0.2, 0.8)):
        u.ellipsoid(f"{name}_hoop{k}", (r * 0.98, r * 0.98, 0.02), p + V((0, 0, h * t)), hoop, bone, u=14, v=4)


def crate(u, name, p, s=0.45, color="#9a7040", band="#5e3a1c", bone="building"):
    p = V(p)
    u.rbox(name, (s, s, s), p + V((0, 0, s / 2)), color, bone, roundness=0.15)
    u.rbox(f"{name}_band", (s + 0.01, s * 0.12, s + 0.01), p + V((0, 0, s / 2)), band, bone, roundness=0.15)


def sack(u, name, p, color="#c8b48a", bone="building"):
    p = V(p)
    u.ellipsoid(name, (0.2, 0.17, 0.24), p + V((0, 0, 0.22)), color, bone)
    u.ellipsoid(f"{name}_tie", (0.06, 0.06, 0.05), p + V((0, 0, 0.47)), color, bone, u=8, v=6)


def log_pile(u, name, center, length, rows=3, color="#7a5230", end="#c9a26a", bone="building", along="x", r=0.12):
    c = V(center)
    k = 0
    for row in range(rows):
        n = rows - row
        for i in range(n):
            off = (i - (n - 1) / 2) * r * 2.05
            p = c + (V((0, off, 0)) if along == "x" else V((off, 0, 0))) + V((0, 0, r + row * r * 1.75))
            d = V((length / 2, 0, 0)) if along == "x" else V((0, length / 2, 0))
            u.limb(f"{name}{k}", p - d, p + d, r, color, bone, overlap=0.0, u=10, v=6)
            u.disc(f"{name}{k}_end", p + d * 1.0, d, r * 0.85, 0.01, end, bone, sides=10)
            k += 1


# ====================================================================== здание
class Building:
    def __init__(self, name, faction, size, height, fires, roof=None, water=False,
                 rubble=("#8a7a68", "#5e3a1c", "#a09a90"), fire_scale=None):
        """size — основание (x, y) в метрах; height — высота; fires — точки огня; roof — шарнир крыши."""
        self.u = u = aot.Unit(name, faction)
        u.out = aot.REPO / "blender" / "renders" / "buildings" / faction / name  # у фракций есть здания с одинаковыми именами
        u.glb = aot.REPO / "godot" / "assets" / "models" / "buildings" / faction / name / f"{name}.glb"
        u.blend = aot.REPO / "blender" / "models" / "buildings" / f"{faction}_{name}.blend"
        mod = os.environ.get("AOT_MODEL_OUT")  # здания для мода (как у юнитов, см. aot.Unit)
        if mod:
            from pathlib import Path
            u.glb = Path(mod) / "models" / "buildings" / name / f"{name}.glb"
            u.out = Path(mod) / "_renders" / "buildings" / name
            u.blend = Path(mod) / "_renders" / "blend" / f"building_{name}.blend"
        self.size, self.height, self.water = (float(size[0]), float(size[1])), float(height), water
        self.fires = [V(p) for p in fires]
        self.has_roof = roof is not None
        self.rubble_colors = rubble
        self.fs = fire_scale or (0.45 + 0.10 * max(size))
        bones = {"root": ((0, 0, 0), (0, 0, 0.3), None),
                 "building": ((0, 0, 0), (0, 0, max(0.5, height * 0.5)), "root"),
                 "char": ((0, 0, 0.01), (0, 0, 0.31), "building"),
                 "rubble": ((0, 0, 0), (0, 0, 0.3), "root")}
        if self.has_roof:
            bones["roof"] = (V(roof), V(roof) + V((0, 0, 0.5)), "building")
        for i, p in enumerate(self.fires):
            bones[f"fire{i}"] = (p, p + V((0, 0, 0.4)), "building")
            bones[f"smoke{i}"] = (p + V((0, 0, 0.6)), p + V((0, 0, 1.0)), "building")
        u.rig(bones)
        hidden = ["char", "rubble"] + [f"fire{i}" for i in range(len(self.fires))] + [f"smoke{i}" for i in range(len(self.fires))]
        u.default_pose = {"scale": {b: HIDDEN for b in hidden}}
        diag = math.hypot(*self.size)
        u.view_center = V((0, 0, self.height * 0.40))
        u.view_scale = max(diag * 1.05, self.height * 1.55) + 1.2

    # ------------------------------------------------------------------ эффекты
    def _effects(self):
        u, s = self.u, self.fs
        rnd = random.Random(7)
        for i, p in enumerate(self.fires):
            f = f"fire{i}"
            u.cone(f"{f}_outer", p, p + V((0, 0, 1.25 * s)), 0.45 * s, FIRE_O, f, segs=8)
            u.cone(f"{f}_inner", p + V((0, 0, 0.02)), p + V((0, 0, 0.85 * s)), 0.26 * s, FIRE_Y, f, segs=8)
            for k, (dx, dy) in enumerate(((0.28, 0.1), (-0.22, 0.2), (0.05, -0.27))):
                b = p + V((dx * s, dy * s, 0))
                u.cone(f"{f}_tongue{k}", b, b + V((dx * 0.3 * s, dy * 0.3 * s, 0.62 * s)), 0.14 * s, FIRE_R, f, segs=6)
            sm = f"smoke{i}"
            for k, (dz, r, col) in enumerate(((1.0, 0.22, SMOKE_DARK), (1.45, 0.28, SMOKE_DARK), (1.95, 0.32, SMOKE))):
                u.ellipsoid(f"{sm}_{k}", (r * s, r * s, r * s * 0.85), p + V((0.08 * k * s, 0.05 * k * s, dz * s)), col, sm,
                            rough=1.0)
            for k in range(3):  # обугленные пятна вокруг очага
                q = p + V((rnd.uniform(-0.6, 0.6) * s, rnd.uniform(-0.6, 0.6) * s, -0.05))
                u.ellipsoid(f"char{i}_{k}", (0.6 * s, 0.6 * s, 0.12 * s), q, CHAR, "char", rough=1.0)
        # груда обломков
        sx, sy = self.size
        c1, c2, c3 = self.rubble_colors
        u.ellipsoid("rubble_mound", (sx * 0.42, sy * 0.42, max(0.25, self.height * 0.10)), (0, 0, 0.0), c1, "rubble", rough=1.0)
        for k in range(16):
            x, y = rnd.uniform(-0.38, 0.38) * sx, rnd.uniform(-0.38, 0.38) * sy
            d = rnd.uniform(0.25, 0.55) * (1 + 0.1 * max(sx, sy))
            u.rbox(f"rubble_chunk{k}", (d, d * rnd.uniform(0.6, 1.2), d * 0.6), (x, y, d * 0.25),
                   (c1, c2, c3)[k % 3], "rubble", rot=(rnd.uniform(-25, 25), rnd.uniform(-25, 25), rnd.uniform(0, 90)),
                   roundness=0.3)
        for k in range(4):
            x, y = rnd.uniform(-0.3, 0.3) * sx, rnd.uniform(-0.3, 0.3) * sy
            ln = 0.4 * max(sx, sy)
            u.rbox(f"rubble_beam{k}", (0.16, ln, 0.16), (x, y, 0.25), c2, "rubble",
                   rot=(rnd.uniform(-20, 20), rnd.uniform(-15, 15), rnd.uniform(0, 180)), roundness=0.3)
        for k in range(7):
            x, y = rnd.uniform(-0.35, 0.35) * sx, rnd.uniform(-0.35, 0.35) * sy
            u.ellipsoid(f"rubble_ember{k}", (0.07, 0.07, 0.05), (x, y, 0.18), EMBER, "rubble", u=8, v=6, rough=0.4)

    # ------------------------------------------------------------------ анимации
    def _clips(self):
        u, n, h = self.u, len(self.fires), self.height
        G = aot.merge

        def fire(k, base=1.0):
            sc = {}
            for i in range(n):
                sc[f"fire{i}"] = base * (0.82 + 0.36 * (((i * 7 + k * 3) % 5) / 4.0))
                sc[f"smoke{i}"] = base * (0.9 + 0.15 * (k % 2))
            return sc

        def smoke_rise(k):
            return {f"smoke{i}": (0, 0, 0.18 * (k % 3) * self.fs) for i in range(n)}

        u.clip("idle", [(0, {}), (1, {})], loop=False)
        u.clip("burning", [(k * 4, {"scale": {"char": 1.0, **fire(k)}, "loc": smoke_rise(k)}) for k in range(6)], loop=True)
        keys = []
        plan = [  # кадр, поворот здания, опускание (доля высоты), крыша (поворот, опускание), огонь, обломки, дым
            (0, (0, 0, 0), 0.0, ((0, 0, 0), 0.0), 1.0, HIDDEN, 1.0),
            (4, (0, 2, 0), 0.0, ((6, 0, 4), 0.0), 1.2, HIDDEN, 1.1),
            (8, (2, 4, 0), 0.08, ((14, 0, 8), 0.15), 1.3, 0.3, 1.2),
            (13, (4, 7, 0), 0.35, ((20, 0, 10), 0.35), 1.1, 0.7, 1.4),
            (18, (5, 9, 0), 0.70, ((24, 0, 12), 0.45), 0.6, 1.0, 1.6),
            (24, (5, 9, 0), 0.90, ((24, 0, 12), 0.45), HIDDEN, 1.0, HIDDEN),
        ]
        for fr, brot, drop, (rrot, rdrop), fire_k, rub, smoke_k in plan:
            rot, loc = {"building": brot}, {"building": (0, 0, -drop * h)}
            if self.has_roof:
                rot["roof"] = rrot
                loc["roof"] = (0, 0, -rdrop * h)
            sc = {"char": 1.0, "rubble": rub}
            for i in range(n):
                sc[f"fire{i}"] = fire_k
                sc[f"smoke{i}"] = smoke_k
            if fr == 24:
                sc["building"] = HIDDEN
            keys.append((fr, {"rot": rot, "loc": loc, "scale": sc}))
        u.clip("destroyed", keys, loop=False)

    def finish(self, closeup_center=None, closeup_scale=None):
        u = self.u
        self._effects()
        u.stage(radius=max(self.size) * 0.85 + 2.0, water=self.water)
        cc = closeup_center or (0, 0, self.height * 0.55)
        cs = closeup_scale or max(2.5, max(self.size) * 0.75)
        u.renders(closeup_center=cc, closeup_scale=cs, back=False)
        self._clips()
        u.thumbnails()
        u.save_and_export()
        return u
