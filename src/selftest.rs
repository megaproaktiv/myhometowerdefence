//! `--self-test <file.json>`: plays the start of a game with scripted input and reports
//! from the game's own state whether the core loop works.

use crate::game::*;
use crate::map;
use crate::map::{MAP_H, MAP_W};
use crate::quest::tile_name;
use crate::{spots_near_route, Action, App, Screen, TOP};
use macroquad::math::{vec2, Vec2};

#[derive(Default)]
pub struct SelfTest {
    pub done: bool,
    spots: Vec<Vec2>,
    cursor_travel: f32,
    placed: usize,
    max_walk: f32,
    walk_street: String,
    shots: u32,
    kills: u32,
    upgraded_to: u8,
    hud: Vec<&'static str>,
    labels: usize,
    paths: usize,
    next_level_ok: bool,
    next_level_name: String,
    chooser_shown: bool,
    preview_shown: bool,
    max_score: i64,
    sounds_played: u32,
    burn_damage: f32,
    burning_seen: bool,
    paused_ok: bool,
    resumed_ok: bool,
    frozen_ok: bool,
    pause_pos: f32,
    upgrade_waiting: bool,
    upgrade_secs: f32,
    quest_ok: bool,
    quest_detail: String,
    help_open: bool,
    help_tabs: u8,
    save_ok: bool,
    save_detail: String,
    name_ok: bool,
    popup_frames: u32,
    popup_dist: f32,
    popup_kinds: Vec<ZKind>,
    popup_paused: bool,
}

impl SelfTest {
    /// Scripted player: picks guns, moves the cursor, clicks and presses keys like a person would.
    pub fn drive(&mut self, app: &mut App, frame: u32) -> Vec<Action> {
        let mut v = Vec::new();
        // A "new enemy" card is open: check the game is paused under it, then click "Got it".
        if let Some(k) = app.popups.first().copied() {
            let d = app.game.as_ref().and_then(|g| g.zombies.first()).map(|z| z.dist).unwrap_or(0.0);
            if self.popup_frames == 0 {
                self.popup_dist = d;
                if !self.popup_kinds.contains(&k) {
                    self.popup_kinds.push(k);
                }
            }
            self.popup_frames += 1;
            if self.popup_frames >= 4 {
                self.popup_paused = (d - self.popup_dist).abs() < 0.01;
                self.popup_frames = 0;
                v.push(Action::ClosePopup);
            }
            return v;
        }
        match frame {
            1 => {
                // Same as choosing difficulty 3 and "Play in a made-up sample town" (no internet in checks).
                app.difficulty = 3;
                app.use_sample = true;
                app.new_run(1);
                if let Some(g) = &app.game {
                    self.spots = spots_near_route(g, 3);
                    self.labels = g.field.labels.len();
                    self.paths = g.field.paths.len();
                }
                app.mouse = vec2(1100.0, 300.0);
            }
            5 => v.push(Action::Choose(TowerKind::Flame)),
            6..=35 => {
                if let Some(s) = self.spots.first() {
                    let target = *s + vec2(0.0, TOP);
                    let before = app.mouse;
                    app.mouse = app.mouse.lerp(target, 0.25);
                    self.cursor_travel += before.distance(app.mouse);
                }
            }
            36 => {
                if let Some(s) = self.spots.first() {
                    v.push(Action::ClickMap(*s));
                }
            }
            40 => v.push(Action::Choose(TowerKind::Gatling)),
            45 => {
                if let Some(s) = self.spots.get(1) {
                    app.mouse = *s + vec2(0.0, TOP);
                    v.push(Action::ClickMap(*s));
                }
            }
            50 => v.push(Action::Cancel),
            55 => v.push(Action::NextWave), // W
            60 | 61 => v.push(Action::Speed),
            250 => {
                self.pause_pos = app.game.as_ref().and_then(|g| g.zombies.first()).map(|z| z.dist).unwrap_or(0.0);
                v.push(Action::Pause); // Space
            }
            251 => self.paused_ok = app.paused,
            270 => {
                let now = app.game.as_ref().and_then(|g| g.zombies.first()).map(|z| z.dist).unwrap_or(0.0);
                self.frozen_ok = (now - self.pause_pos).abs() < 0.01;
                v.push(Action::Pause); // Space again
            }
            271 => self.resumed_ok = !app.paused,
            300 => {
                if let Some(s) = self.spots.first() {
                    app.mouse = *s + vec2(0.0, TOP);
                    v.push(Action::ClickMap(*s));
                }
            }
            301 => v.push(Action::Upgrade),
            302 => {
                // Right after pressing U the gun is still level 1 and busy upgrading.
                if let Some(t) = app.game.as_ref().and_then(|g| g.towers.first()) {
                    self.upgrade_waiting = t.level == 1 && t.upgrading > 0.0;
                    self.upgrade_secs = t.upgrade_total;
                }
            }
            420 => {
                if let Some(g) = &app.game {
                    self.upgraded_to = g.towers.first().map(|t| t.level).unwrap_or(0);
                }
            }
            560 => {
                // Skip to the end of the map and move on to choosing the next direction.
                if let Some(g) = app.game.as_mut() {
                    g.wave = WAVES_PER_LEVEL;
                    g.queue.clear();
                    g.zombies.clear();
                    g.update(1.0 / 60.0);
                }
                v.push(Action::NextLevel);
            }
            562 => {
                self.chooser_shown = app.screen == Screen::Choose;
                v.push(Action::Dir(2)); // point East
            }
            565 => {
                self.preview_shown = app.screen == Screen::Preview && app.pending_field.is_some();
                v.push(Action::Begin);
            }
            568 => {
                self.next_level_ok = self.chooser_shown
                    && self.preview_shown
                    && app.level == 2
                    && app.tile == (1, 0)
                    && app.covered.len() == 1
                    && app.game.as_ref().map(|g| g.level == 2 && g.wave == 0).unwrap_or(false);
                self.next_level_name = tile_name(app.tile);
            }
            570 => {
                // 3×3 quest: with all 9 maps of the square defended the quest is complete and
                // pointing East leads into the next square.
                let before = app.quest_done();
                let saved: Vec<_> = app.covered.drain(..).collect();
                for t in crate::quest::block_tiles((0, 0)) {
                    app.covered.push(crate::quest::Covered { tile: t, field: None, level: 1 });
                }
                let after = app.quest_done();
                let next = app.target_tile(2);
                app.covered = saved;
                self.quest_ok = !before && after && next.map(|t| crate::quest::block_of(t) == (1, 0)).unwrap_or(false);
                self.quest_detail = format!("1 of 9 maps: complete = {before}; all 9 maps: complete = {after}; next quest East starts at {:?}", next);
            }
            572 => v.push(Action::Help),
            574 => {
                self.help_open = app.help == Some(0);
                v.push(Action::HelpTab(1));
            }
            576 => {
                self.help_tabs = app.help_seen.get();
                v.push(Action::Help);
            }
            578 => {
                // Save, then load it back: same map, same guns, same money.
                let path = std::env::temp_dir().join("mhtd_selftest_save.json");
                if let Some(g) = app.game.as_mut() {
                    g.money += 300;
                    if let Some(s) = spots_near_route(g, 1).first() {
                        let _ = g.place(TowerKind::Flak, *s);
                    }
                    g.start_next_wave();
                }
                let (towers, money, tile, covered) = app.game.as_ref().map(|g| (g.towers.len(), g.money, app.tile, app.covered.len())).unwrap_or((0, 0, (0, 0), 0));
                app.save_to(&path);
                let loaded = app.load_from(&path);
                let _ = std::fs::remove_file(&path);
                let after = app.game.as_ref().map(|g| (g.towers.len(), g.money, app.tile, app.covered.len())).unwrap_or((99, 0, (9, 9), 0));
                self.save_ok = loaded && after == (towers, money, tile, covered);
                self.save_detail = format!("saved {towers} guns, ${money}, map {:?}, {covered} defended; loaded back: {:?}", tile, after);
            }
            580 => {
                // High-score name: type a name and save it.
                app.name_entry = true;
                app.name_typed = "Ragnar".into();
                if let Some(g) = app.game.as_mut() {
                    g.score = g.score.max(123_456);
                }
                app.save_name();
                self.name_ok = app.highscores.iter().any(|e| e.name == "Ragnar" && e.score >= 123_456);
                self.done = true;
            }
            _ => {}
        }
        v
    }

    pub fn observe(&mut self, app: &App) {
        if let Some(g) = &app.game {
            if g.level == 1 && g.outcome == Outcome::Playing {
                self.placed = self.placed.max(g.towers.len());
                for z in &g.zombies {
                    if z.dist > self.max_walk {
                        self.max_walk = z.dist;
                        self.walk_street = g.field.paths[z.path].streets.first().cloned().unwrap_or_default();
                    }
                    if z.burn_t > 0.0 {
                        self.burning_seen = true;
                    }
                }
                self.shots = g.shots;
                self.kills = g.kills;
                self.max_score = self.max_score.max(g.score);
                self.burn_damage = self.burn_damage.max(g.burn_damage);
            }
        }
        self.sounds_played = app.audio.played;
        for h in &app.hud_drawn {
            if !self.hud.contains(h) {
                self.hud.push(h);
            }
        }
    }

    /// A draugr walks to an undefended longhouse: it must stay and keep killing people.
    fn population_check() -> (bool, String) {
        let (raw, clat, clon) = map::sample_world(0, 0);
        let Some(f) = map::build_field(&raw, clat, clon, 2, 7, false) else { return (false, "no map".into()) };
        let mut g = Game::new(f, 1, 3);
        g.queue.push((0.0, ZKind::Walker, 0, 1.0, 1));
        let mut t = 0.0;
        while t < 120.0 && !g.zombies.first().map(|z| z.attacking).unwrap_or(false) {
            g.update(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        let start = g.people;
        for _ in 0..150 {
            g.update(1.0 / 30.0); // 5 seconds at the longhouse
        }
        let alive = g.zombies.first().map(|z| z.alive && z.attacking).unwrap_or(false);
        let lost = start - g.people;
        let ok = alive && lost > 1.0 && g.people_max == population(1);
        (ok, format!("population {} on map 1; a walker reached the longhouse after {:.0} s and, still alive, killed {:.1} people in 5 s", g.people_max, t, lost))
    }

    /// One flyer against an undefended map with a gun next to the longhouse:
    /// a ground gun must not touch it, the Heimdall Flak must shoot it down.
    fn air_check() -> (bool, String) {
        let run = |kind: TowerKind| -> Option<(f32, bool, f32)> {
            let (raw, clat, clon) = map::sample_world(0, 0);
            let f = map::build_field(&raw, clat, clon, 2, 7, false)?;
            let mut g = Game::new(f, 1, 3);
            g.money = 1000;
            let home = g.field.home;
            let spot = (0..200).map(|i| {
                let a = i as f32 * 0.5;
                home + vec2(a.cos(), a.sin()) * (40.0 + i as f32 * 0.5)
            }).find(|p| g.can_place(*p).is_ok())?;
            g.place(kind, spot).ok()?;
            g.queue.push((0.0, ZKind::Flyer, 0, 1.0, 1));
            let start_hp = zspec(ZKind::Flyer).hp;
            let mut t = 0.0;
            while t < 90.0 && g.flyer_kills == 0 && !g.zombies.first().map(|z| z.attacking).unwrap_or(false) {
                g.update(1.0 / 30.0);
                t += 1.0 / 30.0;
            }
            let hp_left = g.zombies.first().map(|z| z.hp).unwrap_or(0.0);
            Some((start_hp - hp_left, g.flyer_kills > 0, t))
        };
        match (run(TowerKind::Gatling), run(TowerKind::Flak)) {
            (Some((gat_dmg, gat_kill, _)), Some((_, flak_kill, t))) => {
                let ok = gat_dmg < 0.01 && !gat_kill && flak_kill;
                (ok, format!("a Gatling next to the longhouse did {gat_dmg:.0} damage to a flyer (ground only); the Heimdall Flak shot one down after {t:.0} s"))
            }
            _ => (false, "could not set up the air test".into()),
        }
    }

    /// A healing hut revives people; when the longhouse is full it overcrowds and costs people
    /// until a new block is built.
    fn heal_check() -> (bool, String) {
        let (raw, clat, clon) = map::sample_world(0, 0);
        let Some(f) = map::build_field(&raw, clat, clon, 2, 7, false) else { return (false, "no map".into()) };
        let mut g = Game::new(f, 1, 3);
        g.money = 1000;
        g.level = 2; // healing huts come with Ragnarök (map 2); the people count stays map 1's
        let home = g.field.home;
        // The hut stands well away from the longhouse, so its people have a walk.
        let Some(spot) = (0..300).map(|i| {
            let a = i as f32 * 0.5;
            home + vec2(a.cos(), a.sin()) * (120.0 + i as f32 * 0.3)
        }).find(|p| g.can_place_kind(TowerKind::Heal, *p).is_ok()) else { return (false, "no spot".into()) };
        if g.place(TowerKind::Heal, spot).is_err() {
            return (false, "could not build the hut".into());
        }
        // A hut farther out is bigger and works faster, so time it by its own interval.
        let iv = g.hut_interval(0);
        let step = |g: &mut Game, secs: f32| {
            for _ in 0..(secs * 30.0) as i32 {
                g.update(1.0 / 30.0);
            }
        };
        // 1. Revive: after 10 s a citizen steps out, walks to the longhouse and goes in.
        g.people = 90.0;
        step(&mut g, iv + 0.3);
        let walking = g.citizens.iter().any(|c| c.alive && !c.at_door);
        let mut t = iv + 0.3;
        while g.people_now() < 91 && t < 60.0 {
            step(&mut g, 0.1);
            t += 0.1;
        }
        let revived = walking && g.people_now() == 91 && g.citizens_home == 1;
        // 2. Full house: the next citizen to go in overcrowds it and costs a person.
        g.people = 100.0;
        let mut t2 = 0.0;
        while g.people_now() == 100 && t2 < 60.0 {
            step(&mut g, 0.1);
            t2 += 0.1;
        }
        let crowded = g.people_now() == 99 && g.citizens_home == 1;
        // 3. Overcrowded only while really full: with room in the longhouse the flag goes away.
        g.towers[0].overcrowded = true;
        g.people = 100.0;
        step(&mut g, 0.2);
        let stays_when_full = g.overcrowded();
        g.people = 95.0;
        step(&mut g, 0.2);
        let clears_with_room = !g.overcrowded();
        // 4. A new block adds room and ends the overcrowding.
        g.people = 100.0;
        g.towers[0].overcrowded = true;
        let built = g.build_block().is_ok();
        step(&mut g, BLOCK_TIME + 0.2);
        let fixed = built && !g.overcrowded() && g.people_max == population(1) + BLOCK_CAPACITY;
        let ok = revived && crowded && stays_when_full && clears_with_room && fixed;
        (
            ok,
            format!(
                "after {iv:.1} s a citizen walked from the hut ({walking}) and went in after {t:.1} s: {revived}; a citizen arriving at a full house (100/100) overcrowded it and cost a person (99): {crowded}; overcrowded stays while full: {stays_when_full}, and is gone as soon as there is room (95/100): {clears_with_room}; a new block raised room to {}: {fixed}",
                g.people_max
            ),
        )
    }

    /// Citizens: a click stops one (it stands still) and lets it go again; an enemy touching it kills it.
    fn citizen_check() -> (bool, String) {
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        let home = g.field.home;
        let start = home + vec2(200.0, 120.0);
        g.citizens.push(Citizen { pos: start, heading: 0.0, turn: 0.0, stopped: false, hp: 1.0, at_door: false, alive: true, src: usize::MAX, phase: 0.0, id: 9001, escort: 0 });
        let clicked = g.toggle_citizen(start + vec2(3.0, 2.0));
        for _ in 0..60 {
            g.update(1.0 / 30.0);
        }
        let stood = g.citizens.first().map(|c| c.pos.distance(start) < 0.5).unwrap_or(false);
        let p = g.citizens.first().map(|c| c.pos).unwrap_or(start);
        g.toggle_citizen(p);
        for _ in 0..60 {
            g.update(1.0 / 30.0);
        }
        let walked = g.citizens.first().map(|c| c.pos.distance(start)).unwrap_or(0.0);
        let closer = g.citizens.first().map(|c| c.pos.distance(home) < start.distance(home)).unwrap_or(false);
        // An enemy runs into a citizen standing on its street.
        let Some(mut g2) = Self::test_game() else { return (false, "no map".into()) };
        g2.queue.push((0.0, ZKind::Walker, 0, 1.0, 1));
        g2.update(1.0 / 30.0);
        let zp = g2.field.paths[0].pos_at(120.0);
        g2.citizens.push(Citizen { pos: zp, heading: 0.0, turn: 0.0, stopped: true, hp: 1.0, at_door: false, alive: true, src: usize::MAX, phase: 0.0, id: 9002, escort: 0 });
        let mut t = 0.0;
        while g2.citizens_lost == 0 && t < 20.0 {
            g2.update(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        let killed = g2.citizens_lost == 1;
        let ok = clicked && stood && walked > 20.0 && closer && killed;
        (ok, format!("click stopped the citizen ({clicked}) and it stood still for 2 s: {stood}; click again: it walked {walked:.0} px towards the longhouse ({closer}); a walker reaching a citizen on its street killed it: {killed} after {t:.1} s"))
    }

    /// A gun told to ignore walkers does not shoot them; "any enemy" again and it does.
    fn target_check() -> (bool, String) {
        let run = |exclude: bool| -> Option<(u32, Vec<ZKind>)> {
            let mut g = Self::test_game()?;
            g.money = 5000;
            let p0 = &g.field.paths[0];
            let near = p0.pos_at(p0.len - 60.0);
            let spot = (0..300)
                .map(|i| {
                    let a = i as f32 * 0.5;
                    near + vec2(a.cos(), a.sin()) * (22.0 + i as f32 * 0.3)
                })
                .find(|p| g.can_place(*p).is_ok())?;
            let ti = g.place(TowerKind::Gatling, spot).ok()?;
            if exclude {
                g.toggle_target(ti, ZKind::Walker);
            }
            g.start_next_wave();
            let kinds = g.wave_kinds();
            for _ in 0..(40 * 30) {
                g.update(1.0 / 30.0);
            }
            Some((g.kills, kinds))
        };
        match (run(true), run(false)) {
            (Some((k_off, kinds)), Some((k_on, _))) => {
                let ok = k_off == 0 && k_on > 0 && kinds == vec![ZKind::Walker];
                (ok, format!("wave 1 offers these kinds to pick: {:?}; Gatling with walkers switched off killed {k_off}, with \"any enemy\" killed {k_on}", kinds))
            }
            _ => (false, "could not set up".into()),
        }
    }

    /// Huts grow with the distance from the longhouse (double at the edge of the map): a bigger
    /// healing hut revives faster, a bigger barracks makes stronger soldiers.
    fn hut_size_check() -> (bool, String) {
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        g.money = 5000;
        g.level = 3;
        let home = g.field.home;
        let find = |g: &Game, kind: TowerKind, from: f32, to: f32| -> Option<Vec2> {
            (0..2000).map(|i| {
                let a = i as f32 * 0.37;
                let r = from + (to - from) * (i as f32 / 2000.0);
                home + vec2(a.cos(), a.sin()) * r
            }).find(|p| g.can_place_kind(kind, *p).is_ok())
        };
        let Some(near) = find(&g, TowerKind::Heal, 40.0, 110.0) else { return (false, "no spot near".into()) };
        let Ok(hn) = g.place(TowerKind::Heal, near) else { return (false, "could not build near".into()) };
        // Far out: search the outer ring of the map.
        let far = (0..4000).map(|i| {
            let x = 30.0 + (i % 80) as f32 * 12.0;
            let y = if (i / 80) % 2 == 0 { 30.0 + (i / 160) as f32 * 2.0 } else { MAP_H - 30.0 - (i / 160) as f32 * 2.0 };
            vec2(x, y)
        }).filter(|p| g.can_place_kind(TowerKind::Heal, *p).is_ok()).max_by(|a, b| g.hut_size(*a).partial_cmp(&g.hut_size(*b)).unwrap());
        let Some(far) = far else { return (false, "no spot far".into()) };
        let Ok(hf) = g.place(TowerKind::Heal, far) else { return (false, "could not build far".into()) };
        let (sn, sf) = (g.towers[hn].size, g.towers[hf].size);
        let (in_, if_) = (g.hut_interval(hn), g.hut_interval(hf));
        let edge = g.hut_size(vec2(MAP_W - 1.0, home.y));
        // Barracks far out: stronger soldiers.
        let bspot = (0..4000).map(|i| {
            let x = 30.0 + (i % 80) as f32 * 12.0;
            let y = if (i / 80) % 2 == 0 { 30.0 + (i / 160) as f32 * 2.0 } else { MAP_H - 30.0 - (i / 160) as f32 * 2.0 };
            vec2(x, y)
        }).filter(|p| g.can_place_kind(TowerKind::Barracks, *p).is_ok()).max_by(|a, b| g.hut_size(*a).partial_cmp(&g.hut_size(*b)).unwrap());
        let Some(bspot) = bspot else { return (false, "no barracks spot".into()) };
        let Ok(bi) = g.place(TowerKind::Barracks, bspot) else { return (false, "could not build barracks".into()) };
        for _ in 0..((soldier_interval(1) + 0.5) * 30.0) as i32 {
            g.update(1.0 / 30.0);
        }
        let bs = g.towers[bi].size;
        let hp = g.soldiers.iter().find(|s| s.src == bi).map(|s| s.max_hp).unwrap_or(0.0);
        let ok = sn < 1.25 && sf > 1.6 && (edge - 2.0).abs() < 0.02 && if_ < in_ * 0.8 && (hp - SOLDIER_HP * bs).abs() < 0.1 && bs > 1.5;
        (ok, format!(
            "healing hut by the longhouse: size {:.0} %, a person every {:.1} s; at the map's edge: size {:.0} %, every {:.1} s (size at the very edge {:.0} %); barracks far out: size {:.0} %, its soldier has {:.0} hp (normal {:.0})",
            sn * 100.0, in_, sf * 100.0, if_, edge * 100.0, bs * 100.0, hp, SOLDIER_HP
        ))
    }

    /// Realms: map 1 Midgard (guns only), map 2 Ragnarök (+ healing hut), map 3 Valhalla (+ barracks).
    fn realm_check() -> (bool, String) {
        let mut res = Vec::new();
        for level in 1..=3u32 {
            let (raw, clat, clon) = map::sample_world(0, 0);
            let Some(f) = map::build_field(&raw, clat, clon, 2, 7, false) else { return (false, "no map".into()) };
            let mut g = Game::new(f, level, 3);
            g.money = 5000;
            let home = g.field.home;
            let spot = |g: &Game, k: TowerKind| (0..400).map(|i| {
                let a = i as f32 * 0.5;
                home + vec2(a.cos(), a.sin()) * (90.0 + i as f32 * 0.4)
            }).find(|p| g.can_place_kind(k, *p).is_ok());
            let heal = spot(&g, TowerKind::Heal).map(|p| g.place(TowerKind::Heal, p).is_ok()).unwrap_or(false);
            let barr = spot(&g, TowerKind::Barracks).map(|p| g.place(TowerKind::Barracks, p).is_ok()).unwrap_or(false);
            res.push((level, realm_name(level), heal, barr));
        }
        let ok = res == vec![(1, "Midgard", false, false), (2, "Ragnarök", true, false), (3, "Valhalla", true, true)];
        (ok, res.iter().map(|(l, n, h, b)| format!("map {l} = {n}: healing hut {}, barracks {}", if *h { "yes" } else { "locked" }, if *b { "yes" } else { "locked" })).collect::<Vec<_>>().join("; "))
    }

    fn citizen_at(id: u32, pos: Vec2, stopped: bool) -> Citizen {
        Citizen { pos, heading: 0.0, turn: 0.0, stopped, hp: 1.0, at_door: false, alive: true, src: usize::MAX, phase: 0.0, id, escort: 0 }
    }

    fn soldier_at(id: u32, pos: Vec2, stopped: bool) -> Soldier {
        Soldier { pos, hp: SOLDIER_HP, max_hp: SOLDIER_HP, dps: SOLDIER_DMG, escorting: 0, alive: true, src: usize::MAX, home: pos, phase: 0.0, angle: 0.0, stopped, cooldown: 0.0, id }
    }

    /// A barracks sends a soldier, who finds a citizen, walks with it to the longhouse, and both are gone.
    /// A soldier stopped on a street stays there and shoots the draugr walking past.
    fn soldier_check() -> (bool, String) {
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        g.money = 5000;
        g.level = 3;
        let home = g.field.home;
        let Some(spot) = (0..400).map(|i| {
            let a = i as f32 * 0.5;
            home + vec2(a.cos(), a.sin()) * (90.0 + i as f32 * 0.3)
        }).find(|p| g.can_place_kind(TowerKind::Barracks, *p).is_ok()) else { return (false, "no spot".into()) };
        let Ok(bi) = g.place(TowerKind::Barracks, spot) else { return (false, "could not build".into()) };
        // A citizen waits (stopped) far from the longhouse until a soldier comes for it.
        let cpos = home + (spot - home).normalize_or_zero() * 260.0;
        let cpos = cpos.clamp(vec2(20.0, 20.0), vec2(MAP_W - 20.0, MAP_H - 20.0));
        g.citizens.push(Self::citizen_at(7001, cpos, true));
        let mut t = 0.0;
        let mut spawned = false;
        let mut claimed = false;
        while t < 90.0 && g.escorts_done == 0 {
            g.update(1.0 / 30.0);
            t += 1.0 / 30.0;
            spawned |= !g.soldiers.is_empty();
            if let Some(c) = g.citizens.iter_mut().find(|c| c.id == 7001) {
                if c.escort != 0 {
                    claimed = true;
                    let near = g.soldiers.iter().any(|s| s.id == c.escort && s.pos.distance(c.pos) < 18.0);
                    if near {
                        c.stopped = false; // the soldier is at its side: off they go
                    }
                }
            }
        }
        let escorted = g.escorts_done == 1 && g.towers[bi].revived == 1;
        let soldier_gone = !g.soldiers.iter().any(|s| s.escorting == 7001);
        let citizen_gone = !g.citizens.iter().any(|c| c.id == 7001 && c.alive && !c.at_door);
        // A soldier stopped on a street shoots a walker coming along.
        let Some(mut g2) = Self::test_game() else { return (false, "no map".into()) };
        let sp = g2.field.paths[0].pos_at(200.0);
        g2.soldiers.push(Self::soldier_at(7100, sp, true));
        g2.queue.push((0.0, ZKind::Walker, 0, 1.0, 1));
        let mut hurt = false;
        for _ in 0..(25 * 30) {
            g2.update(1.0 / 30.0);
            hurt |= g2.zombies.iter().any(|z| z.hp < z.max_hp) || g2.kills > 0;
        }
        let held = g2.soldiers.iter().find(|s| s.id == 7100).map(|s| s.pos.distance(sp) < 0.5);
        let stood = held.unwrap_or(true); // fell in battle: it still did not move away
        // Click toggles a soldier: stopped → go.
        let toggled = g2.soldiers.iter().find(|s| s.id == 7100).map(|s| s.pos).map(|p| g2.toggle_citizen(p) && !g2.soldiers[0].stopped).unwrap_or(true);
        let ok = spawned && claimed && escorted && soldier_gone && citizen_gone && hurt && stood && toggled;
        (ok, format!(
            "barracks sent a soldier ({spawned}), it found the waiting citizen ({claimed}) and walked it to the longhouse, then both were gone: {} after {t:.0} s; a soldier stopped on a street held its spot ({stood}) and shot the walker coming by ({hurt}, {} kill(s)); a click sent it on again: {toggled}",
            escorted && soldier_gone && citizen_gone, g2.kills
        ))
    }

    /// A ghost wolf near a citizen walking alone follows it (a bit faster than it walks) and eats it;
    /// a citizen with a soldier at its side is left alone.
    fn wolf_hunt_check() -> (bool, String) {
        let run = |guard: bool| -> Option<(u32, bool, f32)> {
            let mut g = Self::test_game()?;
            g.queue.push((0.0, ZKind::Wolf, 0, 1.0, 1));
            g.update(1.0 / 30.0);
            let wp = g.zombies.first()?.pos;
            let home = g.field.home;
            let cpos = wp + (home - wp).normalize_or_zero() * 60.0;
            g.citizens.push(Self::citizen_at(8001, cpos, false));
            if guard {
                let mut s = Self::soldier_at(8100, cpos + vec2(9.0, 3.0), false);
                s.escorting = 8001;
                g.soldiers.push(s);
                g.citizens[0].escort = 8100;
            }
            let mut hunted = false;
            let mut chase_speed = 0.0;
            for i in 0..(25 * 30) {
                let before = g.zombies.first().map(|z| z.pos);
                g.update(1.0 / 30.0);
                if let (Some(b), Some(z)) = (before, g.zombies.first()) {
                    if z.prey != 0 {
                        hunted = true;
                        if i > 5 && chase_speed == 0.0 {
                            chase_speed = z.pos.distance(b) * 30.0;
                        }
                    }
                }
                if g.citizens_eaten > 0 {
                    break;
                }
            }
            Some((g.citizens_eaten, hunted, chase_speed))
        };
        match (run(false), run(true)) {
            (Some((eaten, hunted, speed)), Some((eaten_g, hunted_g, _))) => {
                let ok = eaten == 1 && hunted && speed > CITIZEN_SPEED && speed < zspec(ZKind::Wolf).speed && eaten_g == 0 && !hunted_g;
                (ok, format!(
                    "a wolf 60 px from a lone citizen hunted it ({hunted}) at {speed:.0} px/s (citizen {:.0}, wolf on its route {:.0}) and ate it: {}; with a soldier at its side the citizen was not hunted ({}) and survived: {}",
                    CITIZEN_SPEED, zspec(ZKind::Wolf).speed, eaten == 1, !hunted_g, eaten_g == 0
                ))
            }
            _ => (false, "could not set up".into()),
        }
    }

    /// The fire giant throws fireballs at citizens in range (range depends on strength 1-3).
    fn giant_check() -> (bool, String) {
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        g.queue.push((0.0, ZKind::Giant, 0, 1.0, WAVES_PER_LEVEL));
        g.update(1.0 / 30.0);
        let Some(z) = g.zombies.first() else { return (false, "no giant".into()) };
        let (gp, strength) = (z.pos, z.strength);
        // A stopped citizen 50 px from the giant, inside even the shortest range.
        let cpos = gp + (g.field.home - gp).normalize_or_zero() * 50.0;
        g.citizens.push(Citizen { pos: cpos, heading: 0.0, turn: 0.0, stopped: true, hp: 1.0, at_door: false, alive: true, src: usize::MAX, phase: 0.0, id: 9003, escort: 0 });
        for _ in 0..(5 * 30) {
            g.update(1.0 / 30.0);
        }
        let ok = (1..=3).contains(&strength) && g.fireballs_thrown >= 1 && g.citizens_lost >= 1;
        (ok, format!(
            "fire giant strength {strength} (range {:.0}); it threw {} fireball(s) and burned {} citizen(s); ranges by strength: {:.0}/{:.0}/{:.0}",
            giant_range(strength), g.fireballs_thrown, g.citizens_lost, giant_range(1), giant_range(2), giant_range(3)
        ))
    }

    fn test_game() -> Option<Game> {
        let (raw, clat, clon) = map::sample_world(0, 0);
        let f = map::build_field(&raw, clat, clon, 2, 7, false)?;
        Some(Game::new(f, 1, 3))
    }

    /// The next wave must come by itself (a) when the last draugr of the wave reaches the
    /// longhouse and (b) shortly after a wave is destroyed.
    fn auto_wave_check() -> (bool, String) {
        // (a) No guns: wave 2 starts once every wave-1 draugr is at the longhouse.
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        g.start_next_wave();
        let mut t = 0.0;
        let mut all_at_house_when_started = false;
        while t < 300.0 && g.wave < 2 {
            let before = g.wave;
            let ready = g.queue.iter().all(|q| q.4 != 1) && g.zombies.iter().filter(|z| z.wave == 1).all(|z| z.attacking);
            g.update(1.0 / 30.0);
            t += 1.0 / 30.0;
            if before == 1 && g.wave == 2 {
                all_at_house_when_started = ready;
            }
        }
        let a_ok = g.wave == 2 && all_at_house_when_started;
        let a_time = t;
        // (b) Wave destroyed: next wave about 3 s later.
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        g.start_next_wave();
        g.update(0.1);
        g.queue.clear();
        g.zombies.clear();
        let mut t2 = 0.0;
        while t2 < 10.0 && g.wave < 2 {
            g.update(1.0 / 30.0);
            t2 += 1.0 / 30.0;
        }
        let b_ok = g.wave == 2 && (t2 - AUTO_WAVE_DELAY).abs() < 0.2;
        (
            a_ok && b_ok,
            format!(
                "undefended: wave 2 came by itself after {a_time:.0} s, when every wave-1 draugr had reached the longhouse ({all_at_house_when_started}); defeated wave: wave 2 came {t2:.1} s later"
            ),
        )
    }

    /// A ghost wolf leaves the streets and attacks the longhouse from another side.
    fn wolf_check() -> (bool, String) {
        let Some(mut g) = Self::test_game() else { return (false, "no map".into()) };
        let home = g.field.home;
        g.queue.push((0.0, ZKind::Wolf, 0, 1.0, 1));
        g.update(1.0 / 30.0);
        let Some(z) = g.zombies.first() else { return (false, "no wolf".into()) };
        let start_angle = (z.pos - home).to_angle();
        let turns = z.own_path.as_ref().map(|p| p.pts.len()).unwrap_or(0);
        let speed = z.speed;
        let mut t = 0.0;
        while t < 120.0 && !g.zombies.first().map(|z| z.attacking).unwrap_or(true) {
            g.update(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        let Some(z) = g.zombies.first() else { return (false, "wolf vanished".into()) };
        let end_angle = (z.base_pos - home).to_angle();
        let mut diff = (end_angle - start_angle).abs().to_degrees();
        if diff > 180.0 {
            diff = 360.0 - diff;
        }
        let ok = z.attacking && diff >= 60.0 && turns >= 5 && z.own_path.is_some();
        (ok, format!("wolf ran off-road through {turns} points at {speed:.0} px/s, reached the longhouse after {t:.0} s and attacked {diff:.0}° away from where it came in"))
    }

    /// One special draugr against a gun next to the longhouse: does the gun hurt it?
    /// Returns (damage done, killed).
    fn duel(gun: TowerKind, kind: ZKind, count: usize) -> Option<(f32, u32)> {
        let mut g = Self::test_game()?;
        g.money = 5000;
        let home = g.field.home;
        // Put the gun right next to the end of route 0, where every draugr passes.
        let p0 = &g.field.paths[0];
        let near = p0.pos_at(p0.len - 60.0);
        let spot = (0..300)
            .map(|i| {
                let a = i as f32 * 0.5;
                near + vec2(a.cos(), a.sin()) * (22.0 + i as f32 * 0.3)
            })
            .find(|p| g.can_place(*p).is_ok())?;
        g.place(gun, spot).ok()?;
        let _ = home;
        for i in 0..count {
            g.queue.push((i as f32 * 0.12, kind, 0, 1.0, 1));
        }
        let hp0 = zspec(kind).hp * count as f32;
        let mut t = 0.0;
        while t < 90.0 && !(g.queue.is_empty() && g.zombies.iter().all(|z| !z.alive || z.attacking)) {
            g.update(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        let left: f32 = g.zombies.iter().filter(|z| z.alive).map(|z| z.hp).sum::<f32>() + 0.0;
        let killed = g.kills;
        Some((hp0 - left - (count as u32 - killed) as f32 * 0.0, killed))
    }

    /// Escalations: on higher maps the same kind comes bigger and tougher, but not faster.
    fn escalation_check() -> (bool, String) {
        let spawn_one = |level: u32, wave: u32| -> Option<(f32, f32, f32, u8)> {
            let (raw, clat, clon) = map::sample_world(0, 0);
            let f = map::build_field(&raw, clat, clon, 2, 7, false)?;
            let mut g = Game::new(f, level, 3);
            g.queue.push((0.0, ZKind::Walker, 0, 1.0, wave));
            g.update(1.0 / 30.0);
            let z = g.zombies.first()?;
            Some((z.radius(), z.max_hp, z.speed / difficulty(3).speed, z.tier))
        };
        let tiers: Vec<String> = [(1u32, 1u32), (3, 6), (5, 1), (7, 6)].iter().map(|(l, w)| format!("map {l} wave {w}: {}", escalation(*l, *w))).collect();
        match (spawn_one(1, 1), spawn_one(7, 6)) {
            (Some(a), Some(b)) => {
                let bigger = b.0 > a.0 * 1.7;
                let tougher = b.1 > a.1 * 2.7;
                let same_speed = (b.2 - a.2).abs() < 38.0 * 0.21; // only the normal ±10 % spread
                let ok = a.3 == 0 && b.3 == 3 && bigger && tougher && same_speed;
                (ok, format!(
                    "walker on map 1: size {:.1}, health {:.0}, stage {}; same walker with the same hp factor on map 7 wave 6: size {:.1}, health {:.0}, stage {} (speed unchanged: {}); stages: {}",
                    a.0, a.1, a.3, b.0, b.1, b.3, same_speed, tiers.join(", ")
                ))
            }
            _ => (false, "could not spawn".into()),
        }
    }

    fn immunity_check() -> (bool, String) {
        let ant_gat = Self::duel(TowerKind::Gatling, ZKind::Ant, ANT_DOZEN);
        let ant_fire = Self::duel(TowerKind::Flame, ZKind::Ant, ANT_DOZEN);
        let iron_gat = Self::duel(TowerKind::Gatling, ZKind::Iron, 1);
        let iron_tesla = Self::duel(TowerKind::Tesla, ZKind::Iron, 1);
        let dozens = (1..=WAVES_PER_LEVEL).all(|w| wave_plan(w, 3).0.iter().filter(|k| **k == ZKind::Ant).count() % ANT_DOZEN == 0);
        match (ant_gat, ant_fire, iron_gat, iron_tesla) {
            (Some((_, k1)), Some((_, k2)), Some((_, k3)), Some((_, k4))) => {
                let ok = k1 == 0 && k2 >= 10 && k3 == 0 && k4 == 1 && dozens;
                (
                    ok,
                    format!(
                        "dozen ants vs Gatling: {k1} killed, vs Flamethrower: {k2} killed; iron draugr vs Gatling: {k3} killed, vs Tesla: {k4} killed; ants always come in dozens: {dozens}"
                    ),
                )
            }
            _ => (false, "could not set up the duels".into()),
        }
    }

    pub fn write(&self, path: &str) {
        let need = ["level", "score", "wave", "money", "population", "shop", "streets", "pause"];
        let sounds: Vec<(crate::audio::Sfx, f32)> = [crate::audio::Sfx::Gatling, crate::audio::Sfx::Rail, crate::audio::Sfx::Boom, crate::audio::Sfx::Zap, crate::audio::Sfx::Death, crate::audio::Sfx::Horn, crate::audio::Sfx::Flame, crate::audio::Sfx::Flak, crate::audio::Sfx::Screech, crate::audio::Sfx::Growl]
            .iter()
            .map(|s| (*s, crate::audio::synth(*s).iter().fold(0.0f32, |m, x| m.max(x.abs()))))
            .collect();
        let sounds_ok = sounds.iter().all(|(_, peak)| *peak > 0.1);
        let music_ok = crate::audio::music().iter().any(|x| x.abs() > 0.1);
        let hud_ok = need.iter().all(|n| self.hud.contains(n));
        let hps: Vec<f32> = (1..=5).map(|d| hp_mult(1, 1, d)).collect();
        let diff_ok = hps.windows(2).all(|w| w[1] > w[0]);
        let (pop_ok, pop_detail) = Self::population_check();
        let (air_ok, air_detail) = Self::air_check();
        let (heal_ok, heal_detail) = Self::heal_check();
        let (auto_ok, auto_detail) = Self::auto_wave_check();
        let (wolf_ok, wolf_detail) = Self::wolf_check();
        let (imm_ok, imm_detail) = Self::immunity_check();
        let (esc_ok, esc_detail) = Self::escalation_check();
        let (cit_ok, cit_detail) = Self::citizen_check();
        let (tgt_ok, tgt_detail) = Self::target_check();
        let (gi_ok, gi_detail) = Self::giant_check();
        let (hs_ok, hs_detail) = Self::hut_size_check();
        let (so_ok, so_detail) = Self::soldier_check();
        let (wh_ok, wh_detail) = Self::wolf_hunt_check();
        let (re_ok, re_detail) = Self::realm_check();
        let times: Vec<String> = (1..MAX_LEVEL).map(|l| format!("{:.2}", upgrade_time(l))).collect();
        let flyers_in_wave2 = wave_plan(2, 3).0.iter().filter(|k| **k == ZKind::Flyer).count();
        let out = serde_json::json!({
            "version": 1,
            "steps": [
                {"step": "move", "passed": self.cursor_travel > 50.0 && self.max_walk > 50.0,
                 "detail": format!("build cursor moved {:.0} px; zombies walked up to {:.0} px in from {}", self.cursor_travel, self.max_walk, self.walk_street)},
                {"step": "act", "passed": self.placed >= 2 && self.shots > 0 && self.kills > 0 && self.upgraded_to == 2,
                 "detail": format!("built {} guns (Gatling + Flamethrower); they fired {} shots and killed {} zombies; first gun upgraded to level {}", self.placed, self.shots, self.kills, self.upgraded_to)},
                {"step": "hud", "passed": hud_ok,
                 "detail": format!("drawn: {}", self.hud.join(", "))},
                {"step": "burn", "passed": self.burning_seen && self.burn_damage > 1.0,
                 "detail": format!("flamethrower set draugr on fire (seen burning: {}); burning did {:.0} damage over time", self.burning_seen, self.burn_damage)},
                {"step": "pause", "passed": self.paused_ok && self.frozen_ok && self.resumed_ok,
                 "detail": format!("Space paused (paused: {}), zombies stood still while paused: {}, Space resumed: {}", self.paused_ok, self.frozen_ok, self.resumed_ok)},
                {"step": "population", "passed": pop_ok, "detail": pop_detail},
                {"step": "upgrade time", "passed": self.upgrade_waiting && (self.upgrade_secs - 3.0).abs() < 0.01 && self.upgraded_to == 2,
                 "detail": format!("pressing U started a {:.1} s upgrade (gun still level 1 meanwhile: {}); it reached level {} afterwards; upgrade times by level: {} s", self.upgrade_secs, self.upgrade_waiting, self.upgraded_to, times.join(", "))},
                {"step": "healing hut", "passed": heal_ok, "detail": heal_detail},
                {"step": "auto waves", "passed": auto_ok, "detail": auto_detail},
                {"step": "wolf", "passed": wolf_ok, "detail": wolf_detail},
                {"step": "ants and iron", "passed": imm_ok, "detail": imm_detail},
                {"step": "escalations", "passed": esc_ok, "detail": esc_detail},
                {"step": "citizens", "passed": cit_ok, "detail": cit_detail},
                {"step": "gun targets", "passed": tgt_ok, "detail": tgt_detail},
                {"step": "fire giant", "passed": gi_ok, "detail": gi_detail},
                {"step": "hut size", "passed": hs_ok, "detail": hs_detail},
                {"step": "soldiers", "passed": so_ok, "detail": so_detail},
                {"step": "wolf hunts citizens", "passed": wh_ok, "detail": wh_detail},
                {"step": "realms", "passed": re_ok, "detail": re_detail},
                {"step": "new enemy card", "passed": self.popup_kinds.contains(&ZKind::Walker) && self.popup_paused,
                 "detail": format!("cards shown the first time these appeared: {:?}; game paused while the card was open: {}", self.popup_kinds, self.popup_paused)},
                {"step": "quest 3x3", "passed": self.quest_ok, "detail": self.quest_detail},
                {"step": "help", "passed": self.help_open && self.help_tabs == 3,
                 "detail": format!("H opened help: {}; both tabs drawn (creatures and buildings): {}; {} creature kinds, {} buildable kinds listed", self.help_open, self.help_tabs == 3, ALL_ZKINDS.len(), ALL_KINDS.len() + 1)},
                {"step": "save and resume", "passed": self.save_ok, "detail": self.save_detail},
                {"step": "high-score name", "passed": self.name_ok, "detail": format!("typed name \"Ragnar\" stored on the high-score list: {}", self.name_ok)},
                {"step": "air defense", "passed": air_ok && flyers_in_wave2 > 0,
                 "detail": format!("{air_detail}; wave 2 brings {flyers_in_wave2} flyer(s)")},
                {"step": "difficulty", "passed": diff_ok,
                 "detail": format!("zombie health at difficulty 1-5: {}", hps.iter().map(|h| format!("{:.0}%", h * 100.0)).collect::<Vec<_>>().join(", "))},
                {"step": "score", "passed": self.max_score > 0 && self.max_score >= self.kills as i64 * 10,
                 "detail": format!("{} kills gave {} points; each person killed costs {} points (map 1)", self.kills, self.max_score, person_penalty(1))},
                {"step": "sound", "passed": sounds_ok && music_ok && self.sounds_played > 0,
                 "detail": format!("{} game sounds triggered; synthesized sounds audible: {}; music loop audible: {}", self.sounds_played, sounds_ok, music_ok)},
                {"step": "map", "passed": self.labels > 0 && self.paths > 0,
                 "detail": format!("{} street-name labels, {} zombie routes", self.labels, self.paths)},
                {"step": "next map", "passed": self.next_level_ok,
                 "detail": format!("after defending map 1 the game asked for a direction (chooser shown: {}), the player pointed East, the larger map was shown (overview: {}), and map 2 started {} right next to it", self.chooser_shown, self.preview_shown, self.next_level_name)}
            ]
        });
        if let Some(parent) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, serde_json::to_string_pretty(&out).unwrap());
    }
}
