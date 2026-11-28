//! Help screen (H or the Help button) with two tabs:
//! 1. every kind of draugr / beast with all its numbers and what can hurt it,
//! 2. everything you can build (guns, healing hut, new block) with all its numbers.

use crate::game::*;
use crate::sprites::{draw_draugr, draw_gun};
use crate::ui::*;
use crate::{Action, App, WIN_H, WIN_W};
use macroquad::prelude::*;

fn sample_zombie(kind: ZKind, pos: Vec2, t: f32) -> Zombie {
    Zombie {
        kind,
        path: 0,
        dist: 0.0,
        hp: 1.0,
        max_hp: 1.0,
        speed: zspec(kind).speed,
        pos,
        dir: vec2(1.0, 0.0),
        alive: true,
        phase: t * zspec(kind).speed * 0.25,
        side: 0.0,
        hit_flash: 0.0,
        burn_t: 0.0,
        burn_dps: 0.0,
        burn_src: usize::MAX,
        attacking: false,
        base_pos: Vec2::ZERO,
        flying: kind == ZKind::Flyer,
        fly_from: Vec2::ZERO,
        fly_len: 0.0,
        own_path: None,
        wave: 0,
        tier: 0,
    }
}

/// "every weapon" or the names of the guns that can hurt this kind.
pub fn hurt_by(z: ZKind) -> String {
    let guns: Vec<TowerKind> = ALL_KINDS.iter().copied().filter(|k| *k != TowerKind::Heal).collect();
    let can: Vec<&str> = guns.iter().filter(|k| can_hurt(**k, z)).map(|k| base(*k).name).collect();
    if can.len() == guns.len() {
        "every weapon".to_string()
    } else {
        format!("ONLY {}", can.join(", "))
    }
}

/// Which kinds of draugr this gun can hurt.
fn targets_of(k: TowerKind) -> String {
    if k == TowerKind::Heal {
        return "no weapon".to_string();
    }
    let mut yes = vec!["ground draugr"];
    let mut no = Vec::new();
    for (z, name) in [(ZKind::Flyer, "flyers"), (ZKind::Ant, "ants"), (ZKind::Iron, "iron draugr")] {
        if can_hurt(k, z) {
            yes.push(name);
        } else {
            no.push(name);
        }
    }
    let mut s = yes.join(", ").to_uppercase().replacen("GROUND DRAUGR", "ground draugr", 1);
    if !no.is_empty() {
        s += &format!("  ·  not: {}", no.join(", "));
    }
    s
}

impl App {
    pub fn draw_help(&self, click: bool) -> Vec<Action> {
        let mut acts = Vec::new();
        let tab = self.help.unwrap_or(0);
        self.help_seen.set(self.help_seen.get() | (1 << tab));
        draw_rectangle(0.0, 0.0, WIN_W, WIN_H, Color::new(0.0, 0.0, 0.0, 0.6));
        let panel = Rect::new(30.0, 30.0, WIN_W - 60.0, WIN_H - 60.0);
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, Color::new(0.03, 0.05, 0.07, 0.98));
        draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 2.0, with_alpha(NEON, 0.8));
        glow_text_c("HELP", panel.x + 70.0, panel.y + 36.0, 28, NEON);
        let tabs = ["Draugr & beasts", "Guns & buildings"];
        for (i, name) in tabs.iter().enumerate() {
            let r = Rect::new(panel.x + 150.0 + i as f32 * 240.0, panel.y + 12.0, 230.0, 36.0);
            let accent = if tab == i as u8 { RUNE_GOLD } else { Color::new(0.5, 0.6, 0.7, 1.0) };
            if self.button(r, name, true, accent, click) {
                acts.push(Action::HelpTab(i as u8));
            }
            if tab == i as u8 {
                draw_rectangle(r.x, r.y + r.h + 2.0, r.w, 3.0, RUNE_GOLD);
            }
        }
        if self.button(Rect::new(panel.x + panel.w - 180.0, panel.y + 12.0, 160.0, 36.0), "Close  [H / Esc]", true, NEON_RED, click) {
            acts.push(Action::Help);
        }
        let t = self.time;
        let box_w = (panel.w - 30.0) / 2.0;
        let box_h = 160.0;
        let cell = |i: usize| Rect::new(panel.x + 10.0 + (i % 2) as f32 * (box_w + 10.0), panel.y + 62.0 + (i / 2) as f32 * (box_h + 8.0), box_w, box_h);
        let dim = Color::new(0.72, 0.78, 0.82, 1.0);
        if tab == 0 {
            for (i, z) in ALL_ZKINDS.iter().enumerate() {
                let r = cell(i);
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.08, 0.10, 1.0));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, with_alpha(NEON, 0.3));
                // Picture on grass.
                draw_rectangle(r.x + 8.0, r.y + 8.0, 110.0, r.h - 16.0, crate::scene::GRASS);
                let zc = sample_zombie(*z, vec2(r.x + 63.0, r.y + r.h / 2.0 + 6.0), t);
                // Show the creature big enough to see its details.
                let big = match z {
                    ZKind::Boss => 1.6,
                    ZKind::Flyer => 1.5,
                    ZKind::Ant => 4.0,
                    ZKind::Wolf => 1.6,
                    _ => 2.5,
                };
                crate::sprites::set_scale(big);
                draw_draugr(&zc, Vec2::ZERO);
                crate::sprites::set_scale(1.0);
                let s = zspec(*z);
                let (name, desc, appears) = zinfo(*z);
                let x = r.x + 132.0;
                text(name, x, r.y + 26.0, 20, WHITE);
                text(desc, x, r.y + 48.0, 14, dim);
                text(&format!("Health {:.0}   ·   Speed {:.0} px/s   ·   Size {:.1} px", s.hp, s.speed, s.radius), x, r.y + 72.0, 14, WHITE);
                text(&format!("Reward ${}   ·   {} points × map level", s.reward, kill_points(*z, 1)), x, r.y + 92.0, 14, RUNE_GOLD);
                text(&format!("At the longhouse kills ≈{:.1} people per second", kill_rate(s.radius, s.speed)), x, r.y + 112.0, 14, Color::new(1.0, 0.55, 0.45, 1.0));
                let extra = match z {
                    ZKind::Ant => format!(" · comes in dozens ({})", ANT_DOZEN),
                    ZKind::Flyer => " · flies over the roofs".to_string(),
                    ZKind::Wolf => " · runs off the streets".to_string(),
                    _ => String::new(),
                };
                text(&fit(&format!("Appears: {appears}{extra}"), 14, r.w - 140.0), x, r.y + 132.0, 14, dim);
                let hb = hurt_by(*z);
                let hc = if hb.starts_with("ONLY") { Color::new(1.0, 0.75, 0.3, 1.0) } else { Color::new(0.5, 1.0, 0.7, 1.0) };
                text(&fit(&format!("Hurt by: {hb}"), 14, r.w - 140.0), x, r.y + 151.0, 14, hc);
            }
            text_c(
                "Escalations (map 3+): I / II / III = size ×1.25/1.5/1.75 · health ×1.6/2.2/2.8 · reward ×1.5/2/2.5 · same speed.   Health also ×1.12 per wave, +25 %/map.",
                WIN_W / 2.0,
                panel.y + panel.h - 10.0,
                13,
                GRAY,
            );
        } else {
            for (i, k) in ALL_KINDS.iter().enumerate() {
                let r = cell(i);
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.08, 0.10, 1.0));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, with_alpha(base(*k).color, 0.4));
                draw_rectangle(r.x + 8.0, r.y + 8.0, 110.0, r.h - 16.0, crate::scene::GRASS);
                draw_gun(*k, vec2(r.x + 63.0, r.y + r.h / 2.0), t * 0.7, 1, 0.0, true, t);
                let b = base(*k);
                let s1 = stats(*k, 1);
                let s6 = stats(*k, MAX_LEVEL);
                let x = r.x + 132.0;
                text(&format!("{}  [{}]", b.name, i + 1), x, r.y + 26.0, 20, b.color);
                text(&format!("${}", b.cost), r.x + r.w - 70.0, r.y + 26.0, 20, RUNE_GOLD);
                text(b.blurb, x, r.y + 48.0, 14, dim);
                if *k == TowerKind::Heal {
                    text(&format!("Revives 1 person every {:.0} s (level 1) … {:.0} s (level 6)", heal_interval(1), heal_interval(MAX_LEVEL)), x, r.y + 72.0, 14, WHITE);
                    text("A full longhouse overcrowds: then it costs a person each time", x, r.y + 92.0, 14, Color::new(1.0, 0.6, 0.2, 1.0));
                    text("until you sell it or build a new block.", x, r.y + 112.0, 14, Color::new(1.0, 0.6, 0.2, 1.0));
                } else {
                    text(&format!("Damage {:.0} → {:.0}   ·   {:.2} → {:.2} shots/s", s1.dmg, s6.dmg, s1.rate, s6.rate), x, r.y + 72.0, 14, WHITE);
                    let special = if s1.splash > 0.0 {
                        format!("Blast {:.0} → {:.0} px", s1.splash, s6.splash)
                    } else if s1.chain > 0 {
                        format!("Lightning hits {} → {} draugr", s1.chain, s6.chain)
                    } else if s1.burn > 0.0 {
                        format!("Burns {:.0} → {:.0} dmg/s for {:.1} → {:.1} s", s1.burn, s6.burn, s1.burn_time, s6.burn_time)
                    } else {
                        format!("{:.0} → {:.0} damage per second", s1.dmg * s1.rate, s6.dmg * s6.rate)
                    };
                    text(&format!("Range {:.0} → {:.0} px   ·   {special}", s1.range, s6.range), x, r.y + 92.0, 14, WHITE);
                    text(&fit(&format!("Hits: {}", targets_of(*k)), 14, r.w - 140.0), x, r.y + 112.0, 14, Color::new(0.5, 1.0, 0.7, 1.0));
                }
                let costs: Vec<String> = (1..MAX_LEVEL).map(|l| format!("${}", upgrade_cost(*k, l))).collect();
                text(&fit(&format!("5 upgrades: {} · takes 3 → 10 s each", costs.join(" ")), 13, r.w - 140.0), x, r.y + 140.0, 13, dim);
            }
            // The extra block for the longhouse.
            let r = cell(ALL_KINDS.len());
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.06, 0.08, 0.10, 1.0));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, with_alpha(RUNE_GOLD, 0.4));
            draw_rectangle(r.x + 8.0, r.y + 8.0, 110.0, r.h - 16.0, crate::scene::GRASS);
            rrect(vec2(r.x + 63.0, r.y + r.h / 2.0), 44.0, 22.0, 0.0, Color::new(0.45, 0.30, 0.17, 1.0));
            rrect(vec2(r.x + 63.0, r.y + r.h / 2.0), 44.0, 3.0, 0.0, RUNE_GOLD);
            let x = r.x + 132.0;
            text("New longhouse block  [B]", x, r.y + 26.0, 20, RUNE_GOLD);
            text("Click the longhouse or press B.", x, r.y + 48.0, 14, dim);
            text(&format!("Room for {} more people · takes {:.0} s", BLOCK_CAPACITY, BLOCK_TIME), x, r.y + 72.0, 14, WHITE);
            text(&format!("Costs ${} for the first, +$50 for each next one", block_cost(0)), x, r.y + 92.0, 14, WHITE);
            text("Ends overcrowding from healing huts.", x, r.y + 112.0, 14, Color::new(0.5, 1.0, 0.7, 1.0));
        }
        if is_key_pressed(KeyCode::Escape) {
            acts.push(Action::Help);
        }
        acts
    }
}

/// A short tip for fighting each kind (first-sight card).
fn tip(z: ZKind) -> &'static str {
    match z {
        ZKind::Walker => "Build guns next to the red routes to stop them before the longhouse.",
        ZKind::Runner => "Fast: the Gatling and the Tesla Spire react quickly enough.",
        ZKind::Brute => "Tough: Railgun and Howitzer blasts wear it down.",
        ZKind::Boss => "Huge health: focus all your fire and upgrade your guns.",
        ZKind::Flyer => "Ignores the streets. Only the Heimdall Flak [6] can shoot it down!",
        ZKind::Wolf => "Runs off the roads and attacks from another side - guard the longhouse all round.",
        ZKind::Ant => "A dozen at once. Only the Surtr Flamethrower [5] can burn them!",
        ZKind::Iron => "Bullets and fire bounce off. Only Odin's Tesla Spire [4] hurts it!",
    }
}

/// How big to draw each kind on a card.
fn card_scale(z: ZKind) -> f32 {
    match z {
        ZKind::Boss => 2.2,
        ZKind::Flyer => 2.0,
        ZKind::Ant => 5.0,
        ZKind::Wolf => 2.2,
        _ => 3.2,
    }
}

impl App {
    /// "First sight" card: shown (and the game paused) the first time a kind appears in a run.
    pub fn draw_first_sight(&self, z: ZKind, click: bool) -> Vec<Action> {
        let mut acts = Vec::new();
        let t = self.time;
        draw_rectangle(0.0, 0.0, WIN_W, WIN_H, Color::new(0.0, 0.0, 0.0, 0.45));
        let r = Rect::new(WIN_W / 2.0 - 360.0, 170.0, 720.0, 380.0);
        let special = is_special(z);
        let accent = if special { RUNE_GOLD } else { NEON };
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.03, 0.05, 0.07, 0.98));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.5, accent);
        rune_row(r.x + 20.0, r.y + 18.0, 30, 11.0, with_alpha(accent, 0.5), 2);
        let (name, desc, appears) = zinfo(z);
        glow_text_c(&format!("New enemy: {name}"), r.x + r.w / 2.0, r.y + 62.0, 30, accent);
        // Big picture on grass.
        let pic = Rect::new(r.x + 24.0, r.y + 86.0, 200.0, 200.0);
        draw_rectangle(pic.x, pic.y, pic.w, pic.h, crate::scene::GRASS);
        draw_rectangle_lines(pic.x, pic.y, pic.w, pic.h, 1.0, with_alpha(accent, 0.5));
        let zc = sample_zombie(z, vec2(pic.x + pic.w / 2.0, pic.y + pic.h / 2.0 + 10.0), t);
        crate::sprites::set_scale(card_scale(z));
        draw_draugr(&zc, Vec2::ZERO);
        crate::sprites::set_scale(1.0);
        let s = zspec(z);
        let x = pic.x + pic.w + 24.0;
        let dim = Color::new(0.75, 0.82, 0.86, 1.0);
        text(desc, x, r.y + 108.0, 17, WHITE);
        text(&format!("Health {:.0}  ·  Speed {:.0} px/s  ·  Size {:.1} px", s.hp, s.speed, s.radius), x, r.y + 140.0, 15, dim);
        text(&format!("Reward ${}  ·  {} points × map level", s.reward, kill_points(z, 1)), x, r.y + 164.0, 15, RUNE_GOLD);
        text(&format!("At the longhouse kills ≈{:.1} people per second", kill_rate(s.radius, s.speed)), x, r.y + 188.0, 15, Color::new(1.0, 0.55, 0.45, 1.0));
        let extra = if z == ZKind::Ant { format!("  ·  comes in dozens ({ANT_DOZEN})") } else { String::new() };
        text(&format!("Appears: {appears}{extra}"), x, r.y + 212.0, 15, dim);
        let hb = hurt_by(z);
        text(&fit(&format!("Hurt by: {hb}"), 17, r.w - (x - r.x) - 20.0), x, r.y + 244.0, 17, if special { RUNE_GOLD } else { Color::new(0.5, 1.0, 0.7, 1.0) });
        // Tip, wrapped onto two lines if needed.
        let tipt = tip(z);
        let maxw = r.w - (x - r.x) - 20.0;
        let mut line = String::new();
        let mut y = r.y + 274.0;
        for word in tipt.split(' ') {
            let try_line = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if text_w(&try_line, 15) > maxw && !line.is_empty() {
                text(&line, x, y, 15, WHITE);
                y += 20.0;
                line = word.to_string();
            } else {
                line = try_line;
            }
        }
        text(&line, x, y, 15, WHITE);
        if self.button(Rect::new(r.x + r.w / 2.0 - 110.0, r.y + r.h - 62.0, 220.0, 44.0), "Got it  [Enter]", true, accent, click) {
            acts.push(Action::ClosePopup);
        }
        text_c("The game is paused while this card is open.", r.x + r.w / 2.0, r.y + r.h - 8.0, 12, GRAY);
        acts
    }
}
