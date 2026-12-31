<<<<<<< HEAD
﻿# Bishnoi
=======
# Bishnoi
>>>>>>> 47bfdadc70fd87dbc892720b87712d6978bad6ff

Tiny Rust web browser. Fast? We try. Private? Tracker blocker helps.

## Needs

- Windows
- Rust toolchain
- WebView2 Runtime

## Run

```sh
cargo run
```

## Use

- Type web address. Browser go there.
- Type words. Google search them.
- Use toolbar for back, forward, reload, home, settings, history, bookmarks, and more.
- Tracker blocker blocks common ad hosts and hides common ad elements.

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
- Downloads page is empty placeholder. Downloads not built yet.
- Settings page shows current choices. Settings not editable yet.
