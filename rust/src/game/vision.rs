//! Обзор игрока: какие клетки он видит сейчас, какие уже разведал, какие чужие здания заметил.
//! Один и тот же для тумана войны на экране (игрок 0) и для ИИ: ИИ знает о врагах только то, что видел.

use std::collections::HashMap;

use godot::prelude::Vector2;

use super::world::World;
use crate::rules::{BKind, Kind};

/// Радиус обзора юнита в клетках.
pub fn unit_sight(kind: Kind, range: f32) -> i32 {
    let r = match kind {
        Kind::Worker => 7.0,
        Kind::Infantry => 8.0,
        Kind::Ranged => (range + 3.0).max(9.0),
        Kind::Cavalry => 10.0,
        Kind::Siege => (range + 2.0).max(7.0),
        Kind::FishingBoat => 8.0,
        Kind::Warship => (range + 3.0).max(11.0),
        Kind::Transport => 8.0,
    };
    r as i32
}

/// Радиус обзора здания в клетках (от центра).
pub fn building_sight(kind: BKind, size: i32) -> i32 {
    match kind {
        BKind::TownCenter => 14,
        BKind::Tower => 10,
        BKind::Wall | BKind::Gate => 3,
        BKind::Farm => 3,
        _ => 5 + size / 2,
    }
}

/// Замеченное чужое здание: каким его видели в последний раз.
#[derive(Clone, Copy, Debug)]
pub struct Spotted {
    pub owner: usize,
    pub kind: BKind,
    pub pos: Vector2,
    pub cell: (i32, i32),
}

pub struct Vision {
    pub n: i32,
    cell: f32,
    pub player: usize,
    /// Всё видно (туман выключен).
    pub all: bool,
    vis: Vec<bool>,
    seen: Vec<bool>,
    /// Яркость обзора для картинки тумана: к краю круга плавно спадает (только у игрока на экране).
    pub light: Option<Vec<u8>>,
    /// Чужие здания, которые видели. Убираются, когда на их месте снова видно, что их нет.
    pub spotted: HashMap<usize, Spotted>,
}

impl Vision {
    pub fn new(n: i32, cell: f32, player: usize, with_light: bool, all: bool) -> Self {
        let len = (n * n) as usize;
        Self {
            n,
            cell,
            player,
            all,
            vis: vec![all; len],
            seen: vec![all; len],
            light: with_light.then(|| vec![0; len]),
            spotted: HashMap::new(),
        }
    }

    fn idx(&self, c: (i32, i32)) -> Option<usize> {
        (c.0 >= 0 && c.1 >= 0 && c.0 < self.n && c.1 < self.n).then(|| (c.1 * self.n + c.0) as usize)
    }

    pub fn cell_of(&self, p: Vector2) -> (i32, i32) {
        ((p.x / self.cell).floor() as i32, (p.y / self.cell).floor() as i32)
    }

    pub fn sees(&self, p: Vector2) -> bool {
        self.all || self.idx(self.cell_of(p)).is_some_and(|k| self.vis[k])
    }

    pub fn visible_cell(&self, c: (i32, i32)) -> bool {
        self.all || self.idx(c).is_some_and(|k| self.vis[k])
    }

    pub fn seen_cell(&self, c: (i32, i32)) -> bool {
        self.all || self.idx(c).is_some_and(|k| self.seen[k])
    }

    pub fn seen_at(&self, p: Vector2) -> bool {
        self.seen_cell(self.cell_of(p))
    }

    pub fn seen_raw(&self) -> &[bool] {
        &self.seen
    }

    pub fn set_seen(&mut self, k: usize, v: bool) {
        if k < self.seen.len() {
            self.seen[k] = v;
        }
    }

    /// Пересчёт: обзор своих юнитов и зданий, замеченные чужие здания.
    pub fn update(&mut self, w: &World) {
        if !self.all {
            self.stamp(w);
        }
        self.spot_buildings(w);
    }

    fn stamp(&mut self, w: &World) {
        let p = self.player;
        self.vis.iter_mut().for_each(|v| *v = false);
        if let Some(l) = self.light.as_mut() {
            l.iter_mut().for_each(|v| *v = 0);
        }
        let mut sources: Vec<((i32, i32), i32)> = vec![];
        // союзники видят общую карту: обзор всей команды
        for u in w.units.iter().flatten().filter(|u| u.alive() && w.allied(u.owner, p)) {
            sources.push((self.cell_of(u.pos), unit_sight(u.def.kind, u.def.range)));
        }
        for b in w.buildings.iter().flatten().filter(|b| b.alive() && w.allied(b.owner, p)) {
            sources.push((self.cell_of(b.center(self.cell)), building_sight(b.def.kind, b.def.size)));
        }
        for (c, r) in sources {
            let r2 = r * r + r;
            for dj in -r..=r {
                for di in -r..=r {
                    let d2 = di * di + dj * dj;
                    if d2 > r2 {
                        continue;
                    }
                    if let Some(k) = self.idx((c.0 + di, c.1 + dj)) {
                        self.vis[k] = true;
                        self.seen[k] = true;
                        if let Some(l) = self.light.as_mut() {
                            let v = ((r as f32 + 0.5 - (d2 as f32).sqrt()) / 2.5).clamp(0.0, 1.0);
                            l[k] = l[k].max((v * 255.0) as u8);
                        }
                    }
                }
            }
        }
    }

    fn spot_buildings(&mut self, w: &World) {
        let p = self.player;
        // чужие здания в обзоре — запомнить (или обновить)
        for (id, b) in w.buildings.iter().enumerate() {
            let Some(b) = b.as_ref().filter(|b| b.alive() && w.at_war(b.owner, p)) else { continue };
            let (i, j, s) = b.rect();
            if (0..s).any(|dj| (0..s).any(|di| self.visible_cell((i + di, j + dj)))) {
                self.spotted.insert(id, Spotted { owner: b.owner, kind: b.def.kind, pos: b.center(self.cell), cell: (i, j) });
            }
        }
        // запомненные здания, на месте которых теперь видно пусто (снесли или номер занят другим)
        let gone: Vec<usize> = self
            .spotted
            .iter()
            .filter(|(id, s)| {
                let here = w.building(**id).is_some_and(|b| b.alive() && b.owner == s.owner && b.def.kind == s.kind && b.cell == s.cell);
                !here && self.visible_cell(self.cell_of(s.pos))
            })
            .map(|(id, _)| *id)
            .collect();
        for id in gone {
            self.spotted.remove(&id);
        }
    }
}
