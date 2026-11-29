//! RTS-камера: смотрит на точку на земле под наклоном.
//!
//! Управление:
//! - WASD / стрелки или курсор у края окна — сдвиг;
//! - колесо мыши — приближение;
//! - зажатое колесо (средняя кнопка) + движение мыши — поворот (влево-вправо) и наклон (вверх-вниз);
//! - Q/E — поворот, R/F — наклон, Home — вид по умолчанию.
//! Клавиши берутся по физическому положению, поэтому работают и в русской раскладке.

use std::f32::consts::PI;
use std::rc::Rc;

use godot::classes::{Camera3D, DisplayServer, ICamera3D, Input, InputEvent, InputEventMouseButton, InputEventMouseMotion};
use godot::global::{Key, MouseButton, MouseButtonMask};
use godot::prelude::*;

use crate::map::Heightmap;

const MIN_DISTANCE: f32 = 16.0;
const MAX_DISTANCE: f32 = 240.0;
const PITCH_DEFAULT: f32 = 52.0;
const PITCH_MIN: f32 = 28.0;
const PITCH_MAX: f32 = 80.0;
/// Ширина полосы у края окна, где курсор двигает камеру (пикселей).
const EDGE: f32 = 14.0;

#[derive(GodotClass)]
#[class(base = Camera3D)]
pub struct RtsCamera {
    base: Base<Camera3D>,
    focus: Vector2,
    target_focus: Vector2,
    distance: f32,
    target_distance: f32,
    yaw: f32,
    target_yaw: f32,
    pitch: f32,
    target_pitch: f32,
    map_size: Vector2,
    ground: Option<Rc<Heightmap>>,
}

#[godot_api]
impl ICamera3D for RtsCamera {
    fn init(base: Base<Camera3D>) -> Self {
        Self {
            base,
            focus: Vector2::ZERO,
            target_focus: Vector2::ZERO,
            distance: 70.0,
            target_distance: 70.0,
            yaw: 0.0,
            target_yaw: 0.0,
            pitch: PITCH_DEFAULT,
            target_pitch: PITCH_DEFAULT,
            map_size: Vector2::new(700.0, 700.0),
            ground: None,
        }
    }

    fn ready(&mut self) {
        let mut cam = self.base_mut();
        cam.set_fov(45.0);
        cam.set_near(0.5);
        cam.set_far(2500.0);
    }

    fn process(&mut self, delta: f64) {
        // ролик (AOT_CINEMA): камерой правит режиссёр матча через set_view, мышь и клавиши не трогают
        if std::env::var("AOT_CINEMA").is_ok() {
            return;
        }
        let dt = (delta as f32).min(0.1);
        let input = Input::singleton();
        let key = |k: Key| input.is_physical_key_pressed(k);
        let mut mv = Vector2::ZERO;
        if key(Key::W) || key(Key::UP) {
            mv.y -= 1.0;
        }
        if key(Key::S) || key(Key::DOWN) {
            mv.y += 1.0;
        }
        if key(Key::A) || key(Key::LEFT) {
            mv.x -= 1.0;
        }
        if key(Key::D) || key(Key::RIGHT) {
            mv.x += 1.0;
        }
        // курсор у края окна (только когда окно активно и курсор внутри)
        // (не в проверочных снимках: там курсор человека мог бы увести камеру с места)
        let shots = std::env::var("AOT_SCREENSHOT").is_ok_and(|s| !s.is_empty());
        if !shots && DisplayServer::singleton().window_is_focused() && !input.is_mouse_button_pressed(MouseButton::MIDDLE) {
            if let Some(vp) = self.base().get_viewport() {
                let m = vp.get_mouse_position();
                let size = vp.get_visible_rect().size;
                // над миникартой (она в углу у края) край не двигает камеру: ею управляют щелчки
                let over_minimap = vp.gui_get_hovered_control().is_some_and(|c| c.is_class("TextureRect"));
                if !over_minimap && m.x >= 0.0 && m.y >= 0.0 && m.x <= size.x && m.y <= size.y {
                    if m.x < EDGE {
                        mv.x -= 1.0;
                    } else if m.x > size.x - EDGE {
                        mv.x += 1.0;
                    }
                    if m.y < EDGE {
                        mv.y -= 1.0;
                    } else if m.y > size.y - EDGE {
                        mv.y += 1.0;
                    }
                }
            }
        }
        if key(Key::Q) {
            self.target_yaw += 1.8 * dt;
        }
        if key(Key::E) {
            self.target_yaw -= 1.8 * dt;
        }
        if key(Key::R) {
            self.target_pitch = (self.target_pitch + 45.0 * dt).min(PITCH_MAX);
        }
        if key(Key::F) {
            self.target_pitch = (self.target_pitch - 45.0 * dt).max(PITCH_MIN);
        }
        if key(Key::HOME) {
            self.target_yaw = (self.target_yaw / (2.0 * PI)).round() * 2.0 * PI;
            self.target_pitch = PITCH_DEFAULT;
            self.target_distance = 70.0;
        }
        if mv != Vector2::ZERO {
            let speed = self.distance * 1.2;
            self.pan(mv.normalized() * speed * dt);
        }
        // плавное приближение к целевым значениям
        let k = 1.0 - (-12.0 * dt).exp();
        self.distance += (self.target_distance - self.distance) * k;
        self.yaw += (self.target_yaw - self.yaw) * k;
        self.pitch += (self.target_pitch - self.pitch) * k;
        self.focus += (self.target_focus - self.focus) * (1.0 - (-18.0 * dt).exp());
        self.update_transform();
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if std::env::var("AOT_CINEMA").is_ok() {
            return;
        }
        if let Ok(mb) = event.clone().try_cast::<InputEventMouseButton>() {
            if mb.is_pressed() {
                if mb.get_button_index() == MouseButton::WHEEL_UP {
                    self.target_distance = (self.target_distance * 0.88).max(MIN_DISTANCE);
                } else if mb.get_button_index() == MouseButton::WHEEL_DOWN {
                    self.target_distance = (self.target_distance * 1.12).min(MAX_DISTANCE);
                }
            }
        } else if let Ok(mm) = event.try_cast::<InputEventMouseMotion>() {
            if mm.get_button_mask().is_set(MouseButtonMask::MIDDLE) {
                let r = mm.get_relative();
                self.target_yaw -= r.x * 0.006;
                self.target_pitch = (self.target_pitch + r.y * 0.25).clamp(PITCH_MIN, PITCH_MAX);
            }
        }
    }
}

impl RtsCamera {
    /// Карта, на которой работает камера: границы и рельеф. `start` — точка (x, z), куда смотреть сначала.
    pub fn setup(&mut self, map_size: Vector2, ground: Rc<Heightmap>, start: Vector2) {
        self.map_size = map_size;
        self.ground = Some(ground);
        self.focus = start;
        self.target_focus = start;
        self.update_transform();
    }

    /// Навести камеру на точку (x, z).
    pub fn focus_on(&mut self, p: Vector2) {
        self.focus = p;
        self.target_focus = p;
    }

    /// Сразу поставить камеру: точка (x, z), поворот вокруг вертикали (рад), наклон (градусы), расстояние.
    pub fn set_view(&mut self, focus: Vector2, yaw: f32, pitch: f32, distance: f32) {
        self.focus = focus;
        self.target_focus = focus;
        self.yaw = yaw;
        self.target_yaw = yaw;
        self.pitch = pitch;
        self.target_pitch = pitch;
        self.distance = distance;
        self.target_distance = distance;
        self.update_transform();
    }

    /// Расстояние от камеры до точки, на которую она смотрит (м).
    pub fn pitch(&self) -> f32 {
        self.pitch
    }

    pub fn distance(&self) -> f32 {
        self.distance
    }

    pub fn set_distance(&mut self, d: f32) {
        self.distance = d;
        self.target_distance = d;
    }

    /// Сдвиг в осях экрана: x — вправо, y — вниз по экрану (к камере).
    fn pan(&mut self, d: Vector2) {
        let (s, c) = self.target_yaw.sin_cos();
        let right = Vector2::new(c, -s);
        let back = Vector2::new(s, c);
        self.target_focus += right * d.x + back * d.y;
        self.target_focus.x = self.target_focus.x.clamp(0.0, self.map_size.x);
        self.target_focus.y = self.target_focus.y.clamp(0.0, self.map_size.y);
    }

    fn update_transform(&mut self) {
        let ground_y = self.ground.as_ref().map_or(0.0, |g| g.height_at(self.focus.x, self.focus.y).max(0.0));
        let target = Vector3::new(self.focus.x, ground_y, self.focus.y);
        let pitch = self.pitch.to_radians();
        let (s, c) = self.yaw.sin_cos();
        let offset = Vector3::new(s * pitch.cos(), pitch.sin(), c * pitch.cos()) * self.distance;
        if self.base().is_inside_tree() {
            self.base_mut().look_at_from_position(target + offset, target);
        }
    }
}
