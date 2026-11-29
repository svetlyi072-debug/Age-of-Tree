//! Миникарта: картинка карты из Blender (пиксель = клетка), поверх — туман, здания и юниты цветами игроков,
//! рамка того, что видит камера. Перерисовывается в Rust в буфер RGB и целиком отдаётся в текстуру.

use godot::classes::image::Format;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::{Image, ImageTexture, Texture2D, TextureRect};
use godot::prelude::*;

use super::fog::Fog;
use super::view::PLAYER_COLORS;
use super::world::World;

pub struct Minimap {
    n: i32,
    base: Vec<u8>,
    buf: Vec<u8>,
    img: Gd<Image>,
    tex: Gd<ImageTexture>,
    pub rect: Gd<TextureRect>,
    t: f32,
}

/// Картинка карты n×n в RGB: из minimap.png, а если её нет (или нет видеокарты) — суша/вода по сетке.
fn load_base(path: &str, w: &World) -> Vec<u8> {
    let n = w.grid.n;
    let from_tex = crate::assets::image(path);
    let from_file = || {
        let global = godot::classes::ProjectSettings::singleton().globalize_path(path).to_string();
        Image::load_from_file(&global)
    };
    if let Some(mut img) = from_tex.or_else(from_file) {
        if img.is_compressed() {
            img.decompress();
        }
        img.convert(Format::RGB8);
        if img.get_width() != n || img.get_height() != n {
            img.resize(n, n);
        }
        let data = img.get_data().to_vec();
        if data.len() == (n * n * 3) as usize {
            return data;
        }
    }
    let mut out = Vec::with_capacity((n * n * 3) as usize);
    for j in 0..n {
        for i in 0..n {
            let c = if w.grid.is_land((i, j)) { [168, 176, 150] } else { [52, 84, 110] };
            out.extend_from_slice(&c);
        }
    }
    out
}

fn rgb(c: Color) -> [u8; 3] {
    [(c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8]
}

impl Minimap {
    pub fn new(map_id: &str, w: &World, side: f32) -> Self {
        let n = w.grid.n;
        let base = load_base(&format!("res://assets/maps/{map_id}/minimap.png"), w);
        let buf = base.clone();
        let img = Image::create_from_data(n, n, false, Format::RGB8, &PackedByteArray::from(buf.clone())).unwrap_or_else(Image::new_gd);
        let tex = ImageTexture::create_from_image(&img).unwrap_or_else(ImageTexture::new_gd);
        let mut rect = TextureRect::new_alloc();
        rect.set_texture(&tex);
        rect.set_expand_mode(ExpandMode::IGNORE_SIZE);
        rect.set_stretch_mode(StretchMode::SCALE);
        rect.set_custom_minimum_size(Vector2::new(side, side));
        rect.set_tooltip_text("Левая кнопка — перейти, правая — отправить выделенных");
        Self { n, base, buf, img, tex, rect, t: 0.0 }
    }

    /// Точка мира (x, z в метрах) по точке на миникарте (в пикселях элемента).
    pub fn to_world(&self, local: Vector2, cell: f32) -> Vector2 {
        let size = self.rect.get_size();
        let uv = Vector2::new((local.x / size.x.max(1.0)).clamp(0.0, 1.0), (local.y / size.y.max(1.0)).clamp(0.0, 1.0));
        uv * (self.n as f32 * cell)
    }

    fn put(&mut self, x: i32, y: i32, c: [u8; 3]) {
        if x >= 0 && y >= 0 && x < self.n && y < self.n {
            let k = ((y * self.n + x) * 3) as usize;
            self.buf[k..k + 3].copy_from_slice(&c);
        }
    }

    fn square(&mut self, cx: i32, cy: i32, half: i32, c: [u8; 3]) {
        for y in cy - half..=cy + half {
            for x in cx - half..=cx + half {
                self.put(x, y, c);
            }
        }
    }

    fn line(&mut self, a: Vector2, b: Vector2, c: [u8; 3]) {
        let steps = (b - a).length().ceil().max(1.0) as i32;
        for s in 0..=steps {
            let p = a.lerp(b, s as f32 / steps as f32);
            self.put(p.x.round() as i32, p.y.round() as i32, c);
        }
    }

    /// Перерисовка не чаще 4 раз в секунду. `view` — углы видимой камерой области (x, z в метрах).
    pub fn update(&mut self, w: &World, fog: &Fog, selected: &[usize], view: Option<[Vector2; 4]>, dt: f32) {
        self.t -= dt;
        if self.t > 0.0 {
            return;
        }
        self.t = 0.25;
        let n = self.n;
        let cell = w.cell();
        // рельеф и ресурсы под туманом
        for j in 0..n {
            for i in 0..n {
                let k = ((j * n + i) * 3) as usize;
                let f = if fog.visible_cell((i, j)) {
                    1.0
                } else if fog.seen_cell((i, j)) {
                    0.5
                } else {
                    -1.0
                };
                if f < 0.0 {
                    self.buf[k..k + 3].copy_from_slice(&[24, 27, 34]);
                } else {
                    for c in 0..3 {
                        self.buf[k + c] = (self.base[k + c] as f32 * f) as u8;
                    }
                }
            }
        }
        // здания: свои и замеченные чужие
        for (id, b) in w.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.alive()) else { continue };
            if !fog.shows_building(w, id) {
                continue;
            }
            let col = rgb(PLAYER_COLORS[b.owner % PLAYER_COLORS.len()].darkened(0.15));
            let (i, j, s) = b.rect();
            let s = s.max(2);
            for y in j..j + s {
                for x in i..i + s {
                    self.put(x, y, col);
                }
            }
        }
        // юниты: свои и союзные всегда, вражеские — только в обзоре
        for (id, u) in w.units.iter().enumerate() {
            let Some(u) = u.as_ref().filter(|u| u.alive()) else { continue };
            if w.at_war(u.owner, 0) && !fog.sees(u.pos) {
                continue;
            }
            let col = if selected.contains(&id) { [255, 255, 255] } else { rgb(PLAYER_COLORS[u.owner % PLAYER_COLORS.len()]) };
            let (x, y) = ((u.pos.x / cell) as i32, (u.pos.y / cell) as i32);
            self.square(x, y, 1, col);
        }
        // граница карты
        let e = (n - 1) as f32;
        let border = [92, 98, 110];
        self.line(Vector2::new(0.0, 0.0), Vector2::new(e, 0.0), border);
        self.line(Vector2::new(e, 0.0), Vector2::new(e, e), border);
        self.line(Vector2::new(e, e), Vector2::new(0.0, e), border);
        self.line(Vector2::new(0.0, e), Vector2::new(0.0, 0.0), border);
        // рамка камеры
        if let Some(v) = view {
            let px: Vec<Vector2> = v.iter().map(|p| *p / cell).collect();
            for k in 0..4 {
                self.line(px[k], px[(k + 1) % 4], [245, 245, 235]);
            }
        }
        let data = PackedByteArray::from(self.buf.as_slice());
        self.img.set_data(n, n, false, Format::RGB8, &data);
        self.tex.update(&self.img);
    }
}
