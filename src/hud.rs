//! Top bar (quest, score, wave, money, population), side panel (gun shop, selected gun,
//! routes, wave button, speed button, round pause/play button), win/lose panels, high scores.

use crate::game::*;
use crate::map::{MAP_H, MAP_W};
use crate::quest::{quest_len, tile_name};
use crate::sprites::draw_gun;
use crate::ui::*;
use crate::{Action, App, PANEL_X, TOP, WIN_H, WIN_W};
use macroquad::prelude::*;

impl App {
    pub fn button(&self, r: Rect, label: &str, enabled: bool, accent: Color, click: bool) -> bool {
        let hot = enabled && r.contains(self.mouse);
        let bg = if !enabled {
            Color::new(0.10, 0.11, 0.12, 1.0)
        } else if hot {
            shade(accent, 0.55)
        } else {
            shade(accent, 0.3)
        };
        draw_rectangle(r.x, r.y, r.w, r.h, bg);
        let border = if !enabled { Color::new(0.25, 0.25, 0.28, 1.0) } else if hot { WHITE } else { with_alpha(accent, 0.9) };
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, border);
        if enabled {
            draw_line(r.x, r.y + 6.0, r.x + 6.0, r.y, 2.0, accent);
            draw_line(r.x + r.w - 6.0, r.y + r.h, r.x + r.w, r.y + r.h - 6.0, 2.0, accent);
        }
        let tc = if enabled { WHITE } else { Color::new(0.45, 0.45, 0.48, 1.0) };
        text_c(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 6.0, 17, tc);
        let clicked = click && hot;
        if clicked {
            self.click_snd.set(true);
        }
        clicked
    }

    /// Speaker button: sound waves when on, a red cross when off. Shows "Sound on/off" when hovered.
    pub fn sound_button(&self, r: Rect, click: bool) -> bool {
        let hot = r.contains(self.mouse);
        let muted = self.audio.muted;
        let accent = if muted { Color::new(0.6, 0.6, 0.65, 1.0) } else { NEON };
        draw_rectangle(r.x, r.y, r.w, r.h, if hot { shade(accent, 0.5) } else { shade(accent, 0.25) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, if hot { WHITE } else { accent });
        // Speaker: a small box and a cone.
        let c = vec2(r.x + 14.0, r.y + r.h / 2.0);
        let col = if muted { GRAY } else { WHITE };
        draw_rectangle(c.x - 6.0, c.y - 3.5, 5.0, 7.0, col);
        draw_triangle(vec2(c.x - 1.0, c.y - 3.5), vec2(c.x - 1.0, c.y + 3.5), vec2(c.x + 6.0, c.y - 8.0), col);
        draw_triangle(vec2(c.x - 1.0, c.y + 3.5), vec2(c.x + 6.0, c.y + 8.0), vec2(c.x + 6.0, c.y - 8.0), col);
        if muted {
            let x = vec2(c.x + 14.0, c.y);
            draw_line(x.x - 4.0, x.y - 4.0, x.x + 4.0, x.y + 4.0, 2.0, NEON_RED);
            draw_line(x.x - 4.0, x.y + 4.0, x.x + 4.0, x.y - 4.0, 2.0, NEON_RED);
        } else {
            for (i, rad) in [5.0f32, 9.0].iter().enumerate() {
                let steps = 8;
                for s in 0..steps {
                    let a0 = -0.8 + 1.6 * s as f32 / steps as f32;
                    let a1 = -0.8 + 1.6 * (s + 1) as f32 / steps as f32;
                    let o = vec2(c.x + 7.0, c.y);
                    draw_line(o.x + a0.cos() * rad, o.y + a0.sin() * rad, o.x + a1.cos() * rad, o.y + a1.sin() * rad, 1.5, with_alpha(NEON, 1.0 - i as f32 * 0.3));
                }
            }
        }
        if hot {
            let tip = if muted { "Sound off — click to turn on (M)" } else { "Sound on — click to mute (M)" };
            let w = text_w(tip, 13) + 12.0;
            draw_rectangle(r.x + r.w - w, r.y + r.h + 4.0, w, 20.0, Color::new(0.0, 0.0, 0.0, 0.85));
            text(tip, r.x + r.w - w + 6.0, r.y + r.h + 18.0, 13, WHITE);
        }
        let clicked = click && hot;
        if clicked {
            self.click_snd.set(true);
        }
        clicked
    }

    /// Round pause/play key like on a cassette recorder: raised with a pause sign while the game
    /// runs, pressed in with a glowing play sign while paused.
    pub fn round_pause_button(&self, c: Vec2, r: f32, click: bool) -> bool {
        let hot = self.mouse.distance(c) <= r + 2.0;
        let paused = self.paused;
        draw_circle(c.x, c.y + 2.0, r + 4.0, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_circle(c.x, c.y, r + 3.0, Color::new(0.06, 0.06, 0.07, 1.0));
        if paused {
            // Pressed in: sits lower, darker face, shadow at the top edge, glowing ring.
            let pulse = 0.5 + 0.5 * (self.time * 4.0).sin();
            draw_circle(c.x, c.y + 1.5, r - 1.0, Color::new(0.14, 0.15, 0.17, 1.0));
            draw_circle(c.x, c.y - r * 0.35, r * 0.6, Color::new(0.0, 0.0, 0.0, 0.25));
            draw_circle_lines(c.x, c.y, r + 3.0, 2.5, with_alpha(Color::new(0.3, 1.0, 0.5, 1.0), 0.5 + 0.5 * pulse));
            let s = r * 0.45;
            let o = vec2(c.x + s * 0.15, c.y + 1.5);
            draw_triangle(o + vec2(-s * 0.6, -s), o + vec2(-s * 0.6, s), o + vec2(s, 0.0), Color::new(0.35, 1.0, 0.55, 1.0));
        } else {
            // Raised: brushed metal with a highlight.
            let face = if hot { Color::new(0.45, 0.47, 0.51, 1.0) } else { Color::new(0.36, 0.38, 0.42, 1.0) };
            draw_circle(c.x, c.y, r, face);
            draw_circle(c.x - r * 0.25, c.y - r * 0.3, r * 0.55, shade(face, 1.25));
            draw_circle(c.x, c.y, r * 0.78, face);
            draw_circle_lines(c.x, c.y, r, 1.2, Color::new(0.6, 0.62, 0.66, 1.0));
            let (bw, bh) = (r * 0.18, r * 0.75);
            for sx in [-1.0f32, 1.0] {
                draw_rectangle(c.x + sx * r * 0.2 - bw / 2.0, c.y - bh / 2.0, bw, bh, Color::new(0.95, 0.95, 0.95, 1.0));
            }
        }
        let clicked = click && hot;
        if clicked {
            self.click_snd.set(true);
        }
        clicked
    }

    /// The best runs with level, difficulty and date (title screen and game-over panel).
    pub fn draw_high_scores(&self, x: f32, y: f32, w: f32, rows: usize, highlight: Option<usize>) {
        text("HIGH SCORES", x, y, 18, RUNE_GOLD);
        rune_row(x + 132.0, y - 6.0, 4, 10.0, with_alpha(RUNE_GOLD, 0.6), 4);
        if self.highscores.is_empty() {
            text("No runs yet — be the first!", x, y + 26.0, 14, GRAY);
            return;
        }
        for (i, e) in self.highscores.iter().take(rows).enumerate() {
            let yy = y + 26.0 + i as f32 * 21.0;
            let c = if highlight == Some(i) { RUNE_GOLD } else { Color::new(0.8, 0.86, 0.9, 1.0) };
            if highlight == Some(i) {
                draw_rectangle(x - 4.0, yy - 15.0, w, 20.0, with_alpha(RUNE_GOLD, 0.15));
            }
            let name = if e.name.is_empty() { "—" } else { e.name.as_str() };
            text(&format!("{}.", i + 1), x, yy, 13, c);
            text(&fit(name, 13, 64.0), x + 20.0, yy, 13, c);
            text(&points(e.score), x + 88.0, yy, 13, c);
            text(&format!("L{} D{}", e.level, e.difficulty), x + 146.0, yy, 11, with_alpha(c, 0.8));
            text(&e.date[e.date.len().saturating_sub(5)..], x + 190.0, yy, 11, with_alpha(c, 0.8));
        }
    }

    pub fn draw_hud(&mut self, click: bool) -> Vec<Action> {
        let mut acts = Vec::new();
        let Some(g) = self.game.as_ref() else { return acts };
        let mut drawn: Vec<&'static str> = Vec::new();
        // Top bar.
        draw_rectangle(0.0, 0.0, WIN_W, TOP, PANEL_BG);
        draw_line(0.0, TOP, WIN_W, TOP, 2.0, with_alpha(NEON, 0.6));
        let lvl = format!("Quest {} · Map {}/{} · {}", self.quest_no, self.quest_map, quest_len(self.quest_no), tile_name(self.tile));
        text(&fit(&lvl, 18, 300.0), 12.0, 27.0, 18, WHITE);
        drawn.push("level");
        text(&fit(&format!("Longhouse: {}", g.field.home_street), 13, 225.0), 322.0, 25.0, 13, Color::new(0.6, 0.8, 0.9, 1.0));
        text(&format!("Score {}", points(g.score)), 556.0, 27.0, 19, Color::new(0.95, 0.95, 1.0, 1.0));
        drawn.push("score");
        let x = 700.0;
        text(&format!("Wave {}/{}", g.wave, WAVES_PER_LEVEL), x, 27.0, 17, Color::new(1.0, 0.6, 0.45, 1.0));
        drawn.push("wave");
        text(&format!("${}", g.money), x + 88.0, 27.0, 19, RUNE_GOLD);
        drawn.push("money");
        let frac = g.people / g.people_max as f32;
        let pc = if frac > 0.5 { Color::new(0.4, 1.0, 0.7, 1.0) } else if frac > 0.2 { Color::new(1.0, 0.8, 0.3, 1.0) } else { NEON_RED };
        let attacked = g.attackers() > 0;
        let blink = if attacked { 0.6 + 0.4 * (self.time * 8.0).sin() } else { 1.0 };
        let crowded = g.overcrowded();
        let pc = if crowded { Color::new(1.0, 0.6, 0.2, 1.0) } else { pc };
        let blink = if crowded { 0.6 + 0.4 * (self.time * 6.0).sin() } else { blink };
        text(&format!("People {}/{}", g.people_now(), g.people_max), x + 152.0, 27.0, 17, with_alpha(pc, blink));
        draw_rectangle(x + 152.0, 32.0, 112.0, 3.0, Color::new(0.2, 0.05, 0.05, 1.0));
        draw_rectangle(x + 152.0, 32.0, 112.0 * frac.clamp(0.0, 1.0), 3.0, pc);
        drawn.push("population");
        text(&format!("Draugr {}", g.zombies_left()), x + 282.0, 27.0, 15, Color::new(0.6, 0.95, 0.8, 1.0));
        let snd = if self.audio.muted { "Sound off [M]" } else { "Sound on [M]" };
        // Sound on/off button with a speaker picture.
        if self.sound_button(Rect::new(WIN_W - 220.0, 6.0, 40.0, 28.0), click) {
            acts.push(Action::Mute);
        }
        // Help and menu buttons (the menu saves; "Continue" on the title brings you back).
        if self.button(Rect::new(WIN_W - 176.0, 6.0, 82.0, 28.0), "Help [H]", true, NEON, click) {
            acts.push(Action::Help);
        }
        if self.button(Rect::new(WIN_W - 88.0, 6.0, 80.0, 28.0), "Menu", true, Color::new(0.6, 0.6, 0.7, 1.0), click) {
            acts.push(Action::ToTitle);
        }

        // Bottom strip.
        draw_rectangle(0.0, TOP + MAP_H, MAP_W, WIN_H - TOP - MAP_H, PANEL_BG);
        let attrib = if g.field.real { "Map data © OpenStreetMap contributors (ODbL) · " } else { "" };
        let dname = difficulty(g.diff).name;
        text(&format!("{attrib}{} · field 600 m × 444 m · Difficulty {} {}", self.map_note, g.diff, dname), 8.0, WIN_H - 6.0, 13, Color::new(0.55, 0.62, 0.66, 1.0));
        text(snd, MAP_W - 90.0, WIN_H - 6.0, 12, if self.audio.muted { GRAY } else { NEON });

        // Side panel: the gun shop.
        let px = PANEL_X;
        draw_rectangle(px, TOP, WIN_W - px, WIN_H - TOP, PANEL_BG);
        draw_line(px, TOP, px, WIN_H, 2.0, with_alpha(NEON, 0.5));
        text("ARTILLERY", px + 12.0, TOP + 22.0, 17, NEON);
        // The realm (overall level) of this map.
        let realm = format!("Realm: {}", realm_name(g.level));
        let rw = text_w(&realm, 15);
        text(&realm, WIN_W - 12.0 - rw, TOP + 21.0, 15, RUNE_GOLD);
        drawn.push("realm");
        for (i, k) in ALL_KINDS.iter().enumerate() {
            let b = base(*k);
            let st = stats(*k, 1);
            let r = Rect::new(px + 10.0, TOP + 28.0 + i as f32 * 39.0, WIN_W - px - 20.0, 37.0);
            let locked = g.level < unlock_level(*k);
            let afford = g.money >= b.cost && !locked;
            let active = self.place_kind == Some(*k);
            let hot = r.contains(self.mouse);
            let bg = if active {
                shade(b.color, 0.22)
            } else if hot {
                Color::new(0.10, 0.13, 0.16, 1.0)
            } else {
                Color::new(0.07, 0.09, 0.11, 1.0)
            };
            draw_rectangle(r.x, r.y, r.w, r.h, bg);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, if active { b.color } else { with_alpha(b.color, 0.35) });
            draw_gun(*k, vec2(r.x + 24.0, r.y + 18.5), -0.8, 1, 0.0, true, self.time);
            text(&format!("{}", i + 1), r.x + 3.0, r.y + 11.0, 11, with_alpha(b.color, 0.9));
            let tc = if afford { WHITE } else { Color::new(0.45, 0.45, 0.48, 1.0) };
            text(&fit(b.name, 14, r.w - 100.0), r.x + 48.0, r.y + 12.0, 14, tc);
            text(&format!("${}", b.cost), r.x + r.w - 42.0, r.y + 12.0, 15, if afford { RUNE_GOLD } else { NEON_RED });
            let extra = if st.splash > 0.0 {
                format!(" · blast {:.0}", st.splash)
            } else if st.chain > 0 {
                format!(" · {} hits", st.chain)
            } else if st.burn > 0.0 {
                format!(" · burns {:.0}/s", st.burn)
            } else {
                String::new()
            };
            let extra = if hits_air(*k) { " · air+ground".to_string() } else { extra };
            let line2 = if *k == TowerKind::Heal {
                format!("+1 person / {:.0} s · far out: bigger, faster", heal_interval(1))
            } else if *k == TowerKind::Barracks {
                format!("1 soldier / {:.0} s · far out: stronger", soldier_interval(1))
            } else {
                format!("Dmg {:.0} · {:.2}/s · range {:.0}{}", st.dmg, st.rate, st.range, extra)
            };
            text(&line2, r.x + 48.0, r.y + 24.0, 11, Color::new(0.72, 0.78, 0.82, 1.0));
            text(b.blurb, r.x + 48.0, r.y + 34.0, 10, with_alpha(b.color, 0.8));
            if locked {
                // Not yet: a dark veil with the realm where it unlocks.
                let l = unlock_level(*k);
                draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, Color::new(0.05, 0.06, 0.07, 0.96));
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::new(0.35, 0.35, 0.38, 1.0));
                let lx = r.x + 18.0;
                let ly = r.y + 20.0;
                draw_rectangle(lx, ly - 2.0, 12.0, 9.0, Color::new(0.75, 0.62, 0.3, 1.0));
                draw_circle_lines(lx + 6.0, ly - 3.0, 4.0, 1.6, Color::new(0.75, 0.62, 0.3, 1.0));
                text(&fit(b.name, 14, r.w - 60.0), r.x + 48.0, r.y + 15.0, 14, Color::new(0.55, 0.55, 0.58, 1.0));
                text(&format!("Unlocks in {} (map {l})", realm_name(l)), r.x + 48.0, r.y + 30.0, 12, Color::new(1.0, 0.8, 0.4, 1.0));
            }
            if click && hot && afford && g.outcome == crate::game::Outcome::Playing {
                acts.push(Action::Choose(*k));
                self.click_snd.set(true);
            }
        }
        drawn.push("shop");

        // Selected gun.
        let y0 = TOP + 340.0;
        draw_rectangle(px + 10.0, y0, WIN_W - px - 20.0, 204.0, Color::new(0.06, 0.08, 0.10, 1.0));
        draw_rectangle_lines(px + 10.0, y0, WIN_W - px - 20.0, 204.0, 1.0, with_alpha(NEON, 0.25));
        if self.house_selected && self.selected.is_none() {
            // The longhouse: people, blocks and "build a new block".
            text("Longhouse", px + 20.0, y0 + 22.0, 17, NEON);
            text(&format!("{} blocks", 1 + g.blocks), px + 192.0, y0 + 22.0, 14, WHITE);
            let lines = [
                format!("People: {} of {}", g.people_now(), g.people_max),
                format!("Revived by healing huts: {}", g.revived),
                if g.overcrowded() { "OVERCROWDED — people are dying!".to_string() } else { "Room for everyone".to_string() },
                format!("A new block: room for {} more", BLOCK_CAPACITY),
                format!("and ends overcrowding ({:.0} s)", BLOCK_TIME),
            ];
            for (i, l) in lines.iter().enumerate() {
                let c = if i == 2 && g.overcrowded() { Color::new(1.0, 0.6, 0.2, 1.0) } else { Color::new(0.75, 0.82, 0.86, 1.0) };
                text(l, px + 20.0, y0 + 48.0 + i as f32 * 18.0, 13, c);
            }
            let br = Rect::new(px + 20.0, y0 + 150.0, WIN_W - px - 40.0, 40.0);
            let (bl, be) = if g.block_build > 0.0 {
                (format!("Building… {:.1} s", g.block_build), false)
            } else {
                let c = block_cost(g.blocks);
                (format!("Build a new block  ${c}  [B]"), g.money >= c)
            };
            if self.button(br, &bl, be && g.outcome == Outcome::Playing, Color::new(0.9, 0.7, 0.3, 1.0), click) {
                acts.push(Action::BuildBlock);
            }
        } else if let Some(t) = self.selected.and_then(|i| g.towers.get(i)) {
            let b = base(t.kind);
            let st = stats(t.kind, t.level);
            text(&fit(b.name, 17, 165.0), px + 20.0, y0 + 22.0, 17, b.color);
            text(&format!("Level {}/{}", t.level, MAX_LEVEL), px + 192.0, y0 + 22.0, 14, WHITE);
            for i in 0..(MAX_LEVEL - 1) {
                let c = if i < t.level - 1 { b.color } else { Color::new(0.2, 0.22, 0.25, 1.0) };
                draw_rectangle(px + 20.0 + i as f32 * 26.0, y0 + 29.0, 22.0, 5.0, c);
            }
            text("upgrades", px + 155.0, y0 + 35.0, 11, GRAY);
            let nx = if t.level < MAX_LEVEL { Some(stats(t.kind, t.level + 1)) } else { None };
            let line = |label: &str, now: String, next: Option<String>, y: f32| {
                text(label, px + 20.0, y, 13, Color::new(0.6, 0.7, 0.75, 1.0));
                text(&now, px + 108.0, y, 13, WHITE);
                if let Some(n) = next {
                    text(&format!("→ {n}"), px + 172.0, y, 13, Color::new(0.4, 1.0, 0.7, 1.0));
                }
            };
            let next_lvl = if t.level < MAX_LEVEL { Some(t.level + 1) } else { None };
            if t.kind == TowerKind::Heal {
                let sz = t.size;
                line("Size", format!("{:.0} %", sz * 100.0), None, y0 + 52.0);
                line("Revives", format!("1 / {:.1} s", heal_interval(t.level) / sz), next_lvl.map(|l| format!("1 / {:.1} s", heal_interval(l) / sz)), y0 + 68.0);
                line("Revived", format!("{}", t.revived), None, y0 + 84.0);
                let (status, sc) = if t.overcrowded {
                    ("OVERCROWDED: costs people!", Color::new(1.0, 0.6, 0.2, 1.0))
                } else {
                    ("Healing", Color::new(0.5, 1.0, 0.7, 1.0))
                };
                text(status, px + 20.0, y0 + 102.0, 13, sc);
                if t.overcrowded {
                    text("Build a new block (B) or sell", px + 20.0, y0 + 117.0, 12, GRAY);
                }
            } else if t.kind == TowerKind::Barracks {
                let sz = t.size;
                let i = self.selected.unwrap_or(usize::MAX);
                let out = g.soldiers.iter().filter(|s| s.alive && s.src == i).count();
                line("Size", format!("{:.0} %", sz * 100.0), None, y0 + 52.0);
                line("Soldier", format!("1 / {:.0} s", soldier_interval(t.level)), next_lvl.map(|l| format!("1 / {:.0} s", soldier_interval(l))), y0 + 68.0);
                line("Strength", format!("{:.0} hp · {:.0} dmg", SOLDIER_HP * sz, SOLDIER_DMG * sz), None, y0 + 84.0);
                line("Out now", format!("{out} of {SOLDIERS_PER_HUT}"), None, y0 + 100.0);
                line("Escorted", format!("{}", t.revived), None, y0 + 116.0);
            } else {
            line("Damage", format!("{:.0}", st.dmg), nx.map(|n| format!("{:.0}", n.dmg)), y0 + 52.0);
            line("Fire rate", format!("{:.2}/s", st.rate), nx.map(|n| format!("{:.2}/s", n.rate)), y0 + 68.0);
            line("Range", format!("{:.0}", st.range), nx.map(|n| format!("{:.0}", n.range)), y0 + 84.0);
            if st.splash > 0.0 {
                line("Blast", format!("{:.0}", st.splash), nx.map(|n| format!("{:.0}", n.splash)), y0 + 100.0);
            } else if st.chain > 0 {
                line("Hits", format!("{}", st.chain), nx.map(|n| format!("{}", n.chain)), y0 + 100.0);
            } else if st.burn > 0.0 {
                line("Burn", format!("{:.0}/s {:.1}s", st.burn, st.burn_time), nx.map(|n| format!("{:.0}/s {:.1}s", n.burn, n.burn_time)), y0 + 100.0);
            } else {
                line("Dmg / s", format!("{:.0}", st.dmg * st.rate), nx.map(|n| format!("{:.0}", n.dmg * n.rate)), y0 + 100.0);
            }
            line("Kills", format!("{}", t.kills), None, y0 + 116.0);
            }
            let ur = Rect::new(px + 20.0, y0 + 126.0, WIN_W - px - 40.0, 34.0);
            let (ul, ue) = if t.upgrading > 0.0 {
                (format!("Upgrading… {:.1} s", t.upgrading), false)
            } else if t.level >= MAX_LEVEL {
                ("Fully upgraded".to_string(), false)
            } else {
                let c = upgrade_cost(t.kind, t.level);
                (format!("Upgrade ${c} · {:.1} s  [U]", upgrade_time(t.level)), g.money >= c)
            };
            if t.upgrading > 0.0 {
                let k = 1.0 - t.upgrading / t.upgrade_total.max(0.01);
                draw_rectangle(ur.x, ur.y + ur.h + 1.0, ur.w * k, 3.0, RUNE_GOLD);
            }
            if self.button(ur, &ul, ue && g.outcome == Outcome::Playing, Color::new(0.3, 0.9, 0.6, 1.0), click) {
                acts.push(Action::Upgrade);
            }
            let sr = Rect::new(px + 20.0, y0 + 166.0, WIN_W - px - 40.0, 30.0);
            let refund = (t.spent as f32 * SELL_REFUND).round() as i32;
            if self.button(sr, &format!("Sell  +${refund}   [S]"), g.outcome == Outcome::Playing, Color::new(1.0, 0.4, 0.3, 1.0), click) {
                acts.push(Action::Sell);
            }
        } else if let Some(k) = self.place_kind {
            text(&fit(&format!("Building: {}", base(k).name), 16, 240.0), px + 20.0, y0 + 24.0, 16, base(k).color);
            let lines: [&str; 5] = if is_hut(k) {
                [
                    "Huts grow the farther they are",
                    "from the longhouse: double size",
                    "at the edge of the map square.",
                    if k == TowerKind::Barracks { "Bigger = stronger soldiers." } else { "Bigger = revives faster." },
                    "Right-click or Esc to stop.",
                ]
            } else {
                ["Click a free spot next to a", "street to build it there.", "", "Guns can't stand on streets.", "Right-click or Esc to stop."]
            };
            for (i, l) in lines.iter().enumerate() {
                text(l, px + 20.0, y0 + 50.0 + i as f32 * 19.0, 14, Color::new(0.75, 0.82, 0.86, 1.0));
            }
        } else {
            text("How to play", px + 20.0, y0 + 24.0, 16, NEON);
            let lines = [
                "1-8 pick, click to build · U upgrade",
                "Waves come by themselves; W = early",
                "Draugr at the longhouse kill people.",
                "Healing hut (7) revives people;",
                "Barracks (8) soldiers guard them.",
                "Huts far out are bigger and better.",
                "Click a citizen/soldier: stop / go.",
            ];
            for (i, l) in lines.iter().enumerate() {
                text(l, px + 20.0, y0 + 46.0 + i as f32 * 20.0, 13, Color::new(0.75, 0.82, 0.86, 1.0));
            }
        }

        let y1 = y0 + 218.0;
        let sel_gun = self.selected.and_then(|i| g.towers.get(i)).filter(|t| !is_hut(t.kind));
        if let Some(t) = sel_gun {
            // Targets of the selected gun: "any enemy" (default) or switch kinds of this wave off.
            let any = t.excluded.is_empty();
            text("Targets this wave:", px + 12.0, y1, 14, Color::new(1.0, 0.85, 0.5, 1.0));
            let ar = Rect::new(WIN_W - 112.0, y1 - 14.0, 100.0, 20.0);
            let hot = ar.contains(self.mouse);
            draw_rectangle(ar.x, ar.y, ar.w, ar.h, if any { Color::new(0.2, 0.55, 0.3, 1.0) } else if hot { Color::new(0.2, 0.25, 0.3, 1.0) } else { Color::new(0.1, 0.12, 0.14, 1.0) });
            draw_rectangle_lines(ar.x, ar.y, ar.w, ar.h, 1.0, if any { Color::new(0.5, 1.0, 0.6, 1.0) } else { GRAY });
            text_c(if any { "• Any enemy •" } else { "Any enemy" }, ar.x + ar.w / 2.0, ar.y + 15.0, 13, WHITE);
            if click && hot {
                acts.push(Action::TargetAny);
                self.click_snd.set(true);
            }
            let kinds: Vec<ZKind> = g.wave_kinds().into_iter().filter(|k| can_hurt(t.kind, *k)).collect();
            let mut hover_name: Option<&str> = None;
            for (i, k) in kinds.iter().enumerate() {
                let cr = Rect::new(px + 12.0 + (i % 8) as f32 * 32.0, y1 + 8.0 + (i / 8) as f32 * 34.0, 30.0, 30.0);
                let off = t.excluded.contains(k);
                let hot = cr.contains(self.mouse);
                draw_rectangle(cr.x, cr.y, cr.w, cr.h, crate::scene::GRASS);
                let zc = crate::help::sample_zombie(*k, vec2(cr.x + 15.0, cr.y + 16.0), self.time);
                let s = match k {
                    ZKind::Ant => 1.6,
                    ZKind::Boss | ZKind::Giant => 0.55,
                    ZKind::Flyer => 0.4,
                    ZKind::Wolf => 0.45,
                    ZKind::Brute | ZKind::Iron => 0.75,
                    _ => 0.95,
                };
                crate::sprites::set_scale(s);
                crate::sprites::draw_draugr(&zc, Vec2::ZERO);
                crate::sprites::set_scale(1.0);
                if off {
                    draw_rectangle(cr.x, cr.y, cr.w, cr.h, Color::new(0.0, 0.0, 0.0, 0.6));
                    draw_line(cr.x + 3.0, cr.y + 3.0, cr.x + cr.w - 3.0, cr.y + cr.h - 3.0, 2.5, NEON_RED);
                }
                draw_rectangle_lines(cr.x, cr.y, cr.w, cr.h, if hot { 2.0 } else { 1.0 }, if off { NEON_RED } else { Color::new(0.5, 1.0, 0.6, 1.0) });
                if hot {
                    hover_name = Some(zinfo(*k).0);
                }
                if click && hot {
                    acts.push(Action::ToggleTarget(*k));
                    self.click_snd.set(true);
                }
            }
            let hint = match hover_name {
                Some(n) => format!("{n}: click to switch on/off"),
                None if any => "Shoots at any enemy. Click a picture to skip that kind.".to_string(),
                None => "Crossed-out kinds are ignored by this gun.".to_string(),
            };
            // The hint goes under the pictures (room for it only with one row).
            let rows = (kinds.len() + 7) / 8;
            if rows <= 1 {
                text(&fit(&hint, 11, WIN_W - px - 24.0), px + 12.0, y1 + 56.0, 11, Color::new(0.7, 0.75, 0.8, 1.0));
            }
        } else {
        // Routes.
        text("Draugr come along:", px + 12.0, y1, 14, Color::new(1.0, 0.45, 0.4, 1.0));
        // Escalation stage of the current (or next) wave.
        let tier = escalation(g.level, g.wave.max(1));
        if tier > 0 {
            let c = crate::sprites::tier_color(tier);
            text(&format!("Escalation {}", tier_name(tier)), WIN_W - 112.0, y1, 14, c);
        }
        let mut yy = y1 + 17.0;
        for (i, p) in g.field.paths.iter().enumerate() {
            let s = if p.streets.is_empty() { "unnamed streets".to_string() } else { p.streets.join(" → ") };
            text(&fit(&format!("{}. {}", i + 1, s), 12, WIN_W - px - 24.0), px + 12.0, yy, 12, Color::new(0.82, 0.86, 0.9, 1.0));
            yy += 16.0;
        }
        let flyers_up = g.zombies.iter().filter(|z| z.flying).count();
        let has_flak = g.towers.iter().any(|t| hits_air(t.kind));
        let (note, nc) = if flyers_up > 0 && !has_flak {
            (format!("{flyers_up} flyer(s) in the air — build Heimdall Flak [6]!"), NEON_RED)
        } else if flyers_up > 0 {
            (format!("{flyers_up} flyer(s) in the air, straight over the roofs"), Color::new(0.6, 1.0, 0.5, 1.0))
        } else {
            ("Flyers (wave 2+) over the roofs · wolves (3+) off-road".to_string(), Color::new(0.55, 0.65, 0.6, 1.0))
        };
        text(&fit(&note, 12, WIN_W - px - 24.0), px + 12.0, yy, 12, nc);
        drawn.push("streets");
        }

        // Wave button, speed button and the round pause/play key.
        let wr = Rect::new(px + 10.0, WIN_H - 112.0, WIN_W - px - 20.0, 42.0);
        let wl = if g.wave >= WAVES_PER_LEVEL {
            "Last wave sent".to_string()
        } else if g.wave == 0 {
            "Sound the horn: wave 1  [W]".to_string()
        } else {
            format!("Call wave {} early   [W]", g.wave + 1)
        };
        // When does the next wave come by itself?
        if let Some(eta) = g.next_wave_eta() {
            let (msg, c) = if g.auto_timer.is_some() {
                (format!("Wave {} in {:.0} s — {}", g.wave + 1, eta.ceil(), g.auto_reason), RUNE_GOLD)
            } else {
                (format!("Wave {} comes by itself in ≈{:.0} s", g.wave + 1, eta.ceil()), Color::new(0.7, 0.78, 0.82, 1.0))
            };
            text(&fit(&msg, 12, WIN_W - px - 24.0), px + 12.0, wr.y - 6.0, 12, c);
        }
        if self.button(wr, &wl, g.can_call_wave(), NEON_RED, click) {
            acts.push(Action::NextWave);
        }
        if self.button(Rect::new(px + 10.0, WIN_H - 58.0, 130.0, 44.0), &format!("Speed x{} [F]", self.speed), true, NEON, click) {
            acts.push(Action::Speed);
        }
        let pc = vec2(px + 186.0, WIN_H - 36.0);
        if self.round_pause_button(pc, 22.0, click) {
            acts.push(Action::Pause);
        }
        text(if self.paused { "PLAY" } else { "PAUSE" }, px + 214.0, WIN_H - 40.0, 13, if self.paused { Color::new(0.35, 1.0, 0.55, 1.0) } else { WHITE });
        text("[Space]", px + 214.0, WIN_H - 24.0, 12, GRAY);
        drawn.push("pause");

        // Short messages.
        if let Some((m, t)) = &self.msg {
            let a = t.clamp(0.0, 1.0);
            let w = text_w(m, 18) + 30.0;
            draw_rectangle(MAP_W / 2.0 - w / 2.0, TOP + MAP_H - 50.0, w, 32.0, Color::new(0.0, 0.0, 0.0, 0.75 * a));
            draw_rectangle_lines(MAP_W / 2.0 - w / 2.0, TOP + MAP_H - 50.0, w, 32.0, 1.0, with_alpha(NEON, 0.5 * a));
            text_c(m, MAP_W / 2.0, TOP + MAP_H - 28.0, 18, Color::new(1.0, 0.85, 0.6, a));
        }
        if self.paused && g.outcome == Outcome::Playing {
            glow_text_c("PAUSED — press Space or the play button", MAP_W / 2.0, TOP + 60.0, 22, Color::new(0.35, 1.0, 0.55, 1.0));
        }

        // Map won / lost.
        match g.outcome {
            Outcome::Won => {
                self.panel(Color::new(0.4, 1.0, 0.7, 1.0), 250.0);
                let head = if self.quest_done() { format!("Quest {} complete!", self.quest_no) } else { format!("Map {} of {} defended!", self.quest_map, quest_len(self.quest_no)) };
                glow_text_c(&head, MAP_W / 2.0, 300.0, 38, Color::new(0.5, 1.0, 0.75, 1.0));
                text_c(&format!("{} of {} people in the longhouse survived.", g.people_now(), g.people_max), MAP_W / 2.0, 334.0, 18, WHITE);
                text_c(&format!("Score {}  ·  Kills {}", points(g.score), g.kills), MAP_W / 2.0, 362.0, 17, RUNE_GOLD);
                let extra = if self.last_bonus > 0 { format!(" and +{} quest bonus", points(self.last_bonus)) } else { String::new() };
                text_c(&format!("includes points for survivors{}", extra), MAP_W / 2.0, 384.0, 14, GRAY);
                if self.button(Rect::new(MAP_W / 2.0 - 220.0, 405.0, 440.0, 50.0), "Choose where your next map goes  [Enter]", true, Color::new(0.3, 0.9, 0.6, 1.0), click) {
                    acts.push(Action::NextLevel);
                }
            }
            Outcome::Lost => {
                self.panel(NEON_RED, 390.0);
                glow_text_c("The longhouse has fallen!", MAP_W / 2.0, 296.0, 36, NEON_RED);
                text_c(&fit(&format!("The draugr killed all {} people on {} in wave {}.", g.people_max, g.field.home_street, g.wave), 16, 570.0), MAP_W / 2.0, 326.0, 16, WHITE);
                if self.name_entry {
                    // The run made the top 10: type your name.
                    text_c(&format!("Final score {}  ·  it makes the high-score list!", points(g.score)), MAP_W / 2.0, 356.0, 18, RUNE_GOLD);
                    text_c("Type your name and press Enter:", MAP_W / 2.0, 392.0, 16, WHITE);
                    let ir = Rect::new(MAP_W / 2.0 - 160.0, 404.0, 320.0, 42.0);
                    draw_rectangle(ir.x, ir.y, ir.w, ir.h, Color::new(0.10, 0.15, 0.19, 1.0));
                    draw_rectangle_lines(ir.x, ir.y, ir.w, ir.h, 2.5, RUNE_GOLD);
                    let caret = if (self.time * 2.0) as i32 % 2 == 0 { "|" } else { "" };
                    text_c(&format!("{}{}", self.name_typed, caret), MAP_W / 2.0, ir.y + 29.0, 22, WHITE);
                    if self.button(Rect::new(MAP_W / 2.0 - 100.0, 462.0, 200.0, 44.0), "Save name  [Enter]", true, RUNE_GOLD, click) {
                        acts.push(Action::SaveName);
                    }
                    text_c("(up to 16 letters)", MAP_W / 2.0, 530.0, 13, GRAY);
                } else {
                    let rank_note = match self.last_rank {
                        Some(0) => "NEW HIGH SCORE!".to_string(),
                        Some(r) => format!("place {} on the high-score list", r + 1),
                        None => "not in the top 10 this time".to_string(),
                    };
                    text_c(&format!("Final score {}  ·  {}", points(g.score), rank_note), MAP_W / 2.0, 354.0, 18, RUNE_GOLD);
                    self.draw_high_scores(MAP_W / 2.0 - 125.0, 392.0, 260.0, 5, self.last_rank);
                }
                if self.button(Rect::new(MAP_W / 2.0 - 170.0, 560.0, 160.0, 46.0), "Try again [R]", !self.name_entry, NEON_RED, click) {
                    acts.push(Action::Retry);
                }
                if self.button(Rect::new(MAP_W / 2.0 + 10.0, 560.0, 160.0, 46.0), "Title screen", !self.name_entry, Color::new(0.6, 0.6, 0.7, 1.0), click) {
                    acts.push(Action::ToTitle);
                }
            }
            Outcome::Playing => {
                if g.wave == 0 && g.towers.is_empty() && self.place_kind.is_none() {
                    let m = "Pick a gun on the right (or press 1-7), build it next to the red routes, then press W";
                    let w = text_w(m, 16) + 30.0;
                    draw_rectangle(MAP_W / 2.0 - w / 2.0, TOP + 14.0, w, 30.0, Color::new(0.0, 0.0, 0.0, 0.75));
                    draw_rectangle_lines(MAP_W / 2.0 - w / 2.0, TOP + 14.0, w, 30.0, 1.0, with_alpha(NEON, 0.6));
                    text_c(m, MAP_W / 2.0, TOP + 34.0, 16, Color::new(0.85, 0.95, 1.0, 1.0));
                }
            }
        }
        self.hud_drawn = drawn;
        acts
    }

    fn panel(&self, accent: Color, h: f32) {
        draw_rectangle(0.0, TOP, MAP_W, MAP_H, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_rectangle(MAP_W / 2.0 - 300.0, 240.0, 600.0, h, Color::new(0.03, 0.05, 0.07, 0.96));
        draw_rectangle_lines(MAP_W / 2.0 - 300.0, 240.0, 600.0, h, 2.0, accent);
        rune_row(MAP_W / 2.0 - 280.0, 256.0, 26, 12.0, with_alpha(accent, 0.5), 1);
    }
}
