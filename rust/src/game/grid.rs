//! Сетка клеток карты: суша/вода, занятость (ресурсы, здания) и поиск пути A*.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use godot::prelude::Vector2;

use crate::map::Heightmap;

pub type Cell = (i32, i32);

pub struct Grid {
    pub n: i32,
    pub cell: f32,
    land: Vec<bool>,
    water: Vec<bool>,
    /// Жидкость в клетке — лава (корабль в ней горит, порт не строится).
    lava: Vec<bool>,
    /// Каменный барьер вдоль лавы: бывшая суша у самой лавы (раскалённый берег), куда нельзя ни пройти, ни строить.
    rim: Vec<bool>,
    /// 0 — свободно, иначе номер занявшего объекта + 1 (здание или ресурс).
    block: Vec<u32>,
    /// Ворота: владелец (−1 — не ворота). Клетка ворот проходима для владельца и его союзников.
    gate: Vec<i8>,
    /// Команда каждого игрока (по номеру игрока): ворота пропускают всю команду владельца.
    team_of: Vec<u8>,
}

#[derive(Copy, Clone, PartialEq)]
struct Open {
    f: f32,
    idx: usize,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.f.partial_cmp(&self.f).unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Grid {
    /// Клетка — суша, если все 4 угла выше уровня воды (пляж тоже суша); вода для кораблей — все углы глубже 0.3 м.
    /// Между ними узкая кромка мелководья: ни пешком, ни на корабле — там стоят порты.
    /// `lava_at(x, z)` — лава ли жидкость в этой точке (метры): там, где жидкость — лава, суша вплотную к ней
    /// и низкий раскалённый берег (ниже `RIM_LOW` м в двух клетках от лавы) — каменный барьер: непроходим.
    pub fn new(n: i32, cell: f32, hm: &Heightmap, lava_at: impl Fn(f32, f32) -> bool) -> Self {
        const RIM_LOW: f32 = 0.6;
        let nn = (n * n) as usize;
        let mut land = vec![false; nn];
        let mut water = vec![false; nn];
        let mut low = vec![f32::INFINITY; nn];
        let mut lava = vec![false; nn];
        for j in 0..n {
            for i in 0..n {
                let c = [hm.corner(i, j), hm.corner(i + 1, j), hm.corner(i, j + 1), hm.corner(i + 1, j + 1)];
                let k = (j * n + i) as usize;
                land[k] = c.iter().all(|&h| h > 0.0);
                water[k] = c.iter().all(|&h| h < -0.3);
                low[k] = c.iter().copied().fold(f32::INFINITY, f32::min);
                lava[k] = !land[k] && lava_at((i as f32 + 0.5) * cell, (j as f32 + 0.5) * cell);
            }
        }
        let lava_near = |i: i32, j: i32, r: i32| {
            (-r..=r).any(|dj| (-r..=r).any(|di| {
                let (a, b) = (i + di, j + dj);
                (0..n).contains(&a) && (0..n).contains(&b) && lava[(b * n + a) as usize]
            }))
        };
        let mut rim = vec![false; nn];
        for j in 0..n {
            for i in 0..n {
                let k = (j * n + i) as usize;
                if land[k] && (lava_near(i, j, 1) || (low[k] < RIM_LOW && lava_near(i, j, 2))) {
                    rim[k] = true;
                }
            }
        }
        for k in 0..nn {
            if rim[k] {
                land[k] = false;
            }
        }
        Self { n, cell, land, water, lava, rim, block: vec![0; nn], gate: vec![-1; nn], team_of: vec![] }
    }

    fn idx(&self, c: Cell) -> Option<usize> {
        (c.0 >= 0 && c.1 >= 0 && c.0 < self.n && c.1 < self.n).then(|| (c.1 * self.n + c.0) as usize)
    }

    pub fn is_land(&self, c: Cell) -> bool {
        self.idx(c).is_some_and(|k| self.land[k])
    }

    /// Вода для кораблей и портов (не лава).
    pub fn is_water(&self, c: Cell) -> bool {
        self.idx(c).is_some_and(|k| self.water[k] && !self.lava[k])
    }

    /// Лава: корабли туда заплыть могут (по приказу), но сразу горят; путь в обход лавы дешевле.
    pub fn is_lava(&self, c: Cell) -> bool {
        self.idx(c).is_some_and(|k| self.lava[k])
    }

    /// Клетка каменного барьера вдоль лавы.
    pub fn is_rim(&self, c: Cell) -> bool {
        self.idx(c).is_some_and(|k| self.rim[k])
    }

    pub fn blocker(&self, c: Cell) -> Option<u32> {
        self.idx(c).and_then(|k| (self.block[k] != 0).then(|| self.block[k] - 1))
    }

    pub fn set_block(&mut self, c: Cell, who: Option<u32>) {
        if let Some(k) = self.idx(c) {
            self.block[k] = who.map_or(0, |w| w + 1);
        }
    }

    pub fn passable(&self, c: Cell, ship: bool) -> bool {
        self.passable_for(c, ship, -1)
    }

    /// Проходимость для юнитов игрока `who` (−1 — ничей): свои и союзные ворота пропускают.
    pub fn passable_for(&self, c: Cell, ship: bool, who: i32) -> bool {
        match self.idx(c) {
            Some(k) => {
                (self.block[k] == 0 || (who >= 0 && self.gate[k] >= 0 && self.same_team(self.gate[k] as usize, who as usize)))
                    && if ship { self.water[k] } else { self.land[k] }
            }
            None => false,
        }
    }

    fn same_team(&self, a: usize, b: usize) -> bool {
        a == b || matches!((self.team_of.get(a), self.team_of.get(b)), (Some(x), Some(y)) if x == y)
    }

    /// Команды игроков (задаются в начале матча).
    pub fn set_teams(&mut self, teams: Vec<u8>) {
        self.team_of = teams;
    }

    pub fn set_gate(&mut self, c: Cell, owner: Option<usize>) {
        if let Some(k) = self.idx(c) {
            self.gate[k] = owner.map_or(-1, |o| o as i8);
        }
    }

    pub fn cell_of(&self, p: Vector2) -> Cell {
        ((p.x / self.cell).floor() as i32, (p.y / self.cell).floor() as i32)
    }

    pub fn center(&self, c: Cell) -> Vector2 {
        Vector2::new((c.0 as f32 + 0.5) * self.cell, (c.1 as f32 + 0.5) * self.cell)
    }

    /// Ближайшая проходимая клетка к `c` (поиск по расширяющимся квадратам).
    pub fn nearest_free(&self, c: Cell, ship: bool, max_r: i32) -> Option<Cell> {
        if self.passable(c, ship) {
            return Some(c);
        }
        for r in 1..=max_r {
            let mut best: Option<(i32, Cell)> = None;
            for dj in -r..=r {
                for di in -r..=r {
                    if di.abs() != r && dj.abs() != r {
                        continue;
                    }
                    let q = (c.0 + di, c.1 + dj);
                    if self.passable(q, ship) {
                        let d = di * di + dj * dj;
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, q));
                        }
                    }
                }
            }
            if let Some((_, q)) = best {
                return Some(q);
            }
        }
        None
    }

    /// Путь A* (8 направлений, без срезания углов) от `from` до любой клетки прямоугольника `goal`
    /// (i0, j0, size), расширенного на `reach` клеток. Возвращает центры клеток пути (без стартовой).
    pub fn path(&self, from: Cell, goal: (i32, i32, i32), reach: i32, ship: bool, who: i32, limit: usize) -> Option<Vec<Vector2>> {
        let (gi, gj, gs) = goal;
        let in_goal = |c: Cell| c.0 >= gi - reach && c.0 < gi + gs + reach && c.1 >= gj - reach && c.1 < gj + gs + reach;
        let h = |c: Cell| {
            let dx = (c.0 - (gi + gs / 2)).abs() as f32;
            let dy = (c.1 - (gj + gs / 2)).abs() as f32;
            dx.max(dy) + 0.414 * dx.min(dy)
        };
        let start = self.nearest_free(from, ship, 3)?;
        if in_goal(start) {
            return Some(vec![]);
        }
        let n = self.n as usize;
        let mut g = vec![f32::INFINITY; n * n];
        let mut came = vec![u32::MAX; n * n];
        let mut heap = BinaryHeap::new();
        let si = self.idx(start)?;
        g[si] = 0.0;
        heap.push(Open { f: h(start), idx: si });
        let mut best = (h(start), si);
        let mut expanded = 0usize;
        let mut found = None;
        while let Some(Open { idx, .. }) = heap.pop() {
            let c = ((idx % n) as i32, (idx / n) as i32);
            if in_goal(c) {
                found = Some(idx);
                break;
            }
            expanded += 1;
            if expanded > limit {
                break;
            }
            for (di, dj, cost) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 1.414), (1, -1, 1.414),
                                   (-1, 1, 1.414), (-1, -1, 1.414)] {
                let q = (c.0 + di, c.1 + dj);
                if !self.passable_for(q, ship, who) {
                    continue;
                }
                if di != 0 && dj != 0 && !(self.passable_for((c.0 + di, c.1), ship, who) && self.passable_for((c.0, c.1 + dj), ship, who)) {
                    continue;
                }
                let qi = (q.1 as usize) * n + q.0 as usize;
                // корабль идёт через лаву, только если иначе никак (или его туда послали)
                let ng = g[idx] + if ship && self.lava[qi] { cost * 40.0 } else { cost };
                if ng < g[qi] {
                    g[qi] = ng;
                    came[qi] = idx as u32;
                    let hq = h(q);
                    if hq < best.0 {
                        best = (hq, qi);
                    }
                    heap.push(Open { f: ng + hq, idx: qi });
                }
            }
        }
        // цель недостижима — идём как можно ближе
        let end = found.unwrap_or(best.1);
        let mut cells = vec![];
        let mut k = end;
        while k != si {
            cells.push(((k % n) as i32, (k / n) as i32));
            k = came[k] as usize;
            if k == u32::MAX as usize {
                break;
            }
        }
        cells.reverse();
        Some(self.smooth(start, cells, ship, who))
    }

    /// Свободен ли отрезок a→b (в метрах) для юнитов игрока `who`: клетки вдоль него проходимы
    /// (своя стартовая клетка и клетка цели `allow` не мешают).
    pub fn segment_clear(&self, a: Vector2, b: Vector2, ship: bool, who: i32, allow: Option<u32>) -> bool {
        self.fat_clear(a, b, ship, who, allow)
    }

    /// Помещается ли юнит радиуса r в точке p: центр и четыре края проходимы (своя клетка ресурса `allow` — тоже).
    pub fn clear_disc(&self, p: Vector2, r: f32, ship: bool, who: i32, allow: Option<u32>) -> bool {
        let ok = |q: Vector2| {
            let c = self.cell_of(q);
            self.passable_for(c, ship, who) || (allow.is_some() && self.blocker(c) == allow)
        };
        ok(p) && ok(p + Vector2::new(r, 0.0)) && ok(p - Vector2::new(r, 0.0)) && ok(p + Vector2::new(0.0, r)) && ok(p - Vector2::new(0.0, r))
    }

    pub fn is_gate(&self, c: Cell) -> bool {
        self.idx(c).is_some_and(|k| self.gate[k] >= 0)
    }

    /// Свободна ли «толстая» прямая a→b шириной с юнита: проверяется ось и две кромки (±half).
    /// Кромки не проверяются в начале отрезка (юнит может стоять вплотную к стене), зато проверяются
    /// у конца — поэтому к воротам подходят прямо, а не наискосок через угол стены.
    pub fn fat_clear(&self, a: Vector2, b: Vector2, ship: bool, who: i32, allow: Option<u32>) -> bool {
        let d = b - a;
        let len = d.length();
        if len < 0.01 {
            return true;
        }
        let half = if ship { 1.2 } else { 0.45 };
        let perp = Vector2::new(-d.y, d.x) / len * half;
        let start = self.cell_of(a);
        let steps = (len / 0.3).ceil() as i32;
        let ok = |c: Cell| c == start || self.passable_for(c, ship, who) || (allow.is_some() && self.blocker(c) == allow);
        for s in 1..=steps {
            let t = s as f32 / steps as f32;
            let p = a + d * t;
            if !ok(self.cell_of(p)) {
                return false;
            }
            if t * len > 0.6 && (!ok(self.cell_of(p + perp)) || !ok(self.cell_of(p - perp))) {
                return false;
            }
        }
        true
    }

    /// Убирает лишние точки пути, если между ними свободна «толстая» прямая. Клетка ворот всегда
    /// остаётся точкой пути: через ворота проходят по середине проёма.
    fn smooth(&self, start: Cell, cells: Vec<Cell>, ship: bool, who: i32) -> Vec<Vector2> {
        let mut out = vec![];
        let mut anchor = self.center(start);
        let mut k = 0;
        while k < cells.len() {
            let mut far = k;
            for m in k..cells.len().min(k + 24) {
                if self.fat_clear(anchor, self.center(cells[m]), ship, who, None) {
                    far = m;
                }
                if self.is_gate(cells[m]) {
                    break;
                }
            }
            out.push(self.center(cells[far]));
            anchor = self.center(cells[far]);
            k = far + 1;
        }
        out
    }
}