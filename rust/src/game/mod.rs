//! Матч: карта, симуляция (`world`), ИИ, узлы Godot (`view`), интерфейс и управление мышью.
//!
//! Управление: левая кнопка — выделить (рамкой — группу, Shift — добавить), правая — приказ
//! (идти, добывать, строить, атаковать, работать на ферме; у здания — точка сбора), Esc — пауза.

mod ai;
mod ai_old;
mod fog;
mod grid;
mod minimap;
mod save;
mod view;
mod vision;
mod world;

use std::rc::Rc;

use godot::builtin::Side;
use godot::classes::control::{LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::{
    Button, CanvasLayer, CenterContainer, ColorRect, Control, DirectionalLight3D, Environment, GridContainer, HBoxContainer, INode3D,
    Input, InputEvent, InputEventKey, InputEventMouseButton, InputEventMouseMotion, Label, Node3D, PackedScene, PanelContainer, Time, VBoxContainer,
    WorldEnvironment,
};
use godot::global::{HorizontalAlignment, Key, MouseButton};
use godot::prelude::*;

use crate::cursor::{self, Cursor};
use crate::map::{self, MapData};
use crate::profile::{self, Faction, MatchConfig, SaveFile, SaveHeader};
use crate::rts_camera::RtsCamera;
use crate::rules::{self, BKind, Cost, UnitDef};
use ai::Ai;
use ai_old::AiOld;
use fog::Fog;
use minimap::Minimap;
pub(crate) use view::{bone_world, fit_scale};
use view::{Views, PLAYER_COLORS};
use world::{Blocker, Event, NodeKind, Order, Target, World};

struct Hover {
    enemy: Option<usize>,
    animal: Option<usize>,
    blocker: Option<Blocker>,
    farm: Option<usize>,
}

#[derive(Clone, Copy)]
enum Action {
    Train(&'static UnitDef),
    Build(BKind),
    Cancel,
    Stop,
    Gate,
}

struct Hud {
    top: Gd<Label>,
    info: Gd<Label>,
    buttons: Gd<GridContainer>,
    message: Gd<Label>,
    drag: Gd<ColorRect>,
    pause: Gd<Control>,
    end: Gd<Control>,
    end_text: Gd<Label>,
}

#[derive(GodotClass)]
#[class(base = Node3D)]
pub struct MatchNode {
    base: Base<Node3D>,
    config: Option<MatchConfig>,
    restore: Option<serde_json::Value>,
    map: Option<MapData>,
    world: Option<World>,
    views: Option<Views>,
    ais: Vec<Ai>,
    /// Прежний ИИ для сравнения (AOT_LEGACY=номера игроков через запятую).
    old_ais: Vec<AiOld>,
    cam: Option<Gd<RtsCamera>>,
    hud: Option<Hud>,
    selection: Vec<usize>,
    sel_building: Option<usize>,
    /// Выделенный ресурс карты (гора, дерево, куст…) — только для сведений в панели.
    sel_node: Option<usize>,
    drag_from: Option<Vector2>,
    placing: Option<BKind>,
    ghost: Option<Gd<Node3D>>,
    ghost_fit: f32,
    /// Стена: клетка, где зажали кнопку, и призраки участков вдоль линии.
    wall_from: Option<(i32, i32)>,
    wall_ghosts: Vec<Gd<Node3D>>,
    actions: Vec<Action>,
    buttons_key: String,
    hud_t: f32,
    message_t: f32,
    paused: bool,
    finished: bool,
    /// Шагов симуляции за кадр (для автопроверки: AOT_SPEED).
    speed: u32,
    /// Кадр матча (для проверочного сценария AOT_SCRIPT).
    frame: u32,
    quit_sent: bool,
    /// Проверка ограды: самое близкое расстояние юнита до участка стены.
    test_min: f32,
    /// Юниты проверочного сценария (AOT_SCRIPT=10).
    test_ids: Vec<usize>,
    /// Ролик «гномы за работой» (AOT_SCRIPT=12): планы камеры и время от начала.
    cine: Option<Cinema>,
    /// Замеры времени кадра (AOT_PERF=1).
    perf: Perf,
    /// Солнце и текущая дальность его теней: чем дальше камера, тем дальше тени, но не больше нужного.
    sun: Option<Gd<DirectionalLight3D>>,
    shadow_dist: f32,
    /// Текущая граница детализации деревьев (м; −1 — пересчитать).
    lod_dist: f32,
    /// Проверка встречного движения: где был каждый юнит 5 с назад.
    traffic_last: Vec<Vector2>,
    pair_close: std::collections::HashMap<usize, u32>,
    traffic_sec: Vec<Vector2>,
    headon_goal: Vec<Vector2>,
    headon_done: Vec<Option<f32>>,
    headon_land: usize,
    jams: u32,
    /// Проверка охоты: где был каждый добытчик на прошлом замере.
    hunt_last: Vec<Vector2>,
    /// День и ночь: окружение, дневные цвета неба и солнца, текущая «ночность» (0 — день, 1 — ночь; −1 — ещё не задано).
    env: Option<Gd<Environment>>,
    day_sky: Color,
    day_sun: Color,
    night: f32,
    /// Режим оптимизации (K / пауза): тени выключены, деревья упрощаются ближе. Кнопка в меню паузы.
    optimize: bool,
    opt_button: Option<Gd<Button>>,
    fog: Option<Fog>,
    minimap: Option<Minimap>,
    /// Левая кнопка зажата на миникарте: камера следует за курсором.
    minimap_drag: bool,
    /// Музыка матча: спокойная тема фракции, в бою — боевая.
    music: Option<crate::music::MatchMusic>,
}

#[godot_api]
impl INode3D for MatchNode {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            config: None,
            restore: None,
            map: None,
            world: None,
            views: None,
            ais: vec![],
            old_ais: vec![],
            cam: None,
            hud: None,
            selection: vec![],
            sel_building: None,
            sel_node: None,
            drag_from: None,
            placing: None,
            ghost: None,
            ghost_fit: 1.0,
            wall_from: None,
            wall_ghosts: vec![],
            actions: vec![],
            buttons_key: String::new(),
            hud_t: 0.0,
            message_t: 0.0,
            paused: false,
            finished: false,
            speed: 1,
            frame: 0,
            quit_sent: false,
            test_min: f32::MAX,
            test_ids: vec![],
            cine: None,
            perf: Perf::new(),
            sun: None,
            shadow_dist: 0.0,
            lod_dist: -1.0,
            traffic_last: vec![],
            pair_close: Default::default(),
            traffic_sec: vec![],
            headon_goal: vec![],
            headon_done: vec![],
            headon_land: 0,
            jams: 0,
            hunt_last: vec![],
            env: None,
            day_sky: Color::from_rgb(0.56, 0.62, 0.72),
            day_sun: Color::from_rgb(1.0, 0.96, 0.90),
            night: -1.0,
            optimize: false,
            opt_button: None,
            fog: None,
            minimap: None,
            minimap_drag: false,
            music: None,
        }
    }

    fn ready(&mut self) {
        if let Err(e) = self.start() {
            godot_error!("Матч не запущен: {e}");
        }
    }

    fn process(&mut self, delta: f64) {
        if self.world.is_none() {
            return;
        }
        // для проверок: фиксированный шаг (быстро и повторяемо без окна)
        let dt = if std::env::var("AOT_FIXED_DT").is_ok() { 0.1 } else { (delta as f32).min(0.1) };
        self.frame += 1;
        self.save_test();
        if self.frame % 100 == 0 && std::env::var("AOT_LODCHECK").is_ok() {
            if let Some(v) = self.views.as_ref() {
                let (bad, hidden) = v.spawned.lod_mismatch();
                godot_print!("LOD: срублено {hidden}, у срубленных видна упрощённая копия (или наоборот): {bad}");
            }
        }
        // сохранённый режим оптимизации включается на втором кадре, когда сцена уже собрана
        if self.frame == 2 && (std::env::var("AOT_OPT").is_ok() || profile::Profile::load().optimize) {
            self.set_optimize(true, false);
        }
        match std::env::var("AOT_SCRIPT").as_deref() {
            Ok("1") => self.test_script(),
            Ok("2") => self.combat_script(),
            Ok("3") => self.wall_script(),
            Ok("5") => self.enclosure_script(),
            Ok("6") => self.port_script(),
            Ok("7") => self.shots_script(),
            Ok("9") if self.frame == 5 => {
                // крупный план выстрела осадной машины сбоку: своя машина, враги в 17 м правее
                let w = self.world.as_mut().unwrap();
                // открытое место рядом со стартом: в 12 м вокруг всё проходимо
                let start = w.players[0].start;
                let open = |w: &World, p: Vector2| {
                    let c = w.grid.cell_of(p);
                    (-7..=13).all(|di| (-6..=6).all(|dj| w.grid.passable((c.0 + di, c.1 + dj), false)))
                };
                let at = (0..64)
                    .map(|k| {
                        let a = k as f32 * 0.7;
                        start + Vector2::new(a.cos(), a.sin()) * (14.0 + (k / 8) as f32 * 6.0)
                    })
                    .find(|&p| open(w, p))
                    .unwrap_or(start + Vector2::new(0.0, 22.0));
                let f = w.players[0].faction;
                if let Some(def) = rules::units(f).iter().find(|d| d.kind == rules::Kind::Siege) {
                    let id = w.spawn_unit(0, def, at);
                    // стоит вполоборота от цели: виден медленный разворот перед броском
                    w.units[id].as_mut().unwrap().facing = -0.8;
                    // цель — вражеский дом в 17 м правее (стоит на месте, к машине не бежит)
                    if let Some(house) = rules::building(w.players[1].faction, BKind::House) {
                        let cell = w.grid.cell_of(at + Vector2::new(17.0, 0.0));
                        w.place_building(1, house, cell, true);
                    }
                    w.command(id, Order::AttackMove(at + Vector2::new(17.0, 0.0)));
                    godot_print!("осада крупно: {}", def.title);
                }
                let mut cam = self.cam.clone().unwrap();
                cam.bind_mut().focus_on(at + Vector2::new(6.0, 0.0));
                cam.bind_mut().set_distance(20.0);
            }
            Ok("8") if self.frame == 50 => {
                // проверка боевой музыки: короткая стычка у базы, дальше тишина
                let w = self.world.as_mut().unwrap();
                let start = w.players[0].start;
                let foe = &rules::units(w.players[1].faction)[1];
                let e = w.spawn_unit(1, foe, start + Vector2::new(14.0, 6.0));
                w.units[e].as_mut().unwrap().hp = 4.0;
                let ours = &rules::units(w.players[0].faction)[1];
                for k in 0..3 {
                    let id = w.spawn_unit(0, ours, start + Vector2::new(11.0, 4.0 + k as f32));
                    w.command(id, Order::Attack(Target::Unit(e)));
                }
                godot_print!("музыка-проверка: стычка t={:.0}", w.time);
                // здоровье юнитов по таблицам (воины ×3, осада ×4, добытчики и лодки ×1)
                for f in profile::Faction::all() {
                    let list: Vec<String> = rules::units(f).iter().map(|u| format!("{} {}", u.title, u.hp)).collect();
                    godot_print!("здоровье {}: {}", f.title(), list.join(", "));
                }
            }
            Ok("10") => self.lava_script(),
            Ok("11") => self.truce_script(),
            Ok("12") => self.cinema_script(dt),
            Ok("13") => self.gather_script(),
            Ok("14") => self.speed_script(),
            Ok("15") => self.build_speed_script(),
            Ok("16") => self.transport_script(),
            Ok("17") => self.hunt_script(),
            Ok("18") => self.build_reach_script(),
            Ok("19") => self.queue_script(),
            Ok("21") => self.battle_shot_script(),
            Ok("22") => self.fell_script(),
            Ok("23") => self.traffic_script(),
            Ok("24") => self.headon_script(),
            Ok("25") => self.dropoff_script(),
            Ok("4") if self.frame == 5 => {
                // крупный план ближайшей горы с залежью; добытчики — на все её места (проверка «не бьют воздух»)
                let w = self.world.as_mut().unwrap();
                let start = w.players[0].start;
                if let Some(n) = w.nearest_mountain(start, 400.0, true) {
                    let p = w.nodes[n].pos;
                    let worker = rules::worker(w.players[0].faction);
                    let cap = w.node_cap(n);
                    for k in 0..cap {
                        let a = k as f32 / cap as f32 * std::f32::consts::TAU;
                        let at = p + Vector2::new(a.cos(), a.sin()) * (w.nodes[n].size as f32 * w.cell() * 0.5 + 4.0);
                        let id = w.spawn_unit(0, worker, at);
                        w.command(id, Order::Gather(n));
                    }
                    godot_print!("гора: размер {} клеток, мест {}, контур из модели: {}", w.nodes[n].size, cap, w.nodes[n].shape.is_some());
                    let mut cam = self.cam.clone().unwrap();
                    cam.bind_mut().focus_on(p);
                    cam.bind_mut().set_distance(22.0);
                }
            }
            _ => {}
        }
        let mut lap = std::time::Instant::now();
        if !self.paused && !self.finished {
            let mut world = self.world.take().unwrap();
            for _ in 0..self.speed {
                world.update(dt);
                self.perf.lap(0, &mut lap);
                // для постановочных снимков: AOT_NOAI=1 — ИИ не командует (юниты слушают только сценарий)
                if std::env::var("AOT_NOAI").is_err() {
                    for ai in self.ais.iter_mut() {
                        ai.update(&mut world, dt);
                    }
                    for ai in self.old_ais.iter_mut() {
                        ai.update(&mut world, dt);
                    }
                }
                self.perf.lap(1, &mut lap);
            }
            self.world = Some(world);
        }
        self.handle_events();
        self.perf.lap(2, &mut lap);
        if let (Some(m), Some(w)) = (self.music.as_mut(), self.world.as_ref()) {
            m.update(w.time, w.players[0].last_combat, (delta as f32).min(0.1));
        }
        self.selection.retain(|&k| self.world.as_ref().unwrap().unit(k).is_some());
        if let Some(b) = self.sel_building {
            if self.world.as_ref().unwrap().building(b).is_none() {
                self.sel_building = None;
            }
        }
        let ground_y = self.center_ground_y();
        let (w, v) = (self.world.as_ref().unwrap(), self.views.as_mut().unwrap());
        v.sync(w, &self.selection, self.sel_building, dt);
        self.perf.lap(3, &mut lap);
        if let Some(fog) = self.fog.as_mut() {
            if let Some(y) = ground_y {
                fog.set_ground(y);
            }
            fog.update(w, dt);
            self.perf.lap(4, &mut lap);
            v.apply_fog(w, fog);
            self.perf.lap(5, &mut lap);
        }
        v.sync_shots(w, self.fog.as_ref(), dt);
        let view = self.camera_area();
        if let (Some(m), Some(fog), Some(w)) = (self.minimap.as_mut(), self.fog.as_ref(), self.world.as_ref()) {
            m.update(w, fog, &self.selection, view, dt);
        }
        self.perf.lap(6, &mut lap);
        // деревья: полная модель ближе границы, дальше — упрощённая; граница отодвигается вместе с камерой,
        // чтобы и при отъезде деревья у центра экрана оставались настоящими (в режиме оптимизации — ближе)
        if let Some(cam) = self.cam.as_ref() {
            let d = cam.bind().distance();
            let want = if self.optimize {
                (d * 0.6 + 25.0).clamp(map::TREE_LOD_FAST, 110.0)
            } else {
                (d * 0.5 + 45.0).clamp(map::TREE_LOD_NEAR, 140.0)
            };
            if (want - self.lod_dist).abs() > 6.0 && std::env::var("AOT_LOD_NEAR").is_err() {
                self.lod_dist = want;
                if let Some(v) = self.views.as_mut() {
                    v.spawned.set_lod_distance(want);
                }
            }
        }
        // тени — только там, где их видно: дальность по расстоянию до камеры (чем дальше отъехали, тем дальше тени)
        if let (Some(sun), Some(cam)) = (self.sun.as_mut(), self.cam.as_ref()) {
            if std::env::var("AOT_SHADOW_DIST").is_err() {
                let want = (cam.bind().distance() * 1.6 + 25.0).clamp(100.0, 240.0);
                if (want - self.shadow_dist).abs() > 4.0 {
                    self.shadow_dist = want;
                    sun.set_param(godot::classes::light_3d::Param::SHADOW_MAX_DISTANCE, want);
                }
            }
        }
        self.update_daynight();
        self.update_ghost();
        if self.frame % 3 == 0 && !self.paused && !self.finished {
            self.update_cursor();
        } else if self.paused || self.finished {
            cursor::set(Cursor::Arrow);
        }
        self.hud_t -= dt;
        if self.hud_t <= 0.0 {
            self.hud_t = 0.2;
            self.update_hud();
        }
        if self.finished || self.world.as_ref().unwrap().over {
            if std::env::var("AOT_QUIT_ON_END").is_ok() && !self.quit_sent {
                self.quit_sent = true;
                let w = self.world.as_ref().unwrap();
                let alive: Vec<String> = w.players.iter().filter(|p| p.alive).map(|p| p.name.clone()).collect();
                godot_print!("ИТОГ: t={:.0} победитель {:?}{}", w.time, alive, self.report());
                self.base().get_tree().quit();
            }
        }
        if self.speed > 1 {
            let t = self.world.as_ref().unwrap().time;
            if (t / 60.0).floor() != ((t - dt * self.speed as f32) / 60.0).floor() {
                godot_print!("{}", self.report());
            }
        }
        self.message_t -= dt;
        if self.message_t <= 0.0 {
            if let Some(h) = self.hud.as_mut() {
                h.message.set_text("");
            }
        }
        let rest = lap.elapsed().as_secs_f64() * 1000.0;
        self.perf.frame_done(rest);
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if self.world.is_none() || self.finished {
            return;
        }
        if let Ok(k) = event.clone().try_cast::<InputEventKey>() {
            if k.is_pressed() && !k.is_echo() && k.get_keycode() == Key::K {
                self.set_optimize(!self.optimize, true);
                return;
            }
            if k.is_pressed() && !k.is_echo() && k.get_keycode() == Key::ESCAPE {
                if self.placing.is_some() {
                    self.cancel_placing();
                } else {
                    self.set_paused(!self.paused);
                }
            }
            return;
        }
        if self.paused {
            return;
        }
        let Ok(mb) = event.try_cast::<InputEventMouseButton>() else {
            if let Some(from) = self.drag_from {
                let to = self.mouse();
                self.show_drag(from, to);
            }
            return;
        };
        let pos = mb.get_position();
        match (mb.get_button_index(), mb.is_pressed()) {
            (MouseButton::LEFT, true) => {
                if self.placing == Some(BKind::Wall) {
                    self.wall_from = self.ground_at(pos).map(|g| self.world.as_ref().unwrap().grid.cell_of(g));
                } else if self.placing.is_some() {
                    self.place_at_mouse(pos);
                } else {
                    self.drag_from = Some(pos);
                }
            }
            (MouseButton::LEFT, false) => {
                if self.placing == Some(BKind::Wall) && self.wall_from.is_some() {
                    self.place_wall(pos);
                    return;
                }
                if let Some(from) = self.drag_from.take() {
                    self.hide_drag();
                    let add = Input::singleton().is_key_pressed(Key::SHIFT);
                    if from.distance_to(pos) < 8.0 {
                        self.click_select(pos, add);
                    } else {
                        self.box_select(from, pos, add);
                    }
                }
            }
            (MouseButton::RIGHT, true) => {
                if self.placing.is_some() {
                    self.cancel_placing();
                } else {
                    self.right_click(pos);
                }
            }
            _ => {}
        }
    }
}

#[godot_api]
impl MatchNode {
    /// Матч окончен: won — победа игрока; exit — вышел в меню сам.
    #[signal]
    pub fn finished(won: bool, exit: bool);
}

impl MatchNode {
    pub fn configure(&mut self, config: MatchConfig, restore: Option<serde_json::Value>) {
        self.config = Some(config);
        self.restore = restore;
    }

    fn start(&mut self) -> Result<(), String> {
        let config = self.config.clone().ok_or("нет настроек матча")?;
        let path = format!("res://assets/maps/{0}/{0}.json", config.map);
        let data = map::load_data(&path)?;
        let ground = Rc::new(map::load_heightmap(&data)?);
        self.add_environment(data.sky.as_deref(), data.sun.as_deref());
        let mut root = self.to_gd().upcast::<Node3D>();
        let spawned = map::spawn(&mut root, &data)?;

        let seed = (Time::singleton().get_ticks_usec() as u64) ^ 0x9e37_79b9;
        let mut w = World::new(&data, ground.clone(), seed);
        w.mode = config.rules.clone();
        // контуры гор из их моделей: добытчики встают вплотную к камню
        for k in 0..w.nodes.len() {
            if matches!(w.nodes[k].kind, NodeKind::Mountain { .. }) {
                let e = &data.entities[w.nodes[k].entity];
                if let Some(p) = spawned.profiles.get(&e.model) {
                    w.set_node_shape(k, p, e.rot, e.scale);
                }
            }
        }
        let mut starts: Vec<Vector2> = data.starts.iter().map(|s| Vector2::new(s.pos[0], s.pos[2])).collect();
        // игроков больше, чем стартов у карты (углы): ещё места на свободной суше
        let want = config.opponents as usize + 1;
        if starts.len() < want {
            let extra = w.extra_starts(want - starts.len());
            godot_print!("стартовых мест у карты {}, добавлено {} из {} нужных", starts.len(), extra.len(), want - starts.len());
            starts.extend(extra);
        }
        let opponents = (config.opponents as usize).min(starts.len() - 1);
        w.add_player(config.nickname.clone(), config.faction, false, config.difficulty, starts[0]);
        for k in 1..=opponents {
            let f = Faction::nth((w.rng.next() % Faction::count() as u64) as usize);
            // команда из настроек матча (игрок — в команде 1); не задана — каждый сам за себя
            let team = config.teams.get(k - 1).copied().filter(|t| (1..=12).contains(t)).unwrap_or(k as u8 + 1);
            let name = if team == 1 { format!("Союзник {k}") } else { format!("Противник {k}") };
            w.add_player(name, f, true, config.difficulty, starts[k]);
            w.players[k].team = team;
            w.players[k].behavior = config.behaviors.get(k - 1).copied().unwrap_or_default();
            self.ais.push(Ai::new(k));
        }
        // для проверок: AOT_TEAMS=1,1,2,2 — команды всех игроков по порядку
        if let Ok(list) = std::env::var("AOT_TEAMS") {
            for (p, s) in list.split(',').enumerate() {
                if let (Some(pl), Ok(t)) = (w.players.get_mut(p), s.trim().parse::<u8>()) {
                    pl.team = t;
                }
            }
        }
        // ворота пропускают союзников: сетке нужны команды
        let teams: Vec<u8> = w.players.iter().map(|p| p.team).collect();
        w.grid.set_teams(teams);
        // автопроверка: за игрока тоже играет ИИ, время ускорено
        if std::env::var("AOT_AUTOPLAY").is_ok_and(|v| v == "1") {
            self.ais.push(Ai::new(0));
        }
        // проверка ИИ: сложность игрока 0 и соперников, прежний ИИ у выбранных игроков
        let diff = |v: &str| match v {
            "0" => Some(crate::profile::Difficulty::Easy),
            "1" => Some(crate::profile::Difficulty::Normal),
            "2" => Some(crate::profile::Difficulty::Hard),
            _ => None,
        };
        if let Some(d) = std::env::var("AOT_DIFF0").ok().and_then(|v| diff(&v)) {
            w.players[0].difficulty = d;
        }
        if let Some(d) = std::env::var("AOT_DIFF").ok().and_then(|v| diff(&v)) {
            for p in 1..w.players.len() {
                w.players[p].difficulty = d;
            }
        }
        if let Ok(list) = std::env::var("AOT_LEGACY") {
            for p in list.split(',').filter_map(|s| s.trim().parse::<usize>().ok()) {
                self.ais.retain(|a| a.player != p);
                self.old_ais.push(AiOld::new(p));
            }
        }
        if let Ok(f) = std::env::var("AOT_FACTIONS") {
            // фракции по игрокам: "0,1,2"
            for (p, s) in f.split(',').enumerate() {
                if let (Some(pl), Ok(k)) = (w.players.get_mut(p), s.trim().parse::<usize>()) {
                    pl.faction = Faction::nth(k);
                }
            }
        }
        w.fog = config.fog && std::env::var("AOT_NOFOG").map_or(true, |v| v != "1");
        w.truce_end = config.truce_secs();
        self.speed = std::env::var("AOT_SPEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1).clamp(1, 32);
        let snap = self.restore.take().and_then(|v| serde_json::from_value::<save::Snapshot>(v).ok());
        let fog_runs = snap.as_ref().map(|s| s.fog.clone()).unwrap_or_default();
        match snap {
            Some(s) => save::restore(&mut w, &s),
            None => {
                for p in 0..w.players.len() {
                    w.setup_start(p);
                }
            }
        }
        let mut views = Views::new(root.clone(), spawned, w.players.len());
        views.add_ore(&w, w.players[0].faction.metal() == "Обсидиан");
        views.add_lava_rim(&w, &data);
        let mut fog = Fog::new(w.grid.n, w.cell(), !w.fog);
        fog.attach(&mut root);
        fog.unpack(&fog_runs);
        fog.update(&w, 1.0);
        views.apply_fog(&w, &fog);
        self.minimap = Some(Minimap::new(&config.map, &w, 236.0));
        self.fog = Some(fog);
        self.views = Some(views);
        self.world = Some(w);
        self.map = Some(data);
        self.handle_events();

        let w = self.world.as_ref().unwrap();
        let size = Vector2::new(w.grid.n as f32, w.grid.n as f32) * w.cell();
        let mut cam = RtsCamera::new_alloc();
        self.base_mut().add_child(&cam);
        // для снимков: AOT_CAM_PLAYER=<n> — камера сразу на старте игрока n
        let look = std::env::var("AOT_CAM_PLAYER").ok().and_then(|v| v.parse::<usize>().ok()).and_then(|k| starts.get(k).copied()).unwrap_or(starts[0]);
        cam.bind_mut().setup(size, ground, look);
        // для снимков и замеров: AOT_CAM_DIST=<м> — расстояние камеры
        if let Some(d) = std::env::var("AOT_CAM_DIST").ok().and_then(|v| v.parse::<f32>().ok()) {
            cam.bind_mut().set_distance(d);
        }
        // для снимков: AOT_CAM_YAW=<градусы> — поворот камеры вокруг базы (0 — по умолчанию)
        if let Some(deg) = std::env::var("AOT_CAM_YAW").ok().and_then(|v| v.parse::<f32>().ok()) {
            let mut c = cam.bind_mut();
            let (dist, pitch) = (c.distance(), c.pitch());
            c.set_view(look, deg.to_radians(), pitch, dist);
        }
        cam.make_current();
        self.cam = Some(cam);
        self.build_hud();
        // музыка матча — спокойная тема фракции игрока, в бою — боевая
        let mut owner = self.to_gd().upcast::<Node>();
        let faction = self.world.as_ref().unwrap().players[0].faction;
        let audible = profile::Profile::load().music && !crate::music::muted_for_tests();
        self.music = Some(crate::music::MatchMusic::new(&mut owner, faction, audible));
        godot_print!("Матч: {} за {}, противников {}", config.map, config.faction.title(), opponents);
        Ok(())
    }

    fn add_environment(&mut self, sky: Option<&str>, sun_color: Option<&str>) {
        let color = |hex: Option<&str>, default: Color| hex.and_then(|h| Color::from_html(h)).unwrap_or(default);
        let mut env = Environment::new_gd();
        env.set_background(BgMode::COLOR);
        env.set_bg_color(color(sky, Color::from_rgb(0.56, 0.62, 0.72)));
        env.set_ambient_source(AmbientSource::COLOR);
        env.set_ambient_light_color(Color::from_rgb(0.72, 0.78, 0.90));
        env.set_ambient_light_energy(0.35);
        env.set_tonemapper(ToneMapper::FILMIC);
        env.set_tonemap_exposure(0.72);
        let mut we = WorldEnvironment::new_alloc();
        we.set_environment(&env);
        self.day_sky = env.get_bg_color();
        self.env = Some(env.clone());
        self.base_mut().add_child(&we);
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_rotation_degrees(Vector3::new(-48.0, 35.0, 0.0));
        // замеры: размер карты теней и качество фильтра (мягкость краёв)
        {
            let mut rs = godot::classes::RenderingServer::singleton();
            if let Some(size) = std::env::var("AOT_SHADOW_SIZE").ok().and_then(|v| v.parse::<i32>().ok()) {
                rs.directional_shadow_atlas_set_size(size, true);
            }
            if let Some(q) = std::env::var("AOT_SHADOW_Q").ok().and_then(|v| v.parse::<i32>().ok()) {
                use godot::classes::rendering_server::ShadowQuality;
                let q = match q {
                    0 => ShadowQuality::HARD,
                    1 => ShadowQuality::SOFT_VERY_LOW,
                    2 => ShadowQuality::SOFT_LOW,
                    3 => ShadowQuality::SOFT_MEDIUM,
                    _ => ShadowQuality::SOFT_HIGH,
                };
                rs.directional_soft_shadow_filter_set_quality(q);
            }
        }
        // замеры: AOT_SCALE_3D=0.75 — разрешение 3D-картинки (интерфейс остаётся чётким)
        if let Some(k) = std::env::var("AOT_SCALE_3D").ok().and_then(|v| v.parse::<f32>().ok()) {
            if let Some(mut vp) = self.base().get_viewport() {
                vp.set_scaling_3d_scale(k);
            }
        }
        // замеры: AOT_HIDE=shadow — без теней
        sun.set_shadow(!std::env::var("AOT_HIDE").is_ok_and(|v| v.split(',').any(|x| x.trim() == "shadow")));
        sun.set_param(godot::classes::light_3d::Param::ENERGY, 0.85);
        // тени только рядом с камерой: на слабых видеокартах дальние тени дороги
        sun.set_param(godot::classes::light_3d::Param::SHADOW_MAX_DISTANCE, std::env::var("AOT_SHADOW_DIST").ok().and_then(|v| v.parse().ok()).unwrap_or(160.0));
        sun.set_shadow_mode(godot::classes::directional_light_3d::ShadowMode::ORTHOGONAL);
        sun.set_color(color(sun_color, Color::from_rgb(1.0, 0.96, 0.90)));
        self.day_sun = sun.get_color();
        self.sun = Some(sun.clone());
        self.base_mut().add_child(&sun);
    }

    fn handle_events(&mut self) {
        let Some(mut w) = self.world.take() else { return };
        let events: Vec<Event> = w.events.drain(..).collect();
        let v = self.views.as_mut().unwrap();
        let map = self.map.as_ref().unwrap();
        let mut messages = vec![];
        let mut end = None;
        for e in events {
            match e {
                Event::UnitSpawned(k) => v.add_unit(&w, k),
                Event::UnitRemoved(k) => v.remove_unit(k),
                Event::BuildingPlaced(k) => v.add_building(&w, k),
                Event::BuildingRemoved(k) => {
                    v.remove_building(k);
                    if let Some(f) = self.fog.as_mut() {
                        f.forget(k);
                    }
                }
                Event::NodeDepleted(n) => {
                    v.deplete(map, w.nodes[n].entity);
                    v.deplete_ore(n);
                }
                Event::AnimalKilled(n) => v.spawned.kill_animal(w.nodes[n].entity),
                Event::Message(text) => messages.push(text),
                Event::Defeated(p) if p == 0 => end = Some(false),
                Event::Victory(_) => end = Some(true),
                Event::Defeated(_) => {}
            }
        }
        self.world = Some(w);
        if let Some(text) = messages.pop() {
            self.pending_message(text);
        }
        if let Some(won) = end {
            self.pending_end(won);
        }
    }

    fn pending_message(&mut self, text: String) {
        self.message_t = 3.0;
        if let Some(h) = self.hud.as_mut() {
            h.message.set_text(&text);
        }
    }

    fn pending_end(&mut self, won: bool) {
        if self.finished {
            return;
        }
        self.finished = true;
        if let Some(h) = self.hud.as_mut() {
            let text = if won {
                "Победа!".to_string()
            } else {
                "Поражение".to_string()
            };
            h.end_text.set_text(&text);
            h.end.set_visible(true);
        }
    }

    // ------------------------------------------------------------------ мышь и мир
    fn mouse(&self) -> Vector2 {
        self.base().get_viewport().map_or(Vector2::ZERO, |v| v.get_mouse_position())
    }

    /// Точка на рельефе под курсором (x, z в метрах).
    fn ground_at(&self, screen: Vector2) -> Option<Vector2> {
        let cam = self.cam.as_ref()?;
        let w = self.world.as_ref()?;
        let o = cam.project_ray_origin(screen);
        let d = cam.project_ray_normal(screen);
        let mut prev = 0.0f32;
        let mut t = 0.0f32;
        while t < 3000.0 {
            let p = o + d * t;
            if p.y <= w.height(Vector2::new(p.x, p.z)).max(0.0) {
                // уточнение делением отрезка пополам
                let (mut a, mut b) = (prev, t);
                for _ in 0..12 {
                    let m = (a + b) / 2.0;
                    let q = o + d * m;
                    if q.y <= w.height(Vector2::new(q.x, q.z)).max(0.0) {
                        b = m;
                    } else {
                        a = m;
                    }
                }
                let q = o + d * b;
                return Some(Vector2::new(q.x, q.z));
            }
            prev = t;
            t += 2.0;
        }
        None
    }

    fn screen_of(&self, p: Vector2, y: f32) -> Option<Vector2> {
        let cam = self.cam.as_ref()?;
        let w = self.world.as_ref()?;
        let v = Vector3::new(p.x, w.height(p).max(0.0) + y, p.y);
        (!cam.is_position_behind(v)).then(|| cam.unproject_position(v))
    }

    fn click_select(&mut self, pos: Vector2, add: bool) {
        self.click_select_inner(pos, add);
        // ничего своего не выбрано — может быть, щёлкнули по ресурсу: покажем, что в нём
        self.sel_node = None;
        if self.selection.is_empty() && self.sel_building.is_none() {
            if let (Some(g), Some(w)) = (self.ground_at(pos), self.world.as_ref()) {
                let h = self.hover(w, pos, g);
                self.sel_node = match h.blocker {
                    Some(Blocker::Node(n)) => Some(n),
                    _ => h.animal,
                };
            }
        }
    }

    fn click_select_inner(&mut self, pos: Vector2, add: bool) {
        let w = self.world.as_ref().unwrap();
        let mut best: Option<(f32, usize)> = None;
        for (k, u) in w.units.iter().enumerate() {
            let Some(u) = u.as_ref().filter(|u| u.alive() && u.owner == 0) else { continue };
            if let Some(s) = self.screen_of(u.pos, 1.0) {
                let d = s.distance_to(pos);
                if d < 28.0 && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, k));
                }
            }
        }
        if !add {
            self.selection.clear();
            self.sel_building = None;
        }
        if let Some((_, k)) = best {
            if !self.selection.contains(&k) {
                self.selection.push(k);
            }
            self.sel_building = None;
        } else if let Some(g) = self.ground_at(pos) {
            let c = w.grid.cell_of(g);
            if let Some(Blocker::Building(b)) = w.blocker(c) {
                if w.building(b).is_some_and(|b| b.owner == 0) {
                    self.selection.clear();
                    self.sel_building = Some(b);
                }
            } else {
                // фермы клетки не занимают
                for (k, b) in w.buildings.iter().enumerate() {
                    if let Some(b) = b.as_ref().filter(|b| b.alive() && b.owner == 0 && b.def.kind == BKind::Farm) {
                        let (i, j, s) = b.rect();
                        if c.0 >= i && c.0 < i + s && c.1 >= j && c.1 < j + s {
                            self.selection.clear();
                            self.sel_building = Some(k);
                        }
                    }
                }
            }
        }
        self.buttons_key.clear();
    }

    fn box_select(&mut self, a: Vector2, b: Vector2, add: bool) {
        self.sel_node = None;
        let (lo, hi) = (Vector2::new(a.x.min(b.x), a.y.min(b.y)), Vector2::new(a.x.max(b.x), a.y.max(b.y)));
        let w = self.world.as_ref().unwrap();
        let mut picked = vec![];
        for (k, u) in w.units.iter().enumerate() {
            let Some(u) = u.as_ref().filter(|u| u.alive() && u.owner == 0) else { continue };
            if let Some(s) = self.screen_of(u.pos, 1.0) {
                if s.x >= lo.x && s.x <= hi.x && s.y >= lo.y && s.y <= hi.y {
                    picked.push(k);
                }
            }
        }
        // в рамке сразу и войско, и добытчики — берём только войско
        let army: Vec<usize> = picked.iter().copied().filter(|&k| w.unit(k).unwrap().military()).collect();
        let picked = if army.is_empty() { picked } else { army };
        if !add {
            self.selection.clear();
        }
        for k in picked {
            if !self.selection.contains(&k) {
                self.selection.push(k);
            }
        }
        self.sel_building = None;
        self.buttons_key.clear();
    }

    fn right_click(&mut self, pos: Vector2) {
        let Some(g) = self.ground_at(pos) else { return };
        let mut w = self.world.take().unwrap();
        // правый щелчок по своему транспорту — выбранные сухопутные юниты садятся на борт
        let ship = (0..w.units.len()).find(|&k| {
            w.unit(k).is_some_and(|u| u.owner == 0 && u.def.kind == rules::Kind::Transport && u.pos.distance_to(g) <= 3.5)
        });
        if let Some(ship) = ship {
            let mut room = rules::TRANSPORT_CAPACITY.saturating_sub(w.unit(ship).unwrap().cargo.len());
            let sel = self.selection.clone();
            let mut boarding = 0;
            for k in sel {
                let Some(u) = w.unit(k) else { continue };
                if u.ship() || room == 0 {
                    continue;
                }
                room -= 1;
                boarding += 1;
                w.command(k, Order::Board(ship));
            }
            self.world = Some(w);
            if boarding > 0 {
                self.pending_message(format!("Садятся на борт: {boarding}"));
            }
            return;
        }
        if let Some(b) = self.sel_building.filter(|_| self.selection.is_empty()) {
            if let Some(bd) = w.buildings[b].as_mut() {
                bd.rally = Some(g);
            }
            self.world = Some(w);
            self.pending_message("Точка сбора установлена".into());
            return;
        }
        let Hover { enemy, animal, blocker, farm: farm_here, .. } = self.hover(&w, pos, g);
        let n = self.selection.len();
        // Shift — приказ «потом»: после текущей работы и прежних приказов с Shift
        let queued = Input::singleton().is_key_pressed(Key::SHIFT);
        for (idx, &k) in self.selection.iter().enumerate() {
            let Some(u) = w.unit(k) else { continue };
            let (worker, builder, ship, military) = (u.is_worker(), u.is_builder(), u.ship(), u.military());
            let order = if let (Some(e), true) = (enemy, military) {
                Order::Attack(Target::Unit(e))
            } else if let (Some(a), true) = (animal, worker) {
                Order::Gather(a)
            } else if let (Some(f), true) = (farm_here, worker) {
                if w.building(f).unwrap().done() { Order::Farm(f) } else { Order::Build(f) }
            } else {
                match &blocker {
                    Some(Blocker::Node(r)) if (worker && w.nodes[*r].kind != NodeKind::Fish) || (ship && !military && w.nodes[*r].kind == NodeKind::Fish) => {
                        Order::Gather(*r)
                    }
                    Some(Blocker::Building(b)) => {
                        let bd = w.building(*b).unwrap();
                        if w.enemies(bd.owner, 0) && military {
                            Order::Attack(Target::Building(*b))
                        } else if bd.owner == 0 && builder && !bd.done() {
                            Order::Build(*b)
                        } else if bd.owner == 0 && u.carry.is_some() {
                            Order::Return { node: None, farm: None }
                        } else {
                            Order::Move(g)
                        }
                    }
                    _ => {
                        // строй: точки по спирали вокруг цели
                        let ring = (idx as f32).sqrt().ceil();
                        let a = idx as f32 * 2.4;
                        let off = if n > 1 { Vector2::new(a.cos(), a.sin()) * ring * 1.6 } else { Vector2::ZERO };
                        Order::Move(g + off)
                    }
                }
            };
            if queued {
                w.queue_order(k, order);
            } else {
                w.command(k, order);
            }
        }
        self.world = Some(w);
    }

    /// Что под курсором: вражеский юнит, животное, ресурс или здание, своя ферма.
    fn hover(&self, w: &World, pos: Vector2, g: Vector2) -> Hover {        // цель под курсором: вражеский юнит, животное, здание или ресурс
        let mut enemy = None;
        let fog = self.fog.as_ref();
        for (k, u) in w.units.iter().enumerate() {
            let Some(u) = u.as_ref().filter(|u| u.alive() && w.at_war(u.owner, 0) && fog.is_none_or(|f| f.sees(u.pos))) else { continue };
            if let Some(s) = self.screen_of_w(&w, u.pos) {
                if s.distance_to(pos) < 28.0 {
                    enemy = Some(k);
                }
            }
        }
        // ресурс под курсором: по расстоянию на экране (луч проходит сквозь крону и упирается в землю за деревом)
        let mut picked: Option<(f32, usize)> = None;
        for (k, n) in w.nodes.iter().enumerate() {
            if !n.alive() || n.pos.distance_to(g) > 40.0 {
                continue;
            }
            let (y, r) = match n.kind {
                NodeKind::Tree => (2.5, 30.0),
                NodeKind::Mountain { .. } => (2.5, 22.0 * n.size as f32),
                _ => (0.6, 24.0),
            };
            if let Some(s) = self.screen_of_w(&w, n.pos).map(|_| ()).and_then(|_| {
                let cam = self.cam.as_ref()?;
                let v = Vector3::new(n.pos.x, w.height(n.pos).max(0.0) + y, n.pos.y);
                (!cam.is_position_behind(v)).then(|| cam.unproject_position(v))
            }) {
                let d = s.distance_to(pos);
                if d < r && picked.is_none_or(|(bd, _)| d < bd) {
                    picked = Some((d, k));
                }
            }
        }
        let animal = picked.map(|p| p.1).filter(|&k| w.nodes[k].kind == NodeKind::Animal);
        let cell = w.grid.cell_of(g);
        let blocker = match picked {
            Some((_, k)) if w.nodes[k].kind != NodeKind::Animal => Some(Blocker::Node(k)),
            // чужое здание под туманом, которого ещё не видели, — для игрока там пусто
            _ => w.blocker(cell).filter(|b| match b {
                Blocker::Building(id) => fog.is_none_or(|f| f.shows_building(w, *id)),
                _ => true,
            }),
        };
        let farm_here = (0..w.buildings.len()).find(|&k| {
            w.building(k).is_some_and(|b| {
                let (i, j, s) = b.rect();
                b.owner == 0 && b.def.kind == BKind::Farm && cell.0 >= i && cell.0 < i + s && cell.1 >= j && cell.1 < j + s
            })
        });
        Hover { enemy, animal, blocker, farm: farm_here }
    }

    /// Курсор по ситуации: меч над врагом, инструмент над ресурсом, молоток над стройкой.
    fn update_cursor(&mut self) {
        let pos = self.mouse();
        if self.placing.is_some() {
            let ok = self.placing_cell(pos).is_some_and(|(_, _, ok)| ok);
            cursor::set(if ok { Cursor::Build } else { Cursor::Forbidden });
            return;
        }
        let (Some(w), true) = (self.world.as_ref(), !self.selection.is_empty()) else {
            cursor::set(Cursor::Arrow);
            return;
        };
        let Some(g) = self.ground_at(pos) else {
            cursor::set(Cursor::Arrow);
            return;
        };
        let units: Vec<_> = self.selection.iter().filter_map(|&k| w.unit(k)).collect();
        let military = units.iter().any(|u| u.military());
        let workers = units.iter().any(|u| u.is_worker());
        let boats = units.iter().any(|u| u.ship() && !u.military());
        let h = self.hover(w, pos, g);
        let c = if h.enemy.is_some() && military {
            Cursor::Attack
        } else if h.animal.is_some() && workers {
            Cursor::Food
        } else if h.farm.is_some() && workers {
            Cursor::Food
        } else {
            match h.blocker {
                Some(Blocker::Node(n)) => match w.nodes[n].kind {
                    NodeKind::Tree if workers => Cursor::Wood,
                    NodeKind::Mountain { .. } if workers => Cursor::Mine,
                    NodeKind::Bush if workers => Cursor::Food,
                    NodeKind::Fish if boats => Cursor::Food,
                    _ => Cursor::Arrow,
                },
                Some(Blocker::Building(b)) => match w.building(b) {
                    Some(bd) if w.enemies(bd.owner, 0) && military => Cursor::Attack,
                    Some(bd) if bd.owner == 0 && workers && !bd.done() => Cursor::Build,
                    _ => Cursor::Arrow,
                },
                None => Cursor::Arrow,
            }
        };
        cursor::set(c);
    }
    fn screen_of_w(&self, w: &World, p: Vector2) -> Option<Vector2> {
        let cam = self.cam.as_ref()?;
        let v = Vector3::new(p.x, w.height(p).max(0.0) + 1.0, p.y);
        (!cam.is_position_behind(v)).then(|| cam.unproject_position(v))
    }

    // ------------------------------------------------------------------ стройка
    fn start_placing(&mut self, kind: BKind) {
        self.cancel_placing();
        let w = self.world.as_ref().unwrap();
        let f = w.players[0].faction;
        let Some(def) = rules::building(f, kind) else { return };
        if let Ok(scene) = crate::assets::scene(&def.model(f)) {
            if let Some(node) = scene.instantiate() {
                let mut node = node.cast::<Node3D>();
                self.base_mut().add_child(&node);
                let fit = view::fit_scale(&node, def.size as f32 * world::CELL_M);
                node.set_scale(Vector3::splat(fit));
                self.ghost_fit = fit;
                self.ghost = Some(node);
            }
        }
        self.placing = Some(kind);
        self.pending_message(format!("{}: левый клик — поставить, правый — отмена", def.title));
    }

    fn cancel_placing(&mut self) {
        self.placing = None;
        self.wall_from = None;
        for mut g in self.wall_ghosts.drain(..) {
            g.queue_free();
        }
        if let Some(mut g) = self.ghost.take() {
            g.queue_free();
        }
    }

    fn placing_cell(&self, screen: Vector2) -> Option<(rules::BKind, (i32, i32), bool)> {
        let kind = self.placing?;
        let w = self.world.as_ref()?;
        let def = rules::building(w.players[0].faction, kind)?;
        let g = self.ground_at(screen)?;
        let half = def.size as f32 / 2.0;
        let at = ((g.x / w.cell() - half).round() as i32, (g.y / w.cell() - half).round() as i32);
        // строить можно только на разведанном
        let seen = self.fog.as_ref().is_none_or(|f| f.seen_cell((at.0 + def.size / 2, at.1 + def.size / 2)));
        Some((kind, at, seen && w.can_place(def, at)))
    }

    /// Линия стены от клетки нажатия до курсора (пока кнопка не зажата — одна клетка под курсором).
    fn wall_preview(&self) -> Option<Vec<((i32, i32), f32, f32)>> {
        let w = self.world.as_ref()?;
        let to = w.grid.cell_of(self.ground_at(self.mouse())?);
        Some(World::wall_line(self.wall_from.unwrap_or(to), to))
    }

    fn update_wall_ghosts(&mut self) {
        let Some(line) = self.wall_preview() else { return };
        let w = self.world.as_ref().unwrap();
        let f = w.players[0].faction;
        let Some(def) = rules::building(f, BKind::Wall) else { return };
        let cell = w.cell();
        let info: Vec<(Vector3, f32, f32, bool, bool)> = line
            .iter()
            .enumerate()
            .map(|(k, &(c, rot, stretch))| {
                let p = w.grid.center(c);
                let post = k == 0 || k + 1 == line.len();
                (Vector3::new(p.x, w.height(p), p.y), rot, stretch, w.can_place(def, c), post)
            })
            .collect();
        let _ = cell;
        while self.wall_ghosts.len() > info.len() {
            if let Some(mut g) = self.wall_ghosts.pop() {
                g.queue_free();
            }
        }
        for (k, &(p, rot, stretch, ok, post)) in info.iter().enumerate() {
            if k >= self.wall_ghosts.len() {
                let path = if post {
                    format!("res://assets/models/buildings/{}/wall_post/wall_post.glb", f.dir())
                } else {
                    def.model(f)
                };
                let Some(node) = crate::assets::scene(&path).ok().and_then(|s| s.instantiate()) else { return };
                let node = node.cast::<Node3D>();
                self.base_mut().add_child(&node);
                self.wall_ghosts.push(node);
            }
            let g = &mut self.wall_ghosts[k];
            g.set_position(p + Vector3::new(0.0, if ok { 0.0 } else { 0.6 }, 0.0));
            g.set_rotation(Vector3::new(0.0, rot, 0.0));
            g.set_scale(if ok { Vector3::new(stretch, 1.0, 1.0) } else { Vector3::new(stretch, 0.25, 1.0) });
        }
    }

    fn place_wall(&mut self, screen: Vector2) {
        let Some(from) = self.wall_from.take() else { return };
        let Some(g) = self.ground_at(screen) else { return };
        let mut w = self.world.take().unwrap();
        let to = w.grid.cell_of(g);
        match w.order_wall(0, from, to) {
            Ok(ids) => {
                let first = ids[0];
                let queued = Input::singleton().is_key_pressed(Key::SHIFT);
                for &k in &self.selection {
                    if w.unit(k).is_some_and(|u| u.is_builder()) {
                        if queued {
                            w.queue_order(k, Order::Build(first));
                        } else {
                            w.command(k, Order::Build(first));
                        }
                    }
                }
                self.world = Some(w);
                self.pending_message(format!("Стена: участков {}", ids.len()));
                if !Input::singleton().is_key_pressed(Key::SHIFT) {
                    self.cancel_placing();
                }
            }
            Err(e) => {
                self.world = Some(w);
                self.pending_message(e.to_string());
            }
        }
    }

    fn update_ghost(&mut self) {
        if self.placing == Some(BKind::Wall) {
            self.update_wall_ghosts();
            return;
        }
        let Some(info) = self.placing_cell(self.mouse()) else { return };
        let (kind, at, ok) = info;
        let w = self.world.as_ref().unwrap();
        let def = rules::building(w.players[0].faction, kind).unwrap();
        let c = Vector2::new((at.0 as f32 + def.size as f32 / 2.0) * w.cell(), (at.1 as f32 + def.size as f32 / 2.0) * w.cell());
        let y = if kind == BKind::Port { 0.0 } else { w.height(c) };
        if let Some(g) = self.ghost.as_mut() {
            g.set_position(Vector3::new(c.x, y + if ok { 0.0 } else { 0.6 }, c.y));
            let f = self.ghost_fit;
            g.set_scale(if ok { Vector3::splat(f) } else { Vector3::new(f, f * 0.25, f) });
        }
    }

    fn place_at_mouse(&mut self, screen: Vector2) {
        let Some((kind, at, _)) = self.placing_cell(screen) else { return };
        let mut w = self.world.take().unwrap();
        match w.order_building(0, kind, at) {
            Ok(b) => {
                // с Shift стройки встают в очередь: строители построят их по порядку
                let queued = Input::singleton().is_key_pressed(Key::SHIFT);
                for &k in &self.selection {
                    if w.unit(k).is_some_and(|u| u.is_builder()) {
                        if queued {
                            w.queue_order(k, Order::Build(b));
                        } else {
                            w.command(k, Order::Build(b));
                        }
                    }
                }
                self.world = Some(w);
                if !Input::singleton().is_key_pressed(Key::SHIFT) {
                    self.cancel_placing();
                }
            }
            Err(e) => {
                self.world = Some(w);
                self.pending_message(e.to_string());
            }
        }
    }

    // ------------------------------------------------------------------ интерфейс
    fn on_action(&mut self, k: usize) {
        let Some(&a) = self.actions.get(k) else { return };
        match a {
            Action::Build(kind) => self.start_placing(kind),
            Action::Train(def) => {
                if let Some(b) = self.sel_building {
                    let res = self.world.as_mut().unwrap().order_train(b, def);
                    if let Err(e) = res {
                        self.pending_message(e.to_string());
                    }
                }
            }
            Action::Cancel => {
                if let Some(b) = self.sel_building {
                    self.world.as_mut().unwrap().cancel_train(b);
                }
            }
            Action::Gate => {
                if let Some(b) = self.sel_building {
                    match self.world.as_mut().unwrap().make_gate(b) {
                        Ok(g) => {
                            self.sel_building = Some(g);
                            self.pending_message("Ворота готовы: свои проходят, чужие — нет".into());
                        }
                        Err(e) => self.pending_message(e.to_string()),
                    }
                }
            }
            Action::Stop => {
                let w = self.world.as_mut().unwrap();
                for &u in &self.selection {
                    w.command(u, Order::Idle);
                }
            }
        }
        self.update_hud();
    }

    /// Режим оптимизации для слабых видеокарт: тени выключены (самая дорогая часть кадра), полные модели деревьев —
    /// только рядом с камерой. Клавиша K или кнопка в меню паузы; выбор запоминается в профиле.
    fn set_optimize(&mut self, on: bool, announce: bool) {
        self.optimize = on;
        if let Some(sun) = self.sun.as_mut() {
            sun.set_shadow(!on);
        }
        // граница детализации деревьев пересчитается на следующем кадре
        self.lod_dist = -1.0;
        if let Some(b) = self.opt_button.as_mut() {
            b.set_text(if on { "Режим оптимизации: вкл (K)" } else { "Режим оптимизации: выкл (K)" });
        }
        if announce {
            let mut p = profile::Profile::load();
            p.optimize = on;
            p.save();
            let text = if on { "Режим оптимизации включён: без теней, деревья проще (K — выключить)" } else { "Режим оптимизации выключен" };
            self.message_t = 3.0;
            if let Some(h) = self.hud.as_mut() {
                h.message.set_text(text);
            }
        }
    }

    /// День и ночь (если включены в настройках партии): день длится N минут, потом плавный переход в ночь,
    /// ночь — столько же, потом снова рассвет. Меняются сила и цвет солнца (ночью — слабая голубоватая «луна»),
    /// рассеянный свет и цвет неба. Переход — четверть полупериода, но не дольше 90 секунд.
    fn update_daynight(&mut self) {
        let Some(min) = self.config.as_ref().map(|c| c.daynight_min).filter(|&m| m > 0) else { return };
        let Some(w) = self.world.as_ref() else { return };
        // для проверок: AOT_DAYNIGHT_SEC — длина дня в секундах вместо минут
        let half = std::env::var("AOT_DAYNIGHT_SEC").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(min as f32 * 60.0).max(2.0);
        let tr = (half * 0.25).clamp(1.0, 90.0);
        let t = w.time % (2.0 * half);
        let smooth = |x: f32| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let f = if t < half - tr {
            0.0
        } else if t < half {
            smooth((t - (half - tr)) / tr)
        } else if t < 2.0 * half - tr {
            1.0
        } else {
            1.0 - smooth((t - (2.0 * half - tr)) / tr)
        };
        if (f - self.night).abs() < 0.002 {
            return;
        }
        self.night = f;
        let k = f as f64;
        if let Some(sun) = self.sun.as_mut() {
            sun.set_param(godot::classes::light_3d::Param::ENERGY, 0.85 + (0.16 - 0.85) * f);
            sun.set_color(self.day_sun.lerp(Color::from_rgb(0.60, 0.70, 1.0), k));
        }
        if let Some(env) = self.env.as_mut() {
            env.set_ambient_light_energy(0.35 + (0.14 - 0.35) * f);
            env.set_ambient_light_color(Color::from_rgb(0.72, 0.78, 0.90).lerp(Color::from_rgb(0.34, 0.42, 0.68), k));
            env.set_bg_color(self.day_sky.lerp(Color::from_rgb(0.05, 0.07, 0.15), k));
        }
    }

    fn set_paused(&mut self, p: bool) {
        self.paused = p;
        if let Some(h) = self.hud.as_mut() {
            h.pause.set_visible(p);
        }
    }

    /// Проверка сохранения (вместе с AOT_SAVE_DIR): AOT_SAVETEST=<секунды> — сохранить в слот 3 на этой секунде
    /// матча, напечатать сводку и выйти; AOT_LOADCHECK=1 — после загрузки напечатать такую же сводку и выйти.
    fn save_test(&mut self) {
        let Some(w) = self.world.as_ref() else { return };
        let summary = |w: &World| {
            let units = w.units.iter().flatten().filter(|u| u.alive()).count();
            let blds = w.buildings.iter().flatten().filter(|b| b.alive()).count();
            let res: Vec<String> = w.players.iter().map(|p| format!("{}:{}/{}/{}/{} нас {}/{}", p.faction.title(), p.res.food, p.res.wood, p.res.stone, p.res.metal, p.pop_used, p.pop_cap)).collect();
            format!("t={:.0} юнитов {units} зданий {blds} | {}", w.time, res.join(" | "))
        };
        if std::env::var("AOT_SAVE_DIR").is_err() {
            return;
        }
        if let Some(t) = std::env::var("AOT_SAVETEST").ok().and_then(|v| v.parse::<f32>().ok()) {
            if w.time >= t && !self.quit_sent {
                let s = summary(w);
                self.save_to(2);
                godot_print!("СОХРАНЕНО: {s}");
                self.quit_sent = true;
                self.base().get_tree().quit();
            }
        } else if std::env::var("AOT_LOADCHECK").is_ok() && self.frame == 5 && !self.quit_sent {
            godot_print!("ЗАГРУЖЕНО: {}", summary(w));
            self.quit_sent = true;
            self.base().get_tree().quit();
        }
    }

    fn save_to(&mut self, slot: usize) {
        // пассажиры транспорта высаживаются на берег — иначе в файле они потеряются
        if let Some(w) = self.world.as_mut() {
            w.unload_everything();
        }
        let (Some(w), Some(config)) = (self.world.as_ref(), self.config.clone()) else { return };
        let mut snap = save::snapshot(w);
        if let Some(f) = self.fog.as_ref() {
            snap.fog = f.pack();
        }
        let title = MapTitle::of(&config.map);
        let file = SaveFile {
            header: SaveHeader {
                title: format!("{title} — {}", config.faction.title()),
                saved_at: Time::singleton().get_datetime_string_from_system_ex().use_space(true).done().to_string(),
            },
            config,
            state: serde_json::to_value(snap).unwrap_or_default(),
        };
        profile::write_save(slot, &file);
        self.pending_message(format!("Сохранено в слот {}", slot + 1));
        self.set_paused(false);
    }

    /// Проверочный сценарий ввода: настоящие события мыши через Input.parse_input_event —
    /// рамкой выделить всех, правой кнопкой отправить к ближайшей ели.
    fn test_script(&mut self) {
        let click = |pos: Vector2, button: MouseButton, pressed: bool| {
            let mut ev = InputEventMouseButton::new_gd();
            ev.set_position(pos);
            ev.set_global_position(pos);
            ev.set_button_index(button);
            ev.set_pressed(pressed);
            Input::singleton().parse_input_event(&ev);
        };
        match self.frame {
            40 => click(Vector2::new(20.0, 40.0), MouseButton::LEFT, true),
            44 => click(Vector2::new(1580.0, 720.0), MouseButton::LEFT, false),
            50 => {
                let w = self.world.as_ref().unwrap();
                let start = w.players[0].start;
                let tree = w.nearest_node(NodeKind::Tree, start, 400.0, false);
                godot_print!("сценарий: выделено {}, ель {:?}", self.selection.len(), tree);
                // parse_input_event ждёт координаты окна, а unproject_position даёт координаты области отрисовки
                let vp = self.base().get_viewport().unwrap().get_visible_rect().size;
                let win = godot::classes::DisplayServer::singleton().window_get_size();
                let k = Vector2::new(win.x as f32 / vp.x, win.y as f32 / vp.y);
                if let Some(s) = tree.and_then(|t| self.screen_of(w.nodes[t].pos, 0.5)) {
                    click(s * k, MouseButton::RIGHT, true);
                    click(s * k, MouseButton::RIGHT, false);
                }
            }
            52 => {
                // навести мышь на ель и проверить курсор
                let w = self.world.as_ref().unwrap();
                let start = w.players[0].start;
                let vp = self.base().get_viewport().unwrap().get_visible_rect().size;
                let win = godot::classes::DisplayServer::singleton().window_get_size();
                let k = Vector2::new(win.x as f32 / vp.x, win.y as f32 / vp.y);
                if let Some(s) = w.nearest_node(NodeKind::Tree, start, 400.0, false).and_then(|t| self.screen_of(w.nodes[t].pos, 2.0)) {
                    Input::singleton().warp_mouse(s * k);
                }
            }
            58 => godot_print!("сценарий: мышь {:?}, курсор {:?}", self.mouse(), cursor::current()),
            70 | 112 | 160 => {
                let cam = self.cam.as_ref().unwrap();
                godot_print!("сценарий: кадр {} камера {:?} поворот {:?}", self.frame, cam.get_position(), cam.get_rotation_degrees());
            }
            75 | 110 => {
                let mut ev = InputEventKey::new_gd();
                ev.set_physical_keycode(Key::W);
                ev.set_keycode(Key::W);
                ev.set_pressed(self.frame == 75);
                Input::singleton().parse_input_event(&ev);
            }
            120..=150 => {
                let mut ev = godot::classes::InputEventMouseMotion::new_gd();
                ev.set_position(Vector2::new(800.0, 450.0));
                ev.set_relative(Vector2::new(12.0, 4.0));
                ev.set_button_mask(godot::global::MouseButtonMask::MIDDLE);
                Input::singleton().parse_input_event(&ev);
            }
            60 => {
                let w = self.world.as_ref().unwrap();
                let orders: Vec<String> = self.selection.iter().filter_map(|&k| w.unit(k)).map(|u| format!("{:?}", u.order)).collect();
                godot_print!("сценарий: приказы {:?}", orders);
            }
            _ => {}
        }
    }

    /// Проверка стен: диагональная стена у базы, в середине ворота; свой гномик идёт за стену через ворота,
    /// вражеский воин — в ту же точку (должен обходить).
    fn wall_script(&mut self) {
        let f = self.frame;
        if f == 30 {
            let w = self.world.as_mut().unwrap();
            let st = w.grid.cell_of(w.players[0].start);
            let (a, b) = ((st.0 - 20, st.1 - 14), (st.0 + 20, st.1 - 14));
            match w.order_wall(0, a, b) {
                Ok(ids) => {
                    for &id in &ids {
                        let bd = w.buildings[id].as_mut().unwrap();
                        bd.built = 1.0;
                        bd.hp = bd.def.hp as f32;
                    }
                    let mid = ids[ids.len() / 2];
                    w.players[0].res.add(&rules::Cost::new(0, 500, 300, 0));
                    let gate = w.make_gate(mid);
                    if let Err(e) = gate {
                        godot_print!("стены: ворота не поставлены: {e}");
                    }
                    let gc = gate.map(|g| w.buildings[g].as_ref().unwrap().cell).unwrap_or(st);
                    godot_print!("стены: участков {}, ворота {:?}", ids.len(), gc);
                    godot_print!("стены: клетка ворот проходима — своим {}, игроку 1 ({}) {}; соседний участок стены — своим {}",
                        w.grid.passable_for(gc, false, 0), if w.enemies(0, 1) { "враг" } else { "союзник" }, w.grid.passable_for(gc, false, 1),
                        w.grid.passable_for((gc.0 + 1, gc.1), false, 0));
                    let (s, t) = ((gc.0, gc.1 + 3), (gc.0, gc.1 - 3));
                    for who in [0, 1] {
                        let p = w.grid.path(s, (t.0, t.1, 1), 0, false, who, 60000);
                        godot_print!("стены: путь игрока {who} через стену: {:?} точек", p.map(|p| p.len()));
                    }
                    let len = |p: &Option<Vec<Vector2>>, from: Vector2| p.as_ref().map(|p| {
                        let mut d = 0.0; let mut a = from; for q in p { d += a.distance_to(*q); a = *q; } d
                    });
                    for who in [0, 1] {
                        let p = w.grid.path(s, (t.0, t.1, 1), 0, false, who, 60000);
                        godot_print!("стены: длина пути игрока {who}: {:?} м", len(&p, w.grid.center(s)));
                    }
                    let target = w.grid.center((st.0 + 16, st.1 - 14));
                    let worker = (0..w.units.len()).find(|&k| w.unit(k).is_some_and(|u| u.owner == 0 && u.is_worker())).unwrap();
                    w.command(worker, Order::Move(target));
                    let soldier = &rules::units(w.players[1].faction)[1];
                    let e = w.spawn_unit(1, soldier, w.grid.center((st.0 + 4, st.1 - 2)));
                    w.command(e, Order::Move(target));
                    self.cam.as_mut().unwrap().bind_mut().focus_on(w.grid.center((st.0 + 10, st.1 - 8)));
                }
                Err(e) => godot_print!("стены: ошибка {e}"),
            }
        }
        if f > 30 && f % 60 == 0 {
            let w = self.world.as_ref().unwrap();
            let st = w.grid.cell_of(w.players[0].start);
            let line: Vec<String> = w
                .units
                .iter()
                .flatten()
                .filter(|u| u.alive() && matches!(u.order, Order::Move(_)) || u.alive() && u.owner == 1)
                .map(|u| {
                    let c = w.grid.cell_of(u.pos);
                    format!("{}:{} клетка ({}, {}) {}", u.owner, u.def.title, c.0 - st.0, c.1 - st.1, u.anim)
                })
                .collect();
            godot_print!("стены: кадр {f} {:?}", line);
        }
    }

    /// Проверка порта: место у берега, стройка тремя крестьянами, рыбацкая лодка ловит рыбу и сдаёт в порт.
    fn port_script(&mut self) {
        let f = self.frame;
        let w = self.world.as_mut().unwrap();
        let faction = w.players[0].faction;
        let Some(def) = rules::building(faction, BKind::Port) else { return };
        if f == 30 {
            w.players[0].res.add(&rules::Cost::new(500, 1000, 500, 300));
            let st = w.grid.cell_of(w.players[0].start);
            let mut best: Option<(i32, (i32, i32))> = None;
            for j in st.1 - 70..st.1 + 70 {
                for i in st.0 - 70..st.0 + 70 {
                    if w.can_place(def, (i, j)) {
                        let d = (i - st.0).pow(2) + (j - st.1).pow(2);
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, (i, j)));
                        }
                    }
                }
            }
            godot_print!("порт: место {:?}", best.map(|b| ((b.1 .0 - st.0), (b.1 .1 - st.1))));
            let Some((_, at)) = best else { return };
            match w.order_building(0, BKind::Port, at) {
                Ok(b) => {
                    let workers: Vec<usize> = (0..w.units.len()).filter(|&k| w.unit(k).is_some_and(|u| u.owner == 0 && u.is_worker())).collect();
                    for &k in workers.iter().take(3) {
                        w.command(k, Order::Build(b));
                    }
                    let c = w.buildings[b].as_ref().unwrap().center(w.cell());
                    self.cam.as_mut().unwrap().bind_mut().focus_on(c);
                }
                Err(e) => godot_print!("порт: не заказан: {e}"),
            }
        }
        let port = (0..w.buildings.len()).find(|&k| w.building(k).is_some_and(|b| b.owner == 0 && b.def.kind == BKind::Port));
        let boat = (0..w.units.len()).find(|&k| w.unit(k).is_some_and(|u| u.owner == 0 && u.def.kind == rules::Kind::FishingBoat));
        if let Some(p) = port {
            let done = w.buildings[p].as_ref().unwrap().done();
            let queued = !w.buildings[p].as_ref().unwrap().queue.is_empty();
            if done && boat.is_none() && !queued {
                let def = rules::units(faction).iter().find(|u| u.kind == rules::Kind::FishingBoat).unwrap();
                godot_print!("порт: готов, обучаю лодку: {:?}", w.order_train(p, def));
            }
        }
        if let Some(b) = boat {
            if w.unit(b).unwrap().order == Order::Idle {
                let pos = w.unit(b).unwrap().pos;
                if let Some(n) = w.nearest_node(NodeKind::Fish, pos, 2000.0, true) {
                    godot_print!("порт: лодка идёт к рыбе на {:.0} м", w.nodes[n].pos.distance_to(pos));
                    w.command(b, Order::Gather(n));
                }
            }
        }
        if f > 30 && f % 60 == 0 {
            let pb = port.and_then(|p| w.building(p)).map(|b| format!("{:.0}%", b.built * 100.0));
            let builders: Vec<String> = (0..w.units.len())
                .filter_map(|k| w.unit(k))
                .filter(|u| u.owner == 0 && matches!(u.order, Order::Build(_)))
                .map(|u| u.anim.to_string())
                .collect();
            let bt = boat.and_then(|b| w.unit(b)).map(|u| format!("{:?} груз {:?} {}", u.order, u.carry, u.anim));
            godot_print!("порт: кадр {f} стройка {:?} строители {:?} лодка {:?} еда {}", pb, builders, bt, w.players[0].res.food);
        }
    }

    /// Проверка: стена вплотную вокруг центра города, ворота на юге; двое с грузом снаружи с севера несут
    /// дерево в центр (должны обойти к воротам), двое изнутри идут рубить лес за стеной.
    fn enclosure_script(&mut self) {
        let f = self.frame;
        let w = self.world.as_mut().unwrap();
        let Some(tc) = (0..w.buildings.len()).find(|&k| w.building(k).is_some_and(|b| b.owner == 0 && b.def.kind == BKind::TownCenter)) else { return };
        let (i0, j0, s) = w.buildings[tc].as_ref().unwrap().rect();
        let (x0, y0, x1, y1) = (i0 - 2, j0 - 2, i0 + s + 1, j0 + s + 1);
        let workers: Vec<usize> = (0..w.units.len()).filter(|&k| w.unit(k).is_some_and(|u| u.owner == 0 && u.is_worker())).collect();
        if f == 30 {
            w.players[0].res.add(&rules::Cost::new(0, 2000, 1000, 0));
            for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
                if let Ok(ids) = w.order_wall(0, a, b) {
                    for id in ids {
                        let bd = w.buildings[id].as_mut().unwrap();
                        bd.built = 1.0;
                        bd.hp = bd.def.hp as f32;
                    }
                }
            }
            let gate_cell = (i0 + s / 2, y1);
            let wall = (0..w.buildings.len()).find(|&k| w.building(k).is_some_and(|b| b.cell == gate_cell));
            godot_print!("ограда: участок под ворота {:?} -> {:?}", wall, wall.map(|k| w.make_gate(k)));
            for (n, &k) in workers.iter().enumerate() {
                let u = w.units[k].as_mut().unwrap();
                if n < 2 {
                    // снаружи с севера, с грузом дерева
                    u.pos = w.grid.center((i0 + n as i32 * 3, y0 - 4));
                    u.carry = Some((rules::Res::Wood, 10));
                    w.command(k, Order::Return { node: None, farm: None });
                } else {
                    // внутри ограды, к лесу за стеной
                    u.pos = w.grid.center((i0 - 1, j0 + n as i32));
                    let p = u.pos;
                    if let Some(t) = w.nearest_node(NodeKind::Tree, p, 400.0, false) {
                        w.command(k, Order::Gather(t));
                    }
                }
            }
            self.cam.as_mut().unwrap().bind_mut().focus_on(w.grid.center((i0 + s / 2, j0 + s / 2)));
        }
        if f > 30 {
            // насколько близко юниты к стене (без ворот): меньше ~0.4 м — задевают стену
            let cell = w.cell();
            for &k in workers.iter().take(4) {
                let Some(u) = w.unit(k) else { continue };
                for b in w.buildings.iter().flatten() {
                    if b.def.kind != BKind::Wall || !b.alive() {
                        continue;
                    }
                    let (i, j) = b.cell;
                    let (lo, hi) = (Vector2::new(i as f32 * cell, j as f32 * cell), Vector2::new((i + 1) as f32 * cell, (j + 1) as f32 * cell));
                    let q = Vector2::new(u.pos.x.clamp(lo.x, hi.x), u.pos.y.clamp(lo.y, hi.y));
                    self.test_min = self.test_min.min(q.distance_to(u.pos));
                }
            }
        }
        if f > 30 && f % 90 == 0 {
            godot_print!("ограда: ближе всего к стене было {:.2} м", self.test_min);
            let line: Vec<String> = workers
                .iter()
                .take(4)
                .filter_map(|&k| w.unit(k))
                .map(|u| {
                    let c = w.grid.cell_of(u.pos);
                    let inside = c.0 > x0 && c.0 < x1 && c.1 > y0 && c.1 < y1;
                    let path: Vec<(i32, i32)> = u.path.iter().map(|p| { let q = w.grid.cell_of(*p); (q.0 - i0, q.1 - j0) }).collect();
                    format!("({},{}) [{:.1},{:.1}] {} {:?} груз {:?} путь {:?} {}", c.0 - i0, c.1 - j0, u.pos.x, u.pos.y, if inside { "внутри" } else { "снаружи" }, u.order, u.carry.map(|c| c.1), path, u.anim)
                })
                .collect();
            godot_print!("ограда: кадр {f} дерево {} | {}", w.players[0].res.wood, line.join(" | "));
        }
    }

    /// Проверка боя: враг бьёт добытчика у ресурса, потом отряд бьёт центр города; в лог — здоровье и анимации.
    /// Проверка транспорта (AOT_SCRIPT=16): корабль у берега берёт 10 из 12 пехотинцев, плывёт к другому месту
    /// у воды и высаживает их на сушу.
    fn transport_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let fac = w.players[0].faction;
            let Some(ship_def) = rules::units(fac).iter().find(|d| d.kind == rules::Kind::Transport) else {
                godot_print!("перевоз: у фракции {} нет транспорта", fac.title());
                return;
            };
            let worker = rules::units(fac).iter().find(|d| d.kind == rules::Kind::Infantry).unwrap_or(rules::worker(fac));
            // берег: вода с сушей в 4 клетках
            let n = w.grid.n;
            let mut spot = None;
            'find: for j in 0..n {
                for i in 0..n {
                    let c = (i, j);
                    if w.grid.is_water(c) && w.grid.passable(c, true) {
                        let land = (-2..=2).flat_map(|dj| (-2..=2).map(move |di| (i + di, j + dj))).find(|&q| w.grid.is_land(q) && w.grid.passable(q, false));
                        if let Some(l) = land {
                            spot = Some((c, l));
                            break 'find;
                        }
                    }
                }
            }
            let Some((wc, lc)) = spot else {
                godot_print!("перевоз: берега не нашлось");
                return;
            };
            let water = w.grid.center(wc);
            let ship = w.spawn_unit(0, ship_def, water);
            let land = w.grid.center(lc);
            let mut men = vec![];
            for k in 0..12 {
                let a = k as f32 * 0.5;
                let id = w.spawn_unit(0, worker, land + Vector2::new(a.cos(), a.sin()) * 2.0);
                men.push(id);
            }
            for &id in men.iter().take(10) {
                w.command(id, Order::Board(ship));
            }
            // два остаются на берегу: их и попросим подойти позже
            self.test_ids = std::iter::once(ship).chain(men.iter().copied()).collect();
            godot_print!("перевоз: корабль «{}» у воды, 12 пехотинцев, 10 садятся", ship_def.title);
        }
        if f == 200 {
            let ship = self.test_ids[0];
            let cargo = w.units[ship].as_ref().map(|u| u.cargo.len()).unwrap_or(0);
            let aboard = self.test_ids[1..].iter().filter(|&&k| w.units[k].as_ref().is_some_and(|u| u.aboard.is_some())).count();
            godot_print!("перевоз t={:.0}: в трюме {cargo}, на борту по метке {aboard}", w.time);
            for &k in self.test_ids[1..4].iter() {
                if let Some(u) = w.units[k].as_ref() {
                    godot_print!("  юнит {k}: приказ {:?}, пути {}, до корабля {:.1} м, anim {}", u.order, u.path.len(), u.pos.distance_to(w.units[ship].as_ref().unwrap().pos), u.anim);
                }
            }
            // плывём от берега на 12 м в открытую воду
            let sp = w.units[ship].as_ref().unwrap().pos;
            let mut dest = None;
            for k in 0..24 {
                let a = k as f32 * 0.26;
                let p = sp + Vector2::new(a.cos(), a.sin()) * 12.0;
                if w.grid.passable(w.grid.cell_of(p), true) {
                    dest = Some(p);
                    break;
                }
            }
            if let Some(d) = dest {
                w.command(ship, Order::Move(d));
            }
        }
        if f == 900 {
            let ship = self.test_ids[0];
            let cargo = w.units[ship].as_ref().map(|u| u.cargo.len()).unwrap_or(0);
            let mut on_land = 0;
            let mut aboard = 0;
            for &k in &self.test_ids[1..] {
                if let Some(u) = w.units[k].as_ref() {
                    if u.aboard.is_some() {
                        aboard += 1;
                    } else if w.grid.is_land(w.grid.cell_of(u.pos)) {
                        on_land += 1;
                    }
                }
            }
            let sp = w.units[ship].as_ref().map(|u| u.pos).unwrap_or_default();
            godot_print!("перевоз t={:.0}: корабль в трюме {cargo}, на суше {on_land}, ещё на борту {aboard}, корабль у {:.0},{:.0}", w.time, sp.x, sp.y);
        }
    }

    /// Проверка скорости строительства (AOT_SCRIPT=15): один добытчик строит дом; печатает, сколько секунд это заняло.
    fn build_speed_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            let fac = w.players[0].faction;
            // AOT_BUILDER=ulfsark (или другой id юнита) — кто строит; по умолчанию добытчик
            let worker = std::env::var("AOT_BUILDER").ok().and_then(|id| rules::unit_by_id(fac, &id)).unwrap_or(rules::worker(fac));
            let Some(house) = rules::building(fac, BKind::House) else { return };
            let id = w.spawn_unit(0, worker, start + Vector2::new(10.0, 0.0));
            let cell = w.grid.cell_of(start + Vector2::new(-14.0, 0.0));
            if let Some(b) = w.order_building(0, BKind::House, cell).ok() {
                w.command(id, Order::Build(b));
                self.test_ids = vec![id, b];
                godot_print!("стройка: {} строит «{}», скорость {}", worker.title, house.title, rules::build_speed(worker));
            }
        }
        if let Some(&b) = self.test_ids.get(1) {
            if let Some(bd) = w.building(b) {
                if bd.done() && self.test_ids.len() == 2 {
                    godot_print!("стройка: дом готов за {:.1} с", w.time - 0.5);
                    self.test_ids.push(0);
                }
            }
        }
    }

    /// Проверка скорости (AOT_SCRIPT=14): гном, ульфсарк и ярл идут по ровному месту 60 м; печатается скорость и путь.
    fn speed_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            self.test_ids.clear();
            let list: Vec<&'static rules::UnitDef> =
                rules::units(w.players[0].faction).iter().filter(|d| matches!(d.id, "gnome" | "ulfsark" | "jarl")).collect();
            for (k, def) in list.into_iter().enumerate() {
                let from = start + Vector2::new(0.0, 12.0 + k as f32 * 6.0);
                let id = w.spawn_unit(0, def, from);
                let at = w.units[id].as_ref().unwrap().pos;
                w.command(id, Order::Move(at + Vector2::new(60.0, 0.0)));
                self.test_ids.push(id);
                godot_print!(
                    "скорость: {} — показатель {}, {:.2} м/с (по таблице было бы {:.2}), старт x={:.1}",
                    def.title, def.speed, def.speed_mps(w.map_m), def.speed_mps(w.map_m) / rules::SPEED_SCALE, at.x
                );
            }
        }
        if f == 100 {
            for &id in &self.test_ids {
                if let Some(u) = w.units.get(id).and_then(|u| u.as_ref()) {
                    godot_print!("скорость: {} к t={:.0} с дошёл до x={:.1} (на деле {:.2} м/с)", u.def.title, w.time, u.pos.x, u.vel.length());
                }
            }
        }
    }

    /// Проверка стойки добытчиков (AOT_SCRIPT=13): по три гнома на кусте, олене, дереве и горе; печатает, насколько
    /// далеко от центра ресурса они стоят, пока добывают.
    fn gather_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            let def = rules::units(w.players[0].faction).iter().find(|d| d.kind == rules::Kind::Worker).unwrap();
            self.test_ids.clear();
            for kind in [NodeKind::Bush, NodeKind::Animal, NodeKind::Tree, NodeKind::Mountain { deposit: false }] {
                let Some(n) = w.nearest_node(kind, start, 260.0, false) else { continue };
                let pos = w.nodes[n].pos;
                for k in 0..3 {
                    let a = k as f32 * 2.1;
                    let id = w.spawn_unit(0, def, pos + Vector2::new(a.cos(), a.sin()) * 9.0);
                    w.command(id, Order::Gather(n));
                    self.test_ids.push(id);
                    self.test_ids.push(n);
                }
            }
        }
        if f >= 100 && f % 100 == 0 {
            let mut out = vec![];
            for pair in self.test_ids.chunks(2) {
                let (id, n) = (pair[0], pair[1]);
                let Some(u) = w.units.get(id).and_then(|u| u.as_ref()) else { continue };
                // добытчик мог перейти на другой ресурс (место занято) — меряем до того, что он добывает сейчас
                let cur = match u.order {
                    Order::Gather(m) | Order::Return { node: Some(m), .. } => m,
                    _ => n,
                };
                let node = &w.nodes[cur];
                out.push(format!("{} {:.2} м ({})", match node.kind { NodeKind::Bush => "куст", NodeKind::Animal => "зверь", NodeKind::Tree => "дерево", _ => "гора" }, u.pos.distance_to(node.pos), u.anim));
                let _ = n;
            }
            godot_print!("добыча t={:.0}: {}", w.time, out.join(" | "));
        }
    }

    /// Проверка охоты (AOT_SCRIPT=17): шесть добытчиков на ближайшее стадо. Каждые 100 кадров — сколько из
    /// работающих сдвинулись больше чем на 0,3 м с прошлого замера («хоровод») и как далеко они от зверя.
    fn hunt_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            let def = rules::worker(w.players[0].faction);
            self.test_ids.clear();
            if let Some(n) = w.nearest_node(NodeKind::Animal, start, 400.0, false) {
                let pos = w.nodes[n].pos;
                for k in 0..6 {
                    let a = k as f32 * 1.05;
                    let id = w.spawn_unit(0, def, pos + Vector2::new(a.cos(), a.sin()) * 10.0);
                    w.command(id, Order::Gather(n));
                    self.test_ids.push(id);
                }
            }
            self.hunt_last = vec![Vector2::ZERO; self.test_ids.len()];
        }
        if f >= 100 && f % 20 == 0 {
            let (mut working, mut moved, mut far) = (0, 0, 0.0f32);
            for (k, &id) in self.test_ids.iter().enumerate() {
                let Some(u) = w.units.get(id).and_then(|u| u.as_ref()) else { continue };
                // «сдвинулся за работой»: и сейчас, и на прошлом замере работал, а стоит в другом месте
                let was_working = self.hunt_last[k].x.is_finite() && self.hunt_last[k] != Vector2::ZERO;
                if u.anim.starts_with("gather") {
                    working += 1;
                    if was_working && u.pos.distance_to(self.hunt_last[k]) > 0.3 {
                        moved += 1;
                    }
                    if let Order::Gather(n) = u.order {
                        far = far.max(u.pos.distance_to(w.nodes[n].pos));
                    }
                }
                self.hunt_last[k] = if u.anim.starts_with("gather") { u.pos } else { Vector2::ZERO };
            }
            godot_print!("охота t={:.0}: работают {working}, из них сдвинулись за замер {moved}, дальше всех от зверя {far:.2} м", w.time);
        }
    }

    /// Проверка стройки (AOT_SCRIPT=18): дом у края леса, четыре строителя с разных сторон. Каждые 100 кадров —
    /// как далеко от стены здания стоит каждый, пока строит (должно быть не больше 1,6 м).
    fn build_reach_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            let fac = w.players[0].faction;
            w.players[0].res = rules::Cost::new(5000, 5000, 5000, 5000);
            let def = rules::worker(fac);
            self.test_ids.clear();
            // место под дом — у ближайшего дерева
            let tree = w.nearest_node(NodeKind::Tree, start, 300.0, false).map(|n| w.nodes[n].pos).unwrap_or(start);
            let mut placed = None;
            'find: for r in 2..12 {
                for k in 0..16 {
                    let a = k as f32 * std::f32::consts::TAU / 16.0;
                    let p = tree + Vector2::new(a.cos(), a.sin()) * r as f32 * w.cell();
                    let c = w.grid.cell_of(p);
                    if let Ok(b) = w.order_building(0, rules::BKind::House, c) {
                        placed = Some(b);
                        break 'find;
                    }
                }
            }
            let Some(b) = placed else {
                godot_print!("стройка: места под дом не нашлось");
                return;
            };
            let c = w.buildings[b].as_ref().unwrap().center(w.cell());
            for k in 0..4 {
                let a = k as f32 * 1.57 + 0.3;
                let id = w.spawn_unit(0, def, c + Vector2::new(a.cos(), a.sin()) * 14.0);
                w.command(id, Order::Build(b));
                self.test_ids.push(id);
            }
            self.test_ids.push(b);
        }
        if f >= 100 && f % 100 == 0 && self.test_ids.len() == 5 {
            let b = self.test_ids[4];
            let Some(bd) = w.buildings.get(b).and_then(|b| b.as_ref()) else { return };
            let (i, j, s) = bd.rect();
            let cell = w.cell();
            let gap = |p: Vector2| {
                let (x0, x1, z0, z1) = (i as f32 * cell, (i + s) as f32 * cell, j as f32 * cell, (j + s) as f32 * cell);
                let dx = (x0 - p.x).max(0.0).max(p.x - x1);
                let dz = (z0 - p.y).max(0.0).max(p.y - z1);
                (dx * dx + dz * dz).sqrt()
            };
            let list: Vec<String> = self.test_ids[..4]
                .iter()
                .filter_map(|&id| w.units.get(id).and_then(|u| u.as_ref()))
                .map(|u| format!("{:.2} м ({})", gap(u.pos), u.anim))
                .collect();
            godot_print!("стройка t={:.0}: готово {:.0}% | {}", w.time, bd.built * 100.0, list.join(" | "));
        }
    }

    /// Проверка очереди приказов (AOT_SCRIPT=19, скандинавы): у горы ставится каменнохранильня; добытчик A строит
    /// её без очереди (потом должен сам пойти к горе), добытчик B строит её, а с Shift ему дан приказ «потом рубить
    /// дерево»; добытчик C стоит, ему с Shift даны «идти» и потом «строить» (сразу идёт, потом строит).
    fn queue_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            w.players[0].res = rules::Cost::new(5000, 5000, 5000, 5000);
            let def = rules::worker(w.players[0].faction);
            self.test_ids.clear();
            let Some(m) = w.nearest_node(NodeKind::Mountain { deposit: false }, start, 400.0, false) else { return };
            let Some(tree) = w.nearest_node(NodeKind::Tree, start, 400.0, false) else { return };
            let mpos = w.nodes[m].pos;
            let mut store = None;
            'find: for r in 4..14 {
                for k in 0..16 {
                    let a = k as f32 * std::f32::consts::TAU / 16.0;
                    let c = w.grid.cell_of(mpos + Vector2::new(a.cos(), a.sin()) * r as f32 * w.cell());
                    if let Ok(b) = w.order_building(0, rules::BKind::StoreStone, c) {
                        store = Some(b);
                        break 'find;
                    }
                }
            }
            let Some(b) = store else {
                godot_print!("очередь: места под склад нет");
                return;
            };
            let at = w.buildings[b].as_ref().unwrap().center(w.cell());
            let a = w.spawn_unit(0, def, at + Vector2::new(8.0, 0.0));
            let bb = w.spawn_unit(0, def, at + Vector2::new(-8.0, 0.0));
            let c = w.spawn_unit(0, def, at + Vector2::new(0.0, 12.0));
            w.command(a, Order::Build(b));
            w.command(bb, Order::Build(b));
            w.queue_order(bb, Order::Gather(tree));
            w.queue_order(c, Order::Move(at + Vector2::new(0.0, 25.0)));
            w.queue_order(c, Order::Build(b));
            self.test_ids = vec![a, bb, c, b];
        }
        if f >= 50 && f % 50 == 0 && self.test_ids.len() == 4 {
            let b = self.test_ids[3];
            let built = w.buildings.get(b).and_then(|x| x.as_ref()).map_or(0.0, |x| x.built);
            let what = |o: Order| match o {
                Order::Gather(n) | Order::Return { node: Some(n), .. } => match w.nodes[n].kind {
                    NodeKind::Mountain { .. } => "добывает: гора".to_string(),
                    NodeKind::Tree => "добывает: дерево".to_string(),
                    k => format!("добывает: {k:?}"),
                },
                Order::Build(_) => "строит".into(),
                Order::Move(_) => "идёт".into(),
                Order::Idle => "без дела".into(),
                o => format!("{o:?}"),
            };
            let list: Vec<String> = self.test_ids[..3]
                .iter()
                .zip(["A", "B", "C"])
                .filter_map(|(&id, name)| w.units.get(id).and_then(|u| u.as_ref()).map(|u| format!("{name}: {} (в очереди {})", what(u.order), u.queue.len())))
                .collect();
            godot_print!("очередь t={:.0}: склад {:.0}% | {}", w.time, built * 100.0, list.join(" | "));
        }
    }

    /// Сдача груза толпой (AOT_SCRIPT=25): шесть добытчиков с деревом в одной точке в 16 м от центра города
    /// одновременно несут груз в центр города; на картах с водой — порт у берега и четыре рыбацкие лодки с рыбой.
    /// Печатает, за сколько секунд сдал каждый (или «не сдал» за 60 с).
    fn dropoff_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            self.test_ids.clear();
            self.headon_done.clear();
            let start = w.players[0].start;
            let fac = w.players[0].faction;
            let worker = rules::worker(fac);
            let tc = (0..w.buildings.len()).find(|&b| w.building(b).is_some_and(|b| b.owner == 0 && b.def.kind == BKind::TownCenter));
            let tc_pos = tc.map(|b| w.buildings[b].as_ref().unwrap().center(w.cell())).unwrap_or(start);
            let from = (0..64)
                .map(|k| {
                    let a = k as f32 * 0.7;
                    tc_pos + Vector2::new(a.cos(), a.sin()) * 16.0
                })
                .find(|p| w.grid.passable(w.grid.cell_of(*p), false))
                .unwrap_or(tc_pos + Vector2::new(16.0, 0.0));
            for k in 0..6 {
                let id = w.spawn_unit(0, worker, from + Vector2::new((k % 3) as f32 * 0.5, (k / 3) as f32 * 0.5));
                w.units[id].as_mut().unwrap().carry = Some((rules::Res::Wood, 10));
                w.command(id, Order::Return { node: None, farm: None });
                self.test_ids.push(id);
            }
            self.headon_land = self.test_ids.len();
            // порт у ближайшего к старту берега и лодки с рыбой в 18 м от него
            if let (Some(port), Some(boat)) =
                (rules::building(fac, BKind::Port), rules::units(fac).iter().find(|d| d.kind == rules::Kind::FishingBoat))
            {
                let c0 = w.grid.cell_of(start);
                let spot = (6..90).find_map(|r| {
                    (0..(r * 8)).find_map(|k| {
                        let a = k as f32 / (r * 8) as f32 * std::f32::consts::TAU;
                        let c = (c0.0 + (a.cos() * r as f32) as i32, c0.1 + (a.sin() * r as f32) as i32);
                        w.can_place(port, c).then_some(c)
                    })
                });
                if let Some(c) = spot {
                    if let Some(b) = w.place_building(0, port, c, true) {
                        let pc = w.buildings[b].as_ref().unwrap().center(w.cell());
                        let water = (0..64)
                            .map(|k| {
                                let a = k as f32 * 0.5;
                                pc + Vector2::new(a.cos(), a.sin()) * 18.0
                            })
                            .find(|p| w.grid.passable(w.grid.cell_of(*p), true));
                        if let Some(wp) = water {
                            for k in 0..4 {
                                let id = w.spawn_unit(0, boat, wp + Vector2::new(k as f32 * 1.5, 0.0));
                                w.units[id].as_mut().unwrap().carry = Some((rules::Res::Food, 10));
                                w.command(id, Order::Return { node: None, farm: None });
                                self.test_ids.push(id);
                            }
                        }
                    }
                }
            }
            self.headon_done = vec![None; self.test_ids.len()];
            godot_print!("сдача: добытчиков {}, лодок {}", self.headon_land, self.test_ids.len() - self.headon_land);
        }
        if f > 5 && !self.test_ids.is_empty() {
            for (i, &k) in self.test_ids.iter().enumerate() {
                if self.headon_done[i].is_none() && w.units[k].as_ref().is_some_and(|u| u.carry.is_none()) {
                    self.headon_done[i] = Some(w.time);
                }
            }
            if std::env::var("AOT_DROP_DEBUG").is_ok() && (f - 5) % 20 == 0 {
                let port = (0..w.buildings.len()).find(|&b| w.building(b).is_some_and(|b| b.owner == 0 && b.def.kind == BKind::Port));
                let pc = port.map(|b| w.buildings[b].as_ref().unwrap().center(w.cell())).unwrap_or_default();
                let boats: Vec<String> = self.test_ids[self.headon_land..]
                    .iter()
                    .filter_map(|&k| w.units[k].as_ref())
                    .map(|u| format!("{:?} {} {:.1}м путь{} ({:.0},{:.0})", u.carry.map(|c| c.1), u.anim, u.pos.distance_to(pc), u.path.len(), u.pos.x, u.pos.y))
                    .collect();
                godot_print!("лодки t={:.0}: {}", w.time, boats.join(" | "));
            }
            if f == 605 {
                let fmt = |r: &[Option<f32>]| r.iter().map(|t| t.map_or("не сдал".to_string(), |t| format!("{t:.0} с"))).collect::<Vec<_>>().join(", ");
                let (a, b) = self.headon_done.split_at(self.headon_land);
                godot_print!("сдача: добытчики: {}", fmt(a));
                godot_print!("сдача: лодки: {}", fmt(b));
            }
        }
    }

    /// Лоб в лоб (AOT_SCRIPT=24): четыре пары добытчиков на открытом месте и четыре пары рыбацких лодок на воде
    /// идут навстречу по одной линии (сдвиг 0–0,8 м). Печатает, за сколько секунд каждый дошёл до своей точки
    /// (меньше метра), или «не дошёл» за 90 с — так выглядят упор лбами и хоровод.
    fn headon_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            self.test_ids.clear();
            self.headon_goal.clear();
            self.headon_done.clear();
            let start = w.players[0].start;
            let fac = w.players[0].faction;
            let worker = rules::worker(fac);
            let boat = rules::units(fac).iter().find(|d| d.kind == rules::Kind::FishingBoat);
            // ровная полоса суши 30 м и полоса воды 40 м
            let line_ok = |w: &World, from: Vector2, dir: Vector2, len: f32, ship: bool| {
                (0..=(len as i32)).all(|t| {
                    let p = from + dir * t as f32;
                    (-2..=2).all(|o| w.grid.passable(w.grid.cell_of(p + Vector2::new(-dir.y, dir.x) * o as f32), ship))
                })
            };
            let mut place = |w: &mut World, def: &'static rules::UnitDef, ship: bool, len: f32, ids: &mut Vec<usize>, goals: &mut Vec<Vector2>| {
                for k in 0..600 {
                    let a = k as f32 * 0.37;
                    let from = start + Vector2::new(a.cos(), a.sin()) * (12.0 + (k / 6) as f32 * 3.0);
                    let dir = Vector2::new((a * 1.7).cos(), (a * 1.7).sin());
                    if !line_ok(w, from, dir, len, ship) {
                        continue;
                    }
                    let side = Vector2::new(-dir.y, dir.x);
                    for (i, off) in [0.0f32, 0.1, 0.3, 0.8].iter().enumerate() {
                        let lane = side * (i as f32 * (if ship { 9.0 } else { 4.0 }) - 6.0);
                        let p1 = from + lane;
                        let p2 = from + dir * len + lane + side * *off;
                        if !(w.grid.passable(w.grid.cell_of(p1), ship) && w.grid.passable(w.grid.cell_of(p2), ship)) {
                            continue;
                        }
                        let a1 = w.spawn_unit(0, def, p1);
                        let a2 = w.spawn_unit(0, def, p2);
                        w.command(a1, Order::Move(p2));
                        w.command(a2, Order::Move(p1));
                        ids.push(a1);
                        ids.push(a2);
                        goals.push(p2);
                        goals.push(p1);
                    }
                    return true;
                }
                false
            };
            let (mut ids, mut goals) = (vec![], vec![]);
            let land = place(w, worker, false, 30.0, &mut ids, &mut goals);
            let n_land = ids.len();
            let water = boat.is_some_and(|b| place(w, b, true, 40.0, &mut ids, &mut goals));
            godot_print!("лоб в лоб: на суше {} ({land}), на воде {} ({water})", n_land, ids.len() - n_land);
            self.headon_land = n_land;
            self.headon_done = vec![None; ids.len()];
            self.test_ids = ids;
            self.headon_goal = goals;
        }
        if f > 5 && !self.test_ids.is_empty() {
            for (i, &k) in self.test_ids.iter().enumerate() {
                if self.headon_done[i].is_none() && w.units[k].as_ref().is_some_and(|u| u.pos.distance_to(self.headon_goal[i]) < 1.0) {
                    self.headon_done[i] = Some(w.time);
                }
            }
            if f == 905 {
                let fmt = |r: &[Option<f32>]| r.iter().map(|t| t.map_or("не дошёл".to_string(), |t| format!("{t:.0} с"))).collect::<Vec<_>>().join(", ");
                let (a, b) = self.headon_done.split_at(self.headon_land);
                godot_print!("лоб в лоб: добытчики: {}", fmt(a));
                godot_print!("лоб в лоб: лодки: {}", fmt(b));
            }
        }
    }

    /// Проверка встречного движения (AOT_SCRIPT=23): восемь добытчиков между ближайшими деревьями и центром города —
    /// половина идёт рубить, половина несёт дерево на склад, дальше они ходят туда-обратно по одной тропе.
    /// Каждые 5 с: сколько юнитов «застряли» (идут, но за 5 с сдвинулись меньше чем на 2 м, рядом с другим юнитом —
    /// так выглядит хоровод и упор лбами), сколько дерева принесли.
    fn traffic_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            let def = rules::worker(w.players[0].faction);
            self.test_ids.clear();
            let mut trees: Vec<(f32, usize)> = (0..w.nodes.len())
                .filter(|&k| w.nodes[k].kind == NodeKind::Tree && w.nodes[k].alive())
                .map(|k| (w.nodes[k].pos.distance_to(start), k))
                .filter(|(d, _)| *d > 20.0)
                .collect();
            trees.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (i, &(_, n)) in trees.iter().take(4).enumerate() {
                w.nodes[n].amount = 10_000;
                let tp = w.nodes[n].pos;
                let a = w.spawn_unit(0, def, start + (tp - start).normalized() * 7.0 + Vector2::new(0.0, i as f32 * 0.4));
                w.command(a, Order::Gather(n));
                let b = w.spawn_unit(0, def, tp + (start - tp).normalized() * 2.5);
                w.units[b].as_mut().unwrap().carry = Some((rules::Res::Wood, 10));
                w.command(b, Order::Return { node: Some(n), farm: None });
                self.test_ids.push(a);
                self.test_ids.push(b);
            }
            self.traffic_last = self.test_ids.iter().map(|&k| w.units[k].as_ref().unwrap().pos).collect();
            godot_print!("встречное: {} добытчиков, дерево {}", self.test_ids.len(), w.players[0].res.wood);
        }
        // пары, которые идут вплотную друг к другу (до 1,5 м) 3 с и дольше: упёрлись лбами или кружатся
        if f > 5 && (f - 5) % 10 == 0 && !self.test_ids.is_empty() {
            let ids = self.test_ids.clone();
            if self.traffic_sec.len() != ids.len() {
                self.traffic_sec = ids.iter().map(|&k| w.units[k].as_ref().map_or(Vector2::ZERO, |u| u.pos)).collect();
            }
            for (x, &a) in ids.iter().enumerate() {
                for (y, &b) in ids.iter().enumerate().skip(x + 1) {
                    let (Some(ua), Some(ub)) = (w.units[a].as_ref(), w.units[b].as_ref()) else { continue };
                    let key = x * 64 + y;
                    // вплотную, оба идут, а за секунду почти не продвинулись (упор лбами, кружение)
                    let slow = |u: &crate::game::world::Unit, k: usize| u.pos.distance_to(self.traffic_sec[k]) < 0.6;
                    let close = ua.anim == "walk" && ub.anim == "walk" && ua.pos.distance_to(ub.pos) < 1.5 && slow(ua, x) && slow(ub, y);
                    let c = self.pair_close.entry(key).or_insert(0);
                    *c = if close { *c + 1 } else { 0 };
                    if *c == 3 {
                        self.jams += 1;
                    }
                }
            }
            for (x, &k) in ids.iter().enumerate() {
                if let Some(u) = w.units[k].as_ref() {
                    self.traffic_sec[x] = u.pos;
                }
            }
        }
        if f > 5 && (f - 5) % 50 == 0 && !self.test_ids.is_empty() {
            let mut stuck = 0;
            for (i, &k) in self.test_ids.iter().enumerate() {
                let Some(u) = w.units.get(k).and_then(|u| u.as_ref()) else { continue };
                let crowded = self.test_ids.iter().any(|&o| o != k && w.units[o].as_ref().is_some_and(|v| v.pos.distance_to(u.pos) < 3.0));
                if u.anim == "walk" && u.pos.distance_to(self.traffic_last[i]) < 2.0 && crowded {
                    stuck += 1;
                }
                self.traffic_last[i] = u.pos;
            }
            godot_print!("встречное t={:.0}: застряли {stuck}, заторов пар (вплотную 3+ с) {}, дерево {}", w.time, self.jams, w.players[0].res.wood);
        }
    }

    /// Проверка вырубки (AOT_SCRIPT=22): у шести ближайших к базе деревьев запас 1 — их срубают за один удар;
    /// камера смотрит на это место (AOT_CAM_DIST — расстояние). Снимок (AOT_SCREENSHOT) — уже после вырубки.
    fn fell_script(&mut self) {
        if self.frame != 5 {
            return;
        }
        let Some(w) = self.world.as_mut() else { return };
        let start = w.players[0].start;
        let def = rules::worker(w.players[0].faction);
        let Some(first) = w.nearest_node(NodeKind::Tree, start, 400.0, false) else { return };
        let at = w.nodes[first].pos;
        let mut trees: Vec<(f32, usize)> = (0..w.nodes.len())
            .filter(|&k| w.nodes[k].kind == NodeKind::Tree && w.nodes[k].alive())
            .map(|k| (w.nodes[k].pos.distance_to(at), k))
            .collect();
        trees.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (i, &(_, n)) in trees.iter().take(6).enumerate() {
            w.nodes[n].amount = 1;
            let id = w.spawn_unit(0, def, w.nodes[n].pos + Vector2::new(3.0, 1.0 + i as f32 * 0.3));
            w.command(id, Order::Gather(n));
        }
        let dist = std::env::var("AOT_CAM_DIST").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(22.0);
        let mut cam = self.cam.clone().unwrap();
        cam.bind_mut().set_view(at, 0.4, 45.0, dist);
        godot_print!("вырубка: 6 деревьев у ({:.0}, {:.0})", at.x, at.y);
    }

    /// Постановочный бой для снимка (AOT_SCRIPT=21, вместе с AOT_NOAI и AOT_CINEMA): на открытом месте два строя —
    /// армия игрока 0 и армия игрока 1 (пехота впереди, стрелки сзади, всадники на флангах) сходятся атакой с ходу;
    /// камера низко и под углом над серединой. AOT_BATTLE_YAW — поворот камеры (градусы), AOT_BATTLE_DIST — расстояние.
    fn battle_shot_script(&mut self) {
        if self.frame != 5 {
            return;
        }
        let Some(w) = self.world.as_mut() else { return };
        let start = w.players[0].start;
        // открытое ровное место 36×24 м: без деревьев, гор, воды и зданий
        let open = |w: &World, p: Vector2| {
            let c = w.grid.cell_of(p);
            (-10..=10).all(|di| (-7..=7).all(|dj| w.grid.passable((c.0 + di, c.1 + dj), false)))
        };
        let Some(mid) = (0..400)
            .map(|k| {
                let a = k as f32 * 0.61;
                start + Vector2::new(a.cos(), a.sin()) * (30.0 + (k / 10) as f32 * 4.0)
            })
            .find(|&p| open(w, p))
        else {
            godot_print!("бой: открытого места нет");
            return;
        };
        let army = |f: crate::profile::Faction| -> (Vec<&'static rules::UnitDef>, Vec<&'static rules::UnitDef>, Vec<&'static rules::UnitDef>) {
            let us = rules::units(f);
            let pick = |k: rules::Kind| us.iter().filter(|d| d.kind == k).collect::<Vec<_>>();
            (pick(rules::Kind::Infantry), pick(rules::Kind::Ranged), pick(rules::Kind::Cavalry))
        };
        for (p, side) in [(0usize, -1.0f32), (1usize, 1.0f32)] {
            let (inf, rng, cav) = army(w.players[p].faction);
            let front = mid + Vector2::new(side * 11.0, 0.0);
            let target = mid + Vector2::new(-side * 14.0, 0.0);
            let mut put = |w: &mut World, def: &'static rules::UnitDef, at: Vector2| {
                let id = w.spawn_unit(p, def, at);
                w.units[id].as_mut().unwrap().facing = if side < 0.0 { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 };
                w.command(id, Order::AttackMove(target + (at - front) * 0.3));
            };
            // пехота — две шеренги по 6, стрелки — шеренга сзади, всадники — на флангах
            for k in 0..12 {
                let def = inf[k % inf.len().max(1)];
                let (row, col) = (k / 6, k % 6);
                put(w, def, front + Vector2::new(side * row as f32 * 1.8, (col as f32 - 2.5) * 1.9));
            }
            for k in 0..5 {
                if rng.is_empty() {
                    break;
                }
                put(w, rng[k % rng.len()], front + Vector2::new(side * 5.5, (k as f32 - 2.0) * 2.2));
            }
            for k in 0..2 {
                if cav.is_empty() {
                    break;
                }
                put(w, cav[k % cav.len()], front + Vector2::new(side * 2.0, if k == 0 { -8.5 } else { 8.5 }));
            }
        }
        let yaw = std::env::var("AOT_BATTLE_YAW").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(25.0);
        let dist = std::env::var("AOT_BATTLE_DIST").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(30.0);
        let mut cam = self.cam.clone().unwrap();
        cam.bind_mut().set_view(mid, yaw.to_radians(), 36.0, dist);
        godot_print!("бой: {} против {} у ({:.0}, {:.0})", w.players[0].faction.title(), w.players[1].faction.title(), mid.x, mid.y);
    }

    /// Ролик (AOT_SCRIPT=12, вместе с AOT_CINEMA и `--write-movie`): гномы у леса, горы, ягодных кустов и на охоте,
    /// у каждой группы — свой склад рядом; камера плавно перелетает между группами («кран» на переходах,
    /// медленный облёт на плане). Ровно 60 секунд, потом выход.
    fn cinema_script(&mut self, dt: f32) {
        if self.frame == 3 {
            self.cine = self.world.as_mut().map(cinema_setup);
        }
        let Some(cine) = self.cine.as_mut() else { return };
        // время ролика — по кадрам записи (--fixed-fps 30): ровно 30 кадров на секунду видео
        let _ = dt;
        cine.t += 1.0 / 30.0;
        let t = cine.t;
        let Some(w) = self.world.as_ref() else { return };
        let (focus, yaw, pitch, dist) = cine.view(w, t);
        if let Some(mut cam) = self.cam.clone() {
            cam.bind_mut().set_view(focus, yaw, pitch, dist);
        }
        if t >= CINEMA_SECONDS {
            self.base().get_tree().quit();
        }
    }

    /// Проверка перемирия (AOT_SCRIPT=11): два воина друг против друга с приказом атаки. В перемирии удара нет,
    /// после — есть.
    fn truce_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        if f == 5 {
            let start = w.players[0].start;
            let foe = &rules::units(w.players[1].faction)[1];
            let e = w.spawn_unit(1, foe, start + Vector2::new(14.0, 6.0));
            let ours = &rules::units(w.players[0].faction)[1];
            let a = w.spawn_unit(0, ours, start + Vector2::new(11.0, 6.0));
            w.units[e].as_mut().unwrap().hp = 900.0;
            w.units[a].as_mut().unwrap().hp = 900.0;
            // перемирие на 30 секунд матча (в проверке — короткое)
            w.truce_end = w.time + 30.0;
            // без приказов: после перемирия бой должен начаться сам (воины стоят рядом и видят врага)
            self.test_ids = vec![a, e];
            godot_print!("перемирие: спущены два воина, перемирие до t={:.0}", w.truce_end);
        }
        // чужой воин стоит на месте (его двигает ИИ): проверка — только про перемирие
        if f > 5 && f <= 700 {
            if let Some(&e) = self.test_ids.get(1) {
                if let Some(u) = w.units.get_mut(e).and_then(|u| u.as_mut()) {
                    u.order = Order::Idle;
                    u.path.clear();
                    u.pos = Vector2::new(135.0 + 3.0, 130.0);
                }
            }
        }
        if f % 60 == 0 && f > 0 {
            let hp = |k: usize| w.units.get(k).and_then(|u| u.as_ref()).map_or(-1.0, |u| u.hp);
            let (a, e) = (self.test_ids[0], self.test_ids[1]);
            let ord = |k: usize| w.units.get(k).and_then(|u| u.as_ref()).map(|u| format!("{:?} scan {:.1} pos {:?}", u.order, u.scan, u.pos)).unwrap_or_default();
            godot_print!("перемирие: t={:.1} перемирие {} · наш {:.0} · чужой {:.0} | {} | {}", w.time, w.truce_on(), hp(a), hp(e), ord(a), ord(e));
        }
    }

    /// Проверка лавы (AOT_SCRIPT=10, карта с лавой): где можно ставить порт, корабль в лаве сгорает,
    /// крестьянин, посланный в лаву, упирается в каменный барьер и не застревает.
    fn lava_script(&mut self) {
        let f = self.frame;
        let Some(w) = self.world.as_mut() else { return };
        let n = w.grid.n;
        let half = n / 2;
        if f == 5 {
            let (mut lava, mut rim) = (0, 0);
            for j in 0..n {
                for i in 0..n {
                    lava += w.grid.is_lava((i, j)) as i32;
                    rim += w.grid.is_rim((i, j)) as i32;
                }
            }
            let mut ports = (0, 0);
            if let Some(port) = rules::building(w.players[0].faction, BKind::Port) {
                for j in 0..n {
                    for i in 0..n {
                        if w.can_place(port, (i, j)) {
                            if i < half { ports.0 += 1 } else { ports.1 += 1 }
                        }
                    }
                }
            }
            godot_print!("лава: клеток лавы {lava}, барьера {rim}; мест под порт: в левой половине {}, в правой {}", ports.0, ports.1);
            // корабль — в лаву у левого края, у берега; крестьянин — к лаве от своего старта
            // клетка лавы в паре клеток от каменного барьера (виден берег), ближе к середине левого края
            let near_rim = |c: (i32, i32)| (-3..=3).any(|dj| (-3..=3).any(|di| w.grid.is_rim((c.0 + di, c.1 + dj))));
            let lava_cell = (0..n).flat_map(|j| (0..half).map(move |i| (i, j)))
                .filter(|&c| w.grid.is_lava(c) && w.grid.passable(c, true) && near_rim(c))
                .min_by_key(|c| (c.1 - n / 2).abs() + c.0);
            let ship_def = rules::units(w.players[0].faction).iter().find(|d| d.kind.is_ship() && d.attack.1 > 0);
            if let (Some(c), Some(def)) = (lava_cell, ship_def) {
                let at = w.grid.center(c);
                let id = w.spawn_unit(0, def, at);
                self.test_ids = vec![id];
                if let Some(mut cam) = self.cam.clone() {
                    cam.bind_mut().focus_on(at + Vector2::new(9.0, 0.0));
                    cam.bind_mut().set_distance(36.0);
                }
                godot_print!("лава: корабль «{}» спущен в лаву, клетка {:?}, здоровье {:.0}", def.title, c, w.units[id].as_ref().unwrap().hp);
            }
            let worker = rules::units(w.players[0].faction).iter().find(|d| d.kind == rules::Kind::Worker);
            if let Some(def) = worker {
                let start = w.players[0].start;
                let id = w.spawn_unit(0, def, start + Vector2::new(6.0, 6.0));
                // точка в лаве левее старта
                let target = Vector2::new(6.0, start.y);
                w.command(id, Order::Move(target));
                self.test_ids.push(id);
                godot_print!("лава: крестьянин идёт от {:?} в лаву {:?}", start, target);
            }
        }
        if f % 10 == 0 && f <= 60 {
            if let Some(&ship) = self.test_ids.first() {
                match w.units.get(ship).and_then(|u| u.as_ref()) {
                    Some(u) => godot_print!("лава: t={:.1} корабль здоровье {:.0}, жив {}", w.time, u.hp.max(0.0), u.alive()),
                    None => godot_print!("лава: t={:.1} корабль сгорел и убран", w.time),
                }
            }
        }
        if f == 400 {
            if let Some(&wk) = self.test_ids.get(1) {
                if let Some(u) = w.units.get(wk).and_then(|u| u.as_ref()) {
                    let c = w.grid.cell_of(u.pos);
                    godot_print!(
                        "лава: крестьянин через {:.0} с стоит в {:?}, клетка суши {}, барьер {}, лава {}, приказ {:?}",
                        w.time, u.pos, w.grid.is_land(c), w.grid.is_rim(c), w.grid.is_lava(c), u.order
                    );
                }
            }
        }
    }

    /// Проверка снарядов (AOT_SCRIPT=7): стрелки двух сторон друг против друга и вражеская башня рядом.
    fn shots_script(&mut self) {
        let f = self.frame;
        let w = self.world.as_mut().unwrap();
        let Some(tc) = (0..w.buildings.len()).find(|&k| w.building(k).is_some_and(|b| b.owner == 0 && b.def.kind == BKind::TownCenter)) else { return };
        let c = w.buildings[tc].as_ref().unwrap().center(w.cell());
        let mid = c + Vector2::new(0.0, 26.0);
        if f == 5 {
            for p in 0..2 {
                let fac = w.players[p].faction;
                let ranged: Vec<&'static UnitDef> = rules::units(fac)
                    .iter()
                    .filter(|u| u.missile().is_some() && !u.kind.is_ship())
                    .collect();
                let side = if p == 0 { -1.0 } else { 1.0 };
                for (k, def) in ranged.iter().cycle().take(6).enumerate() {
                    let at = mid + Vector2::new(-10.0 + k as f32 * 4.0, side * 9.0);
                    let id = w.spawn_unit(p, def, at);
                    w.command(id, Order::AttackMove(mid - Vector2::new(0.0, side * 9.0)));
                }
            }
            if let Some(def) = rules::building(w.players[1].faction, BKind::Tower) {
                // первое свободное место правее стрелков
                for k in 0..40 {
                    let cell = w.grid.cell_of(mid + Vector2::new(12.0 + (k % 8) as f32 * 2.0, 2.0 + (k / 8) as f32 * 3.0));
                    if w.place_building(1, def, cell, true).is_some() {
                        break;
                    }
                }
            }
            let mut cam = self.cam.clone().unwrap();
            cam.bind_mut().focus_on(mid);
            cam.bind_mut().set_distance(42.0);
        }
        if f > 5 && f % 20 == 0 {
            let w = self.world.as_ref().unwrap();
            let flying: Vec<String> = w.shots.iter().filter(|s| s.t >= 0.0).map(|s| format!("{:?}{}", s.missile, if s.target.is_some() { "" } else { "(мимо)" })).collect();
            let alive = |p: usize| w.units.iter().flatten().filter(|u| u.alive() && u.owner == p && u.military()).count();
            godot_print!("снаряды: кадр {f} в полёте {:?} войско {} : {}", flying, alive(0), alive(1));
        }
    }

    fn combat_script(&mut self) {
        let f = self.frame;
        let w = self.world.as_mut().unwrap();
        let worker = (0..w.units.len()).find(|&k| w.unit(k).is_some_and(|u| u.owner == 0 && u.is_worker()));
        let tc = (0..w.buildings.len()).find(|&k| w.building(k).is_some_and(|b| b.owner == 0 && b.def.kind == BKind::TownCenter));
        let (Some(worker), Some(tc)) = (worker, tc) else { return };
        let enemy_f = w.players[1].faction;
        let soldier = &rules::units(enemy_f)[1];
        match f {
            30 => {
                let p = w.unit(worker).unwrap().pos;
                if let Some(n) = w.nearest_node(NodeKind::Tree, p, 300.0, false) {
                    w.command(worker, Order::Gather(n));
                }
            }
            200 => {
                let p = w.unit(worker).unwrap().pos;
                let e = w.spawn_unit(1, soldier, p + Vector2::new(8.0, 6.0));
                w.command(e, Order::Attack(Target::Unit(worker)));
                godot_print!("бой: {} атакует добытчика", soldier.title);
            }
            500 => {
                let c = w.buildings[tc].as_ref().unwrap().center(w.cell());
                for k in 0..4 {
                    let e = w.spawn_unit(1, soldier, c + Vector2::new(18.0 + k as f32 * 2.0, -10.0));
                    w.command(e, Order::Attack(Target::Building(tc)));
                }
                godot_print!("бой: 4 × {} атакуют центр города", soldier.title);
            }
            _ => {}
        }
        if f > 560 && f < 760 && f % 10 == 0 {
            let w = self.world.as_ref().unwrap();
            let v = self.views.as_ref().unwrap();
            let states: Vec<String> = (0..w.units.len())
                .filter(|&k| w.unit(k).is_some_and(|u| u.owner == 1 && matches!(u.order, Order::Attack(Target::Building(_)))))
                .filter_map(|k| v.anim_state(k).map(|(a, t, p)| format!("{a}:{t:.2}{}", if p { "" } else { "(стоп)" })))
                .collect();
            godot_print!("анимации: кадр {f} {:?}", states);
            return;
        }
        let w = self.world.as_mut().unwrap();
        // погоня кадр за кадром: что делает нападающий на добытчика (w — бежит, a — замах, i — стоит),
        // бежит ли добытчик (F) и его здоровье — по этому видно, нет ли «бег-удар-бег»
        if (200..500).contains(&f) {
            let chaser = w.units.iter().flatten().find(|u| u.alive() && u.owner == 1 && u.order == Order::Attack(Target::Unit(worker)));
            let wk = w.unit(worker);
            if let (Some(c), Some(wk)) = (chaser, wk) {
                let letter = match c.anim {
                    "walk" => 'w',
                    "attack" => 'a',
                    _ => 'i',
                };
                let fleeing = matches!(wk.order, Order::Flee(_));
                godot_print!("погоня: {f} {letter} {} {:.0} {:.1}м | скорость беглеца {:.1} м/с, погоня {:.1} с, скорость моя {:.1}", if fleeing { 'F' } else { '-' }, wk.hp, c.pos.distance_to(wk.pos), wk.vel.length(), c.chase_t, c.vel.length());
            }
        }
        if f > 200 && f % 30 == 0 {
            let wk = w.unit(worker).map(|u| (u.hp, format!("{:?}", u.order), u.anim));
            let tch = w.building(tc).map(|b| b.hp);
            let attackers: Vec<String> = w
                .units
                .iter()
                .flatten()
                .filter(|u| u.alive() && u.owner == 1 && matches!(u.order, Order::Attack(_)))
                .map(|u| {
                    let tp = match u.order {
                        Order::Attack(t) => w.target_pos(t).map(|p| p.0),
                        _ => None,
                    };
                    format!("{}@{:.1}м", u.anim, tp.map_or(-1.0, |p| p.distance_to(u.pos)))
                })
                .collect();
            godot_print!("бой: кадр {f} добытчик {:?} ЦГ {:?} нападающие {:?}", wk, tch, attackers);
        }
    }

    /// Сводка для автопроверки (печатается при выходе из матча и раз в минуту игрового времени).
    pub fn report(&self) -> String {
        let Some(w) = self.world.as_ref() else { return String::new() };
        let mut out = format!("t={:.0}s", w.time);
        for (p, pl) in w.players.iter().enumerate() {
            let units = w.units.iter().flatten().filter(|u| u.alive() && u.owner == p).count();
            let army = w.units.iter().flatten().filter(|u| u.alive() && u.owner == p && u.military()).count();
            let blds: Vec<&str> = w.buildings.iter().flatten().filter(|b| b.alive() && b.owner == p).map(|b| b.def.id).collect();
            out += &format!(
                "\n  {} ({}, {}, {}){}: еда {} дерево {} камень {} металл {} | нас {}/{} | юнитов {} (войско {}) | убил {} потерял {} | добыто е{} д{} к{} м{} | здания {:?}",
                pl.name, pl.faction.title(), pl.difficulty.title(), pl.behavior.title(), if pl.alive { "" } else { " ВЫБЫЛ" }, pl.res.food, pl.res.wood, pl.res.stone, pl.res.metal,
                pl.pop_used, pl.pop_cap, units, army, pl.kills, pl.losses, pl.gathered.food, pl.gathered.wood, pl.gathered.stone, pl.gathered.metal, blds
            );
        }
        out
    }

    fn exit_to_menu(&mut self, won: bool, exit: bool) {
        self.signals().finished().emit(won, exit);
    }

    fn build_hud(&mut self) {
        let gd = self.to_gd();
        let mut layer = CanvasLayer::new_alloc();
        layer.set_layer(5);
        // ролик: без интерфейса
        if std::env::var("AOT_CINEMA").is_ok() {
            layer.set_visible(false);
        }
        self.base_mut().add_child(&layer);

        let mut top_panel = PanelContainer::new_alloc();
        top_panel.set_anchors_and_offsets_preset(LayoutPreset::TOP_WIDE);
        let mut top = Label::new_alloc();
        top.add_theme_font_size_override("font_size", 20);
        top_panel.add_child(&top);
        layer.add_child(&top_panel);

        let mut bottom = PanelContainer::new_alloc();
        bottom.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_WIDE);
        bottom.set_offset(Side::TOP, -170.0);
        let mut row = HBoxContainer::new_alloc();
        row.add_theme_constant_override("separation", 18);
        let mut info = Label::new_alloc();
        info.set_custom_minimum_size(Vector2::new(460.0, 150.0));
        info.add_theme_font_size_override("font_size", 18);
        let mut buttons = GridContainer::new_alloc();
        buttons.set_columns(6);
        buttons.set_h_size_flags(SizeFlags::EXPAND_FILL);
        row.add_child(&info);
        row.add_child(&buttons);
        // место под миникарту справа, чтобы кнопки не уходили под неё
        let mut spacer = Control::new_alloc();
        spacer.set_custom_minimum_size(Vector2::new(236.0, 0.0));
        spacer.set_mouse_filter(MouseFilter::IGNORE);
        row.add_child(&spacer);
        bottom.add_child(&row);
        layer.add_child(&bottom);

        // миникарта: правый нижний угол, выше нижней панели
        if let Some(m) = self.minimap.as_ref() {
            let mut frame = PanelContainer::new_alloc();
            frame.set_anchors_preset(LayoutPreset::BOTTOM_RIGHT);
            frame.set_offset(Side::LEFT, -250.0);
            frame.set_offset(Side::TOP, -250.0);
            frame.set_offset(Side::RIGHT, 0.0);
            frame.set_offset(Side::BOTTOM, 0.0);
            let rect = m.rect.clone();
            rect.signals().gui_input().connect_other(&gd, |me: &mut MatchNode, ev: Gd<InputEvent>| me.minimap_input(ev));
            frame.add_child(&rect);
            layer.add_child(&frame);
        }

        let mut message = Label::new_alloc();
        message.set_anchors_and_offsets_preset(LayoutPreset::CENTER_TOP);
        message.set_offset(Side::TOP, 56.0);
        message.set_horizontal_alignment(HorizontalAlignment::CENTER);
        message.add_theme_font_size_override("font_size", 22);
        message.add_theme_color_override("font_color", Color::from_rgb(1.0, 0.92, 0.6));
        message.set_h_grow_direction(godot::classes::control::GrowDirection::BOTH);
        layer.add_child(&message);

        let mut drag = ColorRect::new_alloc();
        drag.set_color(Color::from_rgba(0.4, 0.8, 1.0, 0.18));
        drag.set_mouse_filter(MouseFilter::IGNORE);
        drag.set_visible(false);
        layer.add_child(&drag);

        // пауза
        let (pause, mut pv) = overlay();
        pv.add_child(&big_label("Пауза", 44));
        let resume = big_button("Продолжить");
        resume.signals().pressed().connect_other(&gd, |m: &mut MatchNode| m.set_paused(false));
        pv.add_child(&resume);
        let opt = big_button("Режим оптимизации: выкл (K)");
        opt.signals().pressed().connect_other(&gd, |m: &mut MatchNode| m.set_optimize(!m.optimize, true));
        self.opt_button = Some(opt.clone());
        pv.add_child(&opt);
        for slot in 0..profile::SAVE_SLOTS {
            let b = big_button(&format!("Сохранить в слот {}", slot + 1));
            b.signals().pressed().connect_other(&gd, move |m: &mut MatchNode| m.save_to(slot));
            pv.add_child(&b);
        }
        let quit = big_button("Выйти в меню");
        quit.signals().pressed().connect_other(&gd, |m: &mut MatchNode| m.exit_to_menu(false, true));
        pv.add_child(&quit);
        layer.add_child(&pause);

        // конец матча
        let (end, mut ev) = overlay();
        let end_text = big_label("", 52);
        ev.add_child(&end_text);
        let to_menu = big_button("В главное меню");
        to_menu.signals().pressed().connect_other(&gd, |m: &mut MatchNode| {
            let won = m.world.as_ref().is_some_and(|w| w.players[0].alive);
            m.exit_to_menu(won, false)
        });
        ev.add_child(&to_menu);
        layer.add_child(&end);

        self.hud = Some(Hud { top, info, buttons, message, drag, pause, end, end_text });
        self.update_hud();
    }

    /// Высота рельефа под центром экрана (для шейдера тумана).
    fn center_ground_y(&self) -> Option<f32> {
        let cam = self.cam.as_ref()?;
        let w = self.world.as_ref()?;
        let size = self.base().get_viewport()?.get_visible_rect().size;
        let o = cam.project_ray_origin(size / 2.0);
        let d = cam.project_ray_normal(size / 2.0);
        if d.y > -0.05 {
            return None;
        }
        let p = o + d * (-o.y / d.y);
        Some(w.height(Vector2::new(p.x, p.z)).max(0.0))
    }

    /// Углы области, которую видит камера (x, z в метрах; пересечение лучей с уровнем моря).
    fn camera_area(&self) -> Option<[Vector2; 4]> {
        let cam = self.cam.as_ref()?;
        let size = self.base().get_viewport()?.get_visible_rect().size;
        let corner = |s: Vector2| {
            let o = cam.project_ray_origin(s);
            let d = cam.project_ray_normal(s);
            // луч уходит к горизонту — берём точку подальше
            let t = if d.y < -0.05 { -o.y / d.y } else { 600.0 };
            let p = o + d * t.min(600.0);
            Vector2::new(p.x, p.z)
        };
        Some([corner(Vector2::ZERO), corner(Vector2::new(size.x, 0.0)), corner(size), corner(Vector2::new(0.0, size.y))])
    }

    /// Миникарта: левая кнопка (и протягивание) — камера туда, правая — выделенные идут туда.
    fn minimap_input(&mut self, ev: Gd<InputEvent>) {
        if self.paused || self.finished || self.world.is_none() {
            return;
        }
        let cell = self.world.as_ref().unwrap().cell();
        let Some(m) = self.minimap.as_ref() else { return };
        let mut goto = None;
        let mut order = None;
        if let Ok(mb) = ev.clone().try_cast::<InputEventMouseButton>() {
            let g = m.to_world(mb.get_position(), cell);
            match (mb.get_button_index(), mb.is_pressed()) {
                (MouseButton::LEFT, true) => {
                    self.minimap_drag = true;
                    goto = Some(g);
                }
                (MouseButton::LEFT, false) => self.minimap_drag = false,
                (MouseButton::RIGHT, true) => order = Some(g),
                _ => {}
            }
        } else if let Ok(mm) = ev.try_cast::<InputEventMouseMotion>() {
            if self.minimap_drag && Input::singleton().is_mouse_button_pressed(MouseButton::LEFT) {
                goto = Some(m.to_world(mm.get_position(), cell));
            } else {
                self.minimap_drag = false;
            }
        }
        if let Some(g) = goto {
            if let Some(cam) = self.cam.as_mut() {
                cam.bind_mut().focus_on(g);
            }
        }
        if let Some(g) = order {
            let w = self.world.as_mut().unwrap();
            let n = self.selection.len();
            for (idx, &k) in self.selection.iter().enumerate() {
                let ring = (idx as f32).sqrt().ceil();
                let a = idx as f32 * 2.4;
                let off = if n > 1 { Vector2::new(a.cos(), a.sin()) * ring * 1.6 } else { Vector2::ZERO };
                w.command(k, Order::Move(g + off));
            }
        }
    }

    fn show_drag(&mut self, a: Vector2, b: Vector2) {
        if let Some(h) = self.hud.as_mut() {
            h.drag.set_position(Vector2::new(a.x.min(b.x), a.y.min(b.y)));
            h.drag.set_size(Vector2::new((a.x - b.x).abs(), (a.y - b.y).abs()));
            h.drag.set_visible(true);
        }
    }

    fn hide_drag(&mut self) {
        if let Some(h) = self.hud.as_mut() {
            h.drag.set_visible(false);
        }
    }

    fn update_hud(&mut self) {
        let Some(w) = self.world.as_ref() else { return };
        let p = &w.players[0];
        let metal = p.faction.metal();
        let top = format!(
            "  {}   |   Еда {}   Дерево {}   Камень {}   {} {}   |   Население {}/{}   |   Время {}:{:02}   |   FPS {}",
            p.name, p.res.food, p.res.wood, p.res.stone, metal, p.res.metal, p.pop_used, p.pop_cap,
            w.time as i32 / 60, w.time as i32 % 60, godot::classes::Engine::singleton().get_frames_per_second() as i32
        );
        // перемирие: сколько осталось до драки
        let top = if w.truce_end > 0.0 && w.time < w.truce_end + 5.0 {
            let left = (w.truce_end - w.time).max(0.0) as i32;
            if left > 0 {
                format!("{top}   |   Перемирие: ещё {}:{:02}", left / 60, left % 60)
            } else {
                format!("{top}   |   Перемирие окончено")
            }
        } else {
            top
        };
        // текст о выделенном и набор кнопок
        let mut info = String::new();
        let mut actions: Vec<(String, Action, bool)> = vec![];
        if let Some(b) = self.sel_building.and_then(|b| w.building(b).map(|bd| (b, bd))) {
            let (_, bd) = b;
            info = format!("{}\nПрочность {:.0}/{}", bd.def.title, bd.hp.max(0.0), bd.def.hp);
            if !bd.done() {
                info += &format!("\nСтроится: {:.0}%", bd.built * 100.0);
            } else if !bd.queue.is_empty() {
                info += &format!(
                    "\nОбучение: {} ({:.0}%), в очереди {}",
                    bd.queue[0].title,
                    bd.train / rules::TRAIN_TIME * 100.0,
                    bd.queue.len()
                );
            }
            if bd.done() {
                for u in rules::units(p.faction).iter().filter(|u| u.trained_in == bd.def.kind) {
                    let ok = p.can_pay(&u.cost) && p.pop_free() >= u.pop;
                    actions.push((format!("{}\n{}", u.title, cost_text(&u.cost, metal, u.pop)), Action::Train(u), ok));
                }
                if !bd.queue.is_empty() {
                    actions.push(("Отменить".into(), Action::Cancel, true));
                }
            }
            if bd.def.kind == BKind::Wall && !bd.post && bd.done() {
                if let Some(g) = rules::building(p.faction, BKind::Gate) {
                    actions.push((format!("Ворота\n{}", cost_text(&g.cost, metal, 0)), Action::Gate, p.can_pay(&g.cost)));
                }
            }
            if bd.def.kind == BKind::House {
                info += &format!("\nДомов: {}/{}", w.count_buildings(0, BKind::House), rules::MAX_HOUSES);
            }
        } else if !self.selection.is_empty() {
            let first = w.unit(self.selection[0]).unwrap();
            if self.selection.len() == 1 {
                let u = first;
                info = format!(
                    "{}\nЗдоровье {:.0}/{}\nАтака {}–{}  Броня {:.0}/{:.0}/{:.0}%",
                    u.def.title,
                    u.hp.max(0.0),
                    u.def.hp,
                    u.def.attack.0,
                    u.def.attack.1,
                    u.def.armor.0 * 100.0,
                    u.def.armor.1 * 100.0,
                    u.def.armor.2 * 100.0
                );
                if let Some((r, n)) = u.carry {
                    info += &format!("\nНесёт: {} {}", res_name(r, metal), n);
                }
            } else {
                info = format!("Выделено: {}", self.selection.len());
            }
            if self.selection.iter().any(|&k| w.unit(k).is_some_and(|u| u.is_builder())) {
                for b in rules::buildings(p.faction).iter().filter(|b| !matches!(b.kind, BKind::TownCenter | BKind::Gate)) {
                    let ok = p.can_pay(&b.cost) && p.pop_free() >= b.pop;
                    actions.push((format!("{}\n{}", b.title, cost_text(&b.cost, metal, b.pop)), Action::Build(b.kind), ok));
                }
            }
            actions.push(("Стоп".into(), Action::Stop, true));
        } else if let Some(n) = self.sel_node.filter(|&n| w.nodes[n].alive()) {
            let node = &w.nodes[n];
            let places = format!("Мест для добытчиков: {}/{}", w.node_users(n, usize::MAX), w.node_cap(n));
            info = match node.kind {
                NodeKind::Tree => format!("Дерево\nДревесины: {}\n{places}", node.amount),
                NodeKind::Bush => format!("Ягодный куст\nЕды: {}\n{places}", node.amount),
                NodeKind::Animal => format!("Животное\nЕды: {}\n{places}", node.amount),
                NodeKind::Fish => format!("Рыбное место\nЕды: {} (ловят рыбацкие лодки)\n{places}", node.amount),
                NodeKind::Mountain { deposit } => format!(
                    "Гора\nОсталось: {}\n{}\n{places}",
                    node.amount,
                    if deposit {
                        format!("Залежь: {} в 25% рейсов, камень в 75%", metal.to_lowercase())
                    } else {
                        format!("Залежи нет: только камень ({} здесь не добыть)", metal.to_lowercase())
                    }
                ),
            };
        } else {
            info = format!(
                "Выделите юнита или здание.\nПравая кнопка — приказ, Esc — пауза.\nЩелчок по горе — есть ли в ней {}.",
                if metal == "Обсидиан" { "обсидиан" } else { "железо" }
            );
        }
        let key: String = actions.iter().map(|a| format!("{}{}|", a.0, a.2)).collect();
        let gd = self.to_gd();
        let h = self.hud.as_mut().unwrap();
        h.top.set_text(&top);
        h.info.set_text(&info);
        if key != self.buttons_key {
            self.buttons_key = key;
            for mut c in h.buttons.get_children().iter_shared() {
                c.queue_free();
            }
            self.actions = actions.iter().map(|a| a.1).collect();
            for (k, (text, _, ok)) in actions.iter().enumerate() {
                let mut b = Button::new_alloc();
                b.set_text(text.as_str());
                b.set_custom_minimum_size(Vector2::new(150.0, 66.0));
                b.add_theme_font_size_override("font_size", 14);
                b.set_disabled(!ok);
                b.signals().pressed().connect_other(&gd, move |m: &mut MatchNode| m.on_action(k));
                h.buttons.add_child(&b);
            }
        }
    }
}

struct MapTitle;

impl MapTitle {
    fn of(id: &str) -> &'static str {
        profile::maps().iter().find(|m| m.id == id).map_or("Карта", |m| m.title)
    }
}

fn res_name(r: rules::Res, metal: &str) -> String {
    match r {
        rules::Res::Food => "еда".into(),
        rules::Res::Wood => "дерево".into(),
        rules::Res::Stone => "камень".into(),
        rules::Res::Metal => metal.to_lowercase(),
    }
}

fn cost_text(c: &Cost, metal: &str, pop: i32) -> String {
    let mut parts = vec![];
    if c.food > 0 {
        parts.push(format!("Е{}", c.food));
    }
    if c.wood > 0 {
        parts.push(format!("Д{}", c.wood));
    }
    if c.stone > 0 {
        parts.push(format!("К{}", c.stone));
    }
    if c.metal > 0 {
        parts.push(format!("{}{}", metal.chars().next().unwrap_or('М'), c.metal));
    }
    if pop > 0 {
        parts.push(format!("Н{pop}"));
    }
    parts.join(" ")
}

fn big_label(text: &str, size: i32) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.set_text(text);
    l.set_horizontal_alignment(HorizontalAlignment::CENTER);
    l.add_theme_font_size_override("font_size", size);
    l
}

fn big_button(text: &str) -> Gd<Button> {
    let mut b = Button::new_alloc();
    b.set_text(text);
    b.set_custom_minimum_size(Vector2::new(360.0, 54.0));
    b.add_theme_font_size_override("font_size", 24);
    b
}

/// Затемнение на весь экран с колонкой по центру (пауза, конец матча).
fn overlay() -> (Gd<Control>, Gd<VBoxContainer>) {
    let mut dim = ColorRect::new_alloc();
    dim.set_color(Color::from_rgba(0.0, 0.0, 0.0, 0.55));
    dim.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    let mut center = CenterContainer::new_alloc();
    center.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    let mut v = VBoxContainer::new_alloc();
    v.add_theme_constant_override("separation", 12);
    center.add_child(&v);
    dim.add_child(&center);
    dim.set_visible(false);
    let _ = PLAYER_COLORS;
    (dim.upcast(), v)
}

// ------------------------------------------------------------------------------------------ ролик
const CINEMA_SECONDS: f32 = 60.0;
/// Переход между планами, секунды.
const CINEMA_MOVE: f32 = 3.0;

/// План ролика: куда смотрит камера (точка или живой ресурс — олень убегает), откуда и сколько держится.
struct CineShot {
    focus: Vector2,
    node: Option<usize>,
    yaw: f32,
    pitch: f32,
    dist: f32,
    hold: f32,
    /// Облёт за время плана (рад) и наезд (м).
    drift: f32,
    push: f32,
}

struct Cinema {
    shots: Vec<CineShot>,
    t: f32,
}

impl Cinema {
    /// Камера плана k на секунде u его показа.
    fn at(&self, w: &World, k: usize, u: f32) -> (Vector2, f32, f32, f32) {
        let s = &self.shots[k];
        let p = (u / s.hold.max(0.01)).clamp(0.0, 1.0);
        let focus = s.node.and_then(|n| w.nodes.get(n)).map_or(s.focus, |n| n.pos * 0.6 + s.focus * 0.4);
        (focus, s.yaw + s.drift * p, s.pitch, s.dist - s.push * p)
    }

    /// Камера в момент t: план держится `hold`, потом плавный перелёт к следующему с подъёмом посередине.
    fn view(&self, w: &World, t: f32) -> (Vector2, f32, f32, f32) {
        let mut start = 0.0;
        for k in 0..self.shots.len() {
            let hold = self.shots[k].hold;
            if t < start + hold || k + 1 == self.shots.len() {
                return self.at(w, k, t - start);
            }
            start += hold;
            if t < start + CINEMA_MOVE {
                let s = (t - start) / CINEMA_MOVE;
                let e = s * s * (3.0 - 2.0 * s);
                let a = self.at(w, k, hold);
                let b = self.at(w, k + 1, 0.0);
                let mut dy = (b.1 - a.1) % std::f32::consts::TAU;
                if dy > std::f32::consts::PI {
                    dy -= std::f32::consts::TAU;
                } else if dy < -std::f32::consts::PI {
                    dy += std::f32::consts::TAU;
                }
                let crane = (s * std::f32::consts::PI).sin();
                return (
                    a.0.lerp(b.0, e),
                    a.1 + dy * e,
                    a.2 + (b.2 - a.2) * e + 10.0 * crane,
                    a.3 + (b.3 - a.3) * e + 14.0 * crane,
                );
            }
            start += CINEMA_MOVE;
        }
        self.at(w, 0, 0.0)
    }
}

/// Поворот камеры так, чтобы она стояла на стороне `from` и смотрела на `at`.
fn cine_yaw(at: Vector2, from: Vector2) -> f32 {
    let d = from - at;
    d.x.atan2(d.y)
}

/// Склад рядом с точкой (первое свободное место на кольце 6–14 м).
fn cine_store(w: &mut World, kind: BKind, near: Vector2) {
    let Some(def) = rules::building(w.players[0].faction, kind) else { return };
    for r in [7.0f32, 9.0, 11.0, 13.0] {
        for k in 0..16 {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            let c = w.grid.cell_of(near + Vector2::new(a.cos(), a.sin()) * r);
            if w.can_place(def, c) && w.place_building(0, def, c, true).is_some() {
                return;
            }
        }
    }
}

/// Расставить гномов по ресурсам у старта и составить планы камеры.
fn cinema_setup(w: &mut World) -> Cinema {
    let start = w.players[0].start;
    let gnome = rules::units(w.players[0].faction).iter().find(|d| d.kind == rules::Kind::Worker);
    let near = |w: &World, pred: &dyn Fn(NodeKind) -> bool, at: Vector2, count: usize, radius: f32| -> Vec<usize> {
        let mut v: Vec<(f32, usize)> = w
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.alive() && pred(n.kind) && n.pos.distance_to(at) <= radius)
            .map(|(k, n)| (n.pos.distance_to(at), k))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.into_iter().take(count).map(|(_, k)| k).collect()
    };
    // (ресурс, сколько гномов, склад, наклон, расстояние)
    let groups: [(&dyn Fn(NodeKind) -> bool, usize, BKind, f32, f32); 4] = [
        (&|k| k == NodeKind::Tree, 4, BKind::StoreWood, 30.0, 16.0),
        (&|k| matches!(k, NodeKind::Mountain { .. }), 3, BKind::StoreStone, 28.0, 18.0),
        (&|k| k == NodeKind::Bush, 3, BKind::StoreFood, 34.0, 14.0),
        (&|k| k == NodeKind::Animal, 3, BKind::StoreFood, 30.0, 16.0),
    ];
    let mut shots = vec![CineShot {
        focus: start + Vector2::new(0.0, 4.0),
        node: None,
        yaw: 0.35,
        pitch: 46.0,
        dist: 50.0,
        hold: 5.0,
        drift: 0.18,
        push: 10.0,
    }];
    for (gi, (pred, count, store, pitch, dist)) in groups.into_iter().enumerate() {
        let first = near(w, pred, start, 1, 260.0);
        let Some(&main) = first.first() else { continue };
        let centre = w.nodes[main].pos;
        // ресурсы группы: у леса и кустов — соседние, у горы и оленя — один на всех
        let targets = if count > 1 && gi != 1 && gi != 3 { near(w, pred, centre, count, 14.0) } else { vec![main; count] };
        // склад — сбоку от группы (не между камерой и гномами): гномы ходят поперёк кадра
        let to_base = (start - centre).normalized();
        cine_store(w, store, centre - Vector2::new(-to_base.y, to_base.x) * 9.0 + to_base * 2.0);
        if let Some(def) = gnome {
            for (k, &n) in targets.iter().enumerate() {
                let a = k as f32 * 1.7;
                let id = w.spawn_unit(0, def, w.nodes[n].pos + (start - centre).normalized() * 5.0 + Vector2::new(a.cos(), a.sin()) * 1.5);
                w.command(id, Order::Gather(n));
            }
        }
        let focus = targets.iter().map(|&n| w.nodes[n].pos).fold(Vector2::ZERO, |s, p| s + p) / targets.len().max(1) as f32;
        let focus = focus + (start - focus).normalized() * 3.0;
        // камера со стороны открытой поляны (к базе), чуть сбоку: лес и гора не заслоняют гномов
        let side = (start - focus).normalized();
        let from = focus + side * 10.0 + Vector2::new(-side.y, side.x) * 4.0;
        shots.push(CineShot {
            focus,
            node: if gi == 3 { Some(main) } else { None },
            yaw: cine_yaw(focus, from),
            pitch,
            dist,
            hold: 10.0,
            drift: if gi % 2 == 0 { 0.35 } else { -0.35 },
            push: 4.0,
        });
        godot_print!("ролик: группа {gi} у {:?}, ресурсов {}, гномов {}", focus, targets.len(), count);
    }
    // финал: подъём над базой
    shots.push(CineShot { focus: start, node: None, yaw: 0.6, pitch: 62.0, dist: 95.0, hold: 1.0, drift: 0.0, push: 0.0 });
    Cinema { shots, t: 0.0 }
}

// ------------------------------------------------------------------------------------------ замеры
/// Замеры по частям кадра (AOT_PERF=1): раз в 2 секунды печатает среднее время каждой части в мс и счётчики отрисовки.
struct Perf {
    on: bool,
    acc: [f64; 7],
    frames: u32,
    since: std::time::Instant,
}

impl Perf {
    fn new() -> Self {
        Self { on: std::env::var("AOT_PERF").is_ok(), acc: [0.0; 7], frames: 0, since: std::time::Instant::now() }
    }

    /// Прибавить время с прошлой отметки к части `k` и сдвинуть отметку.
    fn lap(&mut self, k: usize, since: &mut std::time::Instant) {
        if self.on {
            self.acc[k] += since.elapsed().as_secs_f64() * 1000.0;
            *since = std::time::Instant::now();
        }
    }

    fn frame_done(&mut self, extra_ms: f64) {
        if !self.on {
            return;
        }
        self.frames += 1;
        self.acc[6] += extra_ms;
        if self.since.elapsed().as_secs_f32() < 2.0 {
            return;
        }
        use godot::classes::performance::Monitor;
        let perf = godot::classes::Performance::singleton();
        let n = self.frames.max(1) as f64;
        let a: Vec<String> = self.acc.iter().map(|x| format!("{:.1}", x / n)).collect();
        godot_print!(
            "perf: FPS {:.0} | мс/кадр: симуляция {} ИИ {} события {} вид {} туман {} туман-рисунок {} прочее {} | отрисовка: объектов {:.0}, вызовов {:.0}, треугольников {:.0}",
            perf.get_monitor(Monitor::TIME_FPS), a[0], a[1], a[2], a[3], a[4], a[5], a[6],
            perf.get_monitor(Monitor::RENDER_TOTAL_OBJECTS_IN_FRAME),
            perf.get_monitor(Monitor::RENDER_TOTAL_DRAW_CALLS_IN_FRAME),
            perf.get_monitor(Monitor::RENDER_TOTAL_PRIMITIVES_IN_FRAME),
        );
        self.acc = [0.0; 7];
        self.frames = 0;
        self.since = std::time::Instant::now();
    }
}
