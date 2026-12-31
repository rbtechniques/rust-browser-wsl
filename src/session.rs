use crate::model::{Page, extension_browsing_url_allowed, web_url};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

pub const MAX_SAVED_TABS: usize = 50;
const MAX_ADDRESS_LENGTH: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTab {
    pub address: String,
    pub extension_mode: bool,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedSession {
    pub tabs: Vec<SessionTab>,
    pub active: usize,
}

impl SavedSession {
    pub fn capture(tabs: &[(String, bool, bool)], active: usize) -> Result<Self, &'static str> {
        if tabs.is_empty() || tabs.len() > MAX_SAVED_TABS || active >= tabs.len() {
            return Err("Save between 1 and 50 open tabs.");
        }
        let mut saved = Vec::with_capacity(tabs.len());
        let mut saw_unpinned = false;
        for (url, extension_mode, pinned) in tabs {
            if *pinned && saw_unpinned {
                return Err("Pinned tabs must appear first.");
            }
            saw_unpinned |= !*pinned;
            let address = if let Some(page) = Page::from_url(url) {
                if *extension_mode {
                    return Err("An extension tab cannot save an internal page.");
                }
                format!("bishnoi://{}", page.name())
            } else {
                url.clone()
            };
            let item = SessionTab {
                address,
                extension_mode: *extension_mode,
                pinned: *pinned,
            };
            item.resolved()
                .ok_or("A tab cannot be saved. Wait for pages to load and try again.")?;
            saved.push(item);
        }
        Ok(Self {
            tabs: saved,
            active,
        })
    }

    pub fn resolved(&self) -> Result<Vec<(String, bool, bool)>, &'static str> {
        if self.tabs.is_empty()
            || self.tabs.len() > MAX_SAVED_TABS
            || self.active >= self.tabs.len()
        {
            return Err("Saved tabs are invalid.");
        }
        let mut saw_unpinned = false;
        for tab in &self.tabs {
            if tab.pinned && saw_unpinned {
                return Err("Saved pinned tabs are out of order.");
            }
            saw_unpinned |= !tab.pinned;
        }
        self.tabs
            .iter()
            .map(|tab| {
                tab.resolved()
                    .map(|url| (url, tab.extension_mode, tab.pinned))
                    .ok_or("Saved tabs contain an unsupported address.")
            })
            .collect()
    }

    pub fn load(path: &Path) -> io::Result<Option<Self>> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map(Some)
                .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err)),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let bytes = serde_json::to_vec_pretty(self)?;
        if let Err(err) = fs::write(&tmp, bytes) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        if let Err(err) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(tmp);
            return Err(err);
        }
        Ok(())
    }
}

impl SessionTab {
    fn resolved(&self) -> Option<String> {
        if self.address.len() > MAX_ADDRESS_LENGTH {
            return None;
        }
        if let Some(name) = self.address.strip_prefix("bishnoi://") {
            return (!self.extension_mode)
                .then(|| Page::named(name).map(Page::url))
                .flatten();
        }
        if self.address == "about:blank" {
            return Some(self.address.clone());
        }
        if web_url(&self.address).is_some()
            && (!self.extension_mode || extension_browsing_url_allowed(&self.address))
        {
            return Some(self.address.clone());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saves_order_active_tab_and_profile_and_round_trips() {
        let input = vec![
            (Page::Home.url(), false, true),
            ("https://example.org/path?q=1".into(), true, false),
            ("about:blank".into(), false, false),
        ];
        let saved = SavedSession::capture(&input, 1).unwrap();
        assert_eq!(saved.tabs[0].address, "bishnoi://new-tab");
        assert_eq!(saved.resolved().unwrap(), input);
        let path =
            std::env::temp_dir().join(format!("bishnoi-session-test-{}.json", std::process::id()));
        saved.save(&path).unwrap();
        assert_eq!(SavedSession::load(&path).unwrap(), Some(saved));
        fs::remove_file(&path).unwrap();
        assert_eq!(SavedSession::load(&path).unwrap(), None);
    }

    #[test]
    fn old_saved_tabs_default_to_unpinned_and_unordered_pins_are_rejected() {
        let legacy: SavedSession = serde_json::from_str(
            r#"{"tabs":[{"address":"https://example.org/","extension_mode":false}],"active":0}"#,
        )
        .unwrap();
        assert_eq!(
            legacy.resolved().unwrap(),
            [("https://example.org/".into(), false, false)]
        );
        let tabs = [
            ("https://one.example/".into(), false, false),
            ("https://two.example/".into(), false, true),
        ];
        assert!(SavedSession::capture(&tabs, 0).is_err());
        let corrupted = SavedSession {
            tabs: vec![
                SessionTab {
                    address: tabs[0].0.clone(),
                    extension_mode: false,
                    pinned: false,
                },
                SessionTab {
                    address: tabs[1].0.clone(),
                    extension_mode: false,
                    pinned: true,
                },
            ],
            active: 0,
        };
        assert!(corrupted.resolved().is_err());
    }

    #[test]
    fn rejects_invalid_or_unsafe_session_data() {
        for address in [
            "file:///secret",
            "http://bishnoi.ui.invalid/menu",
            "bishnoi://unknown",
            "javascript:alert(1)",
        ] {
            assert!(
                SavedSession {
                    tabs: vec![SessionTab {
                        address: address.into(),
                        extension_mode: false,
                        pinned: false
                    }],
                    active: 0
                }
                .resolved()
                .is_err()
            );
        }
        assert!(
            SavedSession {
                tabs: vec![SessionTab {
                    address: "bishnoi://settings".into(),
                    extension_mode: true,
                    pinned: false
                }],
                active: 0
            }
            .resolved()
            .is_err()
        );
        assert!(SavedSession::capture(&[], 0).is_err());
        assert!(
            SavedSession::capture(
                &vec![("https://example.org/".into(), false, false); MAX_SAVED_TABS + 1],
                0
            )
            .is_err()
        );
        assert!(
            SavedSession::capture(&[("https://example.org/".into(), false, false)], 1).is_err()
        );
        assert!(SavedSession::capture(&[(String::new(), false, false)], 0).is_err());
    }
}
