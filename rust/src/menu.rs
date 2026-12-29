//! Главное меню (GDD §2): ссылки, «Новая игра», «Загрузить сохранение», «Моды», «Настройки».
//!
//! Весь интерфейс собирается кодом. Меню сообщает корню игры о старте сигналами
//! `start_requested(config_json)` и `load_requested(slot)`.
//!
//! Музыка меню играет по кругу, пока открыто меню (с началом матча меню удаляется — и музыка с ним);
//! галочка «Музыка» в настройках включает и выключает её сразу.

use godot::classes::control::{CursorShape, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::texture_button::StretchMode;
use godot::classes::texture_rect::{ExpandMode, StretchMode as RectStretch};
use godot::classes::{
    AudioStreamPlayer, Button, CenterContainer, CheckButton, ColorRect, Control, HBoxContainer, IControl, InputEventMouseButton,
    InputEventMouseMotion, ItemList, Label, LineEdit, Os, OptionButton, Texture2D, TextureButton, VBoxContainer, Gradient,
    GradientTexture2D, TextureRect, StyleBoxFlat, StyleBoxTexture, GridContainer, PanelContainer, InputEvent,
    InputEventKey, HttpRequest, ProjectSettings,
};
use godot::global::Key;
use godot::global::MouseButton;
use godot::builtin::Side;
use godot::global::HorizontalAlignment;
use godot::prelude::*;

use crate::music;
use crate::profile::{self, maps, Difficulty, Faction, MatchConfig, Profile, SAVE_SLOTS};

/// Сколько ИИ можно добавить в партию (игроков — на одного больше: до 12).
const MAX_AI: usize = 11;
const SITE_URL: &str = "https://in-yablonya.github.io/";
const YOUTUBE_URL: &str = "https://www.youtube.com/@game-rm7jk";
/// Значки ссылок справа вверху (`assets/ui/links`): путь, размер на экране, подсказка, адрес.
const LINKS: [(&str, (f32, f32), &str, &str); 2] = [
    ("res://assets/ui/links/site.png", (56.0, 56.0), "Наш сайт", SITE_URL),
    ("res://assets/ui/links/youtube.png", (80.0, 56.0), "YouTube", YOUTUBE_URL),
];
const GOLD: Color = Color::from_rgb(0.91, 0.85, 0.66);
/// Версия игры: показывается в главном меню (пусть игроки пишут её в отзывах).
pub const VERSION: &str = "0.2.0 beta";
/// Музыка главного меню и её громкость (дБ): трек сведён громко, в меню — чуть тише.
const MUSIC_DB: f32 = -6.0;

#[derive(GodotClass)]
#[class(base = Control)]
pub struct MainMenu {
    base: Base<Control>,
    profile: Profile,
    screens: Vec<Gd<Control>>,
    opponents: Option<Gd<OptionButton>>,
    difficulty: Option<Gd<OptionButton>>,
    /// Выбранная фракция (индекс в `Faction::ALL`), кнопка «Фракция» и карточки экрана выбора фракции.
    faction_sel: usize,
    faction_button: Option<Gd<Button>>,
    /// Большие карточки «Карта» и «Фракция» на экране новой игры (картинка и название выбранного).
    faction_card: Option<BigCard>,
    map_card: Option<BigCard>,
    faction_cards: Vec<Gd<Button>>,
    /// Режим партии и его длительность (строка видна только в перемирии).
    mode: Option<Gd<OptionButton>>,
    truce: Option<Gd<godot::classes::SpinBox>>,
    truce_row: Option<Gd<HBoxContainer>>,
    /// День и ночь: включены ли и через сколько минут сменяются (строка с минутами видна, только когда включены).
    daynight: Option<Gd<OptionButton>>,
    daynight_min: Option<Gd<godot::classes::SpinBox>>,
    daynight_row: Option<Gd<HBoxContainer>>,
    /// Выбранная карта (индекс в `MAPS`) и кнопка «Карта» на экране новой игры, открывающая выбор карт.
    map_sel: usize,
    map_button: Option<Gd<Button>>,
    /// Карточки экрана выбора карт и окно «подробнее» (правая кнопка мыши по карточке).
    map_cards: Vec<Gd<Button>>,
    details: Option<MapDetails>,
    /// Посчитанные из файлов карт ресурсы (для окна «подробнее»), по карте.
    map_stats: Vec<Option<String>>,
    fog: Option<Gd<OptionButton>>,
    /// Команда каждого ИИ (строки видны по числу противников) и подсказка, если врагов нет.
    teams: Vec<Gd<OptionButton>>,
    /// Поведение каждого ИИ (классика / защитник / нападающий).
    behaviors: Vec<Gd<OptionButton>>,
    team_rows: Vec<Gd<HBoxContainer>>,
    team_note: Option<Gd<Label>>,
    start: Option<Gd<Button>>,
    saves: Option<Gd<ItemList>>,
    music: Option<Gd<CheckButton>>,
    sfx: Option<Gd<CheckButton>>,
    nickname: Option<Gd<LineEdit>>,
    music_player: Option<Gd<AudioStreamPlayer>>,
    /// Кнопки-значки ссылок (для проверки щелчков) и счётчик кадров проверки (AOT_LINKTEST).
    links: Vec<Gd<Control>>,
    frame: u32,
    /// Экран «Моды»: найденные моды, элементы экрана и загрузка по ссылке.
    mods: Vec<crate::mods::ModInfo>,
    mods_ui: Option<ModsUi>,
    http: Option<Gd<HttpRequest>>,
    downloading: bool,
    /// Моды менялись — при выходе с экрана «Моды» меню собирается заново.
    mods_dirty: bool,
    /// Подложка под затемнением меню: сюда кладётся картинка `menu_background` из модов.
    bg_layer: Option<Gd<Control>>,
}

/// Элементы экрана «Моды».
struct ModsUi {
    list: Gd<ItemList>,
    empty: Gd<Label>,
    detail: Gd<Label>,
    toggle: Gd<Button>,
    remove: Gd<Button>,
    url: Gd<LineEdit>,
    download: Gd<Button>,
    status: Gd<Label>,
}

#[godot_api]
impl IControl for MainMenu {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            profile: Profile::load(),
            screens: Vec::new(),
            opponents: None,
            difficulty: None,
            faction_sel: 0,
            faction_button: None,
            faction_card: None,
            map_card: None,
            faction_cards: Vec::new(),
            mode: None,
            truce: None,
            truce_row: None,
            daynight: None,
            daynight_min: None,
            daynight_row: None,
            map_sel: 0,
            map_button: None,
            map_cards: Vec::new(),
            details: None,
            map_stats: vec![None; maps().len()],
            fog: None,
            teams: Vec::new(),
            behaviors: Vec::new(),
            team_rows: Vec::new(),
            team_note: None,
            start: None,
            saves: None,
            music: None,
            sfx: None,
            nickname: None,
            music_player: None,
            links: Vec::new(),
            frame: 0,
            mods: Vec::new(),
            mods_ui: None,
            http: None,
            downloading: false,
            mods_dirty: false,
            bg_layer: None,
        }
    }

    fn process(&mut self, _delta: f64) {
        if std::env::var("AOT_LINKTEST").is_ok() {
            self.link_test();
        }
        if self.downloading {
            self.show_download_progress();
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        // Esc закрывает окно «подробнее» о карте
        if let Ok(k) = event.try_cast::<InputEventKey>() {
            if k.is_pressed() && k.get_keycode() == Key::ESCAPE && self.details.as_ref().is_some_and(|d| d.root.is_visible()) {
                self.hide_details();
                if let Some(mut vp) = self.base().get_viewport() {
                    vp.set_input_as_handled();
                }
            }
        }
    }

    fn ready(&mut self) {
        self.base_mut().set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        // картинка мода поверх 3D-фона (если включён мод с menu_background) — ниже затемнения и кнопок
        let mut bg_layer = Control::new_alloc();
        bg_layer.set_name("MenuBackground");
        bg_layer.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        bg_layer.set_mouse_filter(MouseFilter::IGNORE);
        self.base_mut().add_child(&bg_layer);
        self.bg_layer = Some(bg_layer);
        self.refresh_menu_background();
        // за меню - живой 3D-фон (menu_scene.rs): лёгкое затемнение всего кадра и тёмная полоса
        // под колонкой кнопок, к краям прозрачная — бои по краям видны, надписи читаются
        let mut shade = ColorRect::new_alloc();
        shade.set_color(Color::from_rgba(0.03, 0.05, 0.04, 0.12));
        shade.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        shade.set_mouse_filter(MouseFilter::IGNORE);
        self.base_mut().add_child(&shade);
        let mut grad = Gradient::new_gd();
        // плавный спад к краям (несколько ступеней, чтобы не было видно границ полосы)
        let shade_at = |a: f32| Color::from_rgba(0.03, 0.06, 0.05, a);
        grad.set_offsets(&PackedFloat32Array::from(&[0.0f32, 0.12, 0.24, 0.36, 0.64, 0.76, 0.88, 1.0][..]));
        grad.set_colors(&PackedColorArray::from(
            &[shade_at(0.0), shade_at(0.12), shade_at(0.36), shade_at(0.52), shade_at(0.52), shade_at(0.36), shade_at(0.12), shade_at(0.0)][..],
        ));
        let mut tex = GradientTexture2D::new_gd();
        tex.set_gradient(&grad);
        tex.set_fill_from(Vector2::new(0.0, 0.5));
        tex.set_fill_to(Vector2::new(1.0, 0.5));
        tex.set_width(256);
        tex.set_height(4);
        let mut band = TextureRect::new_alloc();
        band.set_texture(&tex);
        band.set_expand_mode(ExpandMode::IGNORE_SIZE);
        band.set_stretch_mode(RectStretch::SCALE);
        band.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        band.set_anchor(Side::LEFT, 0.14);
        band.set_anchor(Side::RIGHT, 0.86);
        band.set_offset(Side::LEFT, 0.0);
        band.set_offset(Side::RIGHT, 0.0);
        band.set_mouse_filter(MouseFilter::IGNORE);
        self.base_mut().add_child(&band);
        self.build_top_bar();
        self.build_screens();
        // для снимков экрана: AOT_MENU=1..6 — сразу открыть этот экран меню (4 — выбор карт, 5 — выбор фракции, 6 — моды);
        // AOT_MAP_INFO=<0..5> / AOT_FACTION_INFO=<0..2> — ещё и окно «подробнее» об этой карте / фракции
        let first = std::env::var("AOT_MENU").ok().and_then(|s| s.parse::<usize>().ok()).filter(|&k| k < 7).unwrap_or(0);
        self.show_screen(first);
        if let Some(k) = std::env::var("AOT_MAP_INFO").ok().and_then(|s| s.parse::<usize>().ok()).filter(|&k| k < maps().len()) {
            self.show_details(k);
        }
        if let Some(k) = std::env::var("AOT_FACTION_INFO").ok().and_then(|s| s.parse::<usize>().ok()).filter(|&k| k < Faction::count()) {
            self.show_faction_details(k);
        }
        self.start_music();
        // для проверок: AOT_MOD_INSTALL=<путь к zip> — установить его так же, как скачанный по ссылке
        if let Ok(path) = std::env::var("AOT_MOD_INSTALL") {
            match std::fs::read(&path) {
                Ok(bytes) => self.install_downloaded(&bytes),
                Err(e) => godot_error!("AOT_MOD_INSTALL: {path}: {e}"),
            }
        }
    }
}

#[godot_api]
impl MainMenu {
    /// Нажата «Начать»: настройки матча в JSON (`profile::MatchConfig`).
    #[signal]
    pub fn start_requested(config: GString);

    /// Выбран слот сохранения для загрузки (0..2).
    #[signal]
    pub fn load_requested(slot: i32);
}

// ---------------------------------------------------------------------------- элементы
fn label(text: &str, size: i32) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.set_text(text);
    l.add_theme_font_size_override("font_size", size);
    l
}

/// Цвета кнопок меню: тёмно-синий в правом верхнем углу → светло-голубой в левом нижнем.
const BTN_DARK: Color = Color::from_rgb(0.04, 0.11, 0.33);
const BTN_LIGHT: Color = Color::from_rgb(0.53, 0.80, 0.96);
const BTN_NAVY_TEXT: Color = Color::from_rgb(0.02, 0.06, 0.18);

/// Фон кнопки — диагональный градиент от `dark` (правый верхний угол) к `light` (левый нижний).
fn gradient_box(dark: Color, light: Color) -> Gd<StyleBoxTexture> {
    let mut grad = Gradient::new_gd();
    grad.set_offsets(&PackedFloat32Array::from(&[0.0f32, 1.0][..]));
    grad.set_colors(&PackedColorArray::from(&[dark, light][..]));
    let mut tex = GradientTexture2D::new_gd();
    tex.set_gradient(&grad);
    tex.set_fill_from(Vector2::new(1.0, 0.0));
    tex.set_fill_to(Vector2::new(0.0, 1.0));
    tex.set_width(256);
    tex.set_height(64);
    let mut sb = StyleBoxTexture::new_gd();
    sb.set_texture(&tex);
    for side in [Side::LEFT, Side::RIGHT] {
        sb.set_content_margin(side, 18.0);
    }
    for side in [Side::TOP, Side::BOTTOM] {
        sb.set_content_margin(side, 6.0);
    }
    sb
}

fn button(text: &str) -> Gd<Button> {
    let mut b = Button::new_alloc();
    b.set_text(text);
    b.set_custom_minimum_size(Vector2::new(380.0, 56.0));
    b.add_theme_font_size_override("font_size", 26);
    paint_gradient(b.clone().upcast());
    b
}

/// Оформление кнопки меню (и выпадающего списка): градиент, состояния, белый текст с обводкой.
fn paint_gradient(mut b: Gd<Control>) {
    // градиент вместо серо-чёрного фона; под мышью — светлее, при нажатии — темнее
    let tint = |c: Color, k: f32| if k >= 0.0 { c.lerp(Color::WHITE, k as f64) } else { c.lerp(Color::BLACK, -k as f64) };
    b.add_theme_stylebox_override("normal", &gradient_box(BTN_DARK, BTN_LIGHT));
    b.add_theme_stylebox_override("hover", &gradient_box(tint(BTN_DARK, 0.14), tint(BTN_LIGHT, 0.22)));
    b.add_theme_stylebox_override("pressed", &gradient_box(tint(BTN_DARK, -0.3), tint(BTN_LIGHT, -0.22)));
    b.add_theme_stylebox_override("hover_pressed", &gradient_box(tint(BTN_DARK, -0.3), tint(BTN_LIGHT, -0.22)));
    let grey = |c: Color| {
        let l = (c.r + c.g + c.b) / 3.0;
        Color::from_rgb(l, l, l).lerp(c, 0.25)
    };
    b.add_theme_stylebox_override("disabled", &gradient_box(grey(BTN_DARK), grey(BTN_LIGHT)));
    // рамка фокуса (клавиатура) — тонкая светлая обводка поверх градиента
    let mut focus = StyleBoxFlat::new_gd();
    focus.set_draw_center(false);
    focus.set_border_width_all(2);
    focus.set_border_color(Color::from_rgba(1.0, 1.0, 1.0, 0.7));
    b.add_theme_stylebox_override("focus", &focus);
    // белый текст с тёмно-синей обводкой: читается и на тёмном, и на светло-голубом краю
    for name in ["font_color", "font_hover_color", "font_pressed_color", "font_hover_pressed_color", "font_focus_color"] {
        b.add_theme_color_override(name, Color::WHITE);
    }
    b.add_theme_color_override("font_disabled_color", Color::from_rgba(0.85, 0.85, 0.85, 0.7));
    b.add_theme_color_override("font_outline_color", BTN_NAVY_TEXT);
    b.add_theme_constant_override("outline_size", 5);
    // стрелка выпадающего списка — того же белого цвета
    b.add_theme_color_override("modulate_arrow", Color::WHITE);
}

/// Поле для числа минут (вводится с клавиатуры или стрелками): от 1 до недели.
fn minutes_spin(value: u32) -> Gd<godot::classes::SpinBox> {
    let mut sp = godot::classes::SpinBox::new_alloc();
    sp.set_min(1.0);
    sp.set_max(10080.0);
    sp.set_step(1.0);
    sp.set_use_rounded_values(true);
    sp.set_value(value.clamp(1, 10080) as f64);
    sp.set_suffix("мин");
    sp.set_custom_minimum_size(Vector2::new(380.0, 48.0));
    if let Some(mut le) = sp.get_line_edit() {
        le.add_theme_font_size_override("font_size", 22);
    }
    sp
}

fn spin_minutes(sp: &Option<Gd<godot::classes::SpinBox>>) -> u32 {
    sp.as_ref().map_or(15, |s| s.get_value().round().max(1.0) as u32)
}

fn option(items: &[&str]) -> Gd<OptionButton> {
    let mut o = OptionButton::new_alloc();
    for it in items {
        o.add_item(*it);
    }
    o.set_custom_minimum_size(Vector2::new(380.0, 48.0));
    o.add_theme_font_size_override("font_size", 22);
    paint_gradient(o.clone().upcast());
    // раскрытый список: тёмно-синяя подложка, пункт под мышью — светло-голубой
    if let Some(mut pop) = o.get_popup() {
        let mut panel = StyleBoxFlat::new_gd();
        panel.set_bg_color(BTN_DARK);
        panel.set_border_width_all(2);
        panel.set_border_color(BTN_LIGHT);
        panel.set_content_margin_all(6.0);
        pop.add_theme_stylebox_override("panel", &panel);
        let mut hover = StyleBoxFlat::new_gd();
        hover.set_bg_color(BTN_LIGHT.lerp(BTN_DARK, 0.35));
        pop.add_theme_stylebox_override("hover", &hover);
        pop.add_theme_color_override("font_color", Color::WHITE);
        pop.add_theme_color_override("font_hover_color", Color::WHITE);
        pop.add_theme_font_size_override("font_size", 22);
    }
    o
}

fn row(name: &str, field: &Gd<impl Inherits<Control>>) -> Gd<HBoxContainer> {
    let mut h = HBoxContainer::new_alloc();
    h.add_theme_constant_override("separation", 16);
    let mut l = label(name, 22);
    l.set_custom_minimum_size(Vector2::new(260.0, 0.0));
    h.add_child(&l);
    h.add_child(&field.clone().upcast::<Control>());
    h
}

/// Колонка экрана; в меню её кладут в центр через `centered`.
fn screen() -> Gd<VBoxContainer> {
    let mut v = VBoxContainer::new_alloc();
    v.add_theme_constant_override("separation", 14);
    v.set_custom_minimum_size(Vector2::new(680.0, 0.0));
    v
}

/// Открыть адрес в браузере по умолчанию (при AOT_LINKTEST только печатает адрес).
fn open_url(url: &str) {
    if std::env::var("AOT_LINKTEST").is_ok() {
        godot_print!("ссылка: {url}");
        return;
    }
    let err = Os::singleton().shell_open(url);
    if err != godot::global::Error::OK {
        godot_error!("не удалось открыть {url}: {err:?}");
    }
}

/// Тёмная обводка надписи — чтобы читалась и на светлом фоне меню.
fn outline(l: &mut Gd<Label>) {
    l.add_theme_color_override("font_outline_color", Color::from_rgb(0.02, 0.05, 0.14));
    l.add_theme_constant_override("outline_size", 6);
}

/// Сетка карточек по центру; если не помещается по высоте — с вертикальной прокруткой.
fn scroll_wrap(grid: Gd<GridContainer>, width: f32, height: f32) -> Gd<CenterContainer> {
    let mut sc = godot::classes::ScrollContainer::new_alloc();
    sc.set_horizontal_scroll_mode(godot::classes::scroll_container::ScrollMode::DISABLED);
    sc.set_custom_minimum_size(Vector2::new(width + 14.0, height));
    sc.add_child(&grid);
    let mut gc = CenterContainer::new_alloc();
    gc.add_child(&sc);
    gc
}

fn centered(v: Gd<VBoxContainer>) -> Gd<Control> {
    let mut c = CenterContainer::new_alloc();
    c.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    // контейнер на весь экран лежит поверх верхней полосы со ссылками и по умолчанию забирает щелчки себе:
    // пропускать их, иначе значки справа вверху не нажимаются
    c.set_mouse_filter(MouseFilter::IGNORE);
    c.add_child(&v);
    c.upcast()
}

fn title(text: &str, size: i32) -> Gd<Label> {
    let mut t = label(text, size);
    t.set_horizontal_alignment(HorizontalAlignment::CENTER);
    t.add_theme_color_override("font_color", GOLD);
    t
}

impl MainMenu {
    /// Экраны меню и окно «подробнее». Собираются заново после изменения модов: в списках появляются
    /// (или пропадают) фракции, карты и режимы модов.
    fn build_screens(&mut self) {
        self.map_stats = vec![None; maps().len()];
        let screens = [
            self.build_main(),
            self.build_new_game(),
            self.build_load(),
            self.build_settings(),
            self.build_maps(),
            self.build_factions(),
            self.build_mods(),
        ];
        for s in screens {
            self.base_mut().add_child(&s);
            self.screens.push(s);
        }
        // окно «подробнее» о карте — поверх всех экранов
        let details = self.build_details();
        self.base_mut().add_child(&details.root);
        self.details = Some(details);
    }

    fn rebuild_screens(&mut self) {
        for mut s in std::mem::take(&mut self.screens) {
            s.queue_free();
        }
        if let Some(d) = self.details.take() {
            d.root.clone().queue_free();
        }
        if let Some(mut h) = self.http.take() {
            h.queue_free();
        }
        self.map_cards.clear();
        self.faction_cards.clear();
        self.teams.clear();
        self.behaviors.clear();
        self.team_rows.clear();
        self.mods_ui = None;
        self.mods_dirty = false;
        self.refresh_menu_background();
        self.build_screens();
    }

    /// Показать картинку `menu_background` включённого мода поверх 3D-фона (или убрать, если мода нет).
    fn refresh_menu_background(&mut self) {
        let Some(mut layer) = self.bg_layer.clone() else { return };
        for mut c in layer.get_children().iter_shared() {
            c.queue_free();
        }
        let Some(path) = crate::mods::menu_background() else { return };
        let Some(tex) = crate::assets::texture(&path) else {
            godot_warn!("menu_background: не удалось загрузить картинку {path}");
            return;
        };
        let mut img = TextureRect::new_alloc();
        img.set_name("MenuBackgroundImage");
        img.set_texture(&tex);
        img.set_expand_mode(ExpandMode::IGNORE_SIZE);
        img.set_stretch_mode(RectStretch::KEEP_ASPECT_COVERED);
        img.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        img.set_mouse_filter(MouseFilter::IGNORE);
        layer.add_child(&img);
    }

    fn show_screen(&mut self, k: usize) {
        // уход с «Новой игры» (назад или к выбору карты/фракции) — запомнить настройки
        if k != 1 && self.screens.get(1).is_some_and(|s| s.is_visible()) {
            self.save_setup();
        }
        for (i, s) in self.screens.iter_mut().enumerate() {
            s.set_visible(i == k);
        }
        self.hide_details();
        if k == 2 {
            self.refresh_saves();
        }
        if k == 6 {
            self.refresh_mods(None);
        }
    }

    /// Верхняя полоса: значки ссылок справа (сайт и YouTube).
    fn build_top_bar(&mut self) {
       let mut bar = HBoxContainer::new_alloc();
        bar.set_anchors_and_offsets_preset(LayoutPreset::TOP_WIDE);
        bar.set_offset(Side::LEFT, 24.0);
        bar.set_offset(Side::RIGHT, -24.0);
        bar.set_offset(Side::TOP, 16.0);
        bar.add_theme_constant_override("separation", 28);
        let mut spacer = Control::new_alloc();
        spacer.set_h_size_flags(SizeFlags::EXPAND_FILL);
        bar.add_child(&spacer);
        for (path, (w, h), tip, url) in LINKS {
            let link: Gd<Control> = match godot::tools::try_load::<Texture2D>(path) {
                Ok(tex) => {
                    let mut b = TextureButton::new_alloc();
                    b.set_texture_normal(&tex);
                    b.set_ignore_texture_size(true);
                    b.set_stretch_mode(StretchMode::KEEP_ASPECT_CENTERED);
                    b.set_custom_minimum_size(Vector2::new(w, h));
                    b.set_modulate(Color::from_rgb(0.93, 0.93, 0.93));
                    // под курсором значок «загорается»
                    let (mut on, mut off) = (b.clone(), b.clone());
                    b.signals().mouse_entered().connect(move || on.set_modulate(Color::from_rgb(1.0, 1.0, 1.0)));
                    b.signals().mouse_exited().connect(move || off.set_modulate(Color::from_rgb(0.93, 0.93, 0.93)));
                    b.signals().pressed().connect(move || open_url(url));
                    b.upcast()
                }
                Err(_) => {
                    // нет картинки — обычная кнопка с подписью
                    godot_warn!("нет значка {path}");
                    let b = button(tip);
                    b.signals().pressed().connect(move || open_url(url));
                    b.upcast()
                }
            };
            let mut link = link;
            link.set_tooltip_text(tip);
            link.set_default_cursor_shape(CursorShape::POINTING_HAND);
            bar.add_child(&link);
            self.links.push(link);
        }
        self.base_mut().add_child(&bar);
    }

    /// Проверка щелчков по значкам: настоящие события мыши в области отрисовки (AOT_LINKTEST=1).
    fn link_test(&mut self) {
        self.frame += 1;
        let f = self.frame;
        let Some(mut vp) = self.base().get_viewport() else { return };
        let k = ((f as i32 - 10) / 10) as usize; // значок 0: кадры 10–19, значок 1: 20–29
        let at = (f as i32 - 10) % 10;
        if let (true, Some(link)) = (f >= 10 && k < self.links.len(), self.links.get(k)) {
            let r = link.get_global_rect();
            let pos = r.position + r.size / 2.0;
            let mut send_button = |pressed: bool| {
                let mut ev = InputEventMouseButton::new_gd();
                ev.set_position(pos);
                ev.set_global_position(pos);
                ev.set_button_index(MouseButton::LEFT);
                ev.set_pressed(pressed);
                if pressed {
                    ev.set_button_mask(godot::global::MouseButtonMask::LEFT);
                }
                vp.push_input_ex(&ev).in_local_coords(true).done();
            };
            match at {
                0 => {
                    let mut ev = InputEventMouseMotion::new_gd();
                    ev.set_position(pos);
                    ev.set_global_position(pos);
                    vp.push_input_ex(&ev).in_local_coords(true).done();
                }
                2 => {
                    let hovered = vp.gui_get_hovered_control().map(|c| format!("{} «{}»", c.get_class(), c.get_name()));
                    godot_print!("значок {k} ({}): центр ({:.0}, {:.0}), под курсором: {:?}", LINKS[k].2, pos.x, pos.y, hovered);
                }
                3 => send_button(true),
                5 => send_button(false),
                _ => {}
            }
        }
        if f == 40 {
            self.base().get_tree().quit();
        }
    }
    fn build_main(&mut self) -> Gd<Control> {
        let mut v = screen();
        v.add_child(&title("Age of Tree", 72));
        v.add_child(&label(" ", 20));
        let gd = self.to_gd();
        let items: [(&str, fn(&mut MainMenu)); 4] = [
            ("Новая игра", |m| m.show_screen(1)),
            ("Загрузить сохранение", |m| m.show_screen(2)),
            ("Моды", |m| m.show_screen(6)),
            ("Настройки", |m| m.show_screen(3)),
        ];
        for (text, action) in items {
            let b = button(text);
            b.signals().pressed().connect_other(&gd, move |m: &mut MainMenu| action(m));
            v.add_child(&b);
        }
        // кнопки из модов (`menu_buttons` в mod.json) — перед «Выходом»
        for mb in crate::mods::menu_buttons() {
            let mut b = button(&mb.title);
            if !mb.about.is_empty() {
                b.set_tooltip_text(&mb.about);
            }
            let action = mb.action.clone();
            b.signals().pressed().connect_other(&gd, move |m: &mut MainMenu| m.run_menu_action(&action));
            v.add_child(&b);
        }
        let quit = button("Выход");
        quit.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.base().get_tree().quit());
        v.add_child(&quit);
        let mut ver = label(&format!("Ранний доступ · версия {VERSION}"), 18);
        ver.set_horizontal_alignment(HorizontalAlignment::CENTER);
        ver.add_theme_color_override("font_color", Color::from_rgba(1.0, 1.0, 1.0, 0.85));
        outline(&mut ver);
        v.add_child(&ver);
        centered(v)
    }

    /// Экран «Новая игра»: слева две большие карточки — карта и фракция (щелчок открывает их выбор),
    /// под ними — сложность, режим и туман; справа — число ИИ и панель игроков (команды), внизу — «Начать» / «Назад».
    fn build_new_game(&mut self) -> Gd<Control> {
        let gd = self.to_gd();
        // прошлые настройки партии: фракция и карта выбираются на своих экранах, здесь — только запомнить
        let mut last = self.profile.last_setup.clone();
        // для снимков экрана: AOT_MENU_AI=<1..11> — сколько ИИ показать (профиль не трогается)
        if let Some(n) = std::env::var("AOT_MENU_AI").ok().and_then(|v| v.parse::<usize>().ok()) {
            last.opponents = n.clamp(1, MAX_AI) - 1;
        }
        self.faction_sel = last.faction.min(Faction::count() - 1);
        self.map_sel = last.map.min(maps().len() - 1);

        let mut outer = godot::classes::MarginContainer::new_alloc();
        outer.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        outer.set_mouse_filter(MouseFilter::IGNORE);
        for (side, m) in [("margin_left", 64), ("margin_top", 36), ("margin_right", 64), ("margin_bottom", 36)] {
            outer.add_theme_constant_override(side, m);
        }
        let mut v = VBoxContainer::new_alloc();
        v.set_mouse_filter(MouseFilter::IGNORE);
        v.add_theme_constant_override("separation", 16);
        let mut head = title("Новая игра", 48);
        head.set_horizontal_alignment(HorizontalAlignment::LEFT);
        head.add_theme_color_override("font_outline_color", Color::from_rgb(0.02, 0.05, 0.14));
        head.add_theme_constant_override("outline_size", 10);
        v.add_child(&head);
        let mut cols = HBoxContainer::new_alloc();
        cols.set_mouse_filter(MouseFilter::IGNORE);
        cols.add_theme_constant_override("separation", 28);

        // ---- левая колонка: карточки и общие настройки
        let mut left = VBoxContainer::new_alloc();
        left.set_mouse_filter(MouseFilter::IGNORE);
        left.add_theme_constant_override("separation", 18);
        let mut cards = HBoxContainer::new_alloc();
        cards.set_mouse_filter(MouseFilter::IGNORE);
        cards.add_theme_constant_override("separation", 24);
        let card_size = Vector2::new(420.0, 280.0); // 3 : 2
        let map_card = big_card("КАРТА", card_size);
        map_card.button.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.show_screen(4));
        let faction_card = big_card("ФРАКЦИЯ", card_size);
        faction_card.button.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.show_screen(5));
        cards.add_child(&map_card.root);
        cards.add_child(&faction_card.root);
        left.add_child(&cards);

        let mut settings = VBoxContainer::new_alloc();
        settings.add_theme_constant_override("separation", 12);
        let difficulty = option(&Difficulty::ALL.map(|d| d.title()));
        let mut d = difficulty.clone();
        d.select(last.difficulty.min(Difficulty::ALL.len() - 1) as i32);
        settings.add_child(&row("Сложность ИИ", &difficulty));
        // режим партии: классика или перемирие (тогда ещё и длительность)
        // «Классика», «Перемирие» и режимы из модов (подсказка — описание режима)
        let mut mode = option(&["Классика", "Перемирие"]);
        for m in crate::rules::mod_modes() {
            mode.add_item(&m.title);
            let k = mode.get_item_count() - 1;
            mode.set_item_tooltip(k, &m.about);
        }
        let n_modes = mode.get_item_count() as usize;
        mode.select(last.mode.min(n_modes - 1) as i32);
        mode.signals().item_selected().connect_other(&gd, |m: &mut MainMenu, _idx: i64| m.refresh_mode());
        settings.add_child(&row("Режим", &mode));
        // длительность перемирия — любое число минут (хоть сутки: 1440)
        let truce_minutes = if last.truce_minutes > 0 { last.truce_minutes } else { profile::TRUCE_MINUTES[last.truce.min(2)] };
        let truce = minutes_spin(truce_minutes);
        let mut truce_row = row("Перемирие, мин", &truce);
        truce_row.set_visible(last.mode == 1);
        settings.add_child(&truce_row);
        self.mode = Some(mode);
        self.truce = Some(truce);
        self.truce_row = Some(truce_row);
        // день и ночь: по умолчанию выключены; когда включены — сменяются через заданное число минут, плавно
        let mut daynight = option(&["Выключены", "Включены"]);
        daynight.select(if last.daynight { 1 } else { 0 });
        daynight.signals().item_selected().connect_other(&gd, |m: &mut MainMenu, _idx: i64| m.refresh_mode());
        settings.add_child(&row("День и ночь", &daynight));
        let dn_min = minutes_spin(last.daynight_min.max(1));
        dn_min.clone().set_tooltip_text("Сколько минут длится день (и столько же ночь); смена плавная");
        let mut dn_row = row("Смена каждые, мин", &dn_min);
        dn_row.set_visible(last.daynight);
        settings.add_child(&dn_row);
        self.daynight = Some(daynight);
        self.daynight_min = Some(dn_min);
        self.daynight_row = Some(dn_row);
        // туман войны: выключенный — вся карта видна и игроку, и ИИ
        let mut fog = option(&["Включён", "Выключен"]);
        fog.select(if self.profile.fog { 0 } else { 1 });
        fog.set_tooltip_text("Выключен — вся карта и все враги видны сразу (и вам, и противникам)");
        settings.add_child(&row("Туман войны", &fog));
        left.add_child(&panel_box(&settings, Vector2::new(864.0, 0.0)));
        cols.add_child(&left);

        // ---- правая колонка: число ИИ, панель игроков, кнопки
        let mut right = VBoxContainer::new_alloc();
        right.set_mouse_filter(MouseFilter::IGNORE);
        right.add_theme_constant_override("separation", 16);
        right.set_custom_minimum_size(Vector2::new(540.0, 0.0));
        let mut count_row = HBoxContainer::new_alloc();
        count_row.add_theme_constant_override("separation", 16);
        let mut count_label = label("Игроков ИИ", 24);
        count_label.set_h_size_flags(SizeFlags::EXPAND_FILL);
        count_row.add_child(&count_label);
        let counts: Vec<String> = (1..=MAX_AI).map(|n| n.to_string()).collect();
        let count_refs: Vec<&str> = counts.iter().map(|s| s.as_str()).collect();
        let mut opponents = option(&count_refs);
        opponents.set_custom_minimum_size(Vector2::new(120.0, 48.0));
        opponents.select(last.opponents.min(MAX_AI - 1) as i32);
        count_row.add_child(&opponents);
        right.add_child(&panel_box(&count_row, Vector2::new(540.0, 0.0)));

        // панель игроков: вы и ИИ с командами (позиции и прочее — позже)
        let mut players = VBoxContainer::new_alloc();
        players.add_theme_constant_override("separation", 12);
        let mut ph = label("Игроки", 26);
        ph.add_theme_color_override("font_color", GOLD);
        players.add_child(&ph);
        // подписи колонок: игрок · команда · поведение
        let mut caps = HBoxContainer::new_alloc();
        caps.add_theme_constant_override("separation", 12);
        for (text, w, grow) in [("Игрок", 0.0, true), ("Команда", 190.0, false), ("Поведение", 170.0, false)] {
            let mut l = label(text, 16);
            l.add_theme_color_override("font_color", Color::from_rgba(0.75, 0.85, 1.0, 0.8));
            l.set_custom_minimum_size(Vector2::new(w, 0.0));
            if grow {
                l.set_h_size_flags(SizeFlags::EXPAND_FILL);
            }
            caps.add_child(&l);
        }
        players.add_child(&caps);
        let mut me_row = HBoxContainer::new_alloc();
        me_row.add_theme_constant_override("separation", 12);
        let mut me = label(&format!("Вы ({})", self.profile.nickname), 21);
        me.set_custom_minimum_size(Vector2::new(90.0, 0.0));
        me.set_h_size_flags(SizeFlags::EXPAND_FILL);
        me.set_text_overrun_behavior(godot::classes::text_server::OverrunBehavior::TRIM_ELLIPSIS);
        me_row.add_child(&me);
        let mut me_team = label("Команда 1", 21);
        me_team.set_custom_minimum_size(Vector2::new(190.0, 0.0));
        me_row.add_child(&me_team);
        let mut me_beh = label("—", 21);
        me_beh.set_custom_minimum_size(Vector2::new(170.0, 0.0));
        me_row.add_child(&me_beh);
        players.add_child(&me_row);
        // строки ИИ — в прокручиваемом списке: их до 11
        let mut scroll = godot::classes::ScrollContainer::new_alloc();
        scroll.set_custom_minimum_size(Vector2::new(0.0, 300.0));
        scroll.set_v_size_flags(SizeFlags::EXPAND_FILL);
        scroll.set_horizontal_scroll_mode(godot::classes::scroll_container::ScrollMode::DISABLED);
        let mut list = VBoxContainer::new_alloc();
        list.set_h_size_flags(SizeFlags::EXPAND_FILL);
        list.add_theme_constant_override("separation", 10);
        scroll.add_child(&list);
        players.add_child(&scroll);
        let team_names: Vec<String> =
            (1..=MAX_AI + 1).map(|n| if n == 1 { "Команда 1 (с вами)".to_string() } else { format!("Команда {n}") }).collect();
        let team_refs: Vec<&str> = team_names.iter().map(|s| s.as_str()).collect();
        for k in 0..MAX_AI {
            let mut o = option(&team_refs);
            o.set_custom_minimum_size(Vector2::new(190.0, 44.0));
            o.add_theme_font_size_override("font_size", 20);
            // по умолчанию каждый сам за себя; запомненный выбор — из профиля
            o.select(last.teams.get(k).copied().unwrap_or(k + 1).min(MAX_AI) as i32);
            o.signals().item_selected().connect_other(&gd, |m: &mut MainMenu, _idx: i64| m.refresh_teams());
            let mut b = option(&profile::Behavior::ALL.map(|x| x.title()));
            b.set_custom_minimum_size(Vector2::new(170.0, 44.0));
            b.add_theme_font_size_override("font_size", 20);
            b.select(last.behaviors.get(k).copied().unwrap_or(0).min(2) as i32);
            b.set_tooltip_text(
                "Поведение ИИ.\nКлассика — и защищается, и нападает.\n\
                 Защитник — много башен и стен, армия у базы, нападает только когда уверен в победе.\n\
                 Нападающий — почти без обороны, все ресурсы на армию и нападения.",
            );
            let mut r = HBoxContainer::new_alloc();
            r.add_theme_constant_override("separation", 12);
            let mut name = label(&format!("ИИ {}", k + 1), 21);
            name.set_h_size_flags(SizeFlags::EXPAND_FILL);
            r.add_child(&name);
            r.add_child(&o);
            r.add_child(&b);
            list.add_child(&r);
            self.teams.push(o);
            self.behaviors.push(b);
            self.team_rows.push(r);
        }
        let mut note = label("", 18);
        note.add_theme_color_override("font_color", Color::from_rgb(1.0, 0.7, 0.5));
        note.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
        players.add_child(&note);
        let mut players_panel = panel_box(&players, Vector2::new(540.0, 300.0));
        players_panel.set_v_size_flags(SizeFlags::EXPAND_FILL);
        right.add_child(&players_panel);
        opponents.signals().item_selected().connect_other(&gd, |m: &mut MainMenu, _idx: i64| m.refresh_teams());
        let mut start = button("Начать");
        start.set_custom_minimum_size(Vector2::new(540.0, 60.0));
        start.add_theme_font_size_override("font_size", 28);
        start.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.start_match());
        right.add_child(&start);
        let mut back = button("Назад");
        back.set_custom_minimum_size(Vector2::new(540.0, 52.0));
        back.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.show_screen(0));
        right.add_child(&back);
        cols.add_child(&right);
        v.add_child(&cols);
        outer.add_child(&v);

        self.opponents = Some(opponents);
        self.difficulty = Some(difficulty);
        self.faction_button = Some(faction_card.button.clone());
        self.faction_card = Some(faction_card);
        self.update_faction_button();
        self.map_button = Some(map_card.button.clone());
        self.map_card = Some(map_card);
        self.update_map_button();
        self.fog = Some(fog);
        self.team_note = Some(note);
        self.start = Some(start.clone());
        self.refresh_teams();
        outer.upcast()
    }

    fn selected_map(&self) -> usize {
        self.map_sel.min(maps().len() - 1)
    }

    fn opponents_count(&self) -> usize {
        self.opponents.as_ref().map_or(1, |o| o.get_selected().max(0) as usize + 1)
    }

    /// Строки команд — по числу противников; хотя бы один ИИ должен быть не в вашей команде.
    fn refresh_teams(&mut self) {
        let n = self.opponents_count();
        for (k, r) in self.team_rows.iter_mut().enumerate() {
            r.set_visible(k < n);
        }
        let foes = self.teams.iter().take(n).any(|o| o.get_selected() > 0);
        if let Some(l) = self.team_note.as_mut() {
            l.set_text(if foes { "" } else { "Все ИИ у вас в союзниках — некого побеждать. Поставьте хотя бы одного в другую команду." });
        }
        if let Some(b) = self.start.as_mut() {
            b.set_disabled(!foes);
        }
    }

    /// Запоминает текущие настройки «Новой игры» в профиле (файл `profile.json`), если они изменились.
    fn save_setup(&mut self) {
        // автопроверки меню (щелчки, снимки) не трогают настоящий профиль игрока
        if std::env::var("AOT_MAPTEST").is_ok() || std::env::var("AOT_SCREENSHOT").is_ok() {
            return;
        }
        let sel = |o: &Option<Gd<OptionButton>>| o.as_ref().map_or(0, |o| o.get_selected().max(0) as usize);
        let setup = profile::MatchSetup {
            opponents: sel(&self.opponents),
            difficulty: sel(&self.difficulty),
            faction: self.faction_sel,
            map: self.map_sel,
            teams: self.teams.iter().map(|o| o.get_selected().max(0) as usize).collect(),
            mode: sel(&self.mode),
            truce: 0,
            behaviors: self.behaviors.iter().map(|o| o.get_selected().max(0) as usize).collect(),
            truce_minutes: spin_minutes(&self.truce),
            daynight: sel(&self.daynight) == 1,
            daynight_min: spin_minutes(&self.daynight_min),
        };
        if self.profile.last_setup != setup {
            self.profile.last_setup = setup;
            self.profile.save();
        }
    }

    /// Настройки матча по текущему выбору экрана «Новая игра».
    fn base_config(&self) -> MatchConfig {
        let sel = |o: &Option<Gd<OptionButton>>| o.as_ref().map_or(0, |o| o.get_selected().max(0) as usize);
        MatchConfig {
            map: maps()[self.selected_map()].id.to_string(),
            faction: Faction::nth(self.faction_sel),
            opponents: sel(&self.opponents) as u32 + 1,
            difficulty: Difficulty::ALL[sel(&self.difficulty)],
            nickname: self.profile.nickname.clone(),
            fog: self.fog.as_ref().is_none_or(|f| f.get_selected() != 1),
            teams: self.teams.iter().take(self.opponents_count()).map(|o| o.get_selected().max(0) as u8 + 1).collect(),
            mode: profile::Mode::ALL[sel(&self.mode).min(1)],
            truce_min: spin_minutes(&self.truce),
            daynight_min: if sel(&self.daynight) == 1 { spin_minutes(&self.daynight_min) } else { 0 },
            behaviors: self
                .behaviors
                .iter()
                .take(self.opponents_count())
                .map(|o| profile::Behavior::ALL[(o.get_selected().max(0) as usize).min(2)])
                .collect(),
            rules: Default::default(),
        }
    }

    /// Режим из мода: его правила, а перемирие, день и ночь, туман — если режим их задаёт.
    fn apply_mode_rules(config: &mut MatchConfig, r: crate::rules::ModeRules) {
        config.mode = if r.truce_min.is_some_and(|t| t > 0) { profile::Mode::Truce } else { profile::Mode::Classic };
        if let Some(t) = r.truce_min {
            config.truce_min = t;
        }
        if let Some(d) = r.daynight_min {
            config.daynight_min = d;
        }
        if let Some(f) = r.fog {
            config.fog = f;
        }
        config.rules = r;
    }

    fn emit_start(&mut self, config: MatchConfig) {
        // запомнить выбор тумана до следующей игры
        if self.profile.fog != config.fog {
            self.profile.fog = config.fog;
            self.profile.save();
        }
        let json = serde_json::to_string(&config).unwrap_or_default();
        self.signals().start_requested().emit(&GString::from(json.as_str()));
    }

    fn start_match(&mut self) {
        self.save_setup();
        let mut config = self.base_config();
        let sel = |o: &Option<Gd<OptionButton>>| o.as_ref().map_or(0, |o| o.get_selected().max(0) as usize);
        if let Some(r) = sel(&self.mode).checked_sub(2).and_then(|k| crate::rules::mod_modes().get(k).cloned()) {
            Self::apply_mode_rules(&mut config, r);
        }
        self.emit_start(config);
    }

    /// Кнопка из мода: начать матч с правилами режима `id` и текущими настройками «Новой игры».
    fn start_mod_mode(&mut self, id: &str) {
        let Some(r) = crate::rules::mod_modes().into_iter().find(|m| m.id == id) else {
            godot_warn!("режим «{id}» из кнопки мода не найден");
            return;
        };
        let mut config = self.base_config();
        Self::apply_mode_rules(&mut config, r);
        self.emit_start(config);
    }

    /// Действие кнопки главного меню из мода (`menu_buttons` в mod.json).
    fn run_menu_action(&mut self, action: &crate::mods::MenuAction) {
        match action {
            crate::mods::MenuAction::Url(url) => open_url(url),
            crate::mods::MenuAction::Screen(name) => {
                let k = match name.as_str() {
                    "new_game" => 1,
                    "load" => 2,
                    "settings" => 3,
                    "maps" => 4,
                    "factions" => 5,
                    "mods" => 6,
                    _ => return,
                };
                self.show_screen(k);
            }
            crate::mods::MenuAction::Mode(id) => self.start_mod_mode(id),
        }
    }

    fn build_load(&mut self) -> Gd<Control> {
        let gd = self.to_gd();
        let mut v = screen();
        v.add_child(&title("Сохранения", 48));
        let mut list = ItemList::new_alloc();
        list.set_custom_minimum_size(Vector2::new(680.0, 200.0));
        list.add_theme_font_size_override("font_size", 22);
        v.add_child(&list);
        let mut h = HBoxContainer::new_alloc();
        h.add_theme_constant_override("separation", 12);
        let mut load = button("Загрузить");
        load.set_custom_minimum_size(Vector2::new(220.0, 52.0));
        load.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.load_selected());
        let mut del = button("Удалить");
        del.set_custom_minimum_size(Vector2::new(220.0, 52.0));
        del.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.delete_selected());
        h.add_child(&load);
        h.add_child(&del);
        v.add_child(&h);
        let back = button("Назад");
        back.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.show_screen(0));
        v.add_child(&back);
        self.saves = Some(list);
        centered(v)
    }

    fn refresh_saves(&mut self) {
        let Some(list) = self.saves.as_mut() else { return };
        list.clear();
        // у каждого сохранения — миниатюра карты, на которой в нём играли
        list.set_icon_mode(godot::classes::item_list::IconMode::LEFT);
        list.set_fixed_icon_size(Vector2i::new(56, 56));
        for k in 0..SAVE_SLOTS {
            let save = profile::read_save(k);
            let text = match &save {
                Some(s) => format!("{}. {} — {}", k + 1, s.header.title, s.header.saved_at),
                None => format!("{}. Пусто", k + 1),
            };
            let idx = list.add_item(text.as_str());
            if let Some(tex) = save.as_ref().and_then(|s| map_preview(&s.config.map)) {
                list.set_item_icon(idx, &tex);
            }
        }
    }

    fn selected_slot(&self) -> Option<usize> {
        let list = self.saves.as_ref()?;
        let sel = list.get_selected_items();
        sel.as_slice().first().map(|&k| k as usize)
    }

    fn load_selected(&mut self) {
        if let Some(k) = self.selected_slot() {
            if profile::read_save(k).is_some() {
                self.signals().load_requested().emit(k as i32);
            }
        }
    }

    fn delete_selected(&mut self) {
        if let Some(k) = self.selected_slot() {
            profile::delete_save(k);
            self.refresh_saves();
        }
    }

    fn build_settings(&mut self) -> Gd<Control> {
        let gd = self.to_gd();
        let mut v = screen();
        v.add_child(&title("Настройки", 48));
        let mut music = CheckButton::new_alloc();
        music.set_text("Музыка");
        music.set_pressed(self.profile.music);
        music.add_theme_font_size_override("font_size", 24);
        let mut sfx = CheckButton::new_alloc();
        sfx.set_text("Звуковые эффекты");
        sfx.set_pressed(self.profile.sfx);
        sfx.add_theme_font_size_override("font_size", 24);
        let mut nick = LineEdit::new_alloc();
        nick.set_text(&self.profile.nickname);
        nick.set_custom_minimum_size(Vector2::new(380.0, 48.0));
        nick.add_theme_font_size_override("font_size", 22);
        nick.set_h_size_flags(SizeFlags::EXPAND_FILL);
        // музыка включается и выключается сразу, «Сохранить» запоминает выбор
        music.signals().toggled().connect_other(&gd, |m: &mut MainMenu, on: bool| m.set_music(on));
        v.add_child(&music);
        v.add_child(&sfx);
        v.add_child(&row("Никнейм", &nick));
        let save = button("Сохранить");
        save.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.save_settings());
        v.add_child(&save);
        let back = button("Назад");
        back.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.discard_settings());
        v.add_child(&back);
        self.music = Some(music);
        self.sfx = Some(sfx);
        self.nickname = Some(nick);
        centered(v)
    }

    fn save_settings(&mut self) {
        if let Some(c) = self.music.as_ref() {
            self.profile.music = c.is_pressed();
        }
        if let Some(c) = self.sfx.as_ref() {
            self.profile.sfx = c.is_pressed();
        }
        if let Some(e) = self.nickname.as_ref() {
            let nick = e.get_text().to_string().trim().to_string();
            if !nick.is_empty() {
                self.profile.nickname = nick;
            }
        }
        self.profile.save();
        self.set_music(self.profile.music);
        self.show_screen(0);
    }

    /// «Назад» без сохранения: галочки и музыка — как в профиле.
    fn discard_settings(&mut self) {
        let on = self.profile.music;
        if let Some(c) = self.music.as_mut() {
            c.set_pressed_no_signal(on);
        }
        if let Some(c) = self.sfx.as_mut() {
            c.set_pressed_no_signal(self.profile.sfx);
        }
        self.set_music(on);
        self.show_screen(0);
    }

    /// Экран «Моды»: список установленных модов (включить / выключить, удалить), под ним — строка для ссылки
    /// на zip-архив мода: игра сама скачивает его, проверяет `mod.json` и кладёт в папку модов.
    fn build_mods(&mut self) -> Gd<Control> {
        let gd = self.to_gd();
        let mut v = screen();
        v.set_custom_minimum_size(Vector2::new(820.0, 0.0));
        v.add_child(&title("Моды", 48));
        // список и описание выбранного мода — на тёмной подложке
        let mut inner = VBoxContainer::new_alloc();
        inner.add_theme_constant_override("separation", 10);
        let mut list = ItemList::new_alloc();
        list.set_custom_minimum_size(Vector2::new(780.0, 230.0));
        list.add_theme_font_size_override("font_size", 22);
        list.signals().item_selected().connect_other(&gd, |m: &mut MainMenu, _idx: i64| m.show_mod_detail());
        inner.add_child(&list);
        let mut empty = label("Модов пока нет.\nВставьте ниже ссылку на .zip-архив мода и нажмите «Скачать и установить».", 20);
        empty.set_horizontal_alignment(HorizontalAlignment::CENTER);
        empty.add_theme_color_override("font_color", Color::from_rgb(0.80, 0.86, 0.96));
        inner.add_child(&empty);
        let mut detail = label("", 18);
        detail.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
        detail.set_custom_minimum_size(Vector2::new(780.0, 0.0));
        detail.add_theme_color_override("font_color", Color::from_rgb(0.86, 0.90, 0.98));
        inner.add_child(&detail);
        let mut h = HBoxContainer::new_alloc();
        h.add_theme_constant_override("separation", 12);
        let mut toggle = button("Выключить");
        toggle.set_custom_minimum_size(Vector2::new(260.0, 50.0));
        toggle.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.toggle_selected_mod());
        let mut remove = button("Удалить мод");
        remove.set_custom_minimum_size(Vector2::new(260.0, 50.0));
        remove.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.remove_selected_mod());
        h.add_child(&toggle);
        h.add_child(&remove);
        inner.add_child(&h);
        v.add_child(&panel_box(&inner, Vector2::new(820.0, 0.0)));
        // установка по ссылке
        let mut cap = label("Установить мод по ссылке", 22);
        cap.add_theme_color_override("font_color", GOLD);
        outline(&mut cap);
        v.add_child(&cap);
        let mut url = LineEdit::new_alloc();
        url.set_placeholder("https://… — ссылка на .zip мода");
        url.set_custom_minimum_size(Vector2::new(820.0, 50.0));
        url.add_theme_font_size_override("font_size", 22);
        url.set_clear_button_enabled(true);
        url.signals().text_submitted().connect_other(&gd, |m: &mut MainMenu, _t: GString| m.start_download());
        v.add_child(&url);
        let mut h2 = HBoxContainer::new_alloc();
        h2.add_theme_constant_override("separation", 12);
        let mut download = button("Скачать и установить");
        download.set_custom_minimum_size(Vector2::new(404.0, 56.0));
        download.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.start_download());
        let mut folder = button("Открыть папку модов");
        folder.set_custom_minimum_size(Vector2::new(404.0, 56.0));
        folder.signals().pressed().connect(|| {
            crate::mods::scan(&[]); // создаёт папку, если её ещё нет
            let path = ProjectSettings::singleton().globalize_path(&crate::mods::dir());
            open_url(&path.to_string());
        });
        h2.add_child(&download);
        h2.add_child(&folder);
        v.add_child(&h2);
        let mut status = label("", 20);
        outline(&mut status);
        status.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
        status.set_custom_minimum_size(Vector2::new(820.0, 0.0));
        v.add_child(&status);
        let back = button("Назад");
        back.signals().pressed().connect_other(&gd, |m: &mut MainMenu| {
            if m.mods_dirty {
                m.rebuild_screens();
            }
            m.show_screen(0);
        });
        v.add_child(&back);
        // загрузчик: архив целиком в память (не больше 100 МБ), с переадресациями (GitHub, облака)
        let mut http = HttpRequest::new_alloc();
        http.set_body_size_limit(crate::mods::MAX_ZIP_BYTES as i32);
        http.set_timeout(120.0);
        http.set_max_redirects(10);
        http.set_use_threads(true);
        http.signals().request_completed().connect_other(
            &gd,
            |m: &mut MainMenu, result: i64, code: i64, _headers: PackedStringArray, body: PackedByteArray| m.download_done(result, code, body),
        );
        self.base_mut().add_child(&http);
        self.http = Some(http);
        self.mods_ui = Some(ModsUi { list, empty, detail, toggle, remove, url, download, status });
        centered(v)
    }

    /// Найти моды заново, применить включённые и показать список; `select` — какой мод выделить (по id).
    fn refresh_mods(&mut self, select: Option<String>) {
        let keep = select.or_else(|| self.selected_mod().map(|m| m.id.clone()));
        self.mods = crate::mods::scan(&self.profile.disabled_mods);
        crate::mods::apply(&mut self.mods);
        let Some(ui) = self.mods_ui.as_mut() else { return };
        ui.list.clear();
        for m in &self.mods {
            let (mark, color) = if !m.errors.is_empty() {
                ("[ошибка]", Color::from_rgb(1.0, 0.62, 0.55))
            } else if m.enabled {
                ("[вкл]", Color::WHITE)
            } else {
                ("[выкл]", Color::from_rgb(0.62, 0.66, 0.74))
            };
            let idx = ui.list.add_item(&format!("{mark}  {}", m.label()));
            ui.list.set_item_custom_fg_color(idx, color);
        }
        let empty = self.mods.is_empty();
        ui.list.set_visible(!empty);
        ui.empty.set_visible(empty);
        if let Some(k) = keep.and_then(|id| self.mods.iter().position(|m| m.id == id)).or(if empty { None } else { Some(0) }) {
            ui.list.select(k as i32);
        }
        self.show_mod_detail();
    }

    fn selected_mod(&self) -> Option<&crate::mods::ModInfo> {
        let ui = self.mods_ui.as_ref()?;
        let k = *ui.list.get_selected_items().as_slice().first()? as usize;
        self.mods.get(k)
    }

    /// Описание выбранного мода, ошибки и замечания; кнопки — по его состоянию.
    fn show_mod_detail(&mut self) {
        let sel = self.selected_mod().cloned();
        let Some(ui) = self.mods_ui.as_mut() else { return };
        ui.toggle.set_disabled(sel.as_ref().is_none_or(|m| !m.errors.is_empty()));
        ui.remove.set_disabled(sel.is_none());
        ui.toggle.set_visible(sel.is_some());
        ui.remove.set_visible(sel.is_some());
        let Some(m) = sel else {
            ui.detail.set_text("");
            return;
        };
        ui.toggle.set_text(if m.enabled { "Выключить" } else { "Включить" });
        let mut lines = vec![];
        if !m.description.is_empty() {
            lines.push(m.description.clone());
        }
        let summary = m.summary();
        if !summary.is_empty() {
            lines.push(summary);
        }
        for e in &m.errors {
            lines.push(format!("Ошибка: {e}"));
        }
        for n in &m.notes {
            lines.push(format!("Замечание: {n}"));
        }
        if !m.enabled && m.errors.is_empty() {
            lines.push("Мод выключен.".into());
        }
        lines.push("Изменения действуют в новых партиях.".into());
        ui.detail.set_text(&lines.join("\n"));
    }

    fn toggle_selected_mod(&mut self) {
        let Some(m) = self.selected_mod().cloned() else { return };
        if m.enabled {
            self.profile.disabled_mods.push(m.id.clone());
        } else {
            self.profile.disabled_mods.retain(|x| *x != m.id);
        }
        // проверки с отдельной папкой модов не трогают профиль игрока
        if std::env::var("AOT_MODS_DIR").is_err() {
            self.profile.save();
        }
        self.mods_dirty = true;
        let text = format!("Мод «{}» {}.", m.label(), if m.enabled { "выключен" } else { "включён" });
        self.refresh_mods(Some(m.id));
        self.set_mod_status(&text, 0);
    }

    fn remove_selected_mod(&mut self) {
        let Some(m) = self.selected_mod().cloned() else { return };
        if crate::mods::remove(&m) {
            self.mods_dirty = true;
            self.refresh_mods(None);
            self.set_mod_status(&format!("Мод «{}» удалён.", m.label()), 0);
        } else {
            self.set_mod_status("Не удалось удалить файл мода (он открыт в другой программе?).", -1);
        }
    }

    /// Строка состояния под ссылкой: 1 — успех (зелёная), −1 — ошибка (красная), 0 — обычная.
    fn set_mod_status(&mut self, text: &str, kind: i32) {
        let Some(ui) = self.mods_ui.as_mut() else { return };
        let color = match kind {
            1 => Color::from_rgb(0.62, 0.95, 0.62),
            -1 => Color::from_rgb(1.0, 0.62, 0.55),
            _ => Color::from_rgb(0.90, 0.93, 1.0),
        };
        ui.status.add_theme_color_override("font_color", color);
        ui.status.set_text(text);
    }

    /// «Скачать и установить»: только https; ссылку на файл в GitHub (…/blob/…) превращает в прямую (…/raw/…).
    fn start_download(&mut self) {
        if self.downloading {
            return;
        }
        let Some(raw) = self.mods_ui.as_ref().map(|ui| ui.url.get_text().to_string()) else { return };
        let mut url = raw.trim().to_string();
        if url.is_empty() {
            self.set_mod_status("Вставьте ссылку на .zip-архив мода.", -1);
            return;
        }
        if !url.to_lowercase().starts_with("https://") {
            self.set_mod_status("Нужна ссылка, которая начинается с https:// (обычный http не подходит — так безопаснее).", -1);
            return;
        }
        if url.contains("://github.com/") && url.contains("/blob/") {
            url = url.replacen("/blob/", "/raw/", 1);
        }
        let Some(mut http) = self.http.clone() else { return };
        let err = http.request(&url);
        if err != godot::global::Error::OK {
            self.set_mod_status(&format!("Не удалось начать загрузку ({err:?})."), -1);
            return;
        }
        self.downloading = true;
        if let Some(ui) = self.mods_ui.as_mut() {
            ui.download.set_disabled(true);
        }
        self.set_mod_status("Скачивание…", 0);
    }

    fn show_download_progress(&mut self) {
        let Some(http) = self.http.as_ref() else { return };
        let got = http.get_downloaded_bytes() as f64 / 1048576.0;
        let total = http.get_body_size();
        let text = if total > 0 {
            format!("Скачивание… {got:.1} из {:.1} МБ", total as f64 / 1048576.0)
        } else {
            format!("Скачивание… {got:.1} МБ")
        };
        if let Some(ui) = self.mods_ui.as_mut() {
            ui.status.set_text(&text);
        }
    }

    /// Загрузка закончилась: проверить ответ и установить архив.
    fn download_done(&mut self, result: i64, code: i64, body: PackedByteArray) {
        self.downloading = false;
        if let Some(ui) = self.mods_ui.as_mut() {
            ui.download.set_disabled(false);
        }
        let why = match result {
            0 => None,
            2 | 4 | 6 | 9 => Some("не удалось связаться с сервером — проверьте интернет и ссылку".to_string()),
            3 => Some("сайт не найден — проверьте ссылку".to_string()),
            5 => Some("не удалось установить защищённое соединение (TLS)".to_string()),
            7 => Some("архив больше 100 МБ".to_string()),
            12 => Some("слишком много переадресаций".to_string()),
            13 => Some("сервер слишком долго не отвечает".to_string()),
            r => Some(format!("ошибка загрузки (код {r})")),
        };
        if let Some(why) = why {
            self.set_mod_status(&format!("Не скачалось: {why}."), -1);
            return;
        }
        if code != 200 {
            let hint = if code == 404 { " — файла по этой ссылке нет" } else { "" };
            self.set_mod_status(&format!("Не скачалось: сервер ответил кодом {code}{hint}."), -1);
            return;
        }
        let bytes = body.to_vec();
        self.install_downloaded(&bytes);
    }

    /// Установить скачанный архив и показать его в списке.
    fn install_downloaded(&mut self, bytes: &[u8]) {
        match crate::mods::install_zip_bytes(bytes) {
            Ok((id, name, replaced)) => {
                self.mods_dirty = true;
                // только что поставленный мод включён, даже если раньше его выключали
                self.profile.disabled_mods.retain(|x| *x != id);
                if std::env::var("AOT_MODS_DIR").is_err() {
                    self.profile.save();
                }
                self.refresh_mods(Some(id.clone()));
                let errors = self.mods.iter().find(|m| m.id == id).map_or(0, |m| m.errors.len());
                let verb = if replaced { "обновлён" } else { "установлен" };
                if errors > 0 {
                    self.set_mod_status(&format!("Мод «{name}» {verb}, но не подключается — ошибки показаны выше."), -1);
                } else {
                    self.set_mod_status(&format!("Мод «{name}» {verb} и включён. Изменения действуют в новых партиях."), 1);
                }
                if let Some(ui) = self.mods_ui.as_mut() {
                    ui.url.clear();
                }
                godot_print!("мод {verb}: {id}");
            }
            Err(e) => {
                self.set_mod_status(&e, -1);
                godot_print!("мод не установлен: {e}");
            }
        }
    }

    /// Проигрыватель музыки меню: трек по кругу, плавное нарастание (общий код — `music.rs`).
    fn start_music(&mut self) {
        let mut owner = self.to_gd().upcast::<Node>();
        self.music_player = music::looping_player(&mut owner, &music::menu_track(), "MenuMusic");
        self.set_music(self.profile.music && !music::muted_for_tests());
    }

    fn set_music(&mut self, on: bool) {
        let Some(mut p) = self.music_player.clone() else { return };
        let mut owner = self.to_gd().upcast::<Node>();
        music::set_playing(&mut owner, &mut p, on, MUSIC_DB, 2.0);
    }}

// ---------------------------------------------------------------------------- выбор карты

/// Окно «подробнее» о карте: затемнение на весь экран и панель с картинкой, описанием и ресурсами.
struct MapDetails {
    root: Gd<Control>,
    image: Gd<TextureRect>,
    name: Gd<Label>,
    about: Gd<Label>,
    stats: Gd<Label>,
    /// Кнопка «Выбрать эту карту / фракцию».
    pick_btn: Gd<Button>,
    /// О чём открыто окно.
    pick: Pick,
}

/// Что показывает окно «подробнее» и что выбирает его кнопка.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick {
    Map(usize),
    Faction(usize),
}

/// Групповой портрет войск фракции (`assets/ui/factions/<папка>.png`, рендер из Blender).
fn faction_preview(f: Faction) -> Option<Gd<Texture2D>> {
    crate::assets::texture(&f.preview())
}

/// Карточка выбора (карта, фракция): картинка и подпись; рамки — по состоянию (см. `refresh_cards`).
fn picker_card(title: &str, tex: Option<Gd<Texture2D>>, size: Vector2, img_size: Vector2) -> Gd<Button> {
    let mut card = Button::new_alloc();
    card.set_custom_minimum_size(size);
    card.set_focus_mode(godot::classes::control::FocusMode::NONE);
    card.set_tooltip_text(&format!("{title} — левая кнопка: выбрать, правая: подробнее"));
    card.add_theme_stylebox_override("hover", &card_box(Color::from_rgba(0.10, 0.20, 0.42, 0.92), BTN_LIGHT, 3));
    card.add_theme_stylebox_override("pressed", &card_box(Color::from_rgba(0.03, 0.08, 0.22, 0.95), BTN_LIGHT, 3));
    card.add_theme_stylebox_override("focus", &StyleBoxFlat::new_gd());
    let mut inner = VBoxContainer::new_alloc();
    inner.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    for (side, off) in [(Side::LEFT, 10.0), (Side::TOP, 10.0), (Side::RIGHT, -10.0), (Side::BOTTOM, -8.0)] {
        inner.set_offset(side, off);
    }
    inner.set_mouse_filter(MouseFilter::IGNORE);
    inner.add_theme_constant_override("separation", 6);
    let mut img = TextureRect::new_alloc();
    if let Some(t) = tex {
        img.set_texture(&t);
    }
    img.set_expand_mode(ExpandMode::IGNORE_SIZE);
    img.set_stretch_mode(RectStretch::KEEP_ASPECT_CENTERED);
    img.set_custom_minimum_size(img_size);
    img.set_mouse_filter(MouseFilter::IGNORE);
    inner.add_child(&img);
    let mut name = label(title, 24);
    name.set_horizontal_alignment(HorizontalAlignment::CENTER);
    name.add_theme_color_override("font_color", Color::WHITE);
    name.set_mouse_filter(MouseFilter::IGNORE);
    inner.add_child(&name);
    card.add_child(&inner);
    card
}

/// Войско фракции по таблицам `rules`: кто есть в каждом роде войск, из чего оружие, есть ли стены.
fn faction_stats_text(f: Faction) -> String {
    use crate::rules::{self, BKind, Kind};
    let units = rules::units(f);
    let names = |pred: &dyn Fn(Kind) -> bool| units.iter().filter(|u| pred(u.kind)).map(|u| u.title).collect::<Vec<_>>().join(", ");
    let or_none = |s: String, none: &str| if s.is_empty() { none.to_string() } else { s };
    let infantry = names(&|k| matches!(k, Kind::Infantry | Kind::Ranged));
    let cavalry = or_none(names(&|k| k == Kind::Cavalry), "нет — конюшни у фракции нет");
    let siege = or_none(names(&|k| k == Kind::Siege), "нет");
    let fleet = or_none(names(&|k| k == Kind::Warship), "только рыбацкие лодки");
    let worker = or_none(names(&|k| k == Kind::Worker), "—");
    let tc = rules::building(f, BKind::TownCenter).map_or("—", |b| b.title);
    let metal = f.metal().to_lowercase();
    let walls = if rules::building(f, BKind::Wall).is_some() { "есть" } else { "нет" };
    format!(
        "Центр города: {tc} · добытчик: {worker}\n\
         Оружие куют из: {metal} · стены и ворота: {walls}\n\
         Пехота и стрелки: {infantry}\n\
         Конница: {cavalry}\n\
         Осада: {siege}\n\
         Флот: {fleet}"
    )
}

/// Вид сверху карты (`assets/ui/maps/<id>.png`, рендер из Blender, 512×512).
fn map_preview(id: &str) -> Option<Gd<Texture2D>> {
    crate::assets::texture(&format!("res://assets/ui/maps/{id}.png"))
}

/// Рамка карточки карты: тёмно-синий фон и цветная обводка.
fn card_box(bg: Color, border: Color, width: i32) -> Gd<StyleBoxFlat> {
    let mut sb = StyleBoxFlat::new_gd();
    sb.set_bg_color(bg);
    sb.set_border_width_all(width);
    sb.set_border_color(border);
    sb.set_corner_radius_all(6);
    sb.set_content_margin_all(8.0);
    sb
}

/// Большая карточка выбора на экране новой игры: скруглённый прямоугольник с картинкой, подпись снизу,
/// поверх — прозрачная кнопка с рамкой (под мышью светлеет).
struct BigCard {
    root: Gd<Control>,
    image: Gd<TextureRect>,
    name: Gd<Label>,
    button: Gd<Button>,
}

fn big_card(caption: &str, size: Vector2) -> BigCard {
    const R: i32 = 22;
    let mut root = Control::new_alloc();
    root.set_custom_minimum_size(size);
    // маска со скруглёнными углами: картинка и подпись рисуются только внутри неё
    let mut mask = godot::classes::Panel::new_alloc();
    mask.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    let mut sb = StyleBoxFlat::new_gd();
    sb.set_bg_color(Color::from_rgb(0.03, 0.08, 0.22));
    sb.set_corner_radius_all(R);
    sb.set_anti_aliased(true);
    mask.add_theme_stylebox_override("panel", &sb);
    mask.set_clip_children_mode(godot::classes::canvas_item::ClipChildrenMode::AND_DRAW);
    mask.set_mouse_filter(MouseFilter::IGNORE);
    let mut image = TextureRect::new_alloc();
    image.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    image.set_expand_mode(ExpandMode::IGNORE_SIZE);
    image.set_stretch_mode(RectStretch::KEEP_ASPECT_COVERED);
    image.set_mouse_filter(MouseFilter::IGNORE);
    mask.add_child(&image);
    // затемнение снизу под подписью
    let mut grad = Gradient::new_gd();
    grad.set_offsets(&PackedFloat32Array::from(&[0.0f32, 1.0][..]));
    grad.set_colors(&PackedColorArray::from(&[Color::from_rgba(0.0, 0.02, 0.06, 0.0), Color::from_rgba(0.0, 0.02, 0.06, 0.88)][..]));
    let mut gt = GradientTexture2D::new_gd();
    gt.set_gradient(&grad);
    gt.set_fill_from(Vector2::new(0.5, 0.0));
    gt.set_fill_to(Vector2::new(0.5, 1.0));
    gt.set_width(4);
    gt.set_height(64);
    let mut shade = TextureRect::new_alloc();
    shade.set_texture(&gt);
    shade.set_expand_mode(ExpandMode::IGNORE_SIZE);
    shade.set_stretch_mode(RectStretch::SCALE);
    shade.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    shade.set_anchor(Side::TOP, 0.5);
    shade.set_offset(Side::TOP, 0.0);
    shade.set_mouse_filter(MouseFilter::IGNORE);
    mask.add_child(&shade);
    let mut text = VBoxContainer::new_alloc();
    text.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_WIDE);
    text.set_offset(Side::LEFT, 24.0);
    text.set_offset(Side::RIGHT, -24.0);
    text.set_offset(Side::TOP, -96.0);
    text.set_offset(Side::BOTTOM, -16.0);
    text.set_alignment(godot::classes::box_container::AlignmentMode::END);
    text.set_mouse_filter(MouseFilter::IGNORE);
    let mut cap = label(&format!("{caption}  ·  нажмите, чтобы выбрать"), 16);
    cap.add_theme_color_override("font_color", GOLD);
    cap.set_mouse_filter(MouseFilter::IGNORE);
    text.add_child(&cap);
    let mut name = label("", 36);
    name.add_theme_color_override("font_color", Color::WHITE);
    name.add_theme_color_override("font_outline_color", Color::from_rgb(0.02, 0.05, 0.14));
    name.add_theme_constant_override("outline_size", 6);
    name.set_mouse_filter(MouseFilter::IGNORE);
    text.add_child(&name);
    mask.add_child(&text);
    root.add_child(&mask);
    // кнопка поверх всей карточки: рамка, под мышью — ярче и толще
    let frame = |border: Color, width: i32, fill: Color| {
        let mut f = StyleBoxFlat::new_gd();
        f.set_bg_color(fill);
        f.set_border_width_all(width);
        f.set_border_color(border);
        f.set_corner_radius_all(R);
        f.set_anti_aliased(true);
        f
    };
    let mut button = Button::new_alloc();
    button.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    button.set_focus_mode(godot::classes::control::FocusMode::NONE);
    button.add_theme_stylebox_override("normal", &frame(Color::from_rgba(0.55, 0.75, 1.0, 0.55), 3, Color::from_rgba(0.0, 0.0, 0.0, 0.0)));
    button.add_theme_stylebox_override("hover", &frame(BTN_LIGHT, 5, Color::from_rgba(1.0, 1.0, 1.0, 0.07)));
    button.add_theme_stylebox_override("pressed", &frame(GOLD, 5, Color::from_rgba(0.0, 0.0, 0.0, 0.12)));
    button.add_theme_stylebox_override("hover_pressed", &frame(GOLD, 5, Color::from_rgba(0.0, 0.0, 0.0, 0.12)));
    button.add_theme_stylebox_override("focus", &StyleBoxFlat::new_gd());
    root.add_child(&button);
    BigCard { root, image, name, button }
}

/// Тёмная скруглённая подложка под группу настроек (читается на светлом фоне меню).
fn panel_box(content: &Gd<impl Inherits<Control>>, min: Vector2) -> Gd<PanelContainer> {
    let mut p = PanelContainer::new_alloc();
    let mut sb = StyleBoxFlat::new_gd();
    sb.set_bg_color(Color::from_rgba(0.02, 0.06, 0.16, 0.82));
    sb.set_corner_radius_all(16);
    sb.set_border_width_all(1);
    sb.set_border_color(Color::from_rgba(0.55, 0.75, 1.0, 0.35));
    sb.set_content_margin_all(18.0);
    p.add_theme_stylebox_override("panel", &sb);
    p.set_custom_minimum_size(min);
    p.add_child(&content.clone().upcast::<Control>());
    p
}

/// Число с неразрывными пробелами между тысячами: 10327 → «10 327».
fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (k, ch) in s.chars().enumerate() {
        if k > 0 && (s.len() - k) % 3 == 0 {
            out.push('\u{a0}');
        }
        out.push(ch);
    }
    out
}

/// Ресурсы карты по её файлу: деревья, горы, еда, вода.
fn map_stats_text(id: &str) -> String {
    let data = match crate::map::load_data(&format!("res://assets/maps/{id}/{id}.json")) {
        Ok(d) => d,
        Err(e) => return format!("Не удалось прочитать карту: {e}"),
    };
    let count = |kind: &str| data.entities.iter().filter(|e| e.kind == kind).count();
    let (trees, mountains, bushes, animals, fish) = (count("tree"), count("mountain"), count("bush"), count("animal"), count("fish"));
    let food = bushes + animals + fish;
    let wood_word = match trees {
        0..4000 => "мало",
        4000..10000 => "средне",
        10000..13000 => "много",
        _ => "очень много",
    };
    let rock_word = match mountains {
        0..80 => "мало",
        80..150 => "средне",
        _ => "много",
    };
    let food_word = match food {
        0..220 => "мало",
        220..380 => "средне",
        _ => "много",
    };
    let (w, h) = (data.size[0] as f32 * data.cell_size, data.size[1] as f32 * data.cell_size);
    let fish_part = if fish > 0 { format!(", {} рыбных мест", thousands(fish)) } else { String::new() };
    let water = if fish > 0 { "Есть вода с рыбой — можно построить порт и флот" } else { "Воды для кораблей нет — порт не построить" };
    format!(
        "Размер: {w:.0} × {h:.0} м · игроков: до 12 (углы карты и свободные места)\n\
         Дерево — {wood_word}: {} деревьев\n\
         Камень и железо/обсидиан — {rock_word}: {} гор\n\
         Еда — {food_word}: {} кустов, {} животных{fish_part}\n\
         {water}",
        thousands(trees),
        thousands(mountains),
        thousands(bushes),
        thousands(animals),
    )
}

impl MainMenu {
    /// Экран выбора карты: карточки с видом сверху. ЛКМ — выбрать, ПКМ — подробнее о карте.
    fn build_maps(&mut self) -> Gd<Control> {
        let gd = self.to_gd();
        let mut v = VBoxContainer::new_alloc();
        v.add_theme_constant_override("separation", 12);
        v.add_child(&title("Выбор карты", 44));
        let mut grid = GridContainer::new_alloc();
        // карт из модов может быть много: тогда по 4 в ряд и прокрутка
        let n = maps().len();
        let cols = if n > 6 { 4 } else { 3 };
        grid.set_columns(cols);
        grid.add_theme_constant_override("h_separation", 18);
        grid.add_theme_constant_override("v_separation", 18);
        for (i, m) in maps().iter().enumerate() {
            let card = picker_card(m.title, map_preview(m.id), Vector2::new(262.0, 292.0), Vector2::new(242.0, 236.0));
            card.signals().pressed().connect_other(&gd, move |me: &mut MainMenu| {
                me.pick_map(i);
                me.show_screen(1);
            });
            // правая кнопка мыши по карточке под курсором — окно «подробнее»
            card.signals().gui_input().connect_other(&gd, move |me: &mut MainMenu, ev: Gd<InputEvent>| {
                if let Ok(mb) = ev.try_cast::<InputEventMouseButton>() {
                    if mb.is_pressed() && mb.get_button_index() == MouseButton::RIGHT {
                        me.show_details(i);
                    }
                }
            });
            grid.add_child(&card);
            self.map_cards.push(card);
        }
        let rows = n.div_ceil(cols as usize) as f32;
        v.add_child(&scroll_wrap(grid, cols as f32 * 262.0 + (cols - 1) as f32 * 18.0, (rows * 292.0 + (rows - 1.0) * 18.0).min(602.0)));
        let mut hint = label("Левая кнопка мыши — выбрать карту, правая — подробнее о ней", 20);
        hint.set_horizontal_alignment(HorizontalAlignment::CENTER);
        hint.add_theme_color_override("font_color", Color::from_rgba(1.0, 1.0, 1.0, 0.85));
        v.add_child(&hint);
        let mut back = button("Назад");
        back.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        back.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.show_screen(1));
        v.add_child(&back);
        self.refresh_cards();
        centered(v)
    }

    /// Окно «подробнее»: картинка карты слева, справа название, описание, ресурсы и кнопки.
    fn build_details(&mut self) -> MapDetails {
        let gd = self.to_gd();
        let mut root = Control::new_alloc();
        root.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        root.set_visible(false);
        // затемнение: щелчок мимо окна закрывает его
        let mut dim = ColorRect::new_alloc();
        dim.set_color(Color::from_rgba(0.0, 0.02, 0.06, 0.6));
        dim.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        dim.signals().gui_input().connect_other(&gd, |me: &mut MainMenu, ev: Gd<InputEvent>| {
            if let Ok(mb) = ev.try_cast::<InputEventMouseButton>() {
                if mb.is_pressed() {
                    me.hide_details();
                }
            }
        });
        root.add_child(&dim);
        let mut panel = PanelContainer::new_alloc();
        let mut sb = card_box(Color::from_rgba(0.03, 0.08, 0.22, 0.97), BTN_LIGHT, 2);
        sb.set_content_margin_all(22.0);
        panel.add_theme_stylebox_override("panel", &sb);
        let mut h = HBoxContainer::new_alloc();
        h.add_theme_constant_override("separation", 24);
        let mut image = TextureRect::new_alloc();
        image.set_expand_mode(ExpandMode::IGNORE_SIZE);
        image.set_stretch_mode(RectStretch::KEEP_ASPECT_CENTERED);
        image.set_custom_minimum_size(Vector2::new(420.0, 420.0));
        h.add_child(&image);
        let mut col = VBoxContainer::new_alloc();
        col.add_theme_constant_override("separation", 14);
        col.set_custom_minimum_size(Vector2::new(580.0, 0.0));
        let mut name = label("", 40);
        name.add_theme_color_override("font_color", GOLD);
        col.add_child(&name);
        let mut about = label("", 21);
        about.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
        about.set_custom_minimum_size(Vector2::new(580.0, 0.0));
        col.add_child(&about);
        let mut stats = label("", 19);
        stats.set_autowrap_mode(godot::classes::text_server::AutowrapMode::WORD_SMART);
        stats.set_custom_minimum_size(Vector2::new(580.0, 0.0));
        stats.add_theme_color_override("font_color", Color::from_rgb(0.80, 0.90, 1.0));
        stats.add_theme_constant_override("line_spacing", 6);
        col.add_child(&stats);
        let mut spacer = Control::new_alloc();
        spacer.set_v_size_flags(SizeFlags::EXPAND_FILL);
        col.add_child(&spacer);
        let mut buttons = HBoxContainer::new_alloc();
        buttons.add_theme_constant_override("separation", 12);
        let mut pick = button("Выбрать эту карту");
        pick.set_custom_minimum_size(Vector2::new(300.0, 52.0));
        pick.signals().pressed().connect_other(&gd, |me: &mut MainMenu| {
            match me.details.as_ref().map(|d| d.pick) {
                Some(Pick::Map(k)) => me.pick_map(k),
                Some(Pick::Faction(k)) => me.pick_faction(k),
                None => {}
            }
            me.show_screen(1);
        });
        let mut close = button("Закрыть");
        close.set_custom_minimum_size(Vector2::new(200.0, 52.0));
        close.signals().pressed().connect_other(&gd, |me: &mut MainMenu| me.hide_details());
        buttons.add_child(&pick.clone());
        buttons.add_child(&close);
        col.add_child(&buttons);
        h.add_child(&col);
        panel.add_child(&h);
        let mut c = CenterContainer::new_alloc();
        c.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        c.set_mouse_filter(MouseFilter::IGNORE);
        c.add_child(&panel);
        root.add_child(&c);
        MapDetails { root, image, name, about, stats, pick_btn: pick, pick: Pick::Map(0) }
    }

    fn show_details(&mut self, k: usize) {
        if self.map_stats[k].is_none() {
            self.map_stats[k] = Some(map_stats_text(maps()[k].id));
        }
        let stats = self.map_stats[k].clone().unwrap_or_default();
        let Some(d) = self.details.as_mut() else { return };
        d.pick = Pick::Map(k);
        d.pick_btn.set_text("Выбрать эту карту");
        if let Some(t) = map_preview(maps()[k].id) {
            d.image.set_texture(&t);
        }
        d.name.set_text(maps()[k].title);
        d.about.set_text(maps()[k].about);
        d.stats.set_text(&stats);
        d.root.set_visible(true);
    }

    fn hide_details(&mut self) {
        if let Some(d) = self.details.as_mut() {
            d.root.set_visible(false);
        }
    }

    // ---- для автопроверки выбора карт (AOT_MAPTEST, ведёт game_root.rs)
    pub fn test_open_maps(&mut self) {
        self.show_screen(4);
    }

    pub fn test_card_center(&self, i: usize) -> Option<Vector2> {
        self.map_cards.get(i).map(|c| {
            let r = c.get_global_rect();
            r.position + r.size / 2.0
        })
    }

    pub fn test_open_factions(&mut self) {
        self.show_screen(5);
    }

    pub fn test_faction_center(&self, i: usize) -> Option<Vector2> {
        self.faction_cards.get(i).map(|c| {
            let r = c.get_global_rect();
            r.position + r.size / 2.0
        })
    }

    pub fn test_state(&self) -> String {
        let screen = self.screens.iter().position(|s| s.is_visible()).unwrap_or(99);
        let details = self.details.as_ref().map(|d| (d.root.is_visible(), d.pick));
        let button = self.map_card.as_ref().map(|c| c.name.get_text().to_string()).unwrap_or_default();
        let fbutton = self.faction_card.as_ref().map(|c| c.name.get_text().to_string()).unwrap_or_default();
        format!(
            "экран {screen}, окно подробнее {details:?}, выбрана карта {} ({}), кнопка «{button}», фракция {} «{fbutton}»",
            self.map_sel,
            maps()[self.selected_map()].title,
            self.faction_sel
        )
    }

    fn pick_map(&mut self, k: usize) {
        self.map_sel = k.min(maps().len() - 1);
        self.update_map_button();
        self.refresh_cards();
    }

    /// Кнопка «Карта» на экране новой игры показывает выбранную карту.
    fn update_map_button(&mut self) {
        let m = &maps()[self.selected_map()];
        if let Some(c) = self.map_card.as_mut() {
            c.name.set_text(m.title);
            if let Some(t) = map_preview(m.id) {
                c.image.set_texture(&t);
            }
            c.button.set_tooltip_text(&format!("Карта: {} — нажмите, чтобы выбрать другую", m.title));
        }
    }

    /// Выбранная карта — в золотой рамке, остальные — в тёмно-синей.
    fn refresh_cards(&mut self) {
        let sel = self.selected_map();
        for (i, c) in self.map_cards.iter_mut().enumerate() {
            let sb = if i == sel {
                card_box(Color::from_rgba(0.06, 0.14, 0.34, 0.92), GOLD, 4)
            } else {
                card_box(Color::from_rgba(0.03, 0.08, 0.22, 0.85), Color::from_rgba(0.35, 0.55, 0.85, 0.6), 2)
            };
            c.add_theme_stylebox_override("normal", &sb);
        }
        let fsel = self.faction_sel;
        for (i, c) in self.faction_cards.iter_mut().enumerate() {
            let sb = if i == fsel {
                card_box(Color::from_rgba(0.06, 0.14, 0.34, 0.92), GOLD, 4)
            } else {
                card_box(Color::from_rgba(0.03, 0.08, 0.22, 0.85), Color::from_rgba(0.35, 0.55, 0.85, 0.6), 2)
            };
            c.add_theme_stylebox_override("normal", &sb);
        }
    }

    // ---------------------------------------------------------------- выбор фракции
    /// Экран выбора фракции: карточки с групповым портретом войск. ЛКМ — выбрать, ПКМ — подробнее.
    fn build_factions(&mut self) -> Gd<Control> {
        let gd = self.to_gd();
        let mut v = VBoxContainer::new_alloc();
        v.add_theme_constant_override("separation", 12);
        v.add_child(&title("Выбор фракции", 44));
        let mut grid = GridContainer::new_alloc();
        // фракций из модов может быть много: тогда карточки меньше, по 4 в ряд и прокрутка
        let n = Faction::count();
        let (cols, cw, ch) = if n > 3 { (4, 300.0, 330.0) } else { (3, 340.0, 392.0) };
        grid.set_columns(cols);
        grid.add_theme_constant_override("h_separation", 22);
        grid.add_theme_constant_override("v_separation", 18);
        for (i, f) in Faction::all().into_iter().enumerate() {
            let card = picker_card(f.title(), faction_preview(f), Vector2::new(cw, ch), Vector2::new(cw - 20.0, ch - 56.0));
            card.signals().pressed().connect_other(&gd, move |me: &mut MainMenu| {
                me.pick_faction(i);
                me.show_screen(1);
            });
            card.signals().gui_input().connect_other(&gd, move |me: &mut MainMenu, ev: Gd<InputEvent>| {
                if let Ok(mb) = ev.try_cast::<InputEventMouseButton>() {
                    if mb.is_pressed() && mb.get_button_index() == MouseButton::RIGHT {
                        me.show_faction_details(i);
                    }
                }
            });
            grid.add_child(&card);
            self.faction_cards.push(card);
        }
        let rows = n.div_ceil(cols as usize) as f32;
        v.add_child(&scroll_wrap(grid, cols as f32 * cw + (cols - 1) as f32 * 22.0, (rows * ch + (rows - 1.0) * 18.0).min(560.0)));
        let mut hint = label("Левая кнопка мыши — выбрать фракцию, правая — подробнее о ней", 20);
        hint.set_horizontal_alignment(HorizontalAlignment::CENTER);
        hint.add_theme_color_override("font_color", Color::from_rgba(1.0, 1.0, 1.0, 0.85));
        v.add_child(&hint);
        let mut back = button("Назад");
        back.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        back.signals().pressed().connect_other(&gd, |m: &mut MainMenu| m.show_screen(1));
        v.add_child(&back);
        self.refresh_cards();
        centered(v)
    }

    fn show_faction_details(&mut self, k: usize) {
        let f = Faction::nth(k);
        let Some(d) = self.details.as_mut() else { return };
        d.pick = Pick::Faction(k);
        d.pick_btn.set_text("Выбрать эту фракцию");
        if let Some(t) = faction_preview(f) {
            d.image.set_texture(&t);
        }
        d.name.set_text(f.title());
        d.about.set_text(f.about());
        d.stats.set_text(&faction_stats_text(f));
        d.root.set_visible(true);
    }

    fn pick_faction(&mut self, k: usize) {
        self.faction_sel = k.min(Faction::count() - 1);
        self.update_faction_button();
        self.refresh_cards();
    }

    /// Строка «Перемирие» (длительность) видна только при режиме «Перемирие»; «Смена каждые» — только с днём и ночью.
    fn refresh_mode(&mut self) {
        let truce = self.mode.as_ref().is_some_and(|o| o.get_selected() == 1);
        if let Some(r) = self.truce_row.as_mut() {
            r.set_visible(truce);
        }
        let dn = self.daynight.as_ref().is_some_and(|o| o.get_selected() == 1);
        if let Some(r) = self.daynight_row.as_mut() {
            r.set_visible(dn);
        }
    }

    /// Кнопка «Фракция» на экране новой игры показывает выбранную фракцию.
    fn update_faction_button(&mut self) {
        let f = Faction::nth(self.faction_sel);
        if let Some(c) = self.faction_card.as_mut() {
            c.name.set_text(f.title());
            if let Some(t) = faction_preview(f) {
                c.image.set_texture(&t);
            }
            c.button.set_tooltip_text(&format!("Фракция: {} — нажмите, чтобы выбрать другую", f.title()));
        }
    }
}
