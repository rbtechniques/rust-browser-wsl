use std::path::PathBuf;

pub(crate) struct Download {
    pub(crate) id: u64,
    pub(crate) label: String,
    pub(crate) path: Option<PathBuf>,
    pub(crate) success: bool,
}

pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(crate) fn render_downloads(theme: &str, downloads: &[Download]) -> String {
    let rows: String = downloads
        .iter()
        .rev()
        .take(200)
        .map(|entry| {
            let status = if entry.success {
                "Completed"
            } else {
                "Did not complete"
            };
            let folder =
                if entry.success && entry.path.as_ref().and_then(|path| path.parent()).is_some() {
                    format!(
                        "<button type=\"button\" data-id=\"{}\">Show in folder</button>",
                        entry.id
                    )
                } else {
                    String::new()
                };
            format!(
                "<li><div><strong>{}</strong><span>{status}</span></div>{folder}</li>",
                escape(&entry.label)
            )
        })
        .collect();
    let content = if rows.is_empty() {
        "<p class=\"empty\">Downloads from this session will appear here.</p>".to_string()
    } else {
        format!("<ul>{rows}</ul>")
    };
    include_str!("downloads.html")
        .replace("{{theme}}", theme)
        .replace("{{content}}", &content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_escapes_names_and_only_offers_folders_for_completed_files() {
        let entries = vec![
            Download {
                id: 7,
                label: "<report & notes>.pdf".into(),
                path: Some(PathBuf::from("folder/report.pdf")),
                success: true,
            },
            Download {
                id: 8,
                label: "failed".into(),
                path: None,
                success: false,
            },
        ];
        let html = render_downloads("light", &entries);
        assert!(html.contains("&lt;report &amp; notes&gt;.pdf"));
        assert!(!html.contains("<report & notes>"));
        assert!(html.contains("data-id=\"7\""));
        assert!(!html.contains("data-id=\"8\""));
        assert!(html.contains("Did not complete"));
        assert!(html.contains("body class=\"light\""));
        assert!(render_downloads("", &[]).contains("Downloads from this session"));
    }
}
