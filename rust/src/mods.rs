//! Моды: zip-архивы с `mod.json` в корне (допускается одна папка-обёртка). Лежат в `user://mods`
//! (на Windows — `%APPDATA%\Godot\app_userdata\Age of Tree\mods`), ставятся из меню «Моды» по https-ссылке.
//! Архив не распаковывается на диск: игра читает файлы прямо из zip (так нельзя «вылезти» за папку модов).
//!
//! Моды — только данные (без кода): изменения юнитов и зданий, новые юниты и фракции, карты, режимы,
//! замена моделей, картинок и музыки (см. MODDING.md). Включённые моды применяются при запуске игры и при
//! каждом изменении списка; начатые матчи не меняются.

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, RwLock};

use godot::classes::file_access::ModeFlags;
use godot::classes::{DirAccess, FileAccess, ZipReader};
use godot::prelude::*;
use serde_json::{Map, Value};

use crate::assets::Src;
use crate::profile::{Faction, FactionInfo, MapInfo};
use crate::rules::{self, BKind, BuildingDef, Cost, Dmg, Kind, Missile, ModeRules, Res, UnitDef, Versus};

/// Версия формата модов, которую понимает игра (поле `api` в mod.json).
pub const API_VERSION: u64 = 2;
/// Самый большой архив мода, байт.
pub const MAX_ZIP_BYTES: usize = 100 * 1024 * 1024;

/// Один мод из папки модов.
#[derive(Clone, Debug)]
pub struct ModInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub file: String,
    pub enabled: bool,
    /// Ошибки (мод не подключается) и замечания (часть мода пропущена, остальное работает).
    pub errors: Vec<String>,
    pub notes: Vec<String>,
    pub manifest: Value,
    /// Папка-обёртка в архиве («» или «имя/») и все файлы архива.
    pub root: String,
    pub files: Vec<String>,
}

/// Кнопка, добавленная модом в главное меню (`menu_buttons` в mod.json).
#[derive(Clone, Debug, PartialEq)]
pub struct MenuButtonDef {
    pub title: String,
    pub about: String,
    pub action: MenuAction,
}

/// Действие кнопки главного меню: открыть ссылку, перейти на экран меню или начать матч в режиме мода.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    Url(String),
    Screen(String),
    Mode(String),
}

static MENU_BUTTONS: LazyLock<RwLock<Vec<MenuButtonDef>>> = LazyLock::new(|| RwLock::new(Vec::new()));
static MENU_BACKGROUND: LazyLock<RwLock<Option<String>>> = LazyLock::new(|| RwLock::new(None));

/// Кнопки главного меню из включённых модов (в порядке модов и записей в `menu_buttons`).
pub fn menu_buttons() -> Vec<MenuButtonDef> {
    MENU_BUTTONS.read().map(|g| g.clone()).unwrap_or_default()
}

fn set_menu_buttons(buttons: Vec<MenuButtonDef>) {
    if let Ok(mut g) = MENU_BUTTONS.write() {
        *g = buttons;
    }
}

/// Картинка поверх 3D-фона главного меню (`menu_background` в mod.json); `None` — фон как обычно.
pub fn menu_background() -> Option<String> {
    MENU_BACKGROUND.read().ok().and_then(|g| g.clone())
}

fn set_menu_background(path: Option<String>) {
    if let Ok(mut g) = MENU_BACKGROUND.write() {
        *g = path;
    }
}

impl ModInfo {
    /// «Название 1.0 · Автор».
    pub fn label(&self) -> String {
        let mut s = if self.name.is_empty() { self.id.clone() } else { self.name.clone() };
        if !self.version.is_empty() {
            s += &format!(" {}", self.version);
        }
        if !self.author.is_empty() {
            s += &format!(" · {}", self.author);
        }
        s
    }

    /// Что мод добавляет и меняет — одной строкой для экрана «Моды».
    pub fn summary(&self) -> String {
        let m = &self.manifest;
        let n_obj = |k: &str| m.get(k).and_then(|v| v.as_object()).map_or(0, |o| o.len());
        let n_arr = |k: &str| m.get(k).and_then(|v| v.as_array()).map_or(0, |a| a.len());
        let added: usize = m.get("add_units").and_then(|v| v.as_object()).map_or(0, |o| o.values().filter_map(|a| a.as_array()).map(|a| a.len()).sum());
        let assets = self.files.iter().filter(|f| f.starts_with(&format!("{}assets/", self.root)) && !f.ends_with('/')).count()
            + n_obj("replace");
        let menu_bg = usize::from(m.get("menu_background").and_then(|v| v.as_str()).is_some_and(|p| !p.trim().is_empty()));
        let mut parts = vec![];
        for (n, what) in [
            (n_arr("factions"), "фракций"),
            (added, "новых юнитов"),
            (n_obj("units"), "изменённых юнитов"),
            (n_obj("buildings"), "изменённых зданий"),
            (n_arr("maps"), "карт"),
            (n_arr("modes"), "режимов"),
            (n_arr("menu_buttons"), "кнопок меню"),
            (menu_bg, "фон меню"),
            (assets, "заменённых файлов"),
        ] {
            if n > 0 {
                parts.push(format!("{what}: {n}"));
            }
        }
        parts.join(" · ")
    }
}

/// Папка модов (для проверок — AOT_MODS_DIR, чтобы не трогать настоящую).
pub fn dir() -> String {
    std::env::var("AOT_MODS_DIR").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "user://mods".to_string())
}

fn ensure_dir() {
    let d = dir();
    if !DirAccess::dir_exists_absolute(&d) {
        let _ = DirAccess::make_dir_recursive_absolute(&d);
    }
}

/// id: 2–40 символов, строчные латинские буквы, цифры, `_` и `-`.
pub fn valid_id(id: &str) -> bool {
    (2..=40).contains(&id.len()) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// Прочитать `mod.json` из zip (в корне или в единственной папке-обёртке): манифест, обёртка, файлы.
fn read_manifest(path: &str) -> Result<(Value, String, Vec<String>), String> {
    let mut zip = ZipReader::new_gd();
    if zip.open(path) != godot::global::Error::OK {
        return Err("не удалось открыть архив".into());
    }
    let files: Vec<String> = zip.get_files().as_slice().iter().map(|s| s.to_string()).collect();
    let name = if files.iter().any(|f| f == "mod.json") {
        Some("mod.json".to_string())
    } else {
        files.iter().find(|f| f.ends_with("/mod.json") && f.matches('/').count() == 1).cloned()
    };
    let Some(name) = name else {
        zip.close();
        return Err("в архиве нет mod.json".into());
    };
    let bytes = zip.read_file(&name);
    zip.close();
    let root = name.trim_end_matches("mod.json").to_string();
    let text = String::from_utf8_lossy(bytes.as_slice()).trim_start_matches('\u{feff}').to_string();
    let v = serde_json::from_str::<Value>(&text).map_err(|e| format!("mod.json не читается: {e}"))?;
    Ok((v, root, files))
}

/// Все моды из папки (zip-архивы; имена с `_` в начале пропускаются). `disabled` — выключенные игроком.
pub fn scan(disabled: &[String]) -> Vec<ModInfo> {
    ensure_dir();
    let d = dir();
    let mut out = vec![];
    let mut names: Vec<String> = DirAccess::get_files_at(&d).as_slice().iter().map(|s| s.to_string()).collect();
    names.sort();
    for file in names {
        if !file.to_lowercase().ends_with(".zip") || file.starts_with('_') {
            continue;
        }
        let path = format!("{d}/{file}");
        let mut m = ModInfo {
            id: file.trim_end_matches(".zip").to_string(),
            name: String::new(),
            version: String::new(),
            author: String::new(),
            description: String::new(),
            file: path.clone(),
            enabled: false,
            errors: vec![],
            notes: vec![],
            manifest: Value::Null,
            root: String::new(),
            files: vec![],
        };
        match read_manifest(&path) {
            Ok((v, root, files)) => {
                let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
                m.id = s("id");
                m.name = s("name");
                m.version = s("version");
                m.author = s("author");
                m.description = s("description");
                if !valid_id(&m.id) {
                    m.errors.push(format!("id мода «{}» не подходит: 2–40 символов, строчные латинские буквы, цифры, _ и -", m.id));
                }
                let api = v.get("api").and_then(|x| x.as_u64()).unwrap_or(1);
                if api > API_VERSION {
                    m.errors.push(format!("мод сделан для более новой версии игры (api {api}, у игры {API_VERSION})"));
                }
                m.manifest = v;
                m.root = root;
                m.files = files;
            }
            Err(e) => m.errors.push(e),
        }
        m.enabled = m.errors.is_empty() && !disabled.contains(&m.id);
        if out.iter().any(|o: &ModInfo| o.id == m.id) {
            m.errors.push("мод с таким id уже есть — этот не подключается".into());
            m.enabled = false;
        }
        out.push(m);
    }
    out
}

/// Установить мод из байтов zip-архива (скачанного по ссылке). Ok: (id, название, обновлён ли старый).
pub fn install_zip_bytes(bytes: &[u8]) -> Result<(String, String, bool), String> {
    if bytes.len() > MAX_ZIP_BYTES {
        return Err("Архив слишком большой (больше 100 МБ).".into());
    }
    ensure_dir();
    let d = dir();
    let temp = format!("{d}/_incoming.zip");
    {
        let Some(mut f) = FileAccess::open(&temp, ModeFlags::WRITE) else {
            return Err("Не удалось записать файл в папку модов.".into());
        };
        f.store_buffer(&PackedByteArray::from(bytes));
        f.close();
    }
    let manifest = match read_manifest(&temp) {
        Ok((v, _, _)) => v,
        Err(e) => {
            let _ = DirAccess::remove_absolute(&temp);
            return Err(format!("Это не zip-архив мода ({e})."));
        }
    };
    let id = manifest.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if !valid_id(&id) {
        let _ = DirAccess::remove_absolute(&temp);
        return Err("В архиве нет правильного mod.json (нужен id латиницей).".into());
    }
    let name = manifest.get("name").and_then(|x| x.as_str()).unwrap_or(&id).to_string();
    let target = format!("{d}/{id}.zip");
    let replaced = FileAccess::file_exists(&target);
    if replaced {
        let _ = DirAccess::remove_absolute(&target);
    }
    if DirAccess::rename_absolute(&temp, &target) != godot::global::Error::OK {
        let _ = DirAccess::remove_absolute(&temp);
        return Err("Не удалось сохранить мод в папку модов.".into());
    }
    Ok((id, name, replaced))
}

/// Удалить мод (его zip).
pub fn remove(m: &ModInfo) -> bool {
    DirAccess::remove_absolute(&m.file) == godot::global::Error::OK
}

// ---------------------------------------------------------------------------- разбор данных мода

/// Строки из модов живут всю игру (на них ссылаются таблицы): одна копия на каждую разную строку.
fn leak(s: &str) -> &'static str {
    static POOL: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
    let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(&x) = pool.get(s) {
        return x;
    }
    let x: &'static str = Box::leak(s.to_string().into_boxed_str());
    pool.insert(x);
    x
}

/// Путь к файлу из mod.json: `res://…` — файл игры, `mod://…` — как есть, иначе — файл этого мода.
fn resolve(mod_id: &str, p: &str) -> String {
    if p.starts_with("res://") || p.starts_with("mod://") {
        p.to_string()
    } else {
        format!("mod://{mod_id}/{}", p.trim_start_matches("./").trim_start_matches('/'))
    }
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn parse_kind(s: &str) -> Option<Kind> {
    Some(match s {
        "worker" => Kind::Worker,
        "infantry" => Kind::Infantry,
        "ranged" => Kind::Ranged,
        "cavalry" => Kind::Cavalry,
        "siege" => Kind::Siege,
        "fishing_boat" => Kind::FishingBoat,
        "warship" => Kind::Warship,
        "transport" => Kind::Transport,
        _ => return None,
    })
}

fn parse_bkind(s: &str) -> Option<BKind> {
    Some(match s {
        "town_center" => BKind::TownCenter,
        "house" => BKind::House,
        "store_all" => BKind::StoreAll,
        "store_wood" => BKind::StoreWood,
        "store_stone" => BKind::StoreStone,
        "store_food" => BKind::StoreFood,
        "barracks" => BKind::Barracks,
        "stable" => BKind::Stable,
        "siege_workshop" => BKind::SiegeWorkshop,
        "wall" => BKind::Wall,
        "gate" => BKind::Gate,
        "tower" => BKind::Tower,
        "port" => BKind::Port,
        "farm" => BKind::Farm,
        _ => return None,
    })
}

fn parse_dmg(s: &str) -> Option<Dmg> {
    Some(match s {
        "cut" => Dmg::Cut,
        "pierce" => Dmg::Pierce,
        "siege" => Dmg::Siege,
        _ => return None,
    })
}

fn parse_versus(s: &str) -> Option<Versus> {
    Some(match s {
        "none" => Versus::None,
        "cavalry" => Versus::Cavalry,
        "ranged" => Versus::Ranged,
        "infantry" => Versus::Infantry,
        "melee_infantry" => Versus::MeleeInfantry,
        "buildings" => Versus::Buildings,
        _ => return None,
    })
}

fn parse_missile(s: &str) -> Option<Option<Missile>> {
    Some(match s {
        "none" => None,
        "arrow" => Some(Missile::Arrow),
        "bolt" => Some(Missile::Bolt),
        "big_bolt" => Some(Missile::BigBolt),
        "axe" => Some(Missile::Axe),
        "stone" => Some(Missile::Stone),
        "boulder" => Some(Missile::Boulder),
        _ => return None,
    })
}

fn parse_res(s: &str) -> Option<Res> {
    Some(match s {
        "food" => Res::Food,
        "wood" => Res::Wood,
        "stone" => Res::Stone,
        "metal" => Res::Metal,
        _ => return None,
    })
}

/// Встроенная фракция по имени из mod.json (scandinavians / aztecs / chinese).
fn builtin_faction(s: &str) -> Option<Faction> {
    match s.to_lowercase().as_str() {
        "scandinavians" => Some(Faction::Scandinavians),
        "aztecs" => Some(Faction::Aztecs),
        "chinese" => Some(Faction::Chinese),
        _ => None,
    }
}

fn patch_cost(c: &mut Cost, v: &Value) {
    let Some(o) = v.as_object() else { return };
    let g = |k: &str, old: i32| o.get(k).and_then(num).map_or(old, |x| x.max(0.0) as i32);
    c.food = g("food", c.food);
    c.wood = g("wood", c.wood);
    c.stone = g("stone", c.stone);
    c.metal = g("metal", c.metal);
}

/// Поменять поля юнита по объекту из mod.json; непонятное — в замечания.
fn patch_unit(def: &mut UnitDef, p: &Value, mod_id: &str, notes: &mut Vec<String>) {
    let Some(o) = p.as_object() else { return };
    for (k, v) in o {
        let id = def.id;
        let bad = |notes: &mut Vec<String>| notes.push(format!("юнит {id}: поле «{k}» не понято — пропущено"));
        match k.as_str() {
            "id" | "from" => {}
            "title" => match v.as_str() {
                Some(t) => def.title = leak(t),
                None => bad(notes),
            },
            "kind" => match v.as_str().and_then(parse_kind) {
                Some(x) => def.kind = x,
                None => bad(notes),
            },
            "trained_in" => match v.as_str().and_then(parse_bkind) {
                Some(x) => def.trained_in = x,
                None => bad(notes),
            },
            "cost" => patch_cost(&mut def.cost, v),
            "pop" => def.pop = v.as_f64().map_or(def.pop, |x| x.clamp(0.0, 20.0) as i32),
            "hp" => def.hp = v.as_f64().map_or(def.hp, |x| x.clamp(1.0, 1e6) as i32),
            "speed" => def.speed = v.as_f64().map_or(def.speed, |x| x.clamp(0.1, 10.0) as f32),
            "attack" => {
                if let Some(a) = v.as_array() {
                    if let (Some(lo), Some(hi)) = (a.first().and_then(num), a.get(1).and_then(num)) {
                        def.attack = (lo.max(0.0) as i32, hi.max(lo).max(0.0) as i32);
                    }
                }
            }
            "damage_type" => match v.as_str().and_then(parse_dmg) {
                Some(x) => def.dmg = x,
                None => bad(notes),
            },
            "bonus" => {
                let vs = v.get("vs").and_then(|x| x.as_str()).and_then(parse_versus).unwrap_or(def.bonus.0);
                let val = v.get("value").and_then(num).map_or(def.bonus.1, |x| x as i32);
                def.bonus = (vs, val);
            }
            "range" => def.range = v.as_f64().map_or(def.range, |x| x.clamp(0.0, 30.0) as f32),
            "accuracy" => def.accuracy = v.as_f64().map_or(def.accuracy, |x| x.clamp(0.0, 1.0) as f32),
            "armor" => {
                if let Some(a) = v.as_array() {
                    let g = |k: usize, old: f32| a.get(k).and_then(num).map_or(old, |x| x.clamp(0.0, 0.99) as f32);
                    def.armor = (g(0, def.armor.0), g(1, def.armor.1), g(2, def.armor.2));
                }
            }
            "model" => match v.as_str() {
                Some(m) => def.model_path = Some(leak(&resolve(mod_id, m))),
                None => bad(notes),
            },
            "missile" => match v.as_str().and_then(parse_missile) {
                Some(m) => def.shot = Some(m),
                None => bad(notes),
            },
            "missile_model" => match v.as_str() {
                Some(m) => def.shot_model = Some(leak(&resolve(mod_id, m))),
                None => bad(notes),
            },
            "build_speed" => def.build = v.as_f64().map_or(def.build, |x| x.clamp(0.0, 20.0) as f32),
            _ => bad(notes),
        }
    }
}

fn patch_building(def: &mut BuildingDef, p: &Value, mod_id: &str, notes: &mut Vec<String>) {
    let Some(o) = p.as_object() else { return };
    for (k, v) in o {
        match k.as_str() {
            "title" => def.title = v.as_str().map_or(def.title, leak),
            "cost" => patch_cost(&mut def.cost, v),
            "pop" => def.pop = v.as_f64().map_or(def.pop, |x| x.clamp(0.0, 50.0) as i32),
            "hp" => def.hp = v.as_f64().map_or(def.hp, |x| x.clamp(1.0, 1e6) as i32),
            "size" => def.size = v.as_f64().map_or(def.size, |x| x.clamp(1.0, 8.0) as i32),
            "model" => def.model_path = v.as_str().map(|m| leak(&resolve(mod_id, m))).or(def.model_path),
            "accepts" => {
                let list: Vec<Res> = v.as_array().map_or(vec![], |a| a.iter().filter_map(|x| x.as_str().and_then(parse_res)).collect());
                def.accepts = Box::leak(list.into_boxed_slice());
            }
            _ => notes.push(format!("здание {}: поле «{k}» не понято — пропущено", def.id)),
        }
    }
}

/// Название вида здания в mod.json (как в `parse_bkind`).
fn bkind_name(k: BKind) -> &'static str {
    match k {
        BKind::TownCenter => "town_center",
        BKind::House => "house",
        BKind::StoreAll => "store_all",
        BKind::StoreWood => "store_wood",
        BKind::StoreStone => "store_stone",
        BKind::StoreFood => "store_food",
        BKind::Barracks => "barracks",
        BKind::Stable => "stable",
        BKind::SiegeWorkshop => "siege_workshop",
        BKind::Wall => "wall",
        BKind::Gate => "gate",
        BKind::Tower => "tower",
        BKind::Port => "port",
        BKind::Farm => "farm",
    }
}

type Table = (Vec<UnitDef>, Vec<BuildingDef>);

/// Найти юнит-основу по id: сначала в фракции `prefer`, потом во всех. Возвращает копию, у которой модель
/// записана полным путём (копия может получить другой id или попасть в другую фракцию).
fn find_proto(tables: &[Table], infos: &[FactionInfo], prefer: usize, id: &str) -> Option<UnitDef> {
    let order = std::iter::once(prefer).chain((0..tables.len()).filter(|&k| k != prefer));
    for k in order {
        if let Some(d) = tables.get(k).and_then(|t| t.0.iter().find(|d| d.id == id)) {
            let mut d = d.clone();
            if d.model_path.is_none() {
                let dir = infos.get(k).map_or("scandinavians", |i| i.dir);
                d.model_path = Some(leak(&match d.id {
                    "transport_canoe" | "transport_junk" => d.model(Faction(k as u8).base()),
                    _ => format!("res://assets/models/{dir}/{0}/{0}.glb", d.id),
                }));
            }
            return Some(d);
        }
    }
    None
}

/// Юнит из записи mod.json: строка «id» (взять как есть) или объект с `id` и, для нового юнита, `from`.
fn unit_entry(tables: &[Table], infos: &[FactionInfo], fk: usize, e: &Value, mod_id: &str, notes: &mut Vec<String>) -> Option<UnitDef> {
    let (id, obj) = match e {
        Value::String(s) => (s.clone(), Value::Object(Map::new())),
        Value::Object(o) => (o.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(), e.clone()),
        _ => return None,
    };
    if !valid_id(&id) {
        notes.push(format!("юнит «{id}»: id должен быть латиницей (2–40 символов) — пропущен"));
        return None;
    }
    let from = obj.get("from").and_then(|x| x.as_str()).unwrap_or(&id).to_string();
    let Some(mut d) = find_proto(tables, infos, fk, &from) else {
        notes.push(format!("юнит «{id}»: нет юнита-основы «{from}» (поле from) — пропущен"));
        return None;
    };
    d.id = leak(&id);
    patch_unit(&mut d, &obj, mod_id, notes);
    Some(d)
}

/// Добытчик — первый в списке юнитов фракции (его нанимают на старте).
fn worker_first(units: &mut Vec<UnitDef>) -> bool {
    match units.iter().position(|u| u.kind == Kind::Worker) {
        Some(k) => {
            let w = units.remove(k);
            units.insert(0, w);
            true
        }
        None => false,
    }
}

/// Кнопки главного меню из раздела `menu_buttons`. Режимы кнопок `mode` проверяются по всем
/// включённым модам (режим может быть объявлен в любом из них).
fn parse_menu_buttons(man: &Value, modes: &[ModeRules], notes: &mut Vec<String>) -> Vec<MenuButtonDef> {
    let Some(v) = man.get("menu_buttons") else { return vec![] };
    let Some(arr) = v.as_array() else {
        notes.push("menu_buttons: нужен список кнопок — пропущено".into());
        return vec![];
    };
    let mut out = vec![];
    for (i, item) in arr.iter().enumerate() {
        let Some(o) = item.as_object() else {
            notes.push(format!("кнопка меню №{}: нужен объект — пропущена", i + 1));
            continue;
        };
        let title = o.get("title").and_then(|x| x.as_str()).map(str::trim).unwrap_or("");
        if title.is_empty() {
            notes.push(format!("кнопка меню №{}: пустое поле title — пропущена", i + 1));
            continue;
        }
        let about = o.get("about").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
        let action = o.get("action").and_then(|x| x.as_str()).unwrap_or("");
        let parsed = match action {
            "url" => {
                let url = o.get("url").and_then(|x| x.as_str()).map(str::trim).unwrap_or("");
                if url.starts_with("https://") {
                    Some(MenuAction::Url(url.to_string()))
                } else {
                    notes.push(format!("кнопка меню «{title}»: url должен начинаться с https:// — пропущена"));
                    None
                }
            }
            "screen" => {
                let name = o.get("screen").and_then(|x| x.as_str()).unwrap_or("");
                if matches!(name, "new_game" | "load" | "mods" | "settings" | "maps" | "factions") {
                    Some(MenuAction::Screen(name.to_string()))
                } else {
                    notes.push(format!(
                        "кнопка меню «{title}»: экран «{name}» не понят (new_game, load, mods, settings, maps, factions) — пропущена"
                    ));
                    None
                }
            }
            "mode" => {
                let mode = o.get("mode").and_then(|x| x.as_str()).unwrap_or("");
                if modes.iter().any(|m| m.id == mode) {
                    Some(MenuAction::Mode(mode.to_string()))
                } else {
                    notes.push(format!("кнопка меню «{title}»: нет режима «{mode}» — пропущена"));
                    None
                }
            }
            "" => {
                notes.push(format!("кнопка меню «{title}»: не задано действие action — пропущена"));
                None
            }
            other => {
                notes.push(format!("кнопка меню «{title}»: действие «{other}» не понято — пропущена"));
                None
            }
        };
        if let Some(action) = parsed {
            out.push(MenuButtonDef { title: title.to_string(), about, action });
        }
    }
    out
}

/// Применить включённые моды: файлы, таблицы юнитов и зданий, фракции, карты, режимы.
pub fn apply(mods: &mut [ModInfo]) {
    let mut overrides: HashMap<String, Src> = HashMap::new();
    let mut tables: Vec<Table> = Faction::BUILTIN.iter().map(|&f| (rules::base_units(f).to_vec(), rules::base_buildings(f).to_vec())).collect();
    let mut infos: Vec<FactionInfo> = Faction::BUILTIN.iter().map(|f| f.info()).collect();
    let mut maps: Vec<MapInfo> = vec![];
    let mut modes: Vec<ModeRules> = vec![];
    let mut menu_bg: Option<String> = None;
    let mut changed = false;
    for m in mods.iter_mut().filter(|m| m.enabled) {
        let id = m.id.clone();
        let man = m.manifest.clone();
        let mut notes = vec![];
        // файлы: всё из архива доступно как mod://<id>/…, а лежащее в assets/ заменяет файлы игры
        for f in &m.files {
            if f.ends_with('/') || !f.starts_with(&m.root) {
                continue;
            }
            let rel = &f[m.root.len()..];
            let src = Src { zip: m.file.clone(), inner: f.clone() };
            overrides.insert(format!("mod://{id}/{rel}"), src.clone());
            if rel.starts_with("assets/") {
                overrides.insert(format!("res://{rel}"), src);
            }
        }
        if let Some(rep) = man.get("replace").and_then(|v| v.as_object()) {
            for (game, inner) in rep {
                let Some(inner) = inner.as_str() else { continue };
                let full = format!("{}{}", m.root, inner.trim_start_matches("./").trim_start_matches('/'));
                if !game.starts_with("res://") || !m.files.contains(&full) {
                    notes.push(format!("замена «{game}»: нет файла «{inner}» в архиве или путь не res:// — пропущена"));
                    continue;
                }
                overrides.insert(game.clone(), Src { zip: m.file.clone(), inner: full });
            }
        }
        // картинка на фон главного меню (поверх 3D-сцены)
        if let Some(bg) = man.get("menu_background") {
            match bg.as_str().map(str::trim).filter(|p| !p.is_empty()) {
                Some(p) => {
                    let path = resolve(&id, p);
                    let present = overrides.contains_key(&path) || (!p.starts_with("mod://") && crate::assets::exists(&path));
                    if present {
                        menu_bg = Some(path);
                    } else {
                        notes.push(format!("фон меню «{p}»: нет файла «{p}» в архиве или игре — пропущен"));
                    }
                }
                None => notes.push("фон меню: menu_background должен быть путём к картинке — пропущен".into()),
            }
        }
        // новые фракции
        for fv in man.get("factions").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
            let key = fv.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            if !valid_id(&key) || infos.iter().any(|i| i.key.eq_ignore_ascii_case(&key)) {
                notes.push(format!("фракция «{key}»: id не подходит или уже занят — пропущена"));
                continue;
            }
            let base = fv.get("base").and_then(|x| x.as_str()).and_then(builtin_faction).unwrap_or(Faction::Scandinavians);
            let bk = base.0 as usize;
            let mut units: Vec<UnitDef> = match fv.get("units").and_then(|v| v.as_array()) {
                Some(list) => list.iter().filter_map(|e| unit_entry(&tables, &infos, bk, e, &id, &mut notes)).collect(),
                None => tables[bk].0.iter().map(|d| find_proto(&tables, &infos, bk, d.id).unwrap_or_else(|| d.clone())).collect(),
            };
            if let Some(rm) = fv.get("remove_units").and_then(|v| v.as_array()) {
                units.retain(|u| !rm.iter().any(|r| r.as_str() == Some(u.id)));
            }
            let mut seen = HashSet::new();
            units.retain(|u| seen.insert(u.id));
            if !worker_first(&mut units) {
                notes.push(format!("фракция «{key}»: нет добытчика (юнит с kind \"worker\") — пропущена"));
                continue;
            }
            let mut blds = tables[bk].1.clone();
            for b in blds.iter_mut().filter(|b| b.model_path.is_none()) {
                b.model_path = Some(leak(&b.model(base)));
            }
            if let Some(bo) = fv.get("buildings").and_then(|v| v.as_object()) {
                for (k, p) in bo {
                    let mut hit = false;
                    for b in blds.iter_mut().filter(|b| b.id == k || bkind_name(b.kind) == k) {
                        patch_building(b, p, &id, &mut notes);
                        hit = true;
                    }
                    if !hit {
                        notes.push(format!("фракция «{key}»: нет здания «{k}» — пропущено"));
                    }
                }
            }
            if let Some(rm) = fv.get("remove_buildings").and_then(|v| v.as_array()) {
                blds.retain(|b| b.kind == BKind::TownCenter || !rm.iter().any(|r| r.as_str() == Some(b.id) || r.as_str() == Some(bkind_name(b.kind))));
            }
            let bi = infos[bk].clone();
            let s = |k: &str| fv.get(k).and_then(|x| x.as_str()).map(|t| t.to_string());
            let music = fv.get("music");
            let track = |k: &str| music.and_then(|m| m.get(k)).and_then(|x| x.as_str()).map(|p| resolve(&id, p));
            infos.push(FactionInfo {
                key: leak(&key),
                title: leak(&s("title").unwrap_or_else(|| key.clone())),
                about: leak(&s("about").unwrap_or_default()),
                dir: bi.dir,
                base: base.0,
                metal: leak(&s("metal").unwrap_or_else(|| bi.metal.to_string())),
                preview: s("preview").map_or_else(|| bi.preview.clone(), |p| resolve(&id, &p)),
                music_calm: track("calm"),
                music_battle: track("battle"),
            });
            tables.push((units, blds));
            changed = true;
        }
        // новые юниты в фракциях: {"scandinavians": [...], "<id фракции из мода>": [...], "all": [...]}
        if let Some(add) = man.get("add_units").and_then(|v| v.as_object()) {
            for (fname, list) in add {
                let targets: Vec<usize> = if fname == "all" {
                    (0..tables.len()).collect()
                } else if let Some(f) = builtin_faction(fname) {
                    vec![f.0 as usize]
                } else if let Some(k) = infos.iter().position(|i| i.key == fname) {
                    vec![k]
                } else {
                    notes.push(format!("add_units: нет фракции «{fname}» — пропущено"));
                    continue;
                };
                for fk in targets {
                    for e in list.as_array().cloned().unwrap_or_default() {
                        if let Some(d) = unit_entry(&tables, &infos, fk, &e, &id, &mut notes) {
                            let t = &mut tables[fk].0;
                            match t.iter().position(|u| u.id == d.id) {
                                Some(k) => t[k] = d,
                                None => t.push(d),
                            }
                            changed = true;
                        }
                    }
                }
            }
        }
        // изменения юнитов во всех фракциях по id
        if let Some(units) = man.get("units").and_then(|u| u.as_object()) {
            for (uid, patch) in units {
                let mut found = false;
                for t in tables.iter_mut() {
                    for def in t.0.iter_mut().filter(|d| d.id == uid) {
                        patch_unit(def, patch, &id, &mut notes);
                        found = true;
                    }
                }
                changed |= found;
                if !found {
                    notes.push(format!("нет юнита «{uid}» — пропущен"));
                }
            }
        }
        // изменения зданий во всех фракциях: по id здания (great_hut) или по виду (barracks)
        if let Some(blds) = man.get("buildings").and_then(|u| u.as_object()) {
            for (bid, patch) in blds {
                let mut found = false;
                for t in tables.iter_mut() {
                    for def in t.1.iter_mut().filter(|d| d.id == bid || bkind_name(d.kind) == bid) {
                        patch_building(def, patch, &id, &mut notes);
                        found = true;
                    }
                }
                changed |= found;
                if !found {
                    notes.push(format!("нет здания «{bid}» — пропущено"));
                }
            }
        }
        // карты: файлы — в архиве по путям assets/maps/<id>/<id>.json и assets/ui/maps/<id>.png
        for mv in man.get("maps").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
            let mid = mv.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let json = format!("res://assets/maps/{mid}/{mid}.json");
            if !valid_id(&mid) || !overrides.contains_key(&json) {
                notes.push(format!("карта «{mid}»: нужен id латиницей и файл assets/maps/{mid}/{mid}.json в архиве — пропущена"));
                continue;
            }
            let s = |k: &str| mv.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
            let title = if s("title").is_empty() { mid.clone() } else { s("title") };
            maps.retain(|m| m.id != mid);
            maps.push(MapInfo { id: leak(&mid), title: leak(&title), about: leak(&s("about")) });
        }
        // режимы
        for mv in man.get("modes").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
            match serde_json::from_value::<ModeRules>(mv.clone()) {
                Ok(mut r) if valid_id(&r.id) => {
                    if r.title.is_empty() {
                        r.title = r.id.clone();
                    }
                    modes.retain(|x| x.id != r.id);
                    modes.push(r);
                }
                Ok(r) => notes.push(format!("режим «{}»: id должен быть латиницей — пропущен", r.id)),
                Err(e) => notes.push(format!("режим не читается: {e}")),
            }
        }
        m.notes.extend(notes);
    }
    // кнопки главного меню — после разбора всех режимов, чтобы можно было ссылаться на режим любого мода
    let mut buttons = vec![];
    for m in mods.iter_mut().filter(|m| m.enabled) {
        let mut notes = vec![];
        let parsed = parse_menu_buttons(&m.manifest, &modes, &mut notes);
        buttons.extend(parsed);
        m.notes.extend(notes);
    }
    let files = overrides.len();
    crate::assets::set_overrides(overrides);
    let extra: Vec<FactionInfo> = infos.split_off(3);
    rules::set_tables(if changed { Some(tables) } else { None });
    crate::profile::set_factions(extra);
    crate::profile::set_maps(maps);
    rules::set_mod_modes(modes);
    set_menu_buttons(buttons);
    set_menu_background(menu_bg);
    if std::env::var("AOT_MODS_DIR").is_ok() {
        godot_print!(
            "моды применены: фракций {}, карт {}, режимов {}, файлов {files}",
            Faction::count(),
            crate::profile::maps().len(),
            rules::mod_modes().len()
        );
    }
}

/// При запуске игры: найти моды и применить включённые.
pub fn apply_installed() -> Vec<ModInfo> {
    let disabled = crate::profile::Profile::load().disabled_mods;
    let mut mods = scan(&disabled);
    apply(&mut mods);
    let on = mods.iter().filter(|m| m.enabled).count();
    if !mods.is_empty() {
        godot_print!("моды: найдено {}, включено {on}", mods.len());
    }
    // для проверок (своя папка модов): что изменено
    if std::env::var("AOT_MODS_DIR").is_ok() {
        for m in &mods {
            for n in &m.notes {
                godot_print!("мод {}: {n}", m.id);
            }
        }
        for f in Faction::all() {
            let base = rules::base_units(f.base());
            for b in rules::units(f) {
                let same = base.iter().find(|a| a.id == b.id).is_some_and(|a| a.hp == b.hp && a.attack == b.attack && a.cost == b.cost && a.title == b.title);
                if f.is_builtin() && same {
                    continue;
                }
                godot_print!("мод: [{}] {} «{}» hp {}, атака {:?}, цена {:?}, модель {}", f.title(), b.id, b.title, b.hp, b.attack, b.cost, b.model(f));
            }
        }
    }
    mods
}
