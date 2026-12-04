//! Named input presets, stored as JSON in the app data folder.
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub name: String,
    pub mode: String,
    pub text: String,
    pub utm_zone: u32,
    pub de: f64,
    pub dn: f64,
    pub saved: String,
}

pub fn load(path: &Path) -> Result<Vec<Preset>> {
    match std::fs::read_to_string(path) {
        Ok(s) => Ok(serde_json::from_str(&s)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e.into()),
    }
}

fn store(path: &Path, list: &[Preset]) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(std::fs::write(path, serde_json::to_string_pretty(list)?)?)
}

/// Saves a preset; a name that already exists (case-insensitive) is replaced in place, a new one goes first.
pub fn save(path: &Path, p: Preset) -> Result<Vec<Preset>> {
    if p.name.trim().is_empty() {
        return Err(Error::input("preset needs a name"));
    }
    let mut list = load(path)?;
    match list.iter().position(|q| q.name.eq_ignore_ascii_case(&p.name)) {
        Some(i) => list[i] = p,
        None => list.insert(0, p),
    }
    store(path, &list)?;
    Ok(list)
}

pub fn delete(path: &Path, name: &str) -> Result<Vec<Preset>> {
    let mut list = load(path)?;
    list.retain(|q| q.name != name);
    store(path, &list)?;
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_replace_delete() {
        let path = std::env::temp_dir().join(format!("tlt-presets-{}.json", std::process::id()));
        let mk = |n: &str, t: &str| Preset {
            name: n.into(),
            mode: "wgs2utm".into(),
            text: t.into(),
            utm_zone: 51,
            de: 0.,
            dn: 0.,
            saved: String::new(),
        };
        save(&path, mk("Line A", "1")).unwrap();
        save(&path, mk("Line B", "2")).unwrap();
        let l = save(&path, mk("line a", "3")).unwrap();
        assert_eq!((l.len(), l[1].text.as_str()), (2, "3"));
        assert_eq!(delete(&path, "Line B").unwrap().len(), 1);
        std::fs::remove_file(path).ok();
    }
}
