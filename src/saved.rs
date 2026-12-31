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

    pub fn replace_shortcuts(
        &mut self,
        base: &[Shortcut],
        next: Vec<Shortcut>,
    ) -> Result<(), &'static str> {
        if base != self.shortcuts {
            return Err("Shortcuts changed elsewhere. Cancel and try again.");
        }
        if !valid_shortcuts(&next) {
            return Err("Enter a name and a valid HTTP or HTTPS address for each shortcut.");
        }
        self.shortcuts = next;
        Ok(())
    }

    pub fn add_page_shortcut(&mut self, title: &str, address: &str) -> Result<(), &'static str> {
        let url = web_url(address).ok_or("Open a web page to add a shortcut.")?;
        if address.len() > 2048 {
            return Err("This address is too long for a shortcut.");
        }
        if self
            .shortcuts
            .iter()
            .any(|item| web_url(&item.url).is_some_and(|existing| existing == url))
        {
            return Err("This page is already in your shortcuts.");
        }
        if self.shortcuts.len() >= 24 {
            return Err("You can add up to 24 shortcuts.");
        }
        let clean_title = title.split_whitespace().collect::<Vec<_>>().join(" ");
        let label = if clean_title.is_empty() {
            url.host_str().unwrap_or("Website")
        } else {
            &clean_title
        };
        let mut name = String::new();
        for c in label.chars() {
            if name.len() + c.len_utf8() > 100 {
                break;
            }
            name.push(c);
        }
        self.shortcuts.push(Shortcut {
            name,
            url: address.to_string(),
        });
        Ok(())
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
    fn replacing_shortcuts_rejects_stale_and_invalid_updates() {
        let mut saved = Saved::default();
        let original = saved.shortcuts.clone();
        let mut reordered = original.clone();
        reordered.swap(0, 1);
        saved
            .replace_shortcuts(&original, reordered.clone())
            .unwrap();
        assert!(saved.replace_shortcuts(&original, Vec::new()).is_err());
        let invalid = vec![Shortcut {
            name: "Invalid".into(),
            url: "javascript:alert(1)".into(),
        }];
        assert!(saved.replace_shortcuts(&reordered, invalid).is_err());
        assert_eq!(saved.shortcuts, reordered);
    }

    #[test]
    fn adding_pages_checks_urls_duplicates_and_limits() {
        let mut saved = Saved::default();
        assert!(
            saved
                .add_page_shortcut("Google", "https://google.com/")
                .is_err()
        );
        assert!(
            saved
                .add_page_shortcut("Internal", "http://bishnoi.ui.invalid/settings")
                .is_err()
        );
        saved
            .add_page_shortcut(&"🌿".repeat(50), "https://example.com/page")
            .unwrap();
        let item = saved.shortcuts.last().unwrap();
        assert_eq!(item.name.len(), 100);
        assert_eq!(item.url, "https://example.com/page");
        while saved.shortcuts.len() < 24 {
            saved.shortcuts.push(Shortcut {
                name: "Site".into(),
                url: "https://other.example/".into(),
            });
        }
        assert!(
            saved
                .add_page_shortcut("Full", "https://full.example/")
                .is_err()
        );
        assert_eq!(saved.shortcuts.len(), 24);
    }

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
