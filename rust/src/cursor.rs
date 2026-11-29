//! Курсоры мыши игры (картинки: `tools/make_cursors.py` → `res://assets/ui/cursors/`).

use std::cell::Cell;

use godot::classes::{Input, Texture2D};
use godot::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cursor {
    Arrow,
    Attack,
    Wood,
    Mine,
    Food,
    Build,
    Forbidden,
}

impl Cursor {
    fn file(self) -> (&'static str, Vector2) {
        // «острие» курсора в пикселях картинки 48×48 (совпадает с hotspots.json)
        match self {
            Cursor::Arrow => ("arrow", Vector2::new(3.0, 2.0)),
            Cursor::Attack => ("attack", Vector2::new(3.0, 3.0)),
            Cursor::Wood => ("wood", Vector2::new(3.0, 17.0)),
            Cursor::Mine => ("mine", Vector2::new(2.0, 13.0)),
            Cursor::Food => ("food", Vector2::new(3.0, 20.0)),
            Cursor::Build => ("build", Vector2::new(8.0, 8.0)),
            Cursor::Forbidden => ("forbidden", Vector2::new(24.0, 24.0)),
        }
    }
}

thread_local! {
    static CURRENT: Cell<Option<Cursor>> = const { Cell::new(None) };
}

/// Ставит курсор (повторный вызов с тем же курсором ничего не делает).
pub fn set(c: Cursor) {
    if CURRENT.with(|cur| cur.get()) == Some(c) {
        return;
    }
    let (name, hotspot) = c.file();
    let path = format!("res://assets/ui/cursors/{name}.png");
    match godot::tools::try_load::<Texture2D>(&path) {
        Ok(tex) => {
            Input::singleton().set_custom_mouse_cursor_ex(&tex).hotspot(hotspot).done();
            CURRENT.with(|cur| cur.set(Some(c)));
        }
        Err(e) => godot_error!("курсор {path}: {e}"),
    }
}

/// Возвращает системный курсор (при выходе из игры).
pub fn reset() {
    Input::singleton().set_custom_mouse_cursor(None::<&Gd<godot::classes::Resource>>);
    CURRENT.with(|cur| cur.set(None));
}

/// Какой курсор стоит сейчас (для проверок).
pub fn current() -> Option<Cursor> {
    CURRENT.with(|cur| cur.get())
}
