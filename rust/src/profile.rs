//! Профиль игрока (настройки, никнейм), список карт и настройки матча.
//!
//! Профиль лежит в `user://profile.json`, сохранения матчей — в `user://save_<1..3>.json`
//! (на Windows `user://` — это `%APPDATA%\Godot\app_userdata\Age of Tree`).

use godot::classes::file_access::ModeFlags;
use godot::classes::{DirAccess, FileAccess};
use godot::prelude::*;
use serde::{Deserialize, Serialize};

const PROFILE_PATH: &str = "user://profile.json";
pub const SAVE_SLOTS: usize = 3;

#[derive(Clone, Debug)]
pub struct MapInfo {
    pub id: &'static str,
    pub title: &'static str,
    /// Описание для окна «подробнее» в выборе карты (по GDD §8); цифры ресурсов меню считает само из карты.
    pub about: &'static str,
}

/// Карты: встроенные (GDD §8) и карты из модов.
pub fn maps() -> Vec<MapInfo> {
    MAP_LIST.read().map(|g| g.clone()).unwrap_or_else(|_| BUILTIN_MAPS.to_vec())
}

/// Список карт с картами модов (их файлы — `res://assets/maps/<id>/…` в архиве мода).
pub fn set_maps(extra: Vec<MapInfo>) {
    let mut all = BUILTIN_MAPS.to_vec();
    all.extend(extra.into_iter().filter(|m| !BUILTIN_MAPS.iter().any(|b| b.id == m.id)));
    if let Ok(mut g) = MAP_LIST.write() {
        *g = all;
    }
}

static MAP_LIST: std::sync::LazyLock<std::sync::RwLock<Vec<MapInfo>>> =
    std::sync::LazyLock::new(|| std::sync::RwLock::new(BUILTIN_MAPS.to_vec()));

/// Карты GDD §8 — все открыты сразу (кристаллики и закрытые карты отменены).
pub const BUILTIN_MAPS: [MapInfo; 6] = [
    MapInfo {
        id: "midgard",
        title: "Мидгард",
        about: "Снежный север. Много гор и густых еловых лесов, по краям карты — холодное море с рыбой. Камня, железа и дерева хватает всем; еду дают олени, ягодные кусты и рыба — порт окупается.",
    },
    MapInfo {
        id: "tenochtitlan",
        title: "Теночтитлан",
        about: "Пустыня вокруг большого озера в центре карты, горы — по краям. Дерево растёт в основном кольцом у берега озера, его мало, а еды ещё меньше. Рыба только в озере — за центр карты придётся бороться.",
    },
    MapInfo {
        id: "beidzin",
        title: "Бейдзин",
        about: "Джунгли: сплошной лес, много еды и небольшие рыбные озёра. Гор мало — камень и железо станут главным дефицитом, и за каждую гору будут драться.",
    },
    MapInfo {
        id: "helheim",
        title: "Хельхейм",
        about: "Жаркая адская земля с озёрами лавы. Гор много, деревьев очень мало, еды — средне (кусты и животные). Воды нет: ни рыбы, ни порта, ни флота.",
    },
    MapInfo {
        id: "tikal",
        title: "Тикаль",
        about: "Джунгли со сбалансированным запасом всех ресурсов: леса, горы, животные, кусты и рыба в озёрах. Хорошая карта для первой игры.",
    },
    MapInfo {
        id: "naraka",
        title: "Нарака",
        about: "Адская карта из двух равных половин: жаркая — много животных и гор, ледяная — много деревьев и гор. Кому на какой половине начинать, решает старт: одним не хватит дерева, другим еды.",
    },
];

/// Фракция: три встроенные (GDD) и фракции из модов. Число — номер в списке фракций (`Faction::all()`);
/// в сохранениях фракция записывается ключом (`Scandinavians`, … или id фракции из мода).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Faction(pub u8);

/// Описание фракции: название, текст для выбора, папка моделей и на какую встроенную она похожа
/// (её музыку, металл и модели берёт, если мод не дал своих).
#[derive(Clone, Debug)]
pub struct FactionInfo {
    pub key: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    pub dir: &'static str,
    pub base: u8,
    pub metal: &'static str,
    pub preview: String,
    pub music_calm: Option<String>,
    pub music_battle: Option<String>,
}

fn builtin_factions() -> Vec<FactionInfo> {
    let f = |key, title, about, dir: &'static str, base, metal| FactionInfo {
        key,
        title,
        about,
        dir,
        base,
        metal,
        preview: format!("res://assets/ui/factions/{dir}.png"),
        music_calm: None,
        music_battle: None,
    };
    vec![
        f("Scandinavians", "Скандинавы", "Раннее Средневековье. Крепкая пехота: ульфсарков нанимают прямо в Большой хижине, \
            берсерки рубят конницу, топоро-метатели бьют издалека. Ярл — тяжёлый всадник, баллиста ломает стены, \
            ладьи держат море. Есть стены и ворота.", "scandinavians", 0, "Железо"),
        f("Aztecs", "Ацтеки", "Высокое Средневековье Мезоамерики. Лошадей нет — вся сила в пехоте: воины-ягуары, \
            воины-орлы и кучикве, лучшие против конницы. Лучники и пращники бьют метко и далеко. Оружие — из \
            обсидиана; стен нет, базу защищают башни.", "aztecs", 1, "Обсидиан"),
        f("Chinese", "Китайцы", "Высокое Средневековье. Самое разнообразное войско: копейщики, арбалетчики, \
            огнестрельные хоцяншоу, три вида конницы, катапульта и сильный флот — лоучуань и таранный мэнчун. \
            Есть стены и ворота.", "chinese", 2, "Железо"),
    ]
}

static FACTIONS: std::sync::LazyLock<std::sync::RwLock<Vec<FactionInfo>>> =
    std::sync::LazyLock::new(|| std::sync::RwLock::new(builtin_factions()));

/// Список фракций с фракциями модов (None — только встроенные). Начатые матчи хранят фракции номерами,
/// поэтому список меняют только в меню.
pub fn set_factions(extra: Vec<FactionInfo>) {
    let mut all = builtin_factions();
    all.extend(extra);
    if let Ok(mut g) = FACTIONS.write() {
        *g = all;
    }
}

#[allow(non_upper_case_globals)]
impl Faction {
    pub const Scandinavians: Faction = Faction(0);
    pub const Aztecs: Faction = Faction(1);
    pub const Chinese: Faction = Faction(2);
    /// Встроенные фракции GDD.
    pub const BUILTIN: [Faction; 3] = [Faction::Scandinavians, Faction::Aztecs, Faction::Chinese];

    /// Все фракции: встроенные и из модов.
    pub fn all() -> Vec<Faction> {
        (0..Self::count() as u8).map(Faction).collect()
    }

    pub fn count() -> usize {
        FACTIONS.read().map_or(3, |g| g.len())
    }

    /// k-я фракция списка (за краем — последняя).
    pub fn nth(k: usize) -> Faction {
        Faction(k.min(Self::count() - 1) as u8)
    }

    pub fn info(self) -> FactionInfo {
        let g = FACTIONS.read().ok();
        g.and_then(|g| g.get(self.0 as usize).or(g.first()).cloned()).unwrap_or_else(|| builtin_factions().remove(0))
    }

    pub fn by_key(key: &str) -> Option<Faction> {
        let g = FACTIONS.read().ok()?;
        g.iter().position(|f| f.key == key).map(|k| Faction(k as u8))
    }

    pub fn key(self) -> &'static str {
        self.info().key
    }

    pub fn title(self) -> &'static str {
        self.info().title
    }

    /// Описание для окна «подробнее» в выборе фракции; список войск меню берёт из `rules`.
    pub fn about(self) -> &'static str {
        self.info().about
    }

    /// Папка фракции в `godot/assets/models/` (у фракции из мода — папка её основы).
    pub fn dir(self) -> &'static str {
        self.info().dir
    }

    /// Встроенная фракция, на которой основана эта (для встроенных — она сама).
    pub fn base(self) -> Faction {
        Faction(self.info().base.min(2))
    }

    /// Металл фракции: «Железо» или «Обсидиан» (у фракции из мода — свой).
    pub fn metal(self) -> &'static str {
        self.info().metal
    }

    /// Картинка фракции для меню.
    pub fn preview(self) -> String {
        self.info().preview
    }

    pub fn is_builtin(self) -> bool {
        self.0 < 3
    }
}

impl Serialize for Faction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.key())
    }
}

impl<'de> Deserialize<'de> for Faction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let key = String::deserialize(d)?;
        Ok(Faction::by_key(&key).unwrap_or_else(|| {
            godot_warn!("фракции «{key}» нет (мод выключен или удалён) — взяты Скандинавы");
            Faction::Scandinavians
        }))
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];

    pub fn title(self) -> &'static str {
        match self {
            Difficulty::Easy => "Лёгкая",
            Difficulty::Normal => "Нормальная",
            Difficulty::Hard => "Сложная",
        }
    }
}

/// Настройки матча с экрана «Новая игра».
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MatchConfig {
    pub map: String,
    pub faction: Faction,
    pub opponents: u32,
    pub difficulty: Difficulty,
    pub nickname: String,
    /// Туман войны (в старых сохранениях его не было — включён).
    #[serde(default = "yes")]
    pub fog: bool,
    /// Команды противников по порядку (1..4; игрок всегда в команде 1). Пусто — каждый сам за себя.
    #[serde(default)]
    pub teams: Vec<u8>,
    /// Режим партии: классика или перемирие.
    #[serde(default)]
    pub mode: Mode,
    /// Длительность перемирия, минут (15, 30 или 60); в классике не используется.
    #[serde(default = "default_truce")]
    pub truce_min: u32,
    /// День и ночь: сколько минут длится день (и столько же ночь); 0 — выключено (всегда день).
    #[serde(default)]
    pub daynight_min: u32,
    /// Поведение каждого ИИ по порядку; пусто или не хватает — классика.
    #[serde(default)]
    pub behaviors: Vec<Behavior>,
    /// Правила режима из мода (стартовые ресурсы, скорость добычи и т.д.); пусто — обычные.
    #[serde(default)]
    pub rules: crate::rules::ModeRules,
}

/// Режим партии: классика — обычная игра; перемирие — первые N минут никто никого не атакует
/// (дикие животные — можно), потом все начинают драться.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Classic,
    Truce,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Classic, Mode::Truce];

    pub fn title(self) -> &'static str {
        match self {
            Mode::Classic => "Классика",
            Mode::Truce => "Перемирие",
        }
    }
}

/// Поведение ИИ (настраивается для каждого ИИ на экране «Новая игра»): классика и защищается, и нападает;
/// защитник строит много башен и стен и нападает только когда уверен в победе; нападающий почти не строит
/// оборону и все силы бросает на армию и нападения.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Behavior {
    #[default]
    Classic,
    Defender,
    Attacker,
}

impl Behavior {
    pub const ALL: [Behavior; 3] = [Behavior::Classic, Behavior::Defender, Behavior::Attacker];

    pub fn title(self) -> &'static str {
        match self {
            Behavior::Classic => "Классика",
            Behavior::Defender => "Защитник",
            Behavior::Attacker => "Нападающий",
        }
    }
}

/// Варианты длительности перемирия (минуты) — по порядку на экране «Новая игра».
pub const TRUCE_MINUTES: [u32; 3] = [15, 30, 60];

fn default_daynight() -> u32 {
    10
}

fn default_truce() -> u32 {
    15
}

impl MatchConfig {
    /// До какой секунды матча действует перемирие (0 — его нет).
    pub fn truce_secs(&self) -> f32 {
        match self.mode {
            Mode::Classic => 0.0,
            Mode::Truce => self.truce_min as f32 * 60.0,
        }
    }
}

fn yes() -> bool {
    true
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Profile {
    pub music: bool,
    pub sfx: bool,
    pub nickname: String,
    /// Последний выбор «Туман войны» на экране «Новая игра».
    pub fog: bool,
    /// Последние настройки партии на экране «Новая игра» — открываются сразу при следующем входе.
    #[serde(default)]
    pub last_setup: MatchSetup,
    /// Режим оптимизации в матче (клавиша K или пауза): без теней, упрощённые деревья ближе. Запоминается.
    pub optimize: bool,
    /// Моды, выключенные игроком (по id); остальные установленные моды включены.
    pub disabled_mods: Vec<String>,
}

/// Настройки «Новой игры» как индексы выбора: ИИ, сложность, фракция, карта, команды ИИ 1–3
/// (индексы тех же списков, что на экране: команда 1 — ваш союзник, 2–4 — отдельные команды).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MatchSetup {
    pub opponents: usize,
    pub difficulty: usize,
    pub faction: usize,
    pub map: usize,
    pub teams: Vec<usize>,
    /// Режим (0 — классика, 1 — перемирие) и длительность перемирия (индекс в `TRUCE_MINUTES`).
    #[serde(default)]
    pub mode: usize,
    #[serde(default)]
    pub truce: usize,
    /// Длительность перемирия в минутах (вводится вручную; 0 — взять из старого `truce`).
    #[serde(default)]
    pub truce_minutes: u32,
    /// День и ночь включены и через сколько минут они сменяются.
    #[serde(default)]
    pub daynight: bool,
    #[serde(default = "default_daynight")]
    pub daynight_min: u32,
    /// Поведение ИИ 1–3 (индексы `Behavior::ALL`).
    #[serde(default)]
    pub behaviors: Vec<usize>,
}

impl Default for MatchSetup {
    fn default() -> Self {
        // как раньше: 1 ИИ, «Нормальная», Скандинавы, Мидгард, каждый ИИ — в своей команде
        Self { opponents: 0, difficulty: 1, faction: 0, map: 0, teams: (1..=11).collect(), mode: 0, truce: 0, behaviors: vec![0; 11], truce_minutes: 15, daynight: false, daynight_min: 10 }
    }
}

impl Default for Profile {
    fn default() -> Self {
        Self { music: true, sfx: true, nickname: "Игрок".to_string(), fog: true, last_setup: MatchSetup::default(), optimize: false, disabled_mods: vec![] }
    }
}

impl Profile {
    pub fn load() -> Self {
        read_json(PROFILE_PATH).unwrap_or_default()
    }

    pub fn save(&self) {
        write_json(PROFILE_PATH, self);
    }
}

/// Заголовок сохранения: показывается в списке слотов.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SaveHeader {
    pub title: String,
    pub saved_at: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SaveFile {
    pub header: SaveHeader,
    pub config: MatchConfig,
    /// Состояние матча (юниты, здания, ресурсы); формат задаёт модуль матча.
    #[serde(default)]
    pub state: serde_json::Value,
}

pub fn save_path(slot: usize) -> String {
    // для проверок: AOT_SAVE_DIR — своя папка, сохранения игрока не трогаются
    let dir = std::env::var("AOT_SAVE_DIR").ok().filter(|d| !d.is_empty()).unwrap_or_else(|| "user:/".to_string());
    format!("{dir}/save_{}.json", slot + 1)
}

pub fn read_save(slot: usize) -> Option<SaveFile> {
    read_json(&save_path(slot))
}

pub fn write_save(slot: usize, save: &SaveFile) {
    write_json(&save_path(slot), save);
}

pub fn delete_save(slot: usize) {
    let path = save_path(slot);
    if FileAccess::file_exists(&path) {
        DirAccess::remove_absolute(&path);
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &str) -> Option<T> {
    if !FileAccess::file_exists(path) {
        return None;
    }
    serde_json::from_str(&FileAccess::get_file_as_string(path).to_string()).ok()
}

fn write_json<T: Serialize>(path: &str, value: &T) {
    let Ok(text) = serde_json::to_string_pretty(value) else { return };
    match FileAccess::open(path, ModeFlags::WRITE) {
        Some(mut f) => {
            f.store_string(&text);
            f.close();
        }
        None => { godot_error!("не удалось записать {path}"); }
    }
}
