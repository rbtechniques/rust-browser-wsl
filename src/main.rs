#[cfg(any(windows, test))]
mod adblock;
#[cfg(windows)]
mod browser;
#[cfg(any(windows, test))]
mod closed_tabs;
#[cfg(any(windows, test))]
mod downloads;
#[cfg(windows)]
mod extensions;
#[cfg(any(windows, test))]
mod keyboard;
#[cfg(any(windows, test))]
mod layout;
#[cfg(any(windows, test))]
mod library;
#[cfg(any(windows, test))]
mod model;
#[cfg(any(windows, test))]
mod saved;
#[cfg(any(windows, test))]
mod session;
#[cfg(any(windows, test))]
mod tab_order;
#[cfg(windows)]
mod windows_ui;

#[cfg(windows)]
fn main() {
    browser::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Bishnoi requires Windows and the WebView2 Runtime.");
}
