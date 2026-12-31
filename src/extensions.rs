use serde::Serialize;
use webview2_com::{
    BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
    Microsoft::Web::WebView2::Win32::*, ProfileAddBrowserExtensionCompletedHandler,
    ProfileGetBrowserExtensionsCompletedHandler, take_pwstr,
};
use windows::{
    Win32::Foundation::BOOL,
    core::{HSTRING, Interface, PWSTR},
};
use wry::WebView;

#[derive(Serialize)]
pub struct Extension {
    id: String,
    name: String,
    enabled: bool,
}

fn profile(view: &WebView) -> windows::core::Result<ICoreWebView2Profile7> {
    unsafe {
        crate::windows_ui::core(view)?
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast()
    }
}

unsafe fn details(item: &ICoreWebView2BrowserExtension) -> windows::core::Result<Extension> {
    let mut id = PWSTR::null();
    let mut name = PWSTR::null();
    let mut enabled = BOOL::default();
    unsafe {
        item.Id(&mut id)?;
        let id = take_pwstr(id);
        item.Name(&mut name)?;
        let name = take_pwstr(name);
        item.IsEnabled(&mut enabled)?;
        Ok(Extension {
            id,
            name,
            enabled: enabled.as_bool(),
        })
    }
}

pub fn list(
    view: &WebView,
    done: impl FnOnce(Result<Vec<Extension>, String>) + 'static,
) -> windows::core::Result<()> {
    unsafe {
        profile(view)?.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(
            Box::new(move |result, list| {
                let output = (|| {
                    result.map_err(|e| e.to_string())?;
                    let list = list.ok_or("Extension list unavailable")?;
                    let mut count = 0;
                    list.Count(&mut count).map_err(|e| e.to_string())?;
                    (0..count)
                        .map(|i| {
                            let item = list.GetValueAtIndex(i).map_err(|e| e.to_string())?;
                            details(&item).map_err(|e| e.to_string())
                        })
                        .collect()
                })();
                done(output);
                Ok(())
            }),
        ))
    }
}

pub fn add(
    view: &WebView,
    path: &str,
    done: impl FnOnce(Result<(), String>) + 'static,
) -> windows::core::Result<()> {
    unsafe {
        profile(view)?.AddBrowserExtension(
            &HSTRING::from(path),
            &ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |result, _| {
                done(result.map_err(|e| e.to_string()));
                Ok(())
            })),
        )
    }
}

pub fn change(
    view: &WebView,
    id: String,
    enable: Option<bool>,
    done: impl FnOnce(Result<(), String>) + 'static,
) -> windows::core::Result<()> {
    unsafe {
        profile(view)?.GetBrowserExtensions(&ProfileGetBrowserExtensionsCompletedHandler::create(
            Box::new(move |result, list| {
                let result = (|| -> windows::core::Result<_> {
                    result?;
                    let list = list.ok_or(windows::core::Error::from(windows::core::HRESULT(
                        0x80004005u32 as i32,
                    )))?;
                    let mut count = 0;
                    list.Count(&mut count)?;
                    for i in 0..count {
                        let item = list.GetValueAtIndex(i)?;
                        if details(&item)?.id == id {
                            return Ok(Some(item));
                        }
                    }
                    Ok(None)
                })();
                let item = match result {
                    Ok(Some(item)) => item,
                    Ok(None) => {
                        done(Err("Extension no longer exists.".into()));
                        return Ok(());
                    }
                    Err(err) => {
                        done(Err(err.to_string()));
                        return Ok(());
                    }
                };
                // Store the callback so immediate errors and async completion both report once.
                let done = std::rc::Rc::new(std::cell::RefCell::new(Some(done)));
                let complete = done.clone();
                let start = if let Some(enabled) = enable {
                    item.Enable(
                        enabled,
                        &BrowserExtensionEnableCompletedHandler::create(Box::new(move |result| {
                            if let Some(done) = complete.borrow_mut().take() {
                                done(result.map_err(|e| e.to_string()));
                            }
                            Ok(())
                        })),
                    )
                } else {
                    item.Remove(&BrowserExtensionRemoveCompletedHandler::create(Box::new(
                        move |result| {
                            if let Some(done) = complete.borrow_mut().take() {
                                done(result.map_err(|e| e.to_string()));
                            }
                            Ok(())
                        },
                    )))
                };
                if let Err(err) = start {
                    if let Some(done) = done.borrow_mut().take() {
                        done(Err(err.to_string()));
                    }
                }
                Ok(())
            }),
        ))
    }
}
