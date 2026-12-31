#[cfg(any(windows, test))]
mod adblock;
#[cfg(windows)]
mod browser;
#[cfg(any(windows, test))]
mod downloads;
#[cfg(any(windows, test))]
mod model;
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
