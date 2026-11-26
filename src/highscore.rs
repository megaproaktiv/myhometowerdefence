//! High-score list: the 10 best runs with score, level reached, date and place.
//! Saved in the player's home folder (`.myhometowerdefense/highscores.json`).

use serde_json::{json, Value};
use std::path::PathBuf;

pub const MAX_ENTRIES: usize = 10;

#[derive(Clone, Debug)]
pub struct Entry {
    pub score: i64,
    pub level: u32,
    pub date: String,
    pub place: String,
    /// 1 Lukewarm .. 5 Death March.
    pub difficulty: u32,
    /// The player's name, typed in when the run made the list.
    pub name: String,
}

/// The game's folder in the player's home folder.
pub fn data_dir() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    home.join(".myhometowerdefense")
}

fn file() -> PathBuf {
    data_dir().join("highscores.json")
}

/// The name typed last time (offered again next time).
pub fn last_name() -> String {
    std::fs::read_to_string(data_dir().join("name.txt")).map(|s| s.trim().to_string()).unwrap_or_default()
}

pub fn set_last_name(name: &str) {
    let _ = std::fs::create_dir_all(data_dir());
    let _ = std::fs::write(data_dir().join("name.txt"), name);
}

/// Would this score make the top 10?
pub fn qualifies(list: &[Entry], score: i64) -> bool {
    score > 0 && (list.len() < MAX_ENTRIES || list.iter().any(|e| score > e.score))
}

pub fn load() -> Vec<Entry> {
    let Ok(s) = std::fs::read_to_string(file()) else { return Vec::new() };
    let Ok(v) = serde_json::from_str::<Value>(&s) else { return Vec::new() };
    let mut out: Vec<Entry> = v
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    Some(Entry {
                        score: e["score"].as_i64()?,
                        level: e["level"].as_u64().unwrap_or(1) as u32,
                        date: e["date"].as_str().unwrap_or("").to_string(),
                        place: e["place"].as_str().unwrap_or("").to_string(),
                        difficulty: e["difficulty"].as_u64().unwrap_or(3) as u32,
                        name: e["name"].as_str().unwrap_or("").to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| b.score.cmp(&a.score));
    out.truncate(MAX_ENTRIES);
    out
}

pub fn save(list: &[Entry]) {
    let v: Vec<Value> = list.iter().map(|e| json!({"score": e.score, "level": e.level, "date": e.date, "place": e.place, "difficulty": e.difficulty, "name": e.name})).collect();
    let f = file();
    if let Some(dir) = f.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(f, serde_json::to_string_pretty(&v).unwrap_or_default());
}

/// Insert a run; returns its place (0 = best) if it made the list.
pub fn insert(list: &mut Vec<Entry>, e: Entry) -> Option<usize> {
    if e.score <= 0 {
        return None;
    }
    let pos = list.iter().position(|x| e.score > x.score).unwrap_or(list.len());
    if pos >= MAX_ENTRIES {
        return None;
    }
    list.insert(pos, e);
    list.truncate(MAX_ENTRIES);
    Some(pos)
}

/// Today's date as YYYY-MM-DD (UTC).
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranking_and_date() {
        let mut l = Vec::new();
        for s in [500, 100, 900] {
            insert(&mut l, Entry { score: s, level: 1, date: today(), place: String::new(), difficulty: 3, name: "A".into() });
        }
        assert_eq!(l.iter().map(|e| e.score).collect::<Vec<_>>(), vec![900, 500, 100]);
        assert_eq!(insert(&mut l, Entry { score: 950, level: 2, date: today(), place: String::new(), difficulty: 3, name: "B".into() }), Some(0));
        assert_eq!(today().len(), 10);
    }
}
