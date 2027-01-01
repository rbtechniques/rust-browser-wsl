use crate::downloads::escape;
use crate::model::web_url;

pub(crate) fn render_library(
    theme: &str,
    history: bool,
    entries: &[String],
    titles: &[String],
) -> String {
    let heading = if history { "History" } else { "Bookmarks" };
    let rows: String = entries.iter().enumerate().rev().take(200).map(|(index, url)| {
        let safe = escape(url);
        let title = if history { url.as_str() } else { titles.get(index).filter(|title| !title.trim().is_empty()).map(String::as_str).unwrap_or(url) };
        let safe_title = escape(title);
        let label = if web_url(url).is_some() {
            format!("<a href=\"{safe}\" data-open-index=\"{index}\" data-url=\"{safe}\">{safe_title}</a>")
        } else { safe_title.clone() };
        let address = if title != url { format!("<small>{safe}</small>") } else { String::new() };
        let rename = if history { String::new() } else { format!("<button type=\"button\" data-rename-index=\"{index}\" data-url=\"{safe}\" data-title=\"{safe_title}\" aria-label=\"Rename {safe_title}\">Rename</button>") };
        let open = if web_url(url).is_some() { format!("<button type=\"button\" data-open-index=\"{index}\" data-url=\"{safe}\" aria-label=\"Open {safe_title} in new tab\">New tab</button>") } else { String::new() };
        format!("<li data-entry><span>{label}{address}</span><div class=\"entry-actions\">{open}{rename}<button type=\"button\" data-index=\"{index}\" data-url=\"{safe}\" aria-label=\"Remove {safe_title}\">Remove</button></div></li>")
    }).collect();
    include_str!("library.html")
        .replace("{{theme}}", theme)
        .replace("{{heading}}", heading)
        .replace(
            "{{description}}",
            if history {
                "Entries from this session (up to 200 shown)"
            } else {
                "Saved bookmarks (up to 200 shown)"
            },
        )
        .replace("{{kind}}", if history { "history" } else { "bookmarks" })
        .replace("{{rows}}", &rows)
}

pub(crate) fn entry_can_open(entries: &[String], index: usize, expected: &str) -> bool {
    entries.get(index).is_some_and(|url| url == expected) && web_url(expected).is_some()
}

// The URL guards against an outdated page deleting a different entry after a list change.
pub(crate) fn remove_entry(entries: &mut Vec<String>, index: usize, expected: &str) -> bool {
    if entries.get(index).is_some_and(|entry| entry == expected) {
        entries.remove(index);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removal_checks_index_and_url_even_with_duplicates() {
        let mut entries = vec!["a".into(), "b".into(), "a".into()];
        assert!(!remove_entry(&mut entries, 1, "a"));
        assert!(remove_entry(&mut entries, 2, "a"));
        assert_eq!(entries, ["a", "b"]);
    }
    #[test]
    fn opening_checks_current_entry_and_web_address() {
        let entries = vec!["https://one.example/".into(), "file:///private".into()];
        assert!(entry_can_open(&entries, 0, "https://one.example/"));
        assert!(!entry_can_open(&entries, 1, "https://one.example/"));
        assert!(!entry_can_open(&entries, 1, "file:///private"));
        assert!(!entry_can_open(&entries, 2, "https://one.example/"));
        let html = render_library("", true, &["file:///private".into()], &[]);
        assert!(!html.contains("data-open-index="));
    }
    #[test]
    fn bookmarks_render_escaped_titles_and_addresses() {
        let html = render_library(
            "",
            false,
            &["https://example.com/?x=1&y=2".into()],
            &["A <script> & \"title\"".into()],
        );
        assert!(html.contains("A &lt;script&gt; &amp; &quot;title&quot;"));
        assert!(html.contains("https://example.com/?x=1&amp;y=2"));
        assert!(html.contains("data-rename-index=\"0\""));
        assert!(html.contains("data-open-index=\"0\""));
        assert!(!html.contains("<script> &"));
    }
    #[test]
    fn library_escapes_entries_and_keeps_original_indices() {
        let html = render_library(
            "light",
            true,
            &["https://example.com/?q=<x>&a=1".into()],
            &[],
        );
        assert!(html.contains("&lt;x&gt;&amp;a=1"));
        assert!(html.contains("data-index=\"0\""));
        assert!(!html.contains("<x>"));
    }
}
