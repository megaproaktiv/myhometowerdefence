//! Title screen (location, address search, high scores) and the loading screen.

use crate::map::{MAP_H, MAP_W};
use crate::ui::*;
use crate::quest::tile_name;
use crate::{short_err, App, TOP, WIN_H, WIN_W};
use macroquad::prelude::*;

impl App {
    pub fn draw_title(&mut self, click: bool) {
        clear_background(PANEL_BG);
        self.draw_field(&self.title_field, 0.55);
        draw_rectangle(MAP_W, 0.0, WIN_W - MAP_W, WIN_H, PANEL_BG);
        draw_rectangle(0.0, 0.0, MAP_W, TOP, PANEL_BG);
        draw_rectangle(0.0, TOP + MAP_H, MAP_W, WIN_H - TOP - MAP_H, PANEL_BG);
        let cx = 500.0;
        draw_rectangle(cx - 390.0, 96.0, 780.0, 590.0, Color::new(0.02, 0.04, 0.06, 0.94));
        draw_rectangle_lines(cx - 390.0, 96.0, 780.0, 590.0, 2.0, with_alpha(NEON, 0.7));
        rune_row(cx - 370.0, 116.0, 33, 12.0, with_alpha(NEON, 0.5), 0);
        rune_row(cx - 370.0, 668.0, 33, 12.0, with_alpha(NEON, 0.5), 3);
        glow_text_c("MyHomeTowerDefense", cx, 186.0, 58, NEON);
        text_c("NEON RAGNARÖK", cx, 214.0, 18, NEON_RED);
        text_c("Undead Vikings are marching down your own street.", cx, 244.0, 19, WHITE);
        text_c("Build rune-forged guns along the real roads around your home and hold them off.", cx, 266.0, 15, Color::new(0.6, 0.7, 0.75, 1.0));

        let busy = self.loc_rx.is_some();
        let status = if busy {
            let dots = ".".repeat(1 + (self.time * 3.0) as usize % 3);
            format!("{}{}", self.loc_msg.trim_end_matches('…'), dots)
        } else if self.loc_msg.is_empty() {
            "Type your town or address below, or play the sample town.".to_string()
        } else {
            self.loc_msg.clone()
        };
        let sc = if self.home.is_some() { Color::new(0.4, 1.0, 0.7, 1.0) } else { Color::new(1.0, 0.8, 0.5, 1.0) };
        text_c(&fit(&status, 17, 740.0), cx, 304.0, 17, sc);

        let can_play = self.home.is_some() && !busy;
        let label = match &self.home {
            Some(h) => format!("Defend my home: {}", fit(&h.label, 20, 330.0)),
            None => "Defend my home".to_string(),
        };
        if self.button(Rect::new(cx - 270.0, 322.0, 540.0, 56.0), &label, can_play, NEON_RED, click) {
            self.use_sample = false;
            self.new_run(1);
        }

        text_c("Wrong place? Click the box, type your town or street address and press Enter:", cx, 404.0, 15, Color::new(0.75, 0.82, 0.86, 1.0));
        let ir = Rect::new(cx - 270.0, 414.0, 410.0, 40.0);
        // The address box is the only place to type on this screen, so it always has the keyboard.
        self.text_focus = true;
        let focus = self.text_focus;
        draw_rectangle(ir.x, ir.y, ir.w, ir.h, if focus { Color::new(0.10, 0.15, 0.19, 1.0) } else { Color::new(0.07, 0.09, 0.11, 1.0) });
        draw_rectangle_lines(ir.x, ir.y, ir.w, ir.h, if focus { 2.5 } else { 1.2 }, with_alpha(NEON, if focus { 1.0 } else { 0.5 }));
        let caret = if focus && (self.time * 2.0) as i32 % 2 == 0 { "|" } else { "" };
        let shown = if self.typed.is_empty() && !focus { "Click here and type, e.g. Main Street 5, Springfield".to_string() } else { format!("{}{}", self.typed, caret) };
        let tcol = if self.typed.is_empty() && !focus { Color::new(0.45, 0.52, 0.56, 1.0) } else { WHITE };
        // Show the end of long text so the cursor stays visible.
        let mut vis = shown.clone();
        while text_w(&vis, 18) > ir.w - 16.0 && !vis.is_empty() {
            vis.remove(0);
        }
        text(&vis, ir.x + 8.0, ir.y + 27.0, 18, tcol);
        if focus && self.typed.is_empty() {
            text("e.g. Main Street 5, Springfield", ir.x + 14.0, ir.y + 27.0, 16, Color::new(0.4, 0.47, 0.5, 1.0));
        }
        if self.button(Rect::new(cx + 150.0, 414.0, 120.0, 40.0), "Search", !self.typed.trim().is_empty(), NEON, click) {
            self.search();
        }

        if self.button(Rect::new(cx - 270.0, 468.0, 540.0, 42.0), "Play in a made-up sample town (no internet needed)", true, Color::new(0.6, 0.65, 0.75, 1.0), click) {
            self.use_sample = true;
            self.new_run(1);
        }

        // Difficulty 1-5.
        text("Difficulty", cx - 270.0, 548.0, 16, Color::new(0.75, 0.82, 0.86, 1.0));
        for d in 1..=5u32 {
            let r = Rect::new(cx - 180.0 + (d - 1) as f32 * 91.0, 524.0, 86.0, 40.0);
            let sel = self.difficulty == d;
            let hot = r.contains(self.mouse);
            let heat = (d - 1) as f32 / 4.0;
            let accent = mixc(Color::new(0.3, 0.9, 0.6, 1.0), NEON_RED, heat);
            draw_rectangle(r.x, r.y, r.w, r.h, if sel { shade(accent, 0.6) } else if hot { shade(accent, 0.3) } else { Color::new(0.07, 0.09, 0.11, 1.0) });
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if sel { 2.5 } else { 1.2 }, if sel { WHITE } else { with_alpha(accent, 0.8) });
            text_c(&format!("{d}"), r.x + r.w / 2.0, r.y + 18.0, 18, WHITE);
            text_c(crate::game::difficulty(d).name, r.x + r.w / 2.0, r.y + 34.0, 12, if sel { WHITE } else { with_alpha(accent, 0.9) });
            if click && hot {
                self.difficulty = d;
                self.click_snd.set(true);
            }
        }
        let help = [
            "Defend your street map, then choose where the next one goes: a 3×3 square of 9 maps is a quest.",
            "Seven buildings, five upgrades each. Draugr that reach the longhouse stay and kill its people.",
            "1-7 build · U upgrade · S sell · W next wave · Space pause/play · F speed · M sound · H help",
        ];
        for (i, h) in help.iter().enumerate() {
            text_c(h, cx, 596.0 + i as f32 * 21.0, 14, Color::new(0.62, 0.7, 0.75, 1.0));
        }
        text_c("Street data © OpenStreetMap contributors · location by IP lookup or Nominatim search", cx, WIN_H - 14.0, 13, Color::new(0.45, 0.52, 0.56, 1.0));

        // High-score list on the right.
        draw_rectangle(MAP_W - 100.0 + 110.0, 96.0, 260.0, 300.0, Color::new(0.02, 0.04, 0.06, 0.94));
        draw_rectangle_lines(MAP_W + 10.0, 96.0, 260.0, 300.0, 1.5, with_alpha(RUNE_GOLD, 0.6));
        self.draw_high_scores(MAP_W + 22.0, 128.0, 240.0, 10, None);
        for i in 0..7 {
            let c = vec2(MAP_W + 40.0 + i as f32 * 33.0, 520.0 + (i % 2) as f32 * 30.0);
            let a = 0.25 + 0.2 * (self.time * 1.5 + i as f32 * 0.6).sin();
            rune(i * 3, c, 22.0, 2.0, with_alpha(NEON, a));
        }
        // Continue a saved game.
        if self.mode == crate::Mode::Normal {
            if let Some(sum) = crate::persist::summary() {
                if self.button(Rect::new(MAP_W + 20.0, 410.0, 240.0, 50.0), "Continue saved game", true, NEON_RED, click) {
                    self.load_game();
                }
                text_c(&fit(&sum, 12, 240.0), MAP_W + 140.0, 478.0, 12, Color::new(0.75, 0.82, 0.86, 1.0));
            }
        }
        if self.button(Rect::new(MAP_W + 60.0, 588.0, 160.0, 40.0), "Help", true, NEON, click) {
            self.help = Some(0);
        }
        let snd = if self.audio.muted { "Sound off" } else { "Sound on" };
        if self.button(Rect::new(MAP_W + 60.0, 640.0, 160.0, 40.0), snd, true, NEON, click) {
            self.audio.toggle_mute();
        }

        // Typing into the address box.
        self.read_typing();
        if is_key_pressed(KeyCode::Enter) {
            if !self.typed.trim().is_empty() {
                self.search();
                self.typed.clear();
            } else if can_play {
                self.use_sample = false;
                self.new_run(1);
            }
        }
    }

    /// Read the keyboard into the address box. Uses the system's typed characters (so ä, ö, ß…
    /// work), with a backup that reads plain letter keys directly in case typed characters never
    /// arrive, plus paste (Cmd/Ctrl+V) and Backspace (hold to repeat).
    /// Typing the player's name for the high-score list (same keyboard handling as the address box).
    pub fn read_name(&mut self) {
        std::mem::swap(&mut self.typed, &mut self.name_typed);
        self.text_focus = true;
        self.read_typing();
        std::mem::swap(&mut self.typed, &mut self.name_typed);
        self.name_typed = self.name_typed.chars().take(16).collect();
    }

    fn read_typing(&mut self) {
        let cmd = is_key_down(KeyCode::LeftSuper) || is_key_down(KeyCode::RightSuper) || is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let mut got = false;
        while let Some(c) = get_char_pressed() {
            self.chars_seen = true;
            got = true;
            if !self.text_focus || cmd || c.is_control() {
                continue;
            }
            if self.typed.chars().count() < 80 {
                self.typed.push(c);
            }
        }
        if !self.text_focus {
            return;
        }
        if cmd && is_key_pressed(KeyCode::V) {
            if let Some(s) = macroquad::miniquad::window::clipboard_get() {
                for c in s.chars().filter(|c| !c.is_control()) {
                    if self.typed.chars().count() < 80 {
                        self.typed.push(c);
                    }
                }
            }
        }
        if !self.chars_seen && !got && !cmd {
            let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            for k in get_keys_pressed() {
                if let Some(c) = key_char(k, shift) {
                    if self.typed.chars().count() < 80 {
                        self.typed.push(c);
                    }
                }
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            self.typed.pop();
            self.backspace_hold = -0.4;
        } else if is_key_down(KeyCode::Backspace) {
            self.backspace_hold += get_frame_time();
            if self.backspace_hold > 0.05 {
                self.typed.pop();
                self.backspace_hold = 0.0;
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            self.typed.clear();
        }
    }

    pub fn draw_loading(&mut self, click: bool) {
        clear_background(PANEL_BG);
        if self.covered.is_empty() {
            self.draw_field(&self.title_field, 0.7);
        } else {
            self.draw_overview(Rect::new(0.0, TOP, MAP_W, WIN_H - TOP), Some(None), false, false);
        }
        let cx = MAP_W / 2.0;
        draw_rectangle(cx - 330.0, 280.0, 660.0, 220.0, Color::new(0.02, 0.04, 0.06, 0.95));
        draw_rectangle_lines(cx - 330.0, 280.0, 660.0, 220.0, 2.0, with_alpha(NEON, 0.6));
        glow_text_c(&format!("Map {} · {}", self.quest_map, tile_name(self.tile)), cx, 330.0, 30, WHITE);
        if let Some(e) = self.load_failed.clone() {
            text_c("Couldn't download the streets.", cx, 375.0, 20, NEON_RED);
            text_c(&fit(&short_err(&e), 14, 620.0), cx, 400.0, 14, GRAY);
            if self.button(Rect::new(cx - 250.0, 425.0, 230.0, 46.0), "Try again", true, NEON, click) {
                let l = self.level;
                self.start_level(l, self.direct_start);
            }
            if self.button(Rect::new(cx + 20.0, 425.0, 230.0, 46.0), "Use a sample town", true, Color::new(0.6, 0.65, 0.75, 1.0), click) {
                let l = self.level;
                self.start_sample(l, "Sample town (streets couldn't be downloaded)");
            }
        } else {
            text_c("Downloading the real streets from OpenStreetMap…", cx, 380.0, 18, Color::new(0.75, 0.85, 0.9, 1.0));
            let a = self.time * 2.0;
            for i in 0..8 {
                let t = a + i as f32 * 0.785;
                let al = (i as f32 + 1.0) / 8.0;
                rune(i, vec2(cx + t.cos() * 26.0, 440.0 + t.sin() * 26.0), 9.0, 1.5, with_alpha(NEON, al));
            }
            text_c(&format!("{:.0} s", self.load_time), cx, 488.0, 14, GRAY);
        }
    }
}

/// Backup typing: the character for a plain key press (US layout letters, digits, punctuation).
fn key_char(k: KeyCode, shift: bool) -> Option<char> {
    use KeyCode::*;
    let c = match k {
        A => 'a', B => 'b', C => 'c', D => 'd', E => 'e', F => 'f', G => 'g', H => 'h', I => 'i', J => 'j',
        K => 'k', L => 'l', M => 'm', N => 'n', O => 'o', P => 'p', Q => 'q', R => 'r', S => 's', T => 't',
        U => 'u', V => 'v', W => 'w', X => 'x', Y => 'y', Z => 'z',
        Key0 => '0', Key1 => '1', Key2 => '2', Key3 => '3', Key4 => '4', Key5 => '5', Key6 => '6', Key7 => '7', Key8 => '8', Key9 => '9',
        Space => ' ', Comma => ',', Period => '.', Minus => '-', Apostrophe => '\'', Slash => '/',
        _ => return None,
    };
    Some(if shift { c.to_ascii_uppercase() } else { c })
}
