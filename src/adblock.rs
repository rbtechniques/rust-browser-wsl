pub use adblock::Engine;
use adblock::{
    lists::{FilterSet, ParseOptions},
    request::Request,
};

pub fn engine() -> Engine {
    let mut filters = FilterSet::new(false);
    for list in [
        include_str!("../filters/easylist.txt"),
        include_str!("../filters/easyprivacy.txt"),
        include_str!("../filters/brave-specific.txt"),
        include_str!("../filters/brave-firstparty.txt"),
        include_str!("../filters/brave-unbreak.txt"),
    ] {
        filters.add_filter_list(list.to_owned(), ParseOptions::default());
    }
    Engine::new_with_filter_set(filters)
}

pub fn should_block(engine: &Engine, url: &str, source: &str, kind: &str, method: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https")
        || parsed.host_str() == Some("bishnoi.ui.invalid")
    {
        return false;
    }
    let source = match url::Url::parse(source) {
        Ok(url) if matches!(url.scheme(), "http" | "https") => source,
        _ => "",
    };
    Request::new(url, source, kind, method)
        .map(|request| engine.check_network_request(&request).should_block())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_rules_block_ads_trackers_and_first_party_ads() {
        let engine = engine();
        assert!(should_block(
            &engine,
            "https://ads.doubleclick.net/ad.js",
            "https://example.com/",
            "script",
            "GET"
        ));
        assert!(should_block(
            &engine,
            "https://www.google-analytics.com/analytics.js",
            "https://example.com/",
            "script",
            "GET"
        ));
        assert!(should_block(
            &engine,
            "https://example.com/aclib.js",
            "https://example.com/",
            "script",
            "GET"
        ));
        assert!(should_block(
            &engine,
            "https://example.com/zclkredirect?x=1",
            "https://site.example/",
            "document",
            ""
        ));
        assert!(should_block(
            &engine,
            "https://example.com/?x=1&popunder=yes",
            "https://site.example/",
            "popup",
            "GET"
        ));
        assert!(!should_block(
            &engine,
            "https://example.com/login",
            "https://site.example/",
            "document",
            ""
        ));
        assert!(!should_block(
            &engine,
            "https://example.com/app.js",
            "https://example.com/",
            "script",
            "GET"
        ));
        assert!(!should_block(
            &engine,
            "http://bishnoi.ui.invalid/settings",
            "",
            "document",
            "GET"
        ));
    }

    #[test]
    fn exceptions_and_resource_types_are_respected() {
        let engine = Engine::new_with_list_text(
            "||ads.example^$script\n@@||ads.example/allowed.js$script,domain=site.example"
                .to_owned(),
        );
        assert!(should_block(
            &engine,
            "https://ads.example/ad.js",
            "https://site.example/",
            "script",
            "GET"
        ));
        assert!(!should_block(
            &engine,
            "https://ads.example/allowed.js",
            "https://site.example/",
            "script",
            "GET"
        ));
        assert!(!should_block(
            &engine,
            "https://ads.example/ad.js",
            "https://site.example/",
            "image",
            "GET"
        ));
    }
}
