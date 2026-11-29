//! GDExtension «Age of Tree».
//!
//! Вся игровая логика живёт здесь, на Rust. GDScript в проекте не используется:
//! сцены в Godot лишь собирают узлы, а классы-узлы регистрируются из этого крейта.

use godot::prelude::*;

mod cursor;
mod game;
mod game_root;
mod map;
mod menu;
mod menu_scene;
mod mods;
mod assets;
mod music;
mod profile;
mod rts_camera;
mod rules;

struct AgeOfTree;

#[gdextension]
unsafe impl ExtensionLibrary for AgeOfTree {
    fn on_stage_deinit(stage: InitStage) {
        // модели и картинки из модов держатся в кэше — отпустить, пока движок ещё работает
        if stage == InitStage::Scene {
            assets::clear_cache();
        }
    }
}
