//! Ресурсы игры с учётом модов: модели (glb), картинки (png / jpg / webp), музыка (mp3 / ogg) и файлы данных
//! (json карт, карты высот). Сначала ищем файл во включённых модах, потом — в самой игре.
//!
//! Мод заменяет файл игры, если кладёт его в архив по тому же пути от `assets/`
//! (`assets/models/scandinavians/berserker/berserker.glb` заменит `res://assets/models/...`), или через раздел
//! `"replace"` в mod.json. Свои новые файлы мод адресует как `mod://<id мода>/<путь в архиве>`.
//! Файлы читаются прямо из zip (на диск ничего не распаковывается). Из модов грузятся только данные:
//! сцены Godot (.tscn / .scn / .res) не принимаются — в них может быть код.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

use godot::classes::animation::LoopMode;
use godot::classes::{
    AnimationPlayer, AudioStream, AudioStreamMp3, AudioStreamOggVorbis, FileAccess, GltfDocument, GltfState, Image, ImageTexture,
    PackedScene, Texture2D, ZipReader,
};
use godot::prelude::*;

/// Где лежит файл из мода: архив и путь внутри него.
#[derive(Clone, Debug)]
pub struct Src {
    pub zip: String,
    pub inner: String,
}

static OVERRIDES: LazyLock<RwLock<HashMap<String, Src>>> = LazyLock::new(|| RwLock::new(HashMap::new()));

thread_local! {
    static SCENES: RefCell<HashMap<String, Gd<PackedScene>>> = RefCell::new(HashMap::new());
    static TEXTURES: RefCell<HashMap<String, Gd<Texture2D>>> = RefCell::new(HashMap::new());
}

/// Отпустить загруженные модели и картинки модов (при выходе из игры).
pub fn clear_cache() {
    SCENES.with(|c| c.borrow_mut().clear());
    TEXTURES.with(|c| c.borrow_mut().clear());
}

/// Новый набор файлов из модов (путь в игре → файл в архиве). Кэш загруженного сбрасывается.
pub fn set_overrides(map: HashMap<String, Src>) {
    if let Ok(mut g) = OVERRIDES.write() {
        *g = map;
    }
    SCENES.with(|c| c.borrow_mut().clear());
    TEXTURES.with(|c| c.borrow_mut().clear());
}

fn src(path: &str) -> Option<Src> {
    OVERRIDES.read().ok()?.get(path).cloned()
}

/// Сколько файлов сейчас заменено модами.
pub fn override_count() -> usize {
    OVERRIDES.read().map_or(0, |g| g.len())
}

/// Файл есть в модах или в игре.
pub fn exists(path: &str) -> bool {
    src(path).is_some() || FileAccess::file_exists(path) || godot::classes::ResourceLoader::singleton().exists(path)
}

fn read_zip(s: &Src) -> Option<Vec<u8>> {
    let mut zip = ZipReader::new_gd();
    if zip.open(&s.zip) != godot::global::Error::OK {
        return None;
    }
    let ok = zip.file_exists(&s.inner);
    let bytes = if ok { Some(zip.read_file(&s.inner).to_vec()) } else { None };
    zip.close();
    bytes
}

/// Байты файла (из мода или из игры).
pub fn bytes(path: &str) -> Option<Vec<u8>> {
    if let Some(s) = src(path) {
        return read_zip(&s);
    }
    if !FileAccess::file_exists(path) {
        return None;
    }
    Some(FileAccess::get_file_as_bytes(path).to_vec())
}

/// Текстовый файл (из мода или из игры), без BOM.
pub fn text(path: &str) -> Option<String> {
    let b = bytes(path)?;
    Some(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string())
}

fn ext(path: &str) -> String {
    path.rsplit('.').next().unwrap_or("").to_lowercase()
}

/// Сцена модели: glb из мода (собирается в сцену прямо в игре) или ресурс игры.
pub fn scene(path: &str) -> Result<Gd<PackedScene>, String> {
    let Some(s) = src(path) else {
        return godot::tools::try_load::<PackedScene>(path).map_err(|e| e.to_string());
    };
    if let Some(sc) = SCENES.with(|c| c.borrow().get(path).cloned()) {
        return Ok(sc);
    }
    if ext(&s.inner) != "glb" {
        return Err(format!("{path}: из мода можно взять только модель .glb"));
    }
    let bytes = read_zip(&s).ok_or_else(|| format!("{path}: нет файла {} в моде", s.inner))?;
    let mut doc = GltfDocument::new_gd();
    let state = GltfState::new_gd();
    if doc.append_from_buffer(&PackedByteArray::from(bytes.as_slice()), "", &state) != godot::global::Error::OK {
        return Err(format!("{path}: модель из мода не читается ({})", s.inner));
    }
    let root = doc.generate_scene(&state).ok_or_else(|| format!("{path}: модель из мода пустая"))?;
    // как при импорте в редакторе: покой, ходьба, работа — по кругу; удар, смерть, разрушение — один раз
    for n in root.find_children_ex("*").type_("AnimationPlayer").recursive(true).owned(false).done().iter_shared() {
        let Ok(ap) = n.try_cast::<AnimationPlayer>() else { continue };
        for name in ap.get_animation_list().as_slice() {
            let name = name.to_string();
            let once = matches!(name.as_str(), "attack" | "death" | "destroyed" | "die");
            if let Some(mut a) = ap.get_animation(&name) {
                a.set_loop_mode(if once { LoopMode::NONE } else { LoopMode::LINEAR });
            }
        }
    }
    let mut packed = PackedScene::new_gd();
    let err = packed.pack(&root);
    root.free();
    if err != godot::global::Error::OK {
        return Err(format!("{path}: модель из мода не собирается в сцену"));
    }
    SCENES.with(|c| c.borrow_mut().insert(path.to_string(), packed.clone()));
    Ok(packed)
}

/// Картинка: png / jpg / webp из мода или текстура игры.
pub fn texture(path: &str) -> Option<Gd<Texture2D>> {
    let Some(s) = src(path) else {
        return godot::tools::try_load::<Texture2D>(path).ok();
    };
    if let Some(t) = TEXTURES.with(|c| c.borrow().get(path).cloned()) {
        return Some(t);
    }
    let bytes = PackedByteArray::from(read_zip(&s)?.as_slice());
    let mut img = Image::new_gd();
    let err = match ext(&s.inner).as_str() {
        "png" => img.load_png_from_buffer(&bytes),
        "jpg" | "jpeg" => img.load_jpg_from_buffer(&bytes),
        "webp" => img.load_webp_from_buffer(&bytes),
        _ => godot::global::Error::ERR_FILE_UNRECOGNIZED,
    };
    if err != godot::global::Error::OK {
        godot_warn!("картинка из мода не читается: {} ({})", path, s.inner);
        return None;
    }
    img.generate_mipmaps();
    let tex = ImageTexture::create_from_image(&img)?.upcast::<Texture2D>();
    TEXTURES.with(|c| c.borrow_mut().insert(path.to_string(), tex.clone()));
    Some(tex)
}

/// Картинка как Image (для миникарты и т.п.).
pub fn image(path: &str) -> Option<Gd<Image>> {
    texture(path)?.get_image()
}

/// Музыка: mp3 / ogg из мода или трек игры.
pub fn audio(path: &str) -> Option<Gd<AudioStream>> {
    let Some(s) = src(path) else {
        return godot::tools::try_load::<AudioStream>(path).ok();
    };
    let bytes = PackedByteArray::from(read_zip(&s)?.as_slice());
    match ext(&s.inner).as_str() {
        "mp3" => {
            let mut mp3 = AudioStreamMp3::new_gd();
            mp3.set_data(&bytes);
            Some(mp3.upcast())
        }
        "ogg" => AudioStreamOggVorbis::load_from_buffer(&bytes).map(|o| o.upcast()),
        _ => None,
    }
}
