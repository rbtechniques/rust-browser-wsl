use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

// The extension profile has no internal protocol handler or privileged IPC.
pub fn extension_browsing_url_allowed(input: &str) -> bool {
    input == "about:blank"
        || web_url(input).is_some_and(|url| url.host_str() != Some(INTERNAL_HOST))
}

const INTERNAL_HOST: &str = "bishnoi.ui.invalid";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Settings,
    History,
    Bookmarks,
    Downloads,
}

impl Page {
    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "new-tab",
            Self::Settings => "settings",
            Self::History => "history",
            Self::Bookmarks => "bookmarks",
            Self::Downloads => "downloads",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        [
            Self::Home,
            Self::Settings,
            Self::History,
            Self::Bookmarks,
            Self::Downloads,
        ]
        .into_iter()
        .find(|page| page.name() == name)
    }

    pub fn url(self) -> String {
        format!("http://{INTERNAL_HOST}/{}", self.name())
    }

    // Wry maps the internal protocol to an HTTP origin for WebView2. The
    // request callback receives the original scheme; the IPC source sees HTTP.
    pub fn from_protocol_uri(uri: &str) -> Option<Self> {
        Self::named(uri.strip_prefix("bishnoi://ui.invalid/")?)
    }

    pub fn from_url(url: &str) -> Option<Self> {
        let name = url.strip_prefix("http://bishnoi.ui.invalid/")?;
        Self::named(name)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Search {
    #[default]
    Google,
    Bing,
    DuckDuckGo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub search: Search,
    pub start_page: bool,
    pub ad_blocker: bool,
    pub dark_mode: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            search: Search::Google,
            start_page: true,
            ad_blocker: true,
            dark_mode: true,
        }
    }
}

impl Preferences {
    pub fn update(&mut self, key: &str, value: &Value) -> Option<()> {
        match key {
            "search" => self.search = serde_json::from_value(value.clone()).ok()?,
            "start_page" => self.start_page = value.as_bool()?,
            "ad_blocker" => self.ad_blocker = value.as_bool()?,
            "dark_mode" => self.dark_mode = value.as_bool()?,
            _ => return None,
        }
        Some(())
    }

    pub fn resolve(&self, input: &str) -> Option<String> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }
        if let Some(name) = input.strip_prefix("bishnoi://") {
            return Page::named(name).map(Page::url);
        }
        if input.contains("://") && !input.chars().any(char::is_whitespace) {
            return web_url(input).map(String::from);
        }
        let host_port = input.split(['/', '?', '#']).next().unwrap_or_default();
        let host = host_port.split(':').next().unwrap_or_default();
        if !input.chars().any(char::is_whitespace)
            && (host.contains('.')
                || host.eq_ignore_ascii_case("localhost")
                || host_port.starts_with('['))
            && let Some(url) = web_url(&format!("https://{input}"))
        {
            return Some(url.into());
        }
        let base = match self.search {
            Search::Google => "https://www.google.com/search",
            Search::Bing => "https://www.bing.com/search",
            Search::DuckDuckGo => "https://duckduckgo.com/",
        };
        let mut url = Url::parse(base).unwrap();
        url.query_pairs_mut().append_pair("q", input);
        Some(url.into())
    }
}

// Only these actions are accepted from the toolbar's privileged IPC bridge.
pub fn toolbar_action_allowed(action: &str) -> bool {
    matches!(
        action,
        "navigate"
            | "request-tabs"
            | "home"
            | "back"
            | "forward"
            | "reload"
            | "set-menu"
            | "toggle-bookmark"
            | "copy-page-address"
    )
}

pub fn web_url(input: &str) -> Option<Url> {
    let url = Url::parse(input).ok()?;
    let host = url.host_str()?;
    (matches!(url.scheme(), "http" | "https") && host != INTERNAL_HOST).then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn toolbar_actions_are_limited_to_navigation() {
        for action in [
            "navigate",
            "request-tabs",
            "home",
            "back",
            "forward",
            "reload",
            "set-menu",
            "toggle-bookmark",
            "copy-page-address",
        ] {
            assert!(toolbar_action_allowed(action));
        }
        for action in ["clear", "move-tab", "bookmark", "set-preference", ""] {
            assert!(!toolbar_action_allowed(action));
        }
    }

    #[test]
    fn extension_profile_only_loads_external_web_pages() {
        assert!(extension_browsing_url_allowed(
            "https://www.youtube.com/watch?v=example"
        ));
        assert!(extension_browsing_url_allowed("about:blank"));
        assert!(!extension_browsing_url_allowed(
            "http://bishnoi.ui.invalid/settings"
        ));
        assert!(!extension_browsing_url_allowed(
            "http://BISHNOI.UI.INVALID/anything"
        ));
        assert!(!extension_browsing_url_allowed(
            "bishnoi://ui.invalid/settings"
        ));
        assert!(!extension_browsing_url_allowed("file:///C:/secret.txt"));
    }

    #[test]
    fn search_preserves_the_whole_query_on_every_provider() {
        let mut prefs = Preferences::default();
        for (option, host) in [
            ("google", "www.google.com"),
            ("bing", "www.bing.com"),
            ("duckduckgo", "duckduckgo.com"),
        ] {
            prefs.update("search", &json!(option)).unwrap();
            let url = Url::parse(&prefs.resolve("  café & C++ #? /  ").unwrap()).unwrap();
            assert_eq!(url.host_str(), Some(host));
            assert_eq!(
                url.query_pairs().collect::<Vec<_>>(),
                vec![("q".into(), "café & C++ #? /".into())]
            );
        }
    }

    #[test]
    fn addresses_and_internal_routes_are_distinct_from_searches() {
        let prefs = Preferences::default();
        assert_eq!(
            prefs.resolve("example.com/path").as_deref(),
            Some("https://example.com/path")
        );
        assert_eq!(
            prefs.resolve("localhost:8080").as_deref(),
            Some("https://localhost:8080/")
        );
        assert_eq!(
            prefs.resolve("bishnoi://settings"),
            Some(Page::Settings.url())
        );
        assert_eq!(prefs.resolve("bishnoi://unknown"), None);
        assert_eq!(prefs.resolve("file:///tmp/example"), None);
        assert_eq!(
            Page::from_url("http://bishnoi.ui.invalid.example/settings"),
            None
        );
        assert_eq!(Page::from_url(&Page::Settings.url()), Some(Page::Settings));
        assert_eq!(
            Page::from_protocol_uri("bishnoi://ui.invalid/settings"),
            Some(Page::Settings)
        );
        assert_eq!(
            Page::from_protocol_uri("bishnoi://ui.invalid/sidebar"),
            None
        );
        assert!(web_url("http://bishnoi.ui.invalid/sidebar").is_none());
        assert!(Page::from_url("http://bishnoi.ui.invalid/menu").is_none());
        assert!(!extension_browsing_url_allowed(
            "http://bishnoi.ui.invalid/menu"
        ));
    }

    #[test]
    fn preferences_keep_defaults_and_reject_invalid_values() {
        let mut prefs: Preferences = serde_json::from_str(r#"{"dark_mode":false}"#).unwrap();
        assert!(!prefs.dark_mode);
        assert!(prefs.ad_blocker && prefs.start_page);
        assert!(prefs.update("ad_blocker", &json!("false")).is_none());
        assert!(prefs.ad_blocker);
        assert!(prefs.update("start_page", &json!(false)).is_some());
        assert_eq!(
            serde_json::from_str::<Preferences>(&serde_json::to_string(&prefs).unwrap()).unwrap(),
            prefs
        );
    }
}
