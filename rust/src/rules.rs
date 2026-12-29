//! Игровые данные из GDD (§3–§6): ресурсы, здания, юниты трёх фракций.
//!
//! Модели: юниты — `res://assets/models/<фракция>/<юнит>/<юнит>.glb`,
//! здания — `res://assets/models/buildings/<фракция>/<здание>/<здание>.glb`.

use crate::profile::Faction;

/// Ресурсы игрока. Металл — железо (Скандинавы, Китайцы) или обсидиан (Ацтеки).
#[derive(Clone, Copy, Default, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Cost {
    pub food: i32,
    pub wood: i32,
    pub stone: i32,
    pub metal: i32,
}

impl Cost {
    pub const fn new(food: i32, wood: i32, stone: i32, metal: i32) -> Self {
        Self { food, wood, stone, metal }
    }

    pub fn covers(&self, c: &Cost) -> bool {
        self.food >= c.food && self.wood >= c.wood && self.stone >= c.stone && self.metal >= c.metal
    }

    pub fn sub(&mut self, c: &Cost) {
        self.food -= c.food;
        self.wood -= c.wood;
        self.stone -= c.stone;
        self.metal -= c.metal;
    }

    pub fn add(&mut self, c: &Cost) {
        self.food += c.food;
        self.wood += c.wood;
        self.stone += c.stone;
        self.metal += c.metal;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Hash)]
pub enum Res {
    Food,
    Wood,
    Stone,
    Metal,
}

impl Res {
    pub fn cost(self, n: i32) -> Cost {
        match self {
            Res::Food => Cost::new(n, 0, 0, 0),
            Res::Wood => Cost::new(0, n, 0, 0),
            Res::Stone => Cost::new(0, 0, n, 0),
            Res::Metal => Cost::new(0, 0, 0, n),
        }
    }
}

pub fn metal_name(f: Faction) -> &'static str {
    f.metal()
}

/// Тип урона и брони (GDD: рубящий / колющий / осадный).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dmg {
    Cut,
    Pierce,
    Siege,
}

/// Снаряд дальнего боя (модели — отдельные GLB рядом с моделями стрелков).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Missile {
    Arrow,
    Bolt,
    BigBolt,
    Axe,
    Stone,
    Boulder,
}

impl Missile {
    /// Чем стреляет юнит (по его id); `None` — бьёт вблизи.
    pub fn of(unit_id: &str) -> Option<Missile> {
        Some(match unit_id {
            "axe_thrower" => Missile::Axe,
            "ballista" => Missile::BigBolt,
            "longship" | "tlauitolque" | "qishe" | "huoqiangshou" => Missile::Arrow,
            "tematlatlaque" => Missile::Stone,
            "noushou" | "louchuan" => Missile::Bolt,
            "catapult" => Missile::Boulder,
            _ => return None,
        })
    }

    /// Когда и откуда вылетает снаряд: секунда клипа attack, на которой снаряд исчезает из модели
    /// стрелка (кадр «GONE» в скрипте Blender, 24 кадра/с), и кость, где он лежит перед броском.
    /// Катапульта — камень в праще на конце взлетевшего рычага, а не из-под рамы.
    pub fn release(unit_id: &str) -> (f32, Option<&'static str>) {
        match unit_id {
            "catapult" => (13.0 / 24.0, Some("stone")),
            "ballista" => (7.0 / 24.0, Some("bolt")),
            "noushou" => (7.0 / 24.0, Some("bolt")),
            "qishe" | "tlauitolque" => (9.0 / 24.0, Some("arrow")),
            "tematlatlaque" => (12.0 / 24.0, Some("stone")),
            "axe_thrower" => (11.0 / 24.0, Some("weapon")),
            _ => (0.25, None),
        }
    }

    /// Сколько идёт весь клип броска (секунды): пока он не кончился, стрелок не поворачивается
    /// (катапульта — рычаг взлетел и опустился, баллиста — болт снова уложен).
    pub fn swing_time(unit_id: &str) -> f32 {
        match unit_id {
            "catapult" => 32.0 / 24.0,
            "ballista" => 23.0 / 24.0,
            _ => 0.6,
        }
    }

    /// Скорость полёта (м/с) и высота дуги (доля дальности).
    pub fn flight(self) -> (f32, f32) {
        match self {
            Missile::Arrow => (28.0, 0.12),
            Missile::Bolt => (34.0, 0.05),
            Missile::BigBolt => (30.0, 0.06),
            Missile::Axe => (17.0, 0.10),
            Missile::Stone => (22.0, 0.09),
            Missile::Boulder => (15.0, 0.30),
        }
    }

    /// Модель снаряда: стрелы у каждой фракции свои.
    pub fn model(self, f: Faction) -> String {
        let p = match (self, f.base()) {
            (Missile::Arrow, Faction::Aztecs) => "aztecs/aztec_arrow/aztec_arrow",
            (Missile::Arrow, Faction::Chinese) => "chinese/arrow/arrow",
            (Missile::Arrow, _) => "scandinavians/arrow/arrow",
            (Missile::Bolt, _) => "chinese/crossbow_bolt/crossbow_bolt",
            (Missile::BigBolt, _) => "scandinavians/ballista_bolt/ballista_bolt",
            (Missile::Axe, _) => "scandinavians/throwing_axe/throwing_axe",
            (Missile::Stone, _) => "aztecs/sling_stone/sling_stone",
            (Missile::Boulder, _) => "chinese/boulder/boulder",
        };
        format!("res://assets/models/{p}.glb")
    }
}

/// Против кого действует бонус к атаке.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Versus {
    None,
    Cavalry,
    Ranged,
    Infantry,
    MeleeInfantry,
    Buildings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Worker,
    Infantry,
    Ranged,
    Cavalry,
    Siege,
    FishingBoat,
    Warship,
    /// Транспорт: перевозит до `TRANSPORT_CAPACITY` сухопутных юнитов (включая катапульты).
    Transport,
}

/// Сколько юнитов умещается в транспорте.
pub const TRANSPORT_CAPACITY: usize = 10;

impl Kind {
    pub fn is_ship(self) -> bool {
        matches!(self, Kind::FishingBoat | Kind::Warship | Kind::Transport)
    }
}

/// Здание, в котором обучают юнит.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, serde::Serialize, serde::Deserialize)]
pub enum BKind {
    TownCenter,
    House,
    StoreAll,
    StoreWood,
    StoreStone,
    StoreFood,
    Barracks,
    Stable,
    SiegeWorkshop,
    Wall,
    /// Ворота: участок стены, через который проходят свои.
    Gate,
    Tower,
    Port,
    Farm,
}

#[derive(Clone)]
pub struct UnitDef {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: Kind,
    pub trained_in: BKind,
    pub cost: Cost,
    pub pop: i32,
    pub hp: i32,
    /// Показатель скорости GDD §5 (1 → карту за 200 с, каждая единица вдвое быстрее).
    pub speed: f32,
    pub attack: (i32, i32),
    pub dmg: Dmg,
    pub bonus: (Versus, i32),
    /// Дальность в клетках (0 — ближний бой) и точность.
    pub range: f32,
    pub accuracy: f32,
    /// Броня: доля поглощаемого урона (рубящий, колющий, осадный).
    pub armor: (f32, f32, f32),
    /// Чей снаряд и тайминги броска у юнита (у встроенных — свой id; у юнитов из модов — юнит-основа).
    pub proto: &'static str,
    /// Модель, заданная модом (иначе — по фракции и id).
    pub model_path: Option<&'static str>,
    /// Скорость стройки, заданная модом (0 — как у юнита-основы, см. `build_speed`).
    pub build: f32,
    /// Снаряд, заданный модом: None — как у юнита-основы, Some(None) — бьёт вблизи.
    pub shot: Option<Option<Missile>>,
    /// Модель снаряда, заданная модом (иначе — по виду снаряда и фракции, см. `Missile::model`).
    pub shot_model: Option<&'static str>,
}

impl UnitDef {
    /// Чем стреляет юнит (None — бьёт вблизи).
    pub fn missile(&self) -> Option<Missile> {
        match self.shot {
            Some(m) => m,
            None => Missile::of(self.proto),
        }
    }

    pub fn model(&self, f: Faction) -> String {
        if let Some(p) = self.model_path {
            return p.to_string();
        }
        // у транспортов своих моделей нет: берём модель рыбацкой лодки той же фракции
        match self.id {
            "transport_canoe" => "res://assets/models/aztecs/fishing_canoe/fishing_canoe.glb".to_string(),
            "transport_junk" => "res://assets/models/chinese/fishing_sampan/fishing_sampan.glb".to_string(),
            _ => format!("res://assets/models/{0}/{1}/{1}.glb", f.dir(), self.id),
        }
    }

    /// Скорость в м/с на карте шириной `map_m` метров. Показатель скорости (GDD §5) остаётся прежним,
    /// а ходят на деле в `SPEED_SCALE` раза медленнее: иначе юниты слишком быстро и дёргано бегают.
    pub fn speed_mps(&self, map_m: f32) -> f32 {
        SPEED_SCALE * map_m / (200.0 / 2f32.powf(self.speed - 1.0))
    }

    pub fn armor_vs(&self, d: Dmg) -> f32 {
        match d {
            Dmg::Cut => self.armor.0,
            Dmg::Pierce => self.armor.1,
            Dmg::Siege => self.armor.2,
        }
    }
}

/// Здоровье юнитов увеличено по решению разработчика: воины (пехота, стрелки, всадники, боевые корабли) ×3,
/// осадные орудия ×4; добытчики и рыбацкие лодки без изменений. В таблицах — базовые числа GDD §6,
/// множитель применяет `unit!`.
pub const WARRIOR_HP_MULT: i32 = 3;
pub const SIEGE_HP_MULT: i32 = 4;

pub const fn unit_hp_mult(kind: Kind) -> i32 {
    match kind {
        Kind::Worker | Kind::FishingBoat => 1,
        Kind::Siege => SIEGE_HP_MULT,
        _ => WARRIOR_HP_MULT,
    }
}

macro_rules! unit {
    ($id:expr, $title:expr, $kind:ident, $in:ident, [$f:expr, $w:expr, $s:expr, $m:expr], $pop:expr, $hp:expr, $spd:expr,
     ($a0:expr, $a1:expr), $dmg:ident, ($vs:ident, $vb:expr), $range:expr, $acc:expr, ($ac:expr, $ap:expr, $as_:expr)) => {
        UnitDef {
            id: $id,
            title: $title,
            kind: Kind::$kind,
            trained_in: BKind::$in,
            cost: Cost::new($f, $w, $s, $m),
            pop: $pop,
            hp: $hp * unit_hp_mult(Kind::$kind),
            speed: $spd,
            attack: ($a0, $a1),
            dmg: Dmg::$dmg,
            bonus: (Versus::$vs, $vb),
            range: $range,
            accuracy: $acc,
            armor: ($ac, $ap, $as_),
            proto: $id,
            model_path: None,
            build: 0.0,
            shot: None,
            shot_model: None,
        }
    };
}

/// GDD §6.1. Стоимость: [еда, дерево, камень, металл].
pub static SCANDINAVIANS: [UnitDef; 8] = [
    unit!("gnome", "Гном", Worker, TownCenter, [50, 0, 0, 0], 0, 60, 1.0, (4, 5), Cut, (None, 0), 0.0, 1.0, (0.15, 0.15, 0.85)),
    unit!("ulfsark", "Ульфсарк", Infantry, TownCenter, [25, 0, 0, 10], 1, 55, 2.5, (7, 10), Cut, (Cavalry, 10), 0.0, 1.0, (0.50, 0.10, 0.95)),
    unit!("berserker", "Берсерк", Infantry, Barracks, [50, 0, 0, 20], 2, 150, 2.0, (13, 15), Cut, (Cavalry, 12), 0.0, 1.0, (0.50, 0.15, 0.90)),
    unit!("axe_thrower", "Топоро-метатель", Ranged, Barracks, [40, 5, 0, 25], 2, 100, 2.0, (10, 15), Cut, (Infantry, 7), 5.0, 0.85, (0.60, 0.10, 0.85)),
    unit!("jarl", "Ярл", Cavalry, Stable, [50, 2, 0, 30], 3, 175, 3.5, (17, 21), Cut, (Ranged, 9), 0.0, 1.0, (0.50, 0.50, 0.95)),
    unit!("ballista", "Баллиста", Siege, SiegeWorkshop, [20, 50, 10, 50], 4, 120, 1.0, (20, 25), Siege, (Buildings, 10), 9.0, 0.8, (0.10, 0.95, 0.30)),
    unit!("fishing_boat", "Рыбацкая лодка", FishingBoat, Port, [0, 50, 0, 0], 1, 50, 1.0, (0, 0), Cut, (None, 0), 0.0, 1.0, (0.10, 0.40, 0.10)),
    unit!("longship", "Ладья", Warship, Port, [0, 150, 0, 50], 2, 250, 3.5, (15, 20), Pierce, (None, 0), 8.0, 0.7, (0.10, 0.60, 0.05)),
];

/// GDD §6.2.
pub static AZTECS: [UnitDef; 9] = [
    unit!("slave", "Раб", Worker, TownCenter, [50, 0, 0, 0], 0, 60, 1.0, (4, 5), Cut, (None, 0), 0.0, 1.0, (0.15, 0.15, 0.85)),
    unit!("maceualtin", "Масеуальтин", Infantry, TownCenter, [30, 0, 0, 7], 1, 40, 2.0, (15, 17), Cut, (Cavalry, 5), 0.0, 1.0, (0.30, 0.10, 0.95)),
    unit!("ocelotl", "Оселотль", Infantry, Barracks, [40, 0, 0, 15], 2, 140, 2.5, (23, 26), Cut, (Cavalry, 10), 0.0, 1.0, (0.50, 0.15, 0.90)),
    unit!("cuauhtli", "Куаухтли", Infantry, Barracks, [40, 0, 0, 15], 2, 140, 2.0, (23, 26), Cut, (Cavalry, 10), 0.0, 1.0, (0.50, 0.15, 0.90)),
    unit!("cuachicqueh", "Кучикве", Infantry, Barracks, [90, 0, 0, 40], 3, 180, 2.0, (30, 33), Cut, (Cavalry, 15), 0.0, 1.0, (0.60, 0.05, 0.90)),
    unit!("tlauitolque", "Тлауитольке", Ranged, Barracks, [50, 7, 0, 10], 2, 70, 3.0, (27, 29), Pierce, (MeleeInfantry, 10), 7.0, 0.85, (0.25, 0.15, 0.90)),
    unit!("tematlatlaque", "Тематлатлаке", Ranged, Barracks, [50, 3, 0, 20], 2, 80, 3.0, (29, 32), Pierce, (MeleeInfantry, 7), 6.0, 0.6, (0.30, 0.20, 0.90)),
    unit!("fishing_canoe", "Рыбацкая лодка", FishingBoat, Port, [0, 50, 0, 0], 1, 50, 1.0, (0, 0), Cut, (None, 0), 0.0, 1.0, (0.10, 0.40, 0.10)),
    unit!("transport_canoe", "Транспортное каноэ", Transport, Port, [0, 50, 15, 10], 2, 350, 2.0, (0, 0), Cut, (None, 0), 0.0, 1.0, (0.10, 0.40, 0.10)),
];

/// GDD §6.3.
pub static CHINESE: [UnitDef; 13] = [
    unit!("peasant", "Крестьянин", Worker, TownCenter, [50, 0, 0, 0], 0, 60, 1.0, (4, 5), Cut, (None, 0), 0.0, 1.0, (0.15, 0.15, 0.85)),
    unit!("bubing", "Бубин", Infantry, TownCenter, [15, 2, 0, 5], 1, 50, 2.0, (9, 11), Cut, (None, 0), 0.0, 1.0, (0.25, 0.50, 0.90)),
    unit!("changqiangshou", "Чанцяшоу", Infantry, Barracks, [30, 1, 0, 15], 2, 120, 2.0, (14, 16), Cut, (None, 0), 0.0, 1.0, (0.30, 0.15, 0.95)),
    unit!("noushou", "Нушоу", Ranged, Barracks, [55, 6, 0, 30], 3, 150, 2.0, (13, 14), Pierce, (None, 0), 6.0, 0.8, (0.10, 0.05, 0.95)),
    unit!("huoqiangshou", "Хоцяншоу", Ranged, Barracks, [35, 10, 0, 20], 2, 80, 2.0, (13, 16), Pierce, (None, 0), 4.0, 0.9, (0.05, 0.05, 0.95)),
    unit!("tieqi", "Тьеци", Cavalry, Stable, [180, 0, 0, 50], 2, 150, 4.0, (15, 18), Cut, (Ranged, 10), 0.0, 1.0, (0.30, 0.50, 0.95)),
    unit!("qishe", "Цише", Cavalry, Stable, [80, 10, 0, 25], 2, 90, 4.0, (13, 17), Pierce, (MeleeInfantry, 7), 5.0, 0.7, (0.20, 0.40, 0.95)),
    unit!("beiwei", "Бэйвэй", Cavalry, Stable, [280, 0, 0, 130], 4, 200, 3.0, (15, 30), Cut, (Ranged, 17), 0.0, 1.0, (0.50, 0.70, 0.95)),
    unit!("catapult", "Катапульта", Siege, SiegeWorkshop, [20, 50, 10, 50], 4, 120, 1.0, (20, 25), Siege, (Buildings, 10), 9.0, 0.8, (0.10, 0.95, 0.30)),
    unit!("fishing_sampan", "Рыбацкая лодка", FishingBoat, Port, [0, 50, 0, 0], 1, 50, 1.0, (0, 0), Cut, (None, 0), 0.0, 1.0, (0.10, 0.40, 0.10)),
    unit!("louchuan", "Лоучуань", Warship, Port, [0, 150, 0, 50], 2, 250, 3.5, (15, 20), Pierce, (None, 0), 8.0, 0.7, (0.10, 0.60, 0.05)),
    unit!("mengchong", "Мэнчун", Warship, Port, [0, 260, 0, 70], 3, 400, 3.0, (40, 50), Siege, (Buildings, 0), 0.0, 1.0, (0.20, 0.70, 0.05)),
    unit!("transport_junk", "Транспортная джонка", Transport, Port, [0, 50, 15, 10], 2, 350, 2.0, (0, 0), Cut, (None, 0), 0.0, 1.0, (0.10, 0.40, 0.10)),
];

/// Таблицы юнитов и зданий по фракциям (номер — `Faction.0`) с изменениями и фракциями модов.
type Tables = Vec<(&'static [UnitDef], &'static [BuildingDef])>;

fn builtin_tables() -> Tables {
    Faction::BUILTIN.iter().map(|&f| (base_units(f), base_buildings(f))).collect()
}

static TABLES: std::sync::LazyLock<std::sync::RwLock<Tables>> = std::sync::LazyLock::new(|| std::sync::RwLock::new(builtin_tables()));

/// Юниты фракции как в игре: с изменениями включённых модов.
pub fn units(f: Faction) -> &'static [UnitDef] {
    TABLES.read().ok().and_then(|t| t.get(f.0 as usize).map(|t| t.0)).unwrap_or_else(|| base_units(f.base()))
}

/// Юниты встроенной фракции без модов (как в GDD).
pub fn base_units(f: Faction) -> &'static [UnitDef] {
    match f {
        Faction::Scandinavians => &SCANDINAVIANS,
        Faction::Aztecs => &AZTECS,
        _ => &CHINESE,
    }
}

/// Здания встроенной фракции без модов.
pub fn base_buildings(f: Faction) -> &'static [BuildingDef] {
    match f {
        Faction::Scandinavians => &SCANDINAVIAN_BUILDINGS,
        Faction::Aztecs => &AZTEC_BUILDINGS,
        _ => &CHINESE_BUILDINGS,
    }
}

/// Заменить таблицы (моды): по фракции — юниты и здания; None — как в игре без модов. Старые таблицы
/// не освобождаются: на них ещё могут ссылаться юниты начатого матча (килобайты на каждое изменение модов).
pub fn set_tables(tables: Option<Vec<(Vec<UnitDef>, Vec<BuildingDef>)>>) {
    let t = match tables {
        Some(t) => t
            .into_iter()
            .map(|(u, b)| (&*Box::leak(u.into_boxed_slice()), &*Box::leak(b.into_boxed_slice())))
            .collect(),
        None => builtin_tables(),
    };
    if let Ok(mut g) = TABLES.write() {
        *g = t;
    }
}

pub fn worker(f: Faction) -> &'static UnitDef {
    &units(f)[0]
}

pub fn unit_by_id(f: Faction, id: &str) -> Option<&'static UnitDef> {
    units(f).iter().find(|u| u.id == id)
}

/// Здание: одна запись на фракцию (у фракций разные модели и названия).
#[derive(Clone)]
pub struct BuildingDef {
    pub kind: BKind,
    pub id: &'static str,
    pub title: &'static str,
    pub cost: Cost,
    pub pop: i32,
    pub hp: i32,
    /// Размер в клетках (квадрат).
    pub size: i32,
    /// Какие ресурсы здесь принимают от добытчиков.
    pub accepts: &'static [Res],
    /// Модель, заданная модом (иначе — по фракции и id).
    pub model_path: Option<&'static str>,
}

impl BuildingDef {
    pub fn model(&self, f: Faction) -> String {
        if let Some(p) = self.model_path {
            return p.to_string();
        }
        format!("res://assets/models/buildings/{0}/{1}/{1}.glb", f.dir(), self.id)
    }

    /// Модель столба стены: рядом с моделью участка стены (мод со своей стеной — и столб свой).
    pub fn post_model(&self, f: Faction) -> String {
        if let Some(i) = self.model_path.and_then(|p| p.rfind("/wall/wall.glb")) {
            return format!("{}/wall_post/wall_post.glb", &self.model_path.unwrap()[..i]);
        }
        format!("res://assets/models/buildings/{}/wall_post/wall_post.glb", f.dir())
    }
}

const ALL: &[Res] = &[Res::Food, Res::Wood, Res::Stone, Res::Metal];
const NONE: &[Res] = &[];

/// Прочность зданий увеличена по решению разработчика: все здания ×3, центр города ×5
/// (в таблицах ниже — базовые значения GDD §4, множитель применяет `bld!`).
pub const BUILDING_HP_MULT: i32 = 3;
pub const TOWN_CENTER_HP_MULT: i32 = 5;

pub const fn building_hp_mult(kind: BKind) -> i32 {
    match kind {
        BKind::TownCenter => TOWN_CENTER_HP_MULT,
        _ => BUILDING_HP_MULT,
    }
}

macro_rules! bld {
    ($kind:ident, $id:expr, $title:expr, [$w:expr, $s:expr], $pop:expr, $hp:expr, $size:expr, $acc:expr) => {
        BuildingDef { kind: BKind::$kind, id: $id, title: $title, cost: Cost::new(0, $w, $s, 0), pop: $pop,
                      hp: $hp * building_hp_mult(BKind::$kind), size: $size, accepts: $acc, model_path: None }
    };
}

/// GDD §4. Стоимость: [дерево, камень]. Ферма в GDD без цены — 60 дерева.
pub static SCANDINAVIAN_BUILDINGS: [BuildingDef; 13] = [
    bld!(TownCenter, "great_hut", "Большая хижина", [0, 0], 0, 300, 4, ALL),
    bld!(House, "house", "Дом", [40, 20], 0, 100, 2, NONE),
    bld!(StoreWood, "wood_iron_storehouse", "Деревянно-железный склад", [60, 30], 0, 50, 2, &[Res::Wood, Res::Metal]),
    bld!(StoreStone, "stone_storehouse", "Каменнохранильня", [60, 30], 0, 50, 2, &[Res::Stone]),
    bld!(StoreFood, "barn", "Амбар", [60, 30], 0, 50, 2, &[Res::Food]),
    bld!(Barracks, "longhouse", "Длинный дом", [300, 150], 2, 130, 3, NONE),
    bld!(Stable, "stable", "Конюшня", [400, 200], 2, 120, 3, NONE),
    bld!(SiegeWorkshop, "siege_workshop", "Осадная мастерская", [100, 50], 1, 120, 3, NONE),
    bld!(Wall, "wall", "Стена", [10, 5], 0, 200, 1, NONE),
    bld!(Gate, "gate", "Ворота", [20, 10], 0, 250, 1, NONE),
    bld!(Tower, "tower", "Башня", [50, 25], 1, 100, 2, NONE),
    bld!(Port, "port", "Порт", [150, 75], 1, 150, 3, &[Res::Food]),
    bld!(Farm, "farm", "Ферма", [60, 0], 0, 100, 2, NONE),
];

pub static AZTEC_BUILDINGS: [BuildingDef; 8] = [
    bld!(TownCenter, "pyramid", "Пирамида", [0, 0], 0, 300, 4, ALL),
    bld!(House, "house", "Дом", [40, 20], 0, 100, 2, NONE),
    bld!(StoreWood, "materials_storehouse", "Склад стройматериалов", [60, 30], 0, 50, 2, &[Res::Wood, Res::Stone, Res::Metal]),
    bld!(StoreFood, "granary", "Амбар", [60, 30], 0, 50, 2, &[Res::Food]),
    bld!(Barracks, "young_house", "Юный дом", [300, 150], 2, 130, 3, NONE),
    bld!(Tower, "tower", "Башня", [50, 25], 1, 100, 2, NONE),
    bld!(Port, "port", "Порт", [150, 75], 1, 150, 3, &[Res::Food]),
    bld!(Farm, "farm", "Ферма", [60, 0], 0, 100, 2, NONE),
];

pub static CHINESE_BUILDINGS: [BuildingDef; 11] = [
    bld!(TownCenter, "palace", "Дворец", [0, 0], 0, 300, 4, ALL),
    bld!(House, "house", "Дом", [40, 20], 0, 100, 2, NONE),
    bld!(StoreAll, "storehouse", "Склад", [60, 30], 0, 50, 2, ALL),
    bld!(Barracks, "imperial_barracks", "Императорская казарма", [300, 150], 2, 130, 3, NONE),
    bld!(Stable, "imperial_cavalry_stable", "Императорская кавалерийня", [400, 200], 2, 120, 3, NONE),
    bld!(SiegeWorkshop, "siege_workshop", "Осадная мастерская", [100, 50], 1, 120, 3, NONE),
    bld!(Wall, "wall", "Стена", [10, 5], 0, 200, 1, NONE),
    bld!(Gate, "gate", "Ворота", [20, 10], 0, 250, 1, NONE),
    bld!(Tower, "tower", "Башня", [50, 25], 1, 100, 2, NONE),
    bld!(Port, "port", "Порт", [150, 75], 1, 150, 3, &[Res::Food]),
    bld!(Farm, "farm", "Ферма", [60, 0], 0, 100, 2, NONE),
];

pub fn buildings(f: Faction) -> &'static [BuildingDef] {
    TABLES.read().ok().and_then(|t| t.get(f.0 as usize).map(|t| t.1)).unwrap_or_else(|| base_buildings(f.base()))
}

pub fn building(f: Faction, k: BKind) -> Option<&'static BuildingDef> {
    buildings(f).iter().find(|b| b.kind == k)
}

/// Броня всех зданий (GDD §4): рубящий 50%, колющий 95%, осадный 10%.
pub fn building_armor(d: Dmg) -> f32 {
    match d {
        Dmg::Cut => 0.50,
        Dmg::Pierce => 0.95,
        Dmg::Siege => 0.10,
    }
}

// ---------------------------------------------------------------------------- режимы из модов

/// Правила режима партии (режимы из модов; у «Классики» и «Перемирия» — всё по умолчанию).
/// Множители: 1 — как обычно. Пустые поля — как в обычной игре.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ModeRules {
    /// id режима (пусто — обычная игра) и название.
    pub id: String,
    pub title: String,
    pub about: String,
    /// Стартовые ресурсы, добытчики и войска (id юнита → сколько; юниты чужих фракций пропускаются).
    pub start_resources: Option<Cost>,
    pub start_workers: Option<usize>,
    pub start_units: std::collections::BTreeMap<String, usize>,
    /// Множители: добыча, стройка, обучение, скорость юнитов, урон.
    pub gather: f32,
    pub build: f32,
    pub train: f32,
    pub speed: f32,
    pub damage: f32,
    /// Население: центр города, дом, сколько домов можно.
    pub town_center_pop: Option<i32>,
    pub house_pop: Option<i32>,
    pub max_houses: Option<usize>,
    /// Население ест еду; еда на нуле — поражение.
    pub upkeep: bool,
    pub food_defeat: bool,
    /// Режим сам задаёт перемирие (минут), день и ночь (минут), туман войны.
    pub truce_min: Option<u32>,
    pub daynight_min: Option<u32>,
    pub fog: Option<bool>,
}

impl Default for ModeRules {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            about: String::new(),
            start_resources: None,
            start_workers: None,
            start_units: Default::default(),
            gather: 1.0,
            build: 1.0,
            train: 1.0,
            speed: 1.0,
            damage: 1.0,
            town_center_pop: None,
            house_pop: None,
            max_houses: None,
            upkeep: true,
            food_defeat: true,
            truce_min: None,
            daynight_min: None,
            fog: None,
        }
    }
}

static MODES: std::sync::RwLock<Vec<ModeRules>> = std::sync::RwLock::new(Vec::new());

/// Режимы из модов (после «Классики» и «Перемирия»).
pub fn mod_modes() -> Vec<ModeRules> {
    MODES.read().map(|g| g.clone()).unwrap_or_default()
}

pub fn set_mod_modes(m: Vec<ModeRules>) {
    if let Ok(mut g) = MODES.write() {
        *g = m;
    }
}

// ---------------------------------------------------------------------------- экономика
/// В GDD стартовые ресурсы не заданы. Железа побольше: оно добывается медленно (25% рейсов с гор с залежью),
/// а первая армия упиралась именно в него.
pub const START_RESOURCES: Cost = Cost::new(300, 300, 150, 200);
pub const START_WORKERS: usize = 4;
/// Центр города даёт 4 места населения, дом +15, домов не больше 20 (GDD §4).
pub const TOWN_CENTER_POP: i32 = 4;
pub const HOUSE_POP: i32 = 15;
pub const MAX_HOUSES: usize = 20;
/// Раз в столько секунд население съедает по 1 еде за единицу (GDD §3).
pub const UPKEEP_PERIOD: f32 = 60.0;
/// Добытчик несёт столько ресурса и добывает его с такой скоростью (ед./с).
pub const CARRY: i32 = 10;
pub const GATHER_RATE: f32 = 0.8;
/// На ферме на 20% медленнее (GDD §4).
pub const FARM_RATE: f32 = GATHER_RATE * 0.8;
/// Время обучения юнита и стройки (секунды) — в GDD не заданы.
pub const TRAIN_TIME: f32 = 12.0;
pub const BUILD_TIME_PER_HP: f32 = 0.25;
/// Участок стены и ворота строятся за фиксированное время (секунд у одного строителя со скоростью 1):
/// по прочности (×3) участок стены строился 7,5 минуты, ворота — больше 9, и стену было не дотянуть.
pub const WALL_BUILD_TIME: f32 = 12.0;
pub const GATE_BUILD_TIME: f32 = 20.0;

/// Сколько секунд строится здание у одного строителя со скоростью 1.
pub fn build_time(def: &BuildingDef) -> f32 {
    match def.kind {
        BKind::Wall => WALL_BUILD_TIME,
        BKind::Gate => GATE_BUILD_TIME,
        _ => def.hp as f32 * BUILD_TIME_PER_HP,
    }
}

/// Скорость строительства юнита (множитель к базовой): крестьяне, рабы и большинство войск — 1,
/// гномы строят вдвое медленнее (0,5), пехотные воины скандинавов — полтора раза быстрее (1,5).
pub fn build_speed(def: &UnitDef) -> f32 {
    if def.build > 0.0 {
        return def.build;
    }
    match def.proto {
        "gnome" => 0.5,
        "ulfsark" | "berserker" => 1.5,
        _ => 1.0,
    }
}
/// Запасы ресурсов на карте.
pub const TREE_WOOD: i32 = 100;
pub const BUSH_FOOD: i32 = 120;
pub const ANIMAL_FOOD: i32 = 150;
pub const FISH_FOOD: i32 = 400;
pub const MOUNTAIN_PER_CELL: i32 = 60;
/// Шансы добычи с горы (GDD §3): камень 75%, железо/обсидиан 25% (если под горой есть залежь, шанс 50%).
pub const STONE_CHANCE: f32 = 0.75;
pub const DEPOSIT_CHANCE: f32 = 0.5;
/// Башня (GDD §4): радиус 5 клеток, урон 11–13, точность 80%.
pub const TOWER_RANGE: f32 = 5.0;
pub const TOWER_DAMAGE: (i32, i32) = (11, 13);
pub const TOWER_ACCURACY: f32 = 0.8;
pub const ATTACK_COOLDOWN: f32 = 1.5;

/// Во сколько раз реальная скорость юнитов ниже, чем по таблице показателей (GDD §5): показатель не меняется.
pub const SPEED_SCALE: f32 = 0.5;

/// За сколько секунд корабль в лаве сгорает целиком.
pub const LAVA_BURN_SECONDS: f32 = 2.5;

/// Осадные машины тяжёлые: разворачиваются медленно (радиан в секунду, ~50°/с) и стреляют,
/// только когда уже смотрят на цель.
pub const SIEGE_TURN: f32 = 0.9;

/// Поворот угла `yaw` к `want` по кратчайшей дуге не больше чем на `max`; возвращает новый угол
/// и сколько ещё осталось повернуть (радианы, без знака).
pub fn turn_toward(yaw: f32, want: f32, max: f32) -> (f32, f32) {
    use std::f32::consts::{PI, TAU};
    let mut d = (want - yaw) % TAU;
    if d > PI {
        d -= TAU;
    } else if d < -PI {
        d += TAU;
    }
    let step = d.clamp(-max, max);
    (yaw + step, (d - step).abs())
}
