//! Живой 3D-фон главного меню: стык трёх биомов — Мидгарда (снег, слева), Теночтитлана (пустыня с озером,
//! вдали) и Бейдзина (джунгли, справа) — и непрерывные бои десятков воинов трёх фракций.
//!
//! Стычки расставлены по краям кадра: место каждой задано точкой экрана, а точка на земле находится лучом
//! из камеры. Середина кадра, где кнопки меню, остаётся спокойной. Бой условный: воины сходятся, бьют,
//! стрелки и осадные машины стреляют снарядами, павшие через несколько секунд уходят в землю, а с края
//! стычки подходит замена — бой не кончается.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use godot::classes::base_material_3d::{BillboardMode, ShadingMode, Transparency};
use godot::classes::cpu_particles_3d::{EmissionShape, Parameter};
use godot::classes::directional_light_3d::ShadowMode;
use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param as LightParam;
use godot::classes::mesh::PrimitiveType;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    AnimationPlayer, Camera3D, CpuParticles3D, DirectionalLight3D, Environment, INode3D, Mesh, MeshInstance3D, MultiMesh,
    MultiMeshInstance3D, Node3D, PackedScene, PlaneMesh, ProceduralSkyMaterial, QuadMesh, Sky, StandardMaterial3D, SurfaceTool,
    WorldEnvironment,
};
use godot::prelude::*;

use crate::profile::Faction;
use crate::rules::{self, Kind, Missile, UnitDef};

// ---------------------------------------------------------------------------------------------- рельеф
/// Земля — квадрат 2·HALF × 2·HALF метров, клетка CELL.
const HALF: f32 = 130.0;
const CELL: f32 = 2.5;
/// Озеро Теночтитлана — вдали по центру.
const LAKE: (f32, f32, f32) = (0.0, -68.0, 19.0);

#[derive(Clone, Copy, PartialEq)]
enum Biome {
    Snow,
    Desert,
    Jungle,
}

impl Biome {
    fn faction(self) -> Faction {
        match self {
            Biome::Snow => Faction::Scandinavians,
            Biome::Desert => Faction::Aztecs,
            Biome::Jungle => Faction::Chinese,
        }
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Угол точки вокруг стыка: 0 — вдаль (−z), +90 — вправо, −90 — влево, ±180 — к камере. Граница чуть волнистая.
fn angle(x: f32, z: f32) -> f32 {
    let r = (x * x + z * z).sqrt();
    x.atan2(-z).to_degrees() + 9.0 * (r * 0.08).sin() + 5.0 * (r * 0.21 + 1.0).sin()
}

/// Доли биомов в точке: снег (слева и слева у камеры), пустыня (вдали), джунгли (справа и справа у камеры).
fn weights(x: f32, z: f32) -> [f32; 3] {
    let a = angle(x, z);
    let a = if a > 180.0 { a - 360.0 } else if a < -180.0 { a + 360.0 } else { a };
    let desert = 1.0 - smooth(50.0, 68.0, a.abs());
    let side = 1.0 - desert;
    let snow = side * (1.0 - smooth(-8.0, 8.0, if a.abs() > 120.0 { a.signum() * (180.0 - a.abs()) } else { a }));
    let jungle = side - snow;
    [snow, desert, jungle]
}

fn biome_at(x: f32, z: f32) -> Biome {
    let w = weights(x, z);
    if w[0] >= w[1] && w[0] >= w[2] {
        Biome::Snow
    } else if w[1] >= w[2] {
        Biome::Desert
    } else {
        Biome::Jungle
    }
}

fn height(x: f32, z: f32) -> f32 {
    let mut h = 0.8 * (x * 0.045).sin() * (z * 0.05).cos() + 0.45 * (x * 0.11 + z * 0.07).sin() + 0.25 * (x * 0.23 - z * 0.19).sin();
    // к горизонту земля поднимается холмами
    let r = (x * x + z * z).sqrt();
    h += smooth(70.0, 120.0, r) * (5.0 + 2.5 * (x * 0.07).sin() + 2.0 * (z * 0.09).cos());
    // озеро
    let d = ((x - LAKE.0).powi(2) + (z - LAKE.1).powi(2)).sqrt();
    h -= 3.0 * (1.0 - smooth(LAKE.2 * 0.6, LAKE.2 * 1.25, d));
    h
}

/// Смесь цветов (у Color::lerp доля в f64).
fn mix(a: Color, b: Color, t: f32) -> Color {
    a.lerp(b, t as f64)
}

fn srgb(hex: u32) -> Color {
    Color::from_rgb(((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0)
}

/// Цвет земли: палитры карт Мидгард, Теночтитлан и Бейдзин, смешанные по долям биомов.
fn ground_color(x: f32, z: f32) -> Color {
    let n = 0.5 + 0.5 * ((x * 0.13).sin() * (z * 0.11).cos() + 0.5 * (x * 0.37 + z * 0.29).sin()) / 1.5;
    let n2 = 0.5 + 0.5 * (x * 0.071 - z * 0.053).sin();
    let snow = mix(mix(srgb(0xc9d3df), srgb(0xb4c2d3), n), srgb(0x8c9a86), smooth(0.72, 0.95, n2) * 0.8);
    let desert = mix(mix(srgb(0xd9bf8c), srgb(0xc9ab78), n), srgb(0xb98258), smooth(0.7, 0.95, n2) * 0.8);
    let jungle = mix(mix(srgb(0x5e7d3c), srgb(0x486a30), n), srgb(0x7a6a44), smooth(0.75, 0.95, n2) * 0.7);
    let w = weights(x, z);
    let mut c = Color::from_rgb(
        snow.r * w[0] + desert.r * w[1] + jungle.r * w[2],
        snow.g * w[0] + desert.g * w[1] + jungle.g * w[2],
        snow.b * w[0] + desert.b * w[1] + jungle.b * w[2],
    );
    // вытоптанная земля в середине, где сходятся биомы
    let r = (x * x + z * z).sqrt();
    c = mix(c, srgb(0xa89a7a), (1.0 - smooth(4.0, 14.0, r)) * 0.55);
    // берег и дно озера
    let d = ((x - LAKE.0).powi(2) + (z - LAKE.1).powi(2)).sqrt();
    c = mix(c, srgb(0xa08c6a), 1.0 - smooth(LAKE.2 * 1.0, LAKE.2 * 1.35, d));
    c = mix(c, srgb(0x5f7d70), 1.0 - smooth(LAKE.2 * 0.6, LAKE.2 * 0.95, d));
    c
}

// ---------------------------------------------------------------------------------------------- случай
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f(&mut self) -> f32 {
        (self.next() % 1_000_000) as f32 / 1_000_000.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

// ---------------------------------------------------------------------------------------------- воины
#[derive(Clone, Copy, PartialEq)]
enum State {
    /// Идёт к врагу (или к своему месту, если стрелок).
    Advance,
    Fight,
    Dying(f32),
}

struct Warrior {
    node: Gd<Node3D>,
    anim: Option<Gd<AnimationPlayer>>,
    clip: String,
    def: &'static UnitDef,
    faction: Faction,
    cluster: usize,
    side: usize,
    pos: Vector2,
    yaw: f32,
    state: State,
    target: Option<usize>,
    cooldown: f32,
    speed: f32,
    stride: f32,
    walk_len: f32,
}

impl Warrior {
    fn ranged(&self) -> bool {
        self.def.missile().is_some()
    }

    fn reach(&self) -> f32 {
        if self.def.kind == Kind::Cavalry { 2.4 } else { 1.5 }
    }

    fn play(&mut self, name: &str, speed: f32, blend: f32) {
        let Some(ap) = self.anim.as_mut() else { return };
        if self.clip != name && ap.has_animation(name) {
            ap.play_ex().name(name).custom_blend(blend as f64).done();
            self.clip = name.to_string();
        }
        ap.set_speed_scale(speed);
    }

    fn swing(&mut self) {
        if let Some(ap) = self.anim.as_mut() {
            if ap.has_animation("attack") {
                ap.stop();
                ap.play_ex().name("attack").custom_blend(0.08).done();
                ap.set_speed_scale(1.0);
                self.clip = "attack".into();
            }
        }
    }

    fn swinging(&self) -> bool {
        self.anim.as_ref().is_some_and(|ap| ap.is_playing() && ap.get_current_animation().to_string() == "attack")
    }
}

/// Стычка: место на земле, ось, по которой стоят стороны, и две фракции.
struct Cluster {
    center: Vector2,
    axis: Vector2,
    sides: [Faction; 2],
    radius: f32,
    /// Точка экрана стычки (доли ширины и высоты): по ней подкрепления выходят из-за ближнего края кадра.
    screen: (f32, f32),
}

/// Снаряд в полёте (стрела, болт, топор, камень).
struct Shot {
    node: Gd<Node3D>,
    from: Vector3,
    to: Vector3,
    t: f32,
    dur: f32,
    arc: f32,
    missile: Missile,
    spin: f32,
    target: Option<usize>,
    /// Кто бросил и из какой кости вылетает (праща катапульты, лук): точка вылета берётся в момент броска.
    shooter: usize,
    bone: Option<&'static str>,
    launched: bool,
}

/// Осадная машина на фланге: стреляет издалека по стычкам.
struct Siege {
    warrior: usize,
    /// Своя стычка и своя сторона в ней: бьёт по противоположной стороне.
    cluster: usize,
    side: usize,
    /// По кому целится: к нему машина медленно доворачивает, потом бросает.
    aim: Option<usize>,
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

/// Воины фракции для фона: без добытчиков, лодок и кораблей; осадные — отдельно.
fn fighters(f: Faction) -> Vec<&'static UnitDef> {
    rules::units(f)
        .iter()
        .filter(|u| !matches!(u.kind, Kind::Worker | Kind::FishingBoat | Kind::Siege) && !u.kind.is_ship())
        .collect()
}

// ---------------------------------------------------------------------------------------------- узел
#[derive(GodotClass)]
#[class(base = Node3D)]
pub struct MenuBackdrop {
    base: Base<Node3D>,
    cam: Option<Gd<Camera3D>>,
    cam_base: Vector3,
    cam_look: Vector3,
    time: f32,
    rng: Rng,
    scenes: HashMap<String, Gd<PackedScene>>,
    clusters: Vec<Cluster>,
    warriors: Vec<Warrior>,
    /// Ещё не созданные воины: (стычка, сторона) — появляются по нескольку за кадр, чтобы меню открылось сразу.
    queue: Vec<(usize, usize)>,
    sieges: Vec<Siege>,
    shots: Vec<Shot>,
}

#[godot_api]
impl INode3D for MenuBackdrop {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            cam: None,
            cam_base: Vector3::new(0.0, 25.0, 52.0),
            cam_look: Vector3::new(0.0, 0.0, -4.0),
            time: 0.0,
            rng: Rng(0x2545_f491_4f6c_dd1d),
            scenes: HashMap::new(),
            clusters: vec![],
            warriors: vec![],
            queue: vec![],
            sieges: vec![],
            shots: vec![],
        }
    }

    fn ready(&mut self) {
        self.build_environment();
        self.build_camera();
        self.build_ground();
        self.build_lake();
        self.plan_clusters();
        self.build_vegetation();
        self.build_buildings();
        self.build_particles();
        self.build_sieges();
    }

    fn process(&mut self, delta: f64) {
        let dt = (delta as f32).min(0.1);
        self.time += dt;
        self.move_camera();
        // воины появляются по нескольку за кадр (модели грузятся не все разом)
        for _ in 0..4 {
            let Some((c, s)) = self.queue.pop() else { break };
            self.spawn(c, s, true);
        }
        self.update_warriors(dt);
        self.update_sieges(dt);
        self.update_shots(dt);
    }
}

impl MenuBackdrop {
    fn scene(&mut self, path: &str) -> Option<Gd<PackedScene>> {
        if !self.scenes.contains_key(path) {
            let s = crate::assets::scene(path).ok()?;
            self.scenes.insert(path.to_string(), s);
        }
        self.scenes.get(path).cloned()
    }

    fn instance(&mut self, path: &str) -> Option<Gd<Node3D>> {
        let node = self.scene(path)?.instantiate()?.try_cast::<Node3D>().ok()?;
        self.base_mut().add_child(&node);
        Some(node)
    }

    // ------------------------------------------------------------------------------------------ мир
    fn build_environment(&mut self) {
        let mut sky_mat = ProceduralSkyMaterial::new_gd();
        sky_mat.set_sky_top_color(Color::from_rgb(0.36, 0.55, 0.82));
        sky_mat.set_sky_horizon_color(Color::from_rgb(0.80, 0.84, 0.86));
        sky_mat.set_sky_energy_multiplier(1.35);
        // камера смотрит чуть вниз: над холмами видна «нижняя половина» неба — пусть это будет дымка горизонта
        sky_mat.set_ground_horizon_color(Color::from_rgb(0.80, 0.84, 0.86));
        sky_mat.set_ground_bottom_color(Color::from_rgb(0.72, 0.78, 0.82));
        sky_mat.set_ground_energy_multiplier(1.35);
        let mut sky = Sky::new_gd();
        sky.set_material(&sky_mat);
        let mut env = Environment::new_gd();
        env.set_background(BgMode::SKY);
        env.set_sky(&sky);
        env.set_ambient_source(AmbientSource::COLOR);
        env.set_ambient_light_color(Color::from_rgb(0.74, 0.78, 0.88));
        env.set_ambient_light_energy(0.38);
        env.set_tonemapper(ToneMapper::FILMIC);
        env.set_tonemap_exposure(0.78);
        // дымка: дальние холмы и края земли растворяются в небе
        env.set_fog_enabled(true);
        env.set_fog_light_color(Color::from_rgb(0.70, 0.76, 0.82));
        env.set_fog_density(0.0042);
        env.set_fog_sky_affect(0.0);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&env);
        self.base_mut().add_child(&we);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_rotation_degrees(Vector3::new(-40.0, 38.0, 0.0));
        sun.set_color(Color::from_rgb(1.0, 0.94, 0.84));
        sun.set_param(LightParam::ENERGY, 0.88);
        sun.set_shadow(true);
        sun.set_shadow_mode(ShadowMode::ORTHOGONAL);
        sun.set_param(LightParam::SHADOW_MAX_DISTANCE, 110.0);
        self.base_mut().add_child(&sun);
    }

    fn build_camera(&mut self) {
        let mut cam = Camera3D::new_alloc();
        cam.set_fov(50.0);
        cam.set_far(420.0);
        self.base_mut().add_child(&cam);
        let (pos, look) = (self.cam_base, self.cam_look);
        cam.look_at_from_position(pos, look);
        cam.make_current();
        self.cam = Some(cam);
    }

    /// Медленное покачивание камеры: стычки остаются по краям кадра.
    fn move_camera(&mut self) {
        let t = self.time;
        let sway = Vector3::new(3.5 * (t * TAU / 52.0).sin(), 1.2 * (t * TAU / 37.0).sin(), 2.0 * (t * TAU / 61.0).sin());
        let look = self.cam_look + Vector3::new(2.0 * (t * TAU / 70.0).sin(), 0.0, 0.0);
        let pos = self.cam_base + sway;
        if let Some(cam) = self.cam.as_mut() {
            cam.look_at_from_position(pos, look);
        }
    }

    fn build_ground(&mut self) {
        let n = (2.0 * HALF / CELL) as i32;
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        for j in 0..=n {
            for i in 0..=n {
                let (x, z) = (-HALF + i as f32 * CELL, -HALF + j as f32 * CELL);
                st.set_color(ground_color(x, z));
                st.add_vertex(Vector3::new(x, height(x, z), z));
            }
        }
        let w = n + 1;
        for j in 0..n {
            for i in 0..n {
                let (a, b, c, d) = (j * w + i, j * w + i + 1, (j + 1) * w + i, (j + 1) * w + i + 1);
                for k in [a, b, c, b, d, c] {
                    st.add_index(k);
                }
            }
        }
        st.generate_normals();
        let Some(mesh) = st.commit() else { return };
        let mut mat = StandardMaterial3D::new_gd();
        mat.set_flag(godot::classes::base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        mat.set_flag(godot::classes::base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
        mat.set_roughness(1.0);
        let mut mi = MeshInstance3D::new_alloc();
        mi.set_mesh(&mesh);
        mi.set_material_override(&mat);
        mi.set_name("Ground");
        self.base_mut().add_child(&mi);
    }

    fn build_lake(&mut self) {
        let mut plane = PlaneMesh::new_gd();
        plane.set_size(Vector2::new(LAKE.2 * 2.6, LAKE.2 * 2.6));
        let mut mat = StandardMaterial3D::new_gd();
        mat.set_albedo(Color::from_rgba(0.22, 0.40, 0.44, 0.84));
        mat.set_transparency(Transparency::ALPHA);
        mat.set_roughness(0.08);
        mat.set_metallic(0.25);
        plane.set_material(&mat);
        let mut mi = MeshInstance3D::new_alloc();
        mi.set_mesh(&plane);
        mi.set_position(Vector3::new(LAKE.0, -0.9, LAKE.1));
        mi.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        self.base_mut().add_child(&mi);
    }

    /// Точка земли под точкой экрана (u, v — доли ширины и высоты) при исходном положении камеры.
    fn ground_under(&self, u: f32, v: f32) -> Option<Vector2> {
        let cam = self.cam.as_ref()?;
        let size = self.base().get_viewport()?.get_visible_rect().size;
        let s = Vector2::new(u * size.x, v * size.y);
        let (o, d) = (cam.project_ray_origin(s), cam.project_ray_normal(s));
        if d.y > -0.02 {
            return None;
        }
        // уточнение по рельефу: несколько шагов к поверхности
        let mut t = -o.y / d.y;
        for _ in 0..6 {
            let p = o + d * t;
            t = (height(p.x, p.z) - o.y) / d.y;
        }
        let p = o + d * t;
        Some(Vector2::new(p.x, p.z))
    }

    /// Стычки по краям кадра: слева и справа на разной глубине, в нижних углах и вдали по бокам.
    /// Каждая — две фракции; хозяин биома дерётся с гостями.
    fn plan_clusters(&mut self) {
        // (u, v, радиус, воинов на сторону)
        let spots: [(f32, f32, f32, usize); 9] = [
            (0.13, 0.50, 7.0, 5),
            (0.21, 0.74, 6.0, 5),
            (0.10, 0.90, 4.5, 3),
            (0.87, 0.50, 7.0, 5),
            (0.79, 0.74, 6.0, 5),
            (0.90, 0.90, 4.5, 3),
            (0.24, 0.31, 7.5, 4),
            (0.76, 0.31, 7.5, 4),
            (0.07, 0.30, 8.0, 3),
        ];
        let others = |b: Biome, k: usize| -> Faction {
            let all = [Faction::Scandinavians, Faction::Aztecs, Faction::Chinese];
            let home = b.faction();
            let rest: Vec<Faction> = all.into_iter().filter(|f| *f != home).collect();
            rest[k % 2]
        };
        for (k, (u, v, radius, per_side)) in spots.into_iter().enumerate() {
            let Some(center) = self.ground_under(u, v) else { continue };
            let b = biome_at(center.x, center.y);
            let a = self.rng.range(0.0, PI);
            let c = Cluster { center, axis: Vector2::new(a.cos(), a.sin()), sides: [b.faction(), others(b, k)], radius, screen: (u, v) };
            self.clusters.push(c);
            let ci = self.clusters.len() - 1;
            for s in 0..2 {
                for _ in 0..per_side {
                    self.queue.push((ci, s));
                }
            }
        }
        // порядок появления — вперемешку по стычкам
        let mut q = std::mem::take(&mut self.queue);
        for i in (1..q.len()).rev() {
            let j = (self.rng.next() % (i as u64 + 1)) as usize;
            q.swap(i, j);
        }
        self.queue = q;
    }

    /// Откуда подходит подкрепление: точка земли за ближним боковым краем кадра (не видно, как появляется).
    fn offscreen_point(&mut self, ci: usize, side: usize) -> Option<Vector2> {
        let (u, v) = self.clusters[ci].screen;
        let edge = if u < 0.5 { -0.14 } else { 1.14 };
        let dv = if side == 0 { -0.06 } else { 0.06 } + self.rng.range(-0.04, 0.04);
        self.ground_under(edge, (v + dv).clamp(0.2, 0.97))
    }

    /// Место появления на своём краю стычки.
    fn spawn_point(&mut self, ci: usize, side: usize, far: bool) -> Vector2 {
        let c = &self.clusters[ci];
        let (center, axis, r) = (c.center, c.axis, c.radius);
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let perp = Vector2::new(-axis.y, axis.x);
        let along = if far { r + self.rng.range(3.0, 8.0) } else { self.rng.range(1.5, r) };
        center + axis * sign * along + perp * self.rng.range(-r * 0.8, r * 0.8)
    }

    fn spawn(&mut self, ci: usize, side: usize, first: bool) {
        let faction = self.clusters[ci].sides[side];
        let list = fighters(faction);
        if list.is_empty() {
            return;
        }
        // пехота чаще, всадники и стрелки реже
        let def = loop {
            let d = list[(self.rng.next() % list.len() as u64) as usize];
            let keep = match d.kind {
                Kind::Cavalry => 0.35,
                _ if d.missile().is_some() => 0.55,
                _ => 1.0,
            };
            if self.rng.f() < keep {
                break d;
            }
        };
        let path = def.model(faction);
        let Some(node) = self.instance(&path) else { return };
        let pos = self.spawn_point(ci, side, !first);
        let anim = find_player(&node);
        let walk_len = anim.as_ref().and_then(|a| a.get_animation("walk")).map_or(1.0, |a| a.get_length());
        let cav = def.kind == Kind::Cavalry;
        let mut w = Warrior {
            node,
            anim,
            clip: String::new(),
            def,
            faction,
            cluster: ci,
            side,
            pos,
            yaw: 0.0,
            state: State::Advance,
            target: None,
            cooldown: self.rng.range(0.0, 1.5),
            speed: if cav { self.rng.range(4.5, 6.0) } else { self.rng.range(2.2, 3.0) },
            stride: if cav { 4.5 } else { 1.6 },
            walk_len,
        };
        let toward = self.clusters[ci].center - pos;
        w.yaw = toward.x.atan2(toward.y);
        w.node.set_position(Vector3::new(pos.x, height(pos.x, pos.y), pos.y));
        w.node.set_rotation(Vector3::new(0.0, w.yaw, 0.0));
        w.play("idle", 1.0, 0.0);
        self.warriors.push(w);
    }

    /// Вернуть павшего в строй: подходит с края своей стычки.
    fn respawn(&mut self, k: usize) {
        let (ci, side) = (self.warriors[k].cluster, self.warriors[k].side);
        // замена подходит маршем из-за края кадра, а не возникает рядом со стычкой
        let pos = match self.offscreen_point(ci, side) {
            Some(p) => p,
            None => self.spawn_point(ci, side, true),
        };
        if std::env::var("AOT_MENU_DEBUG").is_ok() {
            if let Some(cam) = self.cam.as_ref() {
                let sx = cam.unproject_position(Vector3::new(pos.x, height(pos.x, pos.y), pos.y));
                let w = self.base().get_viewport().map_or(1.0, |v| v.get_visible_rect().size.x);
                godot_print!("фон: замена в стычку {ci} выходит с x={:.2} ширины экрана (за краем: {})", sx.x / w, sx.x < 0.0 || sx.x > w);
            }
        }
        let w = &mut self.warriors[k];
        w.pos = pos;
        w.state = State::Advance;
        w.target = None;
        w.clip.clear();
        w.node.set_position(Vector3::new(pos.x, height(pos.x, pos.y), pos.y));
        w.node.set_visible(true);
    }

    fn kill(&mut self, k: usize) {
        let w = &mut self.warriors[k];
        if !matches!(w.state, State::Dying(_)) {
            w.state = State::Dying(0.0);
            w.target = None;
            w.clip.clear();
            w.play("death", 1.0, 0.1);
        }
    }

    fn alive(&self, k: usize) -> bool {
        !matches!(self.warriors[k].state, State::Dying(_))
    }

    /// Ближайший живой враг в той же стычке.
    fn nearest_enemy(&self, k: usize) -> Option<usize> {
        let me = &self.warriors[k];
        (0..self.warriors.len())
            .filter(|&o| o != k && self.warriors[o].cluster == me.cluster && self.warriors[o].side != me.side && self.alive(o))
            .min_by(|&a, &b| self.warriors[a].pos.distance_to(me.pos).total_cmp(&self.warriors[b].pos.distance_to(me.pos)))
    }

    fn update_warriors(&mut self, dt: f32) {
        let n = self.warriors.len();
        for k in 0..n {
            // павшие лежат, потом уходят в землю и возвращаются с края стычки
            if let State::Dying(t) = self.warriors[k].state {
                let t = t + dt;
                self.warriors[k].state = State::Dying(t);
                let p = self.warriors[k].pos;
                let sink = ((t - 4.0) / 1.5).clamp(0.0, 1.0) * 1.6;
                self.warriors[k].node.set_position(Vector3::new(p.x, height(p.x, p.y) - sink, p.y));
                if t > 5.6 {
                    self.warriors[k].node.set_visible(false);
                }
                if t > 6.5 {
                    self.respawn(k);
                }
                continue;
            }
            if self.warriors[k].def.kind == Kind::Siege {
                continue; // осадными машинами правит update_sieges: медленный разворот, бросок
            }
            if self.warriors[k].target.is_none_or(|t| !self.alive(t)) {
                self.warriors[k].target = self.nearest_enemy(k);
            }
            let Some(t) = self.warriors[k].target else {
                self.warriors[k].play("idle", 1.0, 0.2);
                continue;
            };
            let target_pos = self.warriors[t].pos;
            let ranged = self.warriors[k].ranged();
            let (pos, reach, speed) = (self.warriors[k].pos, self.warriors[k].reach(), self.warriors[k].speed);
            let to = target_pos - pos;
            let dist = to.length();
            // стрелки держатся на расстоянии, ближний бой сходится вплотную
            let want = if ranged { 9.0 } else { reach };
            self.warriors[k].cooldown -= dt;
            if dist > want + 0.3 {
                let dir = to / dist.max(0.01);
                let step = (speed * dt).min(dist - want);
                let w = &mut self.warriors[k];
                w.pos += dir * step;
                w.state = State::Advance;
                let walk = (speed / w.stride * w.walk_len).clamp(0.7, 2.6);
                if !w.swinging() {
                    w.play("walk", walk, 0.2);
                }
                w.yaw = turn(w.yaw, dir.x.atan2(dir.y), dt);
            } else {
                let w = &mut self.warriors[k];
                w.state = State::Fight;
                w.yaw = turn(w.yaw, to.x.atan2(to.y), dt);
                if w.cooldown <= 0.0 {
                    w.cooldown = if ranged { self.rng.range(2.0, 3.2) } else { self.rng.range(1.1, 1.8) };
                    w.swing();
                    if ranged {
                        self.fire(k, t);
                    } else if self.rng.f() < 0.13 {
                        self.kill(t);
                    }
                } else if !w.swinging() {
                    w.play("idle", 1.0, 0.15);
                }
            }
        }
        // воины не стоят друг в друге
        for a in 0..n {
            if !self.alive(a) {
                continue;
            }
            for b in a + 1..n {
                if !self.alive(b) || self.warriors[a].cluster != self.warriors[b].cluster {
                    continue;
                }
                let d = self.warriors[a].pos - self.warriors[b].pos;
                let l = d.length();
                let min = if self.warriors[a].def.kind == Kind::Cavalry || self.warriors[b].def.kind == Kind::Cavalry { 1.8 } else { 1.0 };
                if l < min && l > 0.001 {
                    let push = d / l * (min - l) * 0.5 * (dt * 8.0).min(1.0);
                    self.warriors[a].pos += push;
                    self.warriors[b].pos -= push;
                }
            }
        }
        for w in self.warriors.iter_mut() {
            if matches!(w.state, State::Dying(_)) {
                continue;
            }
            w.node.set_position(Vector3::new(w.pos.x, height(w.pos.x, w.pos.y), w.pos.y));
            w.node.set_rotation(Vector3::new(0.0, w.yaw, 0.0));
        }
    }

    // ------------------------------------------------------------------------------------------ снаряды
    fn fire(&mut self, k: usize, target: usize) {
        let w = &self.warriors[k];
        let Some(missile) = w.def.missile() else { return };
        // снаряд вылетает на кадре броска клипа attack (катапульта — когда рычаг взлетел)
        let (delay, bone) = Missile::release(w.def.proto);
        let launch = match w.def.kind {
            Kind::Cavalry => 2.1,
            Kind::Siege => 1.3,
            _ => 1.4,
        };
        let (from2, faction) = (w.pos, w.faction);
        let to2 = self.warriors[target].pos;
        let miss = self.rng.f() < 0.3;
        let off = if miss { Vector2::new(self.rng.range(-2.5, 2.5), self.rng.range(-2.5, 2.5)) } else { Vector2::ZERO };
        let from = Vector3::new(from2.x, height(from2.x, from2.y) + launch, from2.y);
        let to = Vector3::new(to2.x + off.x, height(to2.x + off.x, to2.y + off.y) + if miss { 0.0 } else { 1.0 }, to2.y + off.y);
        let (speed, arc) = missile.flight();
        let dist = from.distance_to(to);
        if std::env::var("AOT_MENU_DEBUG").is_ok() && matches!(missile, Missile::Boulder | Missile::BigBolt) {
            godot_print!("фон: {:?} летит {:.0} м, дуга {:.1} м", missile, dist, (dist * arc).min(7.0));
        }
        let path = w.def.shot_model.map_or_else(|| missile.model(faction), str::to_string);
        let Some(mut node) = self.instance(&path) else { return };
        let k_scale = match missile {
            Missile::Stone => 1.6,
            Missile::Boulder => 1.0,
            Missile::Axe => 1.4,
            _ => 1.7,
        };
        node.set_scale(Vector3::splat(k_scale));
        node.set_visible(false);
        self.shots.push(Shot {
            node,
            from,
            to,
            t: -delay,
            dur: (dist / speed).max(0.15),
            arc: (dist * arc).min(7.0),
            missile,
            spin: 0.0,
            target: (!miss).then_some(target),
            shooter: k,
            bone,
            launched: false,
        });
    }

    fn update_shots(&mut self, dt: f32) {
        let mut landed = vec![];
        // в момент броска — точка вылета из кости снаряда в модели стрелка
        for i in 0..self.shots.len() {
            let s = &self.shots[i];
            if !s.launched && s.t + dt >= 0.0 {
                let start = s.bone.and_then(|b| crate::game::bone_world(&self.warriors[s.shooter].node, b));
                if std::env::var("AOT_MENU_DEBUG").is_ok() && matches!(s.missile, Missile::Boulder | Missile::BigBolt) {
                    let base = self.warriors[s.shooter].pos;
                    match start {
                        Some(p) => godot_print!("фон: {:?} вылетает на высоте {:.1} м над землёй, в {:.1} м от центра машины", s.missile, p.y - height(base.x, base.y), Vector2::new(p.x, p.z).distance_to(base)),
                        None => godot_print!("фон: {:?} — кость снаряда не найдена", s.missile),
                    }
                }
                let s = &mut self.shots[i];
                if let Some(p) = start {
                    s.dur = (p.distance_to(s.to) / s.missile.flight().0).max(0.15);
                    s.from = p;
                }
                s.launched = true;
            }
        }
        for (i, s) in self.shots.iter_mut().enumerate() {
            s.t += dt;
            if s.t < 0.0 {
                continue;
            }
            let p = (s.t / s.dur).clamp(0.0, 1.0);
            let up = Vector3::new(0.0, 1.0, 0.0);
            let pos = s.from.lerp(s.to, p) + up * (s.arc * 4.0 * p * (1.0 - p));
            let vel = (s.to - s.from) + up * (s.arc * 4.0 * (1.0 - 2.0 * p));
            s.node.set_visible(true);
            s.node.set_position(pos);
            let yaw = vel.x.atan2(vel.z);
            let pitch = -vel.y.atan2(Vector2::new(vel.x, vel.z).length().max(0.001));
            match s.missile {
                Missile::Axe => {
                    s.spin += dt * 18.0;
                    s.node.set_rotation(Vector3::new(s.spin, yaw, 0.0));
                }
                Missile::Stone | Missile::Boulder => {
                    s.spin += dt * 6.0;
                    s.node.set_rotation(Vector3::new(s.spin, yaw, s.spin * 0.7));
                }
                _ => s.node.set_rotation(Vector3::new(pitch, yaw, 0.0)),
            }
            if s.t >= s.dur {
                landed.push(i);
            }
        }
        for &i in landed.iter().rev() {
            let mut s = self.shots.swap_remove(i);
            s.node.queue_free();
            if let Some(t) = s.target {
                let chance = if matches!(s.missile, Missile::Boulder | Missile::BigBolt) { 0.5 } else { 0.12 };
                if self.alive(t) && self.rng.f() < chance {
                    self.kill(t);
                }
            }
        }
    }

    // ------------------------------------------------------------------------------------------ осада
    /// Баллиста скандинавов и катапульта китайцев стоят позади своих в ближайшей стычке у края кадра
    /// и бьют по врагам этой же стычки — недалеко, по невысокой дуге.
    fn build_sieges(&mut self) {
        let plan = [(Faction::Scandinavians, "ballista", true), (Faction::Chinese, "catapult", false)];
        for (faction, id, left) in plan {
            // стычка с этой фракцией, ближайшая к своему боковому краю
            let Some(ci) = (0..self.clusters.len())
                .filter(|&c| self.clusters[c].sides.contains(&faction) && (self.clusters[c].screen.0 < 0.5) == left)
                .min_by(|&a, &b| {
                    let edge = |c: usize| if left { self.clusters[c].screen.0 } else { 1.0 - self.clusters[c].screen.0 };
                    edge(a).total_cmp(&edge(b))
                })
            else {
                continue;
            };
            let (center, axis, radius, sides) = {
                let c = &self.clusters[ci];
                (c.center, c.axis, c.radius, c.sides)
            };
            let side = if sides[0] == faction { 0 } else { 1 };
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let pos = center + axis * sign * (radius + 9.0);
            let Some(def) = rules::units(faction).iter().find(|d| d.id == id) else { continue };
            let Some(node) = self.instance(&def.model(faction)) else { continue };
            let anim = find_player(&node);
            let mut w = Warrior {
                node,
                anim,
                clip: String::new(),
                def,
                faction,
                cluster: usize::MAX,
                side,
                pos,
                yaw: 0.0,
                state: State::Fight,
                target: None,
                cooldown: self.rng.range(2.0, 5.0),
                speed: 0.0,
                stride: 1.0,
                walk_len: 1.0,
            };
            let to = center - pos;
            w.yaw = to.x.atan2(to.y);
            w.node.set_position(Vector3::new(pos.x, height(pos.x, pos.y), pos.y));
            w.node.set_rotation(Vector3::new(0.0, w.yaw, 0.0));
            w.play("idle", 1.0, 0.0);
            self.warriors.push(w);
            self.sieges.push(Siege { warrior: self.warriors.len() - 1, cluster: ci, side, aim: None });
            if std::env::var("AOT_MENU_DEBUG").is_ok() {
                godot_print!("фон: осада {id} в стычке {ci}");
            }
        }
    }
    fn update_sieges(&mut self, dt: f32) {
        for s in 0..self.sieges.len() {
            let k = self.sieges[s].warrior;
            self.warriors[k].cooldown -= dt;
            if self.warriors[k].swinging() {
                continue; // бросок идёт: рычаг взлетает и опускается, машина не поворачивается
            }
            if self.warriors[k].cooldown > 0.0 {
                self.warriors[k].play("idle", 1.0, 0.2);
                continue;
            }
            let (c, side) = (self.sieges[s].cluster, self.sieges[s].side);
            let victim = match self.sieges[s].aim.filter(|&v| self.alive(v)) {
                Some(v) => v,
                None => {
                    // цель — из ближних к тому, куда машина уже смотрит: тяжёлую раму не крутят на полкруга
                    let (me, yaw) = (self.warriors[k].pos, self.warriors[k].yaw);
                    let mut victims: Vec<(f32, usize)> = (0..self.warriors.len())
                        .filter(|&o| self.warriors[o].cluster == c && self.warriors[o].side != side && self.alive(o))
                        .map(|o| {
                            let to = self.warriors[o].pos - me;
                            (rules::turn_toward(yaw, to.x.atan2(to.y), 0.0).1, o)
                        })
                        .collect();
                    if victims.is_empty() {
                        continue;
                    }
                    victims.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let n = victims.len().min(3) as u64;
                    let v = victims[(self.rng.next() % n) as usize].1;
                    self.sieges[s].aim = Some(v);
                    v
                }
            };
            let to = self.warriors[victim].pos - self.warriors[k].pos;
            let w = &mut self.warriors[k];
            let (yaw, left) = rules::turn_toward(w.yaw, to.x.atan2(to.y), rules::SIEGE_TURN * dt);
            w.yaw = yaw;
            w.node.set_rotation(Vector3::new(0.0, w.yaw, 0.0));
            if left > 0.04 {
                // доворачивает на месте — колёса медленно катятся
                w.play("walk", 0.7, 0.2);
                continue;
            }
            if std::env::var("AOT_MENU_DEBUG").is_ok() {
                godot_print!("фон: {} развернулась и бросает", w.def.id);
            }
            w.cooldown = self.rng.range(5.0, 8.0);
            w.swing();
            self.sieges[s].aim = None;
            self.fire(k, victim);
        }
    }

    // ------------------------------------------------------------------------------------------ природа
    /// Деревья, кусты и горы трёх биомов (MultiMesh на модель). Поляны стычек и место перед камерой — свободны.
    fn build_vegetation(&mut self) {
        let biomes: [(Biome, &str, &[(&str, f32)], &str, usize); 3] = [
            (Biome::Snow, "snow", &[("spruce_a", 0.5), ("spruce_b", 0.3), ("spruce_c", 0.2)], "berry_bush", 260),
            (Biome::Desert, "desert", &[("mesquite_a", 0.5), ("mesquite_b", 0.35), ("desert_palm", 0.15)], "prickly_pear", 110),
            (Biome::Jungle, "jungle", &[("kapok", 0.2), ("jungle_tree", 0.55), ("jungle_palm", 0.25)], "banana_bush", 300),
        ];
        let mut placed: HashMap<String, Vec<Transform3D>> = HashMap::new();
        let clear: Vec<(Vector2, f32)> = self.clusters.iter().map(|c| (c.center, c.radius + 7.0)).collect();
        let free = |p: Vector2| -> bool {
            let lake = ((p.x - LAKE.0).powi(2) + (p.y - LAKE.1).powi(2)).sqrt() < LAKE.2 * 1.15;
            let near_cam = p.y > 18.0 && p.x.abs() < 26.0;
            let middle = p.length() < 12.0;
            !lake && !near_cam && !middle && clear.iter().all(|(c, r)| c.distance_to(p) > *r)
        };
        for (biome, dir, trees, bush, count) in biomes {
            let mut done = 0;
            let mut tries = 0;
            while done < count && tries < count * 40 {
                tries += 1;
                let p = Vector2::new(self.rng.range(-HALF + 6.0, HALF - 6.0), self.rng.range(-HALF + 6.0, HALF - 6.0));
                if biome_at(p.x, p.y) != biome || !free(p) {
                    continue;
                }
                // гуще — рощами
                let grove = 0.5 + 0.5 * (p.x * 0.09 + 1.3).sin() * (p.y * 0.08 - 0.7).cos();
                if self.rng.f() > 0.35 + 0.65 * grove {
                    continue;
                }
                let roll = self.rng.f();
                let model = if roll < 0.12 {
                    bush.to_string()
                } else {
                    let mut acc = 0.0;
                    let pick = self.rng.f();
                    trees.iter().find(|(_, w)| {
                        acc += w;
                        pick < acc
                    }).map_or(trees[0].0, |t| t.0).to_string()
                };
                let s = self.rng.range(0.85, 1.2);
                let basis = Basis::from_axis_angle(Vector3::UP, self.rng.range(0.0, TAU)).scaled(Vector3::splat(s));
                let at = Vector3::new(p.x, height(p.x, p.y) - 0.05, p.y);
                placed.entry(format!("res://assets/models/environment/{dir}/{model}/{model}.glb")).or_default().push(Transform3D::new(basis, at));
                done += 1;
            }
            // горы — по дуге у горизонта своего биома
            for m in 0..7 {
                let (lo, hi) = match biome {
                    Biome::Snow => (-170.0f32, -75.0f32),
                    Biome::Desert => (-50.0, 50.0),
                    Biome::Jungle => (75.0, 170.0),
                };
                let a = (lo + (hi - lo) * (m as f32 + self.rng.range(0.2, 0.8)) / 7.0).to_radians();
                let r = self.rng.range(88.0, 118.0);
                let p = Vector2::new(r * a.sin(), -r * a.cos());
                if p.y > 25.0 {
                    continue; // не прямо перед камерой
                }
                let model = ["mountain_a", "mountain_b", "mountain_c"][(self.rng.next() % 3) as usize];
                let s = self.rng.range(1.3, 2.2);
                let basis = Basis::from_axis_angle(Vector3::UP, self.rng.range(0.0, TAU)).scaled(Vector3::splat(s));
                let at = Vector3::new(p.x, height(p.x, p.y) - 0.3, p.y);
                placed.entry(format!("res://assets/models/environment/{dir}/{model}/{model}.glb")).or_default().push(Transform3D::new(basis, at));
            }
        }
        for (path, list) in placed {
            let Some(scene) = self.scene(&path) else { continue };
            let Some(mesh) = crate::map::model_mesh(&scene) else { continue };
            // тени — только у гор: тени сотен деревьев дорого стоят на слабой видеокарте
            self.multimesh(&mesh, &list, path.contains("/mountain_"));
        }
    }

    fn multimesh(&mut self, mesh: &Gd<Mesh>, list: &[Transform3D], shadows: bool) {
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(TransformFormat::TRANSFORM_3D);
        mm.set_mesh(mesh);
        mm.set_instance_count(list.len() as i32);
        for (i, t) in list.iter().enumerate() {
            mm.set_instance_transform(i as i32, *t);
        }
        let mut mmi = MultiMeshInstance3D::new_alloc();
        mmi.set_multimesh(&mm);
        if !shadows {
            mmi.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        }
        self.base_mut().add_child(&mmi);
    }

    /// Центр каждого народа в своём биоме у края кадра: большая хижина, пирамида, дворец, рядом дома.
    fn build_buildings(&mut self) {
        let plan = [
            ("scandinavians", "great_hut", 0.035, 0.62, 9.0),
            ("scandinavians", "house", 0.16, 0.40, 4.5),
            ("aztecs", "pyramid", 0.5, 0.245, 10.0),
            ("aztecs", "house", 0.40, 0.25, 4.5),
            ("chinese", "palace", 0.965, 0.62, 9.0),
            ("chinese", "house", 0.84, 0.40, 4.5),
        ];
        for (dir, id, u, v, side) in plan {
            let Some(p) = self.ground_under(u, v) else { continue };
            let path = format!("res://assets/models/buildings/{dir}/{id}/{id}.glb");
            let Some(mut node) = self.instance(&path) else { continue };
            node.set_position(Vector3::new(p.x, height(p.x, p.y) - 0.1, p.y));
            // фасадом к середине поля
            let yaw = (-p.x).atan2(-p.y);
            node.set_rotation(Vector3::new(0.0, yaw, 0.0));
            let k = crate::game::fit_scale(&node, side);
            node.set_scale(Vector3::splat(k));
            if let Some(mut ap) = find_player(&node) {
                if ap.has_animation("idle") {
                    ap.play_ex().name("idle").done();
                }
            }
        }
    }

    /// Снег над Мидгардом, тёплая пыль над пустыней, светлячки и пыльца над джунглями.
    fn build_particles(&mut self) {
        let fx = [
            // (u, v центра, цвет, размер, сколько, сила тяжести, начальная скорость)
            (0.18, 0.55, Color::from_rgba(1.0, 1.0, 1.0, 0.9), 0.09, 420, Vector3::new(0.4, -1.1, 0.0), 0.3),
            (0.5, 0.33, Color::from_rgba(1.0, 0.86, 0.62, 0.55), 0.06, 160, Vector3::new(0.6, 0.05, 0.0), 0.4),
            (0.82, 0.55, Color::from_rgba(0.85, 1.0, 0.55, 0.85), 0.07, 180, Vector3::new(0.0, 0.08, 0.0), 0.5),
        ];
        for (u, v, color, size, amount, gravity, vel) in fx {
            let Some(c) = self.ground_under(u, v) else { continue };
            let mut quad = QuadMesh::new_gd();
            quad.set_size(Vector2::new(size, size));
            let mut mat = StandardMaterial3D::new_gd();
            mat.set_shading_mode(ShadingMode::UNSHADED);
            mat.set_billboard_mode(BillboardMode::PARTICLES);
            mat.set_transparency(Transparency::ALPHA);
            mat.set_flag(godot::classes::base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
            quad.set_material(&mat);
            let mut p = CpuParticles3D::new_alloc();
            p.set_mesh(&quad);
            p.set_amount(amount);
            p.set_lifetime(9.0);
            p.set_pre_process_time(9.0);
            p.set_emission_shape(EmissionShape::BOX);
            p.set_emission_box_extents(Vector3::new(30.0, 8.0, 34.0));
            p.set_direction(Vector3::new(1.0, 0.2, 0.0));
            p.set_spread(180.0);
            p.set_gravity(gravity);
            p.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, vel * 0.4);
            p.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, vel);
            p.set_color(color);
            p.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            p.set_position(Vector3::new(c.x, height(c.x, c.y) + 7.0, c.y));
            self.base_mut().add_child(&p);
        }
    }
}

/// Плавный разворот по кратчайшей дуге.
fn turn(yaw: f32, want: f32, dt: f32) -> f32 {
    let mut d = (want - yaw) % TAU;
    if d > PI {
        d -= TAU;
    } else if d < -PI {
        d += TAU;
    }
    yaw + d * (1.0 - (-8.0 * dt).exp())
}
