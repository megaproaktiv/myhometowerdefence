//! Rules of the game: five kinds of artillery with five upgrades each, zombie (draugr) waves,
//! difficulty 1-5, money, points and the population of the longhouse.
//! All numbers are listed in MECHANICS.md / mechanics.json. The simulation itself is in sim.rs.

use crate::audio::Sfx;
use crate::map::Field;
use macroquad::color::Color;
use macroquad::math::Vec2;

pub const MAX_LEVEL: u8 = 6; // level 1 + five upgrades
pub const WAVES_PER_LEVEL: u32 = 10;
pub const SELL_REFUND: f32 = 0.7;
pub const TOWER_RADIUS: f32 = 15.0;

/// Footprint radius of a building drawn `size` times as big (huts grow; guns are always 1.0).
/// The drawing's outline is 16.5 px at size 1, so the extra size is added at that rate.
pub fn build_radius(size: f32) -> f32 {
    TOWER_RADIUS + 16.5 * (size - 1.0).max(0.0)
}
/// Half-angle of the flamethrower's fire cone (radians, 22°).
pub const FLAME_CONE: f32 = 0.384;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TowerKind {
    Gatling,
    Cannon,
    Mortar,
    Tesla,
    Flame,
    /// Air defense: the only gun that can hit flying draugr (it hits ground targets too).
    Flak,
    /// Healing hut: no weapon; revives one person in the longhouse every few seconds.
    Heal,
    /// Einherjar barracks: no weapon; sends out soldiers who escort citizens to the longhouse.
    Barracks,
}

pub const ALL_KINDS: [TowerKind; 8] = [
    TowerKind::Gatling,
    TowerKind::Cannon,
    TowerKind::Mortar,
    TowerKind::Tesla,
    TowerKind::Flame,
    TowerKind::Flak,
    TowerKind::Heal,
    TowerKind::Barracks,
];

/// Huts (healing hut, barracks) are buildings without a weapon; they grow with their distance from the longhouse.
pub fn is_hut(k: TowerKind) -> bool {
    matches!(k, TowerKind::Heal | TowerKind::Barracks)
}

/// Seconds between two soldiers from a barracks: 12 s at level 1 down to 7 s at level 6.
pub fn soldier_interval(level: u8) -> f32 {
    (13 - level.clamp(1, 6) as i32) as f32
}

/// A soldier from the Einherjar barracks: finds a citizen and escorts it to the longhouse, fighting
/// enemies that come near. Strength (1-2) comes from the size of its barracks.
#[derive(Clone)]
pub struct Soldier {
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub dps: f32,
    /// Id of the citizen it escorts (0 = still looking).
    pub escorting: u32,
    pub alive: bool,
    /// Its barracks (index into towers) and the spot it waits at when there is nobody to escort.
    pub src: usize,
    pub home: Vec2,
    pub phase: f32,
    pub angle: f32,
    /// Stopped by the player: holds its spot (e.g. on a street) and fights from there.
    pub stopped: bool,
    /// Seconds until its next arrow.
    pub cooldown: f32,
    pub id: u32,
}

pub const SOLDIER_SPEED: f32 = 30.0;
pub const SOLDIER_HP: f32 = 40.0;
/// Arrow damage (× strength) and seconds between arrows; soldiers shoot within this range.
pub const SOLDIER_DMG: f32 = 12.0;
pub const SOLDIER_RELOAD: f32 = 0.8;
pub const SOLDIER_RANGE: f32 = 75.0;
/// Damage per second an enemy touching a soldier does (× its size).
pub const ENEMY_MELEE_DPS: f32 = 10.0;
/// A barracks keeps at most this many soldiers out at once.
pub const SOLDIERS_PER_HUT: usize = 3;
/// Ghost wolves go after unguarded citizens within this distance, following them a little faster
/// than a citizen walks, and eat them quickly when they catch them.
pub const WOLF_HUNT_RANGE: f32 = 110.0;
pub const WOLF_CHASE_SPEED: f32 = CITIZEN_SPEED * 1.35;
pub const WOLF_BITE_TIME: f32 = 0.3;

/// Seconds an upgrade from `level` to `level + 1` takes: 3 s for the first, 10 s for the last.
pub fn upgrade_time(level: u8) -> f32 {
    3.0 + (level.max(1) - 1) as f32 * 1.75
}

/// Seconds between two revived people for a healing hut: 10 s at level 1 down to 5 s at level 6.
pub fn heal_interval(level: u8) -> f32 {
    (11 - level.clamp(1, 6) as i32) as f32
}

/// A new block on the longhouse: room for this many more people.
pub const BLOCK_CAPACITY: i32 = 25;
/// Seconds to build a block.
pub const BLOCK_TIME: f32 = 5.0;

pub fn block_cost(blocks: u32) -> i32 {
    100 + 50 * blocks as i32
}

/// Can this gun shoot at flying draugr?
pub fn hits_air(k: TowerKind) -> bool {
    k == TowerKind::Flak
}

pub struct Base {
    pub name: &'static str,
    pub blurb: &'static str,
    pub cost: i32,
    pub dmg: f32,
    pub rate: f32,
    pub range: f32,
    pub splash: f32,
    pub min_range: f32,
    pub chain: u32,
    /// Burning: damage per second and how long a draugr keeps burning.
    pub burn: f32,
    pub burn_time: f32,
    pub color: Color,
}

pub fn base(k: TowerKind) -> Base {
    let b = Base { name: "", blurb: "", cost: 0, dmg: 0.0, rate: 1.0, range: 100.0, splash: 0.0, min_range: 0.0, chain: 0, burn: 0.0, burn_time: 0.0, color: Color::new(1.0, 1.0, 1.0, 1.0) };
    match k {
        TowerKind::Gatling => Base { name: "Berserker Gatling", blurb: "Triple-barrel plasma minigun", cost: 60, dmg: 6.0, rate: 6.0, range: 110.0, color: Color::new(1.0, 0.45, 0.2, 1.0), ..b },
        TowerKind::Cannon => Base { name: "Fenrir Railgun", blurb: "Magnetic slugs, small blast", cost: 100, dmg: 35.0, rate: 1.0, range: 130.0, splash: 32.0, color: Color::new(0.2, 0.9, 1.0, 1.0), ..b },
        TowerKind::Mortar => Base { name: "Mjölnir Howitzer", blurb: "Slow, huge blast, long range", cost: 150, dmg: 95.0, rate: 0.35, range: 230.0, splash: 55.0, min_range: 60.0, color: Color::new(1.0, 0.78, 0.25, 1.0), ..b },
        TowerKind::Tesla => Base { name: "Odin's Tesla Spire", blurb: "Chain lightning; only gun vs iron draugr", cost: 130, dmg: 22.0, rate: 1.5, range: 100.0, chain: 3, color: Color::new(0.55, 0.55, 1.0, 1.0), ..b },
        TowerKind::Flame => Base {
            name: "Surtr Flamethrower",
            blurb: "Fire cone, burning; only gun vs ants",
            cost: 90,
            dmg: 4.0,
            rate: 5.0,
            range: 85.0,
            burn: 9.0,
            burn_time: 3.0,
            color: Color::new(1.0, 0.35, 0.05, 1.0),
            ..b
        },
        TowerKind::Flak => Base {
            name: "Heimdall Flak",
            blurb: "Air defense: hits flyers + ground",
            cost: 120,
            dmg: 16.0,
            rate: 2.5,
            range: 170.0,
            splash: 18.0,
            color: Color::new(0.5, 1.0, 0.4, 1.0),
            ..b
        },
        TowerKind::Heal => Base {
            name: "Eir's Healing Hut",
            blurb: "Revives people (no weapon)",
            cost: 110,
            dmg: 0.0,
            rate: 0.0,
            range: 0.0,
            color: Color::new(0.55, 1.0, 0.8, 1.0),
            ..b
        },
        TowerKind::Barracks => Base {
            name: "Einherjar Barracks",
            blurb: "Soldiers escort citizens home",
            cost: 130,
            dmg: 0.0,
            rate: 0.0,
            range: 0.0,
            color: Color::new(0.95, 0.4, 0.3, 1.0),
            ..b
        },
    }
}

/// The three realms (overall levels) of a run, by map number: Midgard (map 1), Ragnarök (map 2,
/// healing huts unlocked), Valhalla (map 3 on, barracks unlocked).
pub fn realm_name(level: u32) -> &'static str {
    match level {
        0 | 1 => "Midgard",
        2 => "Ragnarök",
        _ => "Valhalla",
    }
}

/// First map on which this building can be built.
pub fn unlock_level(k: TowerKind) -> u32 {
    match k {
        TowerKind::Heal => 2,
        TowerKind::Barracks => 3,
        _ => 1,
    }
}

#[derive(Clone, Copy)]
pub struct Stats {
    pub dmg: f32,
    pub rate: f32,
    pub range: f32,
    pub splash: f32,
    pub min_range: f32,
    pub chain: u32,
    pub burn: f32,
    pub burn_time: f32,
}

/// Each upgrade: damage ×1.4, fire rate +12 %, range +6 %, blast +8 %, burn ×1.3 and +0.3 s;
/// Tesla jumps +1 at levels 3 and 5.
pub fn stats(k: TowerKind, level: u8) -> Stats {
    let b = base(k);
    let l = (level.max(1) - 1) as f32;
    let extra_jumps = if b.chain > 0 { (level >= 3) as u32 + (level >= 5) as u32 } else { 0 };
    Stats {
        dmg: b.dmg * 1.4f32.powf(l),
        rate: b.rate * (1.0 + 0.12 * l),
        range: b.range * (1.0 + 0.06 * l),
        splash: b.splash * (1.0 + 0.08 * l),
        min_range: b.min_range,
        chain: b.chain + extra_jumps,
        burn: b.burn * 1.3f32.powf(l),
        burn_time: if b.burn > 0.0 { b.burn_time + 0.3 * l } else { 0.0 },
    }
}

/// Price to go from `level` to `level + 1`.
pub fn upgrade_cost(k: TowerKind, level: u8) -> i32 {
    let c = base(k).cost as f32 * (0.5 + 0.25 * level as f32);
    ((c / 5.0).round() * 5.0) as i32
}

// ---------------------------------------------------------------- difficulty

pub struct Difficulty {
    pub name: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub money: f32,
    pub count: f32,
    /// How fast draugr at the longhouse kill people.
    pub kill_rate: f32,
    /// Points multiplier.
    pub score: f32,
}

pub fn difficulty(d: u32) -> Difficulty {
    match d.clamp(1, 5) {
        1 => Difficulty { name: "Lukewarm", hp: 0.6, speed: 0.9, money: 1.3, count: 0.8, kill_rate: 0.6, score: 0.5 },
        2 => Difficulty { name: "Brisk", hp: 0.8, speed: 0.95, money: 1.15, count: 0.9, kill_rate: 0.8, score: 0.75 },
        3 => Difficulty { name: "Grim", hp: 1.0, speed: 1.0, money: 1.0, count: 1.0, kill_rate: 1.0, score: 1.0 },
        4 => Difficulty { name: "Brutal", hp: 1.3, speed: 1.07, money: 0.9, count: 1.15, kill_rate: 1.25, score: 1.5 },
        _ => Difficulty { name: "Death March", hp: 1.85, speed: 1.15, money: 0.8, count: 1.4, kill_rate: 1.8, score: 2.5 },
    }
}

// ---------------------------------------------------------------- guns, zombies, effects

pub struct Tower {
    pub kind: TowerKind,
    pub pos: Vec2,
    pub level: u8,
    pub cooldown: f32,
    pub angle: f32,
    pub spent: i32,
    pub kills: u32,
    pub recoil: f32,
    /// Seconds left of a running upgrade (the gun does not work meanwhile) and its full length.
    pub upgrading: f32,
    pub upgrade_total: f32,
    /// Healing hut: seconds to the next revived person; `overcrowded`: the longhouse was full,
    /// so the hut now costs a person each time instead, until it is sold or a block is built.
    pub heal_t: f32,
    pub overcrowded: bool,
    pub revived: u32,
    /// Enemy kinds this gun has been told to ignore (empty = "any enemy", the default).
    pub excluded: Vec<ZKind>,
    /// Huts: size from the distance to the longhouse (1.0 next to it … 2.0 at the edge of the map).
    pub size: f32,
}

/// A person revived by a healing hut, walking to the longhouse.
pub struct Citizen {
    /// Unique number (soldiers and wolves remember citizens by it).
    pub id: u32,
    /// Id of the soldier escorting it (0 = alone).
    pub escort: u32,
    pub pos: Vec2,
    /// Current walking direction (wanders a little around the way to the longhouse).
    pub heading: f32,
    pub turn: f32,
    /// Stopped by the player (click to stop / go again).
    pub stopped: bool,
    /// 1.0 = unhurt; enemies touching it bring it down to 0.
    pub hp: f32,
    /// Waiting at the longhouse door.
    pub at_door: bool,
    pub alive: bool,
    /// The healing hut it came from (index into towers).
    pub src: usize,
    pub phase: f32,
}

pub const CITIZEN_SPEED: f32 = 20.0;
/// Seconds between two citizens going in through the longhouse door.
pub const DOOR_TIME: f32 = 1.5;
/// Seconds of contact with an enemy that kill a citizen.
pub const CITIZEN_HIT_TIME: f32 = 0.6;

/// A fire giant's fireball, flying at a citizen or at the longhouse.
pub struct Fireball {
    pub from: Vec2,
    pub to: Vec2,
    pub t: f32,
    pub dur: f32,
    pub strength: u8,
    pub at_house: bool,
}

/// Fire giant strength 1-3: throwing range, health factor, people killed by a fireball on the longhouse.
pub fn giant_range(strength: u8) -> f32 {
    [90.0, 130.0, 170.0][strength.clamp(1, 3) as usize - 1]
}
pub fn giant_hp(strength: u8) -> f32 {
    [1.0, 1.6, 2.3][strength.clamp(1, 3) as usize - 1]
}
pub fn fireball_people(strength: u8) -> f32 {
    1.0 + strength.clamp(1, 3) as f32
}
/// Seconds between two fireballs.
pub const FIREBALL_COOLDOWN: f32 = 3.0;
/// Chance that a fire giant comes in each of the last three waves.
pub const GIANT_CHANCE: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZKind {
    Walker,
    Runner,
    Brute,
    Boss,
    /// Flying draugr: slow, flies straight over the roofs to the longhouse.
    Flyer,
    /// Ghost wolf (varg): medium speed, leaves the streets, prowls around and attacks from another side.
    Wolf,
    /// Grave ants: tiny, always come in dozens; only the flamethrower can hurt them.
    Ant,
    /// Iron draugr: armoured in metal; only the Tesla Spire's lightning can hurt it.
    Iron,
    /// Muspel fire giant: end boss of the last three waves; throws fireballs at citizens and the longhouse.
    Giant,
}

pub const ALL_ZKINDS: [ZKind; 9] =
    [ZKind::Walker, ZKind::Runner, ZKind::Brute, ZKind::Boss, ZKind::Flyer, ZKind::Wolf, ZKind::Ant, ZKind::Iron, ZKind::Giant];

/// Can this gun hurt this kind of draugr? Flyers: only the flak. Ants: only the flamethrower.
/// Iron draugr: only the Tesla Spire. Everything else: every weapon (not the healing hut).
pub fn can_hurt(t: TowerKind, z: ZKind) -> bool {
    match z {
        ZKind::Flyer => t == TowerKind::Flak,
        ZKind::Ant => t == TowerKind::Flame,
        ZKind::Iron => t == TowerKind::Tesla,
        _ => !is_hut(t),
    }
}

/// Only one gun can hurt this kind (it gets that gun's first attention).
pub fn is_special(z: ZKind) -> bool {
    matches!(z, ZKind::Flyer | ZKind::Ant | ZKind::Iron)
}

/// Name and one-line description for the help screen and warnings.
pub fn zinfo(z: ZKind) -> (&'static str, &'static str, &'static str) {
    match z {
        ZKind::Walker => ("Draugr walker", "Shambles along the streets.", "wave 1+"),
        ZKind::Runner => ("Draugr runner", "Fast and frail.", "wave 3+"),
        ZKind::Brute => ("Shield brute", "Helmet and round shield, slow and tough.", "wave 4+"),
        ZKind::Boss => ("Draugr jarl", "The boss: huge, slow, growls.", "waves 5 and 10"),
        ZKind::Flyer => ("Wraith (flyer)", "Flies slowly straight over the roofs.", "wave 2+"),
        ZKind::Wolf => ("Ghost wolf", "Leaves the streets, attacks from another side.", "wave 3+"),
        ZKind::Ant => ("Grave ants", "Always a dozen at once, tiny and quick.", "wave 4+"),
        ZKind::Iron => ("Iron draugr", "Metal-plated: bullets and fire bounce off.", "wave 5+"),
        ZKind::Giant => ("Muspel fire giant", "End boss: throws fireballs at citizens and the longhouse.", "waves 8-10, sometimes"),
    }
}

/// The wave a kind first appears in.
pub fn first_wave(z: ZKind) -> u32 {
    match z {
        ZKind::Walker => 1,
        ZKind::Flyer => 2,
        ZKind::Runner | ZKind::Wolf => 3,
        ZKind::Brute | ZKind::Ant => 4,
        ZKind::Boss | ZKind::Iron => 5,
        ZKind::Giant => 8,
    }
}

/// How many grave ants come in one swarm.
pub const ANT_DOZEN: usize = 12;

/// Seconds between "the wave is beaten (or its last draugr reached the longhouse)" and the next wave.
pub const AUTO_WAVE_DELAY: f32 = 3.0;

pub struct ZSpec {
    pub hp: f32,
    pub speed: f32,
    pub reward: i32,
    pub radius: f32,
}

pub fn zspec(k: ZKind) -> ZSpec {
    match k {
        ZKind::Walker => ZSpec { hp: 50.0, speed: 38.0, reward: 5, radius: 9.0 },
        ZKind::Runner => ZSpec { hp: 30.0, speed: 70.0, reward: 6, radius: 8.0 },
        ZKind::Brute => ZSpec { hp: 220.0, speed: 24.0, reward: 15, radius: 12.5 },
        ZKind::Boss => ZSpec { hp: 1500.0, speed: 20.0, reward: 100, radius: 18.0 },
        ZKind::Flyer => ZSpec { hp: 70.0, speed: 18.0, reward: 12, radius: 10.0 },
        ZKind::Wolf => ZSpec { hp: 60.0, speed: 48.0, reward: 8, radius: 8.5 },
        ZKind::Ant => ZSpec { hp: 8.0, speed: 42.0, reward: 1, radius: 4.0 },
        ZKind::Iron => ZSpec { hp: 120.0, speed: 26.0, reward: 20, radius: 11.0 },
        ZKind::Giant => ZSpec { hp: 900.0, speed: 18.0, reward: 120, radius: 17.0 },
    }
}

/// People per second one draugr kills while it stands at the longhouse: bigger and faster draugr
/// kill more. Walker ≈ 0.9/s, runner ≈ 1.0/s, brute ≈ 1.4/s, jarl ≈ 2.7/s (difficulty 3).
pub fn kill_rate(radius: f32, speed: f32) -> f32 {
    let size = radius / 9.0;
    0.9 * size * size * (0.5 + 0.5 * speed / 38.0)
}

pub struct Zombie {
    pub kind: ZKind,
    pub path: usize,
    pub dist: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub pos: Vec2,
    pub dir: Vec2,
    pub alive: bool,
    pub phase: f32,
    pub side: f32,
    pub hit_flash: f32,
    /// Seconds of burning left, damage per second, and the gun that set it on fire.
    pub burn_t: f32,
    pub burn_dps: f32,
    pub burn_src: usize,
    /// Reached the longhouse and is killing people.
    pub attacking: bool,
    pub base_pos: Vec2,
    /// Flying draugr: straight line from `fly_from`, `fly_len` px to the longhouse.
    pub flying: bool,
    pub fly_from: Vec2,
    pub fly_len: f32,
    /// Its own off-street route (ghost wolves), instead of a street route.
    pub own_path: Option<crate::map::Path>,
    /// Which wave it belongs to.
    pub wave: u32,
    /// Escalation stage 0..=3: bigger and stronger (never faster).
    pub tier: u8,
    /// Fire giant strength 1-3 (0 for everyone else) and seconds until its next fireball.
    pub strength: u8,
    pub throw_cd: f32,
    /// Ghost wolves: id of the citizen being hunted (0 = none); `lost_way`: needs a new prowl route.
    pub prey: u32,
    pub lost_way: bool,
}

impl Zombie {
    /// Body size including its escalation.
    pub fn radius(&self) -> f32 {
        zspec(self.kind).radius * tier_size(self.tier)
    }
}

/// Escalation stage for a map level and wave: none on maps 1-2; I from map 3 (waves 6+),
/// II from map 5, III from map 7 (waves 6+) and always from map 9.
pub fn escalation(level: u32, wave: u32) -> u8 {
    let base = ((level.max(1) - 1) / 2) as i32 + if wave >= 6 { 1 } else { 0 } - 1;
    base.clamp(0, 3) as u8
}

/// Escalations: size ×1.25 / 1.5 / 1.75, health ×1.6 / 2.2 / 2.8, reward and points ×1.5 / 2 / 2.5.
pub fn tier_size(tier: u8) -> f32 {
    1.0 + 0.25 * tier as f32
}
pub fn tier_hp(tier: u8) -> f32 {
    1.0 + 0.6 * tier as f32
}
pub fn tier_reward(tier: u8) -> f32 {
    1.0 + 0.5 * tier as f32
}
pub fn tier_name(tier: u8) -> &'static str {
    ["", "I", "II", "III"][tier.min(3) as usize]
}

pub struct Shell {
    pub from: Vec2,
    pub to: Vec2,
    pub t: f32,
    pub dur: f32,
    pub dmg: f32,
    pub splash: f32,
    pub arc: f32,
    pub tower: usize,
    /// Fired by this kind of gun; `air`: bursts in the air and only hurts flyers.
    pub kind: TowerKind,
    pub air: bool,
}

pub enum Fx {
    Tracer { a: Vec2, b: Vec2, ttl: f32 },
    Boom { p: Vec2, r: f32, ttl: f32, max: f32 },
    Bolt { pts: Vec<Vec2>, ttl: f32 },
    Text { p: Vec2, s: String, ttl: f32, color: Color },
    Splat { p: Vec2, r: f32, ttl: f32 },
    Smoke { p: Vec2, v: Vec2, r: f32, ttl: f32, life: f32 },
    Scorch { p: Vec2, r: f32, ttl: f32 },
    Flash { p: Vec2, angle: f32, size: f32, ttl: f32 },
    Fire { p: Vec2, v: Vec2, r: f32, ttl: f32, life: f32 },
    /// Black flak burst in the air.
    Flak { p: Vec2, r: f32, ttl: f32 },
    /// Green light from a healing hut to the longhouse.
    Heal { a: Vec2, b: Vec2, ttl: f32 },
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Outcome {
    Playing,
    Won,
    Lost,
}

pub struct Game {
    pub field: Field,
    pub level: u32,
    pub diff: u32,
    pub towers: Vec<Tower>,
    pub zombies: Vec<Zombie>,
    pub shells: Vec<Shell>,
    pub fx: Vec<Fx>,
    pub money: i32,
    /// People living in the longhouse; the map is lost when nobody is left.
    pub people: f32,
    pub people_max: i32,
    pub wave: u32,
    pub queue: Vec<(f32, ZKind, usize, f32, u32)>, // (time until spawn, kind, path, hp multiplier, wave)
    /// Counting down to the automatic next wave, and why.
    pub auto_timer: Option<f32>,
    pub auto_reason: &'static str,
    pub auto_waves: u32,
    pub ant_warned: bool,
    pub iron_warned: bool,
    /// Kinds that appeared this frame (the app shows a "first sight" card for new ones).
    pub spawned_kinds: Vec<ZKind>,
    /// People walking from healing huts to the longhouse, and fireballs in the air.
    pub citizens: Vec<Citizen>,
    pub fireballs: Vec<Fireball>,
    pub door_timer: f32,
    pub citizens_lost: u32,
    pub citizens_home: u32,
    pub fireballs_thrown: u32,
    pub soldiers: Vec<Soldier>,
    /// Next id for citizens and soldiers.
    pub next_id: u32,
    pub escorts_done: u32,
    pub citizens_eaten: u32,
    pub bonus_pending: Option<u32>,
    pub outcome: Outcome,
    pub time: f32,
    pub shots: u32,
    pub hits: u32,
    pub kills: u32,
    pub leaked: u32,
    pub burn_damage: f32,
    pub sfx: Vec<Sfx>,
    /// Points for this run (carried from map to map).
    pub score: i64,
    pub penalty_acc: f32,
    pub lost_acc: f32,
    /// The "flying draugr" warning was shown on this map.
    pub flyer_warned: bool,
    pub flyer_kills: u32,
    /// Extra blocks built on the longhouse, and seconds left on the one being built.
    pub blocks: u32,
    pub block_build: f32,
    pub revived: u32,
}

/// People in the longhouse: 100 on the first map, +50 per map.
pub fn population(level: u32) -> i32 {
    100 + 50 * (level as i32 - 1)
}

pub fn start_money(level: u32, diff: u32) -> i32 {
    ((250 + 75 * (level as i32 - 1)) as f32 * difficulty(diff).money).round() as i32
}

pub fn hp_mult(level: u32, wave: u32, diff: u32) -> f32 {
    1.12f32.powi(wave as i32 - 1) * (1.0 + 0.25 * (level as f32 - 1.0)) * difficulty(diff).hp
}

/// Points for destroying one zombie (before the difficulty multiplier).
pub fn kill_points(k: ZKind, level: u32) -> i64 {
    let p = match k {
        ZKind::Walker => 10,
        ZKind::Runner => 15,
        ZKind::Brute => 40,
        ZKind::Boss => 300,
        ZKind::Flyer => 25,
        ZKind::Wolf => 15,
        ZKind::Ant => 3,
        ZKind::Iron => 50,
        ZKind::Giant => 400,
    };
    p * level as i64
}

/// Points lost for every person a draugr kills.
pub fn person_penalty(level: u32) -> i64 {
    5 * level as i64
}

/// Points for every person still alive when a map is cleared.
pub fn level_clear_bonus(people: i32, level: u32) -> i64 {
    people.max(0) as i64 * 10 * level as i64
}

/// Points for clearing a wave.
pub fn wave_points(wave: u32) -> i64 {
    25 * wave as i64
}

pub fn wave_bonus(wave: u32) -> i32 {
    20 + 5 * wave as i32
}

/// The zombies of one wave, in spawn order, and the gap between them.
pub fn wave_plan(wave: u32, diff: u32) -> (Vec<ZKind>, f32) {
    let n = ((8 + 3 * wave) as f32 * difficulty(diff).count).round() as u32;
    let mut v = Vec::new();
    for i in 0..n {
        let k = if wave >= 4 && i % 6 == 5 {
            ZKind::Brute
        } else if wave >= 3 && i % 4 == 1 {
            ZKind::Runner
        } else {
            ZKind::Walker
        };
        v.push(k);
    }
    // Iron draugr from wave 5 (two on wave 10), near the front.
    if wave >= 5 {
        let iron = ((wave / 5) as f32 * difficulty(diff).count).round().max(1.0) as usize;
        for f in 0..iron {
            let at = (2 + f * 3).min(v.len());
            v.insert(at, ZKind::Iron);
        }
    }
    // Grave ants from wave 4: always whole dozens (two dozens from wave 8), as one swarm.
    if wave >= 4 {
        let dozens = if wave >= 8 { 2 } else { 1 };
        let at = (v.len() / 3).min(v.len());
        for _ in 0..(dozens * ANT_DOZEN) {
            v.insert(at, ZKind::Ant);
        }
    }
    // Ghost wolves from wave 3: one more every third wave, mixed in the middle.
    if wave >= 3 {
        let wolves = ((wave / 3) as f32 * difficulty(diff).count).round().max(1.0) as usize;
        for f in 0..wolves {
            let at = (v.len() / 2 + f * 2).min(v.len());
            v.insert(at, ZKind::Wolf);
        }
    }
    // Flying draugr from wave 2: one more every second wave, mixed in near the end.
    if wave >= 2 {
        let flyers = ((wave / 2) as f32 * difficulty(diff).count).round().max(1.0) as usize;
        for f in 0..flyers {
            let at = v.len().saturating_sub(f * 3 + 1);
            v.insert(at, ZKind::Flyer);
        }
    }
    if wave % 5 == 0 {
        v.push(ZKind::Boss);
    }
    let interval = (0.95 - 0.05 * wave as f32).max(0.35);
    (v, interval)
}
