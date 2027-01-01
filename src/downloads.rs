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
                        "<button type=\"button\" data-show-id=\"{}\">Show in folder</button>",
                        entry.id
                    )
                } else {
                    String::new()
                };
            format!(
                "<li data-download data-state=\"{}\"><div class=\"download-info\"><strong>{}</strong><span>{status}</span></div><div class=\"download-actions\">{folder}<button type=\"button\" data-remove-id=\"{}\" aria-label=\"Remove {} from list\">Remove</button></div></li>",
                if entry.success { "completed" } else { "incomplete" },
                escape(&entry.label), entry.id, escape(&entry.label)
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

pub(crate) fn remove_download(downloads: &mut Vec<Download>, id: u64) -> bool {
    if let Some(index) = downloads.iter().position(|entry| entry.id == id) {
        downloads.remove(index);
        true
    } else {
        false
    }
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
        assert!(html.contains("data-show-id=\"7\""));
        assert!(!html.contains("data-show-id=\"8\""));
        assert!(html.contains("data-remove-id=\"7\""));
        assert!(html.contains("data-remove-id=\"8\""));
        assert!(html.contains("data-state=\"incomplete\""));
        assert!(html.contains("Did not complete"));
        assert!(html.contains("body class=\"light\""));
        assert!(render_downloads("", &[]).contains("Downloads from this session"));
    }

    #[test]
    fn removes_only_the_requested_download_id() {
        let mut entries = vec![
            Download {
                id: 1,
                label: "same".into(),
                path: None,
                success: true,
            },
            Download {
                id: 2,
                label: "same".into(),
                path: None,
                success: false,
            },
        ];
        assert!(!remove_download(&mut entries, 9));
        assert!(remove_download(&mut entries, 1));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, 2);
        assert!(!remove_download(&mut entries, 1));
    }
}
