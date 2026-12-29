r"""Общая библиотека для сборки юнитов Age of Tree в Blender.

Скрипт юнита описывает только внешность, ключевые точки позы и удар, остальное здесь:
материалы, примитивы мягкого low-poly, скелет, сцена для рендера, анимации, миниатюры, экспорт glTF.

Соглашения (одинаковые для всех юнитов):
  * 1 единица = 1 метр, ось Z вверх, персонаж смотрит в -Y (в glTF это +Z, как у моделей в Godot);
  * левая сторона персонажа +X, кости с суффиксом .L; правая -X, суффикс .R;
  * у каждой детали одна группа вершин с весом 1.0 на одну кость (жёсткая привязка, без «резины»);
  * стандартные кости человека: root, hips, spine, neck, head, upperarm/forearm/hand, thigh/shin/foot (.L/.R),
    плюс оружие и щит по необходимости.

Позы для анимаций задаются поворотами в осях модели:
  поворот вокруг X на +угол наклоняет кость «верхом вперёд», а свисающую вниз (нога, рука) уводит назад;
  поворот вокруг Z на +угол уводит левую сторону (+X) назад.
"""
import json
import math
import os
import struct
from pathlib import Path

import bmesh
import bpy

import glb_merge
from mathutils import Euler, Matrix, Vector as V

REPO = Path(__file__).resolve().parents[2]
FPS = 24


def _lin(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def rot_m(deg):
    return Euler([math.radians(a) for a in deg]).to_matrix().to_4x4()


def tool_frame(origin, z_dir, x_hint):
    """Матрица для оружия: локальная Z вдоль древка, локальная X как можно ближе к x_hint (куда смотрит лезвие)."""
    z = V(z_dir).normalized()
    x = V(x_hint)
    x = (x - z * x.dot(z)).normalized()
    return Matrix.Translation(origin) @ Matrix((x, z.cross(x), z)).transposed().to_4x4()


def _unit_sphere(bm, u, v):
    top, bot = bm.verts.new((0, 0, 1)), bm.verts.new((0, 0, -1))
    rings = []
    for j in range(1, v):
        phi = math.pi * j / v
        rings.append([bm.verts.new((math.sin(phi) * math.cos(2 * math.pi * i / u),
                                    math.sin(phi) * math.sin(2 * math.pi * i / u),
                                    math.cos(phi))) for i in range(u)])
    for i in range(u):
        k = (i + 1) % u
        bm.faces.new((top, rings[0][i], rings[0][k]))
        bm.faces.new((bot, rings[-1][k], rings[-1][i]))
    for a, b in zip(rings, rings[1:]):
        for i in range(u):
            k = (i + 1) % u
            bm.faces.new((a[i], b[i], b[k], a[k]))


def hull_section(t, beam, gunwale, keel, sheer, keel_rise=0.6):
    """Сечение корпуса в точке t (-1 нос, +1 корма): полуширина у борта, высота борта, высота киля."""
    w = beam / 2 * max(0.0, 1 - t * t) ** 0.55
    return w, gunwale + sheer * t * t, keel + (gunwale - keel) * keel_rise * t ** 4


# ====================================================================== готовые наборы ключевых поз
HIDDEN = 0.001  # масштаб кости, при котором прикреплённая деталь (запасной инструмент) не видна


def merge(*poses):
    out = {"rot": {}, "loc": {}, "scale": {}}
    for p in poses:
        out["rot"].update(p.get("rot", {}))
        out["loc"].update(p.get("loc", {}))
        out["scale"].update(p.get("scale", {}))
    return out


def arms_x(rx, bones=("upperarm.L", "upperarm.R")):
    """Одинаковый поворот обоих плеч вокруг оси X. Оси плеч совпадают, поэтому двуручный хват не ломается."""
    return {"rot": {b: (rx, 0, 0) for b in bones}}


def legs(th, sh, ft=0):
    return {"rot": {"thigh.L": (th, 0, 0), "thigh.R": (th, 0, 0), "shin.L": (sh, 0, 0),
                    "shin.R": (sh, 0, 0), "foot.L": (ft, 0, 0), "foot.R": (ft, 0, 0)}}


def humanoid_bones(SH, EL, HA, HIP, KN, AN, z=(0.80, 0.98, 1.36, 1.44, 1.80), root_parent=None, dz=0.0):
    """Стандартный скелет человека по ключевым точкам (словари {"L": V, "R": V}).
    z — высоты таза, начала спины, шеи, головы и макушки; dz сдвигает весь скелет по высоте;
    root_parent позволяет посадить человека на другую кость (лодку, коня)."""
    zh, zs, zn, zhd, ztop = (v + dz for v in z)
    b = {
        "root": ((0, 0, 0), (0, 0, 0.12), root_parent),
        "hips": ((0, 0, zh), (0, 0, zs), "root"),
        "spine": ((0, 0, zs), (0, 0, zn), "hips"),
        "neck": ((0, 0, zn), (0, 0, zhd), "spine"),
        "head": ((0, 0, zhd), (0, 0, ztop), "neck"),
    }
    for s in ("L", "R"):
        b[f"upperarm.{s}"] = (SH[s], EL[s], "spine")
        b[f"forearm.{s}"] = (EL[s], HA[s], f"upperarm.{s}")
        b[f"hand.{s}"] = (HA[s], HA[s] + (HA[s] - EL[s]).normalized() * 0.08, f"forearm.{s}")
        b[f"thigh.{s}"] = (HIP[s], KN[s], "hips")
        b[f"shin.{s}"] = (KN[s], AN[s], f"thigh.{s}")
        b[f"foot.{s}"] = (AN[s], AN[s] + V((0, -0.20, -0.05)), f"shin.{s}")
    return b


def gather_keys(kind, show, drop=0.15):
    """Добыча добытчика (6 поз), инструмент в правой руке. kind: "wood" (топор по стволу),
    "mine" (кирка в камень), "food" (присел и режет ножом). show — поза видимости инструментов."""
    G = merge
    if kind == "wood":
        st = {"rot": {"thigh.L": (-10, 0, 0), "thigh.R": (8, 0, 0)}}
        arm = lambda sp, ua, fa, loc=0.0: G(st, show, {"rot": {"spine": sp, "upperarm.R": ua, "forearm.R": fa},
                                                       "loc": {"hips": (0, 0, loc)}})
        return [(0, arm((5, 0, 0), (-30, 0, 0), (-20, 0, 0))), (4, arm((-6, 0, -25), (-100, 0, -35), (-20, 0, 0))),
                (8, arm((4, 0, -5), (-60, 0, 0), (10, 0, 0))), (11, arm((10, 0, 15), (-45, 0, 25), (25, 0, 0), -0.02)),
                (15, arm((6, 0, 8), (-50, 0, 15), (5, 0, 0))), (19, arm((5, 0, 0), (-40, 0, 0), (-15, 0, 0)))]
    if kind == "mine":
        st = {"rot": {"thigh.L": (-8, 0, 0), "thigh.R": (6, 0, 0)}}
        arm = lambda sp, ua, fa: G(st, show, {"rot": {"spine": sp, "upperarm.R": ua, "forearm.R": fa}})
        hit = lambda sp, ua, fa, lg, loc: G(show, legs(*lg), {"rot": {"spine": sp, "upperarm.R": ua, "forearm.R": fa},
                                                              "loc": {"hips": (0, 0, loc)}})
        return [(0, arm((5, 0, 0), (-30, 0, 0), (-30, 0, 0))), (5, arm((-10, 0, 0), (-120, 0, 0), (-30, 0, 0))),
                (9, arm((-12, 0, 0), (-150, 0, 0), (-10, 0, 0))), (13, hit((25, 0, 0), (-20, 0, 0), (40, 0, 0), (-15, 20), -0.04)),
                (16, hit((22, 0, 0), (-30, 0, 0), (30, 0, 0), (-12, 16), -0.035)), (21, arm((10, 0, 0), (-60, 0, 0), (-10, 0, 0)))]
    crouch = G(show, legs(-65, 100, -35), {"rot": {"spine": (38, 0, 0), "head": (-25, 0, 0), "upperarm.L": (-30, 0, 0),
                                                    "forearm.L": (-20, 0, 0)}, "loc": {"hips": (0, 0, -drop)}})
    cut = lambda ua, fa, extra=None: G(crouch, {"rot": {"upperarm.R": ua, "forearm.R": fa, **(extra or {})}})
    return [(0, cut((-40, 0, 5), (-10, 0, 0))), (4, cut((-50, 0, -10), (-25, 0, 0))), (8, cut((-35, 0, 15), (5, 0, 0))),
            (12, cut((-30, 0, 20), (10, 0, 0))), (16, cut((-38, 0, 10), (0, 0, 0), {"upperarm.L": (-35, 0, 0), "forearm.L": (-30, 0, 0)})),
            (20, cut((-42, 0, 5), (-8, 0, 0)))]


def idle_keys():
    """Покой: 4 позы, 2 с, дыхание."""
    return [
        (0, {}),
        (12, {"rot": {"spine": (3, 0, 0), "head": (-2, 0, 0)}, "loc": {"hips": (0, 0, -0.008)}}),
        (24, {"rot": {"spine": (4, 0, 1), "head": (-3, 0, 0)}, "loc": {"hips": (0, 0, -0.012)}}),
        (36, {"rot": {"spine": (2, 0, 0.5), "head": (-1, 0, 0)}, "loc": {"hips": (0, 0, -0.005)}}),
    ]


def walk_keys(stride=22, knee=40, bob=0.03, lean=6, step=3, upper=None):
    """Ходьба на месте: 8 поз. upper(p) возвращает дополнительные повороты (например, взмах свободной руки)."""
    keys = []
    for i in range(8):
        p = 2 * math.pi * i / 8
        tl, tr = -stride * math.cos(p), stride * math.cos(p)
        sl, sr = 5 + knee * max(0.0, -math.sin(p)), 5 + knee * max(0.0, math.sin(p))
        pose = {
            "rot": {
                "thigh.L": (tl, 0, 0), "shin.L": (sl, 0, 0), "foot.L": (-(tl + sl) * 0.8, 0, 0),
                "thigh.R": (tr, 0, 0), "shin.R": (sr, 0, 0), "foot.R": (-(tr + sr) * 0.8, 0, 0),
                "hips": (0, 0, 6 * math.cos(p)),
                "spine": (lean, 0, -5 * math.cos(p)),
                "head": (-lean * 0.7, 0, 0),
            },
            "loc": {"hips": (0, 0, -bob * abs(math.cos(p)))},
        }
        if upper:
            pose = merge(pose, {"rot": upper(p)})
        keys.append((i * step, pose))
    return keys


def death_keys():
    """Смерть: 6 поз, удар отбрасывает назад, колени подгибаются, падение лицом вниз, последняя поза неподвижна."""
    return [
        (0, {}),
        (4, merge({"rot": {"spine": (-15, 0, 0), "head": (-20, 0, 0)}}, arms_x(-20))),
        (9, merge({"rot": {"spine": (10, 0, 0), "head": (5, 0, 0)}, "loc": {"hips": (0, 0, -0.12)}}, legs(-35, 60, -25))),
        (14, merge({"rot": {"root": (30, 0, 0), "spine": (20, 0, 0)}, "loc": {"hips": (0, 0, -0.20)}},
                   legs(-50, 80), arms_x(20))),
        (20, merge({"rot": {"root": (75, 0, 0), "spine": (10, 0, 0)}, "loc": {"root": (0, 0, 0.10)}},
                   legs(-20, 30), arms_x(40))),
        (26, merge({"rot": {"root": (88, 0, 0), "spine": (5, 0, 0), "head": (10, 0, 0)}, "loc": {"root": (0, 0, 0.18)}},
                   legs(-8, 0), arms_x(60))),
    ]


# ====================================================================== юнит
class Unit:
    def __init__(self, name, faction):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.name, self.faction = name, faction
        self.scene = bpy.context.scene
        self.scene.render.fps = FPS
        self.col = self.scene.collection
        self.parts, self.clips, self._mats = [], {}, {}
        self.arm = None
        # Поза, которая подмешивается под каждую ключевую позу и под превью.
        # Например, {"scale": {"tool_pick": HIDDEN}} прячет запасной инструмент во всех клипах, где его не открыли явно.
        self.default_pose = {}
        # Кадрирование превью и миниатюр; для низких юнитов (Гном) камеру приближают.
        self.view_center, self.view_scale = V((0, 0, 0.98)), 2.9
        self.death_view = None  # dict(center=..., scale=...) если тело падает не вперёд (например, конь на бок)
        self.blend = REPO / "blender" / "models" / f"{name}.blend"
        self.glb = REPO / "godot" / "assets" / "models" / faction / name / f"{name}.glb"
        self.out = REPO / "blender" / "renders" / name
        # модели для мода: AOT_MODEL_OUT=<папка мода> — модель в <папка>/models/<юнит>/, превью и .blend в <папка>/_renders/
        mod = os.environ.get("AOT_MODEL_OUT")
        if mod:
            self.glb = Path(mod) / "models" / name / f"{name}.glb"
            self.out = Path(mod) / "_renders" / name
            self.blend = Path(mod) / "_renders" / "blend" / f"{name}.blend"

    # ------------------------------------------------------------------ материалы
    def mat(self, hexcol, rough=0.8):
        """Материал по цвету "#rrggbb". Цвет с "!" вместо "#" светится сам (лава, угли, огонь в глазах)."""
        key = (hexcol, rough)
        if key not in self._mats:
            m = bpy.data.materials.new("m_" + hexcol.lstrip("#!") + ("_glow" if hexcol.startswith("!") else ""))
            try:
                m.use_nodes = True  # в Blender 5.x помечено устаревшим, узлы и так есть
            except Exception:
                pass
            bsdf = m.node_tree.nodes.get("Principled BSDF")
            r, g, b = (int(hexcol[i:i + 2], 16) / 255 for i in (1, 3, 5))
            bsdf.inputs["Base Color"].default_value = (_lin(r), _lin(g), _lin(b), 1.0)
            bsdf.inputs["Roughness"].default_value = rough
            if hexcol.startswith("!"):
                bsdf.inputs["Emission Color"].default_value = (_lin(r), _lin(g), _lin(b), 1.0)
                bsdf.inputs["Emission Strength"].default_value = 2.5
            self._mats[key] = m
        return self._mats[key]

    # ------------------------------------------------------------------ скелет
    def rig(self, bones):
        """bones: {имя: (голова, хвост, родитель)} в метрах."""
        data = bpy.data.armatures.new(f"{self.name}_rig")
        self.arm = bpy.data.objects.new(f"{self.name}_rig", data)
        self.col.objects.link(self.arm)
        bpy.context.view_layer.objects.active = self.arm
        self.arm.select_set(True)
        bpy.ops.object.mode_set(mode="EDIT")
        for name, (head, tail, parent) in bones.items():  # сначала все кости, потом родители: порядок в словаре не важен
            eb = data.edit_bones.new(name)
            eb.head, eb.tail = V(head), V(tail)
        for name, (head, tail, parent) in bones.items():
            if parent:
                data.edit_bones[name].parent = data.edit_bones[parent]
        bpy.ops.object.mode_set(mode="OBJECT")
        self.pb = self.arm.pose.bones
        self.rest = {b.name: b.bone.matrix_local.to_3x3() for b in self.pb}
        for b in self.pb:
            b.rotation_mode = "QUATERNION"

    # ------------------------------------------------------------------ примитивы
    def _finish(self, name, bm, color, bone, smooth=True, rough=0.8):
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        for f in bm.faces:
            f.smooth = smooth
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        me.materials.append(self.mat(color, rough))
        ob = bpy.data.objects.new(name, me)
        self.col.objects.link(ob)
        vg = ob.vertex_groups.new(name=bone)
        vg.add(list(range(len(me.vertices))), 1.0, "REPLACE")
        ob.modifiers.new("Armature", "ARMATURE").object = self.arm
        ob.parent = self.arm
        self.parts.append(ob)
        return ob

    def ellipsoid(self, name, radii, loc, color, bone, rot=(0, 0, 0), u=16, v=10, rough=0.8):
        bm = bmesh.new()
        _unit_sphere(bm, u, v)
        bm.transform(Matrix.Translation(loc) @ rot_m(rot) @ Matrix.Diagonal((*radii, 1)))
        return self._finish(name, bm, color, bone, rough=rough)

    def limb(self, name, a, b, r, color, bone, overlap=0.25, u=12, v=8):
        """Вытянутый эллипсоид от точки a до точки b: руки, ноги, повязки, верёвки (u, v — плотность сетки)."""
        a, b = V(a), V(b)
        d = b - a
        bm = bmesh.new()
        _unit_sphere(bm, u, v)
        orient = d.to_track_quat("Z", "Y").to_matrix().to_4x4()
        bm.transform(Matrix.Translation((a + b) / 2) @ orient @ Matrix.Diagonal((r, r, d.length / 2 + r * overlap, 1)))
        return self._finish(name, bm, color, bone)

    def rbox(self, name, size, loc, color, bone, rot=(0, 0, 0), roundness=0.35, matrix=None, rough=0.8):
        """Скруглённый параллелепипед."""
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1.0)
        for vt in bm.verts:
            vt.co = V((vt.co.x * size[0], vt.co.y * size[1], vt.co.z * size[2]))
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=roundness * min(size) / 2, segments=2, affect="EDGES")
        m = Matrix.Translation(loc) @ rot_m(rot)
        bm.transform((matrix @ m) if matrix else m)
        return self._finish(name, bm, color, bone, rough=rough)

    def cone(self, name, base, tip, r, color, bone, segs=7):
        """Конус от основания к вершине: пряди, уши, клыки, клочья меха."""
        base, tip = V(base), V(tip)
        d = tip - base
        bm = bmesh.new()
        ring = [bm.verts.new((r * math.cos(2 * math.pi * i / segs), r * math.sin(2 * math.pi * i / segs), 0)) for i in range(segs)]
        apex = bm.verts.new((0, 0, d.length))
        for i in range(segs):
            bm.faces.new((ring[i], ring[(i + 1) % segs], apex))
        bm.faces.new(list(reversed(ring)))
        bm.transform(Matrix.Translation(base) @ d.to_track_quat("Z", "Y").to_matrix().to_4x4())
        return self._finish(name, bm, color, bone, smooth=False)

    def prism(self, name, radius, z0, z1, sides, color, bone, matrix, smooth=True, rough=0.8):
        """Цилиндр по локальной оси Z матрицы от z0 до z1 (древко, щит)."""
        bm = bmesh.new()
        lo, hi = [], []
        for i in range(sides):
            a = 2 * math.pi * i / sides
            lo.append(bm.verts.new((radius * math.cos(a), radius * math.sin(a), z0)))
            hi.append(bm.verts.new((radius * math.cos(a), radius * math.sin(a), z1)))
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
        bm.faces.new(list(reversed(lo)))
        bm.faces.new(hi)
        bm.transform(matrix)
        return self._finish(name, bm, color, bone, smooth=smooth, rough=rough)

    def disc(self, name, center, normal, radius, depth, color, bone, sides=20, rough=0.8):
        """Плоский диск с осью вдоль normal (щиты, бляхи)."""
        m = Matrix.Translation(center) @ V(normal).to_track_quat("Z", "Y").to_matrix().to_4x4()
        return self.prism(name, radius, -depth / 2, depth / 2, sides, color, bone, m, smooth=False, rough=rough)

    def poly(self, name, verts, faces, color, bone, smooth=False, rough=0.8):
        """Произвольный многогранник: вершины и грани (индексы). Нормали выравниваются автоматически."""
        bm = bmesh.new()
        vs = [bm.verts.new(V(v)) for v in verts]
        for f in faces:
            bm.faces.new([vs[i] for i in f])
        return self._finish(name, bm, color, bone, smooth=smooth, rough=rough)

    def slab(self, name, outline, thickness, color, bone, matrix, rough=0.45):
        """Плоский профиль в локальной плоскости XZ, выдавленный по Y (лезвия)."""
        bm = bmesh.new()
        front = [bm.verts.new((x, thickness / 2, z)) for x, z in outline]
        back = [bm.verts.new((x, -thickness / 2, z)) for x, z in outline]
        bm.faces.new(front)
        bm.faces.new(list(reversed(back)))
        n = len(outline)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((front[i], back[i], back[j], front[j]))
        bm.transform(matrix)
        return self._finish(name, bm, color, bone, smooth=False, rough=rough)

    def hull(self, name, length, beam, gunwale, keel, color, bone, inner_color=None, sheer=0.3, keel_rise=0.6,
             stations=20, ring=12, thickness=0.035, strake_color=None, strakes=(0.2, 0.4), offset=(0, 0, 0)):
        """Корпус лодки, нос в -Y: наружная обшивка, внутренняя обшивка с планширем и линии досок внакрой.
        offset сдвигает корпус целиком (лодка у причала)."""
        off = V(offset)

        def pt(i, j, inner):
            t = -1 + 2 * i / stations
            w, zg, zk = hull_section(t, beam, gunwale, keel, sheer, keel_rise)
            if inner:
                w, zk = max(0.0, w - thickness), zk + thickness
            phi = math.pi * j / ring
            return V((w * math.cos(phi), t * length / 2, zg - (zg - zk) * math.sin(phi))) + off

        bm = bmesh.new()
        o = [[bm.verts.new(pt(i, j, False)) for j in range(ring + 1)] for i in range(stations + 1)]
        for i in range(stations):
            for j in range(ring):
                bm.faces.new((o[i][j], o[i + 1][j], o[i + 1][j + 1], o[i][j + 1]))
        self._finish(name, bm, color, bone)

        bm = bmesh.new()
        o = [[bm.verts.new(pt(i, j, False)) for j in (0, ring)] for i in range(stations + 1)]
        n = [[bm.verts.new(pt(i, j, True)) for j in range(ring + 1)] for i in range(stations + 1)]
        for i in range(stations):
            for j in range(ring):
                bm.faces.new((n[i][j], n[i][j + 1], n[i + 1][j + 1], n[i + 1][j]))
            for k, j in ((0, 0), (1, ring)):  # планширь: полоска между наружной и внутренней обшивкой
                bm.faces.new((o[i][k], n[i][j], n[i + 1][j], o[i + 1][k]))
        self._finish(name + "_inner", bm, inner_color or color, bone)

        for s in strakes if strake_color else ():
            for side, phi in (("L", s * math.pi), ("R", (1 - s) * math.pi)):
                pts = []
                for i in range(0, stations + 1, 2):
                    t = -1 + 2 * i / stations
                    w, zg, zk = hull_section(t, beam, gunwale, keel, sheer, keel_rise)
                    pts.append(V((w * math.cos(phi) * 1.02, t * length / 2, zg - (zg - zk) * math.sin(phi))) + off)
                for k, (a, b) in enumerate(zip(pts[1:-2], pts[2:-1])):
                    self.limb(f"{name}_strake{int(s * 100)}_{k}.{side}", a, b, 0.012, strake_color, bone, overlap=0.4, u=6, v=4)

    def ring(self, name, center, radius, r, color, bone, segs=16):
        """Тонкое горизонтальное кольцо из отрезков (верёвка, обод сети)."""
        c = V(center)
        pts = [c + V((radius * math.cos(2 * math.pi * i / segs), radius * math.sin(2 * math.pi * i / segs), 0))
               for i in range(segs + 1)]
        for k, (a, b) in enumerate(zip(pts, pts[1:])):
            self.limb(f"{name}{k}", a, b, r, color, bone, overlap=0.5, u=6, v=4)

    # ------------------------------------------------------------------ сцена и рендер
    def stage(self, radius=1.3, water=False):
        """Подставка для превью: зелёный круг земли или синий круг воды (подводная часть корпуса под ним скрыта)."""
        bm = bmesh.new()
        for i in range(48):
            a = 2 * math.pi * i / 48
            bm.verts.new((radius * math.cos(a), radius * math.sin(a), 0))
        bm.faces.new(bm.verts)
        me = bpy.data.meshes.new("ground")
        bm.to_mesh(me)
        bm.free()
        me.materials.append(self.mat("#3f6f8f", 0.25) if water else self.mat("#7a8a6a", 0.95))
        self.col.objects.link(bpy.data.objects.new("ground", me))

        world = bpy.data.worlds.new("World")
        self.scene.world = world
        try:
            world.use_nodes = True
        except Exception:
            pass
        bg = world.node_tree.nodes.get("Background")
        bg.inputs["Color"].default_value = (0.45, 0.50, 0.60, 1.0)
        bg.inputs["Strength"].default_value = 0.9

        sun_data = bpy.data.lights.new("sun", "SUN")
        sun_data.energy = 4.0
        sun_data.angle = math.radians(8)
        sun = bpy.data.objects.new("sun", sun_data)
        self.col.objects.link(sun)
        sun.rotation_euler = V((0.55, 0.55, -0.65)).to_track_quat("-Z", "Y").to_euler()

        cam_data = bpy.data.cameras.new("cam")
        cam_data.type = "ORTHO"
        self.cam = bpy.data.objects.new("cam", cam_data)
        self.col.objects.link(self.cam)
        self.scene.camera = self.cam

        s = self.scene
        s.render.engine = "CYCLES"
        s.cycles.device = "CPU"
        s.cycles.use_denoising = False
        s.view_settings.view_transform = "Standard"

    def shoot(self, az, el, path, center=(0, 0, 0.98), scale=2.9, res=900, samples=48):
        center = V(center)
        a, e = math.radians(az), math.radians(el)
        self.cam.data.ortho_scale = scale
        self.cam.location = center + V((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e))) * 10
        self.cam.rotation_euler = (center - self.cam.location).to_track_quat("-Z", "Y").to_euler()
        self.scene.cycles.samples = samples
        self.scene.render.resolution_x = self.scene.render.resolution_y = res
        self.scene.render.filepath = str(path)
        bpy.ops.render.render(write_still=True)

    def renders(self, closeup_center=(0, 0, 1.32), closeup_scale=1.3, back=True):
        """Превью позы покоя: общий вид с RTS-камеры, вид сзади (если back), крупный план."""
        self.out.mkdir(parents=True, exist_ok=True)
        self._apply({})  # поза по умолчанию: например, спрятать запасные инструменты
        self.shoot(45, 35, self.out / "front_right.png", center=self.view_center, scale=self.view_scale)
        if back:
            self.shoot(225, 35, self.out / "back_left.png", center=self.view_center, scale=self.view_scale)
        self.shoot(25, 22, self.out / "closeup.png", center=closeup_center, scale=closeup_scale)
        print("renders:", self.out)

    # ------------------------------------------------------------------ анимации
    def _apply(self, pose):
        pose = merge(self.default_pose, pose)
        for b in self.pb:
            b.rotation_quaternion = (1, 0, 0, 0)
            b.location = (0, 0, 0)
            b.scale = (1, 1, 1)
        for name, s in pose.get("scale", {}).items():
            self.pb[name].scale = (s, s, s)
        for name, (rx, ry, rz) in pose.get("rot", {}).items():
            r = Euler((math.radians(rx), math.radians(ry), math.radians(rz)), "XYZ").to_matrix()
            m = self.rest[name]
            self.pb[name].rotation_quaternion = (m.inverted() @ r @ m).to_quaternion()
        for name, vec in pose.get("loc", {}).items():
            self.pb[name].location = self.rest[name].inverted() @ V(vec)

    def single_bone_rig(self):
        """Скелет из одной кости: для снарядов и других неанимированных моделей."""
        self.rig({"root": ((0, 0, 0), (0, 0, 0.1), None)})

    def clip(self, name, keys, loop, end=None, close=True):
        """keys: [(кадр, поза)]. У зацикленных клипов в конец добавляется копия первой позы
        на кадре end (по умолчанию через тот же шаг, что между первыми двумя позами).
        close=False: замыкающую позу клип уже содержит сам (например, колесо повернулось на 90°,
        что выглядит как начало, но поворот должен идти вперёд, а не назад)."""
        if loop and close:
            keys = keys + [(end if end is not None else keys[-1][0] + (keys[1][0] - keys[0][0]), keys[0][1])]
        act = bpy.data.actions.new(name)
        act.use_fake_user = True
        self.arm.animation_data_create()
        self.arm.animation_data.action = act
        prev = {}
        for frame, pose in keys:
            self._apply(pose)
            for b in self.pb:  # знак кватерниона согласуем с прошлым ключом, чтобы поворот не шёл «длинной дорогой»
                q = b.rotation_quaternion.copy()
                if b.name in prev:
                    q.make_compatible(prev[b.name])
                b.rotation_quaternion = q
                prev[b.name] = q
            for b in self.pb:
                b.keyframe_insert("rotation_quaternion", frame=frame, group=b.name)
                b.keyframe_insert("location", frame=frame, group=b.name)
                b.keyframe_insert("scale", frame=frame, group=b.name)
        act.use_frame_range = True
        act.frame_start, act.frame_end = keys[0][0], keys[-1][0]
        act.use_cyclic = loop
        frames = [k[0] for k in keys[: len(keys) - (1 if loop else 0)]]  # замыкающая поза в миниатюры не идёт
        self.clips[name] = (act, frames)
        print(f"clip {name}: {len(frames)} key poses, frames {keys[0][0]}-{keys[-1][0]}, loop={loop}")

    def thumbnails(self):
        """Миниатюра каждой ключевой позы: renders/<юнит>/anim/<клип>_<i>.png (лист склеивает run.ps1)."""
        d = self.out / "anim"
        d.mkdir(parents=True, exist_ok=True)
        for old in d.glob("*.png"):
            old.unlink()
        for name, (act, frames) in self.clips.items():
            self.arm.animation_data.action = act
            k = self.view_scale / 2.9
            if name == "death":
                view = self.death_view or dict(center=(0, -0.55 * k, self.view_center.z * 0.6), scale=self.view_scale * 1.24)
            else:
                view = dict(center=self.view_center, scale=self.view_scale)
            for i, fr in enumerate(frames):
                self.scene.frame_set(fr)
                self.shoot(45, 35, d / f"{name}_{i}.png", res=300, samples=12, **view)
        print("thumbnails:", d)

    # ------------------------------------------------------------------ сохранение и экспорт
    def _hide_in_rest(self):
        """Прячет в позе покоя GLB кости, спрятанные по умолчанию (scale HIDDEN в default_pose).

        Огонь, обломки, запасные инструменты, сеть прячет анимация масштабом кости. Без анимации (окно импорта Godot,
        просмотрщики glTF) видна поза покоя, где они на месте. Поэтому узлам этих костей в GLB ставится масштаб
        покоя HIDDEN. Матрицы привязки (inverseBindMatrices) не меняются, геометрия остаётся полного размера, а
        клипы задают масштаб явно, так что в анимациях всё как прежде. Godot берёт позу покоя кости из узла.
        """
        hidden = sorted(b for b, s in self.default_pose.get("scale", {}).items() if s == HIDDEN)
        if not hidden:
            return
        data = self.glb.read_bytes()
        magic, version, _ = struct.unpack_from("<4sII", data, 0)
        jlen, jtype = struct.unpack_from("<I4s", data, 12)
        assert magic == b"glTF" and jtype == b"JSON"
        gltf = json.loads(data[20:20 + jlen])
        rest = data[20 + jlen:]
        nodes = {n.get("name"): n for n in gltf["nodes"]}
        missing = [b for b in hidden if b not in nodes]
        if missing:
            raise RuntimeError(f"в GLB нет узлов костей {missing}")
        for b in hidden:
            nodes[b]["scale"] = [HIDDEN] * 3
        js = json.dumps(gltf, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
        js += b" " * (-len(js) % 4)
        out = struct.pack("<4sII", b"glTF", version, 12 + 8 + len(js) + len(rest)) + struct.pack("<I4s", len(js), b"JSON")
        self.glb.write_bytes(out + js + rest)
        print("hidden in rest pose:", ", ".join(hidden))

    def save_and_export(self):
        if self.clips:
            self.arm.animation_data.action = self.clips.get("idle", next(iter(self.clips.values())))[0]
        self.scene.frame_set(0)
        self.blend.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.wm.save_as_mainfile(filepath=str(self.blend))

        # Склейка всех деталей в один меш: в Godot юнит станет одним MeshInstance3D (по поверхности на материал),
        # а не сотней узлов. Группы вершин (привязка к костям) при склейке сохраняются.
        n_parts = len(self.parts)
        bpy.ops.object.select_all(action="DESELECT")
        for ob in self.parts:
            ob.select_set(True)
        bpy.context.view_layer.objects.active = self.parts[0]
        bpy.ops.object.join()
        merged = bpy.context.view_layer.objects.active
        merged.name = merged.data.name = f"{self.name}_mesh"
        self.parts = [merged]
        print(f"joined {n_parts} parts into one mesh")

        self.glb.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.object.select_all(action="DESELECT")
        for ob in [self.arm] + self.parts:
            ob.select_set(True)
        bpy.context.view_layer.objects.active = self.arm
        bpy.ops.export_scene.gltf(filepath=str(self.glb), export_format="GLB", use_selection=True,
                                  export_animations=bool(self.clips), export_animation_mode="ACTIONS")
        self._hide_in_rest()
        glb_merge.merge(self.glb)  # детали одного материала-класса — в один примитив, цвета в вершинах
        with open(self.glb, "rb") as f:
            f.read(12)
            n, _ = struct.unpack("<I4s", f.read(8))
            gltf = json.loads(f.read(n))
        anims = sorted(a.get("name") for a in gltf.get("animations", []))
        polys = sum(len(o.data.polygons) for o in self.parts)
        print(f"exported: {self.glb} | {os.path.getsize(self.glb)} bytes | meshes {len(gltf['meshes'])} | polygons {polys} | "
              f"joints {len(gltf['skins'][0]['joints'])} | materials {len(gltf.get('materials', []))} | animations {anims}")
        if sorted(self.clips) != anims:
            raise RuntimeError(f"в GLB не те анимации: {anims}, ожидались {sorted(self.clips)}")
