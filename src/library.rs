use crate::downloads::escape;
use crate::model::web_url;

pub(crate) fn render_library(theme: &str, history: bool, entries: &[String]) -> String {
    let heading = if history { "History" } else { "Bookmarks" };
    let rows: String = entries.iter().enumerate().rev().take(200).map(|(index, url)| {
        let safe = escape(url);
        let label = if web_url(url).is_some() {
            format!("<a href=\"{safe}\">{safe}</a>")
        } else { safe.clone() };
        format!("<li data-entry><span>{label}</span><button type=\"button\" data-index=\"{index}\" data-url=\"{safe}\" aria-label=\"Remove {safe}\">Remove</button></li>")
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
    fn library_escapes_entries_and_keeps_original_indices() {
        let html = render_library("light", true, &["https://example.com/?q=<x>&a=1".into()]);
        assert!(html.contains("&lt;x&gt;&amp;a=1"));
        assert!(html.contains("data-index=\"0\""));
        assert!(!html.contains("<x>"));
    }
}
