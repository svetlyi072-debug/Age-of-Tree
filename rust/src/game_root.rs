use godot::classes::display_server::WindowMode;
use godot::classes::{CanvasLayer, DisplayServer, INode3D, InputEvent, InputEventKey, Node3D};
use godot::global::Key;
use godot::prelude::*;

use crate::game::MatchNode;
use crate::menu::MainMenu;
use crate::menu_scene::MenuBackdrop;
use crate::profile::{self, MatchConfig};

/// Корневой узел главной сцены (`res://scenes/main.tscn`): главное меню, затем матч.
///
/// Переменные окружения для проверок без участия человека:
/// - `AOT_MAP=<id>` — сразу начать матч на карте, минуя меню (`AOT_FACTION=0..2`, `AOT_OPPONENTS=1..3`);
/// - `AOT_SCREENSHOT=<файл.png>` — через `AOT_FRAMES` кадров (90) сохранить снимок экрана и закрыться.
///   Игра запускается на весь экран (`display/window/size/mode` в project.godot); для снимков и проверок
///   в окне запускайте Godot с ключом `--windowed`.
///
/// F11 переключает полный экран и окно.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct GameRoot {
    base: Base<Node3D>,
    screenshot: Option<String>,
    shot_frame: u32,
    frames: u32,
    ui: Option<Gd<CanvasLayer>>,
    game: Option<Gd<MatchNode>>,
    /// Живой 3D-фон главного меню (стык трёх биомов и бои); убирается, когда начинается матч.
    backdrop: Option<Gd<MenuBackdrop>>,
    /// Открытое главное меню (для автопроверки выбора карт AOT_MAPTEST).
    menu: Option<Gd<MainMenu>>,
    test_frame: u32,
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|s| !s.is_empty())
}

/// Проверка ИИ: AOT_BEHAVIORS=c,d,a — поведение соперников по порядку (классика, защитник, нападающий).
fn behaviors_from_env() -> Vec<profile::Behavior> {
    env("AOT_BEHAVIORS")
        .map(|s| {
            s.split(',')
                .map(|x| match x.trim().chars().next() {
                    Some('d') => profile::Behavior::Defender,
                    Some('a') => profile::Behavior::Attacker,
                    _ => profile::Behavior::Classic,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn is_fullscreen(ds: &Gd<DisplayServer>) -> bool {
    matches!(ds.window_get_mode(), WindowMode::FULLSCREEN | WindowMode::EXCLUSIVE_FULLSCREEN)
}

/// Полный экран ↔ окно (F11). Из полного экрана выходим в окно 1600×900 по центру того же монитора
/// (меньше, если экран маленький), иначе окно могло бы выйти за край экрана.
fn toggle_fullscreen() {
    let mut ds = DisplayServer::singleton();
    if !is_fullscreen(&ds) {
        ds.window_set_mode(WindowMode::FULLSCREEN);
        return;
    }
    ds.window_set_mode(WindowMode::WINDOWED);
    let screen = ds.window_get_current_screen();
    let pos = ds.screen_get_position_ex().screen(screen).done();
    let size = ds.screen_get_size_ex().screen(screen).done();
    let win = Vector2i::new(1600.min(size.x - 120), 900.min(size.y - 160));
    ds.window_set_size(win);
    ds.window_set_position(Vector2i::new(pos.x + (size.x - win.x) / 2, pos.y + (size.y - win.y) / 2));
}

#[godot_api]
impl INode3D for GameRoot {
    fn ready(&mut self) {
        godot_print!("Age of Tree: Rust-расширение загружено");
        {
            let ds = DisplayServer::singleton();
            godot_print!("окно: режим {:?}, размер {}, на весь экран: {}", ds.window_get_mode(), ds.window_get_size(), is_fullscreen(&ds));
        }
        crate::cursor::set(crate::cursor::Cursor::Arrow);
        // моды: изменения юнитов из включённых модов — до начала любой партии
        crate::mods::apply_installed();
        self.screenshot = env("AOT_SCREENSHOT");
        // снимки для проверок — в окне 1600×900 (иначе тест закрывает весь экран; ключ --windowed
        // полноэкранную настройку проекта не перебивает)
        if self.screenshot.is_some() {
            let mut ds = DisplayServer::singleton();
            ds.window_set_mode(WindowMode::WINDOWED);
            ds.window_set_size(Vector2i::new(1600, 900));
            ds.window_set_position(Vector2i::new(40, 40));
        }
        // запись ролика (AOT_CINEMA + --write-movie): кадр 1920×1080 в окне
        if env("AOT_CINEMA").is_some() {
            let mut ds = DisplayServer::singleton();
            ds.window_set_mode(WindowMode::WINDOWED);
            ds.window_set_size(Vector2i::new(1920, 1080));
            ds.window_set_position(Vector2i::new(0, 0));
        }
        self.shot_frame = env("AOT_FRAMES").and_then(|s| s.parse().ok()).unwrap_or(90);
        let mut ui = CanvasLayer::new_alloc();
        ui.set_name("UI");
        self.base_mut().add_child(&ui);
        self.ui = Some(ui);
        // проверка загрузки: AOT_LOAD_SLOT=<1..3> (с AOT_SAVE_DIR) — сразу загрузить сохранение
        if let Some(save) = env("AOT_LOAD_SLOT").and_then(|s| s.parse::<usize>().ok()).and_then(|k| profile::read_save(k.saturating_sub(1))) {
            self.start_match(save.config, Some(save.state));
            return;
        }
        match env("AOT_MAP") {
            Some(id) => {
                let faction = env("AOT_FACTION").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let config = MatchConfig {
                    map: id,
                    faction: profile::Faction::nth(faction),
                    opponents: env("AOT_OPPONENTS").and_then(|s| s.parse().ok()).unwrap_or(1),
                    difficulty: profile::Difficulty::Normal,
                    nickname: "Игрок".into(),
                    fog: !env("AOT_NOFOG").is_some_and(|v| v == "1"),
                    teams: vec![],
                    mode: profile::Mode::Classic,
                    truce_min: 15,
                    behaviors: behaviors_from_env(),
                    // AOT_MODE=<id режима из мода>
                    rules: env("AOT_MODE").and_then(|id| crate::rules::mod_modes().into_iter().find(|m| m.id == id)).unwrap_or_default(),
                    daynight_min: env("AOT_DAYNIGHT").and_then(|v| v.parse().ok()).unwrap_or(0),
                };
                self.start_match(config, None);
            }
            None => self.show_menu(),
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(k) = event.try_cast::<InputEventKey>() {
            if k.is_pressed() && !k.is_echo() && k.get_keycode() == Key::F11 {
                toggle_fullscreen();
            }
        }
    }

    fn exit_tree(&mut self) {
        // курсор держит текстуру: без сброса Godot при выходе пишет об утечке
        crate::cursor::reset();
    }

    fn process(&mut self, _delta: f64) {
        if env("AOT_MAPTEST").is_some() {
            self.map_test();
        }
        let Some(path) = self.screenshot.clone() else { return };
        self.frames += 1;
        // серия снимков для проверки анимаций: AOT_SHOT_FROM=<кадр>, AOT_SHOT_EVERY=<шаг> — до AOT_FRAMES,
        // файлы <имя>_<кадр>.png
        if let (Some(from), Some(every)) = (env("AOT_SHOT_FROM").and_then(|s| s.parse::<u32>().ok()), env("AOT_SHOT_EVERY").and_then(|s| s.parse::<u32>().ok())) {
            if self.frames >= from && self.frames < self.shot_frame && (self.frames - from) % every.max(1) == 0 {
                if let Some(img) = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image()) {
                    img.save_png(&path.replace(".png", &format!("_{:04}.png", self.frames)));
                }
            }
        }
        if self.frames < self.shot_frame {
            return;
        }
        if let Some(img) = self.base().get_viewport().and_then(|v| v.get_texture()).and_then(|t| t.get_image()) {
            img.save_png(&path);
            let fps = godot::classes::Engine::singleton().get_frames_per_second();
            godot_print!("снимок экрана: {path} | FPS {fps:.0}");
        }
        self.base().get_tree().quit();
    }
}

impl GameRoot {
    fn clear_ui(&mut self) {
        if let Some(ui) = self.ui.as_mut() {
            for mut child in ui.get_children().iter_shared() {
                child.queue_free();
            }
        }
    }

    fn show_menu(&mut self) {
        self.clear_ui();
        if let Some(mut g) = self.game.take() {
            g.queue_free();
        }
        if self.backdrop.is_none() {
            let bd = MenuBackdrop::new_alloc();
            self.base_mut().add_child(&bd);
            self.backdrop = Some(bd);
        }
        let menu = MainMenu::new_alloc();
        let gd = self.to_gd();
        menu.signals().start_requested().connect_other(&gd, |this: &mut GameRoot, cfg: GString| {
            match serde_json::from_str::<MatchConfig>(&cfg.to_string()) {
                Ok(config) => this.start_match(config, None),
                Err(e) => {
                    godot_error!("плохие настройки матча: {e}");
                }
            }
        });
        menu.signals().load_requested().connect_other(&gd, |this: &mut GameRoot, slot: i32| {
            if let Some(save) = profile::read_save(slot as usize) {
                this.start_match(save.config, Some(save.state));
            }
        });
        if let Some(ui) = self.ui.as_mut() {
            ui.add_child(&menu);
        }
        self.menu = Some(menu);
    }

    /// Автопроверка выбора карт настоящими щелчками (AOT_MAPTEST=1): правая кнопка по карточке
    /// открывает «подробнее», Esc закрывает, левая выбирает карту и возвращает к новой игре.
    fn map_test(&mut self) {
        use godot::classes::{InputEventMouseButton, InputEventMouseMotion, Viewport};
        use godot::global::MouseButton as Mb;
        self.test_frame += 1;
        let f = self.test_frame;
        let Some(mut menu) = self.menu.clone() else { return };
        let Some(mut vp) = self.base().get_viewport() else { return };
        // ввод вернётся и в GameRoot::input: на время отправки держим base_mut(), это разрешает повторный вход
        let click = |vp: &mut Gd<Viewport>, pos: Vector2, button: Mb| {
            let mut mv = InputEventMouseMotion::new_gd();
            mv.set_position(pos);
            mv.set_global_position(pos);
            vp.push_input_ex(&mv).in_local_coords(true).done();
            for pressed in [true, false] {
                let mut ev = InputEventMouseButton::new_gd();
                ev.set_position(pos);
                ev.set_global_position(pos);
                ev.set_button_index(button);
                ev.set_pressed(pressed);
                vp.push_input_ex(&ev).in_local_coords(true).done();
            }
        };
        match f {
            5 => menu.bind_mut().test_open_maps(),
            10 => {
                let c = menu.bind().test_card_center(2).unwrap_or_default();
                let _reentry = self.base_mut();
                click(&mut vp, c, Mb::RIGHT);
            }
            14 => godot_print!("после ПКМ по Бейдзину: {}", menu.bind().test_state()),
            16 => {
                let mut k = InputEventKey::new_gd();
                k.set_keycode(Key::ESCAPE);
                k.set_pressed(true);
                let _reentry = self.base_mut();
                vp.push_input(&k);
            }
            20 => godot_print!("после Esc: {}", menu.bind().test_state()),
            24 => {
                let c = menu.bind().test_card_center(4).unwrap_or_default();
                let _reentry = self.base_mut();
                click(&mut vp, c, Mb::LEFT);
            }
            30 => godot_print!("после ЛКМ по Тикалю: {}", menu.bind().test_state()),
            32 => menu.bind_mut().test_open_factions(),
            36 => {
                let c = menu.bind().test_faction_center(2).unwrap_or_default();
                let _reentry = self.base_mut();
                click(&mut vp, c, Mb::RIGHT);
            }
            40 => godot_print!("после ПКМ по Китайцам: {}", menu.bind().test_state()),
            42 => {
                let mut k = InputEventKey::new_gd();
                k.set_keycode(Key::ESCAPE);
                k.set_pressed(true);
                let _reentry = self.base_mut();
                vp.push_input(&k);
            }
            46 => {
                let c = menu.bind().test_faction_center(1).unwrap_or_default();
                let _reentry = self.base_mut();
                click(&mut vp, c, Mb::LEFT);
            }
            52 => {
                godot_print!("после ЛКМ по Ацтекам: {}", menu.bind().test_state());
                self.base().get_tree().quit();
            }
            _ => {}
        }
    }

    fn start_match(&mut self, config: MatchConfig, state: Option<serde_json::Value>) {
        self.clear_ui();
        if let Some(mut bd) = self.backdrop.take() {
            bd.queue_free();
        }
        if let Some(mut old) = self.game.take() {
            old.queue_free();
        }
        let mut game = MatchNode::new_alloc();
        game.bind_mut().configure(config, state.filter(|s| !s.is_null()));
        let gd = self.to_gd();
        game.signals().finished().connect_other(&gd, |this: &mut GameRoot, _won: bool, _exit: bool| {
            this.show_menu();
        });
        self.base_mut().add_child(&game);
        self.game = Some(game);
    }
}
