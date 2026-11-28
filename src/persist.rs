//! Save the game when quitting (and every few seconds while playing), and continue exactly
//! where the player was on the next start. Stored in the home folder:
//! `.myhometowerdefense/save.json`. The automatic checks never read or write it.

use crate::game::*;
use crate::geo::GeoLoc;
use crate::quest::Covered;
use crate::{highscore, map, App, Mode, Screen};
use serde_json::{json, Value};
use std::path::PathBuf;

/// What was on the current map when the game was saved.
pub struct SavedMap {
    pub money: i32,
    pub people: f32,
    pub people_max: i32,
    pub blocks: u32,
    pub wave: u32,
    pub score: i64,
    /// (gun kind index in ALL_KINDS, x, y, level)
    pub towers: Vec<(usize, f32, f32, u8)>,
    /// Per gun: enemy kinds it ignores (indices into ALL_ZKINDS).
    pub excluded: Vec<Vec<usize>>,
}

fn file() -> PathBuf {
    highscore::data_dir().join("save.json")
}

pub fn exists() -> bool {
    file().exists()
}

pub fn delete() {
    let _ = std::fs::remove_file(file());
}

/// Short description of the saved game for the title screen.
pub fn summary() -> Option<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file()).ok()?).ok()?;
    let q = v["quest_no"].as_u64()?;
    let covered = v["covered"].as_array().map(|a| a.len()).unwrap_or(0);
    let score = v["carry_score"].as_i64().unwrap_or(0).max(v["map"]["score"].as_i64().unwrap_or(0));
    Some(format!("Quest {q} · {covered} maps defended · score {score}"))
}

impl App {
    /// Write the save file (normal play only).
    pub fn save_game(&self) {
        if self.mode != Mode::Normal {
            return;
        }
        self.save_to(&file());
    }

    /// Write the game state to `path` (also used by the self-test with a temporary file).
    pub fn save_to(&self, path: &std::path::Path) {
        let phase = match self.screen {
            Screen::Title => return,
            Screen::Choose => "choose",
            Screen::Preview | Screen::Loading => "preview",
            Screen::Playing => match self.game.as_ref().map(|g| g.outcome) {
                Some(Outcome::Playing) => "playing",
                Some(Outcome::Won) => "choose",
                _ => return, // a lost run is over
            },
        };
        let map_state = match (phase, self.game.as_ref()) {
            ("playing", Some(g)) => json!({
                "money": g.money,
                "people": g.people,
                "people_max": g.people_max,
                "blocks": g.blocks + if g.block_build > 0.0 { 1 } else { 0 },
                "wave": g.wave,
                "score": g.score,
                "towers": g.towers.iter().map(|t| {
                    let k = ALL_KINDS.iter().position(|x| *x == t.kind).unwrap_or(0);
                    // A running upgrade is saved as finished.
                    let lvl = t.level + if t.upgrading > 0.0 { 1 } else { 0 };
                    let ex: Vec<usize> = t.excluded.iter().filter_map(|z| ALL_ZKINDS.iter().position(|x| x == z)).collect();
                    json!([k, t.pos.x, t.pos.y, lvl, ex])
                }).collect::<Vec<_>>(),
            }),
            _ => Value::Null,
        };
        let home = self.home.as_ref().map(|h| json!({"lat": h.lat, "lon": h.lon, "label": h.label})).unwrap_or(Value::Null);
        let v = json!({
            "version": 1,
            "phase": phase,
            "home": home,
            "use_sample": self.use_sample,
            "difficulty": self.difficulty,
            "quest_no": self.quest_no,
            "quest_block": [self.quest_block.0, self.quest_block.1],
            "quest_map": self.quest_map,
            "tile": [self.tile.0, self.tile.1],
            "level": self.level,
            "carry_score": self.carry_score,
            "covered": self.covered.iter().map(|c| json!([c.tile.0, c.tile.1, c.level])).collect::<Vec<_>>(),
            "seen": self.seen_kinds.iter().filter_map(|k| ALL_ZKINDS.iter().position(|x| x == k)).collect::<Vec<_>>(),
            "map": map_state,
        });
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, serde_json::to_string_pretty(&v).unwrap_or_default());
    }

    /// Rebuild a defended map's streets (sample town, or the cached real streets).
    fn rebuild_field(&self, tile: (i32, i32), level: u32) -> Option<map::Field> {
        let n = crate::n_paths(level);
        if self.use_sample || self.home.is_none() {
            let (raw, clat, clon) = map::sample_world(tile.0, tile.1);
            return map::build_field(&raw, clat, clon, n, level as u64 * 31 + 7, false);
        }
        let h = self.home.as_ref()?;
        let (lat, lon) = map::tile_center(h.lat, h.lon, tile.0, tile.1);
        let body = crate::geo::cached_streets(lat, lon)?;
        let raw = crate::geo::parse_overpass(&body).ok()?;
        map::build_field(&raw, lat, lon, n, level as u64, true)
    }

    /// Continue the saved game. Returns false if there is none (or it can't be read).
    pub fn load_game(&mut self) -> bool {
        self.load_from(&file())
    }

    /// Read a saved game from `path` and continue it.
    pub fn load_from(&mut self, path: &std::path::Path) -> bool {
        let Ok(s) = std::fs::read_to_string(path) else { return false };
        let Ok(v) = serde_json::from_str::<Value>(&s) else { return false };
        let pair = |x: &Value| -> (i32, i32) { (x[0].as_i64().unwrap_or(0) as i32, x[1].as_i64().unwrap_or(0) as i32) };
        if let (Some(lat), Some(lon)) = (v["home"]["lat"].as_f64(), v["home"]["lon"].as_f64()) {
            self.home = Some(GeoLoc { lat, lon, label: v["home"]["label"].as_str().unwrap_or("").to_string() });
            self.loc_msg = format!("Your location: {}  ({:.3}, {:.3})", v["home"]["label"].as_str().unwrap_or(""), lat, lon);
        }
        self.use_sample = v["use_sample"].as_bool().unwrap_or(self.home.is_none());
        self.difficulty = v["difficulty"].as_u64().unwrap_or(2) as u32;
        self.quest_no = v["quest_no"].as_u64().unwrap_or(1) as u32;
        self.quest_block = pair(&v["quest_block"]);
        self.quest_map = v["quest_map"].as_u64().unwrap_or(1) as u32;
        self.tile = pair(&v["tile"]);
        self.level = v["level"].as_u64().unwrap_or(1) as u32;
        self.carry_score = v["carry_score"].as_i64().unwrap_or(0);
        self.run_recorded = false;
        self.last_rank = None;
        // Creatures already met keep their "new enemy" card closed after a restart.
        self.seen_kinds = v["seen"]
            .as_array()
            .map(|a| a.iter().filter_map(|i| i.as_u64()).filter_map(|i| ALL_ZKINDS.get(i as usize).copied()).collect())
            .unwrap_or_default();
        self.popups.clear();
        self.covered.clear();
        for c in v["covered"].as_array().cloned().unwrap_or_default() {
            let tile = (c[0].as_i64().unwrap_or(0) as i32, c[1].as_i64().unwrap_or(0) as i32);
            let level = c[2].as_u64().unwrap_or(1) as u32;
            let field = self.rebuild_field(tile, level);
            self.covered.push(Covered { tile, field, level });
        }
        let m = &v["map"];
        if !m.is_null() {
            self.carry_score = m["score"].as_i64().unwrap_or(self.carry_score);
            self.restore = Some(SavedMap {
                money: m["money"].as_i64().unwrap_or(250) as i32,
                people: m["people"].as_f64().unwrap_or(100.0) as f32,
                people_max: m["people_max"].as_i64().unwrap_or(100) as i32,
                blocks: m["blocks"].as_u64().unwrap_or(0) as u32,
                wave: m["wave"].as_u64().unwrap_or(0) as u32,
                score: m["score"].as_i64().unwrap_or(0),
                towers: m["towers"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|t| (t[0].as_u64().unwrap_or(0) as usize, t[1].as_f64().unwrap_or(0.0) as f32, t[2].as_f64().unwrap_or(0.0) as f32, t[3].as_u64().unwrap_or(1) as u8))
                    .collect(),
                excluded: m["towers"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .iter()
                    .map(|t| t[4].as_array().map(|a| a.iter().filter_map(|i| i.as_u64()).map(|i| i as usize).collect()).unwrap_or_default())
                    .collect(),
            });
        }
        let level = self.level;
        match v["phase"].as_str().unwrap_or("playing") {
            "choose" => {
                self.game = None;
                self.screen = Screen::Choose;
            }
            "preview" => self.start_level(level, false),
            _ => self.start_level(level, true),
        }
        self.flash("Welcome back! Continuing where you left off.");
        true
    }

    /// Put a saved map's guns, money, people and wave back (called when the map starts).
    pub fn apply_restore(&mut self) {
        let Some(r) = self.restore.take() else { return };
        let Some(g) = self.game.as_mut() else { return };
        g.money = r.money;
        g.people = r.people;
        g.people_max = r.people_max;
        g.blocks = r.blocks;
        g.score = r.score;
        for (ti, (k, x, y, lvl)) in r.towers.into_iter().enumerate() {
            let kind = ALL_KINDS[k.min(ALL_KINDS.len() - 1)];
            g.restore_tower(kind, macroquad::math::vec2(x, y), lvl);
            if let (Some(t), Some(ex)) = (g.towers.last_mut(), r.excluded.get(ti)) {
                t.excluded = ex.iter().filter_map(|i| ALL_ZKINDS.get(*i).copied()).collect();
            }
        }
        // Replay the wave that was running.
        if r.wave > 0 {
            g.wave = r.wave - 1;
            g.start_next_wave();
        }
        g.sfx.clear();
        self.paused = true;
    }
}
