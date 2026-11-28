//! The simulation: building, waves, zombies walking, guns firing, burning, and draugr that reach
//! the longhouse staying there and killing people until they are destroyed.

use crate::audio::Sfx;
use crate::game::*;
use crate::map::{seg_dist, Field, MAP_H, MAP_W};
use macroquad::color::Color;
use macroquad::math::{vec2, Vec2};
use macroquad::rand::gen_range;

impl Game {
    pub fn new(field: Field, level: u32, diff: u32) -> Game {
        let mut g = Game::blank(field, level, diff);
        // Entering a new realm: say what it brings.
        let news = match level {
            2 => Some("RAGNARÖK — Eir's Healing Hut [7] unlocked!"),
            3 => Some("VALHALLA — Einherjar Barracks [8] unlocked!"),
            _ => None,
        };
        if let Some(s) = news {
            let p = g.field.home - vec2(0.0, 70.0);
            g.fx.push(Fx::Text { p, s: s.into(), ttl: 6.0, color: Color::new(1.0, 0.85, 0.3, 1.0) });
        }
        g
    }

    fn blank(field: Field, level: u32, diff: u32) -> Game {
        Game {
            field,
            level,
            diff,
            towers: Vec::new(),
            zombies: Vec::new(),
            shells: Vec::new(),
            fx: Vec::new(),
            money: start_money(level, diff),
            people: population(level) as f32,
            people_max: population(level),
            wave: 0,
            queue: Vec::new(),
            bonus_pending: None,
            outcome: Outcome::Playing,
            time: 0.0,
            shots: 0,
            hits: 0,
            kills: 0,
            leaked: 0,
            burn_damage: 0.0,
            sfx: Vec::new(),
            score: 0,
            penalty_acc: 0.0,
            lost_acc: 0.0,
            flyer_warned: false,
            flyer_kills: 0,
            blocks: 0,
            block_build: 0.0,
            revived: 0,
            auto_timer: None,
            auto_reason: "",
            auto_waves: 0,
            ant_warned: false,
            iron_warned: false,
            spawned_kinds: Vec::new(),
            citizens: Vec::new(),
            fireballs: Vec::new(),
            door_timer: 0.0,
            citizens_lost: 0,
            citizens_home: 0,
            fireballs_thrown: 0,
            soldiers: Vec::new(),
            next_id: 1,
            escorts_done: 0,
            citizens_eaten: 0,
        }
    }

    /// Add points, scaled by the difficulty.
    pub fn add_points(&mut self, p: i64) {
        self.score += (p as f32 * difficulty(self.diff).score).round() as i64;
    }

    pub fn zombies_left(&self) -> usize {
        self.zombies.iter().filter(|z| z.alive).count() + self.queue.len()
    }

    pub fn attackers(&self) -> usize {
        self.zombies.iter().filter(|z| z.alive && z.attacking).count()
    }

    pub fn people_now(&self) -> i32 {
        self.people.ceil().max(0.0) as i32
    }

    pub fn can_place(&self, p: Vec2) -> Result<(), &'static str> {
        self.can_place_r(p, TOWER_RADIUS)
    }

    /// Size of a hut built at `p`: 1.0 right by the longhouse, growing with the distance, 2.0 at the
    /// edge of the map square (the edge in the direction of the hut).
    pub fn hut_size(&self, p: Vec2) -> f32 {
        let home = self.field.home;
        let d = p - home;
        let dist = d.length();
        if dist < 1.0 {
            return 1.0;
        }
        let u = d / dist;
        let tx = if u.x > 1e-4 { (MAP_W - home.x) / u.x } else if u.x < -1e-4 { -home.x / u.x } else { f32::INFINITY };
        let ty = if u.y > 1e-4 { (MAP_H - home.y) / u.y } else if u.y < -1e-4 { -home.y / u.y } else { f32::INFINITY };
        let edge = tx.min(ty).max(1.0);
        1.0 + (dist / edge).clamp(0.0, 1.0)
    }

    /// Footprint of a building of this kind at `p` (huts are bigger further out).
    pub fn footprint(&self, kind: TowerKind, p: Vec2) -> f32 {
        if is_hut(kind) {
            build_radius(self.hut_size(p))
        } else {
            TOWER_RADIUS
        }
    }

    pub fn can_place_kind(&self, kind: TowerKind, p: Vec2) -> Result<(), &'static str> {
        self.can_place_r(p, self.footprint(kind, p))
    }

    fn can_place_r(&self, p: Vec2, r: f32) -> Result<(), &'static str> {
        if p.x < r || p.y < r || p.x > MAP_W - r || p.y > MAP_H - r {
            return Err("Too close to the edge");
        }
        for &(a, b, hw) in &self.field.segs {
            if seg_dist(p, a, b) < hw + r - 3.0 {
                return Err("Can't build on a street");
            }
        }
        if p.distance(self.field.home) < 34.0 {
            return Err("Too close to the longhouse");
        }
        if self.towers.iter().any(|t| t.pos.distance(p) < r + build_radius(t.size) + 2.0) {
            return Err("Another building is in the way");
        }
        Ok(())
    }

    /// Seconds between two citizens from healing hut `i` (bigger huts are faster).
    pub fn hut_interval(&self, i: usize) -> f32 {
        let t = &self.towers[i];
        match t.kind {
            TowerKind::Barracks => soldier_interval(t.level),
            _ => heal_interval(t.level) / t.size,
        }
    }

    pub fn place(&mut self, kind: TowerKind, p: Vec2) -> Result<usize, &'static str> {
        let cost = base(kind).cost;
        if self.level < unlock_level(kind) {
            return Err(if kind == TowerKind::Barracks { "Barracks unlock in Valhalla (map 3)" } else { "Healing huts unlock in Ragnarök (map 2)" });
        }
        if self.money < cost {
            return Err("Not enough money");
        }
        self.can_place_kind(kind, p)?;
        self.money -= cost;
        let size = if is_hut(kind) { self.hut_size(p) } else { 1.0 };
        let first = match kind {
            TowerKind::Barracks => soldier_interval(1),
            _ => heal_interval(1) / size,
        };
        self.towers.push(Tower {
            kind,
            pos: p,
            level: 1,
            cooldown: 0.0,
            angle: -1.57,
            spent: cost,
            kills: 0,
            recoil: 0.0,
            upgrading: 0.0,
            upgrade_total: 0.0,
            heal_t: first,
            overcrowded: false,
            revived: 0,
            excluded: Vec::new(),
            size,
        });
        self.sfx.push(Sfx::Build);
        Ok(self.towers.len() - 1)
    }

    /// Tell gun `i` to ignore (or no longer ignore) an enemy kind.
    pub fn toggle_target(&mut self, i: usize, k: ZKind) {
        if let Some(t) = self.towers.get_mut(i) {
            if let Some(p) = t.excluded.iter().position(|x| *x == k) {
                t.excluded.remove(p);
            } else {
                t.excluded.push(k);
            }
        }
    }

    /// Back to the default: the gun shoots at any enemy it can hurt.
    pub fn target_any(&mut self, i: usize) {
        if let Some(t) = self.towers.get_mut(i) {
            t.excluded.clear();
        }
    }

    /// Enemy kinds of the current wave (coming or already here); before wave 1, those of wave 1.
    pub fn wave_kinds(&self) -> Vec<ZKind> {
        let w = self.wave.max(1);
        let mut v: Vec<ZKind> = Vec::new();
        let mut add = |k: ZKind| {
            if !v.contains(&k) {
                v.push(k);
            }
        };
        for k in wave_plan(w, self.diff).0 {
            add(k);
        }
        for q in self.queue.iter().filter(|q| q.4 == w) {
            add(q.1);
        }
        for z in self.zombies.iter().filter(|z| z.alive && z.wave == w) {
            add(z.kind);
        }
        // Keep the list in the help screen's order.
        ALL_ZKINDS.iter().copied().filter(|k| v.contains(k)).collect()
    }

    /// Click on a walking citizen: stop it, or let it go again. Returns true if one was hit.
    pub fn toggle_citizen(&mut self, p: Vec2) -> bool {
        // Soldiers and citizens can both be stopped and sent on again (whichever is nearest the click).
        let cd = self.citizens.iter().filter(|c| c.alive && !c.at_door).map(|c| c.pos.distance(p)).fold(f32::INFINITY, f32::min);
        let sd = self.soldiers.iter().filter(|s| s.alive).map(|s| s.pos.distance(p)).fold(f32::INFINITY, f32::min);
        if sd <= 11.0 && sd <= cd {
            if let Some(s) = self.soldiers.iter_mut().filter(|s| s.alive).min_by(|a, b| a.pos.distance(p).partial_cmp(&b.pos.distance(p)).unwrap()) {
                s.stopped = !s.stopped;
                return true;
            }
        }
        if let Some(c) = self.citizens.iter_mut().filter(|c| c.alive && !c.at_door).min_by(|a, b| a.pos.distance(p).partial_cmp(&b.pos.distance(p)).unwrap()) {
            if c.pos.distance(p) <= 11.0 {
                c.stopped = !c.stopped;
                return true;
            }
        }
        false
    }

    /// Soldiers: look for an unguarded citizen and walk to it, then stay at its side to the longhouse
    /// (there both are gone). They shoot arrows at enemies in range and get hurt by enemies touching them.
    /// A soldier stopped by the player holds its spot and fights from there.
    fn update_soldiers(&mut self, dt: f32) {
        // Citizens that are still on their way (id, position, escort).
        let walking: Vec<(u32, Vec2, u32)> = self.citizens.iter().filter(|c| c.alive && !c.at_door).map(|c| (c.id, c.pos, c.escort)).collect();
        let mut claims: Vec<(u32, u32)> = Vec::new(); // (citizen id, soldier id)
        let mut shots: Vec<(usize, f32, Vec2, Vec2)> = Vec::new(); // (zombie, damage, from, to)
        for s in self.soldiers.iter_mut().filter(|s| s.alive) {
            s.phase += dt * 6.0;
            s.cooldown -= dt;
            // Hurt by enemies touching it.
            for z in self.zombies.iter().filter(|z| z.alive && !z.flying) {
                if z.pos.distance(s.pos) < z.radius() + 6.0 {
                    s.hp -= ENEMY_MELEE_DPS * (z.radius() / 9.0) * dt;
                }
            }
            if s.hp <= 0.0 {
                s.alive = false;
                self.fx.push(Fx::Text { p: s.pos - vec2(0.0, 12.0), s: "soldier fell".into(), ttl: 1.2, color: Color::new(1.0, 0.4, 0.3, 1.0) });
                self.fx.push(Fx::Splat { p: s.pos, r: 5.0, ttl: 6.0 });
                self.sfx.push(Sfx::Death);
                continue;
            }
            // Arrows at the nearest enemy in range it can hurt (not flyers, ants or iron draugr).
            if s.cooldown <= 0.0 {
                if let Some((zi, zp)) = self
                    .zombies
                    .iter()
                    .enumerate()
                    .filter(|(_, z)| z.alive && !is_special(z.kind) && z.pos.distance(s.pos) <= SOLDIER_RANGE)
                    .min_by(|a, b| a.1.pos.distance(s.pos).partial_cmp(&b.1.pos.distance(s.pos)).unwrap())
                    .map(|(i, z)| (i, z.pos))
                {
                    shots.push((zi, s.dps * SOLDIER_RELOAD, s.pos, zp));
                    s.angle = (zp - s.pos).to_angle();
                    s.cooldown = SOLDIER_RELOAD;
                }
            }
            if s.stopped {
                continue;
            }
            // Its citizen: still walking? Then stay beside it. Gone in through the door? Then the soldier is done too.
            if s.escorting != 0 {
                match walking.iter().find(|c| c.0 == s.escorting) {
                    Some(&(_, cpos, _)) => {
                        let target = cpos + vec2(9.0, 3.0);
                        let d = target - s.pos;
                        if d.length() > 1.0 {
                            s.pos += d.normalize() * (SOLDIER_SPEED * dt).min(d.length());
                            s.angle = d.to_angle();
                        }
                        continue;
                    }
                    None => {
                        let entered = self.citizens.iter().any(|c| c.alive && c.id == s.escorting && c.at_door);
                        if entered {
                            s.alive = false;
                            self.escorts_done += 1;
                            if let Some(t) = self.towers.get_mut(s.src) {
                                t.revived += 1;
                            }
                            continue;
                        }
                        s.escorting = 0; // the citizen died: look for another one
                    }
                }
            }
            // Look for the nearest citizen nobody guards yet.
            let free = walking
                .iter()
                .filter(|c| c.2 == 0 && !claims.iter().any(|cl| cl.0 == c.0))
                .min_by(|a, b| a.1.distance(s.pos).partial_cmp(&b.1.distance(s.pos)).unwrap())
                .copied();
            if let Some((cid, _, _)) = free {
                s.escorting = cid;
                claims.push((cid, s.id));
            } else {
                // Nobody to guard: wait by the barracks.
                let d = s.home - s.pos;
                if d.length() > 1.0 {
                    s.pos += d.normalize() * (SOLDIER_SPEED * 0.5 * dt).min(d.length());
                }
            }
        }
        for (cid, sid) in claims {
            if let Some(c) = self.citizens.iter_mut().find(|c| c.id == cid) {
                c.escort = sid;
            }
        }
        // A citizen whose soldier fell is alone again.
        for c in self.citizens.iter_mut().filter(|c| c.escort != 0) {
            if !self.soldiers.iter().any(|s| s.alive && s.id == c.escort) {
                c.escort = 0;
            }
        }
        for (zi, dmg, from, to) in shots {
            self.fx.push(Fx::Tracer { a: from, b: to, ttl: 0.08 });
            self.damage(zi, dmg, usize::MAX);
        }
        self.soldiers.retain(|s| s.alive);
    }

    /// Put a gun back from a saved game (no cost; its value counts as spent for selling).
    pub fn restore_tower(&mut self, kind: TowerKind, p: Vec2, level: u8) {
        let level = level.clamp(1, MAX_LEVEL);
        let spent = base(kind).cost + (1..level).map(|l| upgrade_cost(kind, l)).sum::<i32>();
        self.towers.push(Tower {
            kind,
            pos: p,
            level,
            cooldown: 0.0,
            angle: -1.57,
            spent,
            kills: 0,
            recoil: 0.0,
            upgrading: 0.0,
            upgrade_total: 0.0,
            heal_t: heal_interval(level),
            overcrowded: false,
            revived: 0,
            excluded: Vec::new(),
            size: if is_hut(kind) { self.hut_size(p) } else { 1.0 },
        });
    }

    /// Start building a new block on the longhouse (room for more people).
    pub fn build_block(&mut self) -> Result<(), &'static str> {
        if self.block_build > 0.0 {
            return Err("A block is already being built");
        }
        let c = block_cost(self.blocks);
        if self.money < c {
            return Err("Not enough money for a new block");
        }
        self.money -= c;
        self.block_build = BLOCK_TIME;
        self.sfx.push(Sfx::Build);
        Ok(())
    }

    /// Is any healing hut making the longhouse overcrowded?
    pub fn overcrowded(&self) -> bool {
        self.towers.iter().any(|t| t.kind == TowerKind::Heal && t.overcrowded)
    }

    pub fn tower_at(&self, p: Vec2) -> Option<usize> {
        self.towers.iter().position(|t| t.pos.distance(p) <= build_radius(t.size) + 3.0)
    }

    pub fn upgrade(&mut self, i: usize) -> Result<(), &'static str> {
        let t = self.towers.get(i).ok_or("No gun selected")?;
        if t.upgrading > 0.0 {
            return Err("Already upgrading");
        }
        if t.level >= MAX_LEVEL {
            return Err("Already fully upgraded");
        }
        let c = upgrade_cost(t.kind, t.level);
        if self.money < c {
            return Err("Not enough money");
        }
        self.money -= c;
        let t = &mut self.towers[i];
        // The upgrade takes time; the gun is out of action until it is done.
        t.upgrade_total = upgrade_time(t.level);
        t.upgrading = t.upgrade_total;
        t.spent += c;
        let p = t.pos;
        self.fx.push(Fx::Text { p: p - vec2(0.0, 20.0), s: "Upgrading…".into(), ttl: 0.9, color: Color::new(1.0, 0.9, 0.3, 1.0) });
        self.sfx.push(Sfx::Build);
        Ok(())
    }

    fn lose_crowded_person(&mut self) {
        let home = self.field.home;
        self.people -= 1.0;
        self.score = (self.score - person_penalty(self.level)).max(0);
        self.fx.push(Fx::Text { p: home + vec2(gen_range(-10.0, 10.0), -26.0), s: "-1 crowded".into(), ttl: 1.0, color: Color::new(1.0, 0.55, 0.2, 1.0) });
        self.sfx.push(Sfx::Leak);
    }

    /// Citizens walk (wandering a little) towards the longhouse, unless stopped by the player.
    /// Enemies they touch kill them. At the longhouse they wait and go in one by one.
    fn update_citizens(&mut self, dt: f32) {
        let home = self.field.home;
        for c in self.citizens.iter_mut().filter(|c| c.alive) {
            c.phase += dt * 6.0;
            if c.at_door {
                continue;
            }
            // Touching an enemy on the ground: it attacks the citizen — unless its soldier is right beside it.
            let guarded = c.escort != 0 && self.soldiers.iter().any(|s| s.alive && s.id == c.escort && s.pos.distance(c.pos) < 18.0);
            let touched = !guarded && self.zombies.iter().any(|z| z.alive && !z.flying && z.pos.distance(c.pos) < z.radius() + 5.0);
            if touched {
                // A wolf eats a citizen quickly; other enemies take a little longer.
                let wolf = self.zombies.iter().any(|z| z.alive && z.kind == ZKind::Wolf && z.pos.distance(c.pos) < z.radius() + 5.0);
                c.hp -= dt / if wolf { WOLF_BITE_TIME } else { CITIZEN_HIT_TIME };
                if c.hp <= 0.0 {
                    c.alive = false;
                    self.citizens_lost += 1;
                    if wolf {
                        self.citizens_eaten += 1;
                    }
                    let msg = if wolf { "eaten by a wolf!" } else { "citizen killed!" };
                    self.fx.push(Fx::Text { p: c.pos - vec2(0.0, 12.0), s: msg.into(), ttl: 1.2, color: Color::new(1.0, 0.35, 0.3, 1.0) });
                    self.fx.push(Fx::Splat { p: c.pos, r: 5.0, ttl: 6.0 });
                    self.sfx.push(Sfx::Death);
                    continue;
                }
            }
            if c.stopped {
                continue;
            }
            // Wander: the walking direction drifts, but is always pulled back towards the longhouse.
            c.turn = (c.turn + gen_range(-2.5, 2.5) * dt).clamp(-0.9, 0.9);
            let want = (home - c.pos).to_angle();
            let mut diff = (want - c.heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            diff += c.turn;
            c.heading += diff.clamp(-2.0 * dt, 2.0 * dt);
            c.pos += vec2(c.heading.cos(), c.heading.sin()) * CITIZEN_SPEED * dt;
            c.pos.x = c.pos.x.clamp(4.0, MAP_W - 4.0);
            c.pos.y = c.pos.y.clamp(4.0, MAP_H - 4.0);
            if c.pos.distance(home) < 30.0 {
                c.at_door = true;
                c.stopped = false;
            }
        }
        // Waiting citizens line up in front of the door.
        let mut k = 0;
        for c in self.citizens.iter_mut().filter(|c| c.alive && c.at_door) {
            let target = home + vec2(-14.0 + (k % 5) as f32 * 7.0, 26.0 + (k / 5) as f32 * 7.0);
            c.pos = c.pos.lerp(target, (dt * 4.0).min(1.0));
            k += 1;
        }
        // One by one they go in.
        if k > 0 {
            self.door_timer += dt;
            if self.door_timer >= DOOR_TIME {
                self.door_timer = 0.0;
                if let Some(i) = self.citizens.iter().position(|c| c.alive && c.at_door) {
                    let src = self.citizens[i].src;
                    self.citizens[i].alive = false;
                    // Same count as shown on screen ("People 100/100").
                    let full = self.people_now() >= self.people_max;
                    if full {
                        // One too many: the longhouse is overcrowded and the hut now goes the other way.
                        if let Some(t) = self.towers.get_mut(src).filter(|t| t.kind == TowerKind::Heal) {
                            t.overcrowded = true;
                        }
                        self.fx.push(Fx::Text {
                            p: home - vec2(0.0, 56.0),
                            s: "Longhouse full! Overcrowded: build a new block (B)".into(),
                            ttl: 3.0,
                            color: Color::new(1.0, 0.6, 0.2, 1.0),
                        });
                        self.lose_crowded_person();
                    } else {
                        self.people = (self.people + 1.0).min(self.people_max as f32);
                        self.revived += 1;
                        self.citizens_home += 1;
                        if let Some(t) = self.towers.get_mut(src) {
                            t.revived += 1;
                        }
                        self.fx.push(Fx::Text { p: home + vec2(gen_range(-10.0, 10.0), -26.0), s: "+1".into(), ttl: 1.0, color: Color::new(0.5, 1.0, 0.7, 1.0) });
                    }
                }
            }
        } else {
            self.door_timer = 0.0;
        }
        self.citizens.retain(|c| c.alive);
    }

    /// Fire giants throw fireballs at a citizen in range, otherwise at the longhouse if it is in range.
    fn update_giants(&mut self, dt: f32) {
        let home = self.field.home;
        for zi in 0..self.zombies.len() {
            let z = &mut self.zombies[zi];
            if !z.alive || z.kind != ZKind::Giant {
                continue;
            }
            z.throw_cd -= dt;
            if z.throw_cd > 0.0 {
                continue;
            }
            // Once it stands at the longhouse it fights there directly; fireballs then only go at citizens.
            let (pos, strength, at_house_already) = (z.pos, z.strength, z.attacking);
            let range = giant_range(strength);
            let citizen = self
                .citizens
                .iter()
                .filter(|c| c.alive && c.pos.distance(pos) <= range)
                .min_by(|a, b| a.pos.distance(pos).partial_cmp(&b.pos.distance(pos)).unwrap())
                .map(|c| c.pos);
            let target = match citizen {
                Some(p) => Some((p, false)),
                None if !at_house_already && pos.distance(home) <= range => Some((home, true)),
                None => None,
            };
            let z = &mut self.zombies[zi];
            if let Some((to, at_house)) = target {
                z.throw_cd = FIREBALL_COOLDOWN;
                let dur = (pos.distance(to) / 160.0).max(0.3);
                self.fireballs.push(Fireball { from: pos, to, t: 0.0, dur, strength, at_house });
                self.fireballs_thrown += 1;
                self.sfx.push(Sfx::Flame);
            } else {
                z.throw_cd = 0.5;
            }
        }
        // Fireballs fly and burst.
        let mut landed = Vec::new();
        for (i, f) in self.fireballs.iter_mut().enumerate() {
            f.t += dt;
            if f.t >= f.dur {
                landed.push(i);
            }
        }
        for &i in landed.iter().rev() {
            let f = self.fireballs.remove(i);
            self.fx.push(Fx::Boom { p: f.to, r: 4.0, ttl: 0.45, max: 22.0 + 6.0 * f.strength as f32 });
            self.fx.push(Fx::Scorch { p: f.to, r: 10.0, ttl: 10.0 });
            self.sfx.push(Sfx::Boom);
            if f.at_house {
                let n = fireball_people(f.strength);
                self.people -= n;
                self.score = (self.score - person_penalty(self.level) * n as i64).max(0);
                self.fx.push(Fx::Text { p: home - vec2(0.0, 30.0), s: format!("-{n:.0} fire!"), ttl: 1.2, color: Color::new(1.0, 0.45, 0.1, 1.0) });
            }
            // Citizens caught in the burst die.
            for c in self.citizens.iter_mut().filter(|c| c.alive && c.pos.distance(f.to) < 16.0) {
                c.alive = false;
                self.citizens_lost += 1;
                self.fx.push(Fx::Text { p: c.pos - vec2(0.0, 12.0), s: "citizen burned!".into(), ttl: 1.2, color: Color::new(1.0, 0.45, 0.1, 1.0) });
            }
        }
    }

    /// Running upgrades, healing huts and block building.
    fn update_works(&mut self, dt: f32) {
        let home = self.field.home;
        // Overcrowding only lasts while the longhouse is really full: as soon as there is room
        // again (people died, or a new block), the huts work normally.
        if self.people_now() < self.people_max {
            for t in self.towers.iter_mut() {
                t.overcrowded = false;
            }
        }
        for ti in 0..self.towers.len() {
            let t = &mut self.towers[ti];
            if t.upgrading > 0.0 {
                t.upgrading -= dt;
                if t.upgrading <= 0.0 {
                    t.upgrading = 0.0;
                    t.level += 1;
                    let p = t.pos;
                    self.fx.push(Fx::Text { p: p - vec2(0.0, 20.0), s: format!("LEVEL {}!", self.towers[ti].level), ttl: 1.0, color: Color::new(1.0, 0.9, 0.3, 1.0) });
                    self.sfx.push(Sfx::Upgrade);
                }
                continue;
            }
            if !is_hut(t.kind) {
                continue;
            }
            if t.kind == TowerKind::Barracks {
                // Barracks: a new soldier every interval, at most a few out at once.
                let out = self.soldiers.iter().filter(|s| s.alive && s.src == ti).count();
                let t = &mut self.towers[ti];
                if out >= SOLDIERS_PER_HUT {
                    t.heal_t = t.heal_t.max(0.5);
                    continue;
                }
                t.heal_t -= dt;
                if t.heal_t > 0.0 {
                    continue;
                }
                t.heal_t += soldier_interval(t.level);
                // Bigger barracks (further from the longhouse) train stronger soldiers.
                let (from, strength) = (t.pos, t.size);
                let a = gen_range(0.0, std::f32::consts::TAU);
                let id = self.next_id;
                self.next_id += 1;
                let hp = SOLDIER_HP * strength;
                self.soldiers.push(Soldier {
                    pos: from + vec2(a.cos(), a.sin()) * (build_radius(strength) + 6.0),
                    hp,
                    max_hp: hp,
                    dps: SOLDIER_DMG * strength,
                    escorting: 0,
                    alive: true,
                    src: ti,
                    home: from + vec2(a.cos(), a.sin()) * (build_radius(strength) + 10.0),
                    phase: gen_range(0.0, 6.28),
                    angle: a,
                    stopped: false,
                    cooldown: 0.0,
                    id,
                });
                self.sfx.push(Sfx::Build);
                continue;
            }
            t.heal_t -= dt;
            if t.heal_t > 0.0 {
                continue;
            }
            // Bigger huts (further from the longhouse) revive people faster.
            t.heal_t += heal_interval(t.level) / t.size;
            let from = t.pos;
            let reach = build_radius(t.size) + 4.0;
            if !t.overcrowded {
                // A revived person steps out of the hut and walks to the longhouse.
                let heading = (home - from).to_angle();
                let id = self.next_id;
                self.next_id += 1;
                self.citizens.push(Citizen {
                    id,
                    escort: 0,
                    pos: from + vec2(heading.cos(), heading.sin()) * reach,
                    heading,
                    turn: 0.0,
                    stopped: false,
                    hp: 1.0,
                    at_door: false,
                    alive: true,
                    src: ti,
                    phase: gen_range(0.0, 6.28),
                });
                self.sfx.push(Sfx::Heal);
            } else {
                // Overcrowded: it goes the other way, the longhouse loses a person.
                self.lose_crowded_person();
            }
        }
        self.update_citizens(dt);
        self.update_soldiers(dt);
        if self.block_build > 0.0 {
            self.block_build -= dt;
            if self.block_build <= 0.0 {
                self.block_build = 0.0;
                self.blocks += 1;
                self.people_max += BLOCK_CAPACITY;
                for t in self.towers.iter_mut() {
                    t.overcrowded = false;
                }
                self.fx.push(Fx::Text { p: home - vec2(0.0, 50.0), s: format!("New block: room for {} more", BLOCK_CAPACITY), ttl: 2.0, color: Color::new(0.5, 1.0, 0.7, 1.0) });
                self.sfx.push(Sfx::Upgrade);
            }
        }
    }

    pub fn sell(&mut self, i: usize) -> i32 {
        if i >= self.towers.len() {
            return 0;
        }
        let t = self.towers.remove(i);
        let r = (t.spent as f32 * SELL_REFUND).round() as i32;
        self.money += r;
        self.fx.push(Fx::Text { p: t.pos, s: format!("+${r}"), ttl: 0.9, color: Color::new(0.5, 1.0, 0.5, 1.0) });
        self.sfx.push(Sfx::Sell);
        // Burning draugr keep their fire, but credit no longer goes to a removed gun.
        for z in self.zombies.iter_mut() {
            if z.burn_src == i {
                z.burn_src = usize::MAX;
            } else if z.burn_src != usize::MAX && z.burn_src > i {
                z.burn_src -= 1;
            }
        }
        // Citizens still walk home; their hut link moves with the list.
        for c in self.citizens.iter_mut() {
            if c.src == i {
                c.src = usize::MAX;
            } else if c.src != usize::MAX && c.src > i {
                c.src -= 1;
            }
        }
        // Soldiers stay in the field (they can't be sold), only their barracks link moves.
        for s in self.soldiers.iter_mut() {
            if s.src == i {
                s.src = usize::MAX;
            } else if s.src != usize::MAX && s.src > i {
                s.src -= 1;
            }
        }
        r
    }

    pub fn can_call_wave(&self) -> bool {
        self.outcome == Outcome::Playing && self.wave < WAVES_PER_LEVEL
    }

    pub fn start_next_wave(&mut self) -> bool {
        if !self.can_call_wave() {
            return false;
        }
        // Calling a wave early pays out the pending bonus at once.
        if let Some(w) = self.bonus_pending.take() {
            self.money += wave_bonus(w);
        }
        self.wave += 1;
        let (mut plan, interval) = wave_plan(self.wave, self.diff);
        // The fire giant: sometimes, in the last three waves, near the end of the wave.
        if self.wave + 3 > WAVES_PER_LEVEL && gen_range(0.0, 1.0) < GIANT_CHANCE {
            let at = plan.len().saturating_sub(2);
            plan.insert(at, ZKind::Giant);
        }
        let hm = hp_mult(self.level, self.wave, self.diff);
        let np = self.field.paths.len().max(1);
        let offset = self.queue.last().map(|q| q.0).unwrap_or(0.0);
        let w = self.wave;
        // Ants scurry in as one tight swarm on one route; everyone else keeps the normal gap.
        let mut t = offset;
        let mut route = 0usize;
        let mut ant_route: Option<usize> = None;
        for (i, k) in plan.into_iter().enumerate() {
            if k == ZKind::Ant {
                let r = *ant_route.get_or_insert(route % np);
                self.queue.push((t, k, r, hm, w));
                t += 0.12;
            } else {
                if i > 0 {
                    t += interval;
                }
                self.queue.push((t, k, route % np, hm, w));
                route += 1;
            }
        }
        self.bonus_pending = Some(self.wave);
        self.auto_timer = None;
        self.sfx.push(Sfx::Horn);
        true
    }

    /// A ghost wolf's route: from the street entry it leaves the road, prowls in an arc around
    /// the longhouse and attacks from a different side (90-180° away from where it came in).
    fn wolf_route(&self, start: Vec2) -> crate::map::Path {
        let home = self.field.home;
        let a0 = (start - home).to_angle();
        let turn = gen_range(1.6, 3.1) * if gen_range(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
        let r0 = start.distance(home).min(330.0);
        let mut pts = vec![start];
        let steps = 4;
        for i in 1..=steps {
            let k = i as f32 / steps as f32;
            let a = a0 + turn * k + gen_range(-0.15, 0.15);
            let r = (r0 * (1.0 - 0.35 * k) + gen_range(-25.0, 25.0)).max(110.0);
            let p = home + vec2(a.cos(), a.sin()) * r;
            pts.push(vec2(p.x.clamp(25.0, MAP_W - 25.0), p.y.clamp(25.0, MAP_H - 25.0)));
        }
        // Final rush at the longhouse, stopping at its edge.
        let last = *pts.last().unwrap();
        pts.push(home + (last - home).normalize_or_zero() * 24.0);
        crate::map::Path::new(pts, vec!["off the streets".to_string()])
    }

    /// Seconds until the next wave starts by itself (None before the first wave and after the last).
    pub fn next_wave_eta(&self) -> Option<f32> {
        if self.wave == 0 || self.wave >= WAVES_PER_LEVEL || self.outcome != Outcome::Playing {
            return None;
        }
        if let Some(t) = self.auto_timer {
            return Some(t.max(0.0));
        }
        let w = self.wave;
        let spd = difficulty(self.diff).speed;
        let mut eta: f32 = 0.0;
        for q in self.queue.iter().filter(|q| q.4 == w) {
            let len = match q.1 {
                ZKind::Flyer => 420.0,
                ZKind::Wolf => self.field.paths[q.2].len * 1.4,
                _ => self.field.paths[q.2].len,
            };
            eta = eta.max(q.0 + len / (zspec(q.1).speed * spd));
        }
        for z in self.zombies.iter().filter(|z| z.alive && z.wave == w && !z.attacking) {
            let len = if z.flying {
                z.fly_len
            } else {
                z.own_path.as_ref().map(|p| p.len).unwrap_or(self.field.paths[z.path].len)
            };
            eta = eta.max((len - z.dist).max(0.0) / z.speed.max(1.0));
        }
        Some(eta + AUTO_WAVE_DELAY)
    }

    /// Next wave comes by itself once every draugr of the current wave is destroyed or has
    /// reached the longhouse (and started killing people).
    fn update_auto_wave(&mut self, dt: f32) {
        if self.wave == 0 || self.wave >= WAVES_PER_LEVEL || self.outcome != Outcome::Playing {
            self.auto_timer = None;
            return;
        }
        let w = self.wave;
        let pending = self.queue.iter().any(|q| q.4 == w);
        let walking = self.zombies.iter().any(|z| z.alive && z.wave == w && !z.attacking);
        if !pending && !walking && self.auto_timer.is_none() {
            let at_house = self.zombies.iter().any(|z| z.alive && z.wave == w && z.attacking);
            self.auto_reason = if at_house { "the last draugr reached the longhouse" } else { "wave defeated" };
            self.auto_timer = Some(AUTO_WAVE_DELAY);
        }
        if let Some(t) = self.auto_timer.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.auto_timer = None;
                if self.start_next_wave() {
                    self.auto_waves += 1;
                }
            }
        }
    }

    fn spawn(&mut self, kind: ZKind, path: usize, hm: f32, wave: u32) {
        let s = zspec(kind);
        if !self.spawned_kinds.contains(&kind) {
            self.spawned_kinds.push(kind);
        }
        // Higher map levels bring escalated draugr: bigger and tougher, not faster.
        let tier = escalation(self.level, wave);
        // Fire giants come in three strengths: later waves can bring stronger ones.
        let strength = if kind == ZKind::Giant { (1 + gen_range(0, wave.saturating_sub(7).clamp(1, 3) as i32)).clamp(1, 3) as u8 } else { 0 };
        let hp = s.hp * hm * tier_hp(tier) * if strength > 0 { giant_hp(strength) } else { 1.0 };
        if kind == ZKind::Giant {
            self.sfx.push(Sfx::Growl);
        }
        let p = &self.field.paths[path];
        let (mut pos, mut dir) = (p.pos_at(0.0), p.dir_at(0.0));
        let own_path = if kind == ZKind::Wolf {
            self.sfx.push(Sfx::Howl);
            // Start just inside the field at this route's entry.
            let entry = p.pos_at(40.0);
            Some(self.wolf_route(entry))
        } else {
            None
        };
        if let Some(op) = &own_path {
            pos = op.pos_at(0.0);
            dir = op.dir_at(0.0);
        }
        let flying = kind == ZKind::Flyer;
        let (mut fly_from, mut fly_len) = (Vec2::ZERO, 0.0);
        if flying {
            // Fly in from a random point just outside the field edge, straight to the longhouse.
            let home = self.field.home;
            let a = gen_range(0.0, std::f32::consts::TAU);
            let d = vec2(a.cos(), a.sin());
            let tx = if d.x > 0.0 { (MAP_W + 25.0 - home.x) / d.x } else { (-25.0 - home.x) / d.x.min(-1e-4) };
            let ty = if d.y > 0.0 { (MAP_H + 25.0 - home.y) / d.y } else { (-25.0 - home.y) / d.y.min(-1e-4) };
            fly_from = home + d * tx.min(ty);
            fly_len = (fly_from.distance(home) - 24.0).max(10.0);
            pos = fly_from;
            dir = -d;
            if !self.flyer_warned {
                self.flyer_warned = true;
                self.fx.push(Fx::Text { p: home - vec2(0.0, 60.0), s: "Flying draugr! Only Heimdall Flak can hit them".into(), ttl: 3.0, color: Color::new(0.6, 1.0, 0.5, 1.0) });
            }
            self.sfx.push(Sfx::Screech);
        }
        if kind == ZKind::Boss {
            self.sfx.push(Sfx::Growl);
        }
        // First ants / iron draugr on a map: say which gun can stop them.
        let warn = match kind {
            ZKind::Ant if !self.ant_warned => {
                self.ant_warned = true;
                Some("Grave ants! Only Surtr's Flamethrower can burn them")
            }
            ZKind::Iron if !self.iron_warned => {
                self.iron_warned = true;
                Some("Iron draugr! Only Odin's Tesla Spire can hurt them")
            }
            _ => None,
        };
        if let Some(w) = warn {
            let home = self.field.home;
            self.fx.push(Fx::Text { p: home - vec2(0.0, 74.0), s: w.into(), ttl: 3.5, color: Color::new(1.0, 0.8, 0.4, 1.0) });
        }
        if kind == ZKind::Iron {
            self.sfx.push(Sfx::Clank);
        }
        self.zombies.push(Zombie {
            kind,
            path,
            dist: 0.0,
            hp,
            max_hp: hp,
            speed: s.speed * gen_range(0.9, 1.1) * difficulty(self.diff).speed,
            pos,
            dir,
            alive: true,
            phase: gen_range(0.0, 6.28),
            // Ants spread over the whole road like a swarm.
            side: if kind == ZKind::Ant { gen_range(-7.0, 7.0) } else { gen_range(-4.0, 4.0) },
            hit_flash: 0.0,
            burn_t: 0.0,
            burn_dps: 0.0,
            burn_src: usize::MAX,
            attacking: false,
            base_pos: Vec2::ZERO,
            flying,
            fly_from,
            fly_len,
            own_path,
            wave,
            tier,
            strength,
            throw_cd: 2.0,
            prey: 0,
            lost_way: false,
        });
    }

    fn damage(&mut self, zi: usize, dmg: f32, tower: usize) {
        let z = &mut self.zombies[zi];
        if !z.alive {
            return;
        }
        z.hp -= dmg;
        z.hit_flash = z.hit_flash.max(0.08);
        self.hits += 1;
        if z.hp <= 0.0 {
            z.alive = false;
            let (kind, p, tier, rad) = (z.kind, z.pos, z.tier, z.radius());
            let s = zspec(kind);
            let reward = (s.reward as f32 * tier_reward(tier)).round() as i32;
            self.money += reward;
            self.kills += 1;
            self.add_points((kill_points(kind, self.level) as f32 * tier_reward(tier)).round() as i64);
            if let Some(t) = self.towers.get_mut(tower) {
                t.kills += 1;
            }
            self.fx.push(Fx::Text { p, s: format!("+${reward}"), ttl: 0.8, color: Color::new(1.0, 0.85, 0.2, 1.0) });
            if kind == ZKind::Flyer {
                // Shot down: it crashes to the ground.
                self.flyer_kills += 1;
                self.fx.push(Fx::Flak { p, r: 16.0, ttl: 0.6 });
                self.fx.push(Fx::Scorch { p: p + vec2(10.0, 14.0), r: 7.0, ttl: 8.0 });
            } else {
                self.fx.push(Fx::Splat { p, r: rad * 1.4, ttl: 8.0 });
            }
            self.sfx.push(if kind == ZKind::Boss { Sfx::Growl } else { Sfx::Death });
        }
    }

    fn predict(&self, zi: usize, t: f32) -> Vec2 {
        let z = &self.zombies[zi];
        if z.attacking {
            return z.pos;
        }
        if z.flying {
            let d = (self.field.home - z.fly_from).normalize_or_zero();
            return z.fly_from + d * (z.dist + z.speed * t).min(z.fly_len);
        }
        let p = z.own_path.as_ref().unwrap_or(&self.field.paths[z.path]);
        p.pos_at(z.dist + z.speed * t)
    }

    pub fn update(&mut self, dt: f32) {
        if self.outcome != Outcome::Playing {
            self.update_fx(dt);
            return;
        }
        self.time += dt;
        // Spawning.
        for q in self.queue.iter_mut() {
            q.0 -= dt;
        }
        while let Some(&(t, k, p, hm, w)) = self.queue.first() {
            if t > 0.0 {
                break;
            }
            self.queue.remove(0);
            self.spawn(k, p, hm, w);
        }
        // Zombies walk; those at the longhouse kill people.
        let home = self.field.home;
        let rate_mult = difficulty(self.diff).kill_rate;
        let mut killed = 0.0f32;
        let mut arrived = 0;
        // Citizens walking alone are prey for ghost wolves.
        let prey: Vec<(u32, Vec2)> = self.citizens.iter().filter(|c| c.alive && !c.at_door && c.escort == 0).map(|c| (c.id, c.pos)).collect();
        for z in self.zombies.iter_mut() {
            if !z.alive {
                continue;
            }
            z.phase += dt * z.speed * 0.25;
            z.hit_flash = (z.hit_flash - dt).max(0.0);
            if z.attacking {
                let wob = vec2((z.phase * 0.7).sin(), (z.phase * 0.9).cos()) * 2.0;
                z.pos = z.base_pos + wob;
                z.dir = (home - z.pos).normalize_or_zero();
                killed += kill_rate(z.radius(), z.speed) * rate_mult * dt;
                continue;
            }
            if z.kind == ZKind::Wolf {
                // A ghost wolf goes after an unguarded citizen nearby, then finds a new prowl route.
                if z.prey == 0 {
                    if let Some(c) = prey.iter().filter(|c| c.1.distance(z.pos) < WOLF_HUNT_RANGE).min_by(|a, b| a.1.distance(z.pos).partial_cmp(&b.1.distance(z.pos)).unwrap()) {
                        z.prey = c.0;
                    }
                }
                if z.prey != 0 {
                    match prey.iter().find(|c| c.0 == z.prey) {
                        Some(&(_, cpos)) => {
                            // Following its prey only a little faster than a citizen walks, so the
                            // player has time to send a soldier or stop the citizen behind a gun.
                            let d = cpos - z.pos;
                            if d.length() > 1.0 {
                                z.dir = d.normalize();
                                z.pos += z.dir * (WOLF_CHASE_SPEED * dt).min(d.length());
                            }
                            continue;
                        }
                        None => {
                            z.prey = 0;
                            z.lost_way = true;
                        }
                    }
                }
            }
            z.dist += z.speed * dt;
            if z.flying {
                // Straight over the roofs, swaying a little.
                let d = (home - z.fly_from).normalize_or_zero();
                let n = vec2(-d.y, d.x);
                z.pos = z.fly_from + d * z.dist.min(z.fly_len) + n * (z.phase * 0.5).sin() * 6.0;
                z.dir = d;
                if z.dist >= z.fly_len {
                    z.attacking = true;
                    z.base_pos = home - d * 24.0;
                    arrived += 1;
                }
                continue;
            }
            let (pos, dir, len) = {
                let path = z.own_path.as_ref().unwrap_or(&self.field.paths[z.path]);
                (path.pos_at(z.dist), path.dir_at(z.dist), path.len)
            };
            let normal = vec2(-dir.y, dir.x);
            z.pos = pos + normal * z.side;
            z.dir = dir;
            if z.dist >= len {
                // Reached the longhouse: it stays there and attacks until destroyed.
                z.attacking = true;
                let back = (-dir).to_angle() + gen_range(-0.9, 0.9);
                z.base_pos = home + vec2(back.cos(), back.sin()) * gen_range(20.0, 30.0);
                arrived += 1;
            }
        }
        // Wolves that finished (or lost) a hunt prowl on from where they are.
        for zi in 0..self.zombies.len() {
            if self.zombies[zi].lost_way && self.zombies[zi].alive {
                let route = self.wolf_route(self.zombies[zi].pos);
                let z = &mut self.zombies[zi];
                z.own_path = Some(route);
                z.dist = 0.0;
                z.lost_way = false;
            }
        }
        // Bosses growl every few seconds while they live.
        if self.zombies.iter().any(|z| z.alive && z.kind == ZKind::Boss) && (self.time % 4.5) < dt {
            self.sfx.push(Sfx::Growl);
        }
        if arrived > 0 {
            self.leaked += arrived;
            self.sfx.push(Sfx::Leak);
            self.fx.push(Fx::Text { p: home - vec2(0.0, 44.0), s: "Draugr at the longhouse!".into(), ttl: 1.4, color: Color::new(1.0, 0.35, 0.3, 1.0) });
        }
        if killed > 0.0 {
            self.people -= killed;
            self.lost_acc += killed;
            self.penalty_acc += killed * person_penalty(self.level) as f32;
            if self.penalty_acc >= 1.0 {
                let p = self.penalty_acc.floor();
                self.score = (self.score - p as i64).max(0);
                self.penalty_acc -= p;
            }
            if self.lost_acc >= 1.0 {
                let n = self.lost_acc.floor();
                self.lost_acc -= n;
                let off = vec2(gen_range(-14.0, 14.0), -20.0);
                self.fx.push(Fx::Text { p: home + off, s: format!("-{n:.0}"), ttl: 0.9, color: Color::new(1.0, 0.3, 0.25, 1.0) });
            }
        }
        // Burning.
        for zi in 0..self.zombies.len() {
            let z = &mut self.zombies[zi];
            if !z.alive || z.burn_t <= 0.0 {
                continue;
            }
            z.burn_t -= dt;
            let d = z.burn_dps * dt;
            let src = z.burn_src;
            self.burn_damage += d;
            let hits = self.hits;
            self.damage(zi, d, src);
            self.hits = hits; // burning ticks are not counted as hits
        }
        self.update_works(dt);
        self.update_auto_wave(dt);
        self.update_giants(dt);
        self.fire_guns(dt);
        // Shells fly and explode.
        let mut landed = Vec::new();
        for (i, s) in self.shells.iter_mut().enumerate() {
            s.t += dt;
            if s.t >= s.dur {
                landed.push(i);
            }
        }
        for &i in landed.iter().rev() {
            let s = self.shells.remove(i);
            if s.air {
                // Flak burst in the sky: black puff, no crater.
                self.fx.push(Fx::Flak { p: s.to, r: s.splash, ttl: 0.7 });
            } else {
                self.fx.push(Fx::Boom { p: s.to, r: 4.0, ttl: 0.35, max: s.splash });
                self.fx.push(Fx::Scorch { p: s.to, r: s.splash * 0.45, ttl: 12.0 });
                for _ in 0..(if s.arc > 20.0 { 6 } else { 3 }) {
                    let a = gen_range(0.0, 6.28f32);
                    let sp = gen_range(8.0, 28.0);
                    self.fx.push(Fx::Smoke { p: s.to, v: vec2(a.cos() * sp, a.sin() * sp), r: s.splash * 0.25, ttl: 1.4, life: 1.4 });
                }
            }
            if s.kind != TowerKind::Flak {
                self.sfx.push(Sfx::Boom);
            }
            for zi in 0..self.zombies.len() {
                let z = &self.zombies[zi];
                // Air bursts hurt only flyers; ground blasts only walkers.
                if !z.alive || z.flying != s.air || !can_hurt(s.kind, z.kind) {
                    continue;
                }
                let d = z.pos.distance(s.to);
                if d <= s.splash {
                    self.damage(zi, s.dmg * (1.0 - 0.5 * (d / s.splash)), s.tower);
                }
            }
        }
        self.zombies.retain(|z| z.alive);
        // Wave bonus when the street is clear.
        if self.queue.is_empty() && self.zombies.is_empty() {
            if let Some(w) = self.bonus_pending.take() {
                let b = wave_bonus(w);
                self.money += b;
                self.add_points(wave_points(w));
                self.fx.push(Fx::Text { p: home - vec2(0.0, 30.0), s: format!("Wave {w} cleared  +${b}"), ttl: 2.0, color: Color::new(0.6, 1.0, 0.6, 1.0) });
            }
        }
        if self.people <= 0.0 {
            self.people = 0.0;
            self.outcome = Outcome::Lost;
            self.sfx.push(Sfx::Lose);
        } else if self.wave >= WAVES_PER_LEVEL && self.queue.is_empty() && self.zombies.is_empty() {
            self.outcome = Outcome::Won;
            self.sfx.push(Sfx::Win);
            self.add_points(level_clear_bonus(self.people_now(), self.level));
        }
        self.update_fx(dt);
    }

    fn fire_guns(&mut self, dt: f32) {
        for ti in 0..self.towers.len() {
            let (kind, pos, level) = (self.towers[ti].kind, self.towers[ti].pos, self.towers[ti].level);
            // Healing huts have no weapon; guns being upgraded don't fire.
            if is_hut(kind) || self.towers[ti].upgrading > 0.0 {
                continue;
            }
            let st = stats(kind, level);
            {
                let t = &mut self.towers[ti];
                t.cooldown -= dt;
                t.recoil = (t.recoil - dt * 4.0).max(0.0);
            }
            // Target: the zombie furthest along its route within range (attackers first).
            // Guns only aim at what they can hurt, and specialists go for their special prey first
            // (flak → flyers, flamethrower → ants, Tesla → iron draugr).
            let mut target: Option<usize> = None;
            let mut best = -1.0;
            for (zi, z) in self.zombies.iter().enumerate() {
                // The player can tell a gun to ignore some kinds (default: any enemy).
                if !z.alive || !can_hurt(kind, z.kind) || self.towers[ti].excluded.contains(&z.kind) {
                    continue;
                }
                let d = z.pos.distance(pos);
                let mut progress = if z.attacking { 1e6 } else { z.dist };
                if is_special(z.kind) {
                    progress += 1e7;
                }
                if d <= st.range && d >= st.min_range && progress > best {
                    best = progress;
                    target = Some(zi);
                }
            }
            let Some(zi) = target else { continue };
            let aim = self.zombies[zi].pos;
            self.towers[ti].angle = (aim - pos).to_angle();
            if self.towers[ti].cooldown > 0.0 {
                continue;
            }
            self.towers[ti].cooldown = (self.towers[ti].cooldown + 1.0 / st.rate).max(0.0);
            self.towers[ti].recoil = 1.0;
            self.shots += 1;
            let dirn = (aim - pos).normalize_or_zero();
            match kind {
                TowerKind::Heal | TowerKind::Barracks => {}
                TowerKind::Gatling => {
                    let muzzle = pos + dirn * 19.0;
                    self.fx.push(Fx::Flash { p: muzzle, angle: dirn.to_angle(), size: 7.0, ttl: 0.05 });
                    self.fx.push(Fx::Tracer { a: muzzle, b: aim + vec2(gen_range(-2.0, 2.0), gen_range(-2.0, 2.0)), ttl: 0.06 });
                    self.sfx.push(Sfx::Gatling);
                    self.damage(zi, st.dmg, ti);
                }
                TowerKind::Cannon => {
                    let flight = pos.distance(aim) / 450.0;
                    self.fx.push(Fx::Flash { p: pos + dirn * 24.0, angle: dirn.to_angle(), size: 10.0, ttl: 0.07 });
                    self.sfx.push(Sfx::Rail);
                    let to = self.predict(zi, flight);
                    self.shells.push(Shell { from: pos, to, t: 0.0, dur: flight.max(0.05), dmg: st.dmg, splash: st.splash, arc: 6.0, tower: ti, kind, air: false });
                }
                TowerKind::Mortar => {
                    let flight = 1.1;
                    self.fx.push(Fx::Flash { p: pos + dirn * 14.0, angle: dirn.to_angle(), size: 14.0, ttl: 0.09 });
                    for _ in 0..3 {
                        let v = dirn * gen_range(10.0, 30.0) + vec2(gen_range(-8.0, 8.0), gen_range(-8.0, 8.0));
                        self.fx.push(Fx::Smoke { p: pos + dirn * 14.0, v, r: 5.0, ttl: 0.9, life: 0.9 });
                    }
                    self.sfx.push(Sfx::HowitzerFire);
                    let to = self.predict(zi, flight);
                    self.shells.push(Shell { from: pos, to, t: 0.0, dur: flight, dmg: st.dmg, splash: st.splash, arc: 70.0, tower: ti, kind, air: false });
                }
                TowerKind::Flak => {
                    // Twin barrels: fast shells that burst at the target, in the air or on the ground.
                    let flying = self.zombies[zi].flying;
                    let flight = (pos.distance(aim) / 600.0).max(0.04);
                    let n = vec2(-dirn.y, dirn.x);
                    let side = if self.shots % 2 == 0 { 3.0 } else { -3.0 };
                    self.fx.push(Fx::Flash { p: pos + dirn * 20.0 + n * side, angle: dirn.to_angle(), size: 8.0, ttl: 0.06 });
                    self.sfx.push(Sfx::Flak);
                    let to = self.predict(zi, flight);
                    self.shells.push(Shell { from: pos + n * side, to, t: 0.0, dur: flight, dmg: st.dmg, splash: st.splash, arc: 0.0, tower: ti, kind, air: flying });
                }
                TowerKind::Tesla => {
                    let mut hit: Vec<usize> = vec![zi];
                    let mut pts = vec![pos - vec2(0.0, 14.0), aim];
                    let mut dmg = st.dmg;
                    self.damage(zi, dmg, ti);
                    let mut last = aim;
                    for _ in 0..st.chain.saturating_sub(1) {
                        let next = self
                            .zombies
                            .iter()
                            .enumerate()
                            .filter(|(i, z)| z.alive && can_hurt(TowerKind::Tesla, z.kind) && !hit.contains(i) && z.pos.distance(last) <= 75.0)
                            .min_by(|a, b| a.1.pos.distance(last).partial_cmp(&b.1.pos.distance(last)).unwrap())
                            .map(|(i, _)| i);
                        let Some(n) = next else { break };
                        dmg *= 0.8;
                        hit.push(n);
                        last = self.zombies[n].pos;
                        pts.push(last);
                        self.damage(n, dmg, ti);
                    }
                    let mut jag = vec![pts[0]];
                    for w in pts.windows(2) {
                        for s in 1..=4 {
                            let p = w[0].lerp(w[1], s as f32 / 4.0);
                            let off = if s < 4 { vec2(gen_range(-5.0, 5.0), gen_range(-5.0, 5.0)) } else { Vec2::ZERO };
                            jag.push(p + off);
                        }
                    }
                    self.fx.push(Fx::Bolt { pts: jag, ttl: 0.14 });
                    self.sfx.push(Sfx::Zap);
                }
                TowerKind::Flame => {
                    // A cone of fire: hits every draugr in it and sets them burning.
                    let muzzle = pos + dirn * 17.0;
                    for _ in 0..5 {
                        let a = dirn.to_angle() + gen_range(-FLAME_CONE, FLAME_CONE) * 0.8;
                        let sp = st.range * gen_range(2.2, 3.0);
                        self.fx.push(Fx::Fire { p: muzzle, v: vec2(a.cos(), a.sin()) * sp, r: 3.0, ttl: 0.35, life: 0.35 });
                    }
                    self.sfx.push(Sfx::Flame);
                    for zj in 0..self.zombies.len() {
                        let z = &mut self.zombies[zj];
                        if !z.alive || !can_hurt(TowerKind::Flame, z.kind) {
                            continue;
                        }
                        let to = z.pos - pos;
                        let d = to.length();
                        if d > st.range + 4.0 || d < 1.0 {
                            continue;
                        }
                        let ang = (to.to_angle() - dirn.to_angle() + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                        if ang.abs() > FLAME_CONE {
                            continue;
                        }
                        z.burn_t = z.burn_t.max(st.burn_time);
                        if st.burn >= z.burn_dps || z.burn_src == usize::MAX {
                            z.burn_dps = st.burn;
                            z.burn_src = ti;
                        }
                        self.damage(zj, st.dmg, ti);
                    }
                }
            }
        }
    }

    fn update_fx(&mut self, dt: f32) {
        for f in self.fx.iter_mut() {
            match f {
                Fx::Tracer { ttl, .. } | Fx::Bolt { ttl, .. } | Fx::Splat { ttl, .. } | Fx::Scorch { ttl, .. } | Fx::Flash { ttl, .. } => *ttl -= dt,
                Fx::Heal { ttl, .. } => *ttl -= dt,
                Fx::Flak { ttl, r, .. } => {
                    *ttl -= dt;
                    *r += 10.0 * dt;
                }
                Fx::Smoke { ttl, p, v, r, .. } => {
                    *ttl -= dt;
                    *p += *v * dt;
                    *v *= 1.0 - (dt * 1.5).min(1.0);
                    *r += 14.0 * dt;
                }
                Fx::Fire { ttl, p, v, r, .. } => {
                    *ttl -= dt;
                    *p += *v * dt;
                    *v *= 1.0 - (dt * 3.0).min(1.0);
                    *r += 22.0 * dt;
                }
                Fx::Boom { ttl, r, max, .. } => {
                    *ttl -= dt;
                    *r += (*max - *r) * (dt * 12.0).min(1.0);
                }
                Fx::Text { ttl, p, .. } => {
                    *ttl -= dt;
                    p.y -= 22.0 * dt;
                }
            }
        }
        self.fx.retain(|f| match f {
            Fx::Tracer { ttl, .. }
            | Fx::Bolt { ttl, .. }
            | Fx::Splat { ttl, .. }
            | Fx::Boom { ttl, .. }
            | Fx::Text { ttl, .. }
            | Fx::Smoke { ttl, .. }
            | Fx::Scorch { ttl, .. }
            | Fx::Flash { ttl, .. }
            | Fx::Fire { ttl, .. }
            | Fx::Flak { ttl, .. }
            | Fx::Heal { ttl, .. } => *ttl > 0.0,
        });
        let splats = self.fx.iter().filter(|f| matches!(f, Fx::Splat { .. })).count();
        if splats > 150 {
            if let Some(i) = self.fx.iter().position(|f| matches!(f, Fx::Splat { .. })) {
                self.fx.remove(i);
            }
        }
        if self.fx.len() > 1500 {
            let extra = self.fx.len() - 1500;
            self.fx.drain(0..extra);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map;

    /// A simple bot: spends money on new guns near the routes (closest to the house first),
    /// then on upgrades, and calls the next wave when the street is clear.
    fn play(level: u32, diff: u32, kinds: &[TowerKind]) -> (Outcome, i32, u32, usize) {
        let seed = level as u64 * 31 + 7;
        let raw = map::sample_town(seed);
        let f = map::build_field(&raw, 0.0, 0.0, if level <= 2 { 2 } else { 3 }, seed, false).unwrap();
        let mut g = Game::new(f, level, diff);
        let mut k = 0;
        let mut spots: Vec<Vec2> = Vec::new();
        for p in &g.field.paths {
            let mut d = 100.0;
            while d < p.len - 40.0 {
                let pos = p.pos_at(d);
                let dir = p.dir_at(d);
                let n = vec2(-dir.y, dir.x);
                for s in [1.0f32, -1.0] {
                    spots.push(pos + n * s * 34.0);
                }
                d += 45.0;
            }
        }
        let home = g.field.home;
        spots.sort_by(|a, b| a.distance(home).partial_cmp(&b.distance(home)).unwrap());
        let mut t = 0.0;
        while g.outcome == Outcome::Playing && t < 3000.0 {
            loop {
                let kind = kinds[k % kinds.len()];
                if g.towers.len() < 14 && g.money >= base(kind).cost {
                    let mut placed = false;
                    for s in &spots {
                        if g.place(kind, *s).is_ok() {
                            placed = true;
                            k += 1;
                            break;
                        }
                    }
                    if placed {
                        continue;
                    }
                }
                // Save up until every kind in the list has been built once.
                if k < kinds.len() {
                    break;
                }
                let cheapest = (0..g.towers.len())
                    .filter(|&i| g.towers[i].level < MAX_LEVEL && g.towers[i].upgrading <= 0.0)
                    .min_by_key(|&i| upgrade_cost(g.towers[i].kind, g.towers[i].level));
                match cheapest {
                    Some(i) if g.money >= upgrade_cost(g.towers[i].kind, g.towers[i].level) => {
                        g.upgrade(i).unwrap();
                    }
                    _ => break,
                }
            }
            // The bot only starts wave 1; the rest come by themselves.
            if g.wave == 0 {
                g.start_next_wave();
            }
            g.update(1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        if g.outcome == Outcome::Lost {
            let mut by: Vec<(ZKind, usize)> = Vec::new();
            for z in g.zombies.iter().filter(|z| z.alive && z.attacking) {
                match by.iter_mut().find(|b| b.0 == z.kind) {
                    Some(b) => b.1 += 1,
                    None => by.push((z.kind, 1)),
                }
            }
            println!("    at the longhouse when lost: {:?}; guns: {:?}", by, g.towers.iter().map(|t| (t.kind, t.level)).collect::<Vec<_>>());
        }
        (g.outcome, g.people_now(), g.wave, g.towers.len())
    }

    #[test]
    fn balance_report() {
        use TowerKind::*;
        for diff in [1, 3, 5] {
            for level in [1, 3, 5, 8] {
                for (name, kinds) in [("specialists", vec![Tesla, Flame, Flak, Gatling, Cannon, Mortar]), ("no flak", vec![Gatling, Flame, Cannon, Tesla, Mortar])] {
                    let r = play(level, diff, &kinds);
                    println!("diff {diff} level {level} {name:11}: {:?} people {} wave {} guns {}", r.0, r.1, r.2, r.3);
                }
            }
        }
    }

    #[test]
    fn flames_keep_burning() {
        let raw = map::sample_town(7);
        let f = map::build_field(&raw, 0.0, 0.0, 2, 7, false).unwrap();
        let mut g = Game::new(f, 1, 3);
        g.start_next_wave();
        g.update(0.1);
        let z = g.field.paths[0].pos_at(160.0);
        g.money = 1000;
        // Put a flamethrower right next to the first draugr's route.
        let spot = (0..64)
            .map(|i| {
                let a = i as f32 * 0.4;
                z + vec2(a.cos(), a.sin()) * (30.0 + i as f32)
            })
            .find(|p| g.can_place(*p).is_ok())
            .unwrap();
        g.place(TowerKind::Flame, spot).unwrap();
        for _ in 0..240 {
            g.update(1.0 / 60.0);
        }
        assert!(g.burn_damage > 0.0, "burning should hurt draugr over time");
    }
}
