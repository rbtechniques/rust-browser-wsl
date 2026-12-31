use crate::model::web_url;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shortcut {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub bookmarks: Vec<String>,
    pub shortcuts: Vec<Shortcut>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            bookmarks: Vec::new(),
            shortcuts: [
                ("YouTube", "https://www.youtube.com"),
                ("GitHub", "https://github.com"),
                ("Google", "https://google.com"),
                ("Settings", "bishnoi://settings"),
            ]
            .into_iter()
            .map(|(name, url)| Shortcut {
                name: name.into(),
                url: url.into(),
            })
            .collect(),
        }
    }
}

impl Saved {
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        if let Err(e) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(tmp);
            return Err(e);
        }
        Ok(())
    }
}

pub fn valid_shortcuts(shortcuts: &[Shortcut]) -> bool {
    shortcuts.len() <= 24
        && shortcuts.iter().all(|item| {
            !item.name.trim().is_empty()
                && item.name.len() <= 100
                && item.url.len() <= 2048
                && (item.url == "bishnoi://settings" || web_url(&item.url).is_some())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_destinations_and_round_trips_data() {
        let mut saved = Saved::default();
        assert!(valid_shortcuts(&saved.shortcuts));
        saved.bookmarks.push("https://example.com/".into());
        let path =
            std::env::temp_dir().join(format!("bishnoi-saved-test-{}.json", std::process::id()));
        saved.save(&path).unwrap();
        let loaded = Saved::load(&path).unwrap();
        assert_eq!(loaded.bookmarks, saved.bookmarks);
        assert_eq!(loaded.shortcuts, saved.shortcuts);
        fs::remove_file(path).unwrap();
        saved.shortcuts[0].url = "javascript:alert(1)".into();
        assert!(!valid_shortcuts(&saved.shortcuts));
    }
}
