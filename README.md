=======
# Bishnoi


Tiny Rust web browser. Fast? We try. Private? Tracker blocker helps.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:43635f4fb02a25eb9f52c4c19020cb53697f9c84886e148872a49e85ee30869b -->

## Desktop requirements

- Windows
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:72a20e5762bf2ae11ad9e003a2c7409171afe3d300bb21e56b0aa9811427d533 -->

- Rust toolchain and Windows SDK resource compiler (`rc.exe`) for MSVC, or MinGW `windres` for GNU builds

<!-- /coderabbit-ai-generated:v1 -->
- WebView2 Runtime

## Android

The Android app is a separate native WebView application for Android 8.0 (API 26) and later. With JDK 17 and Android SDK Platform 35 installed, build an installable debug APK with:

```sh
cd android
./gradlew :app:assembleDebug
```

The APK is at `android/app/build/outputs/apk/debug/app-debug.apk`. Debug builds use a development signing key and are intended for testing, not store release.

Android supports tabs, reopening and duplicating tabs, search, history, bookmarks, downloads, page sharing, find, zoom and clearing browsing data. History and bookmarks are kept only for the current session. The Windows ad blocker, extensions, and some desktop tab management features are not yet available on Android. Android uses its system WebView and download manager; keeping the system WebView updated is recommended.

<!-- /coderabbit-ai-generated:v1 -->

## Run

```sh
cargo run
```

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:621a06d201a4005a2dd4e5b8299525923e61c2f63fe4498c3942730d26c40124 -->

## Use

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:3fa9ea34902e6f2f12c89e6cb57393043cecb95a285b0c3f43d53edc7ec9606d -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c4a46c3002581391c2895f750af5b2b4f6a129e0643b0f873a91451da6a86447 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a4dcb6935c2fbeb20cb338698cdac3d5f44afd48cb19e67ca844b9c163466d5d -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:851b3f6bbf7b130102b4aaec21d78d556854cb6e49715071d4404d951c01610a -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:13d3f4c5c432fc51ba6b2ee7468e208f1fbcc1fd81a0e764046e3fda82f1db71 -->

- Use Back, Forward, Reload, and Home beside the address bar. Back and Forward are available when the current tab has a page in that direction. Press Alt+Home to open the new tab page. Enter an address or search from the toolbar, new tab page, or toolbar menu. Use the copy button to copy the loaded web page’s address, or the star to save or remove it from bookmarks; a filled star shows that the page is saved.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:05f3cc85d0ddb61e487f5246f0ab4c6b823d8215ecdfdab39cfce30330f2df8f -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:da30771fb3bf627b0eb3d75c30d620e5fa23ed24f28839864a9461353a5bef6e -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5ce2a5bce35f6a04aab4070fe4c0e5622ccbf60137a053dc92a765074f335158 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:084c8fdc9a5e1e8dec214ff88ace67384cd3100228a314c61e290bad8817427f -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:94099c979f3673733e083f9cba3c132617577765c4c6e98c9b4d48c2ddfe94f7 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:071419343c10f1e5f4e0d39693b0169e2b4ff55f58115f433671f5d800fcf97b -->

- Use the sidebar to open, switch, and close tabs. Pin the current tab from the menu to keep it at the top; unpin it from the same control. Drag tabs or use Alt+Shift+Up/Down to reorder within the pinned or unpinned group. Pinned tabs can still be closed normally. Tabs that play audio show an indicator; click it or press M on a focused tab to mute or unmute it. The menu also controls the active tab’s audio. Mute lasts until the tab is closed and requires a compatible WebView2 runtime. Press Ctrl+Shift+A or choose Search tabs in the menu to find open tabs by title or address; press Enter for the first match or use the arrow keys to browse results. Each tab keeps its own page and Back/Forward history. Press Delete on a focused tab to close it.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:44ce74095ada00389ec1fa536bf0f1bef375ff95d4efd6faba2fdc7f250d0fa3 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:f76e484e833f907c3806e13c2fbac703290b1a0f18fc8e542bb4a1b06302f2c6 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:32d04c79b721b87e1ec9311394479a0c17c0f12dfbe3ff1446e207a746223aa2 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:2fa84171b06825a52a6ae092d79f6f3e96f3739530f63328b92741038df31aac -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:4f0102b5209adf4a894f9af369d9ca3872ce5e5e7a8f0396f9bfbee41b7dd4c5 -->

- Open the menu for Settings, History, Bookmarks, Downloads, page commands, and a list of keyboard shortcuts. Use Ctrl+L for the address bar, Ctrl+T/W to open/close a tab, Ctrl+Shift+T to reopen a tab, Ctrl+Tab or Ctrl+Shift+Tab to switch tabs, Ctrl+F to find, and Ctrl+R or F5 to reload. Ctrl+D bookmarks, Ctrl+H opens history, Ctrl+J opens downloads, and Alt+Left/Right navigates back/forward. Ctrl+1–8 selects a tab by its current position (including pinned tabs), Ctrl+9 selects the last tab, and Ctrl+Page Up/Down switches to the previous/next tab. Use Ctrl++ or Ctrl+- to change the current tab’s zoom and Ctrl+0 to reset it; the numeric keypad also works. Find searches while you type and shows the match count; use Enter or Shift+Enter to move between matches. It searches visible text in the current document, so text split across elements or in frames may not match.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:979a9b01724879039e41cb492309a2229830ad1eeeb12b245d5b25dcd785d9ef -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:d65950dd2a1ed89264072bde5aeb96ab54023bc8f7b947aba61e4874c2405b21 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5f7eccbf44827a5a703d99007e5ca9330b470c3f53222c4e948b2bc7bea6d74b -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:bef72ecd5235a60bdb5fc4c12ea346ec4e28ff5322ce352e09a3f9817efdcfc2 -->

- Use **Recently closed** in the menu to choose from up to 20 tabs closed in this session, or use Ctrl+Shift+T to reopen the latest. Clear the recently closed list from the same menu. Reopening restores the address, profile, and pinned state, not the tab's navigation history. **Close duplicate tabs** closes extra tabs with the exact same web address in the same profile, keeping the active tab and all pinned tabs. Unsaved page changes can be lost. The menu also switches tabs, closes other tabs or tabs below the current tab, and changes zoom. Use **Save open tabs** to keep up to 50 tab addresses, profiles, and pinned states on this device, **Open saved tabs** to add them to the current window, and **Remove saved tabs** to delete the saved set. Saved tabs are not removed by clearing browsing data; form data and navigation history are not restored.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:f4f0a293d08a90e8d14139af909ad7c605199de6071ec5bbf1d41b384e08fe6d -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:a938ce603a376a64ad8cd2151258ae9350bdd46ab5e0c4a1098cdad9bbff6353 -->

- Search displayed history by address and bookmarks by name or address. Use **New tab** on an entry to open it in a new tab; Ctrl-click or middle-click a link to open it in the background. Rename or remove bookmarks, remove history entries, or clear session history without clearing cookies. Each list shows its 200 most recent entries.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:66963f17248f88bb8d0eb4ed0970406fd17514486ff47ebe31c33b0d29693471 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:9cfc18169a0f83c794221301877370284e08e8362d06f0e1e57727a6ead51327 -->

- In Settings, choose a search engine or switch between the dashboard and the search-only new tab page. Bishnoi pages use a black glass theme.

<!-- /coderabbit-ai-generated:v1 -->
- In Settings, install unpacked extensions from a local folder and open YouTube with extensions. These tabs use a separate profile and sign-in. WebView2 does not support store installation or extension toolbar popups; leave the unpacked folder in place after installation.

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:5a07a64dde136c413bdf48deef2562dc2ee5d4120b5b73b8153f43a86eb8eb28 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:04285b6a8a49868c472c4d94080afbc97784ef6da9ea96b885f2622f2f1f3c7f -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:284250af653f64937c93ddef4c939e827c812506726a30e4fd115dbc06ef3f27 -->

- The ad blocker uses Brave's adblock-rust engine with bundled EasyList, EasyPrivacy, Brave first-party, Brave-specific, and Brave unbreak filters. Strict rules can break sites; turn the blocker off in Settings if needed. Network and navigation changes apply immediately. YouTube player filtering and cosmetic hiding apply on the next page load. You can clear history, cookies, and cached data from Settings or the toolbar menu.

<!-- /coderabbit-ai-generated:v1 -->
- Filter lists are snapshots bundled with the application and need updating with new releases. EasyList and EasyPrivacy are by the EasyList authors (https://easylist.to/) and licensed under CC BY-SA 3.0 or later; Brave lists are MPL 2.0. License texts and source versions are in `filters/`.
- WebView2 does not expose all the context and integrations used by Brave Shields. Bishnoi filters ad fields from YouTube player data and uses the bundled rules to block known advertising redirects. Strict mode also blocks popups without a user gesture. Filter-list scriptlets, cosmetic rules, and replacement resources are not implemented. On older WebView2 runtimes, request interception has more limited frame and worker coverage.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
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

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:f30628cda9cc78c3d8ef43f1c1279bf26f5bb7f596202dd8005eea6b14683b49 -->

- History lives in memory and is cleared when the app closes. Bookmarks and new-tab shortcuts are saved under `%LOCALAPPDATA%\Bishnoi` and persist across sessions.
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:c2ab90101dee9f349c9084a0a69006df276ab24cfa570a813579b147f3a24901 -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:38bbc70c4a328743a956a0292ddb4a165a3e5967dbc0b90e647cd5d56179564f -->

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:1f81804b7e95a792419f45136cc177105904865d88280dd0f3996a5567d53b3d -->

- On the new tab page, use Add shortcut or the edit button on a shortcut to add, change, reorder, or remove destinations. Page dots show additional shortcuts. Shortcut icons are requested anonymously from each site’s origin, with a fallback when unavailable. Use **Add page to shortcuts** in the toolbar menu to save the current web page. The menu groups browser commands.

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->

<!-- /coderabbit-ai-generated:v1 -->
<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:065f6ebc0191696a52f6414008c1234a77e6d68085f45794d97e1e8e41a65844 -->

- Downloads shows completed and interrupted downloads from this session. Search by filename, filter by status, or remove entries from the list. Removing or clearing entries does not delete downloaded files.

<!-- /coderabbit-ai-generated:v1 -->
- Preferences and the browser profile are stored under `%LOCALAPPDATA%\Bishnoi`. The profile location changed from earlier versions, so you may need to sign back in to sites.


<!-- /coderabbit-ai-generated:v1 -->