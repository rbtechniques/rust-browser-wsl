use crate::{
    adblock,
    keyboard::{ShortcutKey, shortcut_key},
};
use std::{
    cell::Cell,
    io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};
use webview2_com::{
    AcceleratorKeyPressedEventHandler, AddScriptToExecuteOnDocumentCreatedCompletedHandler,
    ClearBrowsingDataCompletedHandler, DocumentTitleChangedEventHandler,
    FaviconChangedEventHandler, FocusChangedEventHandler, HistoryChangedEventHandler,
    IsDocumentPlayingAudioChangedEventHandler, IsMutedChangedEventHandler,
    Microsoft::Web::WebView2::Win32::*, NavigationStartingEventHandler,
    NewWindowRequestedEventHandler, SourceChangedEventHandler, WebResourceRequestedEventHandler,
    take_pwstr,
};
use windows::{
    Win32::{
        Foundation::{BOOL, GlobalFree, HANDLE, HGLOBAL, HWND},
        System::{
            Com::IStream,
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
            Ole::CF_UNICODETEXT,
            WinRT::EventRegistrationToken,
        },
        UI::Input::KeyboardAndMouse::{
            GetKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
        },
        UI::WindowsAndMessaging::{HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos},
    },
    core::{HSTRING, Interface, PWSTR, w},
};
use wry::{WebView, WebViewExtWindows};

pub fn core(view: &WebView) -> windows::core::Result<ICoreWebView2> {
    // Wry owns the WebView2 controller and calls this on its UI thread.
    unsafe { view.controller().CoreWebView2() }
}

pub fn copy_text(view: &WebView, text: &str) -> windows::core::Result<()> {
    struct Memory(HGLOBAL);
    impl Drop for Memory {
        fn drop(&mut self) {
            let _ = unsafe { GlobalFree(self.0) };
        }
    }
    struct Clipboard;
    impl Drop for Clipboard {
        fn drop(&mut self) {
            let _ = unsafe { CloseClipboard() };
        }
    }

    let text: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let memory = Memory(GlobalAlloc(
            GMEM_MOVEABLE,
            text.len() * std::mem::size_of::<u16>(),
        )?);
        let ptr = GlobalLock(memory.0).cast::<u16>();
        if ptr.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len());
        let _ = GlobalUnlock(memory.0);
        let mut hwnd = HWND::default();
        view.controller().ParentWindow(&mut hwnd)?;
        OpenClipboard(hwnd)?;
        let _clipboard = Clipboard;
        EmptyClipboard()?;
        SetClipboardData(u32::from(CF_UNICODETEXT.0), HANDLE(memory.0.0))?;
        // The clipboard owns the allocation after SetClipboardData succeeds.
        std::mem::forget(memory);
    }
    Ok(())
}

// WebView2 receives keyboard input before the host window does. Handle only
// explicit browser shortcuts, then dispatch work after the callback returns.
pub fn install_keyboard_shortcuts(
    view: &WebView,
    dispatch: impl Fn(ShortcutKey) + 'static,
) -> windows::core::Result<()> {
    let mut token = EventRegistrationToken::default();
    unsafe {
        view.controller().add_AcceleratorKeyPressed(
            &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                let mut key = 0;
                let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
                args.KeyEventKind(&mut kind)?;
                if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                    && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
                {
                    return Ok(());
                }
                args.VirtualKey(&mut key)?;
                args.PhysicalKeyStatus(&mut status)?;
                let down = |key: i32| GetKeyState(key) < 0;
                let command = shortcut_key(
                    key,
                    down(VK_CONTROL.0.into()),
                    down(VK_SHIFT.0.into()),
                    down(VK_MENU.0.into()),
                    down(VK_LWIN.0.into()) || down(VK_RWIN.0.into()),
                );
                if let Some(command) = command {
                    args.SetHandled(true)?;
                    if !status.WasKeyDown.as_bool()
                        || matches!(
                            command,
                            ShortcutKey::NextTab
                                | ShortcutKey::PreviousTab
                                | ShortcutKey::ZoomIn
                                | ShortcutKey::ZoomOut
                        )
                    {
                        dispatch(command);
                    }
                }
                Ok(())
            })),
            &mut token,
        )
    }
}

pub fn bring_to_front(view: &WebView) -> windows::core::Result<()> {
    let mut hwnd = HWND::default();
    unsafe {
        view.controller().ParentWindow(&mut hwnd)?;
        SetWindowPos(
            hwnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    }
}

pub fn on_focus(view: &WebView, callback: impl Fn() + 'static) -> windows::core::Result<()> {
    let mut token = EventRegistrationToken::default();
    unsafe {
        view.controller().add_GotFocus(
            &FocusChangedEventHandler::create(Box::new(move |_, _| {
                callback();
                Ok(())
            })),
            &mut token,
        )
    }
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

fn source_url(sender: Option<ICoreWebView2>) -> windows::core::Result<String> {
    let mut source = PWSTR::null();
    if let Some(sender) = sender {
        unsafe { sender.Source(&mut source)? };
    }
    Ok(take_pwstr(source))
}

pub fn install_source_changed(
    view: &WebView,
    changed: impl Fn() + 'static,
) -> windows::core::Result<()> {
    let mut token = EventRegistrationToken::default();
    unsafe {
        core(view)?.add_SourceChanged(
            &SourceChangedEventHandler::create(Box::new(move |_, _| {
                changed();
                Ok(())
            })),
            &mut token,
        )
    }
}

pub fn install_history_changed(
    view: &WebView,
    changed: impl Fn() + 'static,
) -> windows::core::Result<()> {
    let mut token = EventRegistrationToken::default();
    unsafe {
        core(view)?.add_HistoryChanged(
            &HistoryChangedEventHandler::create(Box::new(move |_, _| {
                changed();
                Ok(())
            })),
            &mut token,
        )
    }
}

pub fn navigation_state(view: &WebView) -> windows::core::Result<(bool, bool)> {
    let core = core(view)?;
    let mut back = BOOL::default();
    let mut forward = BOOL::default();
    unsafe {
        core.CanGoBack(&mut back)?;
        core.CanGoForward(&mut forward)?;
    }
    Ok((back.as_bool(), forward.as_bool()))
}

pub fn page_metadata(view: &WebView) -> (String, String) {
    let Ok(core) = core(view) else {
        return (String::new(), String::new());
    };
    let mut title = PWSTR::null();
    let mut icon = PWSTR::null();
    unsafe {
        let _ = core.DocumentTitle(&mut title);
        if let Ok(core15) = core.cast::<ICoreWebView2_15>() {
            let _ = core15.FaviconUri(&mut icon);
        }
    }
    (take_pwstr(title), take_pwstr(icon))
}

// WebView2 8 adds per-view audio controls; older runtimes keep browsing working.
pub fn audio_state(view: &WebView) -> Option<(bool, bool)> {
    let core = core(view).ok()?.cast::<ICoreWebView2_8>().ok()?;
    let mut muted = BOOL::default();
    let mut playing = BOOL::default();
    unsafe {
        core.IsMuted(&mut muted).ok()?;
        core.IsDocumentPlayingAudio(&mut playing).ok()?;
    }
    Some((muted.as_bool(), playing.as_bool()))
}

pub fn toggle_audio(view: &WebView) -> windows::core::Result<()> {
    let core = core(view)?.cast::<ICoreWebView2_8>()?;
    let mut muted = BOOL::default();
    unsafe {
        core.IsMuted(&mut muted)?;
        core.SetIsMuted(!muted.as_bool())
    }
}

pub fn install_audio_changed(
    view: &WebView,
    changed: impl Fn() + 'static,
) -> windows::core::Result<()> {
    let core = core(view)?;
    let Ok(core) = core.cast::<ICoreWebView2_8>() else {
        return Ok(());
    };
    let changed = Rc::new(changed);
    let muted_changed = changed.clone();
    let mut muted_token = EventRegistrationToken::default();
    let mut audio_token = EventRegistrationToken::default();
    unsafe {
        core.add_IsMutedChanged(
            &IsMutedChangedEventHandler::create(Box::new(move |_, _| {
                muted_changed();
                Ok(())
            })),
            &mut muted_token,
        )?;
        core.add_IsDocumentPlayingAudioChanged(
            &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |_, _| {
                changed();
                Ok(())
            })),
            &mut audio_token,
        )?;
    }
    Ok(())
}

pub fn install_metadata_changed(
    view: &WebView,
    changed: impl Fn() + 'static,
) -> windows::core::Result<()> {
    let core = core(view)?;
    let changed = Rc::new(changed);
    let title_changed = changed.clone();
    let mut token = EventRegistrationToken::default();
    unsafe {
        core.add_DocumentTitleChanged(
            &DocumentTitleChangedEventHandler::create(Box::new(move |_, _| {
                title_changed();
                Ok(())
            })),
            &mut token,
        )?;
        if let Ok(core15) = core.cast::<ICoreWebView2_15>() {
            let mut icon_token = EventRegistrationToken::default();
            core15.add_FaviconChanged(
                &FaviconChangedEventHandler::create(Box::new(move |_, _| {
                    changed();
                    Ok(())
                })),
                &mut icon_token,
            )?;
        }
    }
    Ok(())
}

pub fn install_navigation_blocker(
    view: &WebView,
    engine: Rc<adblock::Engine>,
    enabled: Rc<Cell<bool>>,
    open_tab: impl Fn(String) + 'static,
) -> windows::core::Result<()> {
    let core = core(view)?;
    let nav_engine = engine.clone();
    let nav_enabled = enabled.clone();
    let mut navigation_token = EventRegistrationToken::default();
    let mut popup_token = EventRegistrationToken::default();
    unsafe {
        core.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |sender, args| {
                let Some(args) = args else { return Ok(()) };
                if !nav_enabled.get() {
                    return Ok(());
                }
                let mut user = BOOL::default();
                let mut redirected = BOOL::default();
                args.IsUserInitiated(&mut user)?;
                args.IsRedirected(&mut redirected)?;
                if user.as_bool() && !redirected.as_bool() {
                    return Ok(());
                }
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                let uri = take_pwstr(uri);
                if adblock::should_block(&nav_engine, &uri, &source_url(sender)?, "document", "") {
                    args.SetCancel(true)?;
                }
                Ok(())
            })),
            &mut navigation_token,
        )?;

        // Bishnoi opens permitted popups as tabs instead of native windows.
        core.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |sender, args| {
                let Some(args) = args else { return Ok(()) };
                args.SetHandled(true)?;
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                let uri = take_pwstr(uri);
                if enabled.get() {
                    let mut user = BOOL::default();
                    args.IsUserInitiated(&mut user)?;
                    if !user.as_bool()
                        || adblock::should_block(
                            &engine,
                            &uri,
                            &source_url(sender)?,
                            "popup",
                            "GET",
                        )
                    {
                        return Ok(());
                    }
                }
                open_tab(uri);
                Ok(())
            })),
            &mut popup_token,
        )
    }
}

pub fn add_ad_blocker(view: &WebView) -> io::Result<String> {
    let core = core(view).map_err(io::Error::other)?;
    let id = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let result_id = id.clone();
    AddScriptToExecuteOnDocumentCreatedCompletedHandler::wait_for_async_operation(
        Box::new(move |handler| unsafe {
            core.AddScriptToExecuteOnDocumentCreated(
                &HSTRING::from(concat!(
                    include_str!("adblock.js"),
                    "\n;",
                    include_str!("youtube_adblock.js")
                )),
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
