#[derive(Clone, Debug)]
pub struct ClosedTab {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub extension_mode: bool,
    pub pinned: bool,
}

#[derive(Default)]
pub struct ClosedTabs(Vec<ClosedTab>);

impl ClosedTabs {
    pub fn record(&mut self, tab: ClosedTab) {
        self.0.push(tab);
        if self.0.len() > 20 {
            self.0.remove(0);
        }
    }

    pub fn latest(&self) -> Option<&ClosedTab> {
        self.0.last()
    }

    pub fn get(&self, id: u64) -> Option<&ClosedTab> {
        self.0.iter().find(|tab| tab.id == id)
    }

    pub fn remove(&mut self, id: u64) {
        self.0.retain(|tab| tab.id != id);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn newest_first(&self) -> impl Iterator<Item = &ClosedTab> {
        self.0.iter().rev()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_entries_and_removes_only_the_selected_identity() {
        let mut tabs = ClosedTabs::default();
        for id in 0..22 {
            tabs.record(ClosedTab {
                id,
                url: "https://example.com/".into(),
                title: "Example".into(),
                extension_mode: id == 5,
                pinned: id == 5,
            });
        }
        assert_eq!(tabs.newest_first().count(), 20);
        assert!(tabs.get(1).is_none());
        assert_eq!(tabs.latest().unwrap().id, 21);
        assert!(tabs.get(5).unwrap().pinned && tabs.get(5).unwrap().extension_mode);
        assert_eq!(tabs.get(5).unwrap().url, "https://example.com/");
        assert_eq!(tabs.get(5).unwrap().title, "Example");
        tabs.remove(5);
        assert!(tabs.get(5).is_none());
        assert!(tabs.get(6).is_some());
        assert_eq!(tabs.latest().unwrap().id, 21);
        tabs.clear();
        assert!(tabs.latest().is_none());
    }
}
