//! Detailed top-down drawings of the four guns and the undead Viking zombies (draugr).

use crate::game::*;
use crate::ui::*;
use macroquad::prelude::*;
use std::cell::Cell;

thread_local! {
    /// Extra size for creature drawings (the help screen shows them bigger).
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
}

pub fn set_scale(s: f32) {
    SCALE.with(|c| c.set(s));
}

fn sc() -> f32 {
    SCALE.with(|c| c.get())
}

/// Draw a gun at `p` (screen coordinates). Used on the map and on the shop cards.
pub fn draw_gun(kind: TowerKind, p: Vec2, angle: f32, level: u8, recoil: f32, charged: bool, time: f32) {
    let accent = base(kind).color;
    // Steel platform with bolts.
    draw_poly(p.x + 3.0, p.y + 4.0, 8, 17.0, 22.5, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_poly(p.x, p.y, 8, 16.5, 22.5, Color::new(0.24, 0.26, 0.29, 1.0));
    draw_poly(p.x, p.y, 8, 13.5, 22.5, Color::new(0.12, 0.13, 0.15, 1.0));
    draw_poly_lines(p.x, p.y, 8, 16.5, 22.5, 1.2, Color::new(0.45, 0.48, 0.52, 1.0));
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
        draw_circle(p.x + a.cos() * 13.5, p.y + a.sin() * 13.5, 1.3, Color::new(0.6, 0.62, 0.66, 1.0));
    }
    let pulse = 0.55 + 0.45 * (time * 3.0 + p.x * 0.1).sin();
    draw_circle_lines(p.x, p.y, 11.0, 1.2, with_alpha(accent, 0.35 + 0.25 * pulse));

    let d = vec2(angle.cos(), angle.sin());
    let n = vec2(-d.y, d.x);
    let metal = Color::new(0.34, 0.36, 0.40, 1.0);
    let dark = Color::new(0.10, 0.10, 0.12, 1.0);
    match kind {
        TowerKind::Gatling => {
            let c = p - d * (1.0 + recoil);
            let drum = c + n * 7.5 - d * 2.0;
            draw_circle(drum.x, drum.y, 4.5, Color::new(0.22, 0.24, 0.20, 1.0));
            draw_circle_lines(drum.x, drum.y, 4.5, 1.0, Color::new(0.45, 0.47, 0.4, 1.0));
            rrect(c, 15.0, 12.0, angle, metal);
            rrect(c - n * 2.5, 13.0, 3.0, angle, shade(metal, 1.5));
            rrect(c + d * 3.5, 3.0, 12.0, angle, accent);
            // Three spinning barrels.
            let spin = time * if recoil > 0.0 { 40.0 } else { 2.0 };
            let front = c + d * 7.0;
            for k in 0..3 {
                let o = (spin + k as f32 * 2.094).sin() * 3.2;
                let a = front + n * o;
                tube(a, a + d * 13.0, 2.2, Color::new(0.2, 0.2, 0.22, 1.0));
            }
            rrect(front + d * 6.0, 2.5, 10.0, angle, dark);
            rrect(front + d * 12.0, 2.0, 9.0, angle, dark);
        }
        TowerKind::Cannon => {
            let back = recoil * 4.0;
            let c = p - d * (3.0 + back);
            let charge = if charged { 1.0 } else { 0.25 };
            // Twin magnetic rails with a glowing channel between.
            for s in [-1.0f32, 1.0] {
                let a = c + n * 3.6 * s;
                tube(a - d * 2.0, a + d * 24.0, 3.2, Color::new(0.48, 0.50, 0.55, 1.0));
            }
            let g1 = c + d * 23.0;
            draw_line(c.x, c.y, g1.x, g1.y, 3.0, with_alpha(accent, 0.25 * charge));
            draw_line(c.x, c.y, g1.x, g1.y, 1.2, with_alpha(mixc(accent, WHITE, 0.5), 0.9 * charge));
            for k in 0..3 {
                rrect(c + d * (5.0 + k as f32 * 6.0), 1.6, 10.0, angle, with_alpha(accent, 0.8));
            }
            rrect(p - d * (2.0 + back), 12.0, 14.0, angle, metal);
            rrect(p - d * (2.0 + back) - n * 3.0, 10.0, 3.0, angle, shade(metal, 1.5));
            draw_circle(p.x - d.x * (6.0 + back), p.y - d.y * (6.0 + back), 2.5, accent);
        }
        TowerKind::Mortar => {
            let back = recoil * 5.0;
            let tip = p + d * (18.0 - back);
            tube(p, tip, 7.5, Color::new(0.27, 0.28, 0.24, 1.0));
            rrect(tip, 4.0, 12.0, angle, Color::new(0.16, 0.16, 0.15, 1.0));
            draw_circle(tip.x, tip.y, 2.4, BLACK);
            // Armoured dome with a hammer emblem.
            draw_circle(p.x, p.y, 10.0, Color::new(0.33, 0.34, 0.30, 1.0));
            draw_circle(p.x - 2.0, p.y - 2.5, 6.0, Color::new(0.42, 0.43, 0.38, 1.0));
            draw_circle_lines(p.x, p.y, 10.0, 1.0, Color::new(0.15, 0.15, 0.13, 1.0));
            let h0 = p - d * 3.0;
            let h1 = p + d * 3.0;
            draw_line(h0.x, h0.y, h1.x, h1.y, 1.6, accent);
            rrect(h1 + d * 0.5, 2.5, 7.0, angle, accent);
        }
        TowerKind::Tesla => {
            // Stacked coil rings seen from above, rising towards the viewer.
            for (r, lift, g) in [(11.0, 0.0, 0.22), (8.5, 1.5, 0.30), (6.2, 3.0, 0.40)] {
                let c = p - vec2(0.0, lift);
                draw_circle(c.x, c.y, r, Color::new(g * 0.8, g * 0.85, g * 1.1, 1.0));
                draw_circle_lines(c.x, c.y, r, 1.0, with_alpha(accent, 0.6));
            }
            let top = p - vec2(0.0, 4.5);
            let pulse = 0.5 + 0.5 * (time * 7.0 + p.x).sin();
            draw_circle(top.x, top.y, 10.0 + 3.0 * pulse, with_alpha(accent, 0.15));
            draw_circle(top.x, top.y, 4.2, mixc(accent, WHITE, 0.6 + 0.4 * pulse));
            // Small idle sparks.
            let tick = (time * 12.0) as i32;
            for k in 0..2 {
                let h = ((tick * 31 + k * 17 + p.x as i32) as f32 * 12.9898).sin() * 43758.545;
                let a = (h - h.floor()) * std::f32::consts::TAU;
                let mid = top + vec2(a.cos(), a.sin()) * 6.0 + vec2((a * 3.0).sin(), (a * 2.0).cos()) * 2.0;
                let end = top + vec2(a.cos(), a.sin()) * 11.0;
                draw_line(top.x, top.y, mid.x, mid.y, 1.0, with_alpha(WHITE, 0.8));
                draw_line(mid.x, mid.y, end.x, end.y, 1.0, with_alpha(accent, 0.8));
            }
        }
        TowerKind::Flame => {
            // Two fuel tanks behind, a nozzle in front with a small pilot flame.
            let back = recoil * 2.0;
            for s in [-1.0f32, 1.0] {
                let c = p - d * (4.0 + back) + n * 4.2 * s;
                draw_circle(c.x, c.y, 4.6, Color::new(0.45, 0.12, 0.06, 1.0));
                draw_circle(c.x - 1.2, c.y - 1.2, 2.2, Color::new(0.85, 0.35, 0.2, 1.0));
                draw_circle_lines(c.x, c.y, 4.6, 0.8, Color::new(0.15, 0.05, 0.02, 1.0));
            }
            rrect(p - d * back, 8.0, 7.0, angle, metal);
            let tip = p + d * (17.0 - back);
            tube(p, tip, 4.0, Color::new(0.22, 0.22, 0.24, 1.0));
            rrect(tip, 3.0, 6.0, angle, dark);
            let flick = 0.6 + 0.4 * (time * 23.0 + p.y).sin();
            let pf = tip + d * 3.0;
            draw_circle(pf.x, pf.y, 2.6 * flick + 1.0, Color::new(1.0, 0.55, 0.1, 0.7));
            draw_circle(pf.x, pf.y, 1.3, Color::new(0.6, 0.8, 1.0, 1.0));
        }
        TowerKind::Heal => {
            // A small turf-roofed hut with a glowing green healing rune and a soft aura.
            let pulse = 0.5 + 0.5 * (time * 2.5 + p.x).sin();
            draw_circle(p.x, p.y, 13.0 + 2.0 * pulse, with_alpha(accent, 0.12));
            let roof_l = Color::new(0.30, 0.45, 0.22, 1.0);
            let roof_d = Color::new(0.20, 0.32, 0.15, 1.0);
            draw_rectangle(p.x - 10.0, p.y - 8.0, 20.0, 16.0, Color::new(0.45, 0.30, 0.18, 1.0));
            draw_triangle(vec2(p.x - 11.0, p.y - 8.0), vec2(p.x + 11.0, p.y - 8.0), vec2(p.x, p.y - 1.0), roof_l);
            draw_triangle(vec2(p.x - 11.0, p.y + 8.0), vec2(p.x + 11.0, p.y + 8.0), vec2(p.x, p.y - 1.0), roof_d);
            draw_line(p.x - 11.0, p.y - 1.0, p.x + 11.0, p.y - 1.0, 1.2, Color::new(0.15, 0.22, 0.1, 1.0));
            // Green cross of light with a rune on top.
            let g = mixc(accent, WHITE, 0.3 * pulse);
            draw_rectangle(p.x - 1.6, p.y - 7.0, 3.2, 12.0, g);
            draw_rectangle(p.x - 6.0, p.y - 2.6, 12.0, 3.2, g);
            rune(4, vec2(p.x, p.y - 1.0), 6.0, 1.0, with_alpha(WHITE, 0.7));
            let _ = (d, n, recoil, charged, metal, dark);
        }
        TowerKind::Flak => {
            // Anti-air turret: round armoured mount, two long barrels, a spinning radar dish.
            let back = recoil * 3.0;
            draw_circle(p.x, p.y, 10.5, Color::new(0.30, 0.34, 0.28, 1.0));
            draw_circle(p.x - 2.0, p.y - 2.5, 6.5, Color::new(0.40, 0.45, 0.37, 1.0));
            draw_circle_lines(p.x, p.y, 10.5, 1.0, Color::new(0.14, 0.16, 0.12, 1.0));
            for s in [-1.0f32, 1.0] {
                let a = p + n * 3.2 * s;
                let e = a + d * (22.0 - back * if s > 0.0 { 1.0 } else { 0.4 });
                tube(a, e, 2.6, Color::new(0.24, 0.26, 0.22, 1.0));
                rrect(e - d * 2.0, 3.0, 4.2, angle, dark);
            }
            // Radar dish behind the guns, turning on its own.
            let ra = time * 3.0 + p.x * 0.1;
            let rc = p - d * 7.0;
            let rd = vec2(ra.cos(), ra.sin());
            draw_line(rc.x - rd.x * 5.0, rc.y - rd.y * 5.0, rc.x + rd.x * 5.0, rc.y + rd.y * 5.0, 2.5, Color::new(0.75, 0.8, 0.75, 1.0));
            draw_circle(rc.x, rc.y, 1.8, accent);
            // Upward-pointing chevron: this gun shoots into the sky.
            let up = p + vec2(0.0, -2.0);
            draw_line(up.x - 3.5, up.y + 2.0, up.x, up.y - 2.0, 1.5, accent);
            draw_line(up.x + 3.5, up.y + 2.0, up.x, up.y - 2.0, 1.5, accent);
        }
    }
    // Upgrade runes along the bottom edge.
    for i in 0..(level.saturating_sub(1)) {
        let a = std::f32::consts::FRAC_PI_2 + (i as f32 - 2.0) * 0.36;
        let q = p + vec2(a.cos(), a.sin()) * 20.0;
        draw_poly(q.x, q.y, 4, 2.6, 0.0, if level >= MAX_LEVEL { RUNE_GOLD } else { accent });
    }
    if level >= MAX_LEVEL {
        draw_circle_lines(p.x, p.y, 18.5, 1.5, with_alpha(RUNE_GOLD, 0.35 + 0.3 * pulse));
    }
}

/// A flying draugr (wraith): its shadow on the ground far below, then the body with
/// flapping bat wings, a skull head with glowing eyes and a tattered tail.
pub fn draw_flyer(z: &Zombie, o: Vec2) {
    let s = zspec(z.kind);
    let p = z.pos + o - vec2(0.0, 6.0); // drawn a little "up" from its ground position
    let r = s.radius * 1.5 * sc() * tier_size(z.tier);
    let d = z.dir;
    let n = vec2(-d.y, d.x);
    let t = get_time() as f32;
    let flap = (t * 5.0 + z.phase).sin(); // slow, heavy wing beats
    // Shadow on the ground, offset like the other shadows but further (it is high up).
    let sh = z.pos + o + vec2(12.0, 16.0);
    draw_circle(sh.x, sh.y, r * 0.9, Color::new(0.0, 0.0, 0.0, 0.25));
    for side in [-1.0f32, 1.0] {
        let tip = sh + n * side * r * (1.6 + 0.5 * flap);
        draw_triangle(sh, tip, sh - d * r * 0.6, Color::new(0.0, 0.0, 0.0, 0.2));
    }
    // Wings: two membranes with finger bones.
    let span = r * (2.0 + 0.7 * flap);
    let wing = Color::new(0.30, 0.10, 0.14, 0.95);
    let bone = Color::new(0.75, 0.72, 0.65, 1.0);
    for side in [-1.0f32, 1.0] {
        let root = p + n * side * r * 0.35;
        let tip = p + n * side * span + d * r * 0.3;
        let mid = p + n * side * span * 0.6 - d * r * (0.9 + 0.3 * flap);
        let back = p - d * r * 0.5 + n * side * r * 0.3;
        draw_triangle(root, tip, mid, wing);
        draw_triangle(root, mid, back, shade(wing, 0.8));
        draw_line(root.x, root.y, tip.x, tip.y, 1.5, bone);
        draw_line(root.x, root.y, mid.x, mid.y, 1.0, bone);
    }
    // Tattered tail.
    let tail = p - d * r * (1.5 + 0.2 * (t * 7.0 + z.phase).sin());
    draw_triangle(p + n * r * 0.3, p - n * r * 0.3, tail, Color::new(0.18, 0.08, 0.1, 1.0));
    // Body and skull.
    draw_circle(p.x, p.y, r * 0.55, Color::new(0.08, 0.06, 0.08, 1.0));
    draw_circle(p.x, p.y, r * 0.48, Color::new(0.25, 0.20, 0.26, 1.0));
    let head = p + d * r * 0.55;
    draw_circle(head.x, head.y, r * 0.38, Color::new(0.82, 0.80, 0.72, 1.0));
    for side in [-1.0f32, 1.0] {
        let e = head + d * r * 0.12 + n * side * r * 0.15;
        draw_circle(e.x, e.y, 2.6, with_alpha(Color::new(0.5, 1.0, 0.4, 1.0), 0.35));
        draw_circle(e.x, e.y, 1.0, Color::new(0.6, 1.0, 0.5, 1.0));
    }
    if z.hit_flash > 0.0 {
        draw_circle(p.x, p.y, r * 0.9, Color::new(1.0, 1.0, 1.0, 0.5 * (z.hit_flash / 0.12)));
    }
    if z.attacking {
        let pulse = 0.5 + 0.5 * (t * 8.0 + z.phase).sin();
        draw_circle_lines(p.x, p.y, r * 1.3, 1.5, Color::new(1.0, 0.2, 0.15, 0.4 + 0.5 * pulse));
    }
    if z.hp < z.max_hp {
        let w = r * 2.6;
        let y = p.y - r - 10.0;
        draw_rectangle(p.x - w / 2.0 - 1.0, y - 1.0, w + 2.0, 5.0, Color::new(0.0, 0.0, 0.0, 0.8));
        let k = (z.hp / z.max_hp).max(0.0);
        draw_rectangle(p.x - w / 2.0, y, w * k, 3.0, mixc(NEON_RED, Color::new(0.5, 1.0, 0.4, 1.0), k));
    }
}

/// A ghost wolf (varg), seen from above: long body, four running legs, snout and ears,
/// bushy tail, glowing eyes and a faint ghostly trail.
pub fn draw_wolf(z: &Zombie, o: Vec2) {
    let s = zspec(z.kind);
    let p = z.pos + o;
    let r = s.radius * 1.3 * sc() * tier_size(z.tier);
    let d = z.dir;
    let n = vec2(-d.y, d.x);
    let ang = d.to_angle();
    let t = get_time() as f32;
    let run = (z.phase * 1.6).sin();
    let fur = Color::new(0.32, 0.34, 0.38, 1.0);
    let dark = Color::new(0.16, 0.17, 0.20, 1.0);
    // Ghostly trail.
    for k in 1..4 {
        let q = p - d * (r * 1.2 * k as f32);
        draw_circle(q.x, q.y, r * (0.8 - 0.15 * k as f32), Color::new(0.5, 0.8, 1.0, 0.08));
    }
    draw_circle(p.x + 2.0, p.y + 3.0, r * 1.1, Color::new(0.0, 0.0, 0.0, 0.3));
    // Legs, moving in a gallop.
    for (fx, side, ph) in [(0.7f32, 1.0f32, 0.0f32), (0.7, -1.0, 3.14), (-0.7, 1.0, 3.14), (-0.7, -1.0, 0.0)] {
        let swing = (z.phase * 1.6 + ph).sin() * r * 0.45;
        let hip = p + d * (fx * r) + n * (side * r * 0.35);
        let foot = hip + d * swing + n * (side * r * 0.35);
        draw_line(hip.x, hip.y, foot.x, foot.y, (r * 0.22).max(1.5), dark);
    }
    // Tail.
    let tail_base = p - d * r * 1.0;
    let tail_tip = tail_base - d * r * 1.1 + n * (r * 0.4 * (t * 6.0 + z.phase).sin());
    draw_line(tail_base.x, tail_base.y, tail_tip.x, tail_tip.y, r * 0.45, fur);
    draw_circle(tail_tip.x, tail_tip.y, r * 0.25, Color::new(0.55, 0.58, 0.62, 1.0));
    // Body.
    rrect(p, r * 2.3, r * 1.15, ang, dark);
    rrect(p, r * 2.1, r * 0.95, ang, fur);
    rrect(p - n * r * 0.15, r * 1.7, r * 0.3, ang, Color::new(0.45, 0.47, 0.52, 1.0));
    // Head with snout and ears.
    let head = p + d * (r * 1.25 + run * 0.6);
    draw_circle(head.x, head.y, r * 0.55, fur);
    let snout = head + d * r * 0.55;
    draw_circle(snout.x, snout.y, r * 0.28, dark);
    for side in [-1.0f32, 1.0] {
        let ear = head - d * r * 0.25 + n * side * r * 0.35;
        draw_triangle(ear + n * side * r * 0.2, ear - n * side * r * 0.15, ear - d * r * 0.4, dark);
        let e = head + d * r * 0.2 + n * side * r * 0.22;
        draw_circle(e.x, e.y, 2.2, with_alpha(NEON, 0.35));
        draw_circle(e.x, e.y, 0.9, NEON);
    }
    if z.hit_flash > 0.0 && z.burn_t <= 0.0 {
        draw_circle(p.x, p.y, r * 1.1, Color::new(1.0, 1.0, 1.0, 0.5 * (z.hit_flash / 0.12)));
    }
    if z.burn_t > 0.0 {
        draw_circle(p.x, p.y, r * 1.3, Color::new(1.0, 0.4, 0.05, 0.25));
        let fl = p + vec2(0.0, -r * (1.0 + 0.4 * (t * 15.0).sin()));
        draw_triangle(p + vec2(-r * 0.4, 0.0), p + vec2(r * 0.4, 0.0), fl, Color::new(1.0, 0.6, 0.1, 0.9));
    }
    if z.attacking {
        let pulse = 0.5 + 0.5 * (t * 8.0 + z.phase).sin();
        draw_circle_lines(p.x, p.y, r * 1.5, 1.5, Color::new(1.0, 0.2, 0.15, 0.4 + 0.5 * pulse));
    }
    if z.hp < z.max_hp {
        let w = r * 2.6;
        let y = p.y - r - 8.0;
        draw_rectangle(p.x - w / 2.0 - 1.0, y - 1.0, w + 2.0, 5.0, Color::new(0.0, 0.0, 0.0, 0.8));
        let k = (z.hp / z.max_hp).max(0.0);
        draw_rectangle(p.x - w / 2.0, y, w * k, 3.0, mixc(NEON_RED, Color::new(0.3, 1.0, 0.6, 1.0), k));
    }
}

/// A grave ant: tiny three-part body, six scuttling legs, feelers and glowing amber eyes.
pub fn draw_ant(z: &Zombie, o: Vec2) {
    let p = z.pos + o;
    let r = zspec(z.kind).radius * 1.3 * sc() * tier_size(z.tier);
    let d = z.dir;
    let n = vec2(-d.y, d.x);
    let leg = (z.phase * 3.0).sin();
    let body = Color::new(0.30, 0.10, 0.08, 1.0);
    draw_circle(p.x + 1.0, p.y + 1.5, r, Color::new(0.0, 0.0, 0.0, 0.3));
    for (fx, ph) in [(0.5f32, 0.0f32), (0.0, 3.1), (-0.5, 0.0)] {
        for side in [-1.0f32, 1.0] {
            let hip = p + d * (fx * r);
            let foot = hip + n * side * r * 1.1 + d * (leg * side * if ph > 0.0 { -1.0 } else { 1.0 } * r * 0.4);
            draw_line(hip.x, hip.y, foot.x, foot.y, 0.9, Color::new(0.12, 0.05, 0.04, 1.0));
        }
    }
    let abdomen = p - d * r * 0.7;
    let head = p + d * r * 0.75;
    draw_circle(abdomen.x, abdomen.y, r * 0.65, body);
    draw_circle(p.x, p.y, r * 0.38, body);
    draw_circle(head.x, head.y, r * 0.45, Color::new(0.38, 0.13, 0.1, 1.0));
    for side in [-1.0f32, 1.0] {
        let a = head + d * r * 0.3;
        let tip = a + d * r * 0.6 + n * side * r * 0.5;
        draw_line(a.x, a.y, tip.x, tip.y, 0.7, Color::new(0.2, 0.08, 0.06, 1.0));
        let e = head + d * r * 0.15 + n * side * r * 0.2;
        draw_circle(e.x, e.y, 0.9, Color::new(1.0, 0.75, 0.2, 1.0));
    }
    if z.burn_t > 0.0 {
        let t = get_time() as f32;
        let fl = p + vec2(0.0, -r * (1.4 + 0.4 * (t * 18.0 + z.phase).sin()));
        draw_triangle(p + vec2(-r * 0.5, 0.0), p + vec2(r * 0.5, 0.0), fl, Color::new(1.0, 0.6, 0.1, 0.9));
    }
    if z.attacking {
        draw_circle_lines(p.x, p.y, r * 1.4, 1.0, Color::new(1.0, 0.2, 0.15, 0.7));
    }
}

/// An iron draugr: bulky body in riveted steel plates, a full iron helmet with a visor slit,
/// heavy gauntlets; blue sparks when lightning hits it.
pub fn draw_iron(z: &Zombie, o: Vec2) {
    let p = z.pos + o;
    let r = zspec(z.kind).radius * sc() * tier_size(z.tier);
    let d = z.dir;
    let n = vec2(-d.y, d.x);
    let ang = d.to_angle();
    let step = z.phase.sin();
    let steel = Color::new(0.55, 0.58, 0.62, 1.0);
    let dark = Color::new(0.22, 0.24, 0.27, 1.0);
    draw_circle(p.x + 2.0, p.y + 3.0, r * 1.1, Color::new(0.0, 0.0, 0.0, 0.35));
    for side in [-1.0f32, 1.0] {
        let f = p + n * (r * 0.4 * side) + d * (step * side * r * 0.35);
        draw_circle(f.x, f.y, r * 0.32, dark);
    }
    for side in [-1.0f32, 1.0] {
        let sh = p + n * (r * 0.9 * side);
        let hand = sh + d * (r * 1.1 + step * side * 1.5);
        draw_line(sh.x, sh.y, hand.x, hand.y, r * 0.42, dark);
        draw_circle(hand.x, hand.y, r * 0.3, steel);
    }
    rrect(p, r * 1.2, r * 2.3, ang, Color::new(0.08, 0.08, 0.09, 1.0));
    rrect(p, r * 1.0, r * 2.1, ang, steel);
    rrect(p - d * r * 0.1, r * 0.25, r * 2.0, ang, Color::new(0.75, 0.78, 0.82, 1.0));
    for k in [-0.7f32, 0.0, 0.7] {
        let q = p + n * (k * r) + d * r * 0.3;
        draw_circle(q.x, q.y, 1.1, dark);
    }
    let head = p + d * (r * 0.2);
    draw_circle(head.x, head.y, r * 0.55, Color::new(0.42, 0.45, 0.5, 1.0));
    draw_circle(head.x - 1.0, head.y - 1.5, r * 0.3, Color::new(0.78, 0.8, 0.85, 1.0));
    let v0 = head + d * r * 0.3 - n * r * 0.3;
    let v1 = head + d * r * 0.3 + n * r * 0.3;
    draw_line(v0.x, v0.y, v1.x, v1.y, 2.0, Color::new(0.05, 0.05, 0.05, 1.0));
    draw_line(v0.x, v0.y, v1.x, v1.y, 0.8, NEON_RED);
    if z.hit_flash > 0.0 {
        // Lightning crackles over the metal.
        let t = get_time() as f32;
        for k in 0..3 {
            let a = t * 40.0 + k as f32 * 2.1;
            let s0 = p + vec2(a.cos(), a.sin()) * r * 0.4;
            let s1 = p + vec2((a + 0.6).cos(), (a + 0.6).sin()) * r * 1.2;
            draw_line(s0.x, s0.y, s1.x, s1.y, 1.2, Color::new(0.7, 0.8, 1.0, 1.0));
        }
    }
    if z.attacking {
        let pulse = 0.5 + 0.5 * (get_time() as f32 * 8.0 + z.phase).sin();
        draw_circle_lines(p.x, p.y, r * 1.35, 1.5, Color::new(1.0, 0.2, 0.15, 0.4 + 0.5 * pulse));
    }
    if z.hp < z.max_hp {
        let w = r * 2.6;
        let y = p.y - r - 8.0;
        draw_rectangle(p.x - w / 2.0 - 1.0, y - 1.0, w + 2.0, 5.0, Color::new(0.0, 0.0, 0.0, 0.8));
        let k = (z.hp / z.max_hp).max(0.0);
        draw_rectangle(p.x - w / 2.0, y, w * k, 3.0, Color::new(0.5, 0.6, 1.0, 1.0));
    }
}

/// Bronze, silver and gold for escalation I, II, III.
pub fn tier_color(tier: u8) -> Color {
    match tier {
        1 => Color::new(0.85, 0.55, 0.3, 1.0),
        2 => Color::new(0.8, 0.85, 0.9, 1.0),
        _ => Color::new(1.0, 0.82, 0.25, 1.0),
    }
}

/// Draw any draugr; escalated ones get a glowing aura underneath and 1-3 chevrons above.
pub fn draw_draugr(z: &Zombie, o: Vec2) {
    let tier = z.tier.min(3);
    let lift = if z.flying { 6.0 } else { 0.0 };
    let p = z.pos + o - vec2(0.0, lift);
    let r = z.radius() * sc();
    if tier > 0 {
        let c = tier_color(tier);
        let pulse = 0.5 + 0.5 * (get_time() as f32 * 3.0 + z.phase).sin();
        draw_circle(p.x, p.y, r * 1.6, with_alpha(c, 0.10 + 0.06 * pulse));
        draw_circle_lines(p.x, p.y, r * 1.45, 1.2, with_alpha(c, 0.5));
    }
    draw_draugr_body(z, o);
    if tier > 0 {
        let c = tier_color(tier);
        let top = p - vec2(0.0, r * (if z.flying { 2.0 } else { 1.4 }) + 12.0);
        for i in 0..tier {
            let y = top.y - i as f32 * 3.5;
            draw_line(top.x - 4.5, y + 2.5, top.x, y, 1.8, c);
            draw_line(top.x + 4.5, y + 2.5, top.x, y, 1.8, c);
        }
    }
}

fn draw_draugr_body(z: &Zombie, o: Vec2) {
    if z.flying {
        return draw_flyer(z, o);
    }
    match z.kind {
        ZKind::Wolf => return draw_wolf(z, o),
        ZKind::Ant => return draw_ant(z, o),
        ZKind::Iron => return draw_iron(z, o),
        _ => {}
    }
    let s = zspec(z.kind);
    let p = z.pos + o;
    let r = s.radius * sc() * tier_size(z.tier);
    let d = z.dir;
    let n = vec2(-d.y, d.x);
    let ang = d.to_angle();
    let step = z.phase.sin();
    let skin = Color::new(0.46, 0.55, 0.44, 1.0);
    let (cloth, width) = match z.kind {
        ZKind::Walker => (Color::new(0.30, 0.26, 0.21, 1.0), 2.0),
        ZKind::Runner => (Color::new(0.22, 0.26, 0.30, 1.0), 1.6),
        ZKind::Brute => (Color::new(0.33, 0.33, 0.35, 1.0), 2.3),
        ZKind::Boss => (Color::new(0.16, 0.14, 0.17, 1.0), 2.3),
        ZKind::Flyer | ZKind::Wolf | ZKind::Ant | ZKind::Iron => (Color::new(0.2, 0.18, 0.22, 1.0), 1.6),
    };
    draw_circle(p.x + 2.0, p.y + 3.0, r * 1.05, Color::new(0.0, 0.0, 0.0, 0.35));
    if z.kind == ZKind::Boss {
        // The jarl's cape.
        let a = p + n * r * 1.05;
        let b = p - n * r * 1.05;
        draw_triangle(a, b, p - d * r * (1.9 + 0.15 * step), Color::new(0.45, 0.06, 0.08, 1.0));
        draw_triangle(a, b, p - d * r * 0.2, Color::new(0.35, 0.05, 0.06, 1.0));
    }
    // Legs, stepping.
    for side in [-1.0f32, 1.0] {
        let f = p + n * (r * 0.38 * side) + d * (step * side * r * 0.45);
        draw_circle(f.x, f.y, r * 0.3, Color::new(0.13, 0.12, 0.10, 1.0));
    }
    // Arms reaching forward.
    for side in [-1.0f32, 1.0] {
        let sh = p + n * (r * 0.85 * side);
        let hand = sh + d * (r * 1.25 + step * side * 1.5) - n * (side * r * 0.15);
        draw_line(sh.x, sh.y, hand.x, hand.y, (r * 0.34).max(2.0), shade(cloth, 0.85));
        draw_circle(hand.x, hand.y, (r * 0.2).max(1.4), skin);
    }
    // Torso.
    let _ = ang;
    let sw = r * width * 0.28;
    for (q, rad) in [(p, r * 0.62), (p + n * sw, r * 0.46), (p - n * sw, r * 0.46)] {
        draw_circle(q.x, q.y, rad + 1.2, Color::new(0.05, 0.05, 0.04, 1.0));
    }
    for (q, rad) in [(p, r * 0.62), (p + n * sw, r * 0.46), (p - n * sw, r * 0.46)] {
        draw_circle(q.x, q.y, rad, cloth);
    }
    // Light from the top-left.
    draw_circle(p.x - r * 0.15, p.y - r * 0.2, r * 0.3, shade(cloth, 1.3));
    if z.kind == ZKind::Brute || z.kind == ZKind::Boss {
        for k in -1..=1 {
            let q = p + n * (k as f32 * r * 0.5) - d * r * 0.1;
            draw_circle(q.x, q.y, 0.9, Color::new(0.6, 0.62, 0.65, 0.8));
        }
    }
    // Round shield on the left arm.
    if z.kind == ZKind::Brute {
        let c = p - n * (r * 1.05) + d * (r * 0.45);
        draw_circle(c.x, c.y, r * 0.78, Color::new(0.55, 0.56, 0.58, 1.0));
        draw_circle(c.x, c.y, r * 0.68, Color::new(0.42, 0.27, 0.14, 1.0));
        draw_line(c.x - n.x * r * 0.6, c.y - n.y * r * 0.6, c.x + n.x * r * 0.6, c.y + n.y * r * 0.6, 1.0, Color::new(0.3, 0.18, 0.1, 1.0));
        draw_circle(c.x, c.y, r * 0.2, Color::new(0.7, 0.7, 0.72, 1.0));
    }
    // Head (helmet for brutes and the jarl).
    let head = p + d * (r * 0.15);
    let hr = r * 0.48;
    match z.kind {
        ZKind::Brute | ZKind::Boss => {
            let metal = if z.kind == ZKind::Boss { Color::new(0.62, 0.52, 0.28, 1.0) } else { Color::new(0.48, 0.50, 0.53, 1.0) };
            draw_circle(head.x, head.y, hr * 1.08, metal);
            draw_circle(head.x - 1.0, head.y - 1.0, hr * 0.55, shade(metal, 1.35));
            let ng = head + d * hr * 1.1;
            draw_line(head.x, head.y, ng.x, ng.y, 1.5, shade(metal, 0.7));
            if z.kind == ZKind::Boss {
                for side in [-1.0f32, 1.0] {
                    let bp = head + n * hr * 0.9 * side;
                    let tip = bp + n * r * 0.5 * side - d * r * 0.25;
                    draw_line(bp.x, bp.y, tip.x, tip.y, 2.0, Color::new(0.85, 0.8, 0.7, 1.0));
                }
            }
        }
        _ => {
            draw_circle(head.x, head.y, hr + 1.0, Color::new(0.05, 0.05, 0.04, 1.0));
            draw_circle(head.x, head.y, hr, skin);
            // Ragged hair at the back of the head.
            draw_circle(head.x - d.x * hr * 0.5, head.y - d.y * hr * 0.5, hr * 0.55, Color::new(0.22, 0.2, 0.16, 1.0));
        }
    }
    // Glowing eyes.
    let eye_c = if z.kind == ZKind::Boss { NEON_RED } else { NEON };
    for side in [-1.0f32, 1.0] {
        let e = head + d * (hr * 0.7) + n * (hr * 0.4 * side);
        draw_circle(e.x, e.y, 2.4, with_alpha(eye_c, 0.3));
        draw_circle(e.x, e.y, 0.9, eye_c);
    }
    if z.hit_flash > 0.0 && z.burn_t <= 0.0 {
        draw_circle(p.x, p.y, r * 1.1, Color::new(1.0, 1.0, 1.0, 0.55 * (z.hit_flash / 0.12)));
    }
    // Little flames dancing on a burning draugr.
    if z.burn_t > 0.0 {
        let t = get_time() as f32;
        let strength = (z.burn_t / 1.0).min(1.0);
        for k in 0..4 {
            let a = k as f32 * 1.7 + z.phase;
            let base_p = p + vec2(a.cos(), a.sin()) * r * 0.55;
            let flick = 0.6 + 0.4 * (t * 17.0 + k as f32 * 2.3 + z.phase).sin();
            let h = r * (0.7 + 0.5 * flick) * strength.max(0.4);
            let w = r * 0.28;
            // Flames lean up the screen, like rising heat.
            draw_triangle(base_p + vec2(-w, 0.0), base_p + vec2(w, 0.0), base_p + vec2(0.0, -h), Color::new(1.0, 0.45, 0.05, 0.9));
            draw_triangle(base_p + vec2(-w * 0.5, 0.0), base_p + vec2(w * 0.5, 0.0), base_p + vec2(0.0, -h * 0.6), Color::new(1.0, 0.9, 0.4, 0.95));
        }
        draw_circle(p.x, p.y, r * 1.3, Color::new(1.0, 0.4, 0.05, 0.12));
    }
    // A draugr at the longhouse: red claw marks pulse.
    if z.attacking {
        let pulse = 0.5 + 0.5 * (get_time() as f32 * 8.0 + z.phase).sin();
        draw_circle_lines(p.x, p.y, r * 1.35, 1.5, Color::new(1.0, 0.2, 0.15, 0.4 + 0.5 * pulse));
    }
    if z.hp < z.max_hp {
        let w = r * 2.6;
        let y = p.y - r - 8.0;
        draw_rectangle(p.x - w / 2.0 - 1.0, y - 1.0, w + 2.0, 5.0, Color::new(0.0, 0.0, 0.0, 0.8));
        let k = (z.hp / z.max_hp).max(0.0);
        draw_rectangle(p.x - w / 2.0, y, w * k, 3.0, mixc(NEON_RED, Color::new(0.3, 1.0, 0.6, 1.0), k));
    }
}
