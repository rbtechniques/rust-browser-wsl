use std::{
    io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, ClearBrowsingDataCompletedHandler,
    Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2_13, ICoreWebView2Profile2},
};
use windows::core::{HSTRING, Interface};
use wry::{WebView, WebViewExtWindows};

pub fn core(view: &WebView) -> windows::core::Result<ICoreWebView2> {
    // Wry owns the WebView2 controller and calls this on its UI thread.
    unsafe { view.controller().CoreWebView2() }
}

pub fn show_download_folder(path: &Path) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::other("Download folder is unavailable"))?;
    let system = PathBuf::from(
        std::env::var_os("SystemRoot").ok_or_else(|| io::Error::other("SystemRoot is not set"))?,
    );
    Command::new(system.join("explorer.exe"))
        .arg(folder)
        .spawn()?;
    Ok(())
}

pub fn add_ad_blocker(view: &WebView) -> io::Result<String> {
    let core = core(view).map_err(io::Error::other)?;
    let id = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let result_id = id.clone();
    AddScriptToExecuteOnDocumentCreatedCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            core.AddScriptToExecuteOnDocumentCreated(
                &HSTRING::from(include_str!("adblock.js")),
                &handler,
            )
            .map_err(Into::into)
        }),
        Box::new(move |result, script_id| {
            result?;
            *result_id.borrow_mut() = script_id;
            Ok(())
        }),
    )
    .map_err(|err| io::Error::other(format!("Could not apply the ad blocker: {err:?}")))?;
    Ok(id.take())
}

pub fn remove_ad_blocker(view: &WebView, script_id: &str) -> windows::core::Result<()> {
    unsafe { core(view)?.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(script_id)) }
}

pub fn clear_data(
    view: &WebView,
    on_complete: impl FnOnce(bool) + 'static,
) -> windows::core::Result<()> {
    unsafe {
        core(view)?
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast::<ICoreWebView2Profile2>()?
            .ClearBrowsingDataAll(&ClearBrowsingDataCompletedHandler::create(Box::new(
                move |result| {
                    on_complete(result.is_ok());
                    Ok(())
                },
            )))
    }
}

// Windows requires a registered handler and the user's choice in Default apps.
pub fn open_default_apps() -> io::Result<()> {
    const HIDDEN: u32 = 0x0800_0000;
    const CAPABILITIES: &str = r"Software\Bishnoi\Capabilities";
    const PROG_ID: &str = "Bishnoi.Url";
    let system = PathBuf::from(
        std::env::var_os("SystemRoot").ok_or_else(|| io::Error::other("SystemRoot is not set"))?,
    );
    let executable = std::env::current_exe()?;
    let command = format!("\"{}\" \"%1\"", executable.display());
    for (key, name, value) in [
        (r"HKCU\Software\Classes\Bishnoi.Url", "", "Bishnoi URL"),
        (r"HKCU\Software\Classes\Bishnoi.Url", "URL Protocol", ""),
        (
            r"HKCU\Software\Classes\Bishnoi.Url\shell\open\command",
            "",
            command.as_str(),
        ),
        (
            r"HKCU\Software\Bishnoi\Capabilities",
            "ApplicationName",
            "Bishnoi",
        ),
        (
            r"HKCU\Software\Bishnoi\Capabilities",
            "ApplicationDescription",
            "Bishnoi web browser",
        ),
        (
            r"HKCU\Software\Bishnoi\Capabilities\URLAssociations",
            "http",
            PROG_ID,
        ),
        (
            r"HKCU\Software\Bishnoi\Capabilities\URLAssociations",
            "https",
            PROG_ID,
        ),
        // Publish the association only after all handler metadata has been written.
        (
            r"HKCU\Software\RegisteredApplications",
            "Bishnoi",
            CAPABILITIES,
        ),
    ] {
        let mut reg = Command::new(system.join("System32").join("reg.exe"));
        reg.creation_flags(HIDDEN).args(["add", key]);
        if name.is_empty() {
            reg.arg("/ve");
        } else {
            reg.args(["/v", name]);
        }
        let status = reg.args(["/t", "REG_SZ", "/d", value, "/f"]).status()?;
        if !status.success() {
            return Err(io::Error::other(format!(
                "Could not register Bishnoi ({status})"
            )));
        }
    }
    Command::new(system.join("explorer.exe"))
        .arg("ms-settings:defaultapps")
        .spawn()?;
    Ok(())
}
