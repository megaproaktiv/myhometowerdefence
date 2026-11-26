//! Turns raw street data into a small playing field: roads, street-name labels,
//! the safe house in the middle and the zombie routes from the edges to it.

use crate::geo::{RawMap, RawWay};
use macroquad::math::{vec2, Vec2};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// Playing field size in pixels.
pub const MAP_W: f32 = 1000.0;
pub const MAP_H: f32 = 740.0;
/// Metres per pixel: the field covers 600 m x 444 m of real ground.
pub const M_PER_PX: f64 = 0.6;
/// Extra border loaded around the field so streets run in from the edges.
pub const MARGIN_PX: f64 = 220.0;

#[derive(Clone)]
pub struct Road {
    pub pts: Vec<Vec2>,
    pub width: f32,
    pub name: Option<String>,
    pub major: bool,
}

#[derive(Clone)]
pub struct Label {
    pub text: String,
    pub pos: Vec2,
    pub angle: f32,
    pub size: u16,
}

#[derive(Clone)]
pub struct Path {
    pub pts: Vec<Vec2>,
    pub cum: Vec<f32>,
    pub len: f32,
    pub streets: Vec<String>,
}

impl Path {
    pub fn new(pts: Vec<Vec2>, streets: Vec<String>) -> Path {
        let mut cum = vec![0.0];
        for i in 1..pts.len() {
            let d = pts[i].distance(pts[i - 1]);
            cum.push(cum[i - 1] + d);
        }
        let len = *cum.last().unwrap();
        Path { pts, cum, len, streets }
    }
    pub fn pos_at(&self, d: f32) -> Vec2 {
        if d <= 0.0 {
            return self.pts[0];
        }
        if d >= self.len {
            return *self.pts.last().unwrap();
        }
        let i = match self.cum.binary_search_by(|c| c.partial_cmp(&d).unwrap()) {
            Ok(i) => i.min(self.pts.len() - 2),
            Err(i) => i - 1,
        };
        let seg = self.cum[i + 1] - self.cum[i];
        let t = if seg > 0.0 { (d - self.cum[i]) / seg } else { 0.0 };
        self.pts[i].lerp(self.pts[i + 1], t)
    }
    pub fn dir_at(&self, d: f32) -> Vec2 {
        let a = self.pos_at(d - 2.0);
        let b = self.pos_at(d + 2.0);
        (b - a).normalize_or_zero()
    }
}

#[derive(Clone)]
pub struct House {
    pub pos: Vec2,
    pub size: Vec2,
    pub angle: f32,
    pub shade: f32,
}

#[derive(Clone)]
pub struct Field {
    pub roads: Vec<Road>,
    pub labels: Vec<Label>,
    pub paths: Vec<Path>,
    pub home: Vec2,
    pub home_street: String,
    pub houses: Vec<House>,
    /// Trees: position and crown radius.
    pub trees: Vec<(Vec2, f32)>,
    /// Ground patches: position, radius, kind (0 dark grass, 1 light grass, 2 mud, 3 dry earth).
    pub patches: Vec<(Vec2, f32, u8)>,
    /// Segments for the "is this spot on a road" test: (a, b, half width).
    pub segs: Vec<(Vec2, Vec2, f32)>,
    pub real: bool,
}

fn road_width(kind: &str) -> (f32, bool) {
    match kind {
        "motorway" | "trunk" => (24.0, true),
        "primary" => (20.0, true),
        "secondary" => (18.0, true),
        "tertiary" => (16.0, true),
        "pedestrian" => (10.0, false),
        k if k.ends_with("_link") => (12.0, false),
        _ => (13.0, false),
    }
}

pub fn project(lat: f64, lon: f64, clat: f64, clon: f64) -> Vec2 {
    let x = (lon - clon) * clat.to_radians().cos() * 111_320.0 / M_PER_PX;
    let y = -(lat - clat) * 110_574.0 / M_PER_PX;
    vec2(MAP_W / 2.0 + x as f32, MAP_H / 2.0 + y as f32)
}

/// Bounding box (south, west, north, east) to download for a field centred on (clat, clon).
pub fn query_box(clat: f64, clon: f64) -> (f64, f64, f64, f64) {
    let half_w_m = (MAP_W as f64 / 2.0 + MARGIN_PX) * M_PER_PX;
    let half_h_m = (MAP_H as f64 / 2.0 + MARGIN_PX) * M_PER_PX;
    let dlat = half_h_m / 110_574.0;
    let dlon = half_w_m / (111_320.0 * clat.to_radians().cos());
    (clat - dlat, clon - dlon, clat + dlat, clon + dlon)
}

/// Move `metres` from (lat, lon) toward compass bearing `deg` (0 = north, 90 = east).
pub fn offset(lat: f64, lon: f64, deg: f64, metres: f64) -> (f64, f64) {
    let r = deg.to_radians();
    let dn = metres * r.cos();
    let de = metres * r.sin();
    (lat + dn / 110_574.0, lon + de / (111_320.0 * lat.to_radians().cos()))
}

fn inside(p: Vec2, pad: f32) -> bool {
    p.x >= -pad && p.y >= -pad && p.x <= MAP_W + pad && p.y <= MAP_H + pad
}

pub fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let l2 = ab.length_squared();
    if l2 < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f32) / (1u64 << 31) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// Build the playing field. `n_paths` is how many zombie routes to pick.
pub fn build_field(raw: &RawMap, clat: f64, clon: f64, n_paths: usize, seed: u64, real: bool) -> Option<Field> {
    // Project every node that a way uses.
    let mut idx: HashMap<i64, usize> = HashMap::new();
    let mut pos: Vec<Vec2> = Vec::new();
    let ways: Vec<&RawWay> = raw.ways.iter().collect();
    for w in &ways {
        for id in &w.nodes {
            if idx.contains_key(id) {
                continue;
            }
            if let Some(&(lat, lon)) = raw.nodes.get(id) {
                idx.insert(*id, pos.len());
                pos.push(project(lat, lon, clat, clon));
            }
        }
    }
    let n = pos.len();
    if n < 2 {
        return None;
    }
    let mut adj: Vec<Vec<(usize, f32, usize)>> = vec![Vec::new(); n];
    let mut roads = Vec::new();
    let mut segs = Vec::new();
    for (wi, w) in ways.iter().enumerate() {
        let ids: Vec<usize> = w.nodes.iter().filter_map(|id| idx.get(id).copied()).collect();
        if ids.len() < 2 {
            continue;
        }
        let (width, major) = road_width(&w.kind);
        for pair in ids.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let d = pos[a].distance(pos[b]);
            adj[a].push((b, d, wi));
            adj[b].push((a, d, wi));
            if inside(pos[a], 40.0) || inside(pos[b], 40.0) {
                segs.push((pos[a], pos[b], width / 2.0));
            }
        }
        let pts: Vec<Vec2> = ids.iter().map(|&i| pos[i]).collect();
        if pts.iter().any(|p| inside(*p, 60.0)) || pts.windows(2).any(|s| seg_dist(vec2(MAP_W / 2.0, MAP_H / 2.0), s[0], s[1]) < 700.0) {
            roads.push(Road { pts, width, name: w.name.clone(), major });
        }
    }

    // Area that counts as "on the field" for routes (field plus a small border).
    const PAD: f32 = 30.0;
    let inner: Vec<bool> = pos.iter().map(|p| inside(*p, PAD)).collect();

    // Largest connected piece of road network inside the field.
    let mut comp = vec![usize::MAX; n];
    let mut best = (0usize, 0usize); // (size, comp id)
    let mut cid = 0;
    for s in 0..n {
        if !inner[s] || comp[s] != usize::MAX {
            continue;
        }
        let mut stack = vec![s];
        comp[s] = cid;
        let mut size = 0;
        while let Some(u) = stack.pop() {
            size += 1;
            for &(v, _, _) in &adj[u] {
                if inner[v] && comp[v] == usize::MAX {
                    comp[v] = cid;
                    stack.push(v);
                }
            }
        }
        if size > best.0 {
            best = (size, cid);
        }
        cid += 1;
    }
    if best.0 < 3 {
        return None;
    }
    let centre = vec2(MAP_W / 2.0, MAP_H / 2.0);
    // Safe house: the network node closest to the middle, preferring junctions and named streets.
    let score = |i: usize| {
        let named = adj[i].iter().any(|&(_, _, wi)| ways[wi].name.is_some());
        pos[i].distance(centre) - if adj[i].len() >= 3 { 25.0 } else { 0.0 } - if named { 60.0 } else { 0.0 }
    };
    let home_i = (0..n)
        .filter(|&i| comp[i] == best.1)
        .min_by(|&a, &b| score(a).partial_cmp(&score(b)).unwrap())?;
    if pos[home_i].distance(centre) > 260.0 {
        return None;
    }

    // Shortest walking distance from every field node to the safe house.
    let mut dist = vec![f32::INFINITY; n];
    let mut pred: Vec<(usize, usize)> = vec![(usize::MAX, usize::MAX); n];
    let mut heap = BinaryHeap::new();
    dist[home_i] = 0.0;
    heap.push(Reverse(((0.0f32).to_bits(), home_i)));
    while let Some(Reverse((dbits, u))) = heap.pop() {
        let du = f32::from_bits(dbits);
        if du > dist[u] {
            continue;
        }
        for &(v, w, wi) in &adj[u] {
            if !inner[v] {
                continue;
            }
            let nd = du + w;
            if nd < dist[v] {
                dist[v] = nd;
                pred[v] = (u, wi);
                heap.push(Reverse((nd.to_bits(), v)));
            }
        }
    }

    // Entry points: road segments that cross the field border.
    struct Cand {
        inner: usize,
        start: Vec2,
        score: f32,
        way: usize,
    }
    let mut cands: Vec<Cand> = Vec::new();
    for a in 0..n {
        if !inner[a] || !dist[a].is_finite() {
            continue;
        }
        for &(b, _, wi) in &adj[a] {
            if inner[b] {
                continue;
            }
            // Find where the segment leaves the padded field.
            let (pa, pb) = (pos[a], pos[b]);
            let (mut lo, mut hi) = (0.0f32, 1.0f32);
            for _ in 0..24 {
                let m = (lo + hi) / 2.0;
                if inside(pa.lerp(pb, m), PAD) {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            let start = pa.lerp(pb, lo);
            let d = dist[a] + pa.distance(start);
            if d < 250.0 {
                continue;
            }
            cands.push(Cand { inner: a, start, score: d, way: wi });
        }
    }
    if cands.is_empty() {
        return None;
    }
    // Prefer longer routes (more time to shoot), with a little variety per level.
    let mut rng = Rng(seed.wrapping_mul(2654435761).wrapping_add(17));
    for c in cands.iter_mut() {
        c.score *= rng.range(0.85, 1.15);
        if ways[c.way].name.is_some() {
            c.score *= 1.1;
        }
        // Very long winding routes get boring: cap the bonus.
        c.score = c.score.min(1300.0 + rng.range(0.0, 200.0));
    }
    cands.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
    let home = pos[home_i];
    let mut chosen: Vec<usize> = Vec::new();
    for min_sep in [70f32, 40.0, 15.0] {
        for (ci, c) in cands.iter().enumerate() {
            if chosen.len() >= n_paths {
                break;
            }
            if chosen.contains(&ci) {
                continue;
            }
            let ang = (c.start - home).to_angle();
            let ok = chosen.iter().all(|&o| {
                let oa = (cands[o].start - home).to_angle();
                let mut d = (ang - oa).abs().to_degrees();
                if d > 180.0 {
                    d = 360.0 - d;
                }
                d >= min_sep
            });
            if ok {
                chosen.push(ci);
            }
        }
    }

    let way_name = |wi: usize| ways[wi].name.clone();
    let mut paths = Vec::new();
    for &ci in &chosen {
        let c = &cands[ci];
        let mut pts = vec![c.start];
        let mut streets: Vec<String> = Vec::new();
        if let Some(nm) = way_name(c.way) {
            streets.push(nm);
        }
        let mut u = c.inner;
        let mut guard = 0;
        loop {
            pts.push(pos[u]);
            if u == home_i || guard > 100_000 {
                break;
            }
            let (p, wi) = pred[u];
            if p == usize::MAX {
                break;
            }
            if let Some(nm) = way_name(wi) {
                if streets.last() != Some(&nm) {
                    streets.push(nm);
                }
            }
            u = p;
            guard += 1;
        }
        // Start a little outside the visible field so zombies walk in.
        let dir = (pts[0] - pts[1]).normalize_or_zero();
        pts.insert(0, pts[0] + dir * 30.0);
        let mut dedup: Vec<String> = Vec::new();
        for s in streets {
            if !dedup.contains(&s) {
                dedup.push(s);
            }
        }
        paths.push(Path::new(pts, dedup));
    }
    if paths.is_empty() {
        return None;
    }

    // Street of the safe house.
    let home_street = adj[home_i]
        .iter()
        .find_map(|&(_, _, wi)| way_name(wi))
        .or_else(|| paths.iter().find_map(|p| p.streets.last().cloned()))
        .unwrap_or_else(|| "an unnamed street".to_string());

    let route_names: Vec<&String> = paths.iter().flat_map(|p| p.streets.iter()).collect();
    let mut labels = make_labels(&ways, &idx, &pos, &route_names);
    labels.retain(|l| {
        let half = l.text.chars().count() as f32 * l.size as f32 * 0.26;
        let dir = vec2(l.angle.cos(), l.angle.sin());
        seg_dist(home, l.pos - dir * half, l.pos + dir * half) > 40.0
    });
    let houses = make_houses(&segs, seed);
    let trees = make_trees(&segs, &houses, seed);
    let patches = make_patches(seed);

    Some(Field { roads, labels, paths, home, home_street, houses, trees, patches, segs, real })
}

fn make_labels(ways: &[&RawWay], idx: &HashMap<i64, usize>, pos: &[Vec2], route_names: &[&String]) -> Vec<Label> {
    struct Run {
        name: String,
        a: Vec2,
        b: Vec2,
        len: f32,
        route: bool,
    }
    let mut runs: Vec<Run> = Vec::new();
    for w in ways {
        let Some(name) = &w.name else { continue };
        let pts: Vec<Vec2> = w.nodes.iter().filter_map(|id| idx.get(id).map(|&i| pos[i])).collect();
        let route = route_names.iter().any(|r| *r == name);
        let mut i = 0;
        while i + 1 < pts.len() {
            let a = pts[i];
            if !inside(a, -12.0) {
                i += 1;
                continue;
            }
            let dir0 = (pts[i + 1] - a).normalize_or_zero();
            let mut j = i + 1;
            while j < pts.len() && inside(pts[j], -12.0) {
                let d = (pts[j] - pts[j - 1]).normalize_or_zero();
                if d.dot(dir0) < 0.97 {
                    break;
                }
                j += 1;
            }
            let end = j - 1;
            if end > i {
                let b = pts[end];
                runs.push(Run { name: name.clone(), a, b, len: a.distance(b), route });
                i = end;
            } else {
                i += 1;
            }
        }
    }
    runs.sort_by(|x, y| (y.route, y.len as i32).cmp(&(x.route, x.len as i32)));
    let mut labels: Vec<Label> = Vec::new();
    let mut count: HashMap<String, usize> = HashMap::new();
    for r in runs {
        let size: u16 = 14;
        let w = r.name.chars().count() as f32 * size as f32 * 0.52;
        if r.len < w + 24.0 {
            continue;
        }
        let mid = (r.a + r.b) / 2.0;
        let c = count.get(&r.name).copied().unwrap_or(0);
        if c >= 2 {
            continue;
        }
        if labels.iter().any(|l| l.text == r.name && l.pos.distance(mid) < 380.0) {
            continue;
        }
        if labels.iter().any(|l| l.pos.distance(mid) < 70.0) {
            continue;
        }
        let mut ang = (r.b - r.a).to_angle();
        if ang > std::f32::consts::FRAC_PI_2 {
            ang -= std::f32::consts::PI;
        } else if ang < -std::f32::consts::FRAC_PI_2 {
            ang += std::f32::consts::PI;
        }
        count.insert(r.name.clone(), c + 1);
        labels.push(Label { text: r.name, pos: mid, angle: ang, size });
    }
    labels
}

fn make_houses(segs: &[(Vec2, Vec2, f32)], seed: u64) -> Vec<House> {
    let mut rng = Rng(seed ^ 0x9e3779b97f4a7c15);
    let mut houses: Vec<House> = Vec::new();
    for _ in 0..1400 {
        if houses.len() >= 260 {
            break;
        }
        let p = vec2(rng.range(0.0, MAP_W), rng.range(0.0, MAP_H));
        let mut best = (f32::INFINITY, Vec2::X, 0.0);
        for &(a, b, hw) in segs {
            let d = seg_dist(p, a, b) - hw;
            if d < best.0 {
                best = (d, b - a, hw);
            }
        }
        if !(8.0..40.0).contains(&best.0) {
            continue;
        }
        let size = vec2(rng.range(14.0, 26.0), rng.range(12.0, 20.0));
        if houses.iter().any(|h| h.pos.distance(p) < 24.0) {
            continue;
        }
        // Houses must not overlap a road.
        let r = size.length() / 2.0;
        if segs.iter().any(|&(a, b, hw)| seg_dist(p, a, b) < hw + r * 0.8) {
            continue;
        }
        houses.push(House { pos: p, size, angle: best.1.to_angle(), shade: rng.range(0.0, 1.0) });
    }
    houses
}

fn make_patches(seed: u64) -> Vec<(Vec2, f32, u8)> {
    let mut rng = Rng(seed ^ 0x2545_f491_4f6c_dd1d);
    let mut out = Vec::new();
    for _ in 0..70 {
        let c = vec2(rng.range(-40.0, MAP_W + 40.0), rng.range(-40.0, MAP_H + 40.0));
        let kind = (rng.next() * 4.0) as u8 % 4;
        let size = rng.range(25.0, 70.0);
        // Each patch is a cluster of overlapping blobs.
        for _ in 0..4 {
            let p = c + vec2(rng.range(-size, size), rng.range(-size, size) * 0.7);
            out.push((p, rng.range(size * 0.4, size * 0.9), kind));
        }
    }
    out
}

fn make_trees(segs: &[(Vec2, Vec2, f32)], houses: &[House], seed: u64) -> Vec<(Vec2, f32)> {
    let mut rng = Rng(seed ^ 0x51ed_270b_a3c4_9f11);
    let mut trees: Vec<(Vec2, f32)> = Vec::new();
    for _ in 0..2500 {
        if trees.len() >= 220 {
            break;
        }
        let p = vec2(rng.range(0.0, MAP_W), rng.range(0.0, MAP_H));
        let r = rng.range(5.0, 10.0);
        if segs.iter().any(|&(a, b, hw)| seg_dist(p, a, b) < hw + r + 3.0) {
            continue;
        }
        if houses.iter().any(|h| h.pos.distance(p) < h.size.length() / 2.0 + r) {
            continue;
        }
        if trees.iter().any(|(q, rq)| q.distance(p) < (r + rq) * 0.7) {
            continue;
        }
        trees.push((p, r));
    }
    trees
}

/// A made-up town used when there is no internet (and for the automatic checks).
pub fn sample_town(seed: u64) -> RawMap {
    const NAMES: [&str; 20] = [
        "Maple Street", "Oak Avenue", "Cedar Lane", "Birch Road", "Elm Street", "Willow Way", "Pine Street",
        "Chestnut Avenue", "Station Road", "Mill Lane", "Church Street", "Park Avenue", "School Lane",
        "Bridge Street", "Garden Way", "Hill Road", "Market Street", "Linden Street", "Old Road", "Meadow Lane",
    ];
    let mut rng = Rng(seed.wrapping_mul(7919).wrapping_add(3));
    let mut names: Vec<&str> = NAMES.to_vec();
    for i in (1..names.len()).rev() {
        let j = (rng.next() * (i + 1) as f32) as usize % (i + 1);
        names.swap(i, j);
    }
    let mut xs = vec![-200.0f32];
    while *xs.last().unwrap() < MAP_W + 200.0 {
        let l = *xs.last().unwrap();
        xs.push(l + rng.range(150.0, 230.0));
    }
    let mut ys = vec![-200.0f32];
    while *ys.last().unwrap() < MAP_H + 200.0 {
        let l = *ys.last().unwrap();
        ys.push(l + rng.range(130.0, 200.0));
    }
    let mut nodes = HashMap::new();
    let to_ll = |p: Vec2| -> (f64, f64) {
        let lat = -((p.y - MAP_H / 2.0) as f64) * M_PER_PX / 110_574.0;
        let lon = ((p.x - MAP_W / 2.0) as f64) * M_PER_PX / 111_320.0;
        (lat, lon)
    };
    let id = |i: usize, j: usize| (i * 1000 + j) as i64 + 1;
    for (i, &x) in xs.iter().enumerate() {
        for (j, &y) in ys.iter().enumerate() {
            let p = vec2(x + rng.range(-18.0, 18.0), y + rng.range(-18.0, 18.0));
            nodes.insert(id(i, j), to_ll(p));
        }
    }
    let mut ways = Vec::new();
    let mut ni = 0;
    let main_col = xs.len() / 2;
    let main_row = ys.len() / 2;
    for i in 0..xs.len() {
        let name = names[ni % names.len()].to_string();
        ni += 1;
        let kind = if i == main_col { "primary" } else { "residential" };
        // Break some streets into pieces for a less regular town.
        let mut cur: Vec<i64> = Vec::new();
        for j in 0..ys.len() {
            cur.push(id(i, j));
            if i != main_col && j > 0 && j + 1 < ys.len() && rng.next() < 0.12 {
                if cur.len() >= 2 {
                    ways.push(RawWay { name: Some(name.clone()), kind: kind.into(), nodes: cur.clone() });
                }
                cur = vec![];
            }
        }
        if cur.len() >= 2 {
            ways.push(RawWay { name: Some(name.clone()), kind: kind.into(), nodes: cur });
        }
    }
    for j in 0..ys.len() {
        let name = names[ni % names.len()].to_string();
        ni += 1;
        let kind = if j == main_row { "secondary" } else { "residential" };
        let mut cur: Vec<i64> = Vec::new();
        for i in 0..xs.len() {
            cur.push(id(i, j));
            if j != main_row && i > 0 && i + 1 < xs.len() && rng.next() < 0.22 {
                if cur.len() >= 2 {
                    ways.push(RawWay { name: Some(name.clone()), kind: kind.into(), nodes: cur.clone() });
                }
                cur = vec![];
            }
        }
        if cur.len() >= 2 {
            ways.push(RawWay { name: Some(name.clone()), kind: kind.into(), nodes: cur });
        }
    }
    // One diagonal old road across town.
    let mut diag = Vec::new();
    let k = xs.len().min(ys.len());
    for t in 0..k {
        diag.push(id(t, t));
    }
    ways.push(RawWay { name: Some(names[ni % names.len()].to_string()), kind: "tertiary".into(), nodes: diag });
    RawMap { nodes, ways }
}

// ---------------------------------------------------------------- tiles and the sample world

/// Size of one map tile in metres (the playing field).
pub const TILE_W_M: f64 = MAP_W as f64 * M_PER_PX;
pub const TILE_H_M: f64 = MAP_H as f64 * M_PER_PX;

/// Centre of tile (tx east, ty north) next to the home tile (0, 0). Tiles touch each other,
/// so cleared maps join into one connected area.
pub fn tile_center(home_lat: f64, home_lon: f64, tx: i32, ty: i32) -> (f64, f64) {
    let lat = home_lat + ty as f64 * TILE_H_M / 110_574.0;
    let lon = home_lon + tx as f64 * TILE_W_M / (111_320.0 * home_lat.to_radians().cos());
    (lat, lon)
}

fn hash3(a: i64, b: i64, c: i64) -> f32 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (c as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    ((h >> 40) as f32) / (1u64 << 24) as f32
}

/// The made-up sample town as one endless, consistent world, so neighbouring tiles join up.
/// World pixels: x east, y south; tile (tx, ty) is centred on (tx·MAP_W, −ty·MAP_H).
/// Returns the streets around the tile plus the tile centre as (lat, lon) for `build_field`.
pub fn sample_world(tx: i32, ty: i32) -> (RawMap, f64, f64) {
    const STREETS: [&str; 12] = [
        "Maple Street", "Oak Street", "Cedar Lane", "Birch Street", "Elm Street", "Willow Way", "Pine Street",
        "Chestnut Street", "Church Street", "Mill Lane", "School Lane", "Linden Street",
    ];
    const ROADS: [&str; 12] = [
        "Station Road", "Park Avenue", "Bridge Road", "Garden Way", "Hill Road", "Market Avenue", "Meadow Lane",
        "Harbour Road", "Forge Avenue", "Raven Road", "Fjord Avenue", "Rune Road",
    ];
    const SX: f32 = 190.0;
    const SY: f32 = 165.0;
    let to_ll = |x: f32, y: f32| -> (f64, f64) { (-(y as f64) * M_PER_PX / 110_574.0, x as f64 * M_PER_PX / 111_320.0) };
    let cx = tx as f32 * MAP_W;
    let cy = -ty as f32 * MAP_H;
    let (xmin, xmax) = (cx - MAP_W / 2.0 - 320.0, cx + MAP_W / 2.0 + 320.0);
    let (ymin, ymax) = (cy - MAP_H / 2.0 - 320.0, cy + MAP_H / 2.0 + 320.0);
    let i0 = (xmin / SX).floor() as i64;
    let i1 = (xmax / SX).ceil() as i64;
    let j0 = (ymin / SY).floor() as i64;
    let j1 = (ymax / SY).ceil() as i64;
    let id = |i: i64, j: i64| (i + 100_000) * 1_000_000 + (j + 100_000);
    let mut nodes = HashMap::new();
    for i in i0..=i1 {
        for j in j0..=j1 {
            let x = i as f32 * SX + (hash3(i, 0, 1) - 0.5) * 60.0 + (hash3(i, j, 2) - 0.5) * 28.0;
            let y = j as f32 * SY + (hash3(j, 0, 3) - 0.5) * 50.0 + (hash3(i, j, 4) - 0.5) * 28.0;
            nodes.insert(id(i, j), to_ll(x, y));
        }
    }
    let mut ways = Vec::new();
    let mut push = |name: String, kind: &str, run: &mut Vec<i64>| {
        if run.len() >= 2 {
            ways.push(RawWay { name: Some(name), kind: kind.to_string(), nodes: run.clone() });
        }
        run.clear();
    };
    // North-south streets.
    for i in i0..=i1 {
        let main = i.rem_euclid(5) == 0;
        let name = STREETS[(hash3(i, 9, 9) * STREETS.len() as f32) as usize % STREETS.len()].to_string();
        let kind = if main { "primary" } else { "residential" };
        let mut run = Vec::new();
        for j in j0..=j1 {
            run.push(id(i, j));
            if !main && j < j1 && hash3(i, j, 5) < 0.12 {
                push(name.clone(), kind, &mut run);
            }
        }
        push(name, kind, &mut run);
    }
    // East-west roads.
    for j in j0..=j1 {
        let main = j.rem_euclid(4) == 0;
        let name = ROADS[(hash3(j, 8, 8) * ROADS.len() as f32) as usize % ROADS.len()].to_string();
        let kind = if main { "secondary" } else { "residential" };
        let mut run = Vec::new();
        for i in i0..=i1 {
            run.push(id(i, j));
            if !main && i < i1 && hash3(i, j, 6) < 0.2 {
                push(name.clone(), kind, &mut run);
            }
        }
        push(name, kind, &mut run);
    }
    // Old diagonal roads every 7 blocks.
    for k in ((i0 - j1) / 7 - 1)..=((i1 - j0) / 7 + 1) {
        let mut run = Vec::new();
        for i in i0..=i1 {
            let j = i - k * 7;
            if j >= j0 && j <= j1 {
                run.push(id(i, j));
            }
        }
        push(if k.rem_euclid(2) == 0 { "Old Road".into() } else { "Ridge Way".into() }, "tertiary", &mut run);
    }
    let (clat, clon) = to_ll(cx, cy);
    (RawMap { nodes, ways }, clat, clon)
}
