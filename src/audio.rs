//! All sound is made by the program itself (no recorded files): weapon shots, explosions,
//! zombie growls, a Viking war horn and a looping techno beat.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, PlaySoundParams, Sound};
use std::f32::consts::TAU;

const SR: f32 = 44100.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Gatling,
    Rail,
    HowitzerFire,
    Boom,
    Zap,
    Death,
    Leak,
    Horn,
    Build,
    Upgrade,
    Sell,
    Win,
    Lose,
    Click,
    Flame,
    Flak,
    Screech,
    /// Boss (draugr jarl) growl.
    Growl,
    /// A person revived by a healing hut.
    Heal,
    /// A ghost wolf howls as it appears.
    Howl,
    /// Heavy metal footsteps of an iron draugr.
    Clank,
}

const ALL: [Sfx; 21] = [
    Sfx::Gatling,
    Sfx::Rail,
    Sfx::HowitzerFire,
    Sfx::Boom,
    Sfx::Zap,
    Sfx::Death,
    Sfx::Leak,
    Sfx::Horn,
    Sfx::Build,
    Sfx::Upgrade,
    Sfx::Sell,
    Sfx::Win,
    Sfx::Lose,
    Sfx::Click,
    Sfx::Flame,
    Sfx::Flak,
    Sfx::Screech,
    Sfx::Growl,
    Sfx::Heal,
    Sfx::Howl,
    Sfx::Clank,
];

/// (volume, shortest gap between two plays in seconds)
fn mix(s: Sfx) -> (f32, f64) {
    match s {
        Sfx::Gatling => (0.22, 0.06),
        Sfx::Rail => (0.45, 0.08),
        Sfx::HowitzerFire => (0.5, 0.1),
        Sfx::Boom => (0.55, 0.09),
        Sfx::Zap => (0.35, 0.08),
        Sfx::Death => (0.4, 0.07),
        Sfx::Leak => (0.6, 0.3),
        Sfx::Horn => (0.7, 0.5),
        Sfx::Build => (0.6, 0.05),
        Sfx::Upgrade => (0.55, 0.05),
        Sfx::Sell => (0.5, 0.05),
        Sfx::Win => (0.75, 1.0),
        Sfx::Lose => (0.75, 1.0),
        Sfx::Click => (0.4, 0.03),
        Sfx::Flame => (0.35, 0.18),
        Sfx::Flak => (0.35, 0.07),
        Sfx::Screech => (0.45, 0.6),
        Sfx::Growl => (0.85, 1.2),
        Sfx::Heal => (0.4, 0.3),
        Sfx::Howl => (0.3, 2.0),
        Sfx::Clank => (0.5, 1.0),
    }
}

pub const MUSIC_VOLUME: f32 = 0.35;

struct Rng(u32);
impl Rng {
    fn noise(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn n(sec: f32) -> usize {
    (sec * SR) as usize
}
fn dec(t: f32, d: f32) -> f32 {
    (-t / d).exp()
}
fn saw(phase: f32) -> f32 {
    2.0 * (phase - phase.floor()) - 1.0
}
fn square(phase: f32) -> f32 {
    if (phase - phase.floor()) < 0.5 {
        1.0
    } else {
        -1.0
    }
}
fn lp(buf: &mut [f32], fc: f32) {
    let a = 1.0 - (-TAU * fc / SR).exp();
    let mut y = 0.0;
    for x in buf.iter_mut() {
        y += a * (*x - y);
        *x = y;
    }
}
fn hp(buf: &mut [f32], fc: f32) {
    let a = 1.0 - (-TAU * fc / SR).exp();
    let mut y = 0.0;
    for x in buf.iter_mut() {
        y += a * (*x - y);
        *x -= y;
    }
}
fn add(dst: &mut [f32], src: &[f32], gain: f32) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d += s * gain;
    }
}
fn normalize(buf: &mut [f32], peak: f32) {
    let m = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    if m > 0.0 {
        for x in buf.iter_mut() {
            *x *= peak / m;
        }
    }
}
/// Sine/saw oscillator with a frequency that changes over time.
fn osc(len: usize, f: impl Fn(f32) -> f32, wave: fn(f32) -> f32, amp: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut out = vec![0.0; len];
    let mut ph = 0.0f32;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / SR;
        ph += f(t) / SR;
        *o = wave(ph) * amp(t);
    }
    out
}
fn sine(p: f32) -> f32 {
    (p * TAU).sin()
}
fn noise(len: usize, seed: u32, amp: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut r = Rng(seed);
    (0..len).map(|i| r.noise() * amp(i as f32 / SR)).collect()
}

fn horn(len_s: f32, f0: impl Fn(f32) -> f32 + Copy, attack: f32) -> Vec<f32> {
    let len = n(len_s);
    let mut out = vec![0.0; len];
    let (mut p1, mut p2, mut p3) = (0.0f32, 0.0f32, 0.0f32);
    let mut y = 0.0;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / SR;
        let f = f0(t) * (1.0 + 0.012 * (TAU * 5.0 * t).sin());
        p1 += f / SR;
        p2 += f * 1.5 / SR;
        p3 += f * 2.0 / SR;
        let x = saw(p1) + 0.55 * saw(p2) + 0.3 * saw(p3);
        let env = (t / attack).min(1.0) * ((len_s - t) / 0.45).clamp(0.0, 1.0);
        let fc = 300.0 + 1300.0 * (t / attack).min(1.0);
        let a = 1.0 - (-TAU * fc / SR).exp();
        y += a * (x - y);
        *o = y * env;
    }
    out
}

fn notes(freqs: &[f32], each: f32, wave: fn(f32) -> f32, cutoff: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for &f in freqs {
        out.extend(osc(n(each), |_| f, wave, |t| dec(t, each * 0.7)));
    }
    out.extend(vec![0.0; n(0.15)]);
    lp(&mut out, cutoff);
    out
}

pub fn synth(s: Sfx) -> Vec<f32> {
    let mut b = match s {
        Sfx::Gatling => {
            let len = n(0.09);
            let mut a = noise(len, 11, |t| dec(t, 0.012));
            lp(&mut a, 6000.0);
            let c = osc(len, |t| 300.0 + 1800.0 * (-t * 30.0).exp(), sine, |t| 0.5 * dec(t, 0.03));
            add(&mut a, &c, 1.0);
            a
        }
        Sfx::Rail => {
            let len = n(0.5);
            let mut a = osc(len, |t| 200.0 + 3800.0 * (-t * 25.0).exp(), saw, |t| 0.4 * dec(t, 0.08));
            lp(&mut a, 5000.0);
            let th = osc(len, |t| 40.0 + 110.0 * (-t * 8.0).exp(), sine, |t| 0.8 * dec(t, 0.12));
            let mut nz = noise(len, 21, |t| 0.4 * dec(t, 0.05));
            lp(&mut nz, 3000.0);
            add(&mut a, &th, 1.0);
            add(&mut a, &nz, 1.0);
            a
        }
        Sfx::HowitzerFire => {
            let len = n(0.6);
            let mut a = osc(len, |t| 30.0 + 60.0 * (-t * 6.0).exp(), sine, |t| dec(t, 0.18));
            let mut nz = noise(len, 31, |t| 0.9 * dec(t, 0.15));
            lp(&mut nz, 800.0);
            add(&mut a, &nz, 1.0);
            let mut crack = noise(len, 32, |t| 0.5 * dec(t, 0.008));
            hp(&mut crack, 2000.0);
            add(&mut a, &crack, 1.0);
            a
        }
        Sfx::Boom => {
            let len = n(1.1);
            let mut a = noise(len, 41, |t| dec(t, 0.35));
            lp(&mut a, 500.0);
            lp(&mut a, 900.0);
            let rumble = osc(len, |t| 38.0 + 30.0 * (-t * 4.0).exp(), sine, |t| 0.5 * dec(t, 0.4));
            add(&mut a, &rumble, 1.0);
            let crack = noise(len, 42, |t| 0.35 * dec(t, 0.012));
            add(&mut a, &crack, 1.0);
            a
        }
        Sfx::Zap => {
            let len = n(0.3);
            let mut r = Rng(51);
            let mut gate = 1.0;
            let mut a: Vec<f32> = (0..len)
                .map(|i| {
                    let t = i as f32 / SR;
                    if i % 90 == 0 {
                        gate = if r.noise() > -0.2 { 1.0 } else { 0.1 };
                    }
                    (r.noise() * 0.7 + 0.4 * square(t * 120.0)) * gate * dec(t, 0.1)
                })
                .collect();
            hp(&mut a, 900.0);
            a
        }
        Sfx::Death => {
            let len = n(0.45);
            let mut a = osc(len, |t| 115.0 - 120.0 * t + 9.0 * (TAU * 17.0 * t).sin(), saw, |t| (t / 0.03).min(1.0) * dec(t, 0.2));
            lp(&mut a, 900.0);
            let mut sq = noise(len, 61, |t| 0.6 * dec(t, 0.05));
            lp(&mut sq, 1500.0);
            add(&mut a, &sq, 1.0);
            a
        }
        Sfx::Leak => {
            let mut a = osc(n(0.5), |t| if t < 0.25 { 220.0 } else { 165.0 }, square, |t| 0.35 * ((0.5 - t) / 0.05).clamp(0.0, 1.0));
            lp(&mut a, 2000.0);
            a
        }
        Sfx::Horn => horn(1.8, |_| 98.0, 0.25),
        Sfx::Build => {
            let len = n(0.35);
            let mut a = vec![0.0; len];
            for (k, f) in [620.0f32, 1130.0, 1720.0, 2650.0].iter().enumerate() {
                let o = osc(len, |_| *f, sine, |t| 0.25 * dec(t, 0.07 / (1.0 + k as f32 * 0.3)));
                add(&mut a, &o, 1.0);
            }
            let th = osc(len, |t| 60.0 + 100.0 * (-t * 20.0).exp(), sine, |t| 0.7 * dec(t, 0.05));
            add(&mut a, &th, 1.0);
            a
        }
        Sfx::Upgrade => notes(&[523.25, 659.25, 783.99, 1046.5, 1318.5], 0.09, square, 3500.0),
        Sfx::Sell => notes(&[783.99, 659.25, 523.25], 0.08, square, 2500.0),
        Sfx::Win => {
            let mut a = horn(2.4, |t| if t < 0.9 { 110.0 } else { 146.83 }, 0.2);
            let arp = notes(&[587.33, 739.99, 880.0, 1174.66, 880.0, 1174.66], 0.12, square, 3000.0);
            let off = n(0.9);
            for (i, s) in arp.iter().enumerate() {
                if off + i < a.len() {
                    a[off + i] += s * 0.25;
                }
            }
            a
        }
        Sfx::Lose => horn(2.2, |t| 110.0 - 35.0 * (t / 2.2), 0.15),
        Sfx::Click => osc(n(0.04), |_| 1500.0, sine, |t| 0.5 * dec(t, 0.01)),
        Sfx::Flame => {
            // A roaring whoosh: rumbling low noise with a soft start.
            let len = n(0.4);
            let mut a = noise(len, 81, |t| (t / 0.05).min(1.0) * dec(t, 0.18));
            lp(&mut a, 1400.0);
            let mut hiss = noise(len, 82, |t| 0.25 * (t / 0.03).min(1.0) * dec(t, 0.1));
            hp(&mut hiss, 3000.0);
            add(&mut a, &hiss, 1.0);
            a
        }
        Sfx::Flak => {
            // Sharp double crack of the anti-air cannon.
            let len = n(0.25);
            let mut a = noise(len, 91, |t| dec(t, 0.02) + if t > 0.06 { 0.6 * dec(t - 0.06, 0.02) } else { 0.0 });
            lp(&mut a, 4500.0);
            let th = osc(len, |t| 70.0 + 120.0 * (-t * 30.0).exp(), sine, |t| 0.6 * dec(t, 0.05));
            add(&mut a, &th, 1.0);
            a
        }
        Sfx::Screech => {
            // A flying draugr's shriek: a wavering high cry that falls.
            let len = n(0.7);
            let mut a = osc(len, |t| 1300.0 - 700.0 * t + 120.0 * (TAU * 9.0 * t).sin(), saw, |t| (t / 0.05).min(1.0) * dec(t, 0.3));
            lp(&mut a, 3000.0);
            let breath = noise(len, 92, |t| 0.3 * dec(t, 0.25));
            add(&mut a, &breath, 1.0);
            hp(&mut a, 400.0);
            a
        }
        Sfx::Clank => {
            // Two heavy metal steps: a dull thud with a ringing, inharmonic metal tone.
            let len = n(0.9);
            let mut a = vec![0.0; len];
            for (step, at) in [(0u32, 0.0f32), (1, 0.42)] {
                let start = n(at);
                let l = len - start;
                let mut s = osc(l, |t| 55.0 + 60.0 * (-t * 25.0).exp(), sine, |t| 0.8 * dec(t, 0.06));
                for f in [410.0f32, 1037.0, 1650.0] {
                    let ring = osc(l, move |_| f * (1.0 + step as f32 * 0.03), sine, |t| 0.18 * dec(t, 0.12));
                    add(&mut s, &ring, 1.0);
                }
                for (i, x) in s.iter().enumerate() {
                    a[start + i] += *x;
                }
            }
            a
        }
        Sfx::Howl => {
            // A ghost wolf's low snarling growl: a deep, rough voice around 100 Hz that rumbles
            // and rattles, with a throaty hiss on top, swelling twice like a threat.
            let len_s = 1.3;
            let len = n(len_s);
            let env = move |t: f32| {
                let swell = 0.75 + 0.25 * (TAU * 1.5 * t).sin();
                (t / 0.12).min(1.0) * ((len_s - t) / 0.35).clamp(0.0, 1.0) * swell
            };
            let pitch = |t: f32| 92.0 + 18.0 * (TAU * 1.5 * t).sin() + 7.0 * (TAU * 17.0 * t).sin();
            let mut a = osc(len, pitch, saw, env);
            let under = osc(len, move |t| pitch(t) * 0.5, saw, move |t| 0.7 * env(t));
            add(&mut a, &under, 1.0);
            // Rattle in the throat: chop the voice ~26 times a second.
            for (i, x) in a.iter_mut().enumerate() {
                let t = i as f32 / SR;
                *x *= 0.45 + 0.55 * (TAU * 26.0 * t + 0.8 * (TAU * 3.0 * t).sin()).sin().abs();
            }
            lp(&mut a, 520.0);
            let mut snarl = noise(len, 94, move |t| 0.22 * env(t));
            lp(&mut snarl, 700.0);
            lp(&mut snarl, 700.0);
            hp(&mut snarl, 150.0);
            add(&mut a, &snarl, 1.0);
            a
        }
        Sfx::Heal => {
            // A soft bell: two clear tones that ring out.
            let len = n(0.9);
            let mut a = osc(len, |_| 880.0, sine, |t| 0.5 * dec(t, 0.35));
            let b2 = osc(len, |_| 1318.5, sine, |t| 0.3 * dec(t, 0.25));
            let b3 = osc(len, |_| 1760.0, sine, |t| 0.15 * dec(t, 0.15));
            add(&mut a, &b2, 1.0);
            add(&mut a, &b3, 1.0);
            a
        }
        Sfx::Growl => {
            // The jarl's deep growl: a rough, rumbling low voice with a throaty rattle.
            let len = n(1.4);
            let env = |t: f32| (t / 0.15).min(1.0) * ((1.4 - t) / 0.4).clamp(0.0, 1.0);
            let mut a = osc(len, |t| 52.0 + 10.0 * (TAU * 1.3 * t).sin() + 6.0 * (TAU * 23.0 * t).sin(), saw, env);
            let b2 = osc(len, |t| 78.0 + 12.0 * (TAU * 1.1 * t).sin(), saw, move |t| 0.6 * env(t));
            add(&mut a, &b2, 1.0);
            // Rattle: chop the sound 30 times a second.
            for (i, x) in a.iter_mut().enumerate() {
                let t = i as f32 / SR;
                *x *= 0.55 + 0.45 * (TAU * 30.0 * t).sin().abs();
            }
            lp(&mut a, 500.0);
            let mut grit = noise(len, 93, move |t| 0.35 * env(t));
            lp(&mut grit, 700.0);
            add(&mut a, &grit, 1.0);
            a
        }
    };
    normalize(&mut b, 0.9);
    b
}

/// Four bars of techno at 128 BPM with a Viking horn drone, made to loop.
pub fn music() -> Vec<f32> {
    let beat = 60.0 / 128.0;
    let total = n(beat * 16.0);
    let mut out = vec![0.0f32; total];
    let place = |out: &mut Vec<f32>, at: f32, s: &[f32], g: f32| {
        let o = n(at);
        for (i, x) in s.iter().enumerate() {
            let j = (o + i) % out.len();
            out[j] += x * g;
        }
    };
    let kick = osc(n(0.3), |t| 45.0 + 110.0 * (-t * 25.0).exp(), sine, |t| dec(t, 0.16));
    let mut hat = noise(n(0.05), 71, |t| dec(t, 0.015));
    hp(&mut hat, 7000.0);
    let mut clap = noise(n(0.15), 72, |t| dec(t, 0.05));
    hp(&mut clap, 900.0);
    lp(&mut clap, 4000.0);
    for b in 0..16 {
        let t = b as f32 * beat;
        place(&mut out, t, &kick, 0.9);
        place(&mut out, t + beat / 2.0, &hat, 0.18);
        if b % 2 == 1 {
            place(&mut out, t, &clap, 0.28);
        }
    }
    // Bass line in D minor, one note per eighth.
    let d2 = 73.42;
    let f2 = 87.31;
    let a1 = 55.0;
    let c2 = 65.41;
    let g1 = 49.0;
    let bars = [[d2, d2, f2, d2, a1, d2, c2, d2], [d2, d2, f2, d2, a1, d2, c2, d2], [g1, g1, c2, g1, d2, g1, f2, g1], [a1, a1, c2, a1, d2, c2, a1, c2]];
    for (bi, bar) in bars.iter().enumerate() {
        for (ni, &f) in bar.iter().enumerate() {
            let len = n(beat / 2.0);
            let mut note = vec![0.0; len];
            let mut ph = 0.0f32;
            let mut y = 0.0;
            for (i, o) in note.iter_mut().enumerate() {
                let t = i as f32 / SR;
                ph += f / SR;
                let fc = 200.0 + 1400.0 * dec(t, 0.06);
                let a = 1.0 - (-TAU * fc / SR).exp();
                y += a * (saw(ph) - y);
                *o = y * dec(t, 0.16);
            }
            place(&mut out, (bi * 8 + ni) as f32 * beat / 2.0, &note, 0.5);
        }
    }
    // Low horn drone (D and A), breathing slowly.
    let mut pad = vec![0.0; total];
    let (mut p1, mut p2) = (0.0f32, 0.0f32);
    for (i, o) in pad.iter_mut().enumerate() {
        let t = i as f32 / SR;
        p1 += 146.83 / SR;
        p2 += 220.0 / SR;
        let breath = 0.6 + 0.4 * (TAU * t / (beat * 8.0)).sin();
        *o = (saw(p1) + 0.7 * saw(p2)) * breath;
    }
    lp(&mut pad, 500.0);
    lp(&mut pad, 700.0);
    add(&mut out, &pad, 0.12);
    normalize(&mut out, 0.7);
    out
}

pub fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&(SR as u32).to_le_bytes());
    v.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}

pub struct Audio {
    sounds: Vec<Option<Sound>>,
    music: Option<Sound>,
    last: Vec<f64>,
    pub muted: bool,
    pub played: u32,
}

impl Audio {
    /// A silent stand-in (used by the automatic checks so they make no noise).
    pub fn silent() -> Audio {
        Audio { sounds: (0..ALL.len()).map(|_| None).collect(), music: None, last: vec![-10.0; ALL.len()], muted: true, played: 0 }
    }

    pub async fn load() -> Audio {
        let mut sounds = Vec::new();
        for s in ALL {
            sounds.push(load_sound_from_bytes(&wav(&synth(s))).await.ok());
        }
        let music = load_sound_from_bytes(&wav(&music())).await.ok();
        let a = Audio { sounds, music, last: vec![-10.0; ALL.len()], muted: false, played: 0 };
        if let Some(m) = &a.music {
            play_sound(m, PlaySoundParams { looped: true, volume: MUSIC_VOLUME });
        }
        a
    }

    pub fn play(&mut self, s: Sfx, now: f64) {
        let i = ALL.iter().position(|x| *x == s).unwrap();
        let (vol, gap) = mix(s);
        if now - self.last[i] < gap {
            return;
        }
        self.last[i] = now;
        self.played += 1;
        if self.muted {
            return;
        }
        if let Some(snd) = &self.sounds[i] {
            play_sound(snd, PlaySoundParams { looped: false, volume: vol });
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if let Some(m) = &self.music {
            set_sound_volume(m, if self.muted { 0.0 } else { MUSIC_VOLUME });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Zero crossings per second: a rough measure of pitch.
    fn crossings(s: &[f32]) -> f32 {
        let z = s.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
        z as f32 / (s.len() as f32 / SR)
    }

    #[test]
    fn wolf_growls_low() {
        let wolf = synth(Sfx::Howl);
        let growl = synth(Sfx::Growl);
        let (w, g) = (crossings(&wolf), crossings(&growl));
        println!("wolf {w:.0} crossings/s, jarl growl {g:.0} crossings/s");
        assert!(w < 700.0, "wolf sound should be low and growly");
    }
}
