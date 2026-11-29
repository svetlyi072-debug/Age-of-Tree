//! Туман войны игрока 0: что видно сейчас (обзор своих юнитов и зданий) и что уже разведано.
//!
//! Неразведанное — почти чёрное, разведанное — притушено: рельеф и ресурсы видны, чужие юниты — нет,
//! чужие здания — такими, какими их видели. Рисует туман один прямоугольник на весь экран: шейдер ведёт
//! луч из камеры через пиксель до земли и затемняет пиксель по текстуре тумана в этой точке (пиксель
//! текстуры = клетка карты). Так затемняется всё сразу: земля, деревья, горы, здания. Буфер глубины не
//! читается: его копия на слабой видеокарте стоила около 6 FPS.

use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture, MeshInstance3D, Node3D, QuadMesh, Shader, ShaderMaterial};
use godot::prelude::*;

use super::vision::Vision;
use super::world::World;

const SHADER: &str = r#"
shader_type spatial;
render_mode unshaded, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;

uniform sampler2D fog_tex : filter_linear, repeat_disable;
uniform float map_size = 700.0;
// высота земли там, куда смотрит камера: луч из камеры продолжается до неё
uniform float ground_y = 0.0;

void vertex() {
	// прямоугольник на весь экран
	POSITION = vec4(VERTEX.xy * 2.0, 0.0, 1.0);
}

void fragment() {
	// луч из камеры через пиксель (любая глубина 0.5 лежит на нём и в OpenGL, и в Vulkan)
	vec4 p = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, 0.5, 1.0);
	vec3 dir = mat3(INV_VIEW_MATRIX) * normalize(p.xyz / p.w);
	vec3 cam = INV_VIEW_MATRIX[3].xyz;
	ALBEDO = vec3(0.015, 0.02, 0.035);
	if (dir.y > -0.002) {
		ALPHA = 0.0; // небо
	} else {
		vec2 xz = cam.xz + dir.xz * ((cam.y - ground_y) / -dir.y);
		vec2 uv = xz / map_size;
		// 0 — не разведано, ~0.47 — разведано, 1 — видно сейчас
		float v = texture(fog_tex, uv).r;
		float a = v < 0.47 ? mix(0.94, 0.5, v / 0.47) : mix(0.5, 0.0, (v - 0.47) / 0.53);
		// за краем карты туман сходит на нет (там только море и небо)
		vec2 out_m = max(max(-uv, uv - 1.0), 0.0) * map_size;
		ALPHA = a * (1.0 - clamp(max(out_m.x, out_m.y) / 40.0, 0.0, 1.0));
	}
}
"#;

/// Значения текстуры: не разведано, разведано, видно.
const DARK: u8 = 0;
const SEEN: u8 = 120;
const LIT: u8 = 255;

pub struct Fog {
    pub n: i32,
    cell: f32,
    /// Выключен (AOT_NOFOG=1): всё видно.
    pub off: bool,
    /// Обзор игрока 0 (тот же расчёт, что у ИИ).
    pub vision: Vision,
    t: f32,
    img: Option<Gd<Image>>,
    tex: Option<Gd<ImageTexture>>,
    mat: Option<Gd<ShaderMaterial>>,
    ground_y: f32,
}

impl Fog {
    /// off — туман выключен в настройках матча: всё видно.
    pub fn new(n: i32, cell: f32, off: bool) -> Self {
        Self { n, cell, off, vision: Vision::new(n, cell, 0, true, off), t: 0.0, img: None, tex: None, mat: None, ground_y: 0.0 }
    }

    /// Видно ли точку сейчас.
    pub fn sees(&self, p: Vector2) -> bool {
        self.vision.sees(p)
    }

    pub fn seen_cell(&self, c: (i32, i32)) -> bool {
        self.vision.seen_cell(c)
    }

    pub fn visible_cell(&self, c: (i32, i32)) -> bool {
        self.vision.visible_cell(c)
    }

    /// Показывать ли здание: своё и союзное — всегда, вражеское — если его уже видели.
    pub fn shows_building(&self, w: &World, id: usize) -> bool {
        self.off || w.buildings.get(id).and_then(|b| b.as_ref()).is_some_and(|b| w.allied(b.owner, 0)) || self.vision.spotted.contains_key(&id)
    }

    /// Здание снесено: его модель убрана, номер может достаться новому.
    pub fn forget(&mut self, id: usize) {
        self.vision.spotted.remove(&id);
    }

    /// Пересчёт обзора (раз в 0.2 с). Возвращает true, если пересчитали.
    pub fn update(&mut self, w: &World, dt: f32) -> bool {
        self.t -= dt;
        if self.t > 0.0 || self.off {
            return false;
        }
        self.t = 0.2;
        self.vision.update(w);
        self.upload();
        true
    }

    /// Текстура тумана: разведанное + яркость обзора, размытые по 5 клеток, чтобы край был мягким, а не лесенкой.
    fn bytes(&self) -> PackedByteArray {
        let n = self.n as usize;
        let seen = self.vision.seen_raw();
        let light = self.vision.light.as_deref();
        let mut a: Vec<u16> = (0..seen.len())
            .map(|k| {
                if seen[k] {
                    SEEN as u16 + (LIT - SEEN) as u16 * light.map_or(255, |l| l[k]) as u16 / 255
                } else {
                    DARK as u16
                }
            })
            .collect();
        let mut b = vec![0u16; a.len()];
        const W: [u16; 5] = [1, 4, 6, 4, 1];
        for pass in 0..2 {
            let (src, dst) = if pass == 0 { (&a, &mut b) } else { (&b, &mut a) };
            for j in 0..n {
                for i in 0..n {
                    let mut s = 0u32;
                    for (t, wt) in W.iter().enumerate() {
                        let o = t as isize - 2;
                        let (x, y) = if pass == 0 {
                            ((i as isize + o).clamp(0, n as isize - 1) as usize, j)
                        } else {
                            (i, (j as isize + o).clamp(0, n as isize - 1) as usize)
                        };
                        s += src[y * n + x] as u32 * *wt as u32;
                    }
                    dst[j * n + i] = (s / 16) as u16;
                }
            }
        }
        PackedByteArray::from(a.iter().map(|&v| v.min(255) as u8).collect::<Vec<u8>>())
    }

    fn upload(&mut self) {
        if self.img.is_none() {
            return;
        }
        let data = self.bytes();
        if let (Some(img), Some(tex)) = (self.img.as_mut(), self.tex.as_mut()) {
            img.set_data(self.n, self.n, false, Format::L8, &data);
            tex.update(&*img);
        }
    }

    /// Прямоугольник тумана на весь экран (ребёнок корня матча).
    pub fn attach(&mut self, root: &mut Gd<Node3D>) {
        if self.off {
            return;
        }
        let Some(img) = Image::create_from_data(self.n, self.n, false, Format::L8, &self.bytes()) else { return };
        let Some(tex) = ImageTexture::create_from_image(&img) else { return };
        let mut shader = Shader::new_gd();
        shader.set_code(SHADER);
        let mut mat = ShaderMaterial::new_gd();
        mat.set_shader(&shader);
        mat.set_shader_parameter("fog_tex", &tex.to_variant());
        mat.set_shader_parameter("map_size", &(self.n as f32 * self.cell).to_variant());
        mat.set_render_priority(127);
        let mut quad = MeshInstance3D::new_alloc();
        quad.set_mesh(&QuadMesh::new_gd());
        quad.set_material_override(&mat);
        quad.set_extra_cull_margin(16384.0);
        quad.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        quad.set_name("FogOfWar");
        root.add_child(&quad);
        self.img = Some(img);
        self.tex = Some(tex);
        self.mat = Some(mat);
    }

    /// Высота земли под центром экрана (шейдер доводит лучи до неё).
    pub fn set_ground(&mut self, y: f32) {
        if (y - self.ground_y).abs() > 0.25 {
            self.ground_y = y;
            if let Some(m) = self.mat.as_mut() {
                m.set_shader_parameter("ground_y", &y.to_variant());
            }
        }
    }

    /// Разведанное для сохранения: длины серий «не разведано / разведано» по очереди, начиная с неразведанного.
    pub fn pack(&self) -> Vec<u32> {
        let mut out = vec![];
        let mut cur = false;
        let mut run = 0u32;
        for &s in self.vision.seen_raw() {
            if s != cur {
                out.push(run);
                cur = s;
                run = 0;
            }
            run += 1;
        }
        out.push(run);
        out
    }

    pub fn unpack(&mut self, runs: &[u32]) {
        if self.off || runs.is_empty() {
            return;
        }
        let mut k = 0usize;
        let mut cur = false;
        for &r in runs {
            for _ in 0..r {
                self.vision.set_seen(k, cur);
                k += 1;
            }
            cur = !cur;
        }
        self.upload();
    }
}