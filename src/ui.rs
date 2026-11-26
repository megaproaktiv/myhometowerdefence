//! Drawing helpers shared by every screen, in a "future / techno / Viking" style:
//! fonts, neon colours, runes. All shapes are drawn by the program (no image files).

use macroquad::prelude::*;
use std::cell::RefCell;

thread_local! {
    static FONT: RefCell<Option<Font>> = const { RefCell::new(None) };
}

pub const NEON: Color = Color::new(0.25, 0.85, 1.0, 1.0);
pub const NEON_RED: Color = Color::new(1.0, 0.25, 0.2, 1.0);
pub const RUNE_GOLD: Color = Color::new(1.0, 0.8, 0.3, 1.0);
pub const PANEL_BG: Color = Color::new(0.04, 0.06, 0.08, 1.0);

pub fn text(s: &str, x: f32, y: f32, size: u16, c: Color) {
    FONT.with(|f| {
        let f = f.borrow();
        draw_text_ex(s, x, y, TextParams { font: f.as_ref(), font_size: size, color: c, ..Default::default() });
    });
}

pub fn text_rot(s: &str, x: f32, y: f32, size: u16, rot: f32, c: Color) {
    FONT.with(|f| {
        let f = f.borrow();
        draw_text_ex(s, x, y, TextParams { font: f.as_ref(), font_size: size, color: c, rotation: rot, ..Default::default() });
    });
}

pub fn text_w(s: &str, size: u16) -> f32 {
    FONT.with(|f| measure_text(s, f.borrow().as_ref(), size, 1.0).width)
}

pub fn text_c(s: &str, cx: f32, y: f32, size: u16, c: Color) {
    text(s, cx - text_w(s, size) / 2.0, y, size, c);
}

/// Text with a soft neon glow behind it.
pub fn glow_text_c(s: &str, cx: f32, y: f32, size: u16, c: Color) {
    let x = cx - text_w(s, size) / 2.0;
    for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)] {
        text(s, x + dx, y + dy, size, with_alpha(c, 0.18));
    }
    text(s, x, y, size, c);
}

pub fn fit(s: &str, size: u16, max_w: f32) -> String {
    if text_w(s, size) <= max_w {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while !out.is_empty() && text_w(&format!("{out}…"), size) > max_w {
        out.pop();
    }
    format!("{out}…")
}

/// Score with spaces between thousands: 12 345.
pub fn points(v: i64) -> String {
    let s = v.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    if v < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Use a system font so street names with ä, ö, ü, ß, é… show correctly.
pub fn load_font() {
    let candidates = [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
        "/System/Library/Fonts/Supplemental/Verdana.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
    ];
    for c in candidates {
        if let Ok(bytes) = std::fs::read(c) {
            if let Ok(f) = load_ttf_font_from_bytes(&bytes) {
                FONT.with(|cell| *cell.borrow_mut() = Some(f));
                return;
            }
        }
    }
}

pub fn shade(c: Color, k: f32) -> Color {
    Color::new((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), c.a)
}
pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}
pub fn mixc(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

/// Rectangle centred on `c`, `len` long along `angle`, `wid` wide.
pub fn rrect(c: Vec2, len: f32, wid: f32, angle: f32, color: Color) {
    draw_rectangle_ex(c.x, c.y, len, wid, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: angle, color });
}

/// Thick line with a thin highlight along it (looks like a metal tube).
pub fn tube(a: Vec2, b: Vec2, w: f32, base: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, base);
    let n = (b - a).normalize_or_zero();
    let off = vec2(-n.y, n.x) * (-w * 0.22);
    draw_line(a.x + off.x, a.y + off.y, b.x + off.x, b.y + off.y, (w * 0.3).max(0.8), shade(base, 1.9));
}

/// Elder-futhark style runes, drawn as strokes in a unit box (-0.5..0.5).
const RUNES: [&[(f32, f32, f32, f32)]; 8] = [
    &[(0.0, -0.5, 0.0, 0.5), (0.0, -0.15, 0.32, -0.45), (0.0, 0.1, 0.32, -0.2)],
    &[(-0.25, 0.5, -0.25, -0.5), (-0.25, -0.5, 0.25, -0.2), (0.25, -0.2, 0.25, 0.5)],
    &[(-0.2, -0.5, -0.2, 0.5), (-0.2, -0.25, 0.22, 0.0), (0.22, 0.0, -0.2, 0.25)],
    &[(-0.2, -0.5, -0.2, 0.5), (-0.2, -0.5, 0.2, -0.25), (0.2, -0.25, -0.2, 0.0), (-0.2, 0.0, 0.25, 0.5)],
    &[(0.0, -0.5, 0.0, 0.5), (0.0, -0.05, -0.3, -0.45), (0.0, -0.05, 0.3, -0.45)],
    &[(0.0, -0.5, 0.0, 0.5), (0.0, -0.5, -0.3, -0.2), (0.0, -0.5, 0.3, -0.2)],
    &[(0.0, -0.5, 0.3, -0.15), (0.3, -0.15, -0.3, 0.5), (0.0, -0.5, -0.3, -0.15), (-0.3, -0.15, 0.3, 0.5)],
    &[(-0.25, -0.5, -0.25, 0.5), (0.25, -0.5, 0.25, 0.5), (-0.25, -0.5, 0.25, -0.1), (0.25, -0.5, -0.25, -0.1)],
];

pub fn rune(i: usize, c: Vec2, size: f32, th: f32, color: Color) {
    for &(x1, y1, x2, y2) in RUNES[i % RUNES.len()] {
        draw_line(c.x + x1 * size, c.y + y1 * size, c.x + x2 * size, c.y + y2 * size, th, color);
    }
}

/// A row of glowing runes.
pub fn rune_row(x: f32, y: f32, count: usize, size: f32, color: Color, seed: usize) {
    for i in 0..count {
        let c = vec2(x + i as f32 * size * 1.1, y);
        rune((i * 5 + seed) % 8, c, size, 3.0, with_alpha(color, 0.18));
        rune((i * 5 + seed) % 8, c, size, 1.3, color);
    }
}
