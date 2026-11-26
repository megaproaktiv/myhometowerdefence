//! Finding the player's location and downloading real streets from OpenStreetMap.
//!
//! * Location: IP lookup (ipwho.is, ipapi.co, ip-api.com) or a typed place (Nominatim search).
//! * Streets: Overpass API, every road with a `highway` tag inside a small box.
//! Results are cached in the system temp folder so a level loads instantly the second time.

use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct GeoLoc {
    pub lat: f64,
    pub lon: f64,
    pub label: String,
}

pub struct RawWay {
    pub name: Option<String>,
    pub kind: String,
    pub nodes: Vec<i64>,
}

pub struct RawMap {
    pub nodes: HashMap<i64, (f64, f64)>, // id -> (lat, lon)
    pub ways: Vec<RawWay>,
}

const USER_AGENT: &str = "MyHomeTowerDefense/0.1 (hobby game)";

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(30))
        .user_agent(USER_AGENT)
        .build()
}

fn get_json(a: &ureq::Agent, url: &str) -> Result<Value, String> {
    let r = a.get(url).call().map_err(|e| e.to_string())?;
    let s = r.into_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

fn place_label(city: Option<&str>, country: Option<&str>) -> String {
    match (city, country) {
        (Some(c), Some(k)) if !c.is_empty() => format!("{c}, {k}"),
        (Some(c), _) if !c.is_empty() => c.to_string(),
        (_, Some(k)) => k.to_string(),
        _ => "your area".to_string(),
    }
}

/// Approximate location of this computer from its internet connection.
pub fn locate_by_ip() -> Result<GeoLoc, String> {
    let a = agent();
    let mut errs = Vec::new();
    match get_json(&a, "https://ipwho.is/") {
        Ok(v) => {
            if let (Some(lat), Some(lon)) = (v["latitude"].as_f64(), v["longitude"].as_f64()) {
                return Ok(GeoLoc { lat, lon, label: place_label(v["city"].as_str(), v["country"].as_str()) });
            }
            errs.push("ipwho.is: no position".to_string());
        }
        Err(e) => errs.push(format!("ipwho.is: {e}")),
    }
    match get_json(&a, "https://ipapi.co/json/") {
        Ok(v) => {
            if let (Some(lat), Some(lon)) = (v["latitude"].as_f64(), v["longitude"].as_f64()) {
                return Ok(GeoLoc { lat, lon, label: place_label(v["city"].as_str(), v["country_name"].as_str()) });
            }
            errs.push("ipapi.co: no position".to_string());
        }
        Err(e) => errs.push(format!("ipapi.co: {e}")),
    }
    match get_json(&a, "http://ip-api.com/json/") {
        Ok(v) => {
            if let (Some(lat), Some(lon)) = (v["lat"].as_f64(), v["lon"].as_f64()) {
                return Ok(GeoLoc { lat, lon, label: place_label(v["city"].as_str(), v["country"].as_str()) });
            }
            errs.push("ip-api.com: no position".to_string());
        }
        Err(e) => errs.push(format!("ip-api.com: {e}")),
    }
    Err(errs.join("; "))
}

/// Look up a typed town or address.
pub fn geocode(query: &str) -> Result<GeoLoc, String> {
    let a = agent();
    let r = a
        .get("https://nominatim.openstreetmap.org/search")
        .query("format", "jsonv2")
        .query("limit", "1")
        .query("q", query)
        .call()
        .map_err(|e| e.to_string())?;
    let s = r.into_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&s).map_err(|e| e.to_string())?;
    let first = v.get(0).ok_or_else(|| format!("nothing found for \"{query}\""))?;
    let lat: f64 = first["lat"].as_str().and_then(|s| s.parse().ok()).ok_or("bad answer")?;
    let lon: f64 = first["lon"].as_str().and_then(|s| s.parse().ok()).ok_or("bad answer")?;
    let mut label = first["display_name"].as_str().unwrap_or(query).to_string();
    // Keep the label short: first three parts of the address.
    let parts: Vec<&str> = label.split(", ").collect();
    if parts.len() > 3 {
        label = parts[..3].join(", ");
    }
    Ok(GeoLoc { lat, lon, label })
}

fn cache_dir() -> PathBuf {
    std::env::temp_dir().join("myhometowerdefense")
}

fn cache_file(lat: f64, lon: f64) -> PathBuf {
    cache_dir().join(format!("streets_{:.4}_{:.4}.json", lat, lon))
}

pub fn cached_streets(lat: f64, lon: f64) -> Option<String> {
    std::fs::read_to_string(cache_file(lat, lon)).ok()
}

/// Download every road inside the box (south, west, north, east) from the Overpass API.
pub fn fetch_streets(lat: f64, lon: f64, s: f64, w: f64, n: f64, e: f64) -> Result<String, String> {
    if let Some(c) = cached_streets(lat, lon) {
        return Ok(c);
    }
    // `out body geom qt` lists each road with its points in one answer (lighter than also
    // asking for every node separately).
    let q = format!(
        "[out:json][timeout:50];way[\"highway\"~\"^(motorway|trunk|primary|secondary|tertiary|unclassified|residential|living_street|pedestrian|road|motorway_link|trunk_link|primary_link|secondary_link|tertiary_link)$\"]({s:.6},{w:.6},{n:.6},{e:.6});out body geom qt;"
    );
    let a = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .user_agent(USER_AGENT)
        .build();
    let mut errs = Vec::new();
    let servers = [
        "https://overpass-api.de/api/interpreter",
        "https://maps.mail.ru/osm/tools/overpass/api/interpreter",
        "https://overpass.kumi.systems/api/interpreter",
        "https://overpass.private.coffee/api/interpreter",
    ];
    // Two rounds over all servers: the free servers are often busy for a moment.
    for round in 0..2 {
        for url in servers {
            match a.post(url).send_form(&[("data", q.as_str())]) {
                Ok(r) => match r.into_string() {
                    Ok(body) => match parse_overpass(&body) {
                        Ok(raw) if !raw.ways.is_empty() => {
                            let _ = std::fs::create_dir_all(cache_dir());
                            let _ = std::fs::write(cache_file(lat, lon), &body);
                            return Ok(body);
                        }
                        Ok(_) if body.contains("\"remark\"") => errs.push(format!("{url}: server busy")),
                        Ok(_) => return Ok(body), // really no roads here
                        Err(_) => errs.push(format!("{url}: unreadable answer")),
                    },
                    Err(e) => errs.push(format!("{url}: {e}")),
                },
                Err(e) => errs.push(format!("{url}: {e}")),
            }
        }
        if round == 0 {
            std::thread::sleep(Duration::from_secs(3));
        }
    }
    Err(errs.join("; "))
}

pub fn parse_overpass(body: &str) -> Result<RawMap, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let els = v["elements"].as_array().ok_or("no elements")?;
    let mut nodes = HashMap::new();
    let mut ways = Vec::new();
    for el in els {
        match el["type"].as_str() {
            Some("node") => {
                if let (Some(id), Some(lat), Some(lon)) = (el["id"].as_i64(), el["lat"].as_f64(), el["lon"].as_f64()) {
                    nodes.insert(id, (lat, lon));
                }
            }
            Some("way") => {
                let ids: Vec<i64> = el["nodes"].as_array().map(|a| a.iter().filter_map(|n| n.as_i64()).collect()).unwrap_or_default();
                if ids.len() < 2 {
                    continue;
                }
                // `out geom` answers carry the points inside the way.
                if let Some(geom) = el["geometry"].as_array() {
                    for (id, g) in ids.iter().zip(geom.iter()) {
                        if let (Some(lat), Some(lon)) = (g["lat"].as_f64(), g["lon"].as_f64()) {
                            nodes.insert(*id, (lat, lon));
                        }
                    }
                }
                let tags = &el["tags"];
                ways.push(RawWay {
                    name: tags["name"].as_str().map(|s| s.to_string()),
                    kind: tags["highway"].as_str().unwrap_or("road").to_string(),
                    nodes: ids,
                });
            }
            _ => {}
        }
    }
    Ok(RawMap { nodes, ways })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uses the internet with a public place (not the player's location). Run with `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn search_and_download_public_place() {
        let l = geocode("Rathausmarkt, Hamburg").expect("geocode");
        println!("found {} at {:.4},{:.4}", l.label, l.lat, l.lon);
        let (s, w, n, e) = crate::map::query_box(l.lat, l.lon);
        let body = fetch_streets(l.lat, l.lon, s, w, n, e).expect("streets");
        let raw = parse_overpass(&body).expect("parse");
        let f = crate::map::build_field(&raw, l.lat, l.lon, 3, 3, true).expect("field");
        println!("{} roads, {} labels, {} routes, home on {}", f.roads.len(), f.labels.len(), f.paths.len(), f.home_street);
        for p in &f.paths {
            println!("  route {:.0} px: {}", p.len, p.streets.join(" -> "));
        }
        assert!(!f.paths.is_empty());
    }
}
