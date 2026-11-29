//! Узлы Godot для симуляции: юниты и здания — сцены моделей с анимациями, круг цвета игрока под каждым.

use std::collections::HashMap;

use godot::classes::base_material_3d::{ShadingMode, Transparency};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    AnimationPlayer, BoxMesh, CpuParticles3D, CylinderMesh, MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node3D, PackedScene,
    PrismMesh, QuadMesh, StandardMaterial3D,
};
use godot::prelude::*;

use super::world::{NodeKind, Order, World};
use crate::map::{MapData, Spawned};

pub const PLAYER_COLORS: [Color; 12] = [
    Color::from_rgb(0.20, 0.55, 1.00), // синий
    Color::from_rgb(0.95, 0.22, 0.20), // красный
    Color::from_rgb(1.00, 0.85, 0.15), // жёлтый
    Color::from_rgb(0.30, 0.85, 0.35), // зелёный
    Color::from_rgb(0.70, 0.35, 0.90), // фиолетовый
    Color::from_rgb(1.00, 0.55, 0.10), // оранжевый
    Color::from_rgb(0.15, 0.85, 0.85), // бирюзовый
    Color::from_rgb(1.00, 0.50, 0.78), // розовый
    Color::from_rgb(0.60, 0.40, 0.20), // коричневый
    Color::from_rgb(0.92, 0.92, 0.92), // белый
    Color::from_rgb(0.65, 0.90, 0.15), // салатовый
    Color::from_rgb(0.15, 0.20, 0.55), // тёмно-синий
];

struct Actor {
    node: Gd<Node3D>,
    anim: Option<Gd<AnimationPlayer>>,
    current: String,
    ring: Gd<MeshInstance3D>,
    /// Текущий поворот модели: догоняет направление юнита плавно.
    yaw: f32,
    yaw_set: bool,
    /// Последний показанный взмах (см. Unit::swings).
    swing: u32,
    /// Масштаб модели здания под его квадрат на карте (у юнитов 1).
    fit: f32,
    /// Показан ли узел (туман войны прячет чужих).
    shown: bool,
}

pub struct Views {
    root: Gd<Node3D>,
    scenes: HashMap<String, Gd<PackedScene>>,
    units: HashMap<usize, Actor>,
    buildings: HashMap<usize, Actor>,
    ring_mats: Vec<(Gd<StandardMaterial3D>, Gd<StandardMaterial3D>)>,
    pub spawned: Spawned,
    /// Рудные глыбы у гор с залежью: MultiMesh и номера экземпляров по горе.
    ore: Option<(Gd<MultiMesh>, HashMap<usize, Vec<i32>>)>,
    /// Снаряды в полёте: узел модели и угол вращения (топор и камни крутятся).
    /// Снаряды: узел, угол вращения и точка вылета по модели стрелка (праща катапульты, рука лучника).
    shots: HashMap<u64, (Gd<Node3D>, f32, Option<Vector3>)>,
}

fn ring_material(c: Color, alpha: f32) -> Gd<StandardMaterial3D> {
    let mut m = StandardMaterial3D::new_gd();
    m.set_shading_mode(ShadingMode::UNSHADED);
    m.set_transparency(Transparency::ALPHA);
    m.set_albedo(Color::from_rgba(c.r, c.g, c.b, alpha));
    m
}

/// Масштаб, при котором модель (по рамке её мешей) занимает квадрат со стороной `side` метров.
pub fn fit_scale(node: &Gd<Node3D>, side: f32) -> f32 {
    let inv = node.get_global_transform().affine_inverse();
    let mut lo = Vector3::splat(f32::MAX);
    let mut hi = Vector3::splat(f32::MIN);
    for n in node.find_children_ex("*").type_("MeshInstance3D").recursive(true).owned(false).done().iter_shared() {
        let Ok(mi) = n.try_cast::<MeshInstance3D>() else { continue };
        let t = inv * mi.get_global_transform();
        let a = mi.get_aabb();
        for k in 0..8 {
            let corner = a.position + Vector3::new(
                if k & 1 == 0 { 0.0 } else { a.size.x },
                if k & 2 == 0 { 0.0 } else { a.size.y },
                if k & 4 == 0 { 0.0 } else { a.size.z },
            );
            let p = t * corner;
            lo = Vector3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vector3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
    }
    let m = (hi.x - lo.x).max(hi.z - lo.z);
    if !(0.1..1000.0).contains(&m) { 1.0 } else { (side * 0.95 / m).clamp(0.5, 1.6) }
}

/// Где сейчас кость one модели (в мире): по ней снаряд вылетает из пращи, лука, руки.
pub fn bone_world(node: &Gd<Node3D>, bone: &str) -> Option<Vector3> {
    let sk = node
        .find_children_ex("*")
        .type_("Skeleton3D")
        .recursive(true)
        .owned(false)
        .done()
        .iter_shared()
        .find_map(|n| n.try_cast::<godot::classes::Skeleton3D>().ok())?;
    let i = sk.find_bone(bone);
    if i < 0 {
        return None;
    }
    Some((sk.get_global_transform() * sk.get_bone_global_pose(i)).origin)
}

fn find_player(node: &Gd<Node3D>) -> Option<Gd<AnimationPlayer>> {
    node.find_children_ex("*")
        .type_("AnimationPlayer")
        .recursive(true)
        .owned(false)
        .done()
        .iter_shared()
        .find_map(|n| n.try_cast::<AnimationPlayer>().ok())
}

impl Views {
    pub fn new(root: Gd<Node3D>, spawned: Spawned, players: usize) -> Self {
        let ring_mats = (0..players)
            .map(|p| {
                let c = PLAYER_COLORS[p % PLAYER_COLORS.len()];
                (ring_material(c, 0.55), ring_material(Color::from_rgb(1.0, 1.0, 1.0).lerp(c, 0.4), 0.95))
            })
            .collect();
        Self { root, scenes: HashMap::new(), units: HashMap::new(), buildings: HashMap::new(), ring_mats, spawned, ore: None, shots: HashMap::new() }
    }

    fn scene(&mut self, path: &str) -> Option<Gd<PackedScene>> {
        if !self.scenes.contains_key(path) {
            let s = crate::assets::scene(path).ok()?;
            self.scenes.insert(path.to_string(), s);
        }
        self.scenes.get(path).cloned()
    }

    fn make_actor(&mut self, path: &str, radius: f32, owner: usize) -> Option<Actor> {
        let scene = self.scene(path)?;
        let mut node = scene.instantiate()?.cast::<Node3D>();
        self.root.add_child(&node);
        let mut ring = MeshInstance3D::new_alloc();
        let mut mesh = CylinderMesh::new_gd();
        mesh.set_top_radius(radius);
        mesh.set_bottom_radius(radius);
        mesh.set_height(0.04);
        mesh.set_radial_segments(24);
        ring.set_mesh(&mesh);
        ring.set_material_override(&self.ring_mats[owner].0);
        ring.set_position(Vector3::new(0.0, 0.06, 0.0));
        node.add_child(&ring);
        let anim = find_player(&node);
        Some(Actor { node, anim, current: String::new(), ring, yaw: 0.0, yaw_set: false, swing: 0, fit: 1.0, shown: true })
    }

    pub fn add_unit(&mut self, w: &World, id: usize) {
        let Some(u) = w.unit(id) else { return };
        let path = u.def.model(w.players[u.owner].faction);
        let radius = if u.ship() { 2.2 } else if u.def.kind == crate::rules::Kind::Cavalry { 1.1 } else { 0.6 };
        if let Some(a) = self.make_actor(&path, radius, u.owner) {
            self.units.insert(id, a);
        }
    }

    pub fn add_building(&mut self, w: &World, id: usize) {
        let Some(b) = w.building(id) else { return };
        let f = w.players[b.owner].faction;
        let path = if b.post { format!("res://assets/models/buildings/{}/wall_post/wall_post.glb", f.dir()) } else { b.def.model(f) };
        let wall = matches!(b.def.kind, crate::rules::BKind::Wall | crate::rules::BKind::Gate);
        let side = b.def.size as f32 * w.cell();
        if let Some(mut a) = self.make_actor(&path, 1.0, b.owner) {
            a.node.set_rotation(Vector3::new(0.0, b.rot, 0.0));
            let c = b.center(w.cell());
            let y = if b.def.kind == crate::rules::BKind::Port { 0.0 } else { w.height(c) };
            a.node.set_position(Vector3::new(c.x, y, c.y));
            // модель — ровно в свой квадрат на карте: стены модели и есть его граница
            // участки стены уже в размер клетки, их растягивает поворот по диагонали
            a.fit = if wall { 1.0 } else { fit_scale(&a.node, side) };
            a.node.set_scale(Vector3::splat(a.fit));
            // под зданием вместо круга — квадрат по размеру клеток (в осях модели делим на масштаб)
            let mut mesh = BoxMesh::new_gd();
            let s = (side + 0.5) / a.fit;
            mesh.set_size(Vector3::new(s, 0.04 / a.fit, s));
            a.ring.set_mesh(&mesh);
            a.ring.set_visible(!cinema());
            self.buildings.insert(id, a);
        }
    }

    pub fn remove_unit(&mut self, id: usize) {
        if let Some(mut a) = self.units.remove(&id) {
            a.node.queue_free();
        }
    }

    pub fn remove_building(&mut self, id: usize) {
        if let Some(mut a) = self.buildings.remove(&id) {
            a.node.queue_free();
        }
    }

    pub fn deplete(&mut self, map: &MapData, entity: usize) {
        self.spawned.deplete(map, entity);
    }

    /// Залежи видно (GDD: у железа и обсидиана разные текстуры): у подножия гор с залежью — рудные глыбы.
    /// Цвет по фракции игрока: у Ацтеков чёрный блестящий обсидиан, у остальных ржавое железо.
    /// Каменная гряда вдоль лавы (клетки барьера сетки): глыбы из модели горы карты, по одной на клетку —
    /// видно, почему туда не пройти. Один MultiMesh на всю карту.
    pub fn add_lava_rim(&mut self, w: &World, map: &MapData) {
        let n = w.grid.n;
        let cells: Vec<(i32, i32)> = (0..n).flat_map(|j| (0..n).map(move |i| (i, j))).filter(|&c| w.grid.is_rim(c)).collect();
        if cells.is_empty() {
            return;
        }
        // простая угловатая глыба (~50 треугольников): полная модель горы на каждую клетку барьера давала
        // миллионы треугольников (на Хельхейме 7,5 млн) и роняла FPS вдвое
        let _ = map;
        let mesh = rim_rock_mesh();
        let aabb = mesh.get_aabb();
        let across = aabb.size.x.max(aabb.size.z).max(0.01);
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_mesh(&mesh);
        mm.set_instance_count(cells.len() as i32);
        let cell = w.cell();
        for (k, &(i, j)) in cells.iter().enumerate() {
            let h = |s: i32| ((i.wrapping_mul(73856093) ^ j.wrapping_mul(19349663) ^ s.wrapping_mul(83492791)) as u32 % 1000) as f32 / 1000.0;
            // глыба 2.2–3.4 м поперёк: соседние смыкаются в сплошную гряду
            let s = (2.2 + 1.2 * h(1)) / across;
            let p = Vector2::new((i as f32 + 0.5) * cell + (h(2) - 0.5) * 0.6, (j as f32 + 0.5) * cell + (h(3) - 0.5) * 0.6);
            let basis = Basis::from_axis_angle(Vector3::UP, h(4) * std::f32::consts::TAU) * Basis::from_scale(Vector3::new(s, s * (0.7 + 0.6 * h(5)), s));
            let y = w.height(p).max(0.0) - 0.15 - aabb.position.y * s * (0.7 + 0.6 * h(5));
            mm.set_instance_transform(k as i32, Transform3D::new(basis, Vector3::new(p.x, y, p.y)));
        }
        let mut mmi = MultiMeshInstance3D::new_alloc();
        mmi.set_multimesh(&mm);
        mmi.set_name("LavaRim");
        self.root.add_child(&mmi);
    }

    pub fn add_ore(&mut self, w: &World, obsidian: bool) {
        let deposits: Vec<usize> = (0..w.nodes.len())
            .filter(|&n| w.nodes[n].alive() && matches!(w.nodes[n].kind, NodeKind::Mountain { deposit: true }))
            .collect();
        if deposits.is_empty() {
            return;
        }
        let mut mat = StandardMaterial3D::new_gd();
        if obsidian {
            mat.set_albedo(Color::from_rgb(0.07, 0.06, 0.09));
            mat.set_metallic(0.3);
            mat.set_roughness(0.08);
        } else {
            mat.set_albedo(Color::from_rgb(0.55, 0.36, 0.26));
            mat.set_metallic(0.75);
            mat.set_roughness(0.4);
        }
        let mut mesh = PrismMesh::new_gd();
        mesh.set_size(Vector3::new(0.7, 1.0, 0.5));
        mesh.set_material(&mat);
        const PER: usize = 7;
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_mesh(&mesh);
        mm.set_instance_count((deposits.len() * PER) as i32);
        let mut index = HashMap::new();
        for (d, &n) in deposits.iter().enumerate() {
            let node = &w.nodes[n];
            let half = node.size as f32 * w.cell() / 2.0;
            let mut list = vec![];
            for k in 0..PER {
                let h = ((n * 7 + k * 13) % 17) as f32 / 17.0;
                let a = k as f32 * std::f32::consts::TAU / PER as f32 + n as f32 * 0.7 + h * 0.5;
                let s = 0.55 + 0.5 * h + node.size as f32 * 0.08;
                // глыба наполовину в склоне горы (по контуру модели): торчит из камня, а не стоит там,
                // где встают добытчики
                let dir = Vector2::new(a.cos(), a.sin());
                let r = (w.rock_reach(n, dir) - 0.3 * s).max(half * 0.4);
                let p = node.pos + dir * r;
                let basis = Basis::from_axis_angle(Vector3::UP, a * 2.3)
                    * Basis::from_axis_angle(Vector3::new(a.cos(), 0.0, a.sin()), 0.35 * (h - 0.5))
                    * Basis::from_scale(Vector3::new(s, s * (1.0 + h), s));
                let i = (d * PER + k) as i32;
                mm.set_instance_transform(i, Transform3D::new(basis, Vector3::new(p.x, w.height(p) + 0.25 * s, p.y)));
                list.push(i);
            }
            index.insert(n, list);
        }
        let mut mmi = MultiMeshInstance3D::new_alloc();
        mmi.set_name("ore");
        mmi.set_multimesh(&mm);
        self.root.add_child(&mmi);
        self.ore = Some((mm, index));
    }

    /// Гора выкопана — её руда исчезает.
    pub fn deplete_ore(&mut self, n: usize) {
        if let Some((mm, index)) = self.ore.as_mut() {
            if let Some(list) = index.remove(&n) {
                for i in list {
                    // прячем на месте (масштаб 0), а не в угол карты: иначе растягиваются габариты и дальность видимости
                    let at = mm.get_instance_transform(i).origin;
                    mm.set_instance_transform(i, Transform3D::new(Basis::from_scale(Vector3::ZERO), at));
                }
            }
        }
    }

    /// Переключает клип с плавным переходом; speed — скорость проигрывания (шаг подгоняется под ход).
    fn play(a: &mut Actor, name: &str, speed: f32) {
        let Some(ap) = a.anim.as_mut() else { return };
        if a.current != name {
            let pick = [name, if name.starts_with("gather") { "attack" } else { "idle" }, "idle"]
                .into_iter()
                .find(|n| ap.has_animation(*n));
            if let Some(n) = pick {
                let blend = if name == "death" || name == "destroyed" { 0.1 } else { 0.2 };
                ap.play_ex().name(n).custom_blend(blend).done();
            }
            a.current = name.to_string();
        }
        ap.set_speed_scale(speed);
    }

    /// Бой: на каждый взмах клип удара запускается с начала; между взмахами — стойка (idle).
    fn fight(a: &mut Actor, swings: u32) {
        let Some(ap) = a.anim.as_mut() else { return };
        ap.set_speed_scale(1.0);
        if swings != a.swing {
            a.swing = swings;
            if ap.has_animation("attack") {
                ap.stop();
                ap.play_ex().name("attack").custom_blend(0.08).done();
                a.current = "attack".into();
            }
            return;
        }
        let swinging = ap.is_playing() && ap.get_current_animation().to_string() == "attack";
        if !swinging && a.current != "fight_idle" {
            if ap.has_animation("idle") {
                ap.play_ex().name("idle").custom_blend(0.15).done();
            }
            a.current = "fight_idle".into();
        }
    }

    /// Скорость проигрывания шага: сколько циклов в секунду нужно, чтобы ноги не скользили.
    fn walk_speed(ap: Option<&Gd<AnimationPlayer>>, mps: f32, stride: f32) -> f32 {
        let len = ap.and_then(|ap| ap.get_animation("walk")).map_or(1.0, |a| a.get_length());
        (mps / stride * len).clamp(0.3, 2.6)
    }

    /// Каждый кадр: положения, повороты, анимации, выделение.
    pub fn sync(&mut self, w: &World, selected_units: &[usize], selected_building: Option<usize>, dt: f32) {
        for (id, a) in self.units.iter_mut() {
            let Some(u) = w.units.get(*id).and_then(|u| u.as_ref()) else { continue };
            let y = if u.ship() { 0.0 } else { w.height(u.pos) };
            a.node.set_position(Vector3::new(u.pos.x, y, u.pos.y));
            // плавный разворот по кратчайшей дуге
            if !a.yaw_set {
                a.yaw = u.facing;
                a.yaw_set = true;
            }
            let mut d = (u.facing - a.yaw) % std::f32::consts::TAU;
            if d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            } else if d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            let rate = if u.def.kind == crate::rules::Kind::Siege { 4.0 } else { 10.0 };
            a.yaw += d * (1.0 - (-rate * dt).exp());
            a.node.set_rotation(Vector3::new(0.0, a.yaw, 0.0));
            // корабль в лаве горит: пламя над палубой
            if u.ship() {
                let burning = u.alive() && w.grid.is_lava(w.grid.cell_of(u.pos));
                let fire = a.node.get_node_or_null("LavaFire");
                match (burning, fire) {
                    (true, None) => {
                        let f = lava_fire();
                        a.node.add_child(&f);
                    }
                    (false, Some(mut f)) => {
                        f.queue_free();
                    }
                    _ => {}
                }
            }
            let speed = if u.anim == "walk" {
                let stride = match u.def.kind {
                    crate::rules::Kind::Cavalry => 4.5,
                    k if k.is_ship() => 6.0,
                    crate::rules::Kind::Siege => 3.0,
                    _ => 1.6,
                };
                Self::walk_speed(a.anim.as_ref(), u.def.speed_mps(w.map_m), stride)
            } else {
                1.0
            };
            if u.anim == "attack" {
                Self::fight(a, u.swings);
            } else {
                Self::play(a, u.anim, speed);
            }
            let sel = selected_units.contains(id) && u.alive();
            a.ring.set_material_override(if sel { &self.ring_mats[u.owner].1 } else { &self.ring_mats[u.owner].0 });
            a.ring.set_visible(u.alive() && !cinema());
            let _ = Order::Idle;
        }
        for (id, a) in self.buildings.iter_mut() {
            let Some(b) = w.buildings.get(*id).and_then(|b| b.as_ref()) else { continue };
            let sy = if b.done() { 1.0 } else { 0.12 + 0.88 * b.built };
            a.node.set_scale(Vector3::new(a.fit * b.stretch, a.fit * sy, a.fit));
            let name = if b.dead.is_some() {
                "destroyed"
            } else if b.done() && b.hp < b.def.hp as f32 * 0.5 {
                "burning"
            } else {
                "idle"
            };
            Self::play(a, name, 1.0);
            let sel = selected_building == Some(*id);
            a.ring.set_material_override(if sel { &self.ring_mats[b.owner].1 } else { &self.ring_mats[b.owner].0 });
            a.ring.set_visible(b.alive() && !cinema());
        }
    }

    /// Туман войны: чужие юниты видны только в обзоре, чужие здания — после того, как их заметили.
    pub fn apply_fog(&mut self, w: &World, fog: &super::fog::Fog) {
        for (id, a) in self.units.iter_mut() {
            let Some(u) = w.units.get(*id).and_then(|u| u.as_ref()) else { continue };
            let show = (w.allied(u.owner, 0) || fog.sees(u.pos)) && u.aboard.is_none();
            if show != a.shown {
                a.shown = show;
                a.node.set_visible(show);
            }
        }
        for (id, a) in self.buildings.iter_mut() {
            let show = fog.shows_building(w, *id);
            if show != a.shown {
                a.shown = show;
                a.node.set_visible(show);
            }
        }
    }

    /// Снаряды: модель летит по дуге остриём вперёд; под туманом чужие не видны.
    pub fn sync_shots(&mut self, w: &World, fog: Option<&super::fog::Fog>, dt: f32) {
        use crate::rules::Missile;
        let live: std::collections::HashSet<u64> = w.shots.iter().map(|s| s.id).collect();
        let gone: Vec<u64> = self.shots.keys().copied().filter(|id| !live.contains(id)).collect();
        for id in gone {
            if let Some((mut n, _, _)) = self.shots.remove(&id) {
                n.queue_free();
            }
        }
        for s in &w.shots {
            if s.t < 0.0 {
                continue; // ещё замах
            }
            if !self.shots.contains_key(&s.id) {
                let path = s.missile.model(w.players[s.owner].faction);
                let Some(scene) = self.scene(&path) else { continue };
                let Some(node) = scene.instantiate() else { continue };
                let mut node = node.cast::<Node3D>();
                // модели в настоящую величину с камеры почти не видно — чуть крупнее
                let k = match s.missile {
                    Missile::Stone => 1.6,
                    Missile::Boulder => 1.0,
                    Missile::Axe => 1.4,
                    _ => 1.7,
                };
                node.set_scale(Vector3::splat(k));
                self.root.add_child(&node);
                // вылет — из кости снаряда в модели стрелка в момент броска (камень в праще на конце
                // взлетевшего рычага катапульты, стрела у лука), а не из середины машины
                let start = s.from_unit.and_then(|k| {
                    let bone = Missile::release(w.unit(k)?.def.proto).1?;
                    bone_world(&self.units.get(&k)?.node, bone)
                });
                self.shots.insert(s.id, (node, 0.0, start));
            }
            let (node, spin, start) = self.shots.get_mut(&s.id).unwrap();
            let (pos, vel) = match *start {
                Some(a) => {
                    let p = (s.t / s.dur).clamp(0.0, 1.0);
                    let up = Vector3::new(0.0, 1.0, 0.0);
                    (a.lerp(s.to, p) + up * (s.arc * 4.0 * p * (1.0 - p)), (s.to - a) + up * (s.arc * 4.0 * (1.0 - 2.0 * p)))
                }
                None => s.place(),
            };
            node.set_position(pos);
            let flat = Vector2::new(vel.x, vel.z).length().max(0.001);
            let yaw = vel.x.atan2(vel.z);
            let pitch = -(vel.y).atan2(flat);
            match s.missile {
                Missile::Axe => {
                    *spin += dt * 18.0; // топор летит, кувыркаясь
                    node.set_rotation(Vector3::new(*spin, yaw, 0.0));
                }
                Missile::Stone | Missile::Boulder => {
                    *spin += dt * 6.0;
                    node.set_rotation(Vector3::new(*spin, yaw, *spin * 0.7));
                }
                _ => node.set_rotation(Vector3::new(pitch, yaw, 0.0)),
            }
            let show = w.allied(s.owner, 0) || fog.is_none_or(|f| f.sees(Vector2::new(pos.x, pos.z)));
            node.set_visible(show);
        }
    }

    /// Для проверок: какой клип играет у юнита, на какой секунде и идёт ли он.
    pub fn anim_state(&self, id: usize) -> Option<(String, f64, bool)> {
        let ap = self.units.get(&id)?.anim.as_ref()?;
        Some((ap.get_current_animation().to_string(), ap.get_current_animation_position(), ap.is_playing()))
    }

    pub fn unit_node(&self, id: usize) -> Option<&Gd<Node3D>> {
        self.units.get(&id).map(|a| &a.node)
    }
}

/// Пламя горящего в лаве корабля: оранжевые светящиеся языки и искры над корпусом.
fn lava_fire() -> Gd<CpuParticles3D> {
    let mut mat = StandardMaterial3D::new_gd();
    mat.set_shading_mode(ShadingMode::UNSHADED);
    mat.set_transparency(Transparency::ALPHA);
    mat.set_billboard_mode(godot::classes::base_material_3d::BillboardMode::PARTICLES);
    mat.set_flag(godot::classes::base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    mat.set_blend_mode(godot::classes::base_material_3d::BlendMode::ADD);
    // мягкое круглое пятно вместо квадрата: яркий центр, прозрачный край
    let mut soft = godot::classes::Gradient::new_gd();
    soft.set_offsets(&PackedFloat32Array::from(&[0.0f32, 0.45, 1.0][..]));
    soft.set_colors(&PackedColorArray::from(
        &[Color::from_rgba(1.0, 1.0, 1.0, 1.0), Color::from_rgba(1.0, 1.0, 1.0, 0.45), Color::from_rgba(1.0, 1.0, 1.0, 0.0)][..],
    ));
    let mut tex = godot::classes::GradientTexture2D::new_gd();
    tex.set_gradient(&soft);
    tex.set_fill(godot::classes::gradient_texture_2d::Fill::RADIAL);
    tex.set_fill_from(Vector2::new(0.5, 0.5));
    tex.set_fill_to(Vector2::new(0.5, 0.0));
    tex.set_width(64);
    tex.set_height(64);
    mat.set_texture(godot::classes::base_material_3d::TextureParam::ALBEDO, &tex);
    let mut quad = QuadMesh::new_gd();
    quad.set_size(Vector2::new(1.1, 1.4));
    quad.set_material(&mat);
    let mut p = CpuParticles3D::new_alloc();
    p.set_name("LavaFire");
    p.set_mesh(&quad);
    p.set_amount(70);
    p.set_lifetime(0.9);
    p.set_emission_shape(godot::classes::cpu_particles_3d::EmissionShape::BOX);
    p.set_emission_box_extents(Vector3::new(1.6, 0.4, 3.2));
    p.set_direction(Vector3::UP);
    p.set_spread(18.0);
    p.set_gravity(Vector3::new(0.0, 2.5, 0.0));
    p.set_param_min(godot::classes::cpu_particles_3d::Parameter::INITIAL_LINEAR_VELOCITY, 1.5);
    p.set_param_max(godot::classes::cpu_particles_3d::Parameter::INITIAL_LINEAR_VELOCITY, 3.5);
    p.set_param_min(godot::classes::cpu_particles_3d::Parameter::SCALE, 0.6);
    p.set_param_max(godot::classes::cpu_particles_3d::Parameter::SCALE, 1.5);
    let mut ramp = godot::classes::Gradient::new_gd();
    ramp.set_offsets(&PackedFloat32Array::from(&[0.0f32, 0.35, 1.0][..]));
    ramp.set_colors(&PackedColorArray::from(
        &[Color::from_rgba(1.0, 0.9, 0.4, 0.95), Color::from_rgba(1.0, 0.45, 0.1, 0.85), Color::from_rgba(0.25, 0.1, 0.08, 0.0)][..],
    ));
    p.set_color_ramp(&ramp);
    p.set_position(Vector3::new(0.0, 1.2, 0.0));
    p.set_emitting(true);
    p
}

/// Идёт запись ролика (AOT_CINEMA): без колец выделения и интерфейса.
fn cinema() -> bool {
    static C: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *C.get_or_init(|| std::env::var("AOT_CINEMA").is_ok())
}

/// Глыба гряды у лавы: неровный тёмный базальтовый камень высотой 1 и шириной около 1, плоские грани.
fn rim_rock_mesh() -> Gd<godot::classes::ArrayMesh> {
    use godot::classes::mesh::PrimitiveType;
    use godot::classes::{StandardMaterial3D, SurfaceTool};
    const SEG: usize = 7;
    let jitter = |k: usize, s: u32| ((k as u32).wrapping_mul(2654435761) ^ s.wrapping_mul(40503)) % 1000;
    let ring = |y: f32, r: f32, s: u32| -> Vec<Vector3> {
        (0..SEG)
            .map(|k| {
                let a = k as f32 / SEG as f32 * std::f32::consts::TAU + jitter(k, s) as f32 * 0.0004;
                let rr = r * (0.8 + jitter(k, s + 7) as f32 * 0.0004);
                Vector3::new(a.cos() * rr, y, a.sin() * rr)
            })
            .collect()
    };
    let rings = [ring(0.0, 0.5, 1), ring(0.35, 0.46, 2), ring(0.72, 0.3, 3)];
    let top = Vector3::new(0.04, 1.0, -0.03);
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    st.set_smooth_group(u32::MAX);
    let mut tri = |a: Vector3, b: Vector3, c: Vector3, st: &mut Gd<SurfaceTool>| {
        // Godot: лицевая сторона — вершины по часовой стрелке, если смотреть снаружи
        st.add_vertex(a);
        st.add_vertex(c);
        st.add_vertex(b);
    };
    for w in 0..2 {
        let (lo, hi) = (&rings[w], &rings[w + 1]);
        for k in 0..SEG {
            let n = (k + 1) % SEG;
            tri(lo[k], hi[k], lo[n], &mut st);
            tri(lo[n], hi[k], hi[n], &mut st);
        }
    }
    for k in 0..SEG {
        tri(rings[2][k], top, rings[2][(k + 1) % SEG], &mut st);
    }
    st.generate_normals();
    let mut mat = StandardMaterial3D::new_gd();
    mat.set_albedo(Color::from_rgb(0.21, 0.16, 0.15));
    mat.set_roughness(0.95);
    st.set_material(&mat);
    st.commit().unwrap_or_else(godot::classes::ArrayMesh::new_gd)
}
