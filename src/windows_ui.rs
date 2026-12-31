use crate::adblock;
use std::{
    cell::Cell,
    io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};
use webview2_com::{
    AddScriptToExecuteOnDocumentCreatedCompletedHandler, ClearBrowsingDataCompletedHandler,
    Microsoft::Web::WebView2::Win32::*, WebResourceRequestedEventHandler, take_pwstr,
};
use windows::{
    Win32::System::{Com::IStream, WinRT::EventRegistrationToken},
    core::{HSTRING, Interface, PWSTR, w},
};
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

// Register once per tab. The flag lets preference changes take effect without
// disturbing Wry's own WebResourceRequested handler for internal pages.
pub fn install_network_blocker(
    view: &WebView,
    engine: Rc<adblock::Engine>,
    enabled: bool,
) -> windows::core::Result<Rc<Cell<bool>>> {
    let core = core(view)?;
    let environment = unsafe { core.cast::<ICoreWebView2_2>()?.Environment()? };
    let flag = Rc::new(Cell::new(enabled));
    let active = flag.clone();
    unsafe {
        if let Ok(current) = core.cast::<ICoreWebView2_22>() {
            current.AddWebResourceRequestedFilterWithRequestSourceKinds(
                w!("*"),
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
            )?;
        } else {
            core.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
        }
        let mut token = EventRegistrationToken::default();
        core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
                if !active.get() {
                    return Ok(());
                }
                let (Some(sender), Some(args)) = (sender, args) else {
                    return Ok(());
                };
                let request = args.Request()?;
                let mut uri = PWSTR::null();
                request.Uri(&mut uri)?;
                let uri = take_pwstr(uri);
                let headers = request.Headers()?;
                let header = |name| {
                    let mut value = PWSTR::null();
                    if headers.GetHeader(name, &mut value).is_ok() {
                        take_pwstr(value)
                    } else {
                        String::new()
                    }
                };
                let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                args.ResourceContext(&mut context)?;
                let kind = match context {
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => {
                        // WebView2 uses DOCUMENT for both the top page and frames.
                        if header(w!("Sec-Fetch-Dest")) != "iframe" {
                            return Ok(());
                        }
                        "subdocument"
                    }
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH
                    | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xmlhttprequest",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_CSP_VIOLATION_REPORT => "csp_report",
                    _ => "other",
                };
                let mut source = header(w!("Referer"));
                if source.is_empty() {
                    let mut current = PWSTR::null();
                    if sender.Source(&mut current).is_ok() {
                        source = take_pwstr(current);
                    }
                }
                let mut method = PWSTR::null();
                request.Method(&mut method)?;
                let method = take_pwstr(method);
                if adblock::should_block(&engine, &uri, &source, kind, &method) {
                    let response = environment.CreateWebResourceResponse(
                        None::<&IStream>,
                        403,
                        w!("Blocked"),
                        w!("Cache-Control: no-store"),
                    )?;
                    args.SetResponse(&response)?;
                }
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(flag)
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
