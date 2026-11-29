//! Прежний ИИ (до улучшений 2026-11-22): оставлен только как соперник для проверки нового (AOT_LEGACY).

use godot::prelude::Vector2;

use super::grid::Cell;
use super::world::{NodeKind, Order, Target, World};
use crate::profile::Difficulty;
use crate::rules::{self, BKind, Kind, Res};

pub struct AiOld {
    pub player: usize,
    think: f32,
    wave: u32,
}

struct Tune {
    period: f32,
    workers: usize,
    wave: usize,
    first_attack: f32,
}

fn tune(d: Difficulty) -> Tune {
    match d {
        Difficulty::Easy => Tune { period: 2.5, workers: 8, wave: 5, first_attack: 600.0 },
        Difficulty::Normal => Tune { period: 1.5, workers: 12, wave: 8, first_attack: 420.0 },
        Difficulty::Hard => Tune { period: 0.8, workers: 18, wave: 12, first_attack: 300.0 },
    }
}

impl AiOld {
    pub fn new(player: usize) -> Self {
        Self { player, think: 1.0 + player as f32 * 0.3, wave: 0 }
    }

    pub fn update(&mut self, w: &mut World, dt: f32) {
        let p = self.player;
        if !w.players[p].alive || w.over {
            return;
        }
        let t = tune(w.players[p].difficulty);
        self.think -= dt;
        if self.think > 0.0 {
            return;
        }
        self.think = t.period;
        let Some(tc) = w.buildings.iter().position(|b| b.as_ref().is_some_and(|b| b.alive() && b.owner == p && b.def.kind == BKind::TownCenter)) else {
            return;
        };
        let base = w.buildings[tc].as_ref().unwrap().center(w.cell());
        self.economy(w, tc, base, &t);
        self.construction(w, base);
        self.army(w, tc, &t);
    }

    fn mine(&self, w: &World) -> Vec<usize> {
        (0..w.units.len()).filter(|&k| w.unit(k).is_some_and(|u| u.owner == self.player)).collect()
    }

    fn economy(&mut self, w: &mut World, tc: usize, base: Vector2, t: &Tune) {
        let p = self.player;
        let f = w.players[p].faction;
        let units = self.mine(w);
        let workers: Vec<usize> = units.iter().copied().filter(|&k| w.unit(k).unwrap().is_worker()).collect();
        // сколько добытчиков на каком ресурсе
        let mut on = [0usize; 4];
        for &k in &workers {
            let u = w.unit(k).unwrap();
            let r = match u.order {
                Order::Gather(n) | Order::Return { node: Some(n), .. } => Some(w.nodes[n].res()),
                Order::Farm(_) | Order::Return { farm: Some(_), .. } => Some(Res::Food),
                _ => None,
            };
            if let Some(r) = r {
                on[r as usize] += 1;
            }
        }
        // железо (обсидиан) добывается только с гор с залежью и лишь в 25% рейсов: когда его мало,
        // на горы идёт больше добытчиков, и только на горы с залежью
        let metal_low = w.players[p].res.metal < 120;
        // доли добытчиков по запасам: чего скопилось много — туда меньше людей
        let res = w.players[p].res;
        let mut want = if metal_low { [0.34, 0.24, 0.42, 0.0] } else { [0.40, 0.33, 0.27, 0.0] };
        if res.wood > 350 {
            want[1] = 0.14;
        }
        if res.stone > 300 && !metal_low {
            want[2] = 0.14;
        }
        if res.food < 150 {
            want[0] += 0.12;
        }
        let sum: f32 = want.iter().sum();
        for x in want.iter_mut() {
            *x /= sum;
        }
        if metal_low && w.nodes.iter().any(|n| n.alive() && matches!(n.kind, NodeKind::Mountain { deposit: true })) {
            for &k in &workers {
                let u = w.unit(k).unwrap();
                if let Order::Gather(n) = u.order {
                    if matches!(w.nodes[n].kind, NodeKind::Mountain { deposit: false }) && u.carry.is_none() {
                        if let Some(m) = w.nearest_mountain(u.pos, 150.0 * w.cell(), true) {
                            w.command(k, Order::Gather(m));
                        }
                    }
                }
            }
        }
        for &k in &workers {
            if w.unit(k).unwrap().order != Order::Idle {
                continue;
            }
            let total = on.iter().sum::<usize>() + 1;
            let r = (0..3)
                .max_by(|&a, &b| {
                    let da = want[a] - on[a] as f32 / total as f32;
                    let db = want[b] - on[b] as f32 / total as f32;
                    da.partial_cmp(&db).unwrap()
                })
                .unwrap();
            let kinds: &[NodeKind] = match r {
                0 => &[NodeKind::Bush, NodeKind::Animal],
                1 => &[NodeKind::Tree],
                _ => &[],
            };
            let node = if r == 2 {
                // за железом можно сходить и далеко: без него нет армии
                let deposit = if metal_low { w.nearest_mountain(base, 150.0 * w.cell(), true) } else { None };
                deposit.or_else(|| w.nearest_mountain(base, 90.0 * w.cell(), false))
            } else {
                kinds.iter().filter_map(|&kind| w.nearest_node(kind, base, 90.0 * w.cell(), false)).min_by(|&a, &b| {
                    w.nodes[a].pos.distance_to(base).partial_cmp(&w.nodes[b].pos.distance_to(base)).unwrap()
                })
            };
            match node {
                Some(n) => {
                    w.command(k, Order::Gather(n));
                    on[r] += 1;
                }
                None if r == 0 => {
                    // еды поблизости нет — ферма
                    if let Some(farm) = self.place(w, BKind::Farm, base) {
                        w.command(k, Order::Build(farm));
                    }
                }
                None => {}
            }
        }
        // перекос: один добытчик за раздумье переходит с избыточного ресурса на самый нужный
        let total = on.iter().sum::<usize>().max(1) as f32;
        let gap = |r: usize| want[r] - on[r] as f32 / total;
        let (over, under) = ((0..3).min_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap(), (0..3).max_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap());
        if gap(over) < -0.10 && gap(under) > 0.04 {
            let mover = workers.iter().copied().find(|&k| {
                let u = w.unit(k).unwrap();
                matches!(u.order, Order::Gather(n) if w.nodes[n].res() as usize == over || (over == 2 && matches!(w.nodes[n].kind, NodeKind::Mountain { .. })))
            });
            if let Some(k) = mover {
                // донесёт груз (если есть) и освободится: на следующем раздумье получит ресурс по нехватке
                let carrying = w.unit(k).unwrap().carry.is_some();
                w.command(k, if carrying { Order::Return { node: None, farm: None } } else { Order::Idle });
            }
        }
        let queue = w.buildings[tc].as_ref().unwrap().queue.len();
        if workers.len() < t.workers && queue == 0 {
            let _ = w.order_train(tc, rules::worker(f));
        }
    }

    /// Место под здание рядом с базой: свободный квадрат с отступом в клетку, чтобы не запирать проходы.
    fn find_spot(&self, w: &World, kind: BKind, base: Vector2) -> Option<Cell> {
        let f = w.players[self.player].faction;
        let def = rules::building(f, kind)?;
        let c = w.grid.cell_of(base);
        for r in 5..40 {
            for k in 0..(r * 8) {
                let a = k as f32 / (r * 8) as f32 * std::f32::consts::TAU + self.player as f32;
                let at = (c.0 + (a.cos() * r as f32) as i32, c.1 + (a.sin() * r as f32) as i32);
                let ok = (at.1 - 1..at.1 + def.size + 1)
                    .all(|j| (at.0 - 1..at.0 + def.size + 1).all(|i| w.grid.passable((i, j), false)));
                if ok && w.can_place(def, at) {
                    return Some(at);
                }
            }
        }
        None
    }

    fn place(&self, w: &mut World, kind: BKind, base: Vector2) -> Option<usize> {
        let at = self.find_spot(w, kind, base)?;
        w.order_building(self.player, kind, at).ok()
    }

    /// Отправить на стройку двух ближайших добытчиков.
    fn send_builders(&self, w: &mut World, b: usize) {
        let center = w.buildings[b].as_ref().unwrap().center(w.cell());
        let mut ws: Vec<(f32, usize)> = self
            .mine(w)
            .into_iter()
            .filter_map(|k| w.unit(k).filter(|u| u.is_worker()).map(|u| (u.pos.distance_to(center), k)))
            .collect();
        ws.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (_, k) in ws.into_iter().take(2) {
            w.command(k, Order::Build(b));
        }
    }

    fn unfinished(&self, w: &World) -> Vec<usize> {
        (0..w.buildings.len())
            .filter(|&k| w.building(k).is_some_and(|b| b.owner == self.player && !b.done()))
            .collect()
    }

    fn construction(&mut self, w: &mut World, base: Vector2) {
        let p = self.player;
        let pending = self.unfinished(w);
        // недостроенное здание без строителей — послать
        for &b in &pending {
            let has = (0..w.units.len()).any(|k| w.unit(k).is_some_and(|u| u.owner == p && u.order == Order::Build(b)));
            if !has {
                self.send_builders(w, b);
            }
        }
        if !pending.is_empty() {
            return;
        }
        let pl = &w.players[p];
        let houses = w.count_buildings(p, BKind::House);
        if pl.pop_free() < 4 && houses < rules::MAX_HOUSES {
            if let Some(b) = self.place(w, BKind::House, base) {
                self.send_builders(w, b);
            }
            return;
        }
        if w.count_buildings(p, BKind::Barracks) == 0 {
            if let Some(b) = self.place(w, BKind::Barracks, base) {
                self.send_builders(w, b);
            }
            return;
        }
        if w.players[p].difficulty != Difficulty::Easy && w.count_buildings(p, BKind::Tower) < 2 && w.players[p].res.wood > 200 {
            if let Some(b) = self.place(w, BKind::Tower, base) {
                self.send_builders(w, b);
            }
        }
    }

    fn army(&mut self, w: &mut World, tc: usize, t: &Tune) {
        let p = self.player;
        let f = w.players[p].faction;
        // обучение: пехота в центре города и в казармах, запас еды на содержание
        let reserve = rules::Cost::new(150, 50, 0, 0);
        for b in 0..w.buildings.len() {
            let Some(bd) = w.building(b) else { continue };
            if bd.owner != p || !bd.done() || !bd.queue.is_empty() {
                continue;
            }
            let kind = bd.def.kind;
            if kind != BKind::Barracks && !(kind == BKind::TownCenter && b == tc && self.wave > 0) {
                continue;
            }
            let options: Vec<_> = rules::units(f)
                .iter()
                .filter(|u| u.trained_in == kind && !matches!(u.kind, Kind::Worker | Kind::FishingBoat))
                .collect();
            if options.is_empty() {
                continue;
            }
            let pick = options[(w.time as usize / 7 + b) % options.len()];
            let mut need = pick.cost;
            need.add(&reserve);
            if w.players[p].can_pay(&need) {
                let _ = w.order_train(b, pick);
            }
        }
        // атака: набралась волна или пришло время
        let army: Vec<usize> = self.mine(w).into_iter().filter(|&k| w.unit(k).is_some_and(|u| u.military() && u.order == Order::Idle)).collect();
        let size = t.wave + self.wave as usize * 2;
        if army.len() >= size || (w.time > t.first_attack + self.wave as f32 * 240.0 && army.len() >= 3) {
            let me = w.players[p].start;
            let target = (0..w.buildings.len())
                .filter(|&k| w.building(k).is_some_and(|b| b.owner != p && b.def.kind == BKind::TownCenter))
                .min_by(|&a, &b| {
                    let da = w.buildings[a].as_ref().unwrap().center(w.cell()).distance_to(me);
                    let db = w.buildings[b].as_ref().unwrap().center(w.cell()).distance_to(me);
                    da.partial_cmp(&db).unwrap()
                });
            if let Some(target) = target {
                for k in army {
                    w.command(k, Order::Attack(Target::Building(target)));
                }
                self.wave += 1;
            }
        }
    }
}
