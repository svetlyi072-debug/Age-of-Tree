//! Карта: чтение `<карта>.json` из Blender-экспорта и сборка сцены.
//!
//! Формат описан в `blender/lib/maps.py`. Рельеф, вода и декор лежат в одном GLB.
//! Неподвижные ресурсы (ели, горы, кусты) рисуются через MultiMesh: один узел на модель,
//! иначе десять тысяч деревьев стали бы десятью тысячами узлов со скелетами.
//! Животные и рыбные места анимированы, поэтому это отдельные сцены.

use std::collections::HashMap;

use godot::classes::multi_mesh::TransformFormat;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{
    AnimationPlayer, ArrayMesh, FileAccess, Mesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node3D, PackedScene, StandardMaterial3D,
    SurfaceTool,
};
use godot::prelude::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct MapData {
    pub id: String,
    pub title: String,
    pub size: [u32; 2],
    pub cell_size: f32,
    pub terrain: String,
    pub heightmap: HeightmapInfo,
    pub models: HashMap<String, String>,
    /// Цвет неба (фона) и солнца, "#rrggbb"; у карт без этих полей — значения по умолчанию.
    #[serde(default)]
    pub sky: Option<String>,
    #[serde(default)]
    pub sun: Option<String>,
    /// Пень, остающийся от каждой модели дерева (у Мидгарда поля нет — тогда модель "stump").
    #[serde(default)]
    pub stumps: HashMap<String, String>,
    pub starts: Vec<Start>,
    pub entities: Vec<Entity>,
    /// Жидкость карты: "water", "lava" или "lava+water" (тогда области каждой — в `liquid_zones`).
    #[serde(default)]
    pub liquid: Option<String>,
    /// Прямоугольники жидкостей в метрах Godot (как `liquids` в скрипте карты Blender).
    #[serde(default)]
    pub liquid_zones: Vec<LiquidZone>,
}

#[derive(Deserialize, Clone)]
pub struct LiquidZone {
    pub kind: String,
    pub x0: f32,
    pub x1: f32,
    pub z0: f32,
    pub z1: f32,
}

impl MapData {
    /// Лава ли жидкость в точке (x, z) в метрах: по зонам жидкостей; без зон — вся жидкость карты одного вида.
    pub fn lava_at(&self, x: f32, z: f32) -> bool {
        if let Some(zone) = self.liquid_zones.iter().find(|q| x >= q.x0 && x < q.x1 && z >= q.z0 && z < q.z1) {
            return zone.kind == "lava";
        }
        self.liquid.as_deref() == Some("lava")
    }
}

#[derive(Deserialize)]
pub struct HeightmapInfo {
    pub file: String,
    pub width: usize,
    pub height: usize,
}

#[derive(Deserialize)]
pub struct Start {
    pub pos: [f32; 3],
}

#[derive(Deserialize)]
#[allow(dead_code)] // cell и size понадобятся сетке проходимости и строительству
pub struct Entity {
    #[serde(rename = "type")]
    pub kind: String,
    pub model: String,
    pub cell: [i32; 2],
    pub size: [i32; 2],
    pub pos: [f32; 3],
    pub rot: f32,
    pub scale: f32,
}

impl Entity {
    /// Животные и рыбные места анимированы: им нужна своя сцена со скелетом.
    fn animated(&self) -> bool {
        self.kind == "animal" || self.kind == "fish"
    }

    pub fn transform(&self) -> Transform3D {
        let basis = Basis::from_axis_angle(Vector3::UP, self.rot.to_radians()).scaled(Vector3::splat(self.scale));
        Transform3D::new(basis, Vector3::new(self.pos[0], self.pos[1], self.pos[2]))
    }
}

/// Высоты в углах клеток, для камеры и (позже) для юнитов.
pub struct Heightmap {
    width: usize,
    height: usize,
    cell: f32,
    data: Vec<f32>,
}

impl Heightmap {
    /// Высота в углу клетки (i, j).
    pub fn corner(&self, i: i32, j: i32) -> f32 {
        let i = (i.max(0) as usize).min(self.width - 1);
        let j = (j.max(0) as usize).min(self.height - 1);
        self.data[j * self.width + i]
    }

    /// Высота рельефа в точке (x, z) мира, билинейно.
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let gx = (x / self.cell).clamp(0.0, (self.width - 1) as f32 - 0.001);
        let gz = (z / self.cell).clamp(0.0, (self.height - 1) as f32 - 0.001);
        let (i, j) = (gx as usize, gz as usize);
        let (fx, fz) = (gx - i as f32, gz - j as f32);
        let h = |i: usize, j: usize| self.data[j * self.width + i];
        let top = h(i, j) * (1.0 - fx) + h(i + 1, j) * fx;
        let bottom = h(i, j + 1) * (1.0 - fx) + h(i + 1, j + 1) * fx;
        top * (1.0 - fz) + bottom * fz
    }
}

pub fn load_data(path: &str) -> Result<MapData, String> {
    let text = crate::assets::text(path).unwrap_or_default();
    if text.is_empty() {
        return Err(format!("не удалось прочитать {path}"));
    }
    serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))
}

pub fn load_heightmap(map: &MapData) -> Result<Heightmap, String> {
    let info = &map.heightmap;
    let bytes = PackedByteArray::from(crate::assets::bytes(&info.file).unwrap_or_default().as_slice());
    let expected = info.width * info.height * 4;
    if bytes.len() != expected {
        return Err(format!("{}: {} байт, ожидалось {expected}", info.file, bytes.len()));
    }
    let data = bytes
        .as_slice()
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    Ok(Heightmap { width: info.width, height: info.height, cell: map.cell_size, data })
}

/// Контур модели на высоте от `y0` до `y1` (в осях модели): для каждого из `PROFILE_DIRS` направлений
/// (угол `atan2(z, x)`) — дальность камня от центра. Нужен, чтобы добытчик стоял вплотную к горе, а не у
/// края её квадрата клеток. Без видеокарты (`--headless`) меш пуст — тогда `None`.
pub const PROFILE_DIRS: usize = 48;

pub fn radial_profile(mesh: &Gd<Mesh>, y0: f32, y1: f32) -> Option<Vec<f32>> {
    use godot::classes::mesh::ArrayType;
    let n = PROFILE_DIRS;
    let mut r = vec![0.0f32; n];
    let mut any = false;
    for s in 0..mesh.get_surface_count() {
        let arrays = mesh.surface_get_arrays(s);
        let Some(verts) = arrays.get(ArrayType::VERTEX.ord() as usize).and_then(|v| v.try_to::<PackedVector3Array>().ok()) else { continue };
        let verts = verts.as_slice();
        let index: Vec<usize> = arrays
            .get(ArrayType::INDEX.ord() as usize)
            .and_then(|v| v.try_to::<PackedInt32Array>().ok())
            .map(|a| a.as_slice().iter().map(|&i| i as usize).collect())
            .filter(|v: &Vec<usize>| !v.is_empty())
            .unwrap_or_else(|| (0..verts.len()).collect());
        // точки по всему треугольнику (сетка барицентрических координат), а не только вершины
        const S: usize = 10;
        for t in index.chunks_exact(3) {
            let (Some(&a), Some(&b), Some(&c)) = (verts.get(t[0]), verts.get(t[1]), verts.get(t[2])) else { continue };
            for i in 0..=S {
                for j in 0..=S - i {
                    let p = a + (b - a) * (i as f32 / S as f32) + (c - a) * (j as f32 / S as f32);
                    if p.y < y0 || p.y > y1 {
                        continue;
                    }
                    let k = ((p.z.atan2(p.x) / std::f32::consts::TAU).rem_euclid(1.0) * n as f32) as usize % n;
                    let d = (p.x * p.x + p.z * p.z).sqrt();
                    if d > r[k] {
                        r[k] = d;
                        any = true;
                    }
                }
            }
        }
    }
    if !any {
        return None;
    }
    // направления без точек — по соседям
    let filled = r.clone();
    for k in 0..n {
        if filled[k] == 0.0 {
            let near = (1..n / 2).find_map(|d| {
                let (a, b) = (filled[(k + d) % n], filled[(k + n - d) % n]);
                (a > 0.0 || b > 0.0).then(|| a.max(b))
            });
            r[k] = near.unwrap_or(0.0);
        }
    }
    Some(r)
}

/// Меш первой MeshInstance3D в сцене модели (у наших GLB он один).
pub(crate) fn model_mesh(scene: &Gd<PackedScene>) -> Option<Gd<Mesh>> {
    let node = scene.instantiate()?;
    let mesh = node
        .find_children_ex("*")
        .type_("MeshInstance3D")
        .recursive(true)
        .owned(false)
        .done()
        .iter_shared()
        .find_map(|n| n.try_cast::<MeshInstance3D>().ok())
        .and_then(|mi| mi.get_mesh());
    node.free();
    mesh
}

/// Что создано на сцене для ресурсов карты: игра прячет срубленные деревья и выкопанные горы,
/// на месте деревьев ставит пни.
pub struct Spawned {
    /// MultiMesh неподвижных ресурсов по ключу модели.
    pub statics: HashMap<String, Gd<MultiMesh>>,
    /// Для каждого объекта JSON: (модель, номер экземпляра в MultiMesh) или анимированный узел.
    pub instance: Vec<Option<(String, i32)>>,
    pub animated: Vec<Option<Gd<Node3D>>>,
    /// Пни: MultiMesh с запасом мест; видимое число растёт по мере вырубки.
    pub stumps: HashMap<String, Gd<MultiMesh>>,
    /// Контур гор по модели (см. `radial_profile`): где стоять добытчикам.
    pub profiles: HashMap<String, Vec<f32>>,
    pub stump_of: HashMap<String, String>,
    /// Упрощённые деревья (дальний план и тени) тех же кусков карты: срубленное прячется и в них.
    pub proxies: HashMap<String, Gd<MultiMesh>>,
    /// Узлы деревьев для смены детализации: полные модели (видны до границы) и упрощённые (видны после неё).
    pub lod_full: Vec<Gd<MultiMeshInstance3D>>,
    pub lod_far: Vec<Gd<MultiMeshInstance3D>>,
}

impl Spawned {
    /// Граница детализации деревьев (м от камеры): ближе — полная модель, дальше — упрощённая.
    pub fn set_lod_distance(&mut self, d: f32) {
        for m in self.lod_full.iter_mut() {
            m.set_visibility_range_end(d);
        }
        for m in self.lod_far.iter_mut() {
            m.set_visibility_range_begin(d);
        }
    }
}

impl Spawned {
    /// Убирает ресурс со сцены; у дерева на его месте появляется пень.
    pub fn deplete(&mut self, map: &MapData, entity: usize) {
        if let Some((model, k)) = self.instance[entity].clone() {
            // прячем на его же месте (масштаб 0): если унести экземпляр в угол карты, габариты всего куска леса
            // растягиваются до угла, Godot меряет дальность до их центра — и весь кусок вокруг вырубки переключается
            // на упрощённые деревья дальнего плана даже у самой камеры
            let hidden = Transform3D::new(Basis::from_scale(Vector3::ZERO), map.entities[entity].transform().origin);
            if let Some(mm) = self.statics.get_mut(&model) {
                mm.set_instance_transform(k, hidden);
            }
            if let Some(pm) = self.proxies.get_mut(&model) {
                pm.set_instance_transform(k, hidden);
            }
            if let Some(stump) = self.stump_of.get(&model).and_then(|s| self.stumps.get_mut(s)) {
                let n = stump.get_visible_instance_count();
                if n < stump.get_instance_count() {
                    stump.set_instance_transform(n, map.entities[entity].transform());
                    stump.set_visible_instance_count(n + 1);
                }
            }
        }
        if let Some(mut node) = self.animated[entity].take() {
            node.queue_free();
        }
    }

    /// Проверка (AOT_LODCHECK): сколько объектов спрятано в полной модели, но видно в упрощённой, и наоборот.
    pub fn lod_mismatch(&self) -> (usize, usize) {
        let (mut bad, mut hidden) = (0, 0);
        for (model, k) in self.instance.iter().flatten() {
            let (Some(full), Some(far)) = (self.statics.get(model), self.proxies.get(model)) else { continue };
            let a = full.get_instance_transform(*k).basis.determinant().abs() < 1e-6;
            let b = far.get_instance_transform(*k).basis.determinant().abs() < 1e-6;
            hidden += a as usize;
            bad += (a != b) as usize;
        }
        (bad, hidden)
    }

    /// Животное убито: проигрывается падение, тело лежит, пока его не разделают.
    pub fn kill_animal(&mut self, entity: usize) {
        if let Some(node) = self.animated[entity].as_ref() {
            let players = node.find_children_ex("*").type_("AnimationPlayer").recursive(true).owned(false).done();
            if let Some(mut ap) = players.iter_shared().find_map(|n| n.try_cast::<AnimationPlayer>().ok()) {
                ap.play_ex().name("death").done();
            }
        }
    }
}

/// Больше стольких деревьев (густые джунгли Бейдзина) — деревья без теней: на слабых видеокартах
/// тени сплошного леса стоят около трети кадра, а под пологом их почти не видно.
const DENSE_FOREST: usize = 12000;

/// Деревья ближе этого к камере (м) рисуются полной моделью (1–2 тысячи треугольников), дальше — упрощённой:
/// из десяти тысяч деревьев карты видеокарте не нужны подробные те, что у горизонта.
pub(crate) const TREE_LOD_NEAR: f32 = 80.0;
/// То же в режиме оптимизации: полная модель только вплотную к камере.
pub(crate) const TREE_LOD_FAST: f32 = 45.0;

/// Замеры: AOT_<имя>=число заменяет значение по умолчанию.
fn hide(what: &str) -> bool {
    std::env::var("AOT_HIDE").is_ok_and(|v| v.split(',').any(|x| x.trim() == what))
}

fn tuned(name: &str, default: f32) -> f32 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}
/// Дальше этого от камеры (м) деревья тени не отбрасывают (у солнца тени до 160 м).
const TREE_SHADOW_RANGE: f32 = 260.0;

/// Упрощённое дерево для дальнего плана и теней (около 50–70 треугольников): крона по габаритам модели (ствол сверху не виден).
/// Высокое и узкое дерево (ель) — ярусами, как модель; низкое и широкое — круглая крона. Цвет каждого яруса — средний
/// цвет внешних вершин модели на этой высоте (с цветом материала): у снежной ели белые верхушки, у пальмы — зелень,
/// у ствола — кора. Раньше был один цвет на всё дерево, и издалека лес превращался в одинаковые гладкие конусы.
fn tree_proxy(mesh: &Gd<Mesh>) -> Option<Gd<ArrayMesh>> {
    let aabb = mesh.get_aabb();
    let (lo, size) = (aabb.position, aabb.size);
    if size.y < 0.1 {
        return None;
    }
    const SEG: usize = 6;
    let (cx, cz) = (lo.x + size.x * 0.5, lo.z + size.z * 0.5);
    let r = size.x.max(size.z) * 0.5;
    // образцы цвета: (высота 0..1, удаление от оси 0..1, цвет)
    let mut samples: Vec<(f32, f32, Color)> = vec![];
    for k in 0..mesh.get_surface_count() {
        let arrays = mesh.surface_get_arrays(k);
        let Some(verts) = arrays.at(ArrayType::VERTEX.ord() as usize).try_to::<PackedVector3Array>().ok() else { continue };
        let cols = arrays.at(ArrayType::COLOR.ord() as usize).try_to::<PackedColorArray>().ok();
        let albedo = mesh
            .surface_get_material(k)
            .and_then(|m| m.try_cast::<StandardMaterial3D>().ok())
            .map_or(Color::WHITE, |m| m.get_albedo());
        for (i, p) in verts.as_slice().iter().enumerate() {
            let vc = cols.as_ref().and_then(|c| c.as_slice().get(i).copied()).unwrap_or(Color::WHITE);
            let c = Color::from_rgb(vc.r * albedo.r, vc.g * albedo.g, vc.b * albedo.b);
            let d = ((p.x - cx).powi(2) + (p.z - cz).powi(2)).sqrt() / r.max(0.01);
            samples.push(((p.y - lo.y) / size.y, d, c));
        }
    }
    let avg = |pick: &dyn Fn(f32, f32) -> bool| -> Option<Color> {
        let (mut s, mut n) = ((0.0, 0.0, 0.0), 0.0);
        for &(y, d, c) in &samples {
            if pick(y, d) {
                s = (s.0 + c.r, s.1 + c.g, s.2 + c.b);
                n += 1.0;
            }
        }
        (n > 0.0).then(|| Color::from_rgb(s.0 / n, s.1 / n, s.2 / n))
    };
    let crown = avg(&|y, _| y > 0.3).unwrap_or(Color::from_rgb(0.18, 0.42, 0.22));
    // цвет на высоте h: внешние вершины в полосе вокруг h, иначе любые в полосе, иначе общий цвет кроны
    // зелень (листва, хвоя) отдельно от снега: ярусы — зелёные, верхушка — как есть (у снежной ели белая)
    let leafy = |c: Color| c.g > c.r * 1.12 && c.g >= c.b * 0.95 && c.r + c.g + c.b < 1.9; // не снег (почти белый)
    let has_leafy = samples.iter().any(|s| leafy(s.2));
    let band = |h: f32| -> Color {
        let in_band = |c: Color, y: f32, d: f32| (y - h).abs() < 0.12 && d > 0.35 && (!has_leafy || leafy(c));
        let mut s = (0.0, 0.0, 0.0, 0.0);
        for &(y, d, c) in &samples {
            if in_band(c, y, d) {
                s = (s.0 + c.r, s.1 + c.g, s.2 + c.b, s.3 + 1.0);
            }
        }
        if s.3 > 0.0 {
            Color::from_rgb(s.0 / s.3, s.1 / s.3, s.2 / s.3)
        } else {
            avg(&|y, _| (y - h).abs() < 0.12).unwrap_or(crown)
        }
    };
    let tip = |h: f32| avg(&|y, d| (y - h).abs() < 0.12 && d > 0.0).unwrap_or(crown);
    let mut mat = StandardMaterial3D::new_gd();
    mat.set_flag(godot::classes::base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    mat.set_roughness(1.0);
    // профиль по высоте: (доля высоты, доля радиуса); у ели одинаковая высота дважды — ступенька яруса
    let tall = size.y > 2.6 * r;
    let profile: &[(f32, f32)] = if tall {
        &[(0.10, 0.95), (0.37, 0.45), (0.37, 0.78), (0.63, 0.30), (0.63, 0.55), (0.87, 0.10)]
    } else {
        &[(0.30, 0.55), (0.52, 1.0), (0.78, 0.8), (0.95, 0.35)]
    };
    let ring = |y: f32, rr: f32| -> Vec<Vector3> {
        (0..SEG)
            .map(|i| {
                let a = i as f32 * std::f32::consts::TAU / SEG as f32;
                Vector3::new(cx + a.cos() * rr, y, cz + a.sin() * rr)
            })
            .collect()
    };
    let rings: Vec<Vec<Vector3>> = profile.iter().map(|&(h, k)| ring(lo.y + size.y * h, r * k)).collect();
    let ring_col: Vec<Color> = profile.iter().map(|&(h, _)| band(h)).collect();
    let bottom = Vector3::new(cx, lo.y + size.y * profile[0].0, cz);
    let top = Vector3::new(cx, lo.y + size.y, cz);
    let top_col = tip(0.95);
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    st.set_material(&mat);
    // треугольник с нормалью наружу от точки `inside`; у Godot лицевая сторона — по часовой стрелке снаружи
    let mut tri = |a: (Vector3, Color), b: (Vector3, Color), c: (Vector3, Color), inside: Vector3| {
        let mut n = (b.0 - a.0).cross(c.0 - a.0);
        if n.length() < 1e-6 {
            return;
        }
        let (mut b, mut c) = (b, c);
        if n.dot((a.0 + b.0 + c.0) / 3.0 - inside) < 0.0 {
            std::mem::swap(&mut b, &mut c);
            n = -n;
        }
        let n = n.normalized();
        for v in [a, c, b] {
            st.set_color(v.1);
            st.set_normal(n);
            st.add_vertex(v.0);
        }
    };
    let inside = Vector3::new(cx, lo.y + size.y * 0.55, cz);
    for i in 0..SEG {
        let j = (i + 1) % SEG;
        tri((bottom, ring_col[0]), (rings[0][i], ring_col[0]), (rings[0][j], ring_col[0]), inside);
        for k in 0..rings.len() - 1 {
            // ступенька яруса (та же высота): нижняя сторона яруса, нормаль вниз
            let step = (profile[k].0 - profile[k + 1].0).abs() < 1e-4;
            let ins = if step { Vector3::new(cx, rings[k][0].y + 1.0, cz) } else { inside };
            let (ca, cb) = (ring_col[k], ring_col[k + 1]);
            tri((rings[k][i], ca), (rings[k + 1][i], cb), (rings[k + 1][j], cb), ins);
            tri((rings[k][i], ca), (rings[k + 1][j], cb), (rings[k][j], ca), ins);
        }
        let last = rings.len() - 1;
        tri((rings[last][i], ring_col[last]), (top, top_col), (rings[last][j], ring_col[last]), inside);
    }
    st.commit()
}

/// Узлы упрощённых деревьев куска карты: дальний план (с `TREE_LOD_NEAR`) и, если нужно, только тени (без картинки).
fn proxy_instances(parent: &mut Gd<Node3D>, name: &str, mm: &Gd<MultiMesh>, shadows: bool) -> Gd<MultiMeshInstance3D> {
    let mut far = MultiMeshInstance3D::new_alloc();
    far.set_name(&format!("{name}_far"));
    far.set_multimesh(mm);
    far.set_visibility_range_begin(tuned("AOT_LOD_NEAR", TREE_LOD_NEAR));
    far.set_visibility_range_begin_margin(10.0);
    far.set_visibility_range_end(320.0);
    far.set_visibility_range_end_margin(20.0);
    far.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    far.set_visible(!hide("static"));
    parent.add_child(&far);
    if shadows {
        let mut sh = MultiMeshInstance3D::new_alloc();
        sh.set_name(&format!("{name}_shadow"));
        sh.set_multimesh(mm);
        sh.set_visibility_range_end(tuned("AOT_TREE_SHADOW", TREE_SHADOW_RANGE));
        sh.set_visibility_range_end_margin(10.0);
        sh.set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY);
        sh.set_visible(!hide("static"));
        parent.add_child(&sh);
    }
    far
}

fn multimesh(parent: &mut Gd<Node3D>, name: &str, mesh: &Gd<Mesh>, count: i32, shadows: bool, range_end: f32) -> Gd<MultiMesh> {
    let mut mm = MultiMesh::new_gd();
    mm.set_transform_format(TransformFormat::TRANSFORM_3D);
    mm.set_mesh(mesh);
    mm.set_instance_count(count);
    let mut mmi = MultiMeshInstance3D::new_alloc();
    mmi.set_name(name);
    mmi.set_multimesh(&mm);
    // дальние куски не рисуем: камера смотрит не дальше ~300 м
    mmi.set_visibility_range_end(range_end);
    if !shadows {
        mmi.set_cast_shadows_setting(godot::classes::geometry_instance_3d::ShadowCastingSetting::OFF);
    }
    mmi.set_visibility_range_end_margin(20.0);
    // замеры: AOT_HIDE=static — не показывать ресурсы карты
    mmi.set_visible(!hide("static"));
    parent.add_child(&mmi);
    mm
}

/// Добавляет карту дочерними узлами `parent`: рельеф, ресурсы, животных.
pub fn spawn(parent: &mut Gd<Node3D>, map: &MapData) -> Result<Spawned, String> {
    let terrain = crate::assets::scene(&map.terrain)
        .map_err(|e| format!("{}: {e}", map.terrain))?
        .instantiate()
        .ok_or_else(|| format!("{}: не создаётся сцена", map.terrain))?;
    parent.add_child(&terrain);
    // замеры: AOT_HIDE=terrain — без рельефа
    if hide("terrain") {
        if let Ok(mut t) = terrain.clone().try_cast::<Node3D>() {
            t.set_visible(false);
        }
    }
    if std::env::var("AOT_PERF").is_ok() {
        let mut shown = std::collections::HashSet::new();
        for n in terrain.find_children_ex("*").type_("MeshInstance3D").recursive(true).owned(false).done().iter_shared() {
            let Ok(mi) = n.try_cast::<MeshInstance3D>() else { continue };
            let Some(mesh) = mi.get_mesh() else { continue };
            for k in 0..mesh.get_surface_count() {
                if let Some(Ok(mat)) = mesh.surface_get_material(k).map(|m| m.try_cast::<StandardMaterial3D>()) {
                    let key = format!("{:?}", mat.instance_id());
                    if shown.insert(key) {
                        use godot::classes::base_material_3d::Flags;
                        godot::prelude::godot_print!(
                            "материал рельефа {}: прозрачность {:?}, затенение {:?}, блеск {:?}/{:?}, шероховатость {:.2}, вершинный цвет {}, двусторонний {:?}, текстура {}",
                            mi.get_name(), mat.get_transparency(), mat.get_shading_mode(), mat.get_diffuse_mode(), mat.get_specular_mode(), mat.get_roughness(),
                            mat.get_flag(Flags::ALBEDO_FROM_VERTEX_COLOR), mat.get_cull_mode(), mat.get_texture(godot::classes::base_material_3d::TextureParam::ALBEDO).is_some()
                        );
                    }
                }
            }
        }
    }
    // замеры: AOT_TERRAIN=lambert|vertex|unshaded — упрощённый материал рельефа
    if let Ok(mode) = std::env::var("AOT_TERRAIN") {
        use godot::classes::base_material_3d::{DiffuseMode, ShadingMode, SpecularMode};
        for n in terrain.find_children_ex("*").type_("MeshInstance3D").recursive(true).owned(false).done().iter_shared() {
            let Ok(mi) = n.try_cast::<MeshInstance3D>() else { continue };
            let Some(mesh) = mi.get_mesh() else { continue };
            for k in 0..mesh.get_surface_count() {
                if let Some(Ok(mut mat)) = mesh.surface_get_material(k).map(|m| m.try_cast::<StandardMaterial3D>()) {
                    match mode.as_str() {
                        "lambert" => {
                            mat.set_diffuse_mode(DiffuseMode::LAMBERT);
                            mat.set_specular_mode(SpecularMode::DISABLED);
                        }
                        "vertex" => mat.set_shading_mode(ShadingMode::PER_VERTEX),
                        "unshaded" => mat.set_shading_mode(ShadingMode::UNSHADED),
                        _ => {}
                    }
                }
            }
        }
    }
    // замеры: AOT_HIDE=terrainshadow — рельеф не отбрасывает тень (только принимает)
    if hide("terrainshadow") {
        for n in terrain.find_children_ex("*").type_("MeshInstance3D").recursive(true).owned(false).done().iter_shared() {
            if let Ok(mut mi) = n.try_cast::<MeshInstance3D>() {
                mi.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            }
        }
    }

    let mut scenes: HashMap<&str, Gd<PackedScene>> = HashMap::new();
    let mut static_groups: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, e) in map.entities.iter().enumerate() {
        if !scenes.contains_key(e.model.as_str()) {
            let path = map.models.get(&e.model).ok_or_else(|| format!("нет пути к модели {}", e.model))?;
            let scene = crate::assets::scene(path).map_err(|err| format!("{path}: {err}"))?;
            scenes.insert(e.model.as_str(), scene);
        }
        if !e.animated() {
            static_groups.entry(e.model.as_str()).or_default().push(k);
        }
    }
    let mut out = Spawned {
        statics: HashMap::new(),
        instance: vec![None; map.entities.len()],
        animated: vec![None; map.entities.len()],
        stumps: HashMap::new(),
        stump_of: HashMap::new(),
        profiles: HashMap::new(),
        proxies: HashMap::new(),
        lod_full: vec![],
        lod_far: vec![],
    };

    // неподвижные ресурсы: MultiMesh на модель и кусок карты 25×25 клеток — Godot не рисует
    // куски вне камеры (одна MultiMesh на всю карту рисовала бы все 10 тысяч деревьев всегда)
    const CHUNK: i32 = 25;
    let mut groups: HashMap<(String, i32, i32), Vec<usize>> = HashMap::new();
    for (model, list) in &static_groups {
        for &e in list {
            let c = map.entities[e].cell;
            groups.entry((model.to_string(), c[0] / CHUNK, c[1] / CHUNK)).or_default().push(e);
        }
    }
    let mut meshes: HashMap<String, Gd<Mesh>> = HashMap::new();
    for model in static_groups.keys() {
        let mesh = model_mesh(&scenes[*model]).ok_or_else(|| format!("в модели {model} нет меша"))?;
        // у гор — контур на высоте удара кирки (0.3–1.6 м)
        if map.entities.iter().any(|e| e.model == *model && e.kind == "mountain") {
            if let Some(p) = radial_profile(&mesh, 0.3, 1.6) {
                out.profiles.insert(model.to_string(), p);
            }
        }
        if std::env::var("AOT_PERF").is_ok() {
            let tris = mesh.get_faces().len() / 3;
            let count = map.entities.iter().filter(|e| e.model == *model).count();
            godot::prelude::godot_print!("модель {model}: {tris} треугольников, экземпляров {count}, всего {}", tris * count);
        }
        // замеры: AOT_TREES=vertex — свет и тень деревьев считаются по вершинам, а не по пикселям
        if std::env::var("AOT_TREES").as_deref() == Ok("vertex") {
            for k in 0..mesh.get_surface_count() {
                if let Some(Ok(mut mat)) = mesh.surface_get_material(k).map(|m| m.try_cast::<StandardMaterial3D>()) {
                    mat.set_shading_mode(godot::classes::base_material_3d::ShadingMode::PER_VERTEX);
                }
            }
        }
        meshes.insert(model.to_string(), mesh);
    }
    let mut keys: Vec<_> = groups.keys().cloned().collect();
    keys.sort();
    let mut stump_counts: HashMap<String, i32> = HashMap::new();
    let dense = map.entities.iter().filter(|e| e.kind == "tree").count() > DENSE_FOREST;
    let use_lod = std::env::var("AOT_NOLOD").is_err();
    let mut tree_proxies: HashMap<String, Option<Gd<ArrayMesh>>> = HashMap::new();
    for key in keys {
        let group = &groups[&key];
        let (model, ci, cj) = &key;
        let name = format!("{model}@{ci}_{cj}");
        let tree = map.entities[group[0]].kind == "tree";
        // деревья: полная модель вблизи без теней, а тени и дальний план — упрощённым деревом (см. `tree_proxy`)
        let proxy = if tree && use_lod { tree_proxies.entry(model.clone()).or_insert_with(|| tree_proxy(&meshes[model])).clone() } else { None };
        let (shadows, range_end) = match proxy {
            Some(_) => (false, tuned("AOT_LOD_NEAR", TREE_LOD_NEAR)),
            None => (!(tree && dense), 320.0),
        };
        let mut mm = multimesh(parent, &name, &meshes[model], group.len() as i32, shadows, range_end);
        for (k, &e) in group.iter().enumerate() {
            mm.set_instance_transform(k as i32, map.entities[e].transform());
            out.instance[e] = Some((name.clone(), k as i32));
        }
        if let Some(pmesh) = &proxy {
            let mut pm = MultiMesh::new_gd();
            pm.set_transform_format(TransformFormat::TRANSFORM_3D);
            pm.set_mesh(&pmesh.clone().upcast::<Mesh>());
            pm.set_instance_count(group.len() as i32);
            for (k, &e) in group.iter().enumerate() {
                pm.set_instance_transform(k as i32, map.entities[e].transform());
            }
            out.lod_far.push(proxy_instances(parent, &name, &pm, !dense));
            if let Some(full) = parent.try_get_node_as::<MultiMeshInstance3D>(name.as_str()) {
                out.lod_full.push(full);
            }
            out.proxies.insert(name.clone(), pm);
        }
        out.statics.insert(name.clone(), mm);
        if map.entities[group[0]].kind == "tree" {
            let stump = map.stumps.get(model).cloned().unwrap_or_else(|| "stump".to_string());
            if map.models.contains_key(&stump) {
                let pool = format!("{stump}@{ci}_{cj}");
                *stump_counts.entry(pool.clone()).or_default() += group.len() as i32;
                out.stump_of.insert(name, pool);
            }
        }
    }
    for (pool, count) in stump_counts {
        let stump = pool.split('@').next().unwrap().to_string();
        if !meshes.contains_key(&stump) {
            let path = &map.models[&stump];
            let scene = crate::assets::scene(path).map_err(|err| format!("{path}: {err}"))?;
            let mesh = model_mesh(&scene).ok_or_else(|| format!("в модели {stump} нет меша"))?;
            meshes.insert(stump.clone(), mesh);
        }
        let mut mm = multimesh(parent, &pool, &meshes[&stump], count, !dense, 320.0);
        // запасные места под пни — в середине своего куска карты (не в углу карты: см. `deplete`)
        let (ci, cj) = pool
            .rsplit('@')
            .next()
            .and_then(|s| s.split_once('_'))
            .and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?)))
            .unwrap_or((0.0, 0.0));
        let chunk = 25.0 * map.cell_size;
        let mid = Vector3::new((ci + 0.5) * chunk, 0.0, (cj + 0.5) * chunk);
        for k in 0..count {
            mm.set_instance_transform(k, Transform3D::new(Basis::from_scale(Vector3::ZERO), mid));
        }
        mm.set_visible_instance_count(0);
        out.stumps.insert(pool, mm);
    }
    // животные и рыба: отдельные сцены с анимацией покоя, фазы разнесены, чтобы стадо не двигалось хором
    for (k, e) in map.entities.iter().enumerate().filter(|(_, e)| e.animated()) {
        let Some(node) = scenes[e.model.as_str()].instantiate() else { continue };
        let mut node = node.cast::<Node3D>();
        node.set_transform(e.transform());
        parent.add_child(&node);
        let players = node.find_children_ex("*").type_("AnimationPlayer").recursive(true).owned(false).done();
        if let Some(mut ap) = players.iter_shared().find_map(|n| n.try_cast::<AnimationPlayer>().ok()) {
            if ap.has_animation("idle") {
                ap.play_ex().name("idle").done();
                ap.seek((k as f64 * 0.37) % 2.0);
            }
        }
        out.animated[k] = Some(node);
    }
    Ok(out)
}