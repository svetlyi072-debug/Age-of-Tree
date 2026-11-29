r"""Общее для карт: сетка клеток, рельеф, расстановка ресурсов, сцена-превью, экспорт для игры.

Координаты. Карта n×n клеток по 2 м. Клетка (i, j): i растёт по оси X, j — по оси Z Godot (на юг, к камере).
В Godot клетка (i, j) занимает квадрат x ∈ [2i, 2i+2], z ∈ [2j, 2j+2], высота — ось Y.
В Blender (Z вверх) та же точка: (x, -z, y). Вершины рельефа лежат в углах клеток: (n+1)×(n+1).

Экспорт в godot/assets/maps/<карта>/:
  <карта>.glb         рельеф (куски по 50×50 клеток, цвета в вершинах), вода, морское дно, декор;
  <карта>.json        старты, ресурсы (тип, модель, клетка, размер, позиция, поворот, масштаб), пути к моделям;
  <карта>_height.bin  высоты вершин, float32 little-endian, (n+1)×(n+1), строка за строкой по j;
  minimap.png         миникарта n×n пикселей (пиксель = клетка, верх = север, j = 0).
"""
import json
import math
import os
import random
import struct
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector as V, noise

import aot
import glb_merge

CELL = 2.0


def smoothstep(a, b, x):
    t = (x - a) / (b - a) if b != a else (1.0 if x >= a else 0.0)
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def fbm(x, y, seed, octaves=4):
    """Фрактальный шум примерно в [-0.7, 0.7]."""
    s = tot = 0.0
    a = f = 1.0
    for _ in range(octaves):
        s += a * noise.noise(V((x * f + seed * 17.13, y * f - seed * 9.71, seed * 3.37)))
        tot += a
        a *= 0.5
        f *= 2.0
    return s / tot


def srgb(hexcol):
    return tuple(int(hexcol[k:k + 2], 16) / 255 for k in (1, 3, 5))


def lin_rgb(c):
    return tuple(aot._lin(x) for x in c)


def mix(c1, c2, t):
    return tuple(a + (b - a) * t for a, b in zip(c1, c2))


FREE, TAKEN, RESERVED, KEEP_CLEAR = 0, 1, 2, 3


class Map:
    def __init__(self, map_id, title, n, biome, seed):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.id, self.title, self.n, self.biome = map_id, title, n, biome
        self.rnd = random.Random(seed)
        self.h = [[0.0] * (n + 1) for _ in range(n + 1)]  # h[j][i]
        self.occ = bytearray(n * n)
        self.entities, self.starts, self.models = [], [], {}
        self.decor, self.liquids = [], []
        self.meta = {}  # дополнительные поля JSON (жидкость, цвет неба и т. п.)
        self.scene = bpy.context.scene
        self.col = self.scene.collection
        self.out_dir = aot.REPO / "godot" / "assets" / "maps" / map_id
        self.render_dir = aot.REPO / "blender" / "renders" / "maps" / map_id
        self.blend = aot.REPO / "blender" / "models" / "maps" / f"{map_id}.blend"
        # карта для мода: AOT_MAP_OUT=<папка сборки мода> — файлы в <папка>/assets/maps/<карта>/, превью и .blend рядом
        out = os.environ.get("AOT_MAP_OUT")
        if out:
            base = Path(out)
            self.out_dir = base / "assets" / "maps" / map_id
            self.render_dir = base / "_renders" / map_id
            self.blend = base / "_renders" / f"{map_id}.blend"

    # ------------------------------------------------------------------ рельеф
    def set_heights(self, fn):
        n = self.n
        for j in range(n + 1):
            row = self.h[j]
            for i in range(n + 1):
                row[i] = fn(i, j)

    def height_at(self, gi, gj):
        """Высота в точке, заданной в клетках (дробные координаты), билинейно."""
        n = self.n
        gi, gj = max(0.0, min(n - 1e-6, gi)), max(0.0, min(n - 1e-6, gj))
        i, j = int(gi), int(gj)
        fx, fy = gi - i, gj - j
        h = self.h
        top = h[j][i] * (1 - fx) + h[j][i + 1] * fx
        bot = h[j + 1][i] * (1 - fx) + h[j + 1][i + 1] * fx
        return top * (1 - fy) + bot * fy

    def corners(self, i, j):
        h = self.h
        return h[j][i], h[j][i + 1], h[j + 1][i], h[j + 1][i + 1]

    def cell_h(self, i, j):
        return sum(self.corners(i, j)) / 4

    def is_land(self, i, j, min_h=0.5):
        return 0 <= i < self.n and 0 <= j < self.n and min(self.corners(i, j)) > min_h

    # ------------------------------------------------------------------ клетки
    def get(self, i, j):
        return self.occ[j * self.n + i]

    def put(self, i, j, v):
        self.occ[j * self.n + i] = v

    def area(self, i0, j0, size):
        return ((i, j) for j in range(j0, j0 + size) for i in range(i0, i0 + size))

    def can_place(self, i0, j0, size=1, min_h=0.5):
        n = self.n
        if i0 < 0 or j0 < 0 or i0 + size > n or j0 + size > n:
            return False
        return all(self.get(i, j) == FREE and self.is_land(i, j, min_h) for i, j in self.area(i0, j0, size))

    def keep_clear_ring(self, i0, j0, size, width=1):
        for j in range(j0 - width, j0 + size + width):
            for i in range(i0 - width, i0 + size + width):
                if 0 <= i < self.n and 0 <= j < self.n and self.get(i, j) == FREE:
                    self.put(i, j, KEEP_CLEAR)

    def reserve_disc(self, ci, cj, r):
        for j in range(int(cj - r) - 1, int(cj + r) + 2):
            for i in range(int(ci - r) - 1, int(ci + r) + 2):
                if 0 <= i < self.n and 0 <= j < self.n and (i + 0.5 - ci) ** 2 + (j + 0.5 - cj) ** 2 <= r * r:
                    self.put(i, j, RESERVED)

    # ------------------------------------------------------------------ объекты
    def model(self, name, res_path):
        self.models[name] = res_path

    def add(self, kind, model, i0, j0, size=1, rot=None, scale=1.0, sink=0.05, mark=True, floor="center", jitter=0.0):
        """Ресурс в клетках [i0, i0+size)×[j0, j0+size). floor: высота по центру или по самой низкой вершине.
        jitter — случайный сдвиг от центра клетки (доля клетки), чтобы лес не стоял ровной сеткой."""
        ci = i0 + size / 2 + self.rnd.uniform(-jitter, jitter)
        cj = j0 + size / 2 + self.rnd.uniform(-jitter, jitter)
        if floor == "min":
            y = min(self.h[j][i] for j in range(j0, j0 + size + 1) for i in range(i0, i0 + size + 1))
        elif floor == "water":
            y = 0.0
        else:
            y = self.height_at(ci, cj)
        if mark:
            for i, j in self.area(i0, j0, size):
                self.put(i, j, TAKEN)
        e = dict(type=kind, model=model, cell=[i0, j0], size=[size, size],
                 pos=[round(ci * CELL, 2), round(y - sink, 3), round(cj * CELL, 2)],
                 rot=round(self.rnd.uniform(0, 360) if rot is None else rot, 1), scale=round(scale, 3))
        self.entities.append(e)
        return e

    def add_start(self, ci, cj):
        y = self.height_at(ci, cj)
        self.starts.append(dict(cell=[ci, cj], pos=[round(ci * CELL, 2), round(y, 3), round(cj * CELL, 2)]))

    # ------------------------------------------------------------------ сцена
    def _vertex_color_material(self, name, rough=0.95):
        m = bpy.data.materials.new(name)
        try:
            m.use_nodes = True
        except Exception:
            pass
        nt = m.node_tree
        bsdf = nt.nodes.get("Principled BSDF")
        vc = nt.nodes.new("ShaderNodeVertexColor")
        vc.layer_name = "Col"
        nt.links.new(vc.outputs["Color"], bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = rough
        return m

    def build_terrain(self, color_fn, chunk=50):
        """Рельеф кусками chunk×chunk клеток. color_fn(i, j) -> sRGB (0..1) для вершины. Нормали — по всей карте,
        поэтому швов между кусками не видно."""
        n, h = self.n, self.h
        mat = self._vertex_color_material("terrain")
        self.terrain = []
        colors = [[lin_rgb(color_fn(i, j)) for i in range(n + 1)] for j in range(n + 1)]

        def normal(i, j):
            hl, hr = h[j][max(i - 1, 0)], h[j][min(i + 1, n)]
            hu, hd = h[max(j - 1, 0)][i], h[min(j + 1, n)][i]
            return V((-(hr - hl) / (2 * CELL), (hd - hu) / (2 * CELL), 1.0)).normalized()

        for cj in range(0, n, chunk):
            for ci in range(0, n, chunk):
                ni, nj = min(chunk, n - ci), min(chunk, n - cj)
                verts, cols, norms = [], [], []
                for j in range(cj, cj + nj + 1):
                    for i in range(ci, ci + ni + 1):
                        verts.append((i * CELL, -j * CELL, h[j][i]))
                        cols.extend((*colors[j][i], 1.0))
                        norms.append(normal(i, j))
                w = ni + 1
                faces = []
                for j in range(nj):
                    for i in range(ni):
                        a = j * w + i
                        faces.append((a, a + w, a + w + 1, a + 1))
                me = bpy.data.meshes.new(f"terrain_{ci // chunk}_{cj // chunk}")
                me.from_pydata(verts, [], faces)
                me.polygons.foreach_set("use_smooth", [True] * len(faces))
                ca = me.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
                ca.data.foreach_set("color", cols)
                try:
                    me.normals_split_custom_set_from_vertices(norms)
                except AttributeError:  # на случай смены API в новых Blender
                    pass
                me.materials.append(mat)
                ob = bpy.data.objects.new(me.name, me)
                self.col.objects.link(ob)
                self.terrain.append(ob)
        print(f"terrain: {len(self.terrain)} chunks, {(n + 1) ** 2} vertices")

    def plane(self, name, z, half, center, color, alpha=1.0, rough=0.5, glow=0.0):
        """Горизонтальный прямоугольник: half — полуразмер (число или (по x, по y)); glow — сила свечения (лава)."""
        bm = bmesh.new()
        cx, cy = center
        hx, hy = (half, half) if isinstance(half, (int, float)) else half
        vs = [bm.verts.new((cx + sx * hx, cy + sy * hy, z)) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        bm.faces.new(vs)
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        m = bpy.data.materials.new(name)
        try:
            m.use_nodes = True
        except Exception:
            pass
        bsdf = m.node_tree.nodes.get("Principled BSDF")
        bsdf.inputs["Base Color"].default_value = (*lin_rgb(srgb(color)), 1.0)
        bsdf.inputs["Roughness"].default_value = rough
        if alpha < 1.0:
            bsdf.inputs["Alpha"].default_value = alpha
        if glow > 0:
            bsdf.inputs["Emission Color"].default_value = (*lin_rgb(srgb(color)), 1.0)
            bsdf.inputs["Emission Strength"].default_value = glow
        me.materials.append(m)
        ob = bpy.data.objects.new(name, me)
        self.col.objects.link(ob)
        return ob

    def build_water(self, color="#3d6f8c", alpha=0.82, floor="#22384a", floor_z=-8.0):
        """Вода на уровне 0 с запасом за краями карты и тёмное дно под ней."""
        c = (self.n * CELL / 2, -self.n * CELL / 2)
        half = self.n * CELL * 0.85
        self.liquids.append(self.plane("water", 0.0, half, c, color, alpha=alpha, rough=0.12))
        self.liquids.append(self.plane("sea_floor", floor_z, half, c, floor, rough=1.0))

    def add_liquid(self, name, kind, x0, x1, z0, z1, floor=True):
        """Жидкость на уровне 0 над прямоугольником [x0, x1]×[z0, z1] в метрах Godot (можно шире карты).
        kind: "water" или "lava" (светится, непрозрачная)."""
        c = ((x0 + x1) / 2, -(z0 + z1) / 2)
        half = ((x1 - x0) / 2, (z1 - z0) / 2)
        if kind == "lava":
            self.liquids.append(self.plane(name, 0.0, half, c, "#ff5a1a", rough=0.6, glow=1.6))
        else:
            self.liquids.append(self.plane(name, 0.0, half, c, "#3d7f94", alpha=0.82, rough=0.12))
            if floor:
                self.liquids.append(self.plane(name + "_floor", -8.0, half, c, "#22384a", rough=1.0))

    def decor_poly(self, name, verts, faces, color, rough=0.8):
        """Неигровой декор (льдины, камешки): уходит в GLB карты вместе с рельефом."""
        u = _Painter.instance()
        bm = bmesh.new()
        vs = [bm.verts.new(V(v)) for v in verts]
        for f in faces:
            bm.faces.new([vs[k] for k in f])
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        me.materials.append(u.mat(color, rough))
        ob = bpy.data.objects.new(name, me)
        self.col.objects.link(ob)
        self.decor.append(ob)
        return ob

    # ------------------------------------------------------------------ превью с моделями ресурсов
    def _import_mesh(self, glb):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(glb))
        new = [o for o in bpy.data.objects if o not in before]
        dg = bpy.context.evaluated_depsgraph_get()
        # импортёр glTF добавляет свою сферу-форму для костей: берём меш модели (у него больше всего вершин)
        mesh_obj = max((o for o in new if o.type == "MESH"), key=lambda o: len(o.data.vertices))
        me = bpy.data.meshes.new_from_object(mesh_obj.evaluated_get(dg))
        me.transform(mesh_obj.matrix_world)
        for o in new:
            bpy.data.objects.remove(o, do_unlink=True)
        return me

    def place_preview(self):
        """Расставляет в сцене копии моделей ресурсов (общие данные меша), только для превью и .blend."""
        meshes = {name: self._import_mesh(aot.REPO / "godot" / res[len("res://"):]) for name, res in self.models.items()
                  if any(e["model"] == name for e in self.entities)}
        props = bpy.data.collections.new("resources")
        self.col.children.link(props)
        for k, e in enumerate(self.entities):
            ob = bpy.data.objects.new(f"{e['type']}_{k}", meshes[e["model"]])
            x, y, z = e["pos"]
            ob.location = (x, -z, y)
            ob.rotation_euler = (0, 0, math.radians(e["rot"]))
            ob.scale = (e["scale"],) * 3
            props.objects.link(ob)
        print(f"preview: {len(self.entities)} objects, {len(meshes)} models")

    # ------------------------------------------------------------------ рендер
    def setup_render(self):
        s = self.scene
        world = bpy.data.worlds.new("World")
        s.world = world
        try:
            world.use_nodes = True
        except Exception:
            pass
        bg = world.node_tree.nodes.get("Background")
        bg.inputs["Color"].default_value = (0.55, 0.60, 0.70, 1.0)
        bg.inputs["Strength"].default_value = 0.6
        sun_data = bpy.data.lights.new("sun", "SUN")
        sun_data.energy = 2.6
        sun_data.angle = math.radians(4)
        sun = bpy.data.objects.new("sun", sun_data)
        self.col.objects.link(sun)
        sun.rotation_euler = V((0.55, 0.45, -0.70)).to_track_quat("-Z", "Y").to_euler()
        cam_data = bpy.data.cameras.new("cam")
        cam_data.type = "ORTHO"
        cam_data.clip_end = 6000
        self.cam = bpy.data.objects.new("cam", cam_data)
        self.col.objects.link(self.cam)
        s.camera = self.cam
        s.render.engine = "CYCLES"
        s.cycles.device = "CPU"
        s.view_settings.view_transform = "Standard"
        s.view_settings.exposure = -0.35  # снег почти белый: без этого пересвечен
        try:
            s.cycles.use_denoising = True
        except Exception:
            pass

    def shoot(self, name, center_cells, az, el, scale, res=(1600, 1000), samples=24):
        """center_cells: (i, j) точки, на которую смотрит камера; az, el в градусах (az 0 — с юга)."""
        ci, cj = center_cells
        c = V((ci * CELL, -cj * CELL, self.height_at(ci, cj)))
        a, e = math.radians(az), math.radians(el)
        self.cam.data.ortho_scale = scale
        self.cam.location = c + V((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e))) * 2500
        self.cam.rotation_euler = (c - self.cam.location).to_track_quat("-Z", "Y").to_euler()
        s = self.scene
        s.cycles.samples = samples
        s.render.resolution_x, s.render.resolution_y = res
        self.render_dir.mkdir(parents=True, exist_ok=True)
        s.render.filepath = str(self.render_dir / f"{name}.png")
        bpy.ops.render.render(write_still=True)
        print("render:", s.render.filepath)

    # ------------------------------------------------------------------ экспорт
    def export(self, minimap_fn):
        n = self.n
        self.out_dir.mkdir(parents=True, exist_ok=True)
        # высоты
        flat = [self.h[j][i] for j in range(n + 1) for i in range(n + 1)]
        (self.out_dir / f"{self.id}_height.bin").write_bytes(struct.pack(f"<{len(flat)}f", *flat))
        # миникарта
        img = bpy.data.images.new("minimap", n, n, alpha=False)
        img.colorspace_settings.name = "sRGB"
        px = [0.0] * (n * n * 4)
        for j in range(n):
            r = n - 1 - j  # у изображения в Blender первая строка снизу
            for i in range(n):
                c = minimap_fn(i, j)
                k = (r * n + i) * 4
                px[k:k + 4] = (*c, 1.0)
        img.pixels.foreach_set(px)
        img.filepath_raw = str(self.out_dir / "minimap.png")
        img.file_format = "PNG"
        img.save()
        # данные
        res = f"res://assets/maps/{self.id}/"
        data = dict(id=self.id, title=self.title, biome=self.biome, size=[n, n], cell_size=CELL, water_level=0.0,
                    terrain=res + f"{self.id}.glb",
                    heightmap=dict(file=res + f"{self.id}_height.bin", format="float32 little-endian",
                                   width=n + 1, height=n + 1,
                                   note="высоты в углах клеток: индекс j*(n+1)+i, точка (x=2i, z=2j)"),
                    minimap=res + "minimap.png",
                    coords="Godot: клетка (i, j) — квадрат x∈[2i,2i+2], z∈[2j,2j+2]; pos — центр объекта (x, y, z); "
                           "rot — поворот вокруг Y в градусах; клетка суши: все 4 угла выше 0.5 м",
                    models=self.models, **self.meta, starts=self.starts, entities=self.entities)
        (self.out_dir / f"{self.id}.json").write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")),
                                                      encoding="utf-8")
        # GLB: рельеф, вода, дно, декор
        bpy.ops.object.select_all(action="DESELECT")
        for ob in self.terrain + self.liquids + self.decor:
            ob.select_set(True)
        glb = self.out_dir / f"{self.id}.glb"
        bpy.ops.export_scene.gltf(filepath=str(glb), export_format="GLB", use_selection=True, export_animations=False)
        with open(glb, "rb") as f:
            f.read(12)
            ln, _ = struct.unpack("<I4s", f.read(8))
            g = json.loads(f.read(ln))
        has_color = any("COLOR_0" in p["attributes"] for m in g["meshes"] for p in m["primitives"])
        glb_merge.srgb_vertex_colors(glb)  # Godot читает цвета вершин как sRGB
        counts = {}
        for e in self.entities:
            counts[e["type"]] = counts.get(e["type"], 0) + 1
        print(f"exported: {glb} | meshes {len(g['meshes'])} | vertex colors {has_color} | starts {len(self.starts)} | "
              f"entities {counts}")
        if not has_color:
            raise RuntimeError("в GLB рельефа нет цветов вершин")

    def save_blend(self):
        self.blend.parent.mkdir(parents=True, exist_ok=True)
        bpy.ops.wm.save_as_mainfile(filepath=str(self.blend))


class _Painter:
    """Кэш материалов по цвету для декора (как Unit.mat, но без юнита)."""
    _inst = None

    def __init__(self):
        self._mats = {}

    @classmethod
    def instance(cls):
        if cls._inst is None:
            cls._inst = cls()
        return cls._inst

    def mat(self, hexcol, rough=0.8):
        key = (hexcol, rough)
        if key not in self._mats:
            m = bpy.data.materials.new("m_" + hexcol.lstrip("#"))
            try:
                m.use_nodes = True
            except Exception:
                pass
            bsdf = m.node_tree.nodes.get("Principled BSDF")
            bsdf.inputs["Base Color"].default_value = (*lin_rgb(srgb(hexcol)), 1.0)
            bsdf.inputs["Roughness"].default_value = rough
            self._mats[key] = m
        return self._mats[key]


# ====================================================================== биомы и общая расстановка
ENV_RES = "res://assets/models/environment/"
ANIMAL_RES = "res://assets/models/animals/"
FISH_SPOT = "fish_spot"  # одна модель рыбного места на все водные карты (лежит в snow/)

# модели ресурсов по биомам: деревья с весами, горы (a/b/c = 3/4/5 клеток), куст с едой, животные, пень
BIOMES = {
    "snow": dict(trees=[("spruce_a", 50), ("spruce_b", 30), ("spruce_c", 20)], bush="berry_bush",
                 animals=["reindeer"]),
    "desert": dict(trees=[("mesquite_a", 50), ("mesquite_b", 35), ("desert_palm", 15)], bush="prickly_pear",
                   animals=["deer"]),
    "jungle": dict(trees=[("kapok", 20), ("jungle_tree", 55), ("jungle_palm", 25)], bush="banana_bush",
                   animals=["boar", "deer"]),
    "hell": dict(trees=[("dead_tree_a", 55), ("dead_tree_b", 45)], bush="ember_bush", animals=["hell_boar"]),
}
MOUNTAIN_SIZE = {"a": 3, "b": 4, "c": 5}


def edge_dist(i, j, n, corner):
    """Расстояние (в клетках) от края карты n×n вглубь; углы скруглены радиусом corner."""
    hx = abs(i - n / 2) - (n / 2 - corner)
    hy = abs(j - n / 2) - (n / 2 - corner)
    outside = math.hypot(max(hx, 0.0), max(hy, 0.0))
    inside = min(max(hx, hy), 0.0)
    return corner - (outside + inside)


class Placer:
    """Расстановка ресурсов на карте: горы, леса, кусты, стада, рыба; одинаковый набор у каждого старта.
    Модели — ключи вида "<биом>_<модель>" (у животных и рыбы — просто имя), их пути регистрируются сами."""

    def __init__(self, m, starts, land_h=0.9):
        self.m, self.rnd, self.starts, self.land_h = m, m.rnd, starts, land_h
        self.kind_at, self.fish_cells = {}, []
        self.shallow = []
        self.stumps = {}

    # ---------------------------------------------------------------- модели
    def key(self, biome, name):
        k = f"{biome}_{name}"
        if k not in self.m.models:
            self.m.model(k, f"{ENV_RES}{biome}/{name}/{name}.glb")
        return k

    def tree_model(self, biome):
        names, weights = zip(*BIOMES[biome]["trees"])
        k = self.key(biome, self.rnd.choices(names, weights)[0])
        self.stumps[k] = self.key(biome, "stump")
        return k

    def mountain_model(self, biome, size=None):
        s = size or self.rnd.choices("abc", (45, 35, 20))[0]
        return self.key(biome, f"mountain_{s}")

    def animal_model(self, biome):
        name = self.rnd.choice(BIOMES[biome]["animals"])
        if name not in self.m.models:
            self.m.model(name, f"{ANIMAL_RES}{name}/{name}.glb")
        return name

    def fish_model(self):
        if FISH_SPOT not in self.m.models:
            self.m.model(FISH_SPOT, f"{ENV_RES}snow/{FISH_SPOT}/{FISH_SPOT}.glb")
        return FISH_SPOT

    # ---------------------------------------------------------------- одиночные объекты
    def d_start(self, i, j):
        return min(math.hypot(i - si, j - sj) for si, sj in self.starts)

    def mountain(self, i0, j0, model, min_start=0.0):
        size = MOUNTAIN_SIZE[model[-1]]
        if min_start and self.d_start(i0 + size / 2, j0 + size / 2) < min_start:
            return False
        if not self.m.can_place(i0, j0, size, min_h=self.land_h):
            return False
        self.m.add("mountain", model, i0, j0, size, floor="min", sink=0.15)
        self.m.keep_clear_ring(i0, j0, size)  # проход вокруг горы для добытчиков
        for c in self.m.area(i0, j0, size):
            self.kind_at[c] = "mountain"
        return True

    def tree(self, i, j, model):
        if not self.m.can_place(i, j, 1, min_h=self.land_h):
            return False
        self.m.add("tree", model, i, j, 1, scale=self.rnd.uniform(0.85, 1.15), jitter=0.3)
        self.kind_at[(i, j)] = "tree"
        return True

    def bush(self, i, j, model):
        if not self.m.can_place(i, j, 1, min_h=self.land_h):
            return False
        self.m.add("bush", model, i, j, 1, scale=self.rnd.uniform(0.85, 1.2), jitter=0.25)
        self.kind_at[(i, j)] = "bush"
        return True

    def fish(self, i, j, spacing):
        if self.m.get(i, j) != FREE or any(math.hypot(i - a, j - b) < spacing for a, b in self.fish_cells):
            return False
        self.m.add("fish", self.fish_model(), i, j, 1, floor="water", sink=0.0)
        self.fish_cells.append((i, j))
        self.kind_at[(i, j)] = "fish"
        return True

    def patch(self, fn, ci, cj, radius, count=None, density=None):
        """Пятно: count штук в радиусе или каждая клетка круга с вероятностью density. fn(i, j) -> bool."""
        placed = 0
        if density is not None:
            for j in range(int(cj - radius), int(cj + radius) + 1):
                for i in range(int(ci - radius), int(ci + radius) + 1):
                    d = math.hypot(i - ci, j - cj)
                    if d <= radius and self.rnd.random() < density * (1.0 - 0.4 * d / radius):
                        placed += fn(i, j)
            return placed
        for _ in range(count * 8):
            if placed >= count:
                break
            a, d = self.rnd.uniform(0, 2 * math.pi), self.rnd.uniform(0, radius)
            placed += fn(int(ci + d * math.cos(a)), int(cj + d * math.sin(a)))
        return placed

    def herd(self, ci, cj, count, biome):
        placed = 0
        model = self.animal_model(biome)  # стадо из одного вида
        for _ in range(count * 10):
            if placed >= count:
                break
            i, j = int(ci + self.rnd.uniform(-3, 3)), int(cj + self.rnd.uniform(-3, 3))
            if self.m.can_place(i, j, 1, min_h=self.land_h):  # животные ходят, клетку не занимают
                self.m.add("animal", model, i, j, 1, mark=False, sink=0.0)
                placed += 1
        return placed

    # ---------------------------------------------------------------- массовая расстановка
    def find_shallow(self, lo=-3.2, hi=-0.7, accept=None):
        n = self.m.n
        self.shallow = [(i, j) for j in range(n) for i in range(n)
                        if lo < self.m.cell_h(i, j) < hi and (accept is None or accept(i, j))]
        return self.shallow

    def start_kits(self, biome_at, fish_radius=70):
        """У каждого старта: большая и малая гора, две рощи, ягоды, стадо, две рыбы (если вода рядом)."""
        n = self.m.n
        for si, sj in self.starts:
            self.m.add_start(si, sj)
            self.m.reserve_disc(si, sj, 10)
        for si, sj in self.starts:
            b = biome_at(si, sj)
            base = math.atan2(n / 2 - sj, n / 2 - si)  # к центру карты
            for size, da in (("b", -0.65), ("a", 0.75)):
                for _ in range(80):
                    a, d = base + da + self.rnd.uniform(-0.3, 0.3), self.rnd.uniform(16, 22)
                    s = MOUNTAIN_SIZE[size]
                    if self.mountain(int(si + d * math.cos(a) - s / 2), int(sj + d * math.sin(a) - s / 2),
                                     self.mountain_model(b, size)):
                        break
                else:
                    raise RuntimeError(f"не удалось поставить гору у старта {si, sj}")
            for da, dist, rad in ((1.75, 17, 7), (-1.75, 19, 5)):
                a = base + da
                self.patch(lambda i, j: self.tree(i, j, self.tree_model(b)), si + dist * math.cos(a),
                           sj + dist * math.sin(a), rad, density=0.8)
            a = base + math.pi
            got = 0
            for dist in (13, 15, 17):
                got += self.patch(lambda i, j: self.bush(i, j, self.key(b, BIOMES[b]["bush"])),
                                  si + dist * math.cos(a), sj + dist * math.sin(a), 2.5, count=6 - got)
                if got >= 6:
                    break
            if got < 6:
                raise RuntimeError(f"мало кустов у старта {si, sj}")
            a = base - 0.05
            self.herd(si + 23 * math.cos(a), sj + 23 * math.sin(a), 4, b)
            near = sorted((c for c in self.shallow if math.hypot(c[0] - si, c[1] - sj) < fish_radius),
                          key=lambda c: math.hypot(c[0] - si, c[1] - sj))
            got = 0
            for c in near:
                got += self.fish(*c, spacing=6)
                if got == 2:
                    break

    def ranges(self, count, biome_at, accept=None, length=(5, 11), min_start=26):
        """Горные хребты: цепочки гор с поворотами, местами в два ряда. accept(i, j) — где может начаться хребет."""
        n = self.m.n
        for _ in range(count):
            for _ in range(300):
                i, j = self.rnd.randrange(20, n - 20), self.rnd.randrange(20, n - 20)
                if self.d_start(i, j) > min_start + 8 and self.m.is_land(i, j, self.land_h) and (accept is None or accept(i, j)):
                    break
            heading = self.rnd.uniform(0, 2 * math.pi)
            for _ in range(self.rnd.randint(*length)):
                model = self.mountain_model(biome_at(int(i), int(j)))
                s = MOUNTAIN_SIZE[model[-1]]
                self.mountain(int(i - s / 2), int(j - s / 2), model, min_start=min_start)
                if self.rnd.random() < 0.4:
                    side = heading + math.pi / 2 * self.rnd.choice((-1, 1))
                    m2 = self.mountain_model(biome_at(int(i), int(j)))
                    s2 = MOUNTAIN_SIZE[m2[-1]]
                    self.mountain(int(i + (s + 1.5) * math.cos(side) - s2 / 2), int(j + (s + 1.5) * math.sin(side) - s2 / 2),
                                  m2, min_start=min_start)
                step = s + self.rnd.uniform(1.5, 3.5)
                i, j = i + step * math.cos(heading), j + step * math.sin(heading)
                heading += self.rnd.uniform(-0.5, 0.5)
                if not (5 < i < n - 10 and 5 < j < n - 10):
                    break

    def count(self, kind):
        return sum(1 for e in self.m.entities if e["type"] == kind)

    def singles(self, total, biome_at, accept=None, min_start=26):
        """Одиночные горы, пока всего гор не станет total."""
        n = self.m.n
        for _ in range(total * 20):
            if self.count("mountain") >= total:
                break
            i, j = self.rnd.randrange(10, n - 10), self.rnd.randrange(10, n - 10)
            if accept is None or accept(i, j):
                self.mountain(i, j, self.mountain_model(biome_at(i, j)), min_start=min_start)

    def forests(self, prob, biome_at, target, min_start=13):
        """Леса: prob(i, j) — относительная густота (0..1); вероятности масштабируются так, чтобы деревьев
        получилось около target."""
        n = self.m.n
        cells = []
        for j in range(n):
            for i in range(n):
                if self.m.get(i, j) == FREE and self.d_start(i, j) >= min_start and self.m.is_land(i, j, self.land_h):
                    p = prob(i, j)
                    if p > 0:
                        cells.append((i, j, p))
        expected = sum(p for _, _, p in cells) or 1.0
        k = target / expected
        for i, j, p in cells:
            if self.rnd.random() < min(0.85, p * k):
                self.tree(i, j, self.tree_model(biome_at(i, j)))

    def bush_patches(self, count, biome_at, min_start=24, accept=None):
        n = self.m.n
        for _ in range(count):
            for _ in range(200):
                i, j = self.rnd.randrange(15, n - 15), self.rnd.randrange(15, n - 15)
                if self.d_start(i, j) > min_start and self.m.can_place(i, j, 1, self.land_h) and (accept is None or accept(i, j)):
                    b = biome_at(i, j)
                    self.patch(lambda a, c: self.bush(a, c, self.key(b, BIOMES[b]["bush"])), i, j, 3,
                               count=self.rnd.randint(4, 7))
                    break

    def herds(self, count, biome_at, min_start=30, accept=None):
        n = self.m.n
        for _ in range(count):
            for _ in range(200):
                i, j = self.rnd.randrange(15, n - 15), self.rnd.randrange(15, n - 15)
                if self.d_start(i, j) > min_start and self.m.can_place(i, j, 1, self.land_h) and (accept is None or accept(i, j)):
                    self.herd(i, j, self.rnd.randint(3, 5), biome_at(i, j))
                    break

    def fish_all(self, total, spacing=13):
        pool = self.shallow[:]
        self.rnd.shuffle(pool)
        for c in pool:
            if len(self.fish_cells) >= total:
                break
            self.fish(*c, spacing=spacing)

    def minimap(self, vertex_color, palette=None):
        pal = {"tree": srgb("#2f5a42"), "mountain": srgb("#6f737b"), "bush": srgb("#b0405a"), "fish": srgb("#d8ecf6")}
        pal.update(palette or {})

        def color(i, j):
            k = self.kind_at.get((i, j))
            return pal[k] if k else mix(vertex_color(i, j), vertex_color(i + 1, j + 1), 0.5)
        return color

    def finish(self, vertex_color, palette=None, shots=None, liquids=()):
        """Рельеф, жидкости, экспорт, превью. liquids: [(имя, "water"|"lava", x0, x1, z0, z1)] в метрах Godot."""
        m = self.m
        m.meta["stumps"] = self.stumps
        m.build_terrain(vertex_color)
        for liq in liquids:
            m.add_liquid(*liq)
        # области лавы и воды — игре (лава: корабли горят, порт не строится, вдоль неё каменный барьер)
        if liquids:
            m.meta["liquid_zones"] = [{"kind": k, "x0": x0, "x1": x1, "z0": z0, "z1": z1}
                                      for _, k, x0, x1, z0, z1 in liquids]
        m.export(self.minimap(vertex_color, palette))
        m.place_preview()
        m.setup_render()
        n = m.n
        m.shoot("top", (n / 2, n / 2), 0, 89.9, n * CELL * 1.02, res=(2000, 2000), samples=16)
        if os.environ.get("AOT_MAP_TOP_ONLY"):  # быстро: только вид сверху (картинка выбора карты)
            return
        m.shoot("overview", (n / 2, n / 2 + 10), 25, 40, 1000, res=(2000, 1250), samples=16)
        si, sj = self.starts[2 % len(self.starts)]
        m.shoot("start", (si + 4, sj - 4), 45, 40, 110, res=(1600, 1000), samples=32)
        for name, (ci, cj), scale in shots or ():
            m.shoot(name, (ci, cj), 45, 38, scale, res=(1600, 1000), samples=32)
        m.save_blend()
