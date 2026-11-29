//! ИИ противников. Сложность (GDD §2) задаёт, насколько он умён:
//! - экономика: добыча по нуждам, склады у дальних ресурсов, фермы, порт и рыбацкие лодки, дома заранее;
//! - армия: контр-юниты против состава врага (бонусы GDD), смесь ближнего и дальнего боя, конюшня, осада;
//! - тактика: сбор на точке сбора, атака с ходу, когда сильнее врага, отступление при больших потерях,
//!   защита базы, подкрепления.
//! «Лёгкая» — без контр-юнитов, отступлений и осады, медленнее; «Сложная» — быстрее и бьёт самого слабого.

use std::collections::HashMap;

use godot::prelude::Vector2;

use super::grid::Cell;
use super::vision::{Spotted, Vision};
use super::world::{NodeKind, Order, Target, Unit, World};
use crate::profile::{Behavior, Difficulty};
use crate::rules::{self, BKind, Cost, Kind, Res, UnitDef, Versus};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Plan {
    /// Копит армию на точке сбора.
    Gather,
    /// Волна идёт на врага.
    Attack,
}

pub struct Ai {
    pub player: usize,
    think: f32,
    wave: u32,
    plan: Plan,
    wave_strength: f32,
    target_player: Option<usize>,
    target_building: Option<usize>,
    regroup_until: f32,
    wave_started: f32,
    /// Когда последний раз перебрасывали добытчиков с ресурса на ресурс (не чаще раза в 6 с).
    last_shift: f32,
    /// Туман войны: что ИИ видит сам. О врагах он знает только увиденное.
    vision: Option<Vision>,
    /// Чужие бойцы, которых видели: какими и где в последний раз.
    memory: HashMap<usize, SeenUnit>,
    /// Где базы врагов (по замеченным зданиям) и когда ИИ последний раз видел их базу.
    bases: HashMap<usize, Vector2>,
    looked: HashMap<usize, f32>,
    /// Разведчик и когда его последний раз назначали.
    scout: Option<usize>,
    last_scout: f32,
    /// Куда идёт волна (здание, база или место поиска) и сколько мест вокруг базы уже обыскали.
    target_pos: Option<Vector2>,
    search: u32,
    /// Когда волна получила текущую точку (застряла надолго — считаем, что дошла).
    goal_t: f32,
    /// Сколько точек стены уже пробовали (удачных и нет) и в какую сторону смотрит дуга (запоминается
    /// при первой стене, чтобы смена цели не разбрасывала стену по базе).
    wall_try: usize,
    wall_angle: Option<f32>,
    /// План стены: стороны восьмиугольника вокруг базы (начало, конец, ворота посередине) по порядку
    /// постройки (сначала к врагу), и все клетки плана — их ИИ не занимает другими зданиями.
    wall_plan: Option<Vec<(Cell, Cell, bool)>>,
    wall_cells: std::collections::HashSet<Cell>,
    /// В плане стены есть недостроенные клетки — экономика шлёт больше людей на камень и дерево.
    walls_missing: bool,
}

/// Замеченный чужой боец.
#[derive(Clone, Copy)]
struct SeenUnit {
    owner: usize,
    def: &'static UnitDef,
    pos: Vector2,
    hp: f32,
    t: f32,
}

impl SeenUnit {
    fn strength(&self) -> f32 {
        self.hp.max(0.0) * dps(self.def)
    }
}

/// Доли армии по замеченным бойцам.
fn composition_seen<'a>(units: impl Iterator<Item = &'a SeenUnit>) -> Comp {
    let mut c = Comp::default();
    let mut n = 0.0;
    for u in units {
        n += 1.0;
        match u.def.kind {
            Kind::Cavalry => c.cav += 1.0,
            Kind::Siege => c.siege += 1.0,
            _ if u.def.range > 0.0 => c.ranged += 1.0,
            _ => c.melee += 1.0,
        }
    }
    if n > 0.0 {
        c.cav /= n;
        c.melee /= n;
        c.ranged /= n;
        c.siege /= n;
    }
    c
}

struct Tune {
    period: f32,
    workers: usize,
    min_army: usize,
    /// Во сколько раз армия должна быть сильнее обороны врага, чтобы напасть.
    ratio: f32,
    first_attack: f32,
    counters: bool,
    retreat: bool,
    boats: usize,
    towers: usize,
    stable: bool,
    siege: bool,
    /// Сколько казарм строит (первая — всегда).
    max_barracks: usize,
    food_reserve: i32,
    queue: usize,
    // ---- поведение (`Behavior`)
    /// Сколько кусков стены строит дугой перед базой (0 — нет).
    walls: usize,
    /// Звать ли волну домой, когда базе угрожают.
    recall: bool,
    /// «Поздняя» атака: через `wave_gap` секунд после `first_attack` нападает при силе не меньше этой доли от вражеской.
    late_ratio: f32,
    wave_gap: f32,
    /// Расстояние точки сбора от базы, м.
    rally: f32,
    /// Выбирать самого слабого врага (иначе — ближайшего).
    weak_first: bool,
    /// Всё в армию: вторая казарма и осада не ждут первой волны.
    all_in: bool,
    /// Волна отступает, когда от неё осталась такая доля силы.
    retreat_at: f32,
    /// Раньше этой секунды матча не нападает вообще.
    hold_until: f32,
    /// Сколько дерева должно быть в запасе, чтобы строить башню или стену.
    build_wood: i32,
    /// Добавка к доле добытчиков на дереве (для стройки обороны).
    wood_bias: f32,
}

fn tune(d: Difficulty, b: Behavior) -> Tune {
    let mut t = match d {
        Difficulty::Easy => Tune {
            period: 2.5,
            workers: 10,
            min_army: 5,
            ratio: 0.0,
            first_attack: 600.0,
            counters: false,
            retreat: false,
            boats: 0,
            towers: 0,
            stable: false,
            siege: false,
            max_barracks: 1,
            food_reserve: 150,
            queue: 1,
            walls: 0,
            recall: true,
            late_ratio: 0.7,
            wave_gap: 240.0,
            rally: 24.0,
            weak_first: false,
            all_in: false,
            retreat_at: 0.35,
            hold_until: 0.0,
            build_wood: 150,
            wood_bias: 0.0,
        },
        Difficulty::Normal => Tune {
            period: 1.2,
            workers: 16,
            min_army: 7,
            ratio: 1.3,
            first_attack: 480.0,
            counters: true,
            retreat: true,
            boats: 2,
            towers: 1,
            stable: true,
            siege: false,
            max_barracks: 1,
            food_reserve: 120,
            queue: 1,
            walls: 0,
            recall: true,
            late_ratio: 0.7,
            wave_gap: 240.0,
            rally: 24.0,
            weak_first: false,
            all_in: false,
            retreat_at: 0.35,
            hold_until: 0.0,
            build_wood: 150,
            wood_bias: 0.0,
        },
        Difficulty::Hard => Tune {
            period: 0.6,
            workers: 20,
            min_army: 7,
            ratio: 1.15,
            first_attack: 420.0,
            counters: true,
            retreat: true,
            boats: 3,
            towers: 1,
            stable: true,
            siege: true,
            max_barracks: 2,
            food_reserve: 80,
            queue: 2,
            walls: 0,
            recall: true,
            late_ratio: 0.7,
            wave_gap: 240.0,
            rally: 24.0,
            weak_first: false,
            all_in: false,
            retreat_at: 0.35,
            hold_until: 0.0,
            build_wood: 150,
            wood_bias: 0.0,
        },
    };
    let easy = d == Difficulty::Easy;
    match b {
        Behavior::Classic => {}
        // защитник: много башен и стен, армия сидит у базы, нападает, только если враг заметно слабее или очень поздно
        Behavior::Defender => {
            t.towers += match d {
                Difficulty::Easy => 3,
                Difficulty::Normal => 5,
                Difficulty::Hard => 6,
            };
            t.walls = match d {
                Difficulty::Easy => 8,
                Difficulty::Normal => 16,
                Difficulty::Hard => 22,
            };
            t.workers += 4;
            t.min_army += 4;
            t.ratio = t.ratio.max(1.3) * 1.6;
            t.first_attack *= 2.0;
            t.wave_gap = 600.0;
            t.late_ratio = 1.3;
            t.rally = 12.0;
            t.hold_until = t.first_attack * 0.5;
            t.build_wood = 70;
            t.wood_bias = 0.25;
        }
        // нападающий: две башни и немного стены, остальное — казармы, конюшня, осада и армия; не отзывает волну домой
        Behavior::Attacker => {
            t.towers = if easy { 1 } else { 2 };
            t.walls = match d {
                Difficulty::Easy => 0,
                Difficulty::Normal => 4,
                Difficulty::Hard => 6,
            };
            t.first_attack *= 0.65;
            if t.ratio > 0.0 {
                t.ratio *= 0.85;
            }
            t.late_ratio = 0.5;
            t.wave_gap = 150.0;
            t.recall = false;
            t.weak_first = true;
            t.all_in = true;
            t.retreat_at = 0.2;
            t.build_wood = 100;
            t.wood_bias = 0.05;
            t.max_barracks += 1;
            t.queue += 1;
            if !easy {
                t.siege = true;
            }
        }
    }
    t
}

/// Цена башни в тех же единицах, что сила армии (здоровье × урон в секунду): здоровье воинов и зданий
/// выросло втрое, а с ним и «вес» башни.
const TOWER_WORTH: f32 = 2000.0 * rules::WARRIOR_HP_MULT as f32;

/// Сила бойца: здоровье × урон в секунду (с бонусом, точностью и дальностью).
fn dps(def: &UnitDef) -> f32 {
    let avg = (def.attack.0 + def.attack.1) as f32 / 2.0 + def.bonus.1 as f32 * 0.3;
    avg / rules::ATTACK_COOLDOWN * def.accuracy * (1.0 + def.range * 0.04)
}

fn strength(u: &Unit) -> f32 {
    u.hp.max(0.0) * dps(u.def)
}

/// Доли армии: конница, пехота ближнего боя, стрелки, осада.
#[derive(Default, Clone, Copy, Debug)]
struct Comp {
    cav: f32,
    melee: f32,
    ranged: f32,
    siege: f32,
}

fn composition<'a>(units: impl Iterator<Item = &'a Unit>) -> Comp {
    let mut c = Comp::default();
    let mut n = 0.0;
    for u in units {
        n += 1.0;
        match u.def.kind {
            Kind::Cavalry => c.cav += 1.0,
            Kind::Siege => c.siege += 1.0,
            _ if u.def.range > 0.0 => c.ranged += 1.0,
            _ => c.melee += 1.0,
        }
    }
    if n > 0.0 {
        c.cav /= n;
        c.melee /= n;
        c.ranged /= n;
        c.siege /= n;
    }
    c
}

/// Какая доля `comp` попадает под бонус «против кого».
fn share(comp: &Comp, vs: Versus) -> f32 {
    match vs {
        Versus::Cavalry => comp.cav,
        Versus::Ranged => comp.ranged,
        Versus::Infantry => comp.melee + comp.ranged,
        Versus::MeleeInfantry => comp.melee,
        _ => 0.0,
    }
}

/// К какой категории относится юнит (для «против кого у врага есть бонус»).
fn falls_under(def: &UnitDef, vs: Versus) -> bool {
    match vs {
        Versus::Cavalry => def.kind == Kind::Cavalry,
        Versus::Ranged => def.range > 0.0,
        Versus::Infantry => matches!(def.kind, Kind::Infantry | Kind::Ranged),
        Versus::MeleeInfantry => def.kind == Kind::Infantry,
        _ => false,
    }
}

impl Ai {
    pub fn new(player: usize) -> Self {
        Self {
            player,
            think: 1.0 + player as f32 * 0.3,
            wave: 0,
            plan: Plan::Gather,
            wave_strength: 0.0,
            target_player: None,
            target_building: None,
            regroup_until: 0.0,
            wave_started: 0.0,
            last_shift: 0.0,
            vision: None,
            memory: HashMap::new(),
            bases: HashMap::new(),
            looked: HashMap::new(),
            scout: None,
            last_scout: -100.0,
            target_pos: None,
            search: 0,
            goal_t: 0.0,
            wall_try: 0,
            wall_angle: None,
            wall_plan: None,
            wall_cells: Default::default(),
            walls_missing: false,
        }
    }

    pub fn update(&mut self, w: &mut World, dt: f32) {
        let p = self.player;
        if !w.players[p].alive || w.over {
            return;
        }
        let t = tune(w.players[p].difficulty, w.players[p].behavior);
        self.think -= dt;
        if self.think > 0.0 {
            return;
        }
        self.think = t.period;
        let Some(tc) = self.own(w, BKind::TownCenter).first().copied() else { return };
        let base = w.buildings[tc].as_ref().unwrap().center(w.cell());
        self.observe(w);
        self.pick_enemy(w, &t);
        w.players[p].ai_target = self.target_player;
        self.economy(w, tc, base, &t);
        self.construction(w, base, &t);
        self.production(w, tc, &t);
        self.tactics(w, base, &t);
        w.players[p].ai_target = self.target_player;
    }

    // ------------------------------------------------------------------ сведения
    fn mine(&self, w: &World) -> Vec<usize> {
        (0..w.units.len()).filter(|&k| w.unit(k).is_some_and(|u| u.owner == self.player)).collect()
    }

    fn army(&self, w: &World) -> Vec<usize> {
        (0..w.units.len())
            .filter(|&k| w.unit(k).is_some_and(|u| u.owner == self.player && u.military() && !u.ship()))
            .collect()
    }

    fn own(&self, w: &World, kind: BKind) -> Vec<usize> {
        (0..w.buildings.len())
            .filter(|&k| w.building(k).is_some_and(|b| b.owner == self.player && b.def.kind == kind))
            .collect()
    }

    // ------------------------------------------------------------------ разведка и память
    /// Что ИИ видит сейчас: обновить обзор, память о чужих бойцах и известные базы.
    fn observe(&mut self, w: &World) {
        let p = self.player;
        // для сравнения: AOT_AI_CHEAT=0,1 — эти игроки видят всю карту (как прежний ИИ)
        let cheat = std::env::var("AOT_AI_CHEAT").is_ok_and(|v| v.split(',').any(|s| s.trim().parse::<usize>().ok() == Some(p)));
        let all = cheat || !w.fog; // туман выключен в настройках матча — ИИ тоже видит всё
        let vision = self.vision.get_or_insert_with(|| Vision::new(w.grid.n, w.cell(), p, false, all));
        vision.update(w);
        let vision = self.vision.as_ref().unwrap();
        let now = w.time;
        for (id, u) in w.units.iter().enumerate() {
            let Some(u) = u.as_ref().filter(|u| u.alive() && w.enemies(u.owner, p) && u.military()) else { continue };
            if vision.sees(u.pos) {
                self.memory.insert(id, SeenUnit { owner: u.owner, def: u.def, pos: u.pos, hp: u.hp, t: now });
            }
        }
        // забыть тех, на чьём месте теперь видно пусто, давно не виденных и выбывших игроков
        self.memory.retain(|_, s| s.t == now || (now - s.t < 120.0 && !vision.sees(s.pos) && w.players[s.owner].alive));
        // базы врагов: центр города, а пока его не видели — любое замеченное здание
        for s in vision.spotted.values() {
            if s.kind == BKind::TownCenter || !self.bases.contains_key(&s.owner) {
                self.bases.insert(s.owner, s.pos);
            }
        }
        self.bases.retain(|&e, pos| {
            w.players[e].alive && (!vision.sees(*pos) || vision.spotted.values().any(|s| s.owner == e && s.pos.distance_to(*pos) < 50.0))
        });
        for (&e, pos) in &self.bases {
            if vision.sees(*pos) {
                self.looked.insert(e, now);
            }
        }
    }

    /// Сколько у врага войска на самом деле, ИИ не знает: если давно не видел его базу, считает, что
    /// войско у врага примерно как своё (а увиденное — не меньше увиденного).
    fn estimate(&self, w: &World, e: usize, seen: f32, own_total: f32) -> f32 {
        if self.vision.as_ref().is_some_and(|v| v.all) {
            return seen;
        }
        let fresh = self.looked.get(&e).is_some_and(|&t| w.time - t < 60.0);
        seen.max(own_total * if fresh { 0.35 } else { 0.75 })
    }

    fn sees(&self, p: Vector2) -> bool {
        self.vision.as_ref().is_none_or(|v| v.sees(p))
    }

    /// Замеченные здания игрока `of`.
    fn spotted_of(&self, of: usize) -> Vec<(usize, Spotted)> {
        self.vision.as_ref().map_or(vec![], |v| v.spotted.iter().filter(|(_, s)| s.owner == of).map(|(k, s)| (*k, *s)).collect())
    }

    fn seen_army(&self, of: usize) -> impl Iterator<Item = &SeenUnit> {
        self.memory.values().filter(move |s| s.owner == of)
    }

    /// Оборона игрока по увиденному: его замеченные бойцы и башни.
    fn defense(&self, of: usize) -> f32 {
        let army: f32 = self.seen_army(of).map(|s| s.strength()).sum();
        let towers = self.spotted_of(of).iter().filter(|(_, s)| s.kind == BKind::Tower).count();
        army + towers as f32 * TOWER_WORTH
    }

    /// Оборона дома: войско, замеченное далеко от его зданий (воюет с кем-то другим), считается вполовину —
    /// так ИИ нападает, пока армия сильного врага в отъезде.
    fn home_defense(&self, of: usize) -> f32 {
        let homes: Vec<Vector2> = self.spotted_of(of).iter().map(|(_, s)| s.pos).collect();
        let army: f32 = self
            .seen_army(of)
            .map(|s| s.strength() * if homes.iter().any(|h| h.distance_to(s.pos) < 70.0) { 1.0 } else { 0.5 })
            .sum();
        let towers = self.spotted_of(of).iter().filter(|(_, s)| s.kind == BKind::Tower).count();
        army + towers as f32 * TOWER_WORTH
    }

    /// Ближайшее к `from` стартовое место, которое ещё не разведано (там может быть чья-то база).
    fn unexplored_spot(&self, w: &World, from: Vector2) -> Option<Vector2> {
        let me = w.players[self.player].start;
        let v = self.vision.as_ref()?;
        w.spots
            .iter()
            .copied()
            .filter(|s| s.distance_to(me) > 40.0 && !v.seen_at(*s) && !self.bases.values().any(|b| b.distance_to(*s) < 60.0))
            .min_by(|a, b| a.distance_to(from).total_cmp(&b.distance_to(from)))
    }

    /// Куда вести волну на игрока `e`: его центр города или ближайшее замеченное здание,
    /// иначе — его база, а если и она не найдена — неразведанный старт.
    fn goal_for(&self, w: &World, e: usize, from: Vector2) -> Option<(Option<usize>, Vector2)> {
        let spotted = self.spotted_of(e);
        let tc = spotted.iter().find(|(_, s)| s.kind == BKind::TownCenter);
        let near = spotted.iter().min_by(|a, b| a.1.pos.distance_to(from).total_cmp(&b.1.pos.distance_to(from)));
        if let Some((k, s)) = tc.or(near) {
            return Some((Some(*k), s.pos));
        }
        if let Some(b) = self.bases.get(&e) {
            return Some((None, *b));
        }
        self.unexplored_spot(w, from).map(|s| (None, s))
    }

    /// Разведчик: пока база цели не найдена — один боец (лучше конный), а если войска нет — добытчик,
    /// обходит неразведанные стартовые места, ближние первыми.
    fn scouting(&mut self, w: &mut World, base: Vector2, rally: Vector2) {
        let need = self.target_player.is_some_and(|e| !self.bases.contains_key(&e));
        let spot = if need { self.unexplored_spot(w, base) } else { None };
        // разведчик жив и всё ещё разведывает?
        if let Some(k) = self.scout {
            let ok = w.unit(k).is_some_and(|u| u.alive() && u.owner == self.player && matches!(u.order, Order::Move(_) | Order::Idle));
            if !ok {
                self.scout = None;
            }
        }
        let Some(spot) = spot else {
            // разведка окончена: боец — на точку сбора, добытчик — снова на работу
            if let Some(k) = self.scout.take() {
                let worker = w.unit(k).is_some_and(|u| u.is_worker());
                w.command(k, if worker { Order::Idle } else { Order::Move(rally) });
            }
            return;
        };
        if self.scout.is_none() && w.time - self.last_scout > 40.0 {
            let busy = |u: &Unit| matches!(u.order, Order::Attack(_) | Order::Build(_) | Order::Flee(_));
            let soldier = self
                .army(w)
                .into_iter()
                .filter(|&k| !busy(w.unit(k).unwrap()))
                .max_by(|&a, &b| w.unit(a).unwrap().def.speed.total_cmp(&w.unit(b).unwrap().def.speed));
            let worker = || {
                (w.time > 90.0)
                    .then(|| {
                        self.mine(w)
                            .into_iter()
                            .filter(|&k| w.unit(k).is_some_and(|u| u.is_worker() && u.carry.is_none() && !busy(u)))
                            .min_by(|&a, &b| w.unit(a).unwrap().pos.distance_to(spot).total_cmp(&w.unit(b).unwrap().pos.distance_to(spot)))
                    })
                    .flatten()
            };
            self.scout = soldier.or_else(worker);
            if self.scout.is_some() {
                self.last_scout = w.time;
            }
        }
        if let Some(k) = self.scout {
            let u = w.unit(k).unwrap();
            if u.order != Order::Move(spot) {
                w.command(k, Order::Move(spot));
            }
        }
    }

    /// Кого бить: «Сложная» — самого слабого, остальные — ближайшего. Сначала — тех, кого
    /// другие ИИ не выбрали: все на одного не нападают, пока есть другие враги.
    fn pick_enemy(&mut self, w: &World, t: &Tune) {
        if self.target_player.is_some_and(|e| w.players[e].alive) && self.plan == Plan::Attack {
            return;
        }
        let me = w.players[self.player].start;
        let n = w.players.len();
        // при равенстве у каждого ИИ свой порядок — иначе все выбирали бы игрока 0 (человека)
        let tie = |e: usize| ((e + n - self.player) % n) as f32 * 0.5;
        let hard = (t.counters && t.queue > 1) || t.weak_first;
        // где враг, ИИ знает, только если нашёл его базу; ненайденный — «где-то далеко»
        let far = w.map_m * 1.5;
        let score = |e: usize| {
            let d = self.bases.get(&e).map_or(far, |b| b.distance_to(me));
            if hard {
                self.defense(e) + d * 20.0 + tie(e) // слабый и недалёкий
            } else {
                d + tie(e)
            }
        };
        // «не все на одного» — среди ИИ чужих команд; союзники выбирают сами
        let takers = |e: usize| {
            w.players.iter().enumerate().filter(|&(k, q)| w.enemies(k, self.player) && q.alive && q.ai_target == Some(e)).count()
        };
        self.target_player = (0..n)
            .filter(|&e| w.enemies(self.player, e) && w.players[e].alive)
            .min_by(|&a, &b| takers(a).cmp(&takers(b)).then(score(a).total_cmp(&score(b))));
    }

    // ------------------------------------------------------------------ экономика
    fn economy(&mut self, w: &mut World, tc: usize, base: Vector2, t: &Tune) {
        let p = self.player;
        let f = w.players[p].faction;
        let workers: Vec<usize> = self.mine(w).into_iter().filter(|&k| w.unit(k).unwrap().is_worker()).collect();
        let mut on = [0usize; 4];
        for &k in &workers {
            let u = w.unit(k).unwrap();
            let r = match u.order {
                Order::Gather(n) | Order::Return { node: Some(n), .. } => Some(w.nodes[n].res()),
                Order::Farm(_) | Order::Return { farm: Some(_), .. } => Some(Res::Food),
                _ => None,
            };
            if let Some(r) = r {
                on[r as usize] += 1;
            }
        }
        // железо (обсидиан) — только с гор с залежью и лишь в 25% рейсов: когда его мало, на горы больше людей
        let res = w.players[p].res;
        let metal_low = res.metal < 120;
        let mut want: [f32; 4] = if metal_low { [0.34, 0.24, 0.42, 0.0] } else { [0.40, 0.33, 0.27, 0.0] };
        // оборона (башни, стены) ест дерево и камень: больше людей на то, чего не хватает
        if t.wood_bias > 0.0 {
            if res.wood < t.build_wood * 2 {
                want[1] += t.wood_bias;
            }
            if res.stone < 80 {
                want[2] += t.wood_bias;
            }
        }
        // стена не достроена: на неё нужен камень (его съедают башни и казармы) и дерево
        // (только того, чего мало: лишние люди на камне при полном складе оставляли армию без еды)
        if self.walls_missing {
            if res.wood < 150 {
                want[1] += 0.10;
            }
            if res.stone < 60 {
                want[2] += 0.15;
            }
        }
        if res.wood > 350 {
            want[1] = 0.14;
        }
        if res.stone > 300 && !metal_low {
            want[2] = 0.14;
        }
        let floor = self.food_floor(w, t);
        if res.food < floor + 150 {
            // еда — узкое место армии (и поражение на нуле): больше людей на еду
            want[0] = want[0].max(0.55);
        }
        let sum: f32 = want.iter().sum();
        for x in want.iter_mut() {
            *x /= sum;
        }
        if metal_low && w.time - self.last_shift >= 6.0 && w.nodes.iter().any(|n| n.alive() && matches!(n.kind, NodeKind::Mountain { deposit: true })) {
            for &k in &workers {
                let u = w.unit(k).unwrap();
                if let Order::Gather(n) = u.order {
                    if matches!(w.nodes[n].kind, NodeKind::Mountain { deposit: false }) && u.carry.is_none() {
                        if let Some(m) = w.nearest_mountain(u.pos, 150.0 * w.cell(), true) {
                            w.command(k, Order::Gather(m));
                        }
                    }
                }
            }
        }
        // свободные фермы — первым свободным добытчикам
        let free_farms: Vec<usize> = self
            .own(w, BKind::Farm)
            .into_iter()
            .filter(|&b| {
                w.building(b).unwrap().done()
                    && !w.units.iter().flatten().any(|u| u.alive() && (u.order == Order::Farm(b) || u.order == (Order::Return { node: None, farm: Some(b) })))
            })
            .collect();
        let mut free_farms = free_farms.into_iter();
        for &k in &workers {
            if w.unit(k).unwrap().order != Order::Idle {
                continue;
            }
            let total = on.iter().sum::<usize>() + 1;
            let r = (0..3)
                .max_by(|&a, &b| {
                    let da = want[a] - on[a] as f32 / total as f32;
                    let db = want[b] - on[b] as f32 / total as f32;
                    da.total_cmp(&db)
                })
                .unwrap();
            if r == 0 {
                if let Some(farm) = free_farms.next() {
                    w.command(k, Order::Farm(farm));
                    on[0] += 1;
                    continue;
                }
            }
            let node = match r {
                2 => {
                    let deposit = if metal_low { w.nearest_mountain(base, 150.0 * w.cell(), true) } else { None };
                    deposit.or_else(|| w.nearest_mountain(base, 90.0 * w.cell(), false))
                }
                1 => w.nearest_node(NodeKind::Tree, base, 90.0 * w.cell(), false),
                _ => [NodeKind::Bush, NodeKind::Animal]
                    .iter()
                    .filter_map(|&kind| w.nearest_node(kind, base, 90.0 * w.cell(), false))
                    .min_by(|&a, &b| w.nodes[a].pos.distance_to(base).total_cmp(&w.nodes[b].pos.distance_to(base))),
            };
            if let Some(n) = node {
                w.command(k, Order::Gather(n));
                on[r] += 1;
            }
        }
        // перекос: один добытчик за раздумье переходит с избыточного ресурса на самый нужный
        let total = on.iter().sum::<usize>().max(1) as f32;
        let gap = |r: usize| want[r] - on[r] as f32 / total;
        let over = (0..3).min_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap();
        let under = (0..3).max_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap();
        if gap(over) < -0.10 && gap(under) > 0.04 && w.time - self.last_shift >= 6.0 {
            self.last_shift = w.time;
            let mover = workers.iter().copied().find(|&k| {
                let u = w.unit(k).unwrap();
                matches!(u.order, Order::Gather(n) if w.nodes[n].res() as usize == over || (over == 2 && matches!(w.nodes[n].kind, NodeKind::Mountain { .. })))
            });
            if let Some(k) = mover {
                let carrying = w.unit(k).unwrap().carry.is_some();
                w.command(k, if carrying { Order::Return { node: None, farm: None } } else { Order::Idle });
            }
        }
        // добытчики: до нормы, но еда не ниже запаса на содержание (еда на нуле — поражение, GDD §3)
        let queue = w.buildings[tc].as_ref().unwrap().queue.len();
        // после 10 добытчиков — сначала армия: новые добытчики только при избытке еды
        let army_n = self.army(w).len();
        let extra = if workers.len() >= 10 && army_n * 3 < workers.len() { 150 } else { 0 };
        let safe = self.food_floor(w, t) + rules::worker(f).cost.food + extra;
        if workers.len() < t.workers && queue < t.queue && w.players[p].res.food >= safe {
            let _ = w.order_train(tc, rules::worker(f));
        }
        // рыбацкие лодки ловят ближайшую рыбу
        for k in self.mine(w) {
            let u = w.unit(k).unwrap();
            if u.def.kind == Kind::FishingBoat && u.order == Order::Idle {
                if let Some(n) = w.nearest_node(NodeKind::Fish, u.pos, 200.0 * w.cell(), true) {
                    w.command(k, Order::Gather(n));
                }
            }
        }
    }

    /// Сколько еды держать всегда: содержание за полторы минуты плюс запас сложности.
    fn food_floor(&self, w: &World, t: &Tune) -> i32 {
        w.players[self.player].pop_used + t.food_reserve
    }

    // ------------------------------------------------------------------ стройка
    /// Место под здание у точки: свободный квадрат с отступом в клетку (не запирать проходы).
    fn find_spot_near(&self, w: &World, kind: BKind, at: Vector2, r0: i32, r1: i32) -> Option<Cell> {
        let f = w.players[self.player].faction;
        let def = rules::building(f, kind)?;
        let c = w.grid.cell_of(at);
        for r in r0..r1 {
            for k in 0..(r * 8).max(8) {
                let a = k as f32 / (r * 8).max(8) as f32 * std::f32::consts::TAU + self.player as f32;
                let at = (c.0 + (a.cos() * r as f32) as i32 - def.size / 2, c.1 + (a.sin() * r as f32) as i32 - def.size / 2);
                if kind == BKind::Port {
                    if w.can_place(def, at) {
                        return Some(at);
                    }
                    continue;
                }
                let ok = (at.1 - 1..at.1 + def.size + 1).all(|j| {
                    (at.0 - 1..at.0 + def.size + 1).all(|i| w.grid.passable((i, j), false) && !self.wall_cells.contains(&(i, j)))
                });
                if ok && w.can_place(def, at) {
                    return Some(at);
                }
            }
        }
        None
    }

    /// План стены: восьмиугольник радиусом 26 м вокруг центра города, одна сторона — прямо к врагу.
    /// Защитник (много стен) обносит базу целиком, ворота — на каждой второй стороне; остальные — дуга из трёх
    /// сторон к врагу с воротами посередине. Стороны идут по порядку постройки: сначала обращённые к врагу.
    fn plan_walls(&mut self, w: &World, base: Vector2, enemy_dir: Vector2, t: &Tune) {
        use std::f32::consts::{PI, TAU};
        let facing = *self.wall_angle.get_or_insert(enemy_dir.y.atan2(enemy_dir.x));
        let r = 26.0;
        // сторона k смотрит в угол facing + k·45°, её вершины — на ±22,5° от этого направления
        let vert = |k: i32| {
            let a = facing + (k as f32 - 0.5) * TAU / 8.0;
            w.grid.cell_of(base + Vector2::new(a.cos(), a.sin()) * r)
        };
        let full = t.walls >= 8;
        let sides: Vec<i32> = if full { (0..8).collect() } else { vec![-1, 0, 1] };
        let mut plan: Vec<(i32, Cell, Cell, bool)> = sides
            .iter()
            .map(|&k| {
                let gate = if full { k % 2 == 0 } else { k == 0 };
                (k, vert(k), vert(k + 1), gate)
            })
            .collect();
        // сначала к врагу: по углу стороны от направления на врага
        plan.sort_by_key(|(k, ..)| {
            let d = (*k as f32 * TAU / 8.0 + PI).rem_euclid(TAU) - PI;
            (d.abs() * 100.0) as i32
        });
        self.wall_cells = plan.iter().flat_map(|(_, a, b, _)| World::wall_line(*a, *b).into_iter().map(|(c, ..)| c)).collect();
        if std::env::var("AOT_AI_DEBUG").is_ok() {
            godot::prelude::godot_print!("ИИ{} план стены: сторон {}, клеток {}", self.player, plan.len(), self.wall_cells.len());
        }
        self.wall_plan = Some(plan.into_iter().map(|(_, a, b, g)| (a, b, g)).collect());
        self.walls_missing = true;
    }

    /// Достроить стену: первая сторона, где есть пустые клетки плана (новая, разрушенная, место срубленного
    /// дерева), заказывается целиком, если хватает ресурсов. true — заказали.
    fn build_walls(&mut self, w: &mut World, t: &Tune) -> bool {
        let p = self.player;
        let f = w.players[p].faction;
        let (Some(wall), Some(plan)) = (rules::building(f, BKind::Wall), self.wall_plan.clone()) else { return false };
        self.walls_missing = plan.iter().any(|(a, b, _)| World::wall_line(*a, *b).iter().any(|(c, ..)| w.can_place(wall, *c)));
        // не больше одной стороны в работе одновременно
        let unfinished = w.buildings.iter().flatten().any(|b| b.alive() && b.owner == p && !b.done() && matches!(b.def.kind, BKind::Wall | BKind::Gate));
        if unfinished {
            return false;
        }
        for (a, b, gate) in plan {
            let line = World::wall_line(a, b);
            let missing = line.iter().filter(|(c, ..)| w.can_place(wall, *c)).count();
            if missing == 0 {
                continue;
            }
            // строит частями: хватает на несколько участков — ставит их, остальное достроит потом
            let res = &w.players[p].res;
            let chunk = missing.min(4) as i32;
            let need_wood = wall.cost.wood * chunk + if gate { 20 } else { 0 };
            let need_stone = wall.cost.stone * chunk + if gate { 10 } else { 0 };
            if res.wood < need_wood + t.build_wood / 4 || res.stone < need_stone + 10 {
                return false;
            }
            // ворота уже есть на этой стороне — вторые не нужны
            let has_gate = w
                .buildings
                .iter()
                .flatten()
                .any(|bd| bd.alive() && bd.owner == p && bd.def.kind == BKind::Gate && line.iter().any(|(c, ..)| *c == bd.cell));
            match w.order_wall_gate(p, a, b, gate && !has_gate, 6) {
                Ok(ids) => {
                    self.wall_try += 1;
                    if let Some(&first) = ids.first() {
                        self.send_builders(w, first, 3);
                    }
                    if std::env::var("AOT_AI_DEBUG").is_ok() {
                        godot::prelude::godot_print!("ИИ{p} стена: сторона {:?}→{:?}, участков {}, ворота {}", a, b, ids.len(), gate && !has_gate);
                    }
                    return true;
                }
                Err(_) => continue,
            }
        }
        false
    }

    fn place_near(&self, w: &mut World, kind: BKind, at: Vector2, r0: i32, r1: i32) -> Option<usize> {
        let spot = self.find_spot_near(w, kind, at, r0, r1)?;
        let b = w.order_building(self.player, kind, spot).ok()?;
        self.send_builders(w, b, 2);
        Some(b)
    }

    /// Отправить на стройку n ближайших добытчиков (не тех, кто уже строит).
    fn send_builders(&self, w: &mut World, b: usize, n: usize) {
        let center = w.buildings[b].as_ref().unwrap().center(w.cell());
        let mut ws: Vec<(f32, usize)> = self
            .mine(w)
            .into_iter()
            .filter_map(|k| w.unit(k).filter(|u| u.is_worker() && !matches!(u.order, Order::Build(_))).map(|u| (u.pos.distance_to(center), k)))
            .collect();
        ws.retain(|&(_, k)| Some(k) != self.scout);
        ws.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, k) in ws.into_iter().take(n) {
            w.command(k, Order::Build(b));
        }
    }

    /// Нужен ли склад: у какого ресурса много добытчиков далеко от места сдачи. Возвращает тип склада и место.
    fn store_need(&self, w: &World) -> Option<(BKind, Vector2)> {
        let p = self.player;
        let f = w.players[p].faction;
        for res in [Res::Wood, Res::Stone, Res::Food] {
            let nodes: Vec<Vector2> = w
                .units
                .iter()
                .flatten()
                .filter(|u| u.alive() && u.owner == p)
                .filter_map(|u| match u.order {
                    Order::Gather(n) | Order::Return { node: Some(n), .. } if w.nodes[n].res() == res => Some(w.nodes[n].pos),
                    _ => None,
                })
                .collect();
            if nodes.len() < 3 {
                continue;
            }
            let centroid = nodes.iter().fold(Vector2::ZERO, |a, b| a + *b) / nodes.len() as f32;
            let near = w
                .buildings
                .iter()
                .flatten()
                .filter(|b| b.alive() && b.owner == p && b.def.accepts.contains(&res))
                .map(|b| b.center(w.cell()).distance_to(centroid))
                .fold(f32::MAX, f32::min);
            if near > 30.0 {
                let def = rules::buildings(f)
                    .iter()
                    .find(|d| d.accepts.contains(&res) && !matches!(d.kind, BKind::TownCenter | BKind::Port | BKind::Farm))?;
                return Some((def.kind, centroid));
            }
        }
        None
    }

    fn food_nearby(&self, w: &World, base: Vector2) -> usize {
        w.nodes
            .iter()
            .filter(|n| n.alive() && matches!(n.kind, NodeKind::Bush | NodeKind::Animal) && n.pos.distance_to(base) < 90.0)
            .count()
    }

    fn construction(&mut self, w: &mut World, base: Vector2, t: &Tune) {
        let p = self.player;
        let f = w.players[p].faction;
        let pending: Vec<usize> = (0..w.buildings.len()).filter(|&k| w.building(k).is_some_and(|b| b.owner == p && !b.done())).collect();
        for &b in &pending {
            let has = w.units.iter().flatten().any(|u| u.alive() && u.owner == p && u.order == Order::Build(b));
            if !has {
                self.send_builders(w, b, 2);
            }
        }
        // защитник строит две вещи сразу (башню и стену): оборона — его главное дело
        let limit = if t.queue > 1 || t.walls >= 8 { 2 } else { 1 };
        if std::env::var("AOT_AI_DEBUG").is_ok() && t.walls > 0 && (w.time / 30.0).floor() != ((w.time - t.period) / 30.0).floor() {
            let kinds: Vec<&str> = pending.iter().filter_map(|&b| w.building(b)).map(|b| b.def.id).collect();
            godot::prelude::godot_print!(
                "ИИ{p} стройка t={:.0}: в работе {:?}, стен {} (пробовали {}), башен {}, дерево {} камень {}",
                w.time, kinds, self.own(w, BKind::Wall).len(), self.wall_try, self.own(w, BKind::Tower).len(), w.players[p].res.wood, w.players[p].res.stone
            );
        }
        if pending.len() >= limit {
            return;
        }
        let pl = &w.players[p];
        let prod = self.own(w, BKind::Barracks).len() + self.own(w, BKind::Stable).len() + self.own(w, BKind::SiegeWorkshop).len();
        let houses = self.own(w, BKind::House).len();
        let workers = w.units.iter().flatten().filter(|u| u.alive() && u.owner == p && u.is_worker()).count();
        let wood = pl.res.wood;
        // башню — в сторону найденного врага, а пока его не нашли — к середине карты
        let center = Vector2::splat(w.map_m / 2.0);
        let enemy_dir = self
            .target_player
            .and_then(|e| self.bases.get(&e).copied())
            .unwrap_or(center)
            - base;
        let enemy_dir = if enemy_dir.length() > 1.0 { enemy_dir.normalized() } else { Vector2::new(1.0, 0.0) };
        // 1. дома заранее: запас под обучение во всех зданиях
        if pl.pop_free() < 4 + 2 * prod as i32 && houses < rules::MAX_HOUSES {
            self.place_near(w, BKind::House, base, 5, 30);
            return;
        }
        // 2. казарма
        if self.own(w, BKind::Barracks).is_empty() {
            self.place_near(w, BKind::Barracks, base, 6, 30);
            return;
        }
        // 3. склад у дальнего ресурса
        if let Some((kind, at)) = self.store_need(w) {
            if !pending.iter().any(|&b| w.building(b).is_some_and(|b| b.def.kind == kind)) && self.place_near(w, kind, at, 2, 10).is_some() {
                return;
            }
        }
        // 4. фермы, когда кустов и зверей рядом мало
        let farms = self.own(w, BKind::Farm).len();
        if self.food_nearby(w, base) < 3 && farms < 6 && wood >= 60 {
            self.place_near(w, BKind::Farm, base, 6, 26);
            return;
        }
        // 5. башни: первая — на стороне врага, остальные вокруг базы (у защитника их много)
        let wall_def = rules::building(f, BKind::Wall);
        let towers = self.own(w, BKind::Tower).len();
        // у ацтеков стен нет — вместо них ещё башни
        let tower_cap = t.towers + if wall_def.is_none() { t.walls / 4 } else { 0 };
        // после двух башен стена важнее остальных башен: иначе защитник ставит все башни, а до стены не доходит
        if wall_def.is_some() && t.walls > 0 && towers >= 2 {
            if self.wall_plan.is_none() {
                self.plan_walls(w, base, enemy_dir, t);
            }
            if self.build_walls(w, t) {
                return;
            }
        }
        if towers < tower_cap && wood > t.build_wood {
            const RING: [f32; 8] = [0.0, 0.7, -0.7, 1.4, -1.4, 2.1, -2.1, 3.14];
            let a = enemy_dir.y.atan2(enemy_dir.x) + RING[towers % RING.len()];
            let r = if towers < 3 { 16.0 } else { 21.0 + (towers / 8) as f32 * 4.0 };
            let placed = self.place_near(w, BKind::Tower, base + Vector2::new(a.cos(), a.sin()) * r, 1, 10);
            // не вышло (нет камня): оборонительные ИИ не стоят на месте, а занимаются остальной стройкой
            if placed.is_some() || t.walls == 0 {
                return;
            }
        }
        // 5б. стена: ровные прямые участки по сторонам восьмиугольника вокруг базы, с воротами
        if wall_def.is_some() && t.walls > 0 {
            if self.wall_plan.is_none() {
                self.plan_walls(w, base, enemy_dir, t);
            }
            if towers >= t.towers.min(2) && self.build_walls(w, t) {
                return;
            }
        }
        // 6. конюшня
        if t.stable && rules::building(f, BKind::Stable).is_some() && self.own(w, BKind::Stable).is_empty() && workers >= 12 {
            self.place_near(w, BKind::Stable, base, 6, 30);
            return;
        }
        // 7. порт, если рядом есть рыба
        if t.boats > 0 && self.own(w, BKind::Port).is_empty() && w.nodes.iter().any(|n| n.alive() && n.kind == NodeKind::Fish && n.pos.distance_to(base) < 140.0) {
            if self.place_near(w, BKind::Port, base, 4, 60).is_some() {
                return;
            }
        }
        // 8. осадная мастерская и вторая казарма после первой волны
        if t.siege && (self.wave >= 1 || t.all_in) && self.own(w, BKind::SiegeWorkshop).is_empty() {
            self.place_near(w, BKind::SiegeWorkshop, base, 6, 30);
            return;
        }
        if self.own(w, BKind::Barracks).len() < t.max_barracks && (self.wave >= 1 || t.all_in) && wood > 350 {
            self.place_near(w, BKind::Barracks, base, 6, 30);
        }
    }

    // ------------------------------------------------------------------ армия
    /// Замеченные бойцы цели, а если цель ещё не видели — всех врагов.
    fn enemy_seen(&self) -> Vec<&SeenUnit> {
        let of_target: Vec<&SeenUnit> = self.memory.values().filter(|s| Some(s.owner) == self.target_player).collect();
        if of_target.is_empty() { self.memory.values().collect() } else { of_target }
    }

    /// Кого обучать в здании: сила за цену × бонус против состава врага × нужда в смеси.
    fn pick_unit(&self, w: &World, kind: BKind, enemy: &Comp, own: &Comp, t: &Tune, reserve: &Cost) -> Option<&'static UnitDef> {
        let f = w.players[self.player].faction;
        // только те, на кого хватает сейчас (с запасом): иначе ждали бы дорогого и не учили никого
        let opts: Vec<&'static UnitDef> = rules::units(f)
            .iter()
            .filter(|u| u.trained_in == kind && !matches!(u.kind, Kind::Worker | Kind::FishingBoat) && !u.kind.is_ship())
            .filter(|u| {
                let mut need = u.cost;
                need.add(reserve);
                w.players[self.player].can_pay(&need) && w.players[self.player].pop_free() >= u.pop
            })
            .collect();
        if opts.is_empty() {
            return None;
        }
        if !t.counters {
            return Some(opts[(w.time as usize / 7 + kind as usize) % opts.len()]);
        }
        // какие бонусы есть у врага против категорий наших юнитов (по замеченным бойцам)
        let enemy_units = self.enemy_seen();
        opts.into_iter()
            .map(|def| {
                let cost = def.cost.food + def.cost.wood + def.cost.stone + (def.cost.metal as f32 * 2.5) as i32 + 1;
                let value = dps(def) * def.hp as f32 / cost as f32;
                let avg = (def.attack.0 + def.attack.1) as f32 / 2.0;
                let counter = 1.0 + share(enemy, def.bonus.0) * def.bonus.1 as f32 / avg.max(1.0);
                let threatened = if enemy_units.is_empty() {
                    0.0
                } else {
                    enemy_units.iter().filter(|e| falls_under(def, e.def.bonus.0)).count() as f32 / enemy_units.len() as f32
                };
                let mut mix = 1.0;
                if def.range > 0.0 && own.ranged < 0.3 {
                    mix *= 1.3;
                }
                if def.range == 0.0 && def.kind != Kind::Siege && own.melee < 0.4 {
                    mix *= 1.15;
                }
                (value * counter * mix * (1.0 - 0.5 * threatened), def)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }

    fn production(&mut self, w: &mut World, tc: usize, t: &Tune) {
        let p = self.player;
        let f = w.players[p].faction;
        let army = self.army(w);
        let enemy = composition_seen(self.enemy_seen().into_iter());
        let own = composition(army.iter().filter_map(|&k| w.unit(k)));
        let reserve = Cost::new(self.food_floor(w, t), if w.players[p].pop_free() < 4 { 40 } else { 0 }, 0, 0);
        let siege_count = army.iter().filter(|&&k| w.unit(k).unwrap().def.kind == Kind::Siege).count();
        for b in 0..w.buildings.len() {
            let Some(bd) = w.building(b) else { continue };
            if bd.owner != p || !bd.done() || bd.queue.len() >= t.queue {
                continue;
            }
            let kind = bd.def.kind;
            let pick: Option<&'static UnitDef> = match kind {
                BKind::Barracks | BKind::Stable => self.pick_unit(w, kind, &enemy, &own, t, &reserve),
                BKind::SiegeWorkshop if army.len() >= 6 && siege_count * 6 < army.len() => self.pick_unit(w, kind, &enemy, &own, t, &reserve),
                // центр города учит пехоту, только когда еды вдоволь (иначе он учит добытчиков)
                BKind::TownCenter if b == tc && w.players[p].res.food > 300 && !self.own(w, BKind::Barracks).is_empty() => {
                    self.pick_unit(w, kind, &enemy, &own, t, &reserve)
                }
                BKind::Port => {
                    let boats = w.units.iter().flatten().filter(|u| u.alive() && u.owner == p && u.def.kind == Kind::FishingBoat).count();
                    (boats < t.boats).then(|| rules::units(f).iter().find(|u| u.kind == Kind::FishingBoat)).flatten()
                }
                _ => None,
            };
            let Some(def) = pick else { continue };
            let mut need = def.cost;
            need.add(&reserve);
            if w.players[p].can_pay(&need) {
                let _ = w.order_train(b, def);
            }
        }
    }

    // ------------------------------------------------------------------ тактика
    fn tactics(&mut self, w: &mut World, base: Vector2, t: &Tune) {
        let p = self.player;
        let mut army = self.army(w);
        if std::env::var("AOT_AI_DEBUG").is_ok() && (w.time / 30.0).floor() != ((w.time - t.period) / 30.0).floor() {
            let mut hist = std::collections::BTreeMap::new();
            for &k in &army {
                let o = match w.unit(k).unwrap().order {
                    Order::Idle => "стоит",
                    Order::Move(_) => "идёт",
                    Order::AttackMove(_) => "атака с ходу",
                    Order::Attack(Target::Unit(_)) => "бьёт юнита",
                    Order::Attack(Target::Building(_)) => "бьёт здание",
                    _ => "другое",
                };
                *hist.entry(o).or_insert(0) += 1;
            }
            let s: f32 = army.iter().map(|&k| strength(w.unit(k).unwrap())).sum();
            let e = self.target_player.map_or(0.0, |e| self.defense(e));
            let mut bases: Vec<usize> = self.bases.keys().copied().collect();
            bases.sort();
            godot::prelude::godot_print!(
                "ИИ{} t={:.0} цель {:?} план {:?} волна {} войско {} сила {:.0} у врага {:.0} еда {} базы {:?} разведчик {:?} помнит {} приказы {:?}",
                p, w.time, self.target_player, self.plan, self.wave, army.len(), s, e, w.players[p].res.food, bases,
                self.scout.map(|k| w.unit(k).map_or("?", |u| u.def.title)), self.memory.len(), hist
            );
        }
        // 1. оборона: замеченный враг у наших зданий — все свободные в бой
        let own_b: Vec<Vector2> = w.buildings.iter().flatten().filter(|b| b.alive() && b.owner == p).map(|b| b.center(w.cell())).collect();
        let threat = w
            .units
            .iter()
            .flatten()
            .filter(|u| u.alive() && w.enemies(u.owner, p) && u.military() && w.players[u.owner].alive && self.sees(u.pos))
            .filter(|u| own_b.iter().any(|b| b.distance_to(u.pos) < 60.0))
            .min_by(|a, b| a.pos.distance_to(base).total_cmp(&b.pos.distance_to(base)))
            .map(|u| u.pos);
        if let Some(tp) = threat {
            let close_to_home = tp.distance_to(base) < 40.0;
            if close_to_home && self.plan == Plan::Attack && t.retreat && t.recall {
                self.plan = Plan::Gather; // волну домой: база важнее
            }
            for &k in &army {
                if Some(k) == self.scout {
                    continue;
                }
                let u = w.unit(k).unwrap();
                let busy = matches!(u.order, Order::Attack(Target::Unit(_)));
                let home = u.pos.distance_to(base) < 90.0 || self.plan == Plan::Gather;
                if !busy && home {
                    w.command(k, Order::AttackMove(tp));
                }
            }
            return;
        }
        // точка сбора — в сторону найденного врага, а пока его не нашли — к середине карты
        let center = Vector2::splat(w.map_m / 2.0);
        let toward = self.target_player.and_then(|e| self.bases.get(&e).copied()).unwrap_or(center) - base;
        let to_enemy = if toward.length() > 1.0 { toward.normalized() } else { Vector2::new(1.0, 0.0) };
        let rally = base + to_enemy * t.rally;
        self.scouting(w, base, rally);
        army.retain(|&k| Some(k) != self.scout);
        match self.plan {
            Plan::Gather => {
                // все свободные — на точку сбора
                for &k in &army {
                    let u = w.unit(k).unwrap();
                    if u.order == Order::Idle && u.pos.distance_to(rally) > 12.0 {
                        w.command(k, Order::AttackMove(rally));
                    }
                }
                let gathered: Vec<usize> = army
                    .iter()
                    .copied()
                    .filter(|&k| w.unit(k).is_some_and(|u| u.pos.distance_to(rally) < 20.0 && matches!(u.order, Order::Idle | Order::AttackMove(_))))
                    .collect();
                let s: f32 = gathered.iter().map(|&k| strength(w.unit(k).unwrap())).sum();
                // сила врага — по тому, что видели (не видели войска — не знаем, что оно есть)
                let own_total: f32 = army.iter().map(|&k| strength(w.unit(k).unwrap())).sum();
                let e = self.target_player.map_or(0.0, |e| {
                    let seen = if t.counters { self.home_defense(e) } else { self.defense(e) };
                    self.estimate(w, e, seen, own_total)
                });
                let late = w.time > t.first_attack + self.wave as f32 * t.wave_gap;
                let ready = if t.ratio == 0.0 {
                    gathered.len() >= t.min_army + self.wave as usize * 2 || (late && gathered.len() >= 3)
                } else {
                    (gathered.len() >= t.min_army && s >= e * t.ratio) || (late && gathered.len() >= t.min_army && s >= e * t.late_ratio)
                };
                if ready && w.time >= self.regroup_until && w.time >= t.hold_until {
                    if let Some((b, pos)) = self.target_player.and_then(|e| self.goal_for(w, e, rally)) {
                        for &k in &gathered {
                            w.command(k, Order::AttackMove(pos));
                        }
                        self.target_building = b;
                        self.target_pos = Some(pos);
                        self.goal_t = w.time;
                        self.search = 0;
                        self.wave_strength = s;
                        self.wave_started = w.time;
                        self.wave += 1;
                        self.plan = Plan::Attack;
                    }
                }
            }
            Plan::Attack => {
                let attacking: Vec<usize> = army
                    .iter()
                    .copied()
                    .filter(|&k| w.unit(k).is_some_and(|u| matches!(u.order, Order::Attack(_) | Order::AttackMove(_))))
                    .collect();
                let now: f32 = attacking.iter().map(|&k| strength(w.unit(k).unwrap())).sum();
                // 2. отступление: от волны осталось мало — назад, копить заново (не сразу после выхода)
                if t.retreat && w.time > self.wave_started + 20.0 && now < t.retreat_at * self.wave_strength {
                    for &k in &attacking {
                        w.command(k, Order::Move(rally));
                    }
                    self.plan = Plan::Gather;
                    self.regroup_until = w.time + 30.0;
                    return;
                }
                let far: Vec<usize> = army.iter().copied().filter(|&k| w.unit(k).is_some_and(|u| u.pos.distance_to(base) > 50.0)).collect();
                let centroid = if far.is_empty() {
                    rally
                } else {
                    far.iter().map(|&k| w.unit(k).unwrap().pos).fold(Vector2::ZERO, |a, b| a + b) / far.len() as f32
                };
                // 3. цель: замеченное здание (пока не увидели, что его нет) или место, куда идём искать
                let spotted_alive = self.target_building.is_some_and(|b| self.vision.as_ref().is_some_and(|v| v.spotted.contains_key(&b)));
                let arrived = self.target_pos.is_none_or(|tp| centroid.distance_to(tp) < 18.0) || w.time - self.goal_t > 180.0;
                if !spotted_alive && (self.target_building.is_some() || arrived) {
                    let e = self.target_player;
                    let next = e.and_then(|e| {
                        self.spotted_of(e).into_iter().min_by(|a, b| a.1.pos.distance_to(centroid).total_cmp(&b.1.pos.distance_to(centroid)))
                    });
                    self.goal_t = w.time;
                    match (next, e) {
                        (Some((k, s)), _) => {
                            self.target_building = Some(k);
                            self.target_pos = Some(s.pos);
                            self.search = 0;
                        }
                        (None, Some(e)) if self.search < 5 => {
                            // зданий врага не видно: к его базе, к неразведанному старту, затем обыскать округу
                            self.target_building = None;
                            let anchor = self.bases.get(&e).copied().or(self.target_pos).unwrap_or(centroid);
                            let spot = if self.bases.contains_key(&e) { None } else { self.unexplored_spot(w, centroid) };
                            let pos = match (self.bases.get(&e), spot) {
                                (Some(&b), _) if self.search == 0 && centroid.distance_to(b) > 18.0 => b,
                                (None, Some(s)) => s,
                                _ => {
                                    let a = self.search as f32 * 2.1 + p as f32;
                                    anchor + Vector2::new(a.cos(), a.sin()) * (30.0 + 12.0 * self.search as f32)
                                }
                            };
                            let lim = w.map_m - 4.0;
                            self.target_pos = Some(Vector2::new(pos.x.clamp(4.0, lim), pos.y.clamp(4.0, lim)));
                            self.search += 1;
                        }
                        _ => {
                            // не нашли — домой, копить и выбрать цель заново
                            self.plan = Plan::Gather;
                            self.target_player = None;
                            self.target_building = None;
                            self.target_pos = None;
                            for &k in &far {
                                w.command(k, Order::AttackMove(rally));
                            }
                            return;
                        }
                    }
                    // идущих — на новую цель; кто дерётся, закончит бой и пойдёт сам (шаг 4)
                    let goal = self.target_pos.unwrap();
                    for &k in &attacking {
                        if w.unit(k).is_some_and(|u| matches!(u.order, Order::AttackMove(_))) {
                            w.command(k, Order::AttackMove(goal));
                        }
                    }
                }
                let target = self.target_pos.unwrap_or(rally);
                // 4. свободные у врага — дальше в бой; подкрепления с точки сбора — группами от трёх
                for &k in &army {
                    let u = w.unit(k).unwrap();
                    if u.order == Order::Idle && u.pos.distance_to(base) > 50.0 {
                        w.command(k, Order::AttackMove(target));
                    }
                }
                let reinforcements: Vec<usize> = army
                    .iter()
                    .copied()
                    .filter(|&k| w.unit(k).is_some_and(|u| u.order == Order::Idle && u.pos.distance_to(base) <= 50.0))
                    .collect();
                if reinforcements.len() >= 3 {
                    for k in reinforcements {
                        w.command(k, Order::AttackMove(target));
                    }
                }
            }
        }
    }
}