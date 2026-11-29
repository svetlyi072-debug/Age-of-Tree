//! Сохранение матча: ресурсы игроков, юниты, здания, остатки ресурсов карты.

use godot::prelude::Vector2;
use serde::{Deserialize, Serialize};

use super::world::{NodeKind, World};
use crate::rules::{self, BKind, Cost};

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    /// 0 — старые сохранения (прочность зданий в прежних единицах), 1 — здания ×3/×5, 2 — ещё и здоровье юнитов (воины ×3, осада ×4).
    #[serde(default)]
    pub ver: u32,
    pub time: f32,
    pub players: Vec<PlayerSnap>,
    pub units: Vec<UnitSnap>,
    pub buildings: Vec<BuildingSnap>,
    pub nodes: Vec<(i32, bool)>,
    /// Разведанное игроком: серии клеток «нет / да» по очереди (см. Fog::pack).
    #[serde(default)]
    pub fog: Vec<u32>,
}

#[derive(Serialize, Deserialize)]
pub struct PlayerSnap {
    pub res: Cost,
    pub alive: bool,
    pub upkeep: f32,
    /// Фракция игрока (у ИИ она выбирается случайно при старте; в старых сохранениях её не было).
    #[serde(default)]
    pub faction: Option<crate::profile::Faction>,
}

#[derive(Serialize, Deserialize)]
pub struct UnitSnap {
    pub owner: usize,
    pub id: String,
    pub x: f32,
    pub z: f32,
    pub hp: f32,
}

#[derive(Serialize, Deserialize)]
pub struct BuildingSnap {
    pub owner: usize,
    pub kind: BKind,
    pub i: i32,
    pub j: i32,
    pub hp: f32,
    pub built: f32,
    #[serde(default)]
    pub rot: f32,
    #[serde(default = "one")]
    pub stretch: f32,
    #[serde(default)]
    pub post: bool,
}

fn one() -> f32 {
    1.0
}

pub fn snapshot(w: &World) -> Snapshot {
    Snapshot {
        ver: 2,
        time: w.time,
        players: w.players.iter().map(|p| PlayerSnap { res: p.res, alive: p.alive, upkeep: p.upkeep, faction: Some(p.faction) }).collect(),
        units: w
            .units
            .iter()
            .flatten()
            .filter(|u| u.alive())
            .map(|u| UnitSnap { owner: u.owner, id: u.def.id.to_string(), x: u.pos.x, z: u.pos.y, hp: u.hp })
            .collect(),
        buildings: w
            .buildings
            .iter()
            .flatten()
            .filter(|b| b.alive())
            .map(|b| BuildingSnap {
                owner: b.owner,
                kind: b.def.kind,
                i: b.cell.0,
                j: b.cell.1,
                hp: b.hp,
                built: b.built,
                rot: b.rot,
                stretch: b.stretch,
                post: b.post,
            })
            .collect(),
        nodes: w.nodes.iter().map(|n| (n.amount, matches!(n.kind, NodeKind::Mountain { deposit: true }))).collect(),
        fog: vec![],
    }
}

/// Восстанавливает состояние в мире, где уже созданы игроки, но нет юнитов и зданий.
pub fn restore(w: &mut World, s: &Snapshot) {
    w.time = s.time;
    // фракции — до зданий и юнитов: по ним ищутся их описания
    for (p, ps) in s.players.iter().enumerate() {
        if let (Some(pl), Some(f)) = (w.players.get_mut(p), ps.faction) {
            pl.faction = f;
        }
    }
    for (k, (amount, deposit)) in s.nodes.iter().enumerate() {
        if k >= w.nodes.len() {
            break;
        }
        if let NodeKind::Mountain { .. } = w.nodes[k].kind {
            w.nodes[k].kind = NodeKind::Mountain { deposit: *deposit };
        }
        let was = w.nodes[k].amount;
        w.nodes[k].amount = *amount;
        if *amount <= 0 && was > 0 {
            w.force_deplete(k);
        }
    }
    for b in &s.buildings {
        let f = w.players[b.owner].faction;
        let Some(def) = rules::building(f, b.kind) else { continue };
        if let Some(id) = w.place_building(b.owner, def, (b.i, b.j), b.built >= 1.0) {
            let bd = w.buildings[id].as_mut().unwrap();
            // старое сохранение: прочность была в прежних единицах — пересчитать в новые (доля та же)
            bd.hp = if s.ver < 1 { b.hp * rules::building_hp_mult(b.kind) as f32 } else { b.hp };
            bd.built = b.built;
            bd.rot = b.rot;
            bd.stretch = b.stretch;
            bd.post = b.post;
        }
    }
    for u in &s.units {
        let f = w.players[u.owner].faction;
        let Some(def) = rules::unit_by_id(f, &u.id) else { continue };
        let id = w.spawn_unit(u.owner, def, Vector2::new(u.x, u.z));
        w.players[u.owner].pop_used += def.pop;
        // до версии 2 здоровье юнитов было в прежних единицах — пересчитать (доля та же)
        let k = if s.ver < 2 { rules::unit_hp_mult(def.kind) as f32 } else { 1.0 };
        w.units[id].as_mut().unwrap().hp = u.hp * k;
    }
    for (p, ps) in s.players.iter().enumerate() {
        if p < w.players.len() {
            w.players[p].res = ps.res;
            w.players[p].alive = ps.alive;
            w.players[p].upkeep = ps.upkeep;
        }
    }
}
