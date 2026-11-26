//! Quests: a quest is a 3×3 square of maps — a centre map and the 8 around it. After all waves of
//! a map are defended, the player points in a direction (north, north-east, ...) and the next map is
//! built there, inside the quest's square. When all 9 are defended the quest is complete and the
//! player points to a neighbouring square for the next quest. Defended maps join into one bigger
//! area, shown on the overview map.

use crate::map::{self, seg_dist, Field, MAP_H, MAP_W};
use crate::ui::*;
use crate::{Action, App, Screen, PANEL_X, TOP, WIN_H, WIN_W};
use macroquad::prelude::*;

/// Compass directions as tile steps (east, north).
pub const DIRS: [(&str, i32, i32); 8] = [
    ("North", 0, 1),
    ("North-East", 1, 1),
    ("East", 1, 0),
    ("South-East", 1, -1),
    ("South", 0, -1),
    ("South-West", -1, -1),
    ("West", -1, 0),
    ("North-West", -1, 1),
];

/// Bonus points for finishing a quest (× quest number).
pub const QUEST_BONUS: i64 = 1000;

/// Maps in a quest: the centre and the 8 around it.
pub const QUEST_MAPS: u32 = 9;

pub fn quest_len(_q: u32) -> u32 {
    QUEST_MAPS
}

/// The 3×3 quest square a tile belongs to. Square (0, 0) is centred on home.
pub fn block_of(t: (i32, i32)) -> (i32, i32) {
    ((t.0 + 1).div_euclid(3), (t.1 + 1).div_euclid(3))
}

pub fn block_tiles(b: (i32, i32)) -> Vec<(i32, i32)> {
    let mut v = Vec::new();
    for dy in -1..=1 {
        for dx in -1..=1 {
            v.push((3 * b.0 + dx, 3 * b.1 + dy));
        }
    }
    v
}

pub struct Covered {
    pub tile: (i32, i32),
    /// The streets (None if they could not be loaded again after a restart).
    pub field: Option<Field>,
    pub level: u32,
}

fn compass(dx: f64, dy: f64) -> &'static str {
    let a = dx.atan2(dy).to_degrees().rem_euclid(360.0);
    let i = ((a + 22.5) / 45.0) as usize % 8;
    DIRS[i].0
}

/// "Home", "600 m East of home", "1.3 km North-West of home".
pub fn tile_name(t: (i32, i32)) -> String {
    if t == (0, 0) {
        return "Home".to_string();
    }
    let e = t.0 as f64 * map::TILE_W_M;
    let n = t.1 as f64 * map::TILE_H_M;
    let d = (e * e + n * n).sqrt();
    let dist = if d < 1000.0 { format!("{:.0} m", (d / 10.0).round() * 10.0) } else { format!("{:.1} km", d / 1000.0) };
    format!("{} {} of home", dist, compass(e, n))
}

/// Cut a segment to a rectangle (Liang–Barsky).
fn clip(a: Vec2, b: Vec2, r: Rect) -> Option<(Vec2, Vec2)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, q) in [(-d.x, a.x - r.x), (d.x, r.x + r.w - a.x), (-d.y, a.y - r.y), (d.y, r.y + r.h - a.y)] {
        if p.abs() < 1e-6 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if t0 > t1 {
        None
    } else {
        Some((a + d * t0, a + d * t1))
    }
}

fn dashed_rect(r: Rect, c: Color, th: f32) {
    let seg = 10.0;
    let mut edges = vec![];
    edges.push((vec2(r.x, r.y), vec2(r.x + r.w, r.y)));
    edges.push((vec2(r.x + r.w, r.y), vec2(r.x + r.w, r.y + r.h)));
    edges.push((vec2(r.x + r.w, r.y + r.h), vec2(r.x, r.y + r.h)));
    edges.push((vec2(r.x, r.y + r.h), vec2(r.x, r.y)));
    for (a, b) in edges {
        let len = a.distance(b);
        let dir = (b - a) / len.max(1e-3);
        let mut t = 0.0;
        while t < len {
            let e = (t + seg).min(len);
            let p0 = a + dir * t;
            let p1 = a + dir * e;
            draw_line(p0.x, p0.y, p1.x, p1.y, th, c);
            t += seg * 1.8;
        }
    }
}

/// Draw one map tile, scaled down, into `r`.
fn draw_mini_field(f: &Field, r: Rect, s: f32, highlight: Color) {
    draw_rectangle(r.x, r.y, r.w, r.h, crate::scene::GRASS);
    let o = vec2(r.x, r.y);
    let at = |p: Vec2| o + p * s;
    for (p, rad, kind) in &f.patches {
        let c = at(*p);
        if !r.contains(c) {
            continue;
        }
        // Keep the blob inside this map piece.
        let edge = (c.x - r.x).min(r.x + r.w - c.x).min(c.y - r.y).min(r.y + r.h - c.y);
        draw_circle(c.x, c.y, (rad * s).min(edge), crate::scene::PATCH_COLORS[*kind as usize % 4]);
    }
    if s > 0.2 {
        for h in &f.houses {
            let c = at(h.pos);
            if !r.contains(c) {
                continue;
            }
            draw_rectangle_ex(c.x, c.y, (h.size.x * s).max(1.5), (h.size.y * s).max(1.5), DrawRectangleParams {
                offset: vec2(0.5, 0.5),
                rotation: h.angle,
                color: Color::new(0.50 - 0.1 * h.shade, 0.32 + 0.08 * h.shade, 0.26 + 0.18 * h.shade, 1.0),
            });
        }
        for (p, rad) in &f.trees {
            let c = at(*p);
            if !r.contains(c) {
                continue;
            }
            draw_circle(c.x, c.y, (rad * s).max(1.0), Color::new(0.10, 0.22, 0.09, 1.0));
        }
    }
    for pass in 0..2 {
        for road in &f.roads {
            let (w, c) = if pass == 0 {
                ((road.width + 4.0) * s, Color::new(0.07, 0.07, 0.07, 1.0))
            } else if road.major {
                (road.width * s, Color::new(0.20, 0.20, 0.21, 1.0))
            } else {
                (road.width * s, Color::new(0.16, 0.16, 0.17, 1.0))
            };
            for seg in road.pts.windows(2) {
                if let Some((a, b)) = clip(at(seg[0]), at(seg[1]), r) {
                    draw_line(a.x, a.y, b.x, b.y, w.max(1.0), c);
                }
            }
        }
    }
    for p in &f.paths {
        for seg in p.pts.windows(2) {
            if let Some((a, b)) = clip(at(seg[0]), at(seg[1]), r) {
                draw_line(a.x, a.y, b.x, b.y, 1.5, Color::new(1.0, 0.25, 0.2, 0.55));
            }
        }
    }
    let h = at(f.home);
    draw_circle(h.x, h.y, 5.0, with_alpha(NEON, 0.3));
    draw_rectangle(h.x - 4.0, h.y - 2.5, 8.0, 5.0, Color::new(0.55, 0.36, 0.2, 1.0));
    draw_line(h.x - 4.0, h.y, h.x + 4.0, h.y, 1.0, RUNE_GOLD);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, highlight);
}

impl App {
    pub fn is_covered(&self, t: (i32, i32)) -> bool {
        self.covered.iter().any(|c| c.tile == t)
    }

    pub fn covered_in_block(&self, b: (i32, i32)) -> u32 {
        block_tiles(b).iter().filter(|t| self.is_covered(**t)).count() as u32
    }

    /// The tile the next map goes to when pointing in direction `d`.
    /// During a quest: the first undefended tile that way inside the quest's 3×3 square.
    /// After a complete quest: the nearest tile of the neighbouring square that way.
    pub fn target_tile(&self, d: usize) -> Option<(i32, i32)> {
        let (_, dx, dy) = DIRS[d];
        if !self.quest_done() {
            let mut t = self.tile;
            for _ in 0..2 {
                t = (t.0 + dx, t.1 + dy);
                if block_of(t) != self.quest_block {
                    return None;
                }
                if !self.is_covered(t) {
                    return Some(t);
                }
            }
            return None;
        }
        let mut b = self.quest_block;
        for _ in 0..6 {
            b = (b.0 + dx, b.1 + dy);
            if self.covered_in_block(b) < QUEST_MAPS {
                let here = vec2(self.tile.0 as f32, self.tile.1 as f32);
                return block_tiles(b)
                    .into_iter()
                    .filter(|t| !self.is_covered(*t))
                    .min_by(|a, c| {
                        let da = vec2(a.0 as f32, a.1 as f32).distance(here);
                        let dc = vec2(c.0 as f32, c.1 as f32).distance(here);
                        da.partial_cmp(&dc).unwrap()
                    });
            }
        }
        None
    }

    /// Undefended tiles of the quest square that no compass button reaches (clickable on the map,
    /// so the square can always be finished).
    pub fn extra_targets(&self) -> Vec<(i32, i32)> {
        if self.quest_done() {
            return Vec::new();
        }
        let compass: Vec<(i32, i32)> = (0..8).filter_map(|d| self.target_tile(d)).collect();
        block_tiles(self.quest_block).into_iter().filter(|t| !self.is_covered(*t) && *t != self.tile && !compass.contains(t)).collect()
    }

    /// All 9 maps of the quest's square are defended.
    pub fn quest_done(&self) -> bool {
        self.covered_in_block(self.quest_block) >= QUEST_MAPS
    }

    /// Called once when all waves of a map are defended.
    pub fn map_won(&mut self) {
        if self.won_handled {
            return;
        }
        self.won_handled = true;
        let Some(g) = self.game.as_ref() else { return };
        let (tile, level, field) = (self.tile, g.level, g.field.clone());
        self.covered.retain(|c| c.tile != tile);
        self.covered.push(Covered { tile, field: Some(field), level });
        // The ninth map of the square completes the quest.
        self.last_bonus = 0;
        let done = self.quest_done();
        let Some(g) = self.game.as_mut() else { return };
        if done {
            self.last_bonus = QUEST_BONUS * self.quest_no as i64;
            g.score += self.last_bonus;
        }
        self.carry_score = g.score;
    }

    /// The player pointed in a direction: build the next map there.
    pub fn choose_dir(&mut self, d: usize) {
        if let Some(t) = self.target_tile(d) {
            self.choose_tile(t);
        }
    }

    /// Build the next map on tile `t`.
    pub fn choose_tile(&mut self, t: (i32, i32)) {
        if self.screen != Screen::Choose || self.is_covered(t) {
            return;
        }
        if self.quest_done() {
            self.quest_no += 1;
            self.quest_block = block_of(t);
        } else if block_of(t) != self.quest_block {
            return;
        }
        self.tile = t;
        self.level += 1;
        self.quest_map = self.covered_in_block(self.quest_block) + 1;
        let l = self.level;
        self.start_level(l, false);
    }

    /// Download the eight neighbouring maps one after another in the background.
    pub fn prefetch_neighbours(&self) {
        let Some(h) = self.home.clone() else { return };
        if self.use_sample || self.mode != crate::Mode::Normal {
            return;
        }
        let tile = self.tile;
        std::thread::spawn(move || {
            for (_, dx, dy) in DIRS {
                let (lat, lon) = map::tile_center(h.lat, h.lon, tile.0 + dx, tile.1 + dy);
                if crate::geo::cached_streets(lat, lon).is_some() {
                    continue;
                }
                let (s, w, n, e) = map::query_box(lat, lon);
                let _ = crate::geo::fetch_streets(lat, lon, s, w, n, e);
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        });
    }

    /// The big map of every defended piece. `pending` is the map being built (with its streets
    /// once loaded); with `choices` the eight directions can be clicked. Returns a clicked direction.
    pub fn draw_overview(&self, area: Rect, pending: Option<Option<&Field>>, choices: bool, click: bool) -> Option<(i32, i32)> {
        draw_rectangle(area.x, area.y, area.w, area.h, Color::new(0.02, 0.03, 0.04, 1.0));
        let grid = Color::new(0.3, 0.8, 1.0, 0.04);
        let mut gx = area.x;
        while gx < area.x + area.w {
            draw_line(gx, area.y, gx, area.y + area.h, 1.0, grid);
            gx += 30.0;
        }
        let mut gy = area.y;
        while gy < area.y + area.h {
            draw_line(area.x, gy, area.x + area.w, gy, 1.0, grid);
            gy += 30.0;
        }
        let mut tiles: Vec<(i32, i32)> = self.covered.iter().map(|c| c.tile).collect();
        tiles.push(self.tile);
        tiles.extend(block_tiles(self.quest_block));
        // Candidates: (tile, compass direction if a button points there).
        let mut cands: Vec<((i32, i32), Option<usize>)> = Vec::new();
        if choices {
            for d in 0..8 {
                if let Some(t) = self.target_tile(d) {
                    if !cands.iter().any(|c| c.0 == t) {
                        cands.push((t, Some(d)));
                    }
                }
            }
            for t in self.extra_targets() {
                cands.push((t, None));
            }
        }
        tiles.extend(cands.iter().map(|c| c.0));
        let minx = tiles.iter().map(|t| t.0).min().unwrap_or(0);
        let maxx = tiles.iter().map(|t| t.0).max().unwrap_or(0);
        let miny = tiles.iter().map(|t| t.1).min().unwrap_or(0);
        let maxy = tiles.iter().map(|t| t.1).max().unwrap_or(0);
        let cols = (maxx - minx + 1) as f32;
        let rows = (maxy - miny + 1) as f32;
        let s = ((area.w * 0.94) / (cols * MAP_W)).min((area.h * 0.90) / (rows * MAP_H)).min(0.7);
        let (tw, th) = (MAP_W * s, MAP_H * s);
        let ox = area.x + (area.w - cols * tw) / 2.0;
        let oy = area.y + (area.h - rows * th) / 2.0 + 10.0;
        let rect_of = |t: (i32, i32)| Rect::new(ox + (t.0 - minx) as f32 * tw, oy + (maxy - t.1) as f32 * th, tw, th);
        let pulse = 0.5 + 0.5 * (self.time * 3.0).sin();

        // The quest's 3×3 square: undefended parts shown as dark fog.
        for t in block_tiles(self.quest_block) {
            if !self.is_covered(t) {
                let r = rect_of(t);
                draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, Color::new(0.06, 0.07, 0.05, 1.0));
                dashed_rect(Rect::new(r.x + 4.0, r.y + 4.0, r.w - 8.0, r.h - 8.0), Color::new(0.4, 0.4, 0.3, 0.5), 1.0);
            }
        }
        for (i, c) in self.covered.iter().enumerate() {
            let r = rect_of(c.tile);
            let hl = if c.tile == self.tile && pending.is_none() { NEON } else { with_alpha(NEON, 0.45) };
            match &c.field {
                Some(f) => draw_mini_field(f, r, s, hl),
                None => {
                    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.2, 0.28, 0.16, 1.0));
                    text_c("defended", r.x + r.w / 2.0, r.y + r.h / 2.0, 13, WHITE);
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, hl);
                }
            }
            let label = format!("{}", i + 1);
            draw_rectangle(r.x + 3.0, r.y + 3.0, 22.0, 18.0, Color::new(0.0, 0.0, 0.0, 0.7));
            text(&label, r.x + 8.0, r.y + 17.0, 15, NEON);
        }
        // Home marker.
        let hr = rect_of((0, 0));
        if tiles.contains(&(0, 0)) {
            text("HOME", hr.x + hr.w - 46.0, hr.y + 18.0, 14, RUNE_GOLD);
        }
        if let Some(p) = pending {
            let r = rect_of(self.tile);
            match p {
                Some(f) => draw_mini_field(f, r, s, with_alpha(RUNE_GOLD, 0.6 + 0.4 * pulse)),
                None => {
                    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.08, 0.06, 0.02, 0.9));
                    for i in 0..8 {
                        let a = self.time * 2.0 + i as f32 * 0.785;
                        let c = vec2(r.x + r.w / 2.0 + a.cos() * 16.0, r.y + r.h / 2.0 + a.sin() * 16.0);
                        rune(i, c, 7.0, 1.3, with_alpha(RUNE_GOLD, (i as f32 + 1.0) / 8.0));
                    }
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, with_alpha(RUNE_GOLD, 0.5 + 0.5 * pulse));
                }
            }
            draw_rectangle_lines(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 2.0, with_alpha(RUNE_GOLD, 0.4 + 0.4 * pulse));
            text_c("NEW", r.x + r.w / 2.0, r.y - 6.0, 14, RUNE_GOLD);
        }
        let mut picked = None;
        for (t, dir) in cands.iter() {
            let r = rect_of(*t);
            let hot = r.contains(self.mouse) || (dir.is_some() && self.hover_dir == *dir);
            draw_rectangle(r.x + 2.0, r.y + 2.0, r.w - 4.0, r.h - 4.0, if hot { with_alpha(RUNE_GOLD, 0.18) } else { Color::new(0.0, 0.0, 0.0, 0.35) });
            dashed_rect(Rect::new(r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0), if hot { RUNE_GOLD } else { with_alpha(NEON, 0.5) }, if hot { 2.0 } else { 1.2 });
            let name = dir.map(|d| DIRS[d].0).unwrap_or_else(|| compass((t.0 - self.tile.0) as f64, (t.1 - self.tile.1) as f64));
            text_c(name, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.0, if s > 0.2 { 16 } else { 13 }, if hot { RUNE_GOLD } else { with_alpha(WHITE, 0.8) });
            text_c("?", r.x + r.w / 2.0, r.y + r.h / 2.0 - 14.0, 18, with_alpha(NEON, 0.5));
            if hot && click && r.contains(self.mouse) {
                picked = Some(*t);
            }
        }
        // Gold frame around the quest's 3×3 square.
        let bt = block_tiles(self.quest_block);
        let (r0, r1) = (rect_of(bt[6]), rect_of(bt[2])); // top-left and bottom-right of the square
        let frame = Rect::new(r0.x, r0.y, r1.x + r1.w - r0.x, r1.y + r1.h - r0.y);
        draw_rectangle_lines(frame.x - 3.0, frame.y - 3.0, frame.w + 6.0, frame.h + 6.0, 3.0, with_alpha(RUNE_GOLD, 0.8));
        text(&format!("QUEST {} · {} / 9", self.quest_no, self.covered_in_block(self.quest_block)), frame.x, frame.y - 8.0, 14, RUNE_GOLD);
        // Scale bar.
        let bar = 500.0 / map::M_PER_PX as f32 * s;
        let by = area.y + area.h - 14.0;
        draw_line(area.x + 16.0, by, area.x + 16.0 + bar, by, 2.0, WHITE);
        text("500 m", area.x + 20.0 + bar, by + 4.0, 13, WHITE);
        let _ = seg_dist;
        picked
    }

    fn overview_top_bar(&self, title: &str) {
        draw_rectangle(0.0, 0.0, WIN_W, TOP, PANEL_BG);
        draw_line(0.0, TOP, WIN_W, TOP, 2.0, with_alpha(NEON, 0.6));
        text(title, 12.0, 27.0, 19, WHITE);
        let sc = self.game.as_ref().map(|g| g.score).unwrap_or(self.carry_score);
        text(&format!("Score {}", points(sc)), 565.0, 27.0, 20, WHITE);
        text(&format!("Maps defended {}", self.covered.len()), 760.0, 27.0, 18, NEON);
    }

    fn side_panel(&self) {
        let px = PANEL_X;
        draw_rectangle(px, TOP, WIN_W - px, WIN_H - TOP, PANEL_BG);
        draw_line(px, TOP, px, WIN_H, 2.0, with_alpha(NEON, 0.5));
    }

    /// "Where should your next cover map be?" — pick one of eight directions.
    pub fn draw_choose(&mut self, click: bool) -> Vec<Action> {
        let mut acts = Vec::new();
        let qn = if self.quest_done() { self.quest_no + 1 } else { self.quest_no };
        let qm = if self.quest_done() { 1 } else { self.quest_map + 1 };
        self.overview_top_bar(&format!("Quest {} · choose map {} of {}", qn, qm, quest_len(qn)));
        let area = Rect::new(0.0, TOP, MAP_W, WIN_H - TOP);
        // Hover state from the compass buttons is drawn on the map too.
        if let Some(t) = self.draw_overview(area, None, true, click) {
            acts.push(Action::PickTile(t.0, t.1));
        }
        self.side_panel();
        let px = PANEL_X;
        glow_text_c("Where should your", px + 140.0, TOP + 40.0, 20, RUNE_GOLD);
        glow_text_c("next cover map be?", px + 140.0, TOP + 64.0, 20, RUNE_GOLD);
        text_c("Point in a direction:", px + 140.0, TOP + 92.0, 15, Color::new(0.75, 0.82, 0.86, 1.0));
        // Compass of eight buttons around "you".
        let c = vec2(px + 140.0, TOP + 200.0);
        let step = 82.0;
        let mut hover = None;
        for (d, (name, dx, dy)) in DIRS.iter().enumerate() {
            let p = c + vec2(*dx as f32 * step, -(*dy as f32) * step * 0.85);
            let r = Rect::new(p.x - 38.0, p.y - 26.0, 76.0, 52.0);
            let short: String = name.split('-').map(|w| &w[..1]).collect();
            if r.contains(self.mouse) {
                hover = Some(d);
            }
            let target = self.target_tile(d);
            if self.button(r, &short, target.is_some(), RUNE_GOLD, click) {
                acts.push(Action::Dir(d));
            }
            if let Some(t) = target {
                let dist = tile_name(t);
                let dist = dist.split(' ').take(2).collect::<Vec<_>>().join(" ");
                text_c(&dist, p.x, p.y + 38.0, 11, with_alpha(WHITE, 0.6));
            }
        }
        self.hover_dir = hover;
        draw_poly(c.x, c.y, 8, 20.0, 22.5, Color::new(0.1, 0.2, 0.25, 1.0));
        draw_poly_lines(c.x, c.y, 8, 20.0, 22.5, 1.5, NEON);
        text_c("YOU", c.x, c.y + 5.0, 13, NEON);

        let y = TOP + 360.0;
        if self.quest_done() {
            glow_text_c(&format!("Quest {} complete!", self.quest_no), px + 140.0, y, 20, Color::new(0.5, 1.0, 0.75, 1.0));
            text_c(&format!("+{} bonus points", points(self.last_bonus)), px + 140.0, y + 22.0, 15, RUNE_GOLD);
            text_c("Point to the next 3×3 square.", px + 140.0, y + 44.0, 14, GRAY);
        } else {
            text_c(&format!("Quest {}: {} of 9 maps defended", self.quest_no, self.covered_in_block(self.quest_block)), px + 140.0, y, 15, WHITE);
            text_c(&format!("Finish the square for +{} points", points(QUEST_BONUS * self.quest_no as i64)), px + 140.0, y + 22.0, 14, RUNE_GOLD);
        }
        let lines = [
            "A quest is a 3×3 square: your",
            "centre map and the 8 around it.",
            "Each new map joins the others, so",
            "together they cover more ground.",
        ];
        for (i, l) in lines.iter().enumerate() {
            text(l, px + 18.0, y + 86.0 + i as f32 * 19.0, 14, Color::new(0.65, 0.72, 0.76, 1.0));
        }
        text("Or click a ? square on the map.", px + 18.0, y + 172.0, 14, with_alpha(NEON, 0.8));
        acts
    }

    /// After choosing: the larger map with the new piece added, then "Defend this map".
    pub fn draw_preview(&mut self, click: bool) -> Vec<Action> {
        let mut acts = Vec::new();
        self.overview_top_bar(&format!("Quest {} · map {} of {}", self.quest_no, self.quest_map, quest_len(self.quest_no)));
        let area = Rect::new(0.0, TOP, MAP_W, WIN_H - TOP);
        self.draw_overview(area, Some(self.pending_field.as_ref()), false, false);
        self.side_panel();
        let px = PANEL_X;
        let Some(f) = self.pending_field.as_ref() else { return acts };
        glow_text_c("Your next cover map", px + 140.0, TOP + 40.0, 20, RUNE_GOLD);
        text_c(&fit(&tile_name(self.tile), 16, 250.0), px + 140.0, TOP + 66.0, 16, WHITE);
        text_c(&format!("Level {} · {} draugr routes", self.level, f.paths.len()), px + 140.0, TOP + 90.0, 14, GRAY);
        text(&fit(&format!("Longhouse: {}", f.home_street), 15, 250.0), px + 16.0, TOP + 130.0, 15, NEON);
        text("Draugr come along:", px + 16.0, TOP + 160.0, 15, Color::new(1.0, 0.45, 0.4, 1.0));
        for (i, p) in f.paths.iter().enumerate() {
            let s = if p.streets.is_empty() { "unnamed streets".to_string() } else { p.streets.join(" → ") };
            text(&fit(&format!("{}. {}", i + 1, s), 13, 250.0), px + 16.0, TOP + 180.0 + i as f32 * 18.0, 13, Color::new(0.82, 0.86, 0.9, 1.0));
        }
        let note = if f.real { "Real streets © OpenStreetMap contributors" } else { "Made-up sample town" };
        text(&fit(note, 12, 250.0), px + 16.0, TOP + 250.0, 12, GRAY);
        if self.button(Rect::new(px + 14.0, WIN_H - 110.0, WIN_W - px - 28.0, 56.0), "Defend this map  [Enter]", true, NEON_RED, click) {
            acts.push(Action::Begin);
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            acts.push(Action::Begin);
        }
        acts
    }
}
