//! Симуляция матча без Godot: игроки, юниты, здания, ресурсы карты, приказы, бой, экономика.
//! Представление (узлы Godot) читает состояние и события (`World::events`).

use std::rc::Rc;

use godot::prelude::{Vector2, Vector3};

use super::grid::{Cell, Grid};
use crate::map::{Heightmap, MapData};
use crate::profile::{Difficulty, Faction};
use crate::rules::{self, BKind, BuildingDef, Cost, Dmg, Kind, Missile, Res, UnitDef, Versus};

// ---------------------------------------------------------------------------- случайные числа
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, a: i32, b: i32) -> i32 {
        a + (self.next() % ((b - a + 1).max(1) as u64)) as i32
    }
}

// ---------------------------------------------------------------------------- сущности
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum NodeKind {
    Tree,
    Mountain { deposit: bool },
    Bush,
    Animal,
    Fish,
}

pub struct ResNode {
    pub kind: NodeKind,
    pub cell: Cell,
    pub size: i32,
    pub amount: i32,
    pub pos: Vector2,
    /// Номер объекта в JSON карты (для представления).
    pub entity: usize,
    /// Контур горы: дальность камня от центра по направлениям мира (`map::PROFILE_DIRS` штук,
    /// угол `atan2(z, x)`). Нет — гора считается кругом в 0.85 половины квадрата.
    pub shape: Option<Vec<f32>>,
}

impl ResNode {
    pub fn res(&self) -> Res {
        match self.kind {
            NodeKind::Tree => Res::Wood,
            NodeKind::Mountain { .. } => Res::Stone,
            _ => Res::Food,
        }
    }

    pub fn alive(&self) -> bool {
        self.amount > 0
    }
}

/// Летящий снаряд: урон — в момент попадания. Промах (точность) летит мимо цели и падает рядом.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub id: u64,
    pub missile: Missile,
    pub owner: usize,
    /// Откуда и куда (x, высота, z в метрах). По юниту точка цели догоняет его в полёте.
    pub from: Vector3,
    pub to: Vector3,
    /// Время полёта: меньше нуля — ещё не выпущен (идёт замах), dur — долетел.
    pub t: f32,
    pub dur: f32,
    /// Высота дуги над прямой (м).
    pub arc: f32,
    /// None — промах.
    pub target: Option<Target>,
    pub raw: f32,
    pub dmg: Dmg,
    pub from_unit: Option<usize>,
    /// Модель снаряда из мода (None — по виду снаряда).
    pub model: Option<&'static str>,
}

impl Shot {
    /// Положение и направление полёта в момент t.
    pub fn place(&self) -> (Vector3, Vector3) {
        let s = (self.t / self.dur).clamp(0.0, 1.0);
        let up = Vector3::new(0.0, 1.0, 0.0);
        let pos = self.from.lerp(self.to, s) + up * (self.arc * 4.0 * s * (1.0 - s));
        let vel = (self.to - self.from) + up * (self.arc * 4.0 * (1.0 - 2.0 * s));
        (pos, vel)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    Unit(usize),
    Building(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    Idle,
    Move(Vector2),
    Gather(usize),
    Farm(usize),
    /// Отнести груз; потом вернуться к ресурсу (узел) или ферме.
    Return { node: Option<usize>, farm: Option<usize> },
    Build(usize),
    Attack(Target),
    /// Добытчик убегает от врага к своим; потом возвращается к работе (`Unit::resume`).
    Flee(Vector2),
    /// Атака с ходу: идти к точке, по дороге бить встреченных врагов, потом идти дальше.
    AttackMove(Vector2),
    /// Зайти в транспорт (корабль с этим номером): подойти к борту и подняться на борт.
    Board(usize),
}

/// С какого расстояния (м) пехота садится на борт.
const BOARD_REACH: f32 = 9.0;

pub struct Unit {
    pub def: &'static UnitDef,
    pub owner: usize,
    pub pos: Vector2,
    pub hp: f32,
    pub order: Order,
    pub path: Vec<Vector2>,
    pub path_goal: Option<(i32, i32, i32, i32)>,
    pub repath: f32,
    pub carry: Option<(Res, i32)>,
    pub work: f32,
    pub cooldown: f32,
    pub facing: f32,
    pub dead: Option<f32>,
    pub anim: &'static str,
    pub scan: f32,
    /// Работа, прерванная побегом.
    pub resume: Option<Order>,
    /// Приказы игрока «потом» (Shift): выполняются по очереди, когда текущий закончен.
    pub queue: Vec<Order>,
    /// Счётчик взмахов: на каждом представление заново запускает клип удара (он одноразовый).
    pub swings: u32,
    /// Пока идёт взмах, юнит стоит (не бежит и не бьёт на ходу).
    pub lock: f32,
    /// Сколько раз подряд добытчик не смог подойти к ресурсу вплотную (потом ищет другое место и другой ресурс).
    pub fail: u8,
    /// Занятое место у ресурса: (ресурс, номер места).
    pub slot: Option<(usize, usize)>,
    /// Транспорт, в трюме которого юнит сейчас (такой юнит не воюет, не виден и не выбирается).
    pub aboard: Option<usize>,
    /// Юниты в трюме (для транспорта).
    pub cargo: Vec<usize>,
    /// Склад, выбранный для текущего рейса (по длине дороги).
    pub drop: Option<usize>,
    /// Куда шёл до того, как ввязался в бой (атака с ходу продолжается после победы).
    pub goal: Option<Vector2>,
    /// Чей юнит ударил последним (для счёта убитых).
    pub last_hit: Option<usize>,
    /// Слежение за застреванием: где юнит был при прошлой проверке и сколько прошло.
    pub watch_pos: Vector2,
    pub watch_t: f32,
    pub flee_t: f32,
    /// Скорость за прошлый шаг (м/с) и где юнит был: по ней видно, что цель убегает.
    pub vel: Vector2,
    pub prev_pos: Vector2,
    /// Сколько секунд гонится за убегающей целью, не нанеся удара (больше 8 с — бросить погоню).
    pub chase_t: f32,
    /// Оглушён ударом в спину на бегу (1.6 с): стоит, пока не пройдёт — удары по беглецу видны, а не «в воздух».
    pub stun: f32,
}

impl Unit {
    pub fn alive(&self) -> bool {
        self.dead.is_none() && self.aboard.is_none()
    }

    pub fn is_worker(&self) -> bool {
        self.def.kind == Kind::Worker
    }

    /// Может строить здания: добытчики и пехота со скоростью стройки выше 1 (рукопашники скандинавов, 1,5).
    pub fn is_builder(&self) -> bool {
        self.is_worker() || (self.def.kind == Kind::Infantry && rules::build_speed(self.def) > 1.0)
    }

    pub fn ship(&self) -> bool {
        self.def.kind.is_ship()
    }

    pub fn military(&self) -> bool {
        !matches!(self.def.kind, Kind::Worker | Kind::FishingBoat | Kind::Transport)
    }
}

pub struct Building {
    pub def: &'static BuildingDef,
    pub owner: usize,
    pub cell: Cell,
    pub hp: f32,
    pub built: f32,
    pub queue: Vec<&'static UnitDef>,
    pub train: f32,
    pub rally: Option<Vector2>,
    pub cooldown: f32,
    pub dead: Option<f32>,
    /// Участок стены: поворот вокруг вертикали (рад), растяжка вдоль стены (диагональ — √2), опора.
    pub rot: f32,
    pub stretch: f32,
    pub post: bool,
}

impl Building {
    pub fn alive(&self) -> bool {
        self.dead.is_none()
    }

    pub fn done(&self) -> bool {
        self.built >= 1.0
    }

    pub fn center(&self, cell: f32) -> Vector2 {
        let s = self.def.size as f32;
        Vector2::new((self.cell.0 as f32 + s / 2.0) * cell, (self.cell.1 as f32 + s / 2.0) * cell)
    }

    pub fn rect(&self) -> (i32, i32, i32) {
        (self.cell.0, self.cell.1, self.def.size)
    }
}

pub struct Player {
    pub name: String,
    pub faction: Faction,
    pub res: Cost,
    pub pop_cap: i32,
    pub pop_used: i32,
    pub alive: bool,
    pub is_ai: bool,
    pub difficulty: Difficulty,
    /// Поведение ИИ: классика, защитник, нападающий.
    pub behavior: crate::profile::Behavior,
    pub start: Vector2,
    pub upkeep: f32,
    pub stats_gathered: i32,
    /// Сколько добыто каждого ресурса (для отчётов и баланса).
    pub gathered: Cost,
    /// Убито чужих юнитов и потеряно своих.
    pub kills: u32,
    pub losses: u32,
    /// Кого сейчас собирается бить ИИ этого игрока (чтобы ИИ не нападали все на одного).
    pub ai_target: Option<usize>,
    /// Команда (1..4): союзники не бьют друг друга, видят общую карту и побеждают вместе.
    pub team: u8,
    /// Когда игрок последний раз наносил или получал урон (для боевой музыки).
    pub last_combat: f32,
}

impl Player {
    pub fn pop_free(&self) -> i32 {
        self.pop_cap - self.pop_used
    }

    /// Можно ли заплатить: еда не должна упасть до нуля (это поражение, GDD §3).
    pub fn can_pay(&self, c: &Cost) -> bool {
        let mut need = *c;
        if need.food > 0 {
            need.food += 1;
        }
        self.res.covers(&need)
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    UnitSpawned(usize),
    UnitRemoved(usize),
    BuildingPlaced(usize),
    BuildingRemoved(usize),
    NodeDepleted(usize),
    AnimalKilled(usize),
    Message(String),
    Defeated(usize),
    Victory(usize),
}

const BLD_FLAG: u32 = 0x4000_0000;
/// Размер клетки в метрах (все карты).
pub const CELL_M: f32 = 2.0;

pub struct World {
    /// Правила режима партии (режимы из модов; по умолчанию — обычные).
    pub mode: rules::ModeRules,
    pub grid: Grid,
    pub ground: Rc<Heightmap>,
    pub map_m: f32,
    pub players: Vec<Player>,
    pub units: Vec<Option<Unit>>,
    pub buildings: Vec<Option<Building>>,
    pub nodes: Vec<ResNode>,
    pub events: Vec<Event>,
    pub rng: Rng,
    pub time: f32,
    /// До какой секунды матча действует перемирие (0 — нет): пока оно идёт, никто не атакует чужих.
    pub truce_end: f32,
    /// Сообщение о конце перемирия уже выведено.
    truce_told: bool,
    pub over: bool,
    /// Стартовые места карты (x, z): это знают все, а кто где стоит — только тот, кто разведал.
    pub spots: Vec<Vector2>,
    /// Туман войны в этом матче (выключен — все, и ИИ тоже, видят всю карту).
    pub fog: bool,
    /// Снаряды в полёте.
    pub shots: Vec<Shot>,
    shot_seq: u64,
}

#[derive(Clone, Copy, Debug)]
pub enum Blocker {
    Node(usize),
    Building(usize),
}

impl World {
    pub fn new(map: &MapData, ground: Rc<Heightmap>, seed: u64) -> Self {
        let n = map.size[0] as i32;
        let mut grid = Grid::new(n, map.cell_size, &ground, |x, z| map.lava_at(x, z));
        let mut rng = Rng::new(seed);
        let mut nodes = vec![];
        for (k, e) in map.entities.iter().enumerate() {
            let kind = match e.kind.as_str() {
                "tree" => NodeKind::Tree,
                "mountain" => NodeKind::Mountain { deposit: rng.f() < rules::DEPOSIT_CHANCE },
                "bush" => NodeKind::Bush,
                "animal" => NodeKind::Animal,
                "fish" => NodeKind::Fish,
                _ => continue,
            };
            let size = e.size[0];
            let amount = match kind {
                NodeKind::Tree => rules::TREE_WOOD,
                NodeKind::Mountain { .. } => rules::MOUNTAIN_PER_CELL * size * size,
                NodeKind::Bush => rules::BUSH_FOOD,
                NodeKind::Animal => rules::ANIMAL_FOOD,
                NodeKind::Fish => rules::FISH_FOOD,
            };
            let id = nodes.len();
            // животные ходят и клетку не занимают; рыба занимает клетку воды
            if kind != NodeKind::Animal {
                for j in e.cell[1]..e.cell[1] + size {
                    for i in e.cell[0]..e.cell[0] + size {
                        grid.set_block((i, j), Some(id as u32));
                    }
                }
            }
            nodes.push(ResNode {
                kind,
                cell: (e.cell[0], e.cell[1]),
                size,
                amount,
                pos: Vector2::new(e.pos[0], e.pos[2]),
                entity: k,
                shape: None,
            });
        }
        Self {
            grid,
            ground,
            map_m: n as f32 * map.cell_size,
            players: vec![],
            units: vec![],
            buildings: vec![],
            nodes,
            events: vec![],
            rng,
            time: 0.0,
            truce_end: 0.0,
            mode: rules::ModeRules::default(),
            truce_told: false,
            over: false,
            spots: map.starts.iter().map(|s| Vector2::new(s.pos[0], s.pos[2])).collect(),
            fog: true,
            shots: vec![],
            shot_seq: 0,
        }
    }

    pub fn cell(&self) -> f32 {
        self.grid.cell
    }

    pub fn height(&self, p: Vector2) -> f32 {
        self.ground.height_at(p.x, p.y)
    }

    pub fn blocker(&self, c: Cell) -> Option<Blocker> {
        self.grid.blocker(c).map(|b| if b & BLD_FLAG != 0 { Blocker::Building((b & !BLD_FLAG) as usize) } else { Blocker::Node(b as usize) })
    }

    pub fn unit(&self, id: usize) -> Option<&Unit> {
        self.units.get(id).and_then(|u| u.as_ref()).filter(|u| u.alive())
    }

    pub fn building(&self, id: usize) -> Option<&Building> {
        self.buildings.get(id).and_then(|b| b.as_ref()).filter(|b| b.alive())
    }

    /// Враги ли игроки a и b (разные команды). Во время перемирия — не враги для боя (см. `enemies`).
    pub fn at_war(&self, a: usize, b: usize) -> bool {
        a != b && self.players[a].team != self.players[b].team
    }

    /// Идёт ли перемирие.
    pub fn truce_on(&self) -> bool {
        self.time < self.truce_end
    }

    /// Можно ли атаковать игрока b игроку a: враги и перемирие не идёт. Все бои и выбор целей — через это.
    pub fn enemies(&self, a: usize, b: usize) -> bool {
        self.at_war(a, b) && !self.truce_on()
    }

    /// Свои или союзники.
    pub fn allied(&self, a: usize, b: usize) -> bool {
        !self.enemies(a, b)
    }

    pub fn message(&mut self, owner: usize, text: &str) {
        if owner == 0 {
            self.events.push(Event::Message(text.to_string()));
        }
    }

    // ------------------------------------------------------------------ создание
    pub fn add_player(&mut self, name: String, faction: Faction, is_ai: bool, difficulty: Difficulty, start: Vector2) -> usize {
        self.players.push(Player {
            name,
            faction,
            res: self.mode.start_resources.unwrap_or(rules::START_RESOURCES),
            pop_cap: 0,
            pop_used: 0,
            alive: true,
            is_ai,
            difficulty,
            behavior: crate::profile::Behavior::Classic,
            start,
            upkeep: 0.0,
            stats_gathered: 0,
            gathered: Cost::default(),
            kills: 0,
            losses: 0,
            ai_target: None,
            team: self.players.len() as u8 + 1,
            last_combat: -1000.0,
        });
        self.players.len() - 1
    }

    /// Стартовые здание и добытчики игрока: центр города на клетке старта.
    /// Ещё `need` стартовых мест для партий больше, чем стартов у карты (до 12 игроков): точки по сетке 24 м,
    /// выбираются по очереди самые далёкие от уже выбранных, на ровной суше, с лесом и камнем поблизости.
    /// Вокруг выбранной точки вырубается всё в 10 м, чтобы встал центр города. Точки дописываются и в `spots`.
    pub fn extra_starts(&mut self, need: usize) -> Vec<Vector2> {
        let m = self.map_m;
        let margin = 70.0;
        let step = 24.0;
        let cell = self.grid.cell;
        // кандидаты: вся «пятёрка» точек диска (центр + 8 направлений на 14 м) — суша; чем меньше занятых клеток вокруг и чем больше ресурсов рядом, тем лучше
        let mut cands: Vec<(Vector2, f32)> = vec![];
        let mut y = margin;
        while y < m - margin {
            let mut x = margin;
            while x < m - margin {
                let p = Vector2::new(x, y);
                let mut dry = self.grid.is_land(self.grid.cell_of(p));
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    dry &= self.grid.is_land(self.grid.cell_of(p + Vector2::new(a.cos(), a.sin()) * 14.0));
                }
                if dry {
                    let c = self.grid.cell_of(p);
                    let r = (11.0 / cell) as i32;
                    let mut blocked = 0;
                    for dj in -r..=r {
                        for di in -r..=r {
                            if self.grid.blocker((c.0 + di, c.1 + dj)).is_some() {
                                blocked += 1;
                            }
                        }
                    }
                    let near = self
                        .nodes
                        .iter()
                        .filter(|n| n.alive() && !matches!(n.kind, NodeKind::Fish) && n.pos.distance_to(p) < 50.0)
                        .count()
                        .min(40);
                    cands.push((p, near as f32 * 0.8 - blocked as f32 * 0.25));
                }
                x += step;
            }
            y += step;
        }
        let mut chosen: Vec<Vector2> = self.spots.clone();
        let mut added = vec![];
        for _ in 0..need {
            let best = cands
                .iter()
                .map(|&(p, q)| (chosen.iter().map(|s| s.distance_to(p)).fold(f32::MAX, f32::min), p, q))
                .filter(|&(d, _, _)| d >= 70.0)
                .max_by(|a, b| (a.0.min(180.0) + a.2).total_cmp(&(b.0.min(180.0) + b.2)));
            let Some((_, p, _)) = best else { break };
            chosen.push(p);
            added.push(p);
        }
        for &p in &added {
            self.clear_area(p, 10.0);
        }
        self.spots.extend(added.iter().copied());
        added
    }

    /// Убирает ресурсы на суше в радиусе (деревья, кусты, горы, зверей): место под стартовую базу.
    pub fn clear_area(&mut self, at: Vector2, radius: f32) {
        for n in 0..self.nodes.len() {
            let node = &self.nodes[n];
            if node.alive() && !matches!(node.kind, NodeKind::Fish) && node.pos.distance_to(at) <= radius + node.size as f32 * self.grid.cell * 0.5 {
                self.nodes[n].amount = 0;
                self.deplete(n);
            }
        }
    }

    pub fn setup_start(&mut self, p: usize) {
        let f = self.players[p].faction;
        let st = self.grid.cell_of(self.players[p].start);
        let tc = rules::building(f, BKind::TownCenter).expect("у фракции есть центр города");
        let b = self.place_building(p, tc, (st.0 - 2, st.1 - 2), true).expect("старт свободен");
        let center = self.buildings[b].as_ref().unwrap().center(self.cell());
        let workers = self.mode.start_workers.unwrap_or(rules::START_WORKERS);
        for k in 0..workers {
            let a = k as f32 * 1.57 + 0.4;
            let pos = center + Vector2::new(a.cos(), a.sin()) * 7.0;
            self.spawn_unit(p, rules::worker(f), pos);
        }
        // стартовое войско режима (юниты, которых у фракции нет, пропускаются)
        let mut k = 0;
        let extra: Vec<(String, usize)> = self.mode.start_units.iter().map(|(id, n)| (id.clone(), *n)).collect();
        for (id, n) in extra {
            let Some(def) = rules::unit_by_id(f, &id) else { continue };
            for _ in 0..n.min(200) {
                let a = k as f32 * 0.7 + 0.2;
                let r = 10.0 + (k / 9) as f32 * 2.5;
                self.spawn_unit(p, def, center + Vector2::new(a.cos(), a.sin()) * r);
                // стартовое войско занимает население, как нанятое (при гибели место освобождается)
                self.players[p].pop_used += def.pop;
                k += 1;
            }
        }
    }

    /// Население от центра города и дома, лимит домов (режим может менять).
    fn tc_pop(&self) -> i32 {
        self.mode.town_center_pop.unwrap_or(rules::TOWN_CENTER_POP)
    }

    fn house_pop(&self) -> i32 {
        self.mode.house_pop.unwrap_or(rules::HOUSE_POP)
    }

    pub fn spawn_unit(&mut self, owner: usize, def: &'static UnitDef, near: Vector2) -> usize {
        let ship = def.kind.is_ship();
        let c = self.grid.nearest_free(self.grid.cell_of(near), ship, 12).unwrap_or(self.grid.cell_of(near));
        let pos = if self.grid.cell_of(near) == c { near } else { self.grid.center(c) };
        let u = Unit {
            def,
            owner,
            pos,
            hp: def.hp as f32,
            order: Order::Idle,
            path: vec![],
            path_goal: None,
            repath: 0.0,
            carry: None,
            work: 0.0,
            cooldown: 0.0,
            facing: 0.0,
            dead: None,
            anim: "idle",
            scan: self.rng.f(),
            resume: None,
            queue: vec![],
            flee_t: 0.0,
            vel: Vector2::ZERO,
            prev_pos: pos,
            chase_t: 0.0,
            stun: 0.0,
            swings: 0,
            lock: 0.0,
            fail: 0,
            slot: None,
            aboard: None,
            cargo: vec![],
            drop: None,
            goal: None,
            last_hit: None,
            watch_pos: pos,
            watch_t: 0.0,
        };
        let id = self.units.iter().position(|s| s.is_none()).unwrap_or_else(|| {
            self.units.push(None);
            self.units.len() - 1
        });
        self.units[id] = Some(u);
        self.events.push(Event::UnitSpawned(id));
        id
    }

    /// Проверка места под здание: суша, клетки свободны. Порт — поперёк кромки воды: ни одной клетки суши,
    /// хотя бы половина клеток — вода для кораблей, а рядом (в клетку) есть суша, откуда его строят.
    pub fn can_place(&self, def: &BuildingDef, at: Cell) -> bool {
        let s = def.size;
        let mut water = 0;
        for j in at.1..at.1 + s {
            for i in at.0..at.0 + s {
                let c = (i, j);
                if self.grid.blocker(c).is_some() || !(0..self.grid.n).contains(&i) || !(0..self.grid.n).contains(&j) {
                    return false;
                }
                if def.kind == BKind::Port {
                    if self.grid.is_land(c) {
                        return false;
                    }
                    water += self.grid.is_water(c) as i32;
                } else if !self.grid.is_land(c) {
                    return false;
                }
            }
        }
        if def.kind == BKind::Port {
            if water * 2 < s * s {
                return false;
            }
            let mut shore = false;
            for j in at.1 - 1..=at.1 + s {
                for i in at.0 - 1..=at.0 + s {
                    shore |= self.grid.is_land((i, j)) && self.grid.blocker((i, j)).is_none();
                }
            }
            return shore;
        }
        true
    }
    /// Ставит здание (не достроенное, если `done == false`). Деньги и население списывает вызывающий.
    pub fn place_building(&mut self, owner: usize, def: &'static BuildingDef, at: Cell, done: bool) -> Option<usize> {
        if !self.can_place(def, at) {
            return None;
        }
        let id = self.buildings.iter().position(|s| s.is_none()).unwrap_or_else(|| {
            self.buildings.push(None);
            self.buildings.len() - 1
        });
        if def.kind != BKind::Farm {
            for j in at.1..at.1 + def.size {
                for i in at.0..at.0 + def.size {
                    self.grid.set_block((i, j), Some(id as u32 | BLD_FLAG));
                }
            }
        }
        self.buildings[id] = Some(Building {
            def,
            owner,
            cell: at,
            hp: if done { def.hp as f32 } else { def.hp as f32 * 0.1 },
            built: if done { 1.0 } else { 0.0 },
            queue: vec![],
            train: 0.0,
            rally: None,
            cooldown: 0.0,
            dead: None,
            rot: 0.0,
            stretch: 1.0,
            post: false,
        });
        if def.kind == BKind::Gate {
            self.grid.set_gate(at, Some(owner));
        }
        self.players[owner].pop_used += def.pop;
        if done {
            self.finish_building(id);
        }
        self.events.push(Event::BuildingPlaced(id));
        Some(id)
    }

    fn finish_building(&mut self, id: usize) {
        let (tc_pop, house_pop) = (self.tc_pop(), self.house_pop());
        let b = self.buildings[id].as_mut().unwrap();
        b.built = 1.0;
        let (owner, kind) = (b.owner, b.def.kind);
        match kind {
            BKind::TownCenter => self.players[owner].pop_cap += tc_pop,
            BKind::House => self.players[owner].pop_cap += house_pop,
            _ => {}
        }
    }

    pub fn count_buildings(&self, owner: usize, kind: BKind) -> usize {
        self.buildings.iter().flatten().filter(|b| b.alive() && b.owner == owner && b.def.kind == kind).count()
    }

    /// Игрок заказывает здание: проверка денег, населения, лимита домов.
    pub fn order_building(&mut self, owner: usize, kind: BKind, at: Cell) -> Result<usize, &'static str> {
        let f = self.players[owner].faction;
        let def = rules::building(f, kind).ok_or("Этой фракции здание недоступно")?;
        if kind == BKind::House && self.count_buildings(owner, BKind::House) >= self.mode.max_houses.unwrap_or(rules::MAX_HOUSES) {
            return Err("Больше 20 домов строить нельзя");
        }
        if !self.players[owner].can_pay(&def.cost) {
            return Err("Недостаточно ресурсов");
        }
        if self.players[owner].pop_free() < def.pop {
            return Err("Не хватает населения: постройте дом");
        }
        if !self.can_place(def, at) {
            return Err(if kind == BKind::Port { "Порт строится на воде у берега" } else { "Здесь строить нельзя" });
        }
        self.players[owner].res.sub(&def.cost);
        Ok(self.place_building(owner, def, at, false).unwrap())
    }

    /// Клетки стены от `from` до `to`: (клетка, поворот, растяжка). Линия под любым углом.
    pub fn wall_line(from: Cell, to: Cell) -> Vec<(Cell, f32, f32)> {
        let (di, dj) = (to.0 - from.0, to.1 - from.1);
        let n = di.abs().max(dj.abs()).min(60);
        if n == 0 {
            return vec![(from, 0.0, 1.0)];
        }
        let rot = (-(dj as f32)).atan2(di as f32);
        let stretch = ((di * di + dj * dj) as f32).sqrt() / n as f32;
        (0..=n)
            .map(|k| {
                let t = k as f32 / n as f32;
                ((from.0 + (di as f32 * t).round() as i32, from.1 + (dj as f32 * t).round() as i32), rot, stretch)
            })
            .collect()
    }

    /// Растянутая стена: участки по линии, опоры на концах. Платит за каждый участок, пока хватает ресурсов;
    /// занятые клетки пропускает.
    pub fn order_wall(&mut self, owner: usize, from: Cell, to: Cell) -> Result<Vec<usize>, &'static str> {
        self.order_wall_gate(owner, from, to, false, usize::MAX)
    }

    /// Стена по линии; `gate` — посередине (или рядом, если там занято) сразу ворота: так ИИ не запирает своих,
    /// пока стена строится.
    pub fn order_wall_gate(&mut self, owner: usize, from: Cell, to: Cell, gate: bool, max_new: usize) -> Result<Vec<usize>, &'static str> {
        let f = self.players[owner].faction;
        let def = rules::building(f, BKind::Wall).ok_or("Этой фракции стены недоступны")?;
        let gate_def = if gate { rules::building(f, BKind::Gate) } else { None };
        let line = Self::wall_line(from, to);
        let last = line.len() - 1;
        // место ворот: середина, а если там занято — ближайшая свободная клетка рядом (не столб на конце)
        let gate_at = gate_def.and_then(|g| {
            let mid = line.len() / 2;
            [0i32, 1, -1, 2, -2, 3, -3]
                .iter()
                .map(|o| mid as i32 + o)
                .filter(|&k| k > 0 && (k as usize) < last)
                .find(|&k| self.can_place(g, line[k as usize].0))
                .map(|k| k as usize)
        });
        let mut placed = vec![];
        for (k, (c, rot, stretch)) in line.into_iter().enumerate() {
            let is_gate = gate_at == Some(k);
            let d = if is_gate { gate_def.unwrap() } else { def };
            if !self.can_place(d, c) {
                continue;
            }
            if placed.len() >= max_new {
                break;
            }
            if !self.players[owner].can_pay(&d.cost) {
                if placed.is_empty() {
                    return Err("Недостаточно ресурсов");
                }
                break;
            }
            self.players[owner].res.sub(&d.cost);
            let id = self.place_building(owner, d, c, false).unwrap();
            let b = self.buildings[id].as_mut().unwrap();
            b.rot = rot;
            b.stretch = stretch;
            b.post = !is_gate && (k == 0 || k == last);
            placed.push(id);
        }
        if placed.is_empty() {
            return Err("Здесь строить нельзя");
        }
        Ok(placed)
    }

    /// Готовый участок стены становится воротами (свои проходят, чужие — нет).
    pub fn make_gate(&mut self, b: usize) -> Result<usize, &'static str> {
        let bd = self.building(b).ok_or("нет стены")?;
        if bd.def.kind != BKind::Wall || bd.post || !bd.done() {
            return Err("Ворота ставятся на готовый участок стены");
        }
        let (owner, cell, rot) = (bd.owner, bd.cell, bd.rot);
        let f = self.players[owner].faction;
        let def = rules::building(f, BKind::Gate).ok_or("Этой фракции ворота недоступны")?;
        if !self.players[owner].can_pay(&def.cost) {
            return Err("Недостаточно ресурсов");
        }
        self.players[owner].res.sub(&def.cost);
        self.grid.set_block(cell, None);
        self.buildings[b] = None;
        self.events.push(Event::BuildingRemoved(b));
        let id = self.place_building(owner, def, cell, true).ok_or("Здесь строить нельзя")?;
        self.buildings[id].as_mut().unwrap().rot = rot;
        Ok(id)
    }

    pub fn order_train(&mut self, b: usize, def: &'static UnitDef) -> Result<(), &'static str> {
        let owner = self.buildings[b].as_ref().ok_or("нет здания")?.owner;
        if !self.buildings[b].as_ref().unwrap().done() {
            return Err("Здание ещё строится");
        }
        if self.buildings[b].as_ref().unwrap().queue.len() >= 5 {
            return Err("Очередь заполнена");
        }
        if !self.players[owner].can_pay(&def.cost) {
            return Err("Недостаточно ресурсов");
        }
        if self.players[owner].pop_free() < def.pop {
            return Err("Не хватает населения: постройте дом");
        }
        self.players[owner].res.sub(&def.cost);
        self.players[owner].pop_used += def.pop;
        self.buildings[b].as_mut().unwrap().queue.push(def);
        Ok(())
    }

    pub fn cancel_train(&mut self, b: usize) {
        let Some(bd) = self.buildings[b].as_mut() else { return };
        if let Some(def) = bd.queue.pop() {
            let owner = bd.owner;
            if bd.queue.is_empty() {
                bd.train = 0.0;
            }
            self.players[owner].res.add(&def.cost);
            self.players[owner].pop_used -= def.pop;
        }
    }

    // ------------------------------------------------------------------ приказы
    /// Новый приказ взамен прежних (очередь «потом» сбрасывается).
    pub fn command(&mut self, id: usize, order: Order) {
        if let Some(u) = self.units[id].as_mut() {
            u.queue.clear();
        }
        self.issue(id, order);
    }

    /// Приказ «потом» (Shift): юнит без дела выполняет его сразу, занятый — когда закончит текущий и всё,
    /// что было в очереди раньше.
    pub fn queue_order(&mut self, id: usize, order: Order) {
        let Some(u) = self.units[id].as_mut() else { return };
        if u.order == Order::Idle && u.queue.is_empty() {
            self.issue(id, order);
        } else if u.queue.len() < 12 {
            u.queue.push(order);
        }
    }

    /// Начать приказ (очередь не трогает).
    fn issue(&mut self, id: usize, order: Order) {
        let Some(u) = self.units[id].as_mut() else { return };
        u.slot = None;
        let (owner, pos, ship) = (u.owner, u.pos, u.ship());
        let order = match order {
            // у ресурса ограниченное число мест: лишних — к соседнему такому же
            Order::Gather(n) if self.node_users(n, id) >= self.node_cap(n) => {
                match self.free_node_near(n, pos, ship, id) {
                    Some(m) => Order::Gather(m),
                    None => Order::Gather(n),
                }
            }
            // на ферме работает один крестьянин
            Order::Farm(b) if self.farm_taken(b, id) => {
                self.message(owner, "На этой ферме уже работают");
                Order::Idle
            }
            o => o,
        };
        let u = self.units[id].as_mut().unwrap();
        u.order = order;
        u.fail = 0;
        u.path.clear();
        u.path_goal = None;
        u.work = 0.0;
        if let Order::Gather(n) = order {
            self.ensure_slot(id, n);
        }
    }

    // ------------------------------------------------------------------ места у ресурсов
    /// Сколько добытчиков помещается у ресурса.
    pub fn node_cap(&self, n: usize) -> usize {
        let node = &self.nodes[n];
        match node.kind {
            NodeKind::Tree | NodeKind::Bush | NodeKind::Fish => 2,
            NodeKind::Animal => 3,
            NodeKind::Mountain { .. } => (node.size as usize * 2).saturating_sub(2).max(4),
        }
    }

    pub fn node_users(&self, n: usize, except: usize) -> usize {
        self.units
            .iter()
            .enumerate()
            .filter(|(k, u)| *k != except && u.as_ref().is_some_and(|u| u.alive() && matches!(u.slot, Some((m, _)) if m == n)))
            .count()
    }

    fn farm_taken(&self, b: usize, except: usize) -> bool {
        self.units.iter().enumerate().any(|(k, u)| {
            k != except
                && u.as_ref().is_some_and(|u| {
                    u.alive() && (u.order == Order::Farm(b) || u.order == (Order::Return { node: None, farm: Some(b) }))
                })
        })
    }

    /// Ближайшая гора со свободным местом; `deposit` — только с залежью железа/обсидиана.
    pub fn nearest_mountain(&self, at: Vector2, radius: f32, deposit: bool) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (k, n) in self.nodes.iter().enumerate() {
            let NodeKind::Mountain { deposit: d } = n.kind else { continue };
            if !n.alive() || (deposit && !d) || self.node_users(k, usize::MAX) >= self.node_cap(k) {
                continue;
            }
            let dist = n.pos.distance_to(at);
            if dist <= radius && best.is_none_or(|(bd, _)| dist < bd) {
                best = Some((dist, k));
            }
        }
        best.map(|(_, k)| k)
    }

    /// Ближайший такой же ресурс со свободным местом (в радиусе 25 клеток).
    /// Дальше этого от центра ресурса добытчик работать не может (стоит у самого куста, ствола, камня, зверя).
    fn gather_reach(&self, n: usize, from: Vector2) -> f32 {
        let node = &self.nodes[n];
        match node.kind {
            NodeKind::Tree => 1.9,
            NodeKind::Bush => 2.0,
            NodeKind::Animal => 2.6,
            NodeKind::Fish => 4.8,
            NodeKind::Mountain { .. } => {
                let d = from - node.pos;
                let dir = if d.length() > 0.01 { d.normalized() } else { Vector2::new(1.0, 0.0) };
                self.rock_reach(n, dir) + 1.4
            }
        }
    }

    /// Другой такой же ресурс рядом со свободным местом (не `n`): куда уйти, если к `n` не подойти.
    fn other_node_near(&self, n: usize, at: Vector2, ship: bool, except: usize) -> Option<usize> {
        let kind = self.nodes[n].kind;
        let same = |k: NodeKind| match (k, kind) {
            (NodeKind::Mountain { .. }, NodeKind::Mountain { .. }) => true,
            (a, b) => a == b,
        };
        let mut best: Option<(f32, usize)> = None;
        for (k, node) in self.nodes.iter().enumerate() {
            if k == n || !node.alive() || !same(node.kind) || (node.kind == NodeKind::Fish) != ship {
                continue;
            }
            let d = node.pos.distance_to(at);
            if d <= 25.0 * self.grid.cell && best.is_none_or(|(bd, _)| d < bd) && self.node_users(k, except) < self.node_cap(k) {
                best = Some((d, k));
            }
        }
        best.map(|(_, k)| k)
    }

    fn free_node_near(&self, n: usize, at: Vector2, ship: bool, except: usize) -> Option<usize> {
        let kind = self.nodes[n].kind;
        let same = |k: NodeKind| match (k, kind) {
            (NodeKind::Mountain { .. }, NodeKind::Mountain { .. }) => true,
            (a, b) => a == b,
        };
        let mut best: Option<(f32, usize)> = None;
        for (k, node) in self.nodes.iter().enumerate() {
            if !node.alive() || !same(node.kind) || (node.kind == NodeKind::Fish) != ship {
                continue;
            }
            let d = node.pos.distance_to(at);
            if d <= 25.0 * self.grid.cell && best.is_none_or(|(bd, _)| d < bd) && self.node_users(k, except) < self.node_cap(k) {
                best = Some((d, k));
            }
        }
        best.map(|(_, k)| k)
    }

    fn ensure_slot(&mut self, id: usize, n: usize) -> usize {
        if let Some((m, i)) = self.units[id].as_ref().and_then(|u| u.slot) {
            if m == n {
                return i;
            }
        }
        let cap = self.node_cap(n);
        let used: Vec<usize> = self
            .units
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != id)
            .filter_map(|(_, u)| u.as_ref().and_then(|u| u.slot).filter(|(m, _)| *m == n).map(|(_, i)| i))
            .collect();
        let i = (0..cap).find(|i| !used.contains(i)).unwrap_or(id % cap);
        if let Some(u) = self.units[id].as_mut() {
            u.slot = Some((n, i));
        }
        i
    }

    /// Контур горы из модели (в осях модели) с её поворотом (градусы) и масштабом → по направлениям мира.
    pub fn set_node_shape(&mut self, n: usize, local: &[f32], rot_deg: f32, scale: f32) {
        let m = local.len();
        if m == 0 {
            return;
        }
        let rot = rot_deg.to_radians();
        let shape = (0..m)
            .map(|i| {
                // мир = поворот модели на rot вокруг вертикали: направление мира θ — это φ = θ + rot у модели
                let phi = (i as f32 / m as f32) * std::f32::consts::TAU + rot;
                let x = (phi / std::f32::consts::TAU).rem_euclid(1.0) * m as f32;
                let (k, f) = (x.floor() as usize % m, x.fract());
                (local[k] * (1.0 - f) + local[(k + 1) % m] * f) * scale
            })
            .collect();
        self.nodes[n].shape = Some(shape);
    }

    /// Дальность камня горы от её центра в направлении `dir` (мир).
    pub fn rock_reach(&self, n: usize, dir: Vector2) -> f32 {
        let node = &self.nodes[n];
        match &node.shape {
            Some(s) => {
                let m = s.len();
                let x = (dir.y.atan2(dir.x) / std::f32::consts::TAU).rem_euclid(1.0) * m as f32;
                let (k, f) = (x.floor() as usize % m, x.fract());
                s[k] * (1.0 - f) + s[(k + 1) % m] * f
            }
            None => node.size as f32 * self.grid.cell / 2.0 * 0.85,
        }
    }

    /// Точка, где стоит добытчик с местом `idx`: вплотную к ресурсу, места разнесены по кругу.
    fn work_spot(&self, n: usize, idx: usize) -> Vector2 {
        let node = &self.nodes[n];
        let cap = self.node_cap(n) as f32;
        let ship = node.kind == NodeKind::Fish;
        let base = n as f32 * 1.37;
        for t in 0..10 {
            let off = if t % 2 == 0 { t as f32 * 0.17 } else { -(t as f32) * 0.17 };
            let a = base + std::f32::consts::TAU * idx as f32 / cap + off;
            let dir = Vector2::new(a.cos(), a.sin());
            let p = match node.kind {
                // у горы — вплотную к камню по контуру модели (а не к краю квадрата клеток)
                NodeKind::Mountain { .. } => node.pos + dir * (self.rock_reach(n, dir) + 0.45),
                NodeKind::Tree => node.pos + dir * 0.95,
                NodeKind::Bush => node.pos + dir * 1.05,
                NodeKind::Animal => node.pos + dir * 1.3,
                NodeKind::Fish => node.pos + dir * 3.2,
            };
            let c = self.grid.cell_of(p);
            if self.grid.passable(c, ship) || self.grid.blocker(c) == Some(n as u32) {
                return p;
            }
        }
        let c = self.grid.nearest_free(self.grid.cell_of(node.pos), ship, 3).unwrap_or(node.cell);
        self.grid.center(c)
    }

    /// Подойти к точке вплотную: издалека по пути A*, последние метры — по прямой
    /// (в том числе в клетку самого ресурса `allow`, если точка там). true — на месте.
    fn approach(&mut self, id: usize, spot: Vector2, allow: Option<u32>, dt: f32) -> bool {
        let (pos, speed, ship) = {
            let u = self.units[id].as_ref().unwrap();
            (u.pos, u.def.speed_mps(self.map_m) * self.mode.speed, u.ship())
        };
        let d = spot - pos;
        let dist = d.length();
        if dist <= 0.15 {
            return true;
        }
        let cell = self.grid.cell;
        let who = self.units[id].as_ref().unwrap().owner as i32;
        // по прямой — только если до точки ничего не мешает (стена, здание); иначе путь A* (он знает про ворота)
        let clear = self.grid.segment_clear(pos, spot, ship, who, allow);
        if dist > 2.5 * cell || !clear {
            let c = self.grid.cell_of(spot);
            let reach = if self.grid.passable_for(c, ship, who) { 0 } else { 1 };
            if !self.walk(id, (c.0, c.1, 1), reach, dt) {
                return false;
            }
            if !self.grid.segment_clear(self.units[id].as_ref().unwrap().pos, spot, ship, who, allow) {
                // дошли до клетки рядом, а прямой всё нет (ресурс за стеной): работаем отсюда
                return true;
            }
        }
        let step = (speed * dt).min(dist);
        let np = pos + d / dist * step;
        let nc = self.grid.cell_of(np);
        let free = self.grid.passable_for(nc, ship, who) || nc == self.grid.cell_of(pos) || (allow.is_some() && self.grid.blocker(nc) == allow);
        let u = self.units[id].as_mut().unwrap();
        if free {
            u.pos = np;
            u.facing = d.x.atan2(d.y);
            u.anim = "walk";
            u.path.clear();
            false
        } else {
            dist < cell
        }
    }

    /// Подойти к транспорту и подняться на борт. Пассажиров не больше `TRANSPORT_CAPACITY`.
    fn do_board(&mut self, id: usize, s: usize, dt: f32) {
        let ship = self
            .units
            .get(s)
            .and_then(|u| u.as_ref())
            .filter(|u| u.alive() && u.def.kind == Kind::Transport)
            .map(|u| (u.pos, u.cargo.len()));
        let Some((sp, load)) = ship else {
            self.units[id].as_mut().unwrap().order = Order::Idle;
            return;
        };
        if load >= rules::TRANSPORT_CAPACITY {
            self.units[id].as_mut().unwrap().order = Order::Idle;
            return;
        }
        if self.units[id].as_ref().unwrap().pos.distance_to(sp) > BOARD_REACH {
            // ещё далеко: идём на ближайший сухой берег у корабля (пехота не лезет в воду); дошли — проверяем расстояние
            let shore = self.grid.nearest_free(self.grid.cell_of(sp), false, 6).map(|c| self.grid.center(c)).unwrap_or(sp);
            if !self.approach(id, shore, None, dt) {
                return;
            }
            if self.units[id].as_ref().unwrap().pos.distance_to(sp) > BOARD_REACH {
                self.units[id].as_mut().unwrap().order = Order::Idle;
                return;
            }
        }
        self.units[s].as_mut().unwrap().cargo.push(id);
        let u = self.units[id].as_mut().unwrap();
        u.aboard = Some(s);
        u.order = Order::Idle;
        u.path.clear();
        u.path_goal = None;
        u.anim = "idle";
        u.pos = sp;
    }

    /// Высадить всех пассажиров транспорта `s` на суше рядом с ним.
    pub fn unload_all(&mut self, s: usize) {
        let Some(sp) = self.units[s].as_ref().map(|u| u.pos) else { return };
        let cargo = std::mem::take(&mut self.units[s].as_mut().unwrap().cargo);
        let land = self.grid.nearest_free(self.grid.cell_of(sp), false, 10).unwrap_or(self.grid.cell_of(sp));
        let at = self.grid.center(land);
        for k in cargo {
            if let Some(u) = self.units[k].as_mut() {
                u.aboard = None;
                u.pos = at;
                u.prev_pos = at;
                u.order = Order::Idle;
                u.path.clear();
                u.path_goal = None;
                u.anim = "idle";
            }
        }
    }

    /// Высадить пассажиров всех транспортов (перед сохранением: в файл юниты в трюме не записываются).
    pub fn unload_everything(&mut self) {
        for k in 0..self.units.len() {
            if self.units[k].as_ref().is_some_and(|u| !u.cargo.is_empty()) {
                self.unload_all(k);
            }
        }
    }

    /// Точка у стены здания (прямоугольник i, j, size) со стороны `from`, на полметра снаружи.
    /// Расстояние от точки до квадрата здания (0 — внутри).
    fn rect_gap(&self, rect: (i32, i32, i32), p: Vector2) -> f32 {
        let cell = self.grid.cell;
        let (i, j, s) = rect;
        let (x0, x1, z0, z1) = (i as f32 * cell, (i + s) as f32 * cell, j as f32 * cell, (j + s) as f32 * cell);
        let dx = (x0 - p.x).max(0.0).max(p.x - x1);
        let dz = (z0 - p.y).max(0.0).max(p.y - z1);
        (dx * dx + dz * dz).sqrt()
    }

    fn wall_spot(&self, rect: (i32, i32, i32), from: Vector2) -> Vector2 {
        let cell = self.grid.cell;
        let (i, j, s) = rect;
        let (x0, x1, z0, z1) = (i as f32 * cell, (i + s) as f32 * cell, j as f32 * cell, (j + s) as f32 * cell);
        let contact = Vector2::new(from.x.clamp(x0, x1), from.y.clamp(z0, z1));
        let out = from - contact;
        let dir = if out.length() < 0.01 {
            (from - Vector2::new((x0 + x1) / 2.0, (z0 + z1) / 2.0)).normalized()
        } else {
            out.normalized()
        };
        contact + dir * 0.6
    }

    // ------------------------------------------------------------------ шаг симуляции
    pub fn update(&mut self, dt: f32) {
        if self.over {
            return;
        }
        self.time += dt;
        for p in 0..self.players.len() {
            self.upkeep(p, dt);
        }
        for b in 0..self.buildings.len() {
            self.update_building(b, dt);
        }
        for u in 0..self.units.len() {
            self.update_unit(u, dt);
        }
        self.separate(dt);
        // скорость каждого юнита за этот шаг (по ней преследователь видит, что цель убегает)
        let inv = 1.0 / dt.max(1e-4);
        for u in self.units.iter_mut().flatten() {
            u.vel = (u.pos - u.prev_pos) * inv;
            u.prev_pos = u.pos;
        }
        self.update_shots(dt);
        self.check_end();
    }

    /// Выпустить снаряд: delay — сколько ещё идёт замах, launch — высота вылета над землёй.
    #[allow(clippy::too_many_arguments)]
    fn fire(&mut self, missile: Missile, owner: usize, from: Vector2, launch: f32, target: Target, aim: Vector2, hit: bool, raw: f32, dmg: Dmg, from_unit: Option<usize>, delay: f32) {
        let ground = |w: &World, p: Vector2| w.height(p).max(0.0);
        let mut to2 = aim;
        if !hit {
            // промах: мимо цели на 1.5–3 м
            let a = self.rng.f() * std::f32::consts::TAU;
            to2 += Vector2::new(a.cos(), a.sin()) * (1.5 + self.rng.f() * 1.5);
        }
        let hit_h = match target {
            Target::Unit(_) if hit => 1.0,
            Target::Building(_) if hit => 1.6,
            _ => 0.0,
        };
        let from3 = Vector3::new(from.x, ground(self, from) + launch, from.y);
        let to3 = Vector3::new(to2.x, ground(self, to2) + hit_h, to2.y);
        let (speed, arc) = missile.flight();
        let dist = from3.distance_to(to3);
        self.shot_seq += 1;
        self.shots.push(Shot {
            id: self.shot_seq,
            missile,
            owner,
            from: from3,
            to: to3,
            t: -delay,
            dur: (dist / speed).max(0.12),
            arc: dist * arc,
            target: hit.then_some(target),
            raw,
            dmg,
            from_unit,
            model: from_unit.and_then(|k| self.unit(k)).and_then(|u| u.def.shot_model),
        });
    }

    fn update_shots(&mut self, dt: f32) {
        let mut landed = vec![];
        for k in 0..self.shots.len() {
            let s = self.shots[k];
            // по юниту — точка попадания догоняет его (стрелу не обмануть шагом в сторону)
            let follow = match s.target {
                Some(Target::Unit(u)) => self.unit(u).filter(|u| u.alive()).map(|u| u.pos),
                _ => None,
            };
            let sh = &mut self.shots[k];
            if let Some(p) = follow {
                sh.to = Vector3::new(p.x, sh.to.y, p.y);
            }
            sh.t += dt;
            if sh.t >= sh.dur {
                landed.push(k);
            }
        }
        for &k in landed.iter().rev() {
            let s = self.shots.swap_remove(k);
            if let Some(t) = s.target {
                let alive = match t {
                    Target::Unit(u) => self.unit(u).is_some_and(|u| u.alive()),
                    Target::Building(b) => self.building(b).is_some_and(|b| b.alive()),
                };
                if alive {
                    let origin = Vector2::new(s.from.x, s.from.z);
                    // стрелок мог погибнуть, пока снаряд летел (его номер мог достаться другому)
                    let shooter = s.from_unit.filter(|&k| self.unit(k).is_some_and(|u| u.alive() && u.owner == s.owner));
                    self.damage(t, s.raw, s.dmg, s.owner, origin, shooter);
                }
            }
        }
    }

    fn upkeep(&mut self, p: usize, dt: f32) {
        let pl = &mut self.players[p];
        if !pl.alive {
            return;
        }
        if !self.mode.upkeep {
            return;
        }
        pl.upkeep += dt;
        if pl.upkeep >= rules::UPKEEP_PERIOD {
            pl.upkeep -= rules::UPKEEP_PERIOD;
            pl.res.food -= pl.pop_used;
            if pl.res.food <= 0 && self.mode.food_defeat {
                pl.res.food = 0;
                self.defeat(p, "Еда закончилась");
            }
        }
    }

    fn defeat(&mut self, p: usize, why: &str) {
        if !self.players[p].alive {
            return;
        }
        self.players[p].alive = false;
        let name = self.players[p].name.clone();
        self.events.push(Event::Message(format!("{name}: поражение ({why})")));
        self.events.push(Event::Defeated(p));
        // армия и постройки побеждённого рассыпаются
        for u in self.units.iter_mut().flatten() {
            if u.owner == p && u.alive() {
                u.hp = 0.0;
            }
        }
        for b in self.buildings.iter_mut().flatten() {
            if b.owner == p && b.alive() {
                b.hp = 0.0;
            }
        }
    }

    /// Игрок выбыл — поражение; живых врагов (других команд) не осталось — победа его команды.
    fn check_end(&mut self) {
        // перемирие — не конец игры: победа/поражение считаются по настоящей вражде
        let foes = (1..self.players.len()).any(|p| self.players[p].alive && self.at_war(0, p));
        if !self.truce_told && self.truce_end > 0.0 && self.time >= self.truce_end {
            self.truce_told = true;
            self.message(0, "Перемирие окончено — теперь все могут воевать!");
        }
        if !self.players[0].alive {
            self.over = true;
        } else if !foes {
            self.over = true;
            self.events.push(Event::Victory(0));
        }
    }

    fn update_building(&mut self, id: usize, dt: f32) {
        let (tc_pop, house_pop) = (self.tc_pop(), self.house_pop());
        let Some(b) = self.buildings[id].as_mut() else { return };
        if let Some(t) = b.dead.as_mut() {
            *t += dt;
            if *t > 4.0 {
                self.buildings[id] = None;
                self.events.push(Event::BuildingRemoved(id));
            }
            return;
        }
        if b.hp <= 0.0 {
            b.dead = Some(0.0);
            let (owner, kind, def, cell, built) = (b.owner, b.def.kind, b.def, b.cell, b.done());
            let queue: Vec<_> = b.queue.drain(..).collect();
            for j in cell.1..cell.1 + def.size {
                for i in cell.0..cell.0 + def.size {
                    if self.grid.blocker((i, j)) == Some(id as u32 | BLD_FLAG) {
                        self.grid.set_block((i, j), None);
                        self.grid.set_gate((i, j), None);
                    }
                }
            }
            let pl = &mut self.players[owner];
            pl.pop_used -= def.pop + queue.iter().map(|q| q.pop).sum::<i32>();
            if built {
                match kind {
                    BKind::TownCenter => pl.pop_cap -= tc_pop,
                    BKind::House => pl.pop_cap -= house_pop,
                    _ => {}
                }
            }
            if kind == BKind::TownCenter {
                self.defeat(owner, "центр города разрушен");
            }
            return;
        }
        if !b.done() {
            return;
        }
        // обучение
        if !b.queue.is_empty() {
            b.train += dt;
            if b.train * self.mode.train.max(0.01) >= rules::TRAIN_TIME {
                b.train = 0.0;
                let def = b.queue.remove(0);
                let (owner, center, rally) = (b.owner, b.center(self.grid.cell), b.rally);
                let spawn_at = center + Vector2::new(0.0, (b.def.size as f32 / 2.0 + 0.8) * self.grid.cell);
                let u = self.spawn_unit(owner, def, spawn_at);
                if let Some(r) = rally {
                    self.command(u, Order::Move(r));
                }
                self.message(owner, &format!("Готов: {}", def.title));
            }
        }
        // башня стреляет сама
        let b = self.buildings[id].as_mut().unwrap();
        if b.def.kind == BKind::Tower {
            b.cooldown -= dt;
            if b.cooldown <= 0.0 {
                let (owner, center) = (b.owner, b.center(self.grid.cell));
                if let Some(t) = self.nearest_enemy_unit(owner, center, rules::TOWER_RANGE * self.grid.cell) {
                    self.buildings[id].as_mut().unwrap().cooldown = rules::ATTACK_COOLDOWN;
                    let hit = self.rng.f() < rules::TOWER_ACCURACY;
                    let d = self.rng.range(rules::TOWER_DAMAGE.0, rules::TOWER_DAMAGE.1) as f32;
                    let aim = self.units[t].as_ref().unwrap().pos;
                    self.fire(Missile::Arrow, owner, center, 5.5, Target::Unit(t), aim, hit, d, Dmg::Pierce, None, 0.0);
                }
            }
        }
    }

    pub fn nearest_enemy_unit(&self, owner: usize, at: Vector2, radius: f32) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (k, u) in self.units.iter().enumerate() {
            let Some(u) = u else { continue };
            if !u.alive() || !self.enemies(u.owner, owner) || !self.players[u.owner].alive {
                continue;
            }
            let d = u.pos.distance_to(at);
            if d <= radius && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, k));
            }
        }
        best.map(|(_, k)| k)
    }

    fn nearest_enemy_building(&self, owner: usize, at: Vector2, radius: f32) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (k, b) in self.buildings.iter().enumerate() {
            let Some(b) = b else { continue };
            if !b.alive() || !self.enemies(b.owner, owner) {
                continue;
            }
            let d = b.center(self.grid.cell).distance_to(at);
            if d <= radius && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, k));
            }
        }
        best.map(|(_, k)| k)
    }

    pub fn target_pos(&self, t: Target) -> Option<(Vector2, f32)> {
        match t {
            Target::Unit(k) => self.unit(k).map(|u| (u.pos, 0.6)),
            Target::Building(k) => self.building(k).map(|b| (b.center(self.grid.cell), b.def.size as f32 * self.grid.cell / 2.0)),
        }
    }

    fn damage(&mut self, t: Target, raw: f32, dmg: Dmg, from_owner: usize, from: Vector2, from_unit: Option<usize>) {
        let raw = raw * self.mode.damage;
        // отметка боя у обеих сторон (боевая музыка)
        let victim = match t {
            Target::Unit(k) => self.units[k].as_ref().map(|u| u.owner),
            Target::Building(k) => self.buildings[k].as_ref().map(|b| b.owner),
        };
        let now = self.time;
        for p in [Some(from_owner), victim].into_iter().flatten() {
            if let Some(pl) = self.players.get_mut(p) {
                pl.last_combat = now;
            }
        }
        match t {
            Target::Unit(k) => {
                let cell = self.grid.cell;
                let building_center = |w: &World, b: usize| w.building(b).map(|b| b.center(cell));
                let Some(u) = self.units[k].as_ref() else { return };
                // ответный удар: военный, который стоит, идёт в атаку с ходу или рубит здание (кроме осадных
                // орудий), разворачивается на обидчика, а потом продолжает начатое
                let retaliate = from_unit.is_some()
                    && u.military()
                    && match u.order {
                        Order::Idle | Order::AttackMove(_) => true,
                        Order::Attack(Target::Building(_)) => u.def.kind != Kind::Siege,
                        _ => false,
                    };
                let goal = match u.order {
                    Order::AttackMove(g) => Some(g),
                    Order::Attack(Target::Building(b)) => building_center(self, b),
                    _ => u.goal,
                };
                let (owner, pos) = (u.owner, u.pos);
                let u = self.units[k].as_mut().unwrap();
                let armor = u.def.armor_vs(dmg);
                u.hp -= (raw * (1.0 - armor)).max(1.0);
                u.last_hit = Some(from_owner);
                if retaliate {
                    u.goal = goal;
                    u.order = Order::Attack(Target::Unit(from_unit.unwrap()));
                    u.path.clear();
                    u.path_goal = None;
                }
                // добытчики и рыбаки не дерутся — убегают к своим
                let flee = !u.military() && u.hp > 0.0;
                if flee {
                    self.start_flee(k, from);
                }
                // свои свободные военные рядом приходят на помощь
                let r = 9.0 * cell;
                for v in self.units.iter_mut().flatten() {
                    if v.alive() && v.owner == owner && v.military() && v.order == Order::Idle && v.pos.distance_to(pos) <= r {
                        v.scan = 0.0;
                    }
                }
            }
            Target::Building(k) => {
                let Some(b) = self.buildings[k].as_mut() else { return };
                b.hp -= (raw * (1.0 - rules::building_armor(dmg))).max(1.0);
            }
        }
    }

    fn bonus_applies(&self, vs: Versus, t: Target) -> bool {
        match t {
            Target::Building(_) => vs == Versus::Buildings,
            Target::Unit(k) => {
                let Some(u) = self.unit(k) else { return false };
                match vs {
                    Versus::Cavalry => u.def.kind == Kind::Cavalry,
                    Versus::Ranged => u.def.range > 0.0,
                    Versus::Infantry => matches!(u.def.kind, Kind::Infantry | Kind::Ranged),
                    Versus::MeleeInfantry => u.def.kind == Kind::Infantry,
                    _ => false,
                }
            }
        }
    }

    // ------------------------------------------------------------------ юниты
    fn update_unit(&mut self, id: usize, dt: f32) {
        // транспорт тонет — пассажиры высаживаются на берегу, а не гибнут вместе с ним
        if self.units[id].as_ref().is_some_and(|u| u.hp <= 0.0 && u.dead.is_none() && !u.cargo.is_empty()) {
            self.unload_all(id);
        }
        let Some(u) = self.units[id].as_mut() else { return };
        if let Some(t) = u.dead.as_mut() {
            *t += dt;
            u.anim = "death";
            if *t > 3.0 {
                self.units[id] = None;
                self.events.push(Event::UnitRemoved(id));
            }
            return;
        }
        // корабль в лаве горит и за пару секунд сгорает
        if u.ship() && u.hp > 0.0 && self.grid.is_lava(self.grid.cell_of(u.pos)) {
            u.hp -= u.def.hp as f32 * dt / rules::LAVA_BURN_SECONDS;
        }
        if u.hp <= 0.0 {
            u.dead = Some(0.0);
            let (owner, pop, killer) = (u.owner, u.def.pop, u.last_hit);
            self.players[owner].pop_used -= pop;
            self.players[owner].losses += 1;
            if let Some(k) = killer {
                self.players[k].kills += 1;
            }
            return;
        }
        u.cooldown -= dt;
        u.scan -= dt;
        u.lock -= dt;
        if u.stun > 0.0 {
            // оглушён: стоит на месте, пока не пройдёт
            u.stun -= dt;
            u.anim = "idle";
            return;
        }
        // застрял: идёт, а за секунду почти не сдвинулся — ищет путь заново и шагает в сторону
        u.watch_t += dt;
        if u.watch_t >= 1.0 {
            let moved = u.pos.distance_to(u.watch_pos);
            let walking = u.anim == "walk";
            u.watch_t = 0.0;
            u.watch_pos = u.pos;
            if walking && moved < 0.4 {
                u.path.clear();
                u.path_goal = None;
                let side = Vector2::new(u.facing.cos(), -u.facing.sin()) * if (id + self.time as usize) % 2 == 0 { 0.7 } else { -0.7 };
                let np = u.pos + side;
                let (ship, who) = (u.ship(), u.owner as i32);
                if self.grid.clear_disc(np, if ship { 1.5 } else { 0.45 }, ship, who, None) {
                    self.units[id].as_mut().unwrap().pos = np;
                }
            }
        }
        let u = self.units[id].as_mut().unwrap();
        // приказ выполнен — следующий из очереди «потом»
        if u.order == Order::Idle && !u.queue.is_empty() {
            let next = u.queue.remove(0);
            self.issue(id, next);
        }
        let u = self.units[id].as_mut().unwrap();
        let order = u.order;
        match order {
            Order::Idle => {
                let u = self.units[id].as_mut().unwrap();
                u.anim = "idle";
                if u.military() && u.scan <= 0.0 {
                    u.scan = 0.5;
                    if let Some(t) = self.pick_target(id, 8.0 * self.grid.cell) {
                        self.units[id].as_mut().unwrap().order = Order::Attack(t);
                    }
                }
            }
            Order::AttackMove(to) => self.do_attack_move(id, to, dt),
            Order::Move(to) => {
                let c = self.grid.cell_of(to);
                if self.walk(id, (c.0, c.1, 1), 0, dt) {
                    self.units[id].as_mut().unwrap().order = Order::Idle;
                    // транспорт пришёл на место — высаживает пассажиров
                    if !self.units[id].as_ref().unwrap().cargo.is_empty() {
                        self.unload_all(id);
                    }
                }
            }
            Order::Board(s) => self.do_board(id, s, dt),
            Order::Gather(n) => self.do_gather(id, n, dt),
            Order::Farm(b) => self.do_farm(id, b, dt),
            Order::Return { node, farm } => self.do_return(id, node, farm, dt),
            Order::Build(b) => self.do_build(id, b, dt),
            Order::Attack(t) => self.do_attack(id, t, dt),
            Order::Flee(to) => self.do_flee(id, to, dt),
        }
    }

    /// Идёт к прямоугольнику (i, j, size), расширенному на reach клеток. true — пришёл.
    fn walk(&mut self, id: usize, goal: (i32, i32, i32), reach: i32, dt: f32) -> bool {
        let cell = self.grid.cell;
        let speed = {
            let u = self.units[id].as_ref().unwrap();
            u.def.speed_mps(self.map_m) * self.mode.speed
        };
        let u = self.units[id].as_mut().unwrap();
        let here = self.grid.cell_of(u.pos);
        let (gi, gj, gs) = goal;
        let arrived = here.0 >= gi - reach && here.0 < gi + gs + reach && here.1 >= gj - reach && here.1 < gj + gs + reach;
        if arrived && (reach > 0 || u.path.is_empty()) {
            u.path.clear();
            return true;
        }
        let key = (gi, gj, gs, reach);
        u.repath -= dt;
        if u.path_goal != Some(key) || (u.path.is_empty() && u.repath <= 0.0) {
            u.path_goal = Some(key);
            u.repath = 1.0;
            let ship = u.ship();
            let from = here;
            let who = self.units[id].as_ref().unwrap().owner as i32;
            let path = self.grid.path(from, goal, reach, ship, who, 30000);
            let u = self.units[id].as_mut().unwrap();
            match path {
                Some(mut p) => {
                    if reach == 0 && gs == 1 {
                        if let Some(last) = p.last_mut() {
                            // точная точка назначения внутри клетки — только если путь до неё и правда дошёл;
                            // недостижимая цель (лава, вода, скала) — стоим в ближайшей доступной клетке,
                            // а не шагаем от берега по прямой в непроходимое
                            let target = Vector2::new((gi as f32 + 0.5) * cell, (gj as f32 + 0.5) * cell);
                            if self.grid.cell_of(*last) == (gi, gj) {
                                *last = target;
                            }
                        }
                    }
                    u.path = p;
                }
                None => {
                    u.path.clear();
                    return true;
                }
            }
            if u.path.is_empty() {
                return true;
            }
        }
        let u = self.units[id].as_mut().unwrap();
        let Some(&next) = u.path.first() else { return true };
        let d = next - u.pos;
        let step = speed * dt;
        if d.length() <= step.max(0.05) {
            u.pos = next;
            u.path.remove(0);
        } else {
            let dir = d.normalized();
            if !Self::steer(u, dir, dt) {
                return false;
            }
            u.pos += dir * step;
        }
        u.anim = "walk";
        false
    }

    /// Повернуть юнит по ходу движения. Пехота и конница поворачиваются сразу; осадная машина —
    /// медленно, а на крутом повороте (больше ~30°) сначала доворачивает на месте: false — пока не ехать.
    fn steer(u: &mut Unit, dir: Vector2, dt: f32) -> bool {
        let want = dir.x.atan2(dir.y);
        if u.def.kind != Kind::Siege {
            u.facing = want;
            return true;
        }
        let (yaw, left) = rules::turn_toward(u.facing, want, rules::SIEGE_TURN * dt);
        u.facing = yaw;
        if left > 0.5 {
            u.anim = "walk"; // колёса катятся, пока рама разворачивается
            u.watch_t = 0.0; // стоит, потому что поворачивает, а не застрял
            return false;
        }
        true
    }

    fn face(&mut self, id: usize, at: Vector2) {
        let u = self.units[id].as_mut().unwrap();
        let d = at - u.pos;
        if d.length() > 0.01 {
            u.facing = d.x.atan2(d.y);
        }
    }

    fn rate(&self, owner: usize) -> f32 {
        let p = &self.players[owner];
        if !p.is_ai {
            return 1.0;
        }
        match p.difficulty {
            Difficulty::Easy => 0.75,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.3,
        }
    }

    fn do_gather(&mut self, id: usize, n: usize, dt: f32) {
        let (owner, ship, carry) = {
            let u = self.units[id].as_ref().unwrap();
            (u.owner, u.ship(), u.carry)
        };
        if !self.nodes[n].alive() {
            // запас кончился: ближайший такой же ресурс со свободным местом, иначе — отнести груз
            let pos = self.units[id].as_ref().unwrap().pos;
            self.units[id].as_mut().unwrap().slot = None;
            let next = self.free_node_near(n, pos, ship, id);
            match (next, carry) {
                (_, Some(_)) => self.units[id].as_mut().unwrap().order = Order::Return { node: next, farm: None },
                (Some(m), None) => self.command(id, Order::Gather(m)),
                (None, None) => self.units[id].as_mut().unwrap().order = Order::Idle,
            }
            return;
        }
        let node = &self.nodes[n];
        let res = node.res();
        if let Some((r, _)) = carry {
            if r != res && !(matches!(node.kind, NodeKind::Mountain { .. }) && r == Res::Metal) {
                self.units[id].as_mut().unwrap().order = Order::Return { node: Some(n), farm: None };
                return;
            }
        }
        let (kind, npos) = (node.kind, node.pos);
        // своё место вплотную к ресурсу; уже работает и достаёт до ресурса — стоит где стоит (если его чуть
        // сдвинули, не бежит обратно на точку: из-за этого добытчики у зверей «кружились»)
        let slot = self.ensure_slot(id, n);
        let (upos0, working) = {
            let u = self.units[id].as_ref().unwrap();
            (u.pos, u.anim.starts_with("gather"))
        };
        let in_reach = upos0.distance_to(npos) <= self.gather_reach(n, upos0);
        if !(working && in_reach) {
            let spot = self.work_spot(n, slot);
            if !self.approach(id, spot, Some(n as u32), dt) {
                return;
            }
        }
        // работает только вплотную к ресурсу: дошёл до ближайшей свободной клетки, а ресурс за деревьями или
        // камнем — это не «рядом». Тогда другое место вокруг ресурса, а после трёх неудач — другой ресурс.
        let upos = self.units[id].as_ref().unwrap().pos;
        if upos.distance_to(npos) > self.gather_reach(n, upos) {
            let fails = {
                let u = self.units[id].as_mut().unwrap();
                u.fail = u.fail.saturating_add(1);
                u.anim = "idle";
                u.path.clear();
                u.path_goal = None;
                u.fail
            };
            if fails <= 3 {
                let cap = self.node_cap(n).max(1);
                let u = self.units[id].as_mut().unwrap();
                if let Some((m, i)) = u.slot {
                    // следующее место по кругу (номер не выходит за число мест — иначе двое на одной точке)
                    u.slot = Some((m, (i + 1) % cap));
                }
            } else {
                let other = self.other_node_near(n, upos, ship, id);
                let u = self.units[id].as_mut().unwrap();
                u.fail = 0;
                u.slot = None;
                match other {
                    Some(m) => u.order = Order::Gather(m),
                    None if u.carry.is_some() => u.order = Order::Return { node: None, farm: None },
                    None => u.order = Order::Idle,
                }
            }
            return;
        }
        self.units[id].as_mut().unwrap().fail = 0;
        self.face(id, npos);
        if kind == NodeKind::Animal && self.nodes[n].amount == rules::ANIMAL_FOOD {
            self.events.push(Event::AnimalKilled(n));
        }
        let rate = rules::GATHER_RATE * self.rate(owner) * self.mode.gather;
        let deposit = matches!(kind, NodeKind::Mountain { deposit: true });
        let roll = self.rng.f();
        let u = self.units[id].as_mut().unwrap();
        u.anim = match kind {
            NodeKind::Tree => "gather_wood",
            NodeKind::Mountain { .. } => "gather_mine",
            _ => "gather_food",
        };
        u.work += dt * rate;
        if u.work >= 1.0 {
            u.work -= 1.0;
            // с горы за рейс несут что-то одно: камень (75%) или металл (25%, если есть залежь)
            let r = match u.carry {
                Some((r, _)) => r,
                None if deposit && roll >= rules::STONE_CHANCE => Res::Metal,
                None => res,
            };
            let amount = u.carry.map_or(0, |c| c.1) + 1;
            u.carry = Some((r, amount));
            let full = amount >= rules::CARRY;
            if full {
                u.order = Order::Return { node: Some(n), farm: None };
            }
            self.nodes[n].amount -= 1;
            if self.nodes[n].amount <= 0 {
                self.deplete(n);
            }
        }
    }

    /// Для загрузки сохранения: ресурс уже выработан.
    pub fn force_deplete(&mut self, n: usize) {
        self.deplete(n);
    }

    fn deplete(&mut self, n: usize) {
        let node = &self.nodes[n];
        if node.kind != NodeKind::Animal {
            for j in node.cell.1..node.cell.1 + node.size {
                for i in node.cell.0..node.cell.0 + node.size {
                    if self.grid.blocker((i, j)) == Some(n as u32) {
                        self.grid.set_block((i, j), None);
                    }
                }
            }
        }
        self.events.push(Event::NodeDepleted(n));
    }

    pub fn nearest_node(&self, kind: NodeKind, at: Vector2, radius: f32, ship: bool) -> Option<usize> {
        let same = |k: NodeKind| match (k, kind) {
            (NodeKind::Mountain { .. }, NodeKind::Mountain { .. }) => true,
            (a, b) => a == b,
        };
        let mut best: Option<(f32, usize)> = None;
        for (k, n) in self.nodes.iter().enumerate() {
            if !n.alive() || !same(n.kind) || (n.kind == NodeKind::Fish) != ship {
                continue;
            }
            let d = n.pos.distance_to(at);
            if d <= radius && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, k));
            }
        }
        best.map(|(_, k)| k)
    }

    fn do_farm(&mut self, id: usize, b: usize, dt: f32) {
        let Some(farm) = self.building(b) else {
            self.units[id].as_mut().unwrap().order = Order::Idle;
            return;
        };
        if !farm.done() {
            self.units[id].as_mut().unwrap().order = Order::Build(b);
            return;
        }
        let (rect, center, owner) = (farm.rect(), farm.center(self.grid.cell), farm.owner);
        if !self.walk(id, rect, 0, dt) {
            return;
        }
        self.face(id, center);
        let rate = rules::FARM_RATE * self.rate(owner) * self.mode.gather;
        let u = self.units[id].as_mut().unwrap();
        u.anim = "gather_food";
        u.work += dt * rate;
        if u.work >= 1.0 {
            u.work -= 1.0;
            let amount = u.carry.map_or(0, |c| c.1) + 1;
            u.carry = Some((Res::Food, amount));
            if amount >= rules::CARRY {
                u.order = Order::Return { node: None, farm: Some(b) };
            }
        }
    }

    /// Ближайшее своё достроенное здание, принимающее ресурс (корабли — только порт).
    fn drop_off(&self, owner: usize, res: Res, at: Vector2, ship: bool) -> Option<usize> {
        let mut cands: Vec<(f32, usize)> = vec![];
        for (k, b) in self.buildings.iter().enumerate() {
            let Some(b) = b else { continue };
            if !b.alive() || !b.done() || b.owner != owner || !b.def.accepts.contains(&res) {
                continue;
            }
            if ship != (b.def.kind == BKind::Port) {
                continue;
            }
            cands.push((b.center(self.grid.cell).distance_to(at), k));
        }
        cands.sort_by(|a, b| a.0.total_cmp(&b.0));
        // из трёх ближайших по прямой — ближайший по дороге (стена с воротами на другой стороне — длинный путь)
        let from = self.grid.cell_of(at);
        cands
            .into_iter()
            .take(3)
            .map(|(d, k)| {
                let rect = self.buildings[k].as_ref().unwrap().rect();
                let road = self.grid.path(from, rect, 1, ship, owner as i32, 20000).map(|p| {
                    let mut len = 0.0;
                    let mut a = at;
                    for q in &p {
                        len += a.distance_to(*q);
                        a = *q;
                    }
                    len
                });
                (road.unwrap_or(d * 3.0), k)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    fn do_return(&mut self, id: usize, node: Option<usize>, farm: Option<usize>, dt: f32) {
        let (owner, pos, carry, ship) = {
            let u = self.units[id].as_ref().unwrap();
            (u.owner, u.pos, u.carry, u.ship())
        };
        let Some((res, amount)) = carry else {
            let u = self.units[id].as_mut().unwrap();
            u.order = match (node, farm) {
                (Some(n), _) => Order::Gather(n),
                (_, Some(f)) => Order::Farm(f),
                _ => Order::Idle,
            };
            return;
        };
        // склад выбирается один раз на рейс — тот, до которого короче идти по дороге
        let cached = self.units[id].as_ref().unwrap().drop.filter(|&b| {
            self.building(b).is_some_and(|bd| bd.owner == owner && bd.done() && bd.def.accepts.contains(&res))
        });
        let choice = cached.or_else(|| self.drop_off(owner, res, pos, ship));
        self.units[id].as_mut().unwrap().drop = choice;
        let Some(b) = choice else {
            self.message(owner, "Нет склада для этого ресурса");
            self.units[id].as_mut().unwrap().order = Order::Idle;
            return;
        };
        let rect = self.buildings[b].as_ref().unwrap().rect();
        // сдаёт, как только стоит вплотную к складу (лодка — к порту), а не в одной точной точке: двое, пришедшие
        // с одной стороны, метили в одну точку, раздвижка их расталкивала — и они кружили, пока один не попадёт
        let reach = if ship { 3.5 } else { 1.2 };
        if self.rect_gap(rect, pos) > reach {
            let spot = self.wall_spot(rect, pos);
            if !self.approach(id, spot, None, dt) {
                return;
            }
        }
        let p = &mut self.players[owner];
        p.res.add(&res.cost(amount));
        p.stats_gathered += amount;
        p.gathered.add(&res.cost(amount));
        let u = self.units[id].as_mut().unwrap();
        u.carry = None;
        u.drop = None;
        u.order = match (node, farm) {
            (Some(n), _) => Order::Gather(n),
            (_, Some(f)) => Order::Farm(f),
            _ => Order::Idle,
        };
    }

    fn do_build(&mut self, id: usize, b: usize, dt: f32) {
        let Some(bd) = self.building(b) else {
            self.units[id].as_mut().unwrap().order = Order::Idle;
            return;
        };
        if bd.done() {
            let farm = bd.def.kind == BKind::Farm;
            if farm && !self.farm_taken(b, id) {
                self.units[id].as_mut().unwrap().order = Order::Farm(b);
            } else {
                self.continue_building(id, b);
            }
            return;
        }
        let (rect, center, hp) = (bd.rect(), bd.center(self.grid.cell), bd.def.hp as f32);
        let (pos, working, fails) = {
            let u = self.units[id].as_ref().unwrap();
            (u.pos, u.anim.starts_with("gather"), u.fail)
        };
        // строит только вплотную к стене здания (как добыча — вплотную к ресурсу)
        const BUILD_REACH: f32 = 1.6;
        if !(working && self.rect_gap(rect, pos) <= BUILD_REACH) {
            // после неудачи подходим с другой стороны здания
            let from = if fails == 0 {
                pos
            } else {
                let a = fails as f32 * std::f32::consts::TAU / 6.0;
                center + Vector2::new(a.cos(), a.sin()) * (rect.2 as f32 * self.grid.cell + 6.0)
            };
            let spot = self.wall_spot(rect, from);
            if !self.approach(id, spot, None, dt) {
                return;
            }
            let now = self.units[id].as_ref().unwrap().pos;
            if self.rect_gap(rect, now) > BUILD_REACH {
                let u = self.units[id].as_mut().unwrap();
                u.fail = u.fail.saturating_add(1);
                u.anim = "idle";
                u.path.clear();
                u.path_goal = None;
                if u.fail > 6 {
                    // со всех сторон не подойти (застроено) — бросает стройку
                    u.fail = 0;
                    u.order = Order::Idle;
                }
                return;
            }
        }
        self.units[id].as_mut().unwrap().fail = 0;
        self.face(id, center);
        self.units[id].as_mut().unwrap().anim = "gather_wood";
        let bd = self.buildings[b].as_mut().unwrap();
        let speed = rules::build_speed(self.units[id].as_ref().unwrap().def);
        let step = speed * self.mode.build * dt / rules::build_time(bd.def);
        bd.built = (bd.built + step).min(1.0);
        bd.hp = (bd.hp + step * hp * 0.9).min(hp);
        if bd.built >= 1.0 {
            let (owner, title) = (bd.owner, bd.def.title);
            self.finish_building(b);
            self.message(owner, &format!("Построено: {title}"));
        }
    }

    /// Стройка закончена: строитель идёт к ближайшей недостроенной своей постройке рядом
    /// (так строятся стены из многих участков), иначе свободен.
    fn continue_building(&mut self, id: usize, done: usize) {
        let (owner, pos) = {
            let u = self.units[id].as_ref().unwrap();
            (u.owner, u.pos)
        };
        let kind = self.buildings[done].as_ref().map(|b| b.def.kind);
        let mut best: Option<(f32, usize)> = None;
        for (k, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref() else { continue };
            if !b.alive() || b.done() || b.owner != owner || Some(b.def.kind) != kind {
                continue;
            }
            let d = b.center(self.grid.cell).distance_to(pos);
            if d < 16.0 * self.grid.cell && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, k));
            }
        }
        match best {
            Some((_, k)) => self.units[id].as_mut().unwrap().order = Order::Build(k),
            // дальше — приказ из очереди «потом», а если его нет — работа у построенного склада
            None if !self.units[id].as_ref().unwrap().queue.is_empty() => self.units[id].as_mut().unwrap().order = Order::Idle,
            None => match self.work_near_store(id, done) {
                Some(n) => self.issue(id, Order::Gather(n)),
                None => self.units[id].as_mut().unwrap().order = Order::Idle,
            },
        }
    }

    /// Строитель достроил склад: ближайший ресурс, который этот склад принимает (в 20 клетках от склада, со
    /// свободным местом). Камнехранилище — гора, амбар — куст или зверь, склад дерева — лес, общий склад — что ближе.
    fn work_near_store(&self, id: usize, b: usize) -> Option<usize> {
        let bd = self.buildings[b].as_ref()?;
        if !matches!(bd.def.kind, BKind::StoreAll | BKind::StoreWood | BKind::StoreStone | BKind::StoreFood) {
            return None;
        }
        let u = self.units[id].as_ref()?;
        if !u.is_worker() || u.ship() {
            return None;
        }
        let at = bd.center(self.grid.cell);
        let accepts = bd.def.accepts;
        let mut best: Option<(f32, usize)> = None;
        for (k, n) in self.nodes.iter().enumerate() {
            if !n.alive() || n.kind == NodeKind::Fish {
                continue;
            }
            let ok = match n.kind {
                // гора даёт камень, а с залежью — и металл: годится и складу металла (дерево и железо у скандинавов)
                NodeKind::Mountain { deposit } => accepts.contains(&Res::Stone) || (deposit && accepts.contains(&Res::Metal)),
                _ => accepts.contains(&n.res()),
            };
            if !ok || self.node_users(k, id) >= self.node_cap(k) {
                continue;
            }
            let d = n.pos.distance_to(at);
            if d <= 20.0 * self.grid.cell && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, k));
            }
        }
        best.map(|(_, k)| k)
    }

    /// Добытчика ударили: бежать к ближайшему своему зданию (за него, подальше от врага),
    /// а если враг уже у здания или своих рядом нет — просто прочь от врага.
    fn start_flee(&mut self, id: usize, from: Vector2) {
        let Some(u) = self.units[id].as_ref() else { return };
        let (owner, pos, ship) = (u.owner, u.pos, u.ship());
        let cell = self.grid.cell;
        let away = {
            let d = pos - from;
            if d.length() < 0.01 { Vector2::new(1.0, 0.0) } else { d.normalized() }
        };
        let mut best: Option<(f32, Vector2, f32)> = None;
        for b in self.buildings.iter().flatten() {
            if !b.alive() || !b.done() || b.owner != owner || (ship != (b.def.kind == BKind::Port)) {
                continue;
            }
            let c = b.center(cell);
            let d = c.distance_to(pos);
            if best.is_none_or(|(bd, _, _)| d < bd) {
                best = Some((d, c, b.def.size as f32 * cell / 2.0));
            }
        }
        let to = match best {
            Some((d, c, half)) if d < 90.0 && c.distance_to(from) > half + 8.0 => {
                let behind = c - from;
                let dir = if behind.length() < 0.01 { away } else { behind.normalized() };
                c + dir * (half + 5.0)
            }
            _ => pos + away * 28.0,
        };
        let to = Vector2::new(to.x.clamp(2.0, self.map_m - 2.0), to.y.clamp(2.0, self.map_m - 2.0));
        let u = self.units[id].as_mut().unwrap();
        if !matches!(u.order, Order::Flee(_)) {
            u.resume = match u.order {
                Order::Idle | Order::Move(_) | Order::Attack(_) | Order::Flee(_) => None,
                o => Some(o),
            };
            u.path.clear();
            u.path_goal = None;
        }
        u.order = Order::Flee(to);
        u.flee_t = 6.0;
    }

    fn enemy_army_near(&self, owner: usize, at: Vector2, radius: f32) -> bool {
        self.units.iter().flatten().any(|u| u.alive() && self.enemies(u.owner, owner) && u.military() && u.pos.distance_to(at) <= radius)
    }

    fn do_flee(&mut self, id: usize, to: Vector2, dt: f32) {
        let (owner, pos) = {
            let u = self.units[id].as_mut().unwrap();
            u.flee_t -= dt;
            (u.owner, u.pos)
        };
        let c = self.grid.cell_of(to);
        let arrived = self.walk(id, (c.0, c.1, 1), 1, dt);
        if arrived {
            self.units[id].as_mut().unwrap().anim = "idle";
        }
        let safe = !self.enemy_army_near(owner, pos, 10.0 * self.grid.cell);
        let u = self.units[id].as_mut().unwrap();
        if (arrived && safe) || u.flee_t <= 0.0 && safe {
            u.order = u.resume.take().unwrap_or(Order::Idle);
            u.path.clear();
            u.path_goal = None;
        } else if arrived && u.flee_t <= 0.0 {
            u.flee_t = 1.0; // враг ещё рядом: стоим у своих и ждём
        }
    }

    /// Лучшая цель в радиусе для юнита `id`: сначала опасные (военные), потом слабые и те, против кого есть
    /// бонус (GDD), потом добытчики; здания — башни первыми; осадные орудия (и тараны) — по зданиям.
    pub fn pick_target(&self, id: usize, radius: f32) -> Option<Target> {
        let u = self.unit(id)?;
        let (owner, pos, def) = (u.owner, u.pos, u.def);
        let ship = u.ship();
        let siege = def.kind == Kind::Siege || def.bonus.0 == Versus::Buildings;
        let mut best: Option<(f32, Target)> = None;
        for (k, v) in self.units.iter().enumerate() {
            let Some(v) = v.as_ref().filter(|v| v.alive() && self.enemies(v.owner, owner) && self.players[v.owner].alive) else { continue };
            let d = v.pos.distance_to(pos);
            if d > radius {
                continue;
            }
            // пешие и конные бойцы ближнего боя кораблей не достанут, корабли ближнего боя — сухопутных
            if (v.ship() != ship) && def.range == 0.0 {
                continue;
            }
            let mut s = 100.0 - d * 1.5;
            if v.military() {
                s += 40.0;
            } else if v.is_worker() {
                s += 12.0;
            }
            if self.bonus_applies(def.bonus.0, Target::Unit(k)) {
                s += 25.0;
            }
            s += 20.0 * (1.0 - v.hp / v.def.hp as f32);
            if siege {
                s -= 70.0;
            }
            if best.is_none_or(|(bs, _)| s > bs) {
                best = Some((s, Target::Unit(k)));
            }
        }
        if ship && def.range == 0.0 && !siege {
            return best.map(|b| b.1);
        }
        for (k, b) in self.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.alive() && self.enemies(b.owner, owner)) else { continue };
            let d = (b.center(self.grid.cell).distance_to(pos) - b.def.size as f32 * self.grid.cell / 2.0).max(0.0);
            if d > radius {
                continue;
            }
            let mut s = 30.0 - d * 1.5;
            match b.def.kind {
                BKind::Tower => s += 30.0,
                BKind::TownCenter => s += 12.0,
                BKind::Wall | BKind::Gate => s -= 10.0,
                _ => {}
            }
            if siege {
                s += 90.0;
            }
            if best.is_none_or(|(bs, _)| s > bs) {
                best = Some((s, Target::Building(k)));
            }
        }
        best.map(|b| b.1)
    }

    fn do_attack_move(&mut self, id: usize, to: Vector2, dt: f32) {
        let (scan, def) = {
            let u = self.units[id].as_ref().unwrap();
            (u.scan, u.def)
        };
        let aggro = (def.range + 3.0).max(8.0) * self.grid.cell;
        if scan <= 0.0 {
            self.units[id].as_mut().unwrap().scan = 0.4;
            if let Some(t) = self.pick_target(id, aggro) {
                let u = self.units[id].as_mut().unwrap();
                u.goal = Some(to);
                u.order = Order::Attack(t);
                u.path.clear();
                u.path_goal = None;
                return;
            }
        }
        let c = self.grid.cell_of(to);
        if self.walk(id, (c.0, c.1, 1), 2, dt) {
            // пришли: осматриваемся шире, иначе стоим
            let t = self.pick_target(id, 16.0 * self.grid.cell);
            let u = self.units[id].as_mut().unwrap();
            match t {
                Some(t) => {
                    u.goal = None;
                    u.order = Order::Attack(t);
                }
                None => {
                    u.goal = None;
                    u.order = Order::Idle;
                }
            }
        }
    }

    fn do_attack(&mut self, id: usize, t: Target, dt: f32) {
        let Some((tpos, tr)) = self.target_pos(t) else {
            // цель повержена: продолжить путь (атака с ходу) или осмотреться
            let u = self.units[id].as_mut().unwrap();
            u.order = match u.goal.take() {
                Some(g) => Order::AttackMove(g),
                None => Order::Idle,
            };
            u.scan = 0.0;
            return;
        };
        // приказ атаки на своего, союзника или во время перемирия — снимается: бить нельзя
        let me = self.units[id].as_ref().unwrap().owner;
        let victim = match t {
            Target::Unit(k) => self.units[k].as_ref().map(|v| v.owner),
            Target::Building(k) => self.buildings[k].as_ref().map(|v| v.owner),
        };
        if victim.is_some_and(|o| !self.enemies(me, o)) {
            let u = self.units[id].as_mut().unwrap();
            u.order = Order::Idle;
            u.goal = None;
            u.path.clear();
            return;
        }
        // рубим здание, а рядом появились вражеские бойцы — сначала они (осадные орудия продолжают по зданию)
        if let Target::Building(b) = t {
            let u = self.units[id].as_mut().unwrap();
            if u.scan <= 0.0 && u.def.kind != Kind::Siege && u.def.bonus.0 != Versus::Buildings {
                u.scan = 0.5;
                let threat = self.pick_target(id, 6.0 * self.grid.cell).filter(|t| matches!(t, Target::Unit(k) if self.unit(*k).is_some_and(|v| v.military())));
                if let Some(nt) = threat {
                    let c = self.buildings[b].as_ref().map(|b| b.center(self.grid.cell));
                    let u = self.units[id].as_mut().unwrap();
                    if u.goal.is_none() {
                        u.goal = c;
                    }
                    u.order = Order::Attack(nt);
                    return;
                }
            }
        }
        let (def, pos, cool, lock) = {
            let u = self.units[id].as_ref().unwrap();
            (u.def, u.pos, u.cooldown, u.lock)
        };
        if lock > 0.0 {
            // взмах ещё идёт: стоим на месте
            self.units[id].as_mut().unwrap().anim = "attack";
            return;
        }
        if def.attack.1 == 0 {
            self.units[id].as_mut().unwrap().order = Order::Idle;
            return;
        }
        // расстояние до края цели: у здания — до ближайшей стены, у юнита — до его тела
        let cell = self.grid.cell;
        let contact = match t {
            Target::Building(k) => {
                let (i, j, s) = self.buildings[k].as_ref().unwrap().rect();
                Vector2::new(
                    pos.x.clamp(i as f32 * cell, (i + s) as f32 * cell),
                    pos.y.clamp(j as f32 * cell, (j + s) as f32 * cell),
                )
            }
            Target::Unit(_) => tpos,
        };
        let body = if matches!(t, Target::Unit(_)) { tr.min(0.5) } else { 0.0 };
        let gap = pos.distance_to(contact) - body;
        let reach = if def.range > 0.0 { def.range * cell } else { 1.3 };
        // цель убегает (движется от нас быстрее 0.8 м/с): на неё не замахиваться — замах ставит на месте,
        // пока цель отрывается, и выходит «полсекунды бег, полсекунды удар» без конца. Вместо этого —
        // погоня без остановок, удар, когда цель встанет; не догнали за 8 с — бросить погоню.
        let fleeing = match t {
            Target::Unit(k) => self.unit(k).is_some_and(|v| {
                let to = v.pos - pos;
                let l = to.length().max(0.01);
                v.vel.dot(to / l) > 0.8
            }),
            Target::Building(_) => false,
        };
        {
            let u = self.units[id].as_mut().unwrap();
            if fleeing {
                u.chase_t += dt;
                if u.chase_t > 16.0 {
                    u.chase_t = 0.0;
                    u.order = match u.goal.take() {
                        Some(g) => Order::AttackMove(g),
                        None => Order::Idle,
                    };
                    u.scan = 3.0; // не хвататься сразу снова за того же беглеца
                    u.path.clear();
                    u.path_goal = None;
                    u.anim = "idle";
                    return;
                }
            } else {
                u.chase_t = 0.0;
            }
        }
        // догнал беглеца вплотную и он медленнее: удар — и беглец на миг встаёт (оглушён), удар виден
        let speed_me = def.speed_mps(self.map_m) * self.mode.speed;
        let catch = fleeing
            && def.range == 0.0
            && gap <= 0.9
            && cool <= 0.0
            && match t {
                Target::Unit(k) => self.unit(k).is_some_and(|v| v.vel.length() < speed_me * 0.95),
                Target::Building(_) => false,
            };
        // в досягаемости, но цель убегает: ближний бой бежит следом вплотную, стрелок подходит ближе
        let keep_up = fleeing && !catch && if def.range > 0.0 { gap > reach * 0.75 } else { gap <= reach };
        if keep_up && gap <= reach {
            let speed = def.speed_mps(self.map_m) * self.mode.speed;
            let dir = (contact - pos).normalized();
            let room = if def.range > 0.0 { gap - reach * 0.6 } else { gap - 0.2 };
            let next = pos + dir * (speed * dt).min(room.max(0.0));
            let ship = def.kind.is_ship();
            if self.grid.passable(self.grid.cell_of(next), ship) || self.grid.cell_of(next) == self.grid.cell_of(pos) {
                let u = self.units[id].as_mut().unwrap();
                u.path.clear();
                if Self::steer(u, dir, dt) {
                    u.pos = next;
                    u.anim = "walk";
                }
                return;
            }
        }
        if gap > reach {
            // вблизи и без препятствий — последние шаги прямо к цели; иначе по пути A* (через свои ворота)
            let who = self.units[id].as_ref().unwrap().owner as i32;
            let tb = match t {
                Target::Building(k) => Some(k as u32 | BLD_FLAG),
                Target::Unit(_) => None,
            };
            let close = gap < reach + 2.0 * cell && self.grid.segment_clear(pos, contact, def.kind.is_ship(), who, tb);
            let arrived = close || {
                let c = self.grid.cell_of(tpos);
                let goal = match t {
                    Target::Building(k) => self.buildings[k].as_ref().unwrap().rect(),
                    Target::Unit(_) => (c.0, c.1, 1),
                };
                let u = self.units[id].as_mut().unwrap();
                if matches!(t, Target::Unit(_)) && u.repath <= 0.0 {
                    u.path_goal = None; // цель двигается: путь пересчитывается чаще
                }
                self.walk(id, goal, if def.range > 0.0 { 0 } else { 1 }, dt)
            };
            if !arrived {
                return;
            }
            let speed = def.speed_mps(self.map_m) * self.mode.speed;
            let ship = def.kind.is_ship();
            let dir = (contact - pos).normalized();
            // обычно подходим до 80% досягаемости и встаём; за убегающим — вплотную, иначе держимся
            // на одном расстоянии позади (он успевает отойти за шаг) и не догоняем никогда
            let stop_at = if fleeing && def.range == 0.0 { 0.2 } else { reach * 0.8 };
            let next = pos + dir * (speed * dt).min(gap - stop_at).max(0.0);
            let free = self.grid.passable(self.grid.cell_of(next), ship) || self.grid.cell_of(next) == self.grid.cell_of(pos);
            if free {
                let u = self.units[id].as_mut().unwrap();
                u.path.clear();
                if Self::steer(u, dir, dt) {
                    u.pos = next;
                    u.anim = "walk";
                }
                return;
            }
            // дальше не пройти (стена здания, соседи): бьём, если уже вплотную
            if gap > reach + cell * 0.6 {
                self.units[id].as_mut().unwrap().anim = "idle";
                return;
            }
        }
        if def.kind == Kind::Siege {
            // тяжёлая машина медленно разворачивается к цели на месте (колёса катятся) и бросает,
            // только когда развернулась: иначе камень уходит вбок от рычага
            let u = self.units[id].as_mut().unwrap();
            let d = contact - pos;
            if d.length() > 0.01 {
                let (yaw, left) = rules::turn_toward(u.facing, d.x.atan2(d.y), rules::SIEGE_TURN * dt);
                u.facing = yaw;
                if left > 0.05 {
                    u.path.clear();
                    u.anim = "walk";
                    u.watch_t = 0.0;
                    return;
                }
            }
        } else {
            self.face(id, contact);
        }
        let u = self.units[id].as_mut().unwrap();
        u.path.clear();
        u.anim = "attack";
        if cool > 0.0 {
            return;
        }
        u.cooldown = rules::ATTACK_COOLDOWN;
        u.swings = u.swings.wrapping_add(1);
        // весь бросок стоим и не поворачиваемся (у катапульты рычаг ещё опускается после выстрела)
        u.lock = Missile::swing_time(def.proto);
        u.chase_t = 0.0;
        let owner = u.owner;
        if catch {
            if let Target::Unit(k) = t {
                if let Some(v) = self.units[k].as_mut() {
                    v.stun = 1.6; // успевает второй удар, пока беглец стоит
                }
            }
        }
        let hit = self.rng.f() <= def.accuracy;
        let mut d = self.rng.range(def.attack.0, def.attack.1) as f32;
        if self.bonus_applies(def.bonus.0, t) {
            d += def.bonus.1 as f32;
        }
        let missile = def.missile().filter(|_| gap > 1.6);
        if let Some(m) = missile {
            // снаряд вылетает на середине замаха; высота руки (у всадника и корабля выше)
            let launch = match def.kind {
                Kind::Cavalry => 2.1,
                Kind::Warship => 2.6,
                Kind::Siege => 1.2,
                _ => 1.4,
            };
            // снаряд вылетает на кадре броска своего клипа (катапульта — когда рычаг взлетел)
            let (release, _) = Missile::release(def.proto);
            self.fire(m, owner, pos, launch, t, contact, hit, d, def.dmg, Some(id), release);
            return;
        }
        if !hit {
            return;
        }
        self.damage(t, d, def.dmg, owner, pos, Some(id));
    }

    /// Юниты не стоят друг в друге: слабое расталкивание.
    fn separate(&mut self, dt: f32) {
        // Раздвигает строго в стороны друг от друга, без толчка вбок (он закручивал пару — «хоровод»).
        // Идущего никто не толкает — иначе стоящий на пути (лодка у порта после сдачи, добытчик у склада) отбрасывал
        // идущего назад, а сам отойти не мог (берег, здание), и тот бесконечно упирался или кружил:
        //  - идущий и стоящий без дела: отходит стоящий; если ему некуда — идущий проходит сквозь;
        //  - идущий и работающий (добыча, стройка): никто не толкается, идущий проходит мимо;
        //  - оба идут: встречные и пересекающиеся проходят насквозь, попутные расходятся (не сливаются в одного);
        //  - оба стоят: работающих не трогает, стоящего без дела рядом с работающим отодвигает, двоих без дела — обоих.
        let pos: Vec<(usize, Vector2, bool, bool, bool, Option<Vector2>)> = self
            .units
            .iter()
            .enumerate()
            .filter_map(|(k, u)| {
                u.as_ref().filter(|u| u.alive()).map(|u| {
                    let walking = u.anim == "walk";
                    let heading = (walking && u.vel.length() > 0.2).then(|| u.vel.normalized());
                    (k, u.pos, u.ship(), u.anim.starts_with("gather"), walking, heading)
                })
            })
            .collect();
        for a in 0..pos.len() {
            for b in a + 1..pos.len() {
                let (ka, pa, sa, wa, ma, ha) = pos[a];
                let (kb, pb, sb, wb, mb, hb) = pos[b];
                if sa != sb || (wa && wb) {
                    continue;
                }
                let d = pa - pb;
                let l = d.length();
                let min = if sa { 3.0 } else { 0.9 };
                if l < min && l > 0.001 {
                    let push = d / l * (min - l) * 0.5 * (dt * 8.0).min(1.0);
                    let moves: Vec<(usize, f32)> = match (ma, mb) {
                        (true, true) => match (ha, hb) {
                            (Some(x), Some(y)) if x.dot(y) < 0.5 => vec![],
                            _ => vec![(ka, 1.0), (kb, -1.0)],
                        },
                        (true, false) if wb => vec![],
                        (true, false) => vec![(kb, -2.0)],
                        (false, true) if wa => vec![],
                        (false, true) => vec![(ka, 2.0)],
                        (false, false) => match (wa, wb) {
                            (true, false) => vec![(kb, -2.0)],
                            (false, true) => vec![(ka, 2.0)],
                            _ => vec![(ka, 1.0), (kb, -1.0)],
                        },
                    };
                    for (k, s) in moves {
                        let u = self.units[k].as_mut().unwrap();
                        if self.grid.is_gate(self.grid.cell_of(u.pos)) {
                            continue; // в воротах не толкаемся: иначе юнита сносит на столбы
                        }
                        let np = u.pos + push * s;
                        let r = if u.ship() { 1.5 } else { 0.45 };
                        if self.grid.clear_disc(np, r, u.ship(), u.owner as i32, None) {
                            u.pos = np;
                        }
                    }
                }
            }
        }
    }
}
