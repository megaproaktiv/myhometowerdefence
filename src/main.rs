//! MyHomeTowerDefense — zombies walk down the real streets around your home.
#![allow(unexpected_cfgs)]

#[cfg(target_os = "macos")]
#[macro_use]
extern crate objc;

mod audio;
mod game;
mod geo;
mod help;
mod highscore;
mod hud;
mod persist;
mod map;
mod quest;
mod scene;
mod screens;
mod selftest;
mod sim;
mod sprites;
mod ui;

use game::*;
use geo::GeoLoc;
use macroquad::prelude::*;
use map::{Field, MAP_H, MAP_W};
use std::cell::Cell;
use std::sync::mpsc::{channel, Receiver};
use ui::*;

pub const TOP: f32 = 40.0;
pub const PANEL_X: f32 = MAP_W;
pub const WIN_W: f32 = 1280.0;
pub const WIN_H: f32 = 800.0;

#[cfg(target_os = "macos")]
fn keep_in_background() {
    unsafe {
        let app: *mut objc::runtime::Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, deactivate];
    }
}
#[cfg(not(target_os = "macos"))]
fn keep_in_background() {}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Choose(TowerKind),
    Cancel,
    ClickMap(Vec2),
    Upgrade,
    Sell,
    NextWave,
    Speed,
    Pause,
    NextLevel,
    Retry,
    ToTitle,
    Mute,
    /// Build a new block on the longhouse (room for more people).
    BuildBlock,
    /// Build the next map on this tile (clicked on the overview).
    PickTile(i32, i32),
    /// Open/close the help screen, and switch its tab.
    Help,
    HelpTab(u8),
    /// Store the typed name on the high-score list.
    SaveName,
    /// Continue the saved game (title screen).
    Continue,
    /// Close the "new enemy" card.
    ClosePopup,
    /// The selected gun: ignore / stop ignoring this enemy kind, or shoot at any enemy again.
    ToggleTarget(ZKind),
    TargetAny,
    /// Point the next map in compass direction 0..8.
    Dir(usize),
    /// Start defending the previewed map.
    Begin,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Screen {
    Title,
    Loading,
    Playing,
    /// Pick the direction of the next map.
    Choose,
    /// The larger map with the new piece, before defending it.
    Preview,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Mode {
    Normal,
    Screenshot,
    SelfTest,
}

pub struct App {
    pub mode: Mode,
    pub screen: Screen,
    pub home: Option<GeoLoc>,
    pub loc_msg: String,
    pub loc_rx: Option<Receiver<Result<GeoLoc, String>>>,
    pub typed: String,
    pub use_sample: bool,
    pub level: u32,
    pub load_rx: Option<Receiver<Result<String, String>>>,
    pub load_time: f32,
    pub load_failed: Option<String>,
    pub center: (f64, f64),
    pub game: Option<Game>,
    pub place_kind: Option<TowerKind>,
    pub selected: Option<usize>,
    pub speed: u32,
    pub paused: bool,
    pub msg: Option<(String, f32)>,
    pub mouse: Vec2,
    pub map_note: String,
    pub title_field: Field,
    pub hud_drawn: Vec<&'static str>,
    pub time: f32,
    pub audio: audio::Audio,
    /// Set by a button click; the main loop plays the click sound.
    pub click_snd: Cell<bool>,
    pub highscores: Vec<highscore::Entry>,
    /// Place of the last finished run on the high-score list.
    pub last_rank: Option<usize>,
    /// Score carried into the next level.
    pub carry_score: i64,
    pub run_recorded: bool,
    /// Map tile being played (east, north steps from home); maps touch each other.
    pub tile: (i32, i32),
    /// Every defended map of this run (for the big overview).
    pub covered: Vec<quest::Covered>,
    pub quest_no: u32,
    /// Which map of the quest (1-based).
    pub quest_map: u32,
    /// The next map, shown on the overview before the player starts defending it.
    pub pending_field: Option<Field>,
    pub direct_start: bool,
    pub won_handled: bool,
    /// Quest bonus given at the end of the last map.
    pub last_bonus: i64,
    pub hover_dir: Option<usize>,
    /// 1 Lukewarm .. 5 Death March.
    pub difficulty: u32,
    /// The address box on the title screen has the keyboard.
    pub text_focus: bool,
    /// Typed characters have arrived through the normal path at least once.
    pub chars_seen: bool,
    pub backspace_hold: f32,
    /// The longhouse is selected (shows people, blocks and the "new block" button).
    pub house_selected: bool,
    /// The 3×3 quest square being played.
    pub quest_block: (i32, i32),
    /// Saved map state waiting to be put back when the map starts.
    pub restore: Option<persist::SavedMap>,
    /// Help screen open (Some(tab)).
    pub help: Option<u8>,
    /// Typing a name for the high-score list.
    pub name_entry: bool,
    pub name_typed: String,
    pub save_timer: f32,
    /// Which help tabs have been drawn (bit per tab; for the self-test).
    pub help_seen: Cell<u8>,
    /// Creature kinds already met in this run, and "new enemy" cards waiting to be shown.
    pub seen_kinds: Vec<ZKind>,
    pub popups: Vec<ZKind>,
}

fn n_paths(level: u32) -> usize {
    if level <= 2 {
        2
    } else {
        3
    }
}

pub fn short_err(e: &str) -> String {
    e.chars().take(160).collect()
}

impl App {
    fn new(mode: Mode) -> App {
        let raw = map::sample_town(99);
        let title_field = map::build_field(&raw, 0.0, 0.0, 2, 99, false).expect("sample town");
        App {
            mode,
            screen: Screen::Title,
            home: None,
            loc_msg: String::new(),
            loc_rx: None,
            typed: String::new(),
            use_sample: false,
            level: 1,
            load_rx: None,
            load_time: 0.0,
            load_failed: None,
            center: (0.0, 0.0),
            game: None,
            place_kind: None,
            selected: None,
            speed: 1,
            paused: false,
            msg: None,
            mouse: vec2(500.0, 400.0),
            map_note: String::new(),
            title_field,
            hud_drawn: Vec::new(),
            time: 0.0,
            audio: audio::Audio::silent(),
            click_snd: Cell::new(false),
            highscores: if mode == Mode::Normal { highscore::load() } else { Vec::new() },
            last_rank: None,
            carry_score: 0,
            run_recorded: false,
            tile: (0, 0),
            covered: Vec::new(),
            quest_no: 1,
            quest_map: 1,
            pending_field: None,
            direct_start: true,
            won_handled: false,
            last_bonus: 0,
            hover_dir: None,
            difficulty: 2,
            text_focus: true,
            chars_seen: false,
            backspace_hold: 0.0,
            house_selected: false,
            quest_block: (0, 0),
            restore: None,
            help: None,
            name_entry: false,
            name_typed: String::new(),
            save_timer: 0.0,
            help_seen: Cell::new(0),
            seen_kinds: Vec::new(),
            popups: Vec::new(),
        }
    }

    /// Start a fresh run (score 0) at `level`.
    pub fn new_run(&mut self, level: u32) {
        self.carry_score = 0;
        self.run_recorded = false;
        self.last_rank = None;
        self.tile = (0, 0);
        self.quest_block = (0, 0);
        self.covered.clear();
        self.quest_no = 1;
        self.quest_map = 1;
        self.restore = None;
        self.seen_kinds.clear();
        self.popups.clear();
        self.start_level(level, true);
    }

    fn make_game(&self, f: Field, level: u32) -> Game {
        let mut g = Game::new(f, level, self.difficulty);
        g.score = self.carry_score;
        g
    }

    /// A run is over: if it makes the top 10, ask for the player's name (once).
    fn record_run(&mut self) {
        if self.run_recorded {
            return;
        }
        let Some(g) = self.game.as_ref() else { return };
        self.run_recorded = true;
        self.last_rank = None;
        if self.mode == Mode::Normal {
            persist::delete(); // the run is over, nothing to continue
        }
        if highscore::qualifies(&self.highscores, g.score) {
            // Start the name box with an empty keyboard buffer: nothing typed earlier may show up.
            while get_char_pressed().is_some() {}
            self.name_entry = true;
            self.name_typed = if self.mode == Mode::Normal { highscore::last_name() } else { String::new() };
        }
    }

    /// The player typed a name for the high-score list.
    pub fn save_name(&mut self) {
        if !self.name_entry {
            return;
        }
        let Some(g) = self.game.as_ref() else { return };
        let name: String = self.name_typed.trim().chars().take(16).collect();
        let name = if name.is_empty() { "Unknown viking".to_string() } else { name };
        let place = match &self.home {
            Some(h) if !self.use_sample => h.label.clone(),
            _ => "Sample town".to_string(),
        };
        let e = highscore::Entry { score: g.score, level: g.level, date: highscore::today(), place, difficulty: g.diff, name: name.clone() };
        self.last_rank = highscore::insert(&mut self.highscores, e);
        self.name_entry = false;
        if self.mode == Mode::Normal {
            highscore::save(&self.highscores);
            highscore::set_last_name(&name);
        }
    }

    fn locate(&mut self) {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(geo::locate_by_ip());
        });
        self.loc_rx = Some(rx);
        self.loc_msg = "Finding your location from your internet connection…".into();
    }

    pub fn search(&mut self) {
        let q = self.typed.trim().to_string();
        if q.is_empty() {
            return;
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(geo::geocode(&q));
        });
        self.loc_rx = Some(rx);
        self.loc_msg = format!("Searching for \"{}\"…", self.typed.trim());
    }

    fn flash(&mut self, s: &str) {
        self.msg = Some((s.to_string(), 2.2));
    }

    fn tile_center(&self) -> Option<(f64, f64)> {
        let h = self.home.as_ref()?;
        Some(map::tile_center(h.lat, h.lon, self.tile.0, self.tile.1))
    }

    /// Build the map for the current tile. `direct`: start playing at once (first map, retry);
    /// otherwise show the larger overview with the new map first.
    pub fn start_level(&mut self, level: u32, direct: bool) {
        self.level = level;
        self.direct_start = direct;
        self.place_kind = None;
        self.selected = None;
        self.paused = false;
        self.load_failed = None;
        self.pending_field = None;
        if self.use_sample || self.home.is_none() {
            self.start_sample(level, "Sample town (made-up streets)");
            return;
        }
        let (lat, lon) = self.tile_center().unwrap();
        self.center = (lat, lon);
        let (s, w, n, e) = map::query_box(lat, lon);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(geo::fetch_streets(lat, lon, s, w, n, e));
        });
        self.load_rx = Some(rx);
        self.load_time = 0.0;
        self.screen = Screen::Loading;
    }

    pub fn start_sample(&mut self, level: u32, note: &str) {
        let seed = level as u64 * 31 + 7;
        let (raw, clat, clon) = map::sample_world(self.tile.0, self.tile.1);
        let field = map::build_field(&raw, clat, clon, n_paths(level), seed, false)
            .or_else(|| map::build_field(&map::sample_town(seed), 0.0, 0.0, n_paths(level), seed, false))
            .expect("sample town builds");
        self.map_note = note.to_string();
        self.field_ready(field);
    }

    /// Streets for the new map are ready.
    fn field_ready(&mut self, f: Field) {
        if self.direct_start {
            self.begin(f);
        } else {
            self.pending_field = Some(f);
            self.screen = Screen::Preview;
        }
    }

    /// Start defending a map.
    fn begin(&mut self, f: Field) {
        let level = self.level;
        self.game = Some(self.make_game(f, level));
        self.won_handled = false;
        self.house_selected = false;
        self.name_entry = false;
        self.screen = Screen::Playing;
        self.prefetch_neighbours();
        // Continuing a saved game: put the guns, money and wave back.
        self.apply_restore();
        self.save_game();
    }

    fn poll(&mut self, dt: f32) {
        if let Some(rx) = &self.loc_rx {
            if let Ok(r) = rx.try_recv() {
                self.loc_rx = None;
                match r {
                    Ok(l) => {
                        self.loc_msg = format!("Your location: {}  ({:.3}, {:.3})", l.label, l.lat, l.lon);
                        self.home = Some(l);
                    }
                    Err(e) => {
                        self.loc_msg = format!("Couldn't find the place ({}). Type a town below or play the sample town.", short_err(&e));
                    }
                }
            }
        }
        if self.screen == Screen::Loading {
            self.load_time += dt;
            if let Some(rx) = &self.load_rx {
                if let Ok(r) = rx.try_recv() {
                    self.load_rx = None;
                    match r {
                        Ok(body) => {
                            let built = geo::parse_overpass(&body).ok().and_then(|raw| {
                                map::build_field(&raw, self.center.0, self.center.1, n_paths(self.level), self.level as u64, true)
                            });
                            match built {
                                Some(f) => {
                                    self.map_note = "Real streets".into();
                                    self.field_ready(f);
                                }
                                None => {
                                    let lvl = self.level;
                                    self.start_sample(lvl, "No usable streets there (fields or water?) — sample town");
                                    self.flash("No usable streets in this direction — playing a sample town instead");
                                }
                            }
                        }
                        Err(e) => self.load_failed = Some(e),
                    }
                }
            }
        }
    }

    pub fn apply(&mut self, a: Action) {
        match a {
            Action::Choose(k) => {
                let level = self.game.as_ref().map(|g| g.level).unwrap_or(1);
                if level < unlock_level(k) {
                    let l = unlock_level(k);
                    self.flash(&format!("{} unlocks in {} (map {l})", base(k).name, realm_name(l)));
                    return;
                }
                self.place_kind = Some(k);
                self.selected = None;
                self.house_selected = false;
            }
            Action::Cancel => {
                self.place_kind = None;
                self.selected = None;
                self.house_selected = false;
            }
            Action::Speed => self.speed = if self.speed >= 3 { 1 } else { self.speed + 1 },
            Action::Pause => self.paused = !self.paused,
            Action::Mute => self.audio.toggle_mute(),
            Action::ToTitle => {
                // Mid-run the game is saved, so "Continue" on the title brings it back.
                self.save_game();
                self.screen = Screen::Title;
                self.game = None;
                self.help = None;
            }
            Action::Retry => {
                // Same map again; the lost run is already on the high-score list, so points restart at 0.
                if self.name_entry {
                    self.save_name();
                }
                self.carry_score = 0;
                self.run_recorded = false;
                self.last_rank = None;
                let l = self.level;
                self.start_level(l, true);
            }
            Action::NextLevel => {
                if self.game.as_ref().map(|g| g.outcome == Outcome::Won).unwrap_or(false) {
                    self.map_won();
                    self.screen = Screen::Choose;
                    self.save_game();
                }
            }
            Action::Dir(d) => self.choose_dir(d),
            Action::PickTile(x, y) => self.choose_tile((x, y)),
            Action::Help => self.help = if self.help.is_some() { None } else { Some(0) },
            Action::HelpTab(t) => self.help = Some(t),
            Action::SaveName => self.save_name(),
            Action::ClosePopup => {
                if !self.popups.is_empty() {
                    self.popups.remove(0);
                }
            }
            Action::Continue => {
                if !self.load_game() {
                    self.flash("No saved game found");
                }
            }
            Action::Begin => {
                if self.screen == Screen::Preview {
                    if let Some(f) = self.pending_field.take() {
                        self.begin(f);
                    }
                }
            }
            _ => {}
        }
        let Some(g) = self.game.as_mut() else { return };
        let mut note: Option<String> = None;
        match a {
            Action::ClickMap(p) => {
                if let Some(k) = self.place_kind {
                    match g.place(k, p) {
                        Ok(_) => {
                            if g.money < base(k).cost {
                                self.place_kind = None;
                            }
                        }
                        Err(e) => note = Some(e.to_string()),
                    }
                } else if g.toggle_citizen(p) {
                    // Clicked a walking citizen: it stops, or goes again.
                } else {
                    self.selected = g.tower_at(p);
                    // Clicking the longhouse shows its people and the "new block" button.
                    self.house_selected = self.selected.is_none() && p.distance(g.field.home) < 32.0;
                }
            }
            Action::ToggleTarget(k) => {
                if let Some(i) = self.selected {
                    g.toggle_target(i, k);
                }
            }
            Action::TargetAny => {
                if let Some(i) = self.selected {
                    g.target_any(i);
                }
            }
            Action::BuildBlock => {
                if g.outcome == Outcome::Playing {
                    if let Err(e) = g.build_block() {
                        note = Some(e.to_string());
                    }
                }
            }
            Action::Upgrade => {
                if let Some(i) = self.selected {
                    if let Err(e) = g.upgrade(i) {
                        note = Some(e.to_string());
                    }
                }
            }
            Action::Sell => {
                if let Some(i) = self.selected.take() {
                    g.sell(i);
                }
            }
            Action::NextWave => {
                if !g.start_next_wave() {
                    note = Some("All waves are already on their way".into());
                }
            }
            _ => {}
        }
        if let Some(n) = note {
            self.flash(&n);
        }
    }

    fn step(&mut self, dt: f32) {
        self.time += dt;
        if let Some((_, t)) = &mut self.msg {
            *t -= dt;
            if *t <= 0.0 {
                self.msg = None;
            }
        }
        // Save every few seconds, so even a crash loses little.
        self.save_timer += dt;
        if self.save_timer > 5.0 {
            self.save_timer = 0.0;
            if self.screen != Screen::Title && !self.game.as_ref().map(|g| g.outcome == Outcome::Lost).unwrap_or(false) {
                self.save_game();
            }
        }
        // The help screen and "new enemy" cards pause the game.
        if self.screen != Screen::Playing || self.paused || self.help.is_some() || !self.popups.is_empty() {
            return;
        }
        if let Some(g) = self.game.as_mut() {
            let total = dt.min(0.05) * self.speed as f32;
            let steps = (total / (1.0 / 60.0)).ceil().max(1.0) as usize;
            for _ in 0..steps {
                g.update(total / steps as f32);
            }
            if let Some(i) = self.selected {
                if i >= g.towers.len() {
                    self.selected = None;
                }
            }
        }
        if self.game.as_ref().map(|g| g.outcome == Outcome::Lost).unwrap_or(false) {
            self.record_run();
        }
        if self.game.as_ref().map(|g| g.outcome == Outcome::Won).unwrap_or(false) {
            self.map_won();
        }
    }

    fn keyboard_actions(&self) -> Vec<Action> {
        let mut v = Vec::new();
        if self.screen != Screen::Playing {
            return v;
        }
        // Typing a name for the high-score list: letters go into the name box, not to the game.
        if self.name_entry {
            if is_key_pressed(KeyCode::Enter) {
                v.push(Action::SaveName);
            }
            return v;
        }
        // A "new enemy" card is open: Enter / Space / Esc close it, nothing else goes to the game.
        if !self.popups.is_empty() {
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape) {
                v.push(Action::ClosePopup);
            }
            if is_key_pressed(KeyCode::M) {
                v.push(Action::Mute);
            }
            return v;
        }
        if is_key_pressed(KeyCode::H) {
            v.push(Action::Help);
        }
        if self.help.is_some() {
            return v;
        }
        let keys = [
            (KeyCode::Key1, Action::Choose(TowerKind::Gatling)),
            (KeyCode::Key2, Action::Choose(TowerKind::Cannon)),
            (KeyCode::Key3, Action::Choose(TowerKind::Mortar)),
            (KeyCode::Key4, Action::Choose(TowerKind::Tesla)),
            (KeyCode::Key5, Action::Choose(TowerKind::Flame)),
            (KeyCode::Key6, Action::Choose(TowerKind::Flak)),
            (KeyCode::Key7, Action::Choose(TowerKind::Heal)),
            (KeyCode::Key8, Action::Choose(TowerKind::Barracks)),
            (KeyCode::B,Action::BuildBlock),
            (KeyCode::Escape, Action::Cancel),
            (KeyCode::U, Action::Upgrade),
            (KeyCode::S, Action::Sell),
            (KeyCode::Delete, Action::Sell),
            (KeyCode::W, Action::NextWave),
            (KeyCode::F, Action::Speed),
            (KeyCode::Space, Action::Pause),
        ];
        if is_key_pressed(KeyCode::M) {
            v.push(Action::Mute);
        }
        let outcome = self.game.as_ref().map(|g| g.outcome).unwrap_or(Outcome::Playing);
        match outcome {
            Outcome::Playing => {
                for (k, a) in keys {
                    if is_key_pressed(k) {
                        v.push(a);
                    }
                }
                if is_mouse_button_pressed(MouseButton::Right) {
                    v.push(Action::Cancel);
                }
                let m = self.mouse;
                if is_mouse_button_pressed(MouseButton::Left) && m.x < MAP_W && m.y > TOP && m.y < TOP + MAP_H {
                    v.push(Action::ClickMap(m - vec2(0.0, TOP)));
                }
            }
            Outcome::Won => {
                if is_key_pressed(KeyCode::Enter) {
                    v.push(Action::NextLevel);
                }
            }
            Outcome::Lost => {
                if is_key_pressed(KeyCode::R) {
                    v.push(Action::Retry);
                }
            }
        }
        v
    }
}

/// Find free spots next to the zombie routes (used by the screenshot and the self-test).
pub fn spots_near_route(g: &Game, count: usize) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::new();
    for (pi, p) in g.field.paths.iter().enumerate() {
        let mut d = 120.0 + pi as f32 * 30.0;
        while d < p.len - 60.0 && out.len() < count {
            let pos = p.pos_at(d);
            let dir = p.dir_at(d);
            let n = vec2(-dir.y, dir.x);
            'side: for side in [1.0f32, -1.0] {
                for off in [32.0f32, 40.0, 50.0] {
                    let c = pos + n * side * off;
                    if g.can_place(c).is_ok() && out.iter().all(|o| o.distance(c) > 90.0) {
                        out.push(c);
                        break 'side;
                    }
                }
            }
            d += 70.0;
        }
    }
    out.truncate(count);
    out
}

fn window_conf() -> Conf {
    // Developer option to start with another window size: MHTD_WINDOW=1600x900.
    let (w, h) = std::env::var("MHTD_WINDOW")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((WIN_W as i32, WIN_H as i32));
    Conf {
        window_title: "MyHomeTowerDefense".to_string(),
        window_width: w,
        window_height: h,
        high_dpi: false,
        // The window can be resized; the game scales to fit (see the main loop).
        window_resizable: true,
        ..Default::default()
    }
}

fn save_screenshot(path: &str) {
    let mut img = get_screen_data();
    for px in img.bytes.chunks_mut(4) {
        px[3] = 255;
    }
    if let Some(parent) = std::path::Path::new(path).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    img.export_png(path);
}

fn setup_screenshot(app: &mut App, osm_file: Option<(String, f64, f64)>) {
    app.use_sample = true;
    app.new_run(1);
    // Developer option: draw a saved OpenStreetMap answer instead of the sample town.
    if let Some((file, lat, lon)) = osm_file {
        let field = std::fs::read_to_string(&file)
            .ok()
            .and_then(|b| geo::parse_overpass(&b).ok())
            .and_then(|raw| map::build_field(&raw, lat, lon, 2, 1, true));
        match field {
            Some(f) => {
                app.game = Some(Game::new(f, 1, app.difficulty));
                app.map_note = "Real streets (saved file)".into();
            }
            None => eprintln!("could not build a field from {file}"),
        }
    }
    let Some(g) = app.game.as_mut() else { return };
    // Developer option: pretend to be on a later map (to see escalated draugr).
    if let Some(l) = std::env::var("MHTD_LEVEL").ok().and_then(|s| s.parse().ok()) {
        g.level = l;
    }
    g.money = 2000;
    let spots = spots_near_route(g, 7);
    // The picture shows every building, so huts are allowed here whatever the map number.
    let real_level = g.level;
    g.level = g.level.max(3);
    for (i, s) in spots.iter().enumerate() {
        let order = [TowerKind::Gatling, TowerKind::Flak, TowerKind::Heal, TowerKind::Cannon, TowerKind::Flame, TowerKind::Mortar, TowerKind::Barracks];
        let _ = g.place(order[i % order.len()], *s);
    }
    g.level = real_level;
    // Some guns already upgraded (as if done earlier in the game).
    for (i, t) in g.towers.iter_mut().enumerate() {
        t.level = 1 + (i % 3) as u8;
    }
    g.money = 340;
    g.start_next_wave();
    g.start_next_wave();
    // A ghost wolf on the prowl, so the picture shows one.
    g.queue.push((22.5, ZKind::Wolf, 1, 10.0, 2));
    // Developer option: a fire giant in the picture.
    if std::env::var("MHTD_GIANT").is_ok() {
        g.queue.push((19.0, ZKind::Giant, 0, 4.0, WAVES_PER_LEVEL));
    }
    g.queue.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    // Long enough that wave 2's first flying draugr is in the air.
    for _ in 0..(60 * 24) {
        g.update(1.0 / 60.0);
    }
    // Show an upgrade in progress on the first gun.
    g.money += 300;
    let pick = g.towers.iter().position(|t| t.level == 3 && !is_hut(t.kind)).unwrap_or(0);
    let _ = g.upgrade(pick);
    g.fx.retain(|f| !matches!(f, game::Fx::Text { .. }));
    g.sfx.clear();
    app.selected = if g.towers.len() > 1 { Some(1) } else { None };
    app.mouse = vec2(1100.0, 760.0);
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg_after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1).cloned());
    let shot = arg_after("--screenshot");
    let selftest_out = arg_after("--self-test");
    let mode = if selftest_out.is_some() {
        Mode::SelfTest
    } else if shot.is_some() {
        Mode::Screenshot
    } else {
        Mode::Normal
    };
    load_font();
    let mut app = App::new(mode);
    if mode == Mode::Normal {
        app.audio = audio::Audio::load().await;
    }
    match mode {
        Mode::Normal => {
            app.locate();
            // Closing the window saves first; a saved game continues right away.
            prevent_quit();
            if persist::exists() {
                app.load_game();
            }
        }
        Mode::Screenshot => {
            let osm = arg_after("--osm-file").and_then(|f| {
                let c = arg_after("--center")?;
                let (a, b) = c.split_once(',')?;
                Some((f, a.trim().parse().ok()?, b.trim().parse().ok()?))
            });
            if args.iter().any(|a| a == "--show-choose" || a == "--show-preview") {
                // Developer view: defend three sample maps (East, then North-East), then show the chooser.
                app.use_sample = true;
                app.new_run(1);
                for d in [Some(2usize), Some(1), None] {
                    if let Some(g) = app.game.as_mut() {
                        g.wave = WAVES_PER_LEVEL;
                        g.queue.clear();
                        g.zombies.clear();
                        g.update(1.0 / 60.0);
                    }
                    app.apply(Action::NextLevel);
                    if let Some(d) = d {
                        app.apply(Action::Dir(d));
                        app.apply(Action::Begin);
                    }
                }
                if args.iter().any(|a| a == "--show-preview") {
                    app.apply(Action::Dir(6));
                }
                app.mouse = vec2(620.0, 300.0);
            } else if args.iter().any(|a| a == "--show-title") {
                app.loc_msg = "Your location: Springfield, Example Country  (12.345, 67.890)".into();
                app.home = Some(GeoLoc { lat: 12.345, lon: 67.89, label: "Springfield, Example Country".into() });
            } else {
                setup_screenshot(&mut app, osm);
                // The picture shows the game itself, not "new enemy" cards (unless asked).
                app.seen_kinds = ALL_ZKINDS.to_vec();
                // Developer views of the help screen and a first-sight card.
                if args.iter().any(|a| a == "--show-help") {
                    app.help = Some(0);
                } else if args.iter().any(|a| a == "--show-help2") {
                    app.help = Some(1);
                } else if args.iter().any(|a| a == "--show-popup") {
                    app.popups = vec![ZKind::Iron];
                }
            }
        }
        Mode::SelfTest => {}
    }
    // Everything is drawn into a fixed 1280×800 picture, which is then scaled to fit the
    // (resizable) window, with black bars where the shapes differ.
    let canvas = render_target(WIN_W as u32, WIN_H as u32);
    canvas.texture.set_filter(FilterMode::Linear);
    let mut canvas_cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, WIN_W, WIN_H));
    canvas_cam.render_target = Some(canvas.clone());
    let mut frame: u32 = 0;
    let mut test = selftest::SelfTest::default();
    loop {
        if app.mode != Mode::Normal && frame < 40 {
            keep_in_background();
        }
        let dt = if mode == Mode::Normal { get_frame_time() } else { 1.0 / 60.0 };
        let (sw, sh) = (screen_width(), screen_height());
        let scale = (sw / WIN_W).min(sh / WIN_H).max(0.01);
        let offset = vec2((sw - WIN_W * scale) / 2.0, (sh - WIN_H * scale) / 2.0);
        if mode == Mode::Normal {
            // Mouse position in game coordinates.
            let (mx, my) = mouse_position();
            app.mouse = (vec2(mx, my) - offset) / scale;
        }
        if mode == Mode::Normal && is_quit_requested() {
            app.save_game();
            break;
        }
        let real_click = mode == Mode::Normal && is_mouse_button_pressed(MouseButton::Left);
        // While the help screen or a "new enemy" card is open, clicks belong to it.
        let click = real_click && app.help.is_none() && app.popups.is_empty();
        app.poll(dt);
        if app.name_entry && mode == Mode::Normal {
            app.read_name();
        } else if app.screen != Screen::Title {
            // No text box open: throw away typed characters (keys used during play, like W or 1-8),
            // so they don't pour into the name box at the end of the game.
            while get_char_pressed().is_some() {
                app.chars_seen = true;
            }
        }
        let mut actions = if mode == Mode::Normal { app.keyboard_actions() } else { Vec::new() };
        if app.help.is_some() {
            actions.retain(|a| matches!(a, Action::Help | Action::HelpTab(_) | Action::Mute));
        }
        if mode == Mode::SelfTest {
            actions.extend(test.drive(&mut app, frame));
        }

        set_camera(&canvas_cam);
        clear_background(BLACK);
        match app.screen {
            Screen::Title => app.draw_title(click),
            Screen::Loading => app.draw_loading(click),
            Screen::Choose => {
                let a = app.draw_choose(click);
                actions.extend(a);
            }
            Screen::Preview => {
                let a = app.draw_preview(click);
                actions.extend(a);
            }
            Screen::Playing => {
                if let Some(g) = app.game.as_ref() {
                    app.draw_game(g);
                }
                let hud = app.draw_hud(click);
                // A click on a panel button must not also count as a click on the map.
                if !hud.is_empty() {
                    actions.retain(|a| !matches!(a, Action::ClickMap(_)));
                }
                actions.extend(hud);
            }
        }
        if app.help.is_some() {
            let h = app.draw_help(real_click);
            actions.extend(h);
        } else if app.screen == Screen::Playing {
            if let Some(z) = app.popups.first().copied() {
                let p = app.draw_first_sight(z, real_click);
                actions.extend(p);
            }
        }
        if mode == Mode::SelfTest {
            let m = app.mouse;
            draw_circle_lines(m.x, m.y, 7.0, 2.0, WHITE);
            draw_line(m.x - 10.0, m.y, m.x + 10.0, m.y, 1.0, WHITE);
            draw_line(m.x, m.y - 10.0, m.x, m.y + 10.0, 1.0, WHITE);
        }
        // Show the finished picture, scaled to the window.
        set_default_camera();
        clear_background(BLACK);
        draw_texture_ex(
            &canvas.texture,
            offset.x,
            offset.y,
            WHITE,
            // Pictures drawn through a camera come out upside down: flip back.
            DrawTextureParams { dest_size: Some(vec2(WIN_W * scale, WIN_H * scale)), flip_y: true, ..Default::default() },
        );
        for a in actions {
            app.apply(a);
        }
        app.step(dt);
        // Sounds: button clicks and everything the game asked for this frame.
        let now = get_time();
        if app.click_snd.replace(false) {
            app.audio.play(audio::Sfx::Click, now);
        }
        let sounds: Vec<audio::Sfx> = app.game.as_mut().map(|g| g.sfx.drain(..).collect()).unwrap_or_default();
        for s in sounds {
            app.audio.play(s, now);
        }
        // First time a creature kind shows up in this run: queue its card (pauses the game).
        let spawned: Vec<ZKind> = app.game.as_mut().map(|g| g.spawned_kinds.drain(..).collect()).unwrap_or_default();
        for k in spawned {
            if !app.seen_kinds.contains(&k) {
                app.seen_kinds.push(k);
                app.popups.push(k);
            }
        }
        if mode == Mode::SelfTest {
            test.observe(&app);
        }

        frame += 1;
        if mode == Mode::Screenshot && frame >= 120 {
            save_screenshot(shot.as_deref().unwrap());
            break;
        }
        if mode == Mode::SelfTest && test.done {
            test.write(selftest_out.as_deref().unwrap());
            break;
        }
        next_frame().await;
    }
}
