=======
# Bishnoi


Tiny Rust web browser. Fast? We try. Private? Tracker blocker helps.

## Needs

- Windows
- Rust toolchain
- WebView2 Runtime

## Run

```sh
cargo run
```

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:621a06d201a4005a2dd4e5b8299525923e61c2f63fe4498c3942730d26c40124 -->

## Use

- Enter an address or search from the new tab page or the sidebar menu.
- Use the sidebar to open, switch, and close tabs. Each tab keeps its own page and Back/Forward history. Press Delete on a focused tab to close it.
- Open the menu for Settings, History, Bookmarks, Downloads, and page commands.
- In Settings, choose a search engine, switch between the dashboard and the search-only new tab page, or change the theme for Bishnoi pages.
- Ad blocker changes apply when pages load. You can clear history, cookies, and cached data from Settings or the sidebar menu.
- To set Bishnoi as the default browser, keep the executable in a stable location, then use **Settings → Open Windows Settings** and select Bishnoi for HTTP and HTTPS.

## Build

```sh
cargo build --release
```

## Test

```sh
cargo test
```

## Notes

- History and bookmarks live in memory. Close app, gone.
- Downloads shows the results of downloads completed or interrupted in this session.
- Preferences and the browser profile are stored under `%LOCALAPPDATA%\Bishnoi`. The profile location changed from earlier versions, so you may need to sign back in to sites.


<!-- /coderabbit-ai-generated:v1 -->