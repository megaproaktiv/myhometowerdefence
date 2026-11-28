//! The battlefield: night city with neon-lit roads, houses, trees, the longhouse,
//! guns, draugr, shells and effects.

use crate::game::{self, *};
use crate::map::{Field, MAP_H, MAP_W};
use crate::sprites::*;
use crate::ui::*;
use crate::{App, TOP};
use macroquad::prelude::*;

/// Where new blocks go around the longhouse: (dx, dy, angle).
const BLOCK_SPOTS: [(f32, f32, f32); 8] = [
    (-34.0, -20.0, 0.5),
    (34.0, -20.0, -0.5),
    (-34.0, 20.0, -0.5),
    (34.0, 20.0, 0.5),
    (0.0, -30.0, 0.0),
    (0.0, 34.0, 0.0),
    (-46.0, 0.0, 1.57),
    (46.0, 0.0, 1.57),
];

/// Part of a ring: from fraction `a` to `b` of a full turn, starting at the top.
pub fn arc(c: Vec2, r: f32, a: f32, b: f32, color: Color, th: f32) {
    let (lo, hi) = if a <= b { (a, b) } else { (0.0, 1.0) };
    let steps = ((hi - lo) * 40.0).ceil().max(1.0) as i32;
    for i in 0..steps {
        let t0 = lo + (hi - lo) * i as f32 / steps as f32;
        let t1 = lo + (hi - lo) * (i + 1) as f32 / steps as f32;
        let a0 = -std::f32::consts::FRAC_PI_2 + t0 * std::f32::consts::TAU;
        let a1 = -std::f32::consts::FRAC_PI_2 + t1 * std::f32::consts::TAU;
        draw_line(c.x + a0.cos() * r, c.y + a0.sin() * r, c.x + a1.cos() * r, c.y + a1.sin() * r, th, color);
    }
}

pub const GRASS: Color = Color::new(0.25, 0.34, 0.17, 1.0);
/// Dark grass, light grass, mud, dry earth.
pub const PATCH_COLORS: [Color; 4] = [
    Color::new(0.20, 0.30, 0.14, 1.0),
    Color::new(0.31, 0.41, 0.20, 1.0),
    Color::new(0.34, 0.27, 0.17, 1.0),
    Color::new(0.40, 0.33, 0.22, 1.0),
];

impl App {
    pub fn draw_field(&self, f: &Field, dim: f32) {
        let o = vec2(0.0, TOP);
        // Ground: grass with patches of darker grass, lighter grass, mud and dry earth.
        draw_rectangle(o.x, o.y, MAP_W, MAP_H, GRASS);
        for (p, r, kind) in &f.patches {
            draw_circle(p.x + o.x, p.y + o.y, *r, PATCH_COLORS[*kind as usize % 4]);
        }
        // Houses with gable roofs: one half lit, one in shadow.
        for h in &f.houses {
            let c = h.pos + o;
            let u = vec2(h.angle.cos(), h.angle.sin());
            let v = vec2(-u.y, u.x);
            let (hx, hy) = (h.size.x / 2.0, h.size.y / 2.0);
            let sh = vec2(3.0, 4.0);
            let q = [c - u * hx - v * hy, c + u * hx - v * hy, c + u * hx + v * hy, c - u * hx + v * hy];
            draw_triangle(q[0] + sh, q[1] + sh, q[2] + sh, Color::new(0.0, 0.0, 0.0, 0.4));
            draw_triangle(q[0] + sh, q[2] + sh, q[3] + sh, Color::new(0.0, 0.0, 0.0, 0.4));
            let roof = mixc(Color::new(0.50, 0.30, 0.24, 1.0), Color::new(0.40, 0.42, 0.46, 1.0), h.shade);
            let (ca, cb) = if v.y < 0.0 { (shade(roof, 1.35), shade(roof, 0.75)) } else { (shade(roof, 0.75), shade(roof, 1.35)) };
            let m0 = c - u * hx;
            let m1 = c + u * hx;
            draw_triangle(q[0], q[1], m1, ca);
            draw_triangle(q[0], m1, m0, ca);
            draw_triangle(m0, m1, q[2], cb);
            draw_triangle(m0, q[2], q[3], cb);
            draw_line(m0.x, m0.y, m1.x, m1.y, 1.0, shade(roof, 1.7));
            if h.shade > 0.72 {
                // Solar panel.
                let sp = c - v * hy * 0.5;
                rrect(sp, hx * 0.9, hy * 0.5, h.angle, Color::new(0.10, 0.16, 0.30, 1.0));
                rrect(sp, hx * 0.9, 0.8, h.angle, Color::new(0.4, 0.6, 0.9, 0.6));
            } else if h.shade < 0.2 {
                draw_circle(c.x + u.x * hx * 0.5, c.y + u.y * hx * 0.5, 1.4, Color::new(1.0, 0.75, 0.35, 0.9));
            }
        }
        // Trees.
        for (p, r) in &f.trees {
            let c = *p + o;
            draw_circle(c.x + 3.0, c.y + 4.0, *r, Color::new(0.0, 0.0, 0.0, 0.35));
            draw_circle(c.x, c.y, *r, Color::new(0.08, 0.20, 0.08, 1.0));
            draw_circle(c.x - r * 0.2, c.y - r * 0.2, r * 0.72, Color::new(0.12, 0.28, 0.11, 1.0));
            draw_circle(c.x - r * 0.4, c.y - r * 0.4, r * 0.35, Color::new(0.20, 0.38, 0.16, 1.0));
        }
        // Roads: dark asphalt with a darker kerb, centre dashes on main roads.
        for pass in 0..2 {
            for r in &f.roads {
                let (w, c) = match pass {
                    0 => (r.width + 4.0, Color::new(0.07, 0.07, 0.07, 1.0)),
                    _ if r.major => (r.width, Color::new(0.19, 0.19, 0.20, 1.0)),
                    _ => (r.width, Color::new(0.16, 0.16, 0.17, 1.0)),
                };
                for s in r.pts.windows(2) {
                    let (a, b) = (s[0] + o, s[1] + o);
                    draw_line(a.x, a.y, b.x, b.y, w, c);
                }
                for p in &r.pts {
                    draw_circle(p.x + o.x, p.y + o.y, w / 2.0, c);
                }
            }
        }
        for r in f.roads.iter().filter(|r| r.major) {
            for s in r.pts.windows(2) {
                let (a, b) = (s[0] + o, s[1] + o);
                let len = a.distance(b);
                let dir = (b - a).normalize_or_zero();
                let mut t = 4.0;
                while t + 8.0 < len {
                    let p0 = a + dir * t;
                    let p1 = a + dir * (t + 8.0);
                    draw_line(p0.x, p0.y, p1.x, p1.y, 1.2, Color::new(1.0, 0.75, 0.3, 0.45));
                    t += 18.0;
                }
            }
        }
        // Zombie routes: a red glow and moving chevrons.
        for p in &f.paths {
            for s in p.pts.windows(2) {
                let (a, b) = (s[0] + o, s[1] + o);
                draw_line(a.x, a.y, b.x, b.y, 5.0, Color::new(1.0, 0.15, 0.1, 0.10));
            }
            let step = 26.0;
            let mut d = (self.time * 24.0) % step;
            while d < p.len {
                let a = p.pos_at(d) + o;
                let dir = p.dir_at(d);
                let n = vec2(-dir.y, dir.x);
                let tip = a + dir * 4.0;
                let c = Color::new(1.0, 0.28, 0.18, 0.6);
                draw_line(tip.x, tip.y, a.x - dir.x * 3.0 + n.x * 4.0, a.y - dir.y * 3.0 + n.y * 4.0, 2.0, c);
                draw_line(tip.x, tip.y, a.x - dir.x * 3.0 - n.x * 4.0, a.y - dir.y * 3.0 - n.y * 4.0, 2.0, c);
                d += step;
            }
        }
        // Street names.
        for l in &f.labels {
            let dir = vec2(l.angle.cos(), l.angle.sin());
            let down = vec2(-dir.y, dir.x);
            let w = text_w(&l.text, l.size);
            let s = l.pos + o - dir * (w / 2.0) + down * (l.size as f32 * 0.33);
            text_rot(&l.text, s.x + 1.0, s.y + 1.0, l.size, l.angle, Color::new(0.0, 0.0, 0.0, 0.9));
            text_rot(&l.text, s.x, s.y, l.size, l.angle, Color::new(0.80, 0.93, 1.0, 1.0));
        }
        // Rifts where the draugr come in.
        for (i, p) in f.paths.iter().enumerate() {
            let e = p.pts.get(2).copied().unwrap_or(p.pts[0]);
            let e = vec2(e.x.clamp(16.0, MAP_W - 16.0), e.y.clamp(16.0, MAP_H - 16.0)) + o;
            let pulse = 0.6 + 0.4 * (self.time * 4.0 + i as f32).sin();
            draw_circle(e.x, e.y, 18.0 + 4.0 * pulse, with_alpha(NEON_RED, 0.12));
            draw_poly(e.x, e.y, 6, 13.0, self.time * 40.0, Color::new(0.25, 0.02, 0.03, 0.95));
            draw_poly_lines(e.x, e.y, 6, 13.0, self.time * 40.0, 2.0, with_alpha(NEON_RED, pulse));
            rune(i + 4, e, 12.0, 1.8, Color::new(1.0, 0.5, 0.4, 1.0));
        }
        self.draw_longhouse(f.home + o);
        if dim > 0.0 {
            draw_rectangle(o.x, o.y, MAP_W, MAP_H, Color::new(0.0, 0.0, 0.0, dim));
        }
    }

    /// The safe house: a Viking longhouse under a pulsing energy shield.
    fn draw_longhouse(&self, h: Vec2) {
        // The shield flickers red while draugr are attacking the people inside.
        let attacked = self.screen == crate::Screen::Playing && self.game.as_ref().map(|g| g.attackers() > 0).unwrap_or(false);
        let speed = if attacked { 9.0 } else { 2.0 };
        let pulse = 0.5 + 0.5 * (self.time * speed).sin();
        let sc = if attacked { NEON_RED } else { NEON };
        // Extra blocks built onto the longhouse (and one under construction).
        if let Some(g) = self.game.as_ref().filter(|_| self.screen == crate::Screen::Playing) {
            let n = g.blocks as usize + if g.block_build > 0.0 { 1 } else { 0 };
            for i in 0..n.min(BLOCK_SPOTS.len()) {
                let (dx, dy, ang) = BLOCK_SPOTS[i];
                let c = h + vec2(dx, dy);
                let building = i == g.blocks as usize;
                if building {
                    let k = 1.0 - g.block_build / BLOCK_TIME;
                    rrect(c, 20.0, 11.0, ang, Color::new(0.35, 0.25, 0.15, 0.35));
                    rrect(c, 20.0 * k, 11.0, ang, Color::new(0.55, 0.38, 0.2, 0.9));
                    draw_circle_lines(c.x, c.y, 12.0, 1.0, with_alpha(RUNE_GOLD, 0.8));
                } else {
                    rrect(c + vec2(2.0, 3.0), 20.0, 11.0, ang, Color::new(0.0, 0.0, 0.0, 0.35));
                    rrect(c, 20.0, 11.0, ang, Color::new(0.45, 0.30, 0.17, 1.0));
                    rrect(c, 20.0, 1.5, ang, RUNE_GOLD);
                }
            }
            if g.overcrowded() {
                let p2 = 0.5 + 0.5 * (self.time * 6.0).sin();
                draw_circle_lines(h.x, h.y, 40.0, 2.5, Color::new(1.0, 0.55, 0.15, 0.5 + 0.5 * p2));
            }
        }
        if self.house_selected {
            draw_circle_lines(h.x, h.y, 44.0, 2.0, YELLOW);
        }
        draw_circle(h.x, h.y, 34.0, with_alpha(sc, 0.08 + 0.06 * pulse));
        for k in 0..6 {
            let a0 = self.time * 0.6 + k as f32 * std::f32::consts::TAU / 6.0;
            let a1 = a0 + 0.7;
            let (p0, p1) = (h + vec2(a0.cos(), a0.sin()) * 34.0, h + vec2(a1.cos(), a1.sin()) * 34.0);
            draw_line(p0.x, p0.y, p1.x, p1.y, 1.6, with_alpha(sc, 0.5 + 0.3 * pulse));
        }
        // Boat-shaped roof, wider in the middle.
        let s = [vec2(-24.0, 0.0), vec2(-18.0, -9.0), vec2(18.0, -9.0), vec2(24.0, 0.0), vec2(18.0, 9.0), vec2(-18.0, 9.0)];
        let sh = vec2(3.0, 4.0);
        for i in 1..5 {
            draw_triangle(h + s[0] + sh, h + s[i] + sh, h + s[i + 1] + sh, Color::new(0.0, 0.0, 0.0, 0.4));
        }
        let lit = Color::new(0.50, 0.33, 0.18, 1.0);
        let dark = Color::new(0.32, 0.20, 0.11, 1.0);
        let l = h + s[0];
        let r = h + s[3];
        draw_triangle(l, h + s[1], h + s[2], lit);
        draw_triangle(l, h + s[2], r, lit);
        draw_triangle(l, r, h + s[4], dark);
        draw_triangle(l, h + s[4], h + s[5], dark);
        for k in -3..=3 {
            let x = h.x + k as f32 * 5.0;
            draw_line(x, h.y - 8.5, x, h.y + 8.5, 0.8, Color::new(0.2, 0.12, 0.06, 0.6));
        }
        // Ridge with a neon rune strip and crossed gable beams.
        draw_line(l.x, l.y, r.x, r.y, 2.0, RUNE_GOLD);
        for (i, x) in [-12.0f32, -4.0, 4.0, 12.0].iter().enumerate() {
            rune(i * 3 + 1, h + vec2(*x, -4.5), 5.0, 1.0, NEON);
        }
        for side in [-1.0f32, 1.0] {
            let e = h + vec2(24.0 * side, 0.0);
            draw_line(e.x, e.y, e.x + 6.0 * side, e.y - 6.0, 2.0, Color::new(0.55, 0.38, 0.2, 1.0));
            draw_line(e.x, e.y, e.x + 6.0 * side, e.y + 6.0, 2.0, Color::new(0.55, 0.38, 0.2, 1.0));
            draw_circle(e.x + 6.0 * side, e.y - 6.0, 1.5, NEON);
        }
        let label = if self.level <= 1 { "HOME" } else { "LONGHOUSE" };
        let lw = text_w(label, 13);
        draw_rectangle(h.x - lw / 2.0 - 5.0, h.y + 14.0, lw + 10.0, 17.0, Color::new(0.02, 0.10, 0.14, 0.92));
        draw_rectangle_lines(h.x - lw / 2.0 - 5.0, h.y + 14.0, lw + 10.0, 17.0, 1.0, NEON);
        text(label, h.x - lw / 2.0, h.y + 27.0, 13, NEON);
    }

    pub fn draw_game(&self, g: &Game) {
        let o = vec2(0.0, TOP);
        self.draw_field(&g.field, 0.0);
        // Marks on the ground.
        for f in &g.fx {
            match f {
                game::Fx::Scorch { p, r, ttl } => {
                    let a = (ttl / 3.0).min(1.0);
                    draw_circle(p.x + o.x, p.y + o.y, *r * 1.3, Color::new(0.0, 0.0, 0.0, 0.25 * a));
                    draw_circle(p.x + o.x, p.y + o.y, *r, Color::new(0.02, 0.02, 0.02, 0.45 * a));
                }
                game::Fx::Splat { p, r, ttl } => {
                    let a = (ttl / 8.0).min(1.0);
                    draw_circle(p.x + o.x, p.y + o.y, *r, Color::new(0.05, 0.12, 0.08, 0.6 * a));
                    draw_circle(p.x + o.x + 3.0, p.y + o.y - 2.0, *r * 0.4, Color::new(0.1, 0.5, 0.4, 0.35 * a));
                }
                _ => {}
            }
        }
        for (i, t) in g.towers.iter().enumerate() {
            let p = t.pos + o;
            let hut = is_hut(t.kind);
            let rr = 19.0 * if hut { t.size } else { 1.0 };
            if hut {
                draw_hut(t.kind, p, t.size, t.level, self.time);
            } else {
                draw_gun(t.kind, p, t.angle, t.level, t.recoil, t.cooldown <= 0.05, self.time);
            }
            if t.upgrading > 0.0 {
                // Upgrade in progress: dimmed gun, a filling gold ring and the seconds left.
                let k = 1.0 - t.upgrading / t.upgrade_total.max(0.01);
                draw_circle(p.x, p.y, rr - 2.0, Color::new(0.0, 0.0, 0.0, 0.45));
                arc(p, rr, 1.0, 1.0, Color::new(0.2, 0.2, 0.2, 0.9), 3.0);
                arc(p, rr, 0.0, k, RUNE_GOLD, 3.0);
                text_c(&format!("{:.1}s", t.upgrading), p.x, p.y + 5.0, 13, RUNE_GOLD);
            } else if hut {
                let k = 1.0 - t.heal_t / g.hut_interval(i);
                let c = if t.overcrowded {
                    Color::new(1.0, 0.55, 0.2, 1.0)
                } else if t.kind == TowerKind::Barracks {
                    Color::new(1.0, 0.6, 0.45, 1.0)
                } else {
                    Color::new(0.5, 1.0, 0.7, 1.0)
                };
                arc(p, rr, 0.0, k, with_alpha(c, 0.8), 2.0);
                if t.overcrowded {
                    let pulse = 0.5 + 0.5 * (self.time * 8.0).sin();
                    draw_circle(p.x + 12.0, p.y - 12.0, 6.0, Color::new(1.0, 0.5, 0.1, 0.6 + 0.4 * pulse));
                    text_c("!", p.x + 12.0, p.y - 7.5, 13, BLACK);
                }
            }
            if self.selected == Some(i) && hut {
                if t.kind == TowerKind::Barracks {
                    draw_circle_lines(p.x, p.y, SOLDIER_RANGE, 1.0, with_alpha(NEON, 0.35));
                }
                draw_poly_lines(p.x, p.y, 8, rr, 22.5, 2.0, YELLOW);
            } else if self.selected == Some(i) {
                let st = stats(t.kind, t.level);
                draw_circle(p.x, p.y, st.range, with_alpha(NEON, 0.05));
                draw_circle_lines(p.x, p.y, st.range, 1.5, with_alpha(NEON, 0.7));
                if st.min_range > 0.0 {
                    draw_circle_lines(p.x, p.y, st.min_range, 1.0, with_alpha(NEON_RED, 0.5));
                }
                draw_poly_lines(p.x, p.y, 8, 19.0, 22.5, 2.0, YELLOW);
            }
        }
        // Fire giants' throwing range, so citizens can be kept out of it.
        for z in g.zombies.iter().filter(|z| z.alive && z.kind == ZKind::Giant) {
            let p = z.pos + o;
            let range = giant_range(z.strength);
            draw_circle(p.x, p.y, range, Color::new(1.0, 0.35, 0.05, 0.05));
            draw_circle_lines(p.x, p.y, range, 1.5, Color::new(1.0, 0.45, 0.1, 0.45));
        }
        for z in g.zombies.iter().filter(|z| !z.flying) {
            draw_draugr(z, o);
        }
        // Citizens walking from healing huts to the longhouse.
        for c in &g.citizens {
            draw_citizen(c, o, self.time);
        }
        // Soldiers from the barracks, with a faint line to the citizen they guard.
        for s in g.soldiers.iter().filter(|s| s.alive) {
            if s.escorting != 0 && !s.stopped {
                if let Some(c) = g.citizens.iter().find(|c| c.id == s.escorting && c.alive) {
                    let a = s.pos + o;
                    let b = c.pos + o;
                    draw_line(a.x, a.y, b.x, b.y, 1.0, Color::new(1.0, 0.7, 0.4, 0.35));
                }
            }
            let mut sp = s.clone();
            sp.pos += o;
            draw_soldier(&sp, self.time);
        }
        for s in &g.shells {
            let k = (s.t / s.dur).clamp(0.0, 1.0);
            let ground = s.from.lerp(s.to, k) + o;
            let dir = (s.to - s.from).normalize_or_zero();
            if s.kind == TowerKind::Flak {
                // Bright flak tracer; air shots climb towards the flyer's height.
                let lift = if s.air { 6.0 * k } else { 0.0 };
                let head = ground - vec2(0.0, lift);
                let tail = head - dir * 12.0;
                draw_line(tail.x, tail.y, head.x, head.y, 3.0, Color::new(0.6, 1.0, 0.4, 0.3));
                draw_line(tail.x, tail.y, head.x, head.y, 1.4, Color::new(1.0, 1.0, 0.7, 1.0));
            } else if s.arc > 20.0 {
                let h = s.arc * 4.0 * k * (1.0 - k);
                draw_circle(ground.x, ground.y, 3.5, Color::new(0.0, 0.0, 0.0, 0.3));
                let p = ground - vec2(0.0, h);
                let fl = vec2(dir.x, dir.y - (1.0 - 2.0 * k) * 1.5).normalize_or_zero();
                rrect(p, 9.0, 5.0, fl.to_angle(), Color::new(0.18, 0.19, 0.16, 1.0));
                let tip = p + fl * 4.0;
                draw_circle(tip.x, tip.y, 1.8, RUNE_GOLD);
                let tail = p - fl * 6.0;
                draw_circle(tail.x, tail.y, 2.5, Color::new(1.0, 0.6, 0.2, 0.5));
            } else {
                let tail = ground - dir * 16.0;
                draw_line(tail.x, tail.y, ground.x, ground.y, 4.0, with_alpha(NEON, 0.3));
                draw_line(tail.x, tail.y, ground.x, ground.y, 1.5, Color::new(0.85, 1.0, 1.0, 1.0));
            }
        }
        for f in &g.fx {
            match f {
                game::Fx::Smoke { p, r, ttl, life, .. } => {
                    let a = (ttl / life).clamp(0.0, 1.0);
                    draw_circle(p.x + o.x, p.y + o.y, *r, Color::new(0.28, 0.28, 0.30, 0.4 * a));
                }
                game::Fx::Fire { p, r, ttl, life, .. } => {
                    // White-yellow at the nozzle, orange, then dark red smoke.
                    let k = (ttl / life).clamp(0.0, 1.0);
                    let c = if k > 0.7 {
                        Color::new(1.0, 0.95, 0.6, 0.9)
                    } else if k > 0.35 {
                        Color::new(1.0, 0.55, 0.1, 0.8)
                    } else {
                        Color::new(0.5, 0.12, 0.05, 0.5 * k / 0.35)
                    };
                    draw_circle(p.x + o.x, p.y + o.y, *r * 1.6, Color::new(c.r, c.g * 0.6, 0.0, 0.15 * k));
                    draw_circle(p.x + o.x, p.y + o.y, *r, c);
                }
                game::Fx::Tracer { a, b, ttl } => {
                    let al = (ttl / 0.06).clamp(0.0, 1.0);
                    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, 3.0, Color::new(1.0, 0.45, 0.15, 0.35 * al));
                    draw_line(a.x + o.x, a.y + o.y, b.x + o.x, b.y + o.y, 1.0, Color::new(1.0, 0.9, 0.7, al));
                    draw_circle(b.x + o.x, b.y + o.y, 2.0, Color::new(1.0, 0.8, 0.4, al));
                }
                game::Fx::Flash { p, angle, size, ttl } => {
                    let al = (ttl / 0.07).clamp(0.0, 1.0);
                    let size = *size;
                    let d = vec2(angle.cos(), angle.sin());
                    let n = vec2(-d.y, d.x);
                    let c = *p + o;
                    draw_circle(c.x, c.y, size * 0.8, Color::new(1.0, 0.7, 0.3, 0.3 * al));
                    draw_triangle(c + n * size * 0.35, c - n * size * 0.35, c + d * size * 1.4, Color::new(1.0, 0.9, 0.5, al));
                    draw_triangle(c + d * size * 0.3 + n * size, c + d * size * 0.3 - n * size, c + d * size * 0.5, Color::new(1.0, 0.8, 0.4, 0.6 * al));
                }
                game::Fx::Boom { p, r, ttl, max } => {
                    let al = (ttl / 0.35).clamp(0.0, 1.0);
                    let c = *p + o;
                    draw_circle(c.x, c.y, *r, Color::new(1.0, 0.45, 0.1, 0.4 * al));
                    draw_circle(c.x, c.y, *r * 0.65, Color::new(1.0, 0.7, 0.25, 0.6 * al));
                    draw_circle(c.x, c.y, *r * 0.3, Color::new(1.0, 1.0, 0.85, 0.9 * al));
                    draw_circle_lines(c.x, c.y, *max * (1.4 - 0.4 * al), 1.5, Color::new(1.0, 0.9, 0.7, 0.5 * al));
                }
                game::Fx::Bolt { pts, ttl } => {
                    let al = (ttl / 0.14).clamp(0.0, 1.0);
                    for w in pts.windows(2) {
                        draw_line(w[0].x + o.x, w[0].y + o.y, w[1].x + o.x, w[1].y + o.y, 6.0, Color::new(0.35, 0.45, 1.0, 0.25 * al));
                        draw_line(w[0].x + o.x, w[0].y + o.y, w[1].x + o.x, w[1].y + o.y, 2.5, Color::new(0.6, 0.7, 1.0, 0.7 * al));
                        draw_line(w[0].x + o.x, w[0].y + o.y, w[1].x + o.x, w[1].y + o.y, 1.0, Color::new(1.0, 1.0, 1.0, al));
                    }
                    if let Some(l) = pts.last() {
                        draw_circle(l.x + o.x, l.y + o.y, 5.0, Color::new(0.6, 0.7, 1.0, 0.4 * al));
                    }
                }
                game::Fx::Text { p, s, ttl, color } => {
                    let al = ttl.clamp(0.0, 1.0);
                    text_c(s, p.x + o.x + 1.0, p.y + o.y + 1.0, 15, Color::new(0.0, 0.0, 0.0, al));
                    text_c(s, p.x + o.x, p.y + o.y, 15, Color::new(color.r, color.g, color.b, al));
                }
                _ => {}
            }
        }
        // Flyers are above everything on the ground; flak bursts happen up there too.
        for z in g.zombies.iter().filter(|z| z.flying) {
            draw_draugr(z, o);
        }
        // Fireballs arc through the air with a smoky tail.
        for f in &g.fireballs {
            let k = (f.t / f.dur).clamp(0.0, 1.0);
            let ground = f.from.lerp(f.to, k) + o;
            let h = 40.0 * 4.0 * k * (1.0 - k);
            draw_circle(ground.x, ground.y, 4.0, Color::new(0.0, 0.0, 0.0, 0.3));
            let p = ground - vec2(0.0, h);
            let back = (f.to - f.from).normalize_or_zero();
            for i in 1..5 {
                let q = p - back * (i as f32 * 5.0) + vec2(0.0, i as f32 * 1.5);
                draw_circle(q.x, q.y, 5.0 - i as f32 * 0.8, Color::new(0.4, 0.3, 0.3, 0.35 - i as f32 * 0.06));
            }
            let size = 4.0 + f.strength as f32 * 1.5;
            draw_circle(p.x, p.y, size * 1.8, Color::new(1.0, 0.4, 0.05, 0.3));
            draw_circle(p.x, p.y, size, Color::new(1.0, 0.6, 0.1, 1.0));
            draw_circle(p.x, p.y, size * 0.5, Color::new(1.0, 0.95, 0.6, 1.0));
        }
        for f in &g.fx {
            if let game::Fx::Heal { a, b, ttl } = f {
                // A ribbon of green light carrying a revived person to the longhouse.
                let k = 1.0 - (ttl / 0.6).clamp(0.0, 1.0);
                let (a, b) = (*a + o, *b + o);
                draw_line(a.x, a.y, b.x, b.y, 4.0, Color::new(0.4, 1.0, 0.6, 0.15 * (1.0 - k)));
                let dot = a.lerp(b, k);
                draw_circle(dot.x, dot.y, 6.0, Color::new(0.5, 1.0, 0.7, 0.35));
                draw_circle(dot.x, dot.y, 3.0, Color::new(0.9, 1.0, 0.9, 1.0));
            }
            if let game::Fx::Flak { p, r, ttl } = f {
                let k = (ttl / 0.7).clamp(0.0, 1.0);
                let c = *p + o - vec2(0.0, 6.0);
                draw_circle(c.x + 2.0, c.y - 1.0, *r * 0.8, Color::new(0.08, 0.08, 0.08, 0.55 * k));
                draw_circle(c.x - 3.0, c.y + 2.0, *r * 0.7, Color::new(0.15, 0.15, 0.15, 0.5 * k));
                if k > 0.7 {
                    draw_circle(c.x, c.y, *r * 0.45, Color::new(1.0, 0.75, 0.3, (k - 0.7) * 3.0));
                }
                for i in 0..5 {
                    let a = i as f32 * 1.26 + p.x;
                    let s = c + vec2(a.cos(), a.sin()) * *r * (1.4 - k * 0.5);
                    draw_circle(s.x, s.y, 1.2, Color::new(1.0, 0.85, 0.4, k));
                }
            }
        }
        // Build preview under the mouse.
        if let Some(k) = self.place_kind {
            let m = self.mouse;
            if m.x < MAP_W && m.y > TOP && m.y < TOP + MAP_H {
                let ok = g.can_place_kind(k, m - o);
                let c = if ok.is_ok() { Color::new(0.4, 1.0, 0.6, 1.0) } else { NEON_RED };
                if is_hut(k) {
                    // Huts: drawn at the size they would have here, with that size as a label.
                    let sz = g.hut_size(m - o);
                    if k == TowerKind::Barracks {
                        draw_circle_lines(m.x, m.y, SOLDIER_RANGE, 1.0, with_alpha(c, 0.35));
                    }
                    draw_hut(k, m, sz, 1, self.time);
                    draw_poly_lines(m.x, m.y, 8, 18.0 * sz, 22.5, 2.0, c);
                    let what = if k == TowerKind::Barracks {
                        format!("size {:.0} % · soldiers {:.0} hp", sz * 100.0, SOLDIER_HP * sz)
                    } else {
                        format!("size {:.0} % · 1 person / {:.1} s", sz * 100.0, heal_interval(1) / sz)
                    };
                    text_c(&what, m.x, m.y + 18.0 * sz + 16.0, 13, c);
                    if let Err(e) = ok {
                        text_c(e, m.x, m.y - build_radius(sz) - 10.0, 14, c);
                    }
                } else {
                    let st = stats(k, 1);
                    draw_circle(m.x, m.y, st.range, with_alpha(c, 0.07));
                    draw_circle_lines(m.x, m.y, st.range, 1.5, with_alpha(c, 0.6));
                    draw_gun(k, m, -1.57, 1, 0.0, true, self.time);
                    draw_poly_lines(m.x, m.y, 8, 18.0, 22.5, 2.0, c);
                    if let Err(e) = ok {
                        text_c(e, m.x, m.y - TOWER_RADIUS - 10.0, 14, c);
                    }
                }
            }
        }
    }
}

/// A citizen: a small villager. Walking: green arrow; stopped by the player: red pause sign;
/// being attacked: flashes red; waiting at the longhouse door: just stands there.
pub fn draw_citizen(c: &Citizen, o: Vec2, time: f32) {
    let p = c.pos + o;
    let bob = if c.stopped || c.at_door { 0.0 } else { (c.phase).sin() * 0.8 };
    draw_circle(p.x + 1.5, p.y + 2.0, 4.5, Color::new(0.0, 0.0, 0.0, 0.3));
    // Body (tunic) and head.
    let hurt = c.hp < 0.99;
    let tunic = if hurt && (time * 12.0).sin() > 0.0 { Color::new(1.0, 0.2, 0.2, 1.0) } else { Color::new(0.25, 0.55, 0.85, 1.0) };
    draw_circle(p.x, p.y + bob, 4.2, Color::new(0.05, 0.05, 0.05, 1.0));
    draw_circle(p.x, p.y + bob, 3.5, tunic);
    draw_circle(p.x, p.y - 4.0 + bob, 2.4, Color::new(0.95, 0.8, 0.65, 1.0));
    if c.at_door {
        return;
    }
    // Marker above: green arrow when walking, red pause bars when stopped.
    let m = p - vec2(0.0, 12.0);
    if c.stopped {
        draw_circle(m.x, m.y, 5.5, Color::new(0.8, 0.1, 0.1, 0.95));
        draw_rectangle(m.x - 2.6, m.y - 3.0, 1.8, 6.0, WHITE);
        draw_rectangle(m.x + 0.8, m.y - 3.0, 1.8, 6.0, WHITE);
    } else {
        let d = vec2(c.heading.cos(), c.heading.sin());
        let n = vec2(-d.y, d.x);
        draw_triangle(m + d * 4.5, m - d * 3.0 + n * 3.5, m - d * 3.0 - n * 3.5, Color::new(0.3, 1.0, 0.5, 0.9));
    }
}
