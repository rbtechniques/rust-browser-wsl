use crate::{
    adblock,
    closed_tabs::{ClosedTab, ClosedTabs},
    downloads::{Download, remove_download, render_downloads},
    extensions,
    keyboard::ShortcutKey,
    layout,
    library::{entry_can_open, remove_entry, render_library},
    model::{Page, Preferences, extension_browsing_url_allowed, toolbar_action_allowed, web_url},
    saved::{Saved, Shortcut},
    session::SavedSession,
    tab_order, windows_ui,
};
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    collections::HashSet,
    error::Error,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};
use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Fullscreen, Icon, Window, WindowBuilder},
};
use wry::{
    PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows,
    dpi::{PhysicalPosition, PhysicalSize},
};

const LOGO: &[u8] = include_bytes!("../assets/brand/logo.png");
const LOGO_PROTOCOL_URL: &str = "bishnoi://ui.invalid/logo.png";
const SIDEBAR: &str = include_str!("sidebar.html");
const TOOLBAR: &str = include_str!("toolbar.html");
const TOOLBAR_URL: &str = "http://bishnoi.ui.invalid/toolbar";
const TOOLBAR_PROTOCOL_URL: &str = "bishnoi://ui.invalid/toolbar";
const SIDEBAR_URL: &str = "http://bishnoi.ui.invalid/sidebar";
const SIDEBAR_PROTOCOL_URL: &str = "bishnoi://ui.invalid/sidebar";
const MENU_URL: &str = "http://bishnoi.ui.invalid/menu";
const MENU_PROTOCOL_URL: &str = "bishnoi://ui.invalid/menu";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Default)]
struct Data {
    prefs: Preferences,
    history: Vec<String>,
    saved: Saved,
    downloads: Vec<Download>,
}

struct Tab {
    id: u64,
    view: WebView,
    blocker: Option<String>,
    network_blocker: Rc<Cell<bool>>,
    extension_mode: bool,
    pinned: bool,
    zoom: f64,
}

enum Action {
    Sidebar(Value),
    Menu(Value),
    Keyboard(Option<u64>, ShortcutKey),
    DismissMenu,
    Content(u64, String, Value),
    Loaded(u64),
    FindResult {
        tab_id: u64,
        url: String,
        request_id: u64,
        query: String,
        result: String,
    },
    SourceChanged,
    Popup(u64, String),
    Download(String, Option<PathBuf>, bool),
    Cleared(bool),
    ExtensionsListed(std::result::Result<Vec<extensions::Extension>, String>),
    ExtensionChanged(std::result::Result<(), String>),
    Status(String),
}

struct Browser {
    sidebar: WebView,
    toolbar: WebView,
    menu_view: WebView,
    menu_open: Rc<Cell<bool>>,
    adblock_engine: Rc<adblock::Engine>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    next_download_id: u64,
    closed_tabs: ClosedTabs,
    menu: bool,
    clearing: bool,
    clear_remaining: u8,
    clear_ok: bool,
    data: Rc<RefCell<Data>>,
    profile: WebContext,
    extension_profile: WebContext,
    extension_control: Option<WebView>,
    prefs_path: PathBuf,
    saved_path: PathBuf,
    session_path: PathBuf,
    proxy: EventLoopProxy<Action>,
    window: Window,
}

pub fn run() {
    if let Err(error) = start() {
        eprintln!("Could not start Bishnoi: {error}");
    }
}

fn start() -> Result<()> {
    let event_loop = EventLoopBuilder::<Action>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let directory =
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?)
            .join("Bishnoi");
    fs::create_dir_all(&directory)?;
    let prefs_path = directory.join("preferences.json");
    let prefs = match fs::read(&prefs_path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Preferences::default(),
        Err(err) => return Err(err.into()),
    };
    let saved_path = directory.join("saved.json");
    let saved = Saved::load(&saved_path)?;
    let data = Rc::new(RefCell::new(Data {
        prefs,
        saved,
        ..Data::default()
    }));
    let window = WindowBuilder::new()
        .with_title("Bishnoi Browser")
        .with_window_icon(Some(Icon::from_rgba(
            include_bytes!("../assets/brand/window-icon.rgba").to_vec(),
            64,
            64,
        )?))
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(400.0, 330.0))
        .build(&event_loop)?;
    let side = proxy.clone();
    let mut profile = WebContext::new(Some(directory.join("WebView2")));
    let sidebar = WebViewBuilder::new_as_child(&window)
        .with_web_context(&mut profile)
        .with_custom_protocol("bishnoi".into(), |request| {
            if request.uri().to_string() == LOGO_PROTOCOL_URL {
                logo_response()
            } else if request.uri().to_string() == SIDEBAR_PROTOCOL_URL {
                let mut response = internal_response(200, SIDEBAR.as_bytes().into());
                response.headers_mut().insert(
                    "Content-Security-Policy",
                    "default-src 'none'; img-src http: https:; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'".parse().unwrap(),
                );
                response
            } else {
                internal_response(404, b"Page not found.".as_slice().into())
            }
        })
        .with_url(SIDEBAR_PROTOCOL_URL)
        .with_bounds(bounds(&window).0)
        .with_navigation_handler(|url| url == SIDEBAR_URL)
        .with_new_window_req_handler(|_| false)
        .with_ipc_handler(move |request| {
            if request.uri().to_string() == SIDEBAR_URL
                && let Ok(value) = serde_json::from_str(request.body())
            {
                let _ = side.send_event(Action::Sidebar(value));
            }
        })
        .build()?;

    let toolbar_proxy = proxy.clone();
    let toolbar = WebViewBuilder::new_as_child(&window)
        .with_web_context(&mut profile)
        .with_custom_protocol("bishnoi".into(), |request| {
            if request.uri().to_string() == TOOLBAR_PROTOCOL_URL {
                internal_response(200, TOOLBAR.as_bytes().into())
            } else {
                internal_response(404, b"Page not found.".as_slice().into())
            }
        })
        .with_url(TOOLBAR_PROTOCOL_URL)
        .with_bounds(bounds(&window).1)
        .with_navigation_handler(|url| url == TOOLBAR_URL)
        .with_new_window_req_handler(|_| false)
        .with_ipc_handler(move |request| {
            if request.uri().to_string() == TOOLBAR_URL
                && let Ok(value) = serde_json::from_str::<Value>(request.body())
                && value["action"].as_str().is_some_and(toolbar_action_allowed)
            {
                let _ = toolbar_proxy.send_event(Action::Sidebar(value));
            }
        })
        .build()?;

    let menu_html = SIDEBAR.replace("<body>", "<body class=\"menu-mode\">");
    let menu_proxy = proxy.clone();
    let menu_view = WebViewBuilder::new_as_child(&window)
        .with_web_context(&mut profile)
        .with_custom_protocol("bishnoi".into(), move |request| {
            if request.uri().to_string() == LOGO_PROTOCOL_URL {
                logo_response()
            } else if request.uri().to_string() == MENU_PROTOCOL_URL {
                let mut response = internal_response(200, Cow::Owned(menu_html.as_bytes().to_vec()));
                response.headers_mut().insert(
                    "Content-Security-Policy",
                    "default-src 'none'; img-src http: https:; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'".parse().unwrap(),
                );
                response
            } else {
                internal_response(404, b"Page not found.".as_slice().into())
            }
        })
        .with_url(MENU_PROTOCOL_URL)
        .with_visible(false)
        .with_focused(false)
        .with_bounds(bounds(&window).3)
        .with_navigation_handler(|url| url == MENU_URL)
        .with_new_window_req_handler(|_| false)
        .with_ipc_handler(move |request| {
            if request.uri().to_string() == MENU_URL && let Ok(value) = serde_json::from_str(request.body()) {
                let _ = menu_proxy.send_event(Action::Menu(value));
            }
        })
        .build()?;
    let menu_open = Rc::new(Cell::new(false));
    let dismiss_flag = menu_open.clone();
    let dismiss_proxy = proxy.clone();
    windows_ui::on_focus(&sidebar, move || {
        if dismiss_flag.get() {
            let _ = dismiss_proxy.send_event(Action::DismissMenu);
        }
    })?;

    for view in [&sidebar, &toolbar, &menu_view] {
        let keyboard = proxy.clone();
        windows_ui::install_keyboard_shortcuts(view, move |command| {
            let _ = keyboard.send_event(Action::Keyboard(None, command));
        })?;
    }

    let mut browser = Browser {
        sidebar,
        toolbar,
        menu_view,
        menu_open,
        adblock_engine: Rc::new(adblock::engine()),
        tabs: Vec::new(),
        active: 0,
        next_id: 1,
        next_download_id: 1,
        closed_tabs: ClosedTabs::default(),
        menu: false,
        clearing: false,
        clear_remaining: 0,
        clear_ok: true,
        data,
        profile,
        extension_profile: WebContext::new(Some(directory.join("WebView2Extensions"))),
        extension_control: None,
        prefs_path,
        saved_path,
        session_path: directory.join("saved-tabs.json"),
        proxy,
        window,
    };
    let initial_url = std::env::args_os()
        .nth(1)
        .and_then(|arg| web_url(arg.to_str()?).map(String::from))
        .unwrap_or_else(|| Page::Home.url());
    browser.open_tab(&initial_url)?;
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *flow = ControlFlow::Exit,
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => browser.layout(),
            Event::UserEvent(action) => {
                if let Err(err) = browser.handle(action) {
                    browser.status(&err.to_string());
                }
            }
            _ => {}
        }
    })
}

impl Browser {
    fn view(&self) -> &WebView {
        &self.tabs[self.active].view
    }

    fn open_tab(&mut self, url: &str) -> Result<()> {
        self.open_tab_mode(url, false)
    }

    fn ensure_extension_control(&mut self) -> Result<&WebView> {
        if self.extension_control.is_none() {
            let view = WebViewBuilder::new_as_child(&self.window)
                .with_web_context(&mut self.extension_profile)
                .with_browser_extensions_enabled(true)
                .with_visible(false)
                .with_focused(false)
                .build()?;
            self.extension_control = Some(view);
        }
        Ok(self.extension_control.as_ref().unwrap())
    }

    fn open_tab_mode(&mut self, url: &str, extension_mode: bool) -> Result<()> {
        self.open_tab_with_activation(url, extension_mode, true)
    }

    fn open_tab_with_activation(
        &mut self,
        url: &str,
        extension_mode: bool,
        activate: bool,
    ) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        let ipc = self.proxy.clone();
        let load = self.proxy.clone();
        let popup = self.proxy.clone();
        let download = self.proxy.clone();
        let data = self.data.clone();
        let profile = if extension_mode {
            &mut self.extension_profile
        } else {
            &mut self.profile
        };
        let builder = WebViewBuilder::new_as_child(&self.window)
            .with_web_context(profile)
            .with_browser_extensions_enabled(extension_mode)
            .with_visible(false)
            .with_focused(false)
            .with_bounds(bounds(&self.window).2)
            .with_devtools(true)
            .with_initialization_script(include_str!("loading_bar.js"));
        let builder = if extension_mode {
            // This profile never hosts Bishnoi pages or the privileged IPC bridge.
            builder
        } else {
            builder
                .with_custom_protocol("bishnoi".into(), move |request| {
                    let uri = request.uri().to_string();
                    if uri == LOGO_PROTOCOL_URL { return logo_response(); }
                    match Page::from_protocol_uri(&uri) {
                        Some(page) => {
                            let mut response = internal_response(
                                200,
                                Cow::Owned(render(page, &data.borrow()).into_bytes()),
                            );
                            if page == Page::Home {
                                response.headers_mut().insert(
                                    "Content-Security-Policy",
                                    "default-src 'none'; img-src http: https:; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'".parse().unwrap(),
                                );
                            }
                            response
                        },
                        None => internal_response(404, b"Page not found.".as_slice().into()),
                    }
                })
                .with_ipc_handler(move |request| {
                    let source = request.uri().to_string();
                    if let Ok(value) = serde_json::from_str::<Value>(request.body())
                        && (Page::from_url(&source).is_some() || value["action"] == "content-click")
                    {
                        let _ = ipc.send_event(Action::Content(id, source, value));
                    }
                })
        };
        let view = builder
            .with_navigation_handler(move |url| {
                if extension_mode {
                    extension_browsing_url_allowed(&url)
                } else {
                    Page::from_url(&url).is_some()
                        || web_url(&url).is_some()
                        || url == "about:blank"
                }
            })
            .with_on_page_load_handler(move |event, _| {
                if matches!(event, PageLoadEvent::Finished) {
                    let _ = load.send_event(Action::Loaded(id));
                }
            })
            .with_download_completed_handler(move |url, path, success| {
                let _ = download.send_event(Action::Download(url, path, success));
            })
            .build()?;
        let dismiss_flag = self.menu_open.clone();
        let dismiss_proxy = self.proxy.clone();
        windows_ui::on_focus(&view, move || {
            if dismiss_flag.get() {
                let _ = dismiss_proxy.send_event(Action::DismissMenu);
            }
        })?;
        let keyboard = self.proxy.clone();
        windows_ui::install_keyboard_shortcuts(&view, move |command| {
            let _ = keyboard.send_event(Action::Keyboard(Some(id), command));
        })?;
        let source_changed = self.proxy.clone();
        windows_ui::install_source_changed(&view, move || {
            let _ = source_changed.send_event(Action::SourceChanged);
        })?;
        let history_changed = self.proxy.clone();
        windows_ui::install_history_changed(&view, move || {
            let _ = history_changed.send_event(Action::SourceChanged);
        })?;
        let metadata_changed = self.proxy.clone();
        windows_ui::install_metadata_changed(&view, move || {
            let _ = metadata_changed.send_event(Action::SourceChanged);
        })?;
        let audio_changed = self.proxy.clone();
        // Audio events are optional on older or restricted WebView2 runtimes.
        let _ = windows_ui::install_audio_changed(&view, move || {
            let _ = audio_changed.send_event(Action::SourceChanged);
        });
        let blocker_enabled = self.data.borrow().prefs.ad_blocker;
        let network_blocker = windows_ui::install_network_blocker(
            &view,
            self.adblock_engine.clone(),
            blocker_enabled,
        )?;
        windows_ui::install_navigation_blocker(
            &view,
            self.adblock_engine.clone(),
            network_blocker.clone(),
            move |url| {
                if let Some(url) = web_url(&url) {
                    let _ = popup.send_event(Action::Popup(id, url.into()));
                }
            },
        )?;
        let blocker = if blocker_enabled {
            Some(windows_ui::add_ad_blocker(&view)?)
        } else {
            None
        };
        view.load_url(url)?;
        self.tabs.push(Tab {
            id,
            view,
            blocker,
            network_blocker,
            extension_mode,
            pinned: false,
            zoom: 1.0,
        });
        if activate {
            self.select(self.tabs.len() - 1)?;
        } else {
            self.sync_sidebar()?;
        }
        Ok(())
    }

    fn close_tab(&mut self, index: usize) -> Result<()> {
        let url = self.tabs[index].view.url().unwrap_or_default();
        let id = self.tabs[index].id;
        let title = windows_ui::page_metadata(&self.tabs[index].view).0;
        let extension_mode = self.tabs[index].extension_mode;
        let pinned = self.tabs[index].pinned;
        if self.tabs.len() == 1 {
            // Keep a usable tab even when the last one is closed.
            self.open_tab(&Page::Home.url())?;
            self.tabs.remove(index);
            self.select(0)?;
        } else {
            self.tabs.remove(index);
            let active = if index < self.active {
                self.active - 1
            } else {
                self.active.min(self.tabs.len() - 1)
            };
            self.select(active)?;
        }
        if (Page::from_url(&url).is_some() || web_url(&url).is_some())
            && (!extension_mode || extension_browsing_url_allowed(&url))
        {
            let title = title
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(120)
                .collect();
            self.closed_tabs.record(ClosedTab {
                id,
                url,
                title,
                extension_mode,
                pinned,
            });
            self.sync_sidebar()?;
        }
        Ok(())
    }

    fn select(&mut self, index: usize) -> Result<()> {
        self.active = index;
        self.layout();
        for (index, tab) in self.tabs.iter().enumerate() {
            let _ = tab.view.set_visible(self.active == index);
        }
        self.view().focus()?;
        self.sync_sidebar()
    }

    fn layout(&self) {
        let (rail, toolbar, content, menu) = bounds(&self.window);
        let _ = self.sidebar.set_bounds(rail);
        let _ = self.toolbar.set_bounds(toolbar);
        let _ = self.menu_view.set_bounds(menu);
        if let Some(tab) = self.tabs.get(self.active) {
            let _ = tab.view.set_bounds(content);
        }
    }

    fn set_menu(&mut self, open: bool) -> Result<()> {
        if self.menu == open {
            return Ok(());
        }
        self.menu_view.set_visible(open)?;
        if open {
            if let Err(err) = windows_ui::bring_to_front(&self.menu_view) {
                let _ = self.menu_view.set_visible(false);
                return Err(err.into());
            }
            if let Err(err) = self.menu_view.focus() {
                let _ = self.menu_view.set_visible(false);
                return Err(err.into());
            }
        }
        self.menu = open;
        self.menu_open.set(open);
        let _ = self
            .menu_view
            .evaluate_script(&format!("window.setMenuOpen?.({open})"));
        let _ = self
            .toolbar
            .evaluate_script(&format!("window.setMenuOpen?.({open})"));
        Ok(())
    }

    fn sync_sidebar(&self) -> Result<()> {
        let snapshots = self.tab_snapshots();
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .zip(&snapshots)
            .map(|(tab, snapshot)| {
                let url = snapshot.url.clone();
                let (page_title, favicon) = windows_ui::page_metadata(&tab.view);
                let (url, title) = if let Some(page) = Page::from_url(&url) {
                    let title = match page {
                        Page::Home => "New Tab",
                        Page::Settings => "Settings",
                        Page::History => "History",
                        Page::Bookmarks => "Bookmarks",
                        Page::Downloads => "Downloads",
                    };
                    (format!("bishnoi://{}", page.name()), title.to_string())
                } else {
                    let title = if page_title.trim().is_empty() {
                        web_url(&url)
                            .and_then(|url| url.host_str().map(str::to_string))
                            .unwrap_or_else(|| "New Tab".into())
                    } else {
                        page_title
                    };

                    (url, title)
                };
                // Only load icons from the same origin as the page, without a referrer.
                let icon = web_url(&url)
                    .zip(web_url(&favicon))
                    .filter(|(page, icon)| page.origin() == icon.origin())
                    .map(|(_, icon)| icon.to_string());
                let audio = windows_ui::audio_state(&tab.view);
                json!({"id": tab.id, "url": url, "title": title, "icon": icon, "zoom": tab.zoom, "pinned": tab.pinned, "audioSupported": audio.is_some(), "muted": audio.is_some_and(|state| state.0), "playing": audio.is_some_and(|state| state.1)})
            })
            .collect();
        let mut active_tab = tabs.get(self.active).cloned();
        if let Some(tab) = &mut active_tab {
            let url = tab["url"].as_str().unwrap_or_default();
            let bookmarkable = web_url(url).is_some();
            let bookmarked = bookmarkable
                && self
                    .data
                    .borrow()
                    .saved
                    .bookmarks
                    .iter()
                    .any(|entry| entry == url);
            tab["bookmarkable"] = json!(bookmarkable);
            tab["bookmarked"] = json!(bookmarked);
            if let Ok((back, forward)) = windows_ui::navigation_state(self.view()) {
                tab["canGoBack"] = json!(back);
                tab["canGoForward"] = json!(forward);
            }
        }
        self.toolbar
            .evaluate_script(&format!("window.updateAddress?.({})", json!(active_tab)))?;
        let script = format!("window.updateTabs?.({},{})", json!(tabs), self.active);
        self.sidebar.evaluate_script(&script)?;
        self.menu_view.evaluate_script(&script)?;
        let duplicates = tab_order::duplicate_tabs(&snapshots, self.tabs[self.active].id);
        self.menu_view
            .evaluate_script(&format!("window.setDuplicateTabs?.({})", json!(duplicates)))?;
        let closed: Vec<_> = self.closed_tabs.newest_first().map(|tab| {
            let display_url = Page::from_url(&tab.url)
                .map(|page| format!("bishnoi://{}", page.name()))
                .unwrap_or_else(|| tab.url.clone());
            json!({"id":tab.id, "url":display_url, "title":tab.title, "pinned":tab.pinned, "extensionMode":tab.extension_mode})
        }).collect();
        self.menu_view
            .evaluate_script(&format!("window.updateClosedTabs?.({})", json!(closed)))?;
        let available = self.session_path.is_file();
        self.menu_view
            .evaluate_script(&format!("window.setSessionAvailable?.({available})"))?;
        Ok(())
    }

    fn tab_snapshots(&self) -> Vec<tab_order::TabSnapshot> {
        self.tabs
            .iter()
            .map(|tab| tab_order::TabSnapshot {
                id: tab.id,
                url: tab.view.url().unwrap_or_default(),
                extension_mode: tab.extension_mode,
                pinned: tab.pinned,
            })
            .collect()
    }

    fn status(&mut self, message: &str) {
        let script = format!("window.setStatus?.({})", json!(message));
        if self.view().url().ok().as_deref().and_then(Page::from_url) == Some(Page::Settings) {
            let _ = self.view().evaluate_script(&script);
        } else {
            if let Err(err) = self.set_menu(true) {
                eprintln!("Could not open menu: {err}; {message}");
            } else {
                let _ = self.menu_view.evaluate_script(&script);
            }
        }
    }

    fn refresh_bookmarks(&self, except: Option<u64>) {
        for tab in &self.tabs {
            if Some(tab.id) != except
                && tab.view.url().ok().as_deref().and_then(Page::from_url) == Some(Page::Bookmarks)
            {
                let _ = tab
                    .view
                    .evaluate_script("if (window.refreshBookmarksIfIdle) window.refreshBookmarksIfIdle(); else location.reload();");
            }
        }
    }

    fn refresh(&self, page: Page) {
        if page == Page::Bookmarks {
            self.refresh_bookmarks(None);
            return;
        }
        for tab in &self.tabs {
            if tab.view.url().ok().as_deref().and_then(Page::from_url) == Some(page) {
                let _ = unsafe { windows_ui::core(&tab.view).and_then(|core| core.Reload()) };
            }
        }
    }

    fn sync_shortcuts(&self) {
        let script = format!(
            "window.setShortcuts?.({})",
            json!(self.data.borrow().saved.shortcuts)
        );
        for tab in &self.tabs {
            if tab.view.url().ok().as_deref().and_then(Page::from_url) == Some(Page::Home) {
                let _ = tab.view.evaluate_script(&script);
            }
        }
    }

    fn navigate(&mut self, input: &str) -> Result<()> {
        let url = self
            .data
            .borrow()
            .prefs
            .resolve(input)
            .ok_or("Enter a web address or a search term.")?;
        if self.tabs[self.active].extension_mode && Page::from_url(&url).is_some() {
            self.open_tab(&url)?;
        } else {
            self.view().load_url(&url)?;
        }
        Ok(())
    }

    fn handle(&mut self, action: Action) -> Result<()> {
        match action {
            Action::Sidebar(value) => self.sidebar_action(value),
            Action::Menu(value) => {
                let closing =
                    value["action"] == "set-menu" && value["open"].as_bool() == Some(false);
                let requesting_tabs = value["action"] == "request-tabs";
                self.sidebar_action(value)?;
                if requesting_tabs {
                    let _ = self
                        .menu_view
                        .evaluate_script(&format!("window.setMenuOpen?.({})", self.menu));
                }
                if closing {
                    self.view().focus()?;
                }
                Ok(())
            }
            Action::DismissMenu => {
                if self.menu {
                    self.set_menu(false)?;
                }
                Ok(())
            }
            Action::Keyboard(source, command)
                if source.is_none()
                    || self
                        .tabs
                        .get(self.active)
                        .is_some_and(|tab| Some(tab.id) == source) =>
            {
                self.keyboard_action(command)
            }
            Action::Content(id, source, msg)
                if msg["action"] == "set-shortcuts"
                    && Page::from_url(&source) == Some(Page::Home) =>
            {
                if let Some(tab) = self.tabs.iter().find(|tab| {
                    tab.id == id && tab.view.url().ok().as_deref() == Some(source.as_str())
                }) {
                    let result = (|| -> Result<()> {
                        let base: Vec<Shortcut> = serde_json::from_value(msg["base"].clone())?;
                        let shortcuts: Vec<Shortcut> =
                            serde_json::from_value(msg["shortcuts"].clone())?;
                        let mut saved = self.data.borrow().saved.clone();
                        saved.replace_shortcuts(&base, shortcuts)?;
                        saved.save(&self.saved_path)?;
                        self.data.borrow_mut().saved = saved;
                        Ok(())
                    })();
                    let (success, message) = match result {
                        Ok(()) => (true, String::new()),
                        Err(err) => (false, err.to_string()),
                    };
                    let _ = tab.view.evaluate_script(&format!(
                        "window.shortcutSaveResult?.({}, {})",
                        success,
                        json!(message)
                    ));
                    self.sync_shortcuts();
                }
                Ok(())
            }
            Action::Content(id, source, msg) if self.tabs[self.active].id == id => {
                let action = msg["action"].as_str().unwrap_or("");
                if action == "content-click" {
                    if self.menu {
                        self.set_menu(false)?;
                    }
                    return Ok(());
                }
                let current = self.view().url().unwrap_or_default();
                if current != source {
                    return Ok(());
                }
                match (Page::from_url(&source), action) {
                    (Some(Page::Home), "navigate") => {
                        self.navigate(msg["url"].as_str().unwrap_or(""))?
                    }
                    (Some(Page::Home), "request-shortcuts") => self.sync_shortcuts(),
                    (Some(Page::Settings), "set-preference") => {
                        if let Err(err) =
                            self.change_preference(msg["key"].as_str().unwrap_or(""), &msg["value"])
                        {
                            // Put the controls back in sync if saving or applying the value failed.
                            let _ = self.view().evaluate_script(&format!(
                                "window.setPreferences?.({})",
                                json!(self.data.borrow().prefs)
                            ));
                            return Err(err);
                        }
                    }
                    (Some(Page::Settings), "clear") => self.clear()?,
                    (Some(Page::Settings), "extensions-list") => self.list_extensions()?,
                    (Some(Page::Settings), "extensions-add") => {
                        let path = msg["path"].as_str().unwrap_or("").trim();
                        if path.is_empty() {
                            return Err("Enter an unpacked extension folder.".into());
                        }
                        let proxy = self.proxy.clone();
                        extensions::add(self.ensure_extension_control()?, path, move |result| {
                            let _ = proxy.send_event(Action::ExtensionChanged(result));
                        })?;
                    }
                    (Some(Page::Settings), "extensions-change") => {
                        let id = msg["id"].as_str().ok_or("Missing extension ID")?.to_owned();
                        let enabled = if msg["remove"].as_bool() == Some(true) {
                            None
                        } else {
                            Some(msg["enabled"].as_bool().ok_or("Invalid extension state")?)
                        };
                        let proxy = self.proxy.clone();
                        extensions::change(
                            self.ensure_extension_control()?,
                            id,
                            enabled,
                            move |result| {
                                let _ = proxy.send_event(Action::ExtensionChanged(result));
                            },
                        )?;
                    }
                    (Some(Page::Settings), "extensions-youtube") => {
                        self.ensure_extension_control()?;
                        self.open_tab_mode("https://www.youtube.com/", true)?;
                    }

                    (Some(page @ (Page::History | Page::Bookmarks)), "open-entry") => {
                        let index = msg["index"].as_u64().and_then(|n| usize::try_from(n).ok());
                        let url = msg["url"].as_str();
                        if let (Some(index), Some(url)) = (index, url) {
                            let data = self.data.borrow();
                            let entries = if page == Page::History {
                                &data.history
                            } else {
                                &data.saved.bookmarks
                            };
                            let allowed = entry_can_open(entries, index, url);
                            drop(data);
                            if allowed {
                                self.open_tab_with_activation(
                                    url,
                                    false,
                                    msg["background"].as_bool() != Some(true),
                                )?;
                            } else {
                                self.refresh(page);
                            }
                        }
                    }
                    (Some(page @ (Page::History | Page::Bookmarks)), "remove-entry") => {
                        if let (Some(index), Some(url)) = (
                            msg["index"].as_u64().and_then(|n| usize::try_from(n).ok()),
                            msg["url"].as_str(),
                        ) {
                            if page == Page::History {
                                remove_entry(&mut self.data.borrow_mut().history, index, url);
                            } else {
                                let mut saved = self.data.borrow().saved.clone();
                                if saved.remove_bookmark(index, url) {
                                    saved.save(&self.saved_path)?;
                                    self.data.borrow_mut().saved = saved;
                                }
                            }
                        }
                        self.refresh(page);
                        if page == Page::Bookmarks {
                            self.sync_sidebar()?;
                        }
                    }
                    (Some(Page::Bookmarks), "rename-bookmark") => {
                        let index = msg["index"]
                            .as_u64()
                            .and_then(|n| usize::try_from(n).ok())
                            .ok_or("Invalid bookmark")?;
                        let url = msg["url"].as_str().ok_or("Invalid bookmark")?;
                        let expected = msg["expectedTitle"].as_str().ok_or("Invalid bookmark")?;
                        let title = msg["title"].as_str().ok_or("Invalid bookmark name")?;
                        let mut saved = self.data.borrow().saved.clone();
                        saved.rename_bookmark(index, url, expected, title)?;
                        saved.save(&self.saved_path)?;
                        self.data.borrow_mut().saved = saved;
                        unsafe {
                            windows_ui::core(self.view())?.Reload()?;
                        }
                        self.refresh_bookmarks(Some(id));
                    }
                    (Some(Page::History), "clear-history") => {
                        self.data.borrow_mut().history.clear();
                        self.refresh(Page::History);
                    }
                    (Some(Page::Downloads), "clear-downloads") => {
                        self.data.borrow_mut().downloads.clear();
                        self.refresh(Page::Downloads);
                    }
                    (Some(Page::Downloads), "remove-download") => {
                        if let Some(id) = msg["id"].as_u64() {
                            remove_download(&mut self.data.borrow_mut().downloads, id);
                        }
                        self.refresh(Page::Downloads);
                    }
                    (Some(Page::Downloads), "show-download") => {
                        let path = self
                            .data
                            .borrow()
                            .downloads
                            .iter()
                            .find(|entry| Some(entry.id) == msg["id"].as_u64() && entry.success)
                            .and_then(|entry| entry.path.clone());
                        if let Some(path) = path {
                            windows_ui::show_download_folder(&path)?;
                        }
                    }
                    (Some(Page::Settings), "default-browser") => {
                        let proxy = self.proxy.clone();
                        std::thread::spawn(move || {
                            let message = match windows_ui::open_default_apps() {
                                Ok(()) => "Select Bishnoi in Windows Default apps and assign HTTP and HTTPS.".into(),
                                Err(err) => format!("Could not open Default apps: {err}"),
                            };
                            let _ = proxy.send_event(Action::Status(message));
                        });
                    }
                    _ => {}
                }
                Ok(())
            }
            Action::SourceChanged => self.sync_sidebar(),
            Action::FindResult {
                tab_id,
                url,
                request_id,
                query,
                result,
            } => {
                if self.tabs.get(self.active).is_some_and(|tab| {
                    tab.id == tab_id && tab.view.url().ok().as_deref() == Some(url.as_str())
                }) {
                    let parsed = serde_json::from_str::<Value>(&result).ok();
                    let counts = parsed.as_ref().and_then(|value| {
                        let index = value["index"].as_u64()?;
                        let total = value["total"].as_u64()?;
                        ((total == 0 && index == 0) || (total > 0 && index > 0 && index <= total))
                            .then_some((index, total))
                    });
                    self.menu_view.evaluate_script(&format!(
                        "window.setFindResult?.({},{},{})",
                        json!(request_id),
                        json!(query),
                        json!(counts)
                    ))?;
                }
                Ok(())
            }
            Action::Loaded(id) => {
                if let Some(url) = self
                    .tabs
                    .iter()
                    .find(|tab| tab.id == id)
                    .and_then(|tab| tab.view.url().ok())
                    .filter(|url| web_url(url).is_some())
                {
                    let mut data = self.data.borrow_mut();
                    if !self.clearing && data.history.last() != Some(&url) {
                        data.history.push(url);
                    }
                }
                self.sync_shortcuts();
                self.sync_sidebar()
            }
            Action::Popup(id, url) if self.tabs[self.active].id == id => {
                let extension_mode = self.tabs[self.active].extension_mode;
                self.open_tab_mode(&url, extension_mode)
            }
            Action::Download(url, path, success) => {
                let label = path
                    .as_ref()
                    .and_then(|path| path.file_name())
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or(url);
                let id = self.next_download_id;
                self.next_download_id += 1;
                self.data.borrow_mut().downloads.push(Download {
                    id,
                    label,
                    path,
                    success,
                });
                self.refresh(Page::Downloads);
                Ok(())
            }
            Action::Cleared(success) => {
                self.clear_ok &= success;
                self.clear_remaining = self.clear_remaining.saturating_sub(1);
                if self.clear_remaining > 0 {
                    return Ok(());
                }
                self.clearing = false;
                if self.clear_ok {
                    self.data.borrow_mut().history.clear();
                    self.refresh(Page::History);
                    self.status("Browsing history, cookies, and cached data cleared.");
                } else {
                    self.status("Windows could not clear browsing data.");
                }
                Ok(())
            }
            Action::ExtensionsListed(result) => {
                match result {
                    Ok(list) => {
                        let script = format!("window.setExtensions?.({})", json!(list));
                        for tab in &self.tabs {
                            if tab.view.url().ok().as_deref().and_then(Page::from_url)
                                == Some(Page::Settings)
                            {
                                let _ = tab.view.evaluate_script(&script);
                            }
                        }
                    }
                    Err(err) => self.status(&format!("Could not list extensions: {err}")),
                }
                Ok(())
            }
            Action::ExtensionChanged(result) => {
                match result {
                    Ok(()) => self.status("Extension updated."),
                    Err(err) => self.status(&format!("Could not update extension: {err}")),
                }
                self.list_extensions()
            }
            Action::Status(message) => {
                self.status(&message);
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn focus_address(&mut self) -> Result<()> {
        self.set_menu(false)?;
        self.toolbar.focus()?;
        self.toolbar.evaluate_script("window.focusAddress?.()")?;
        Ok(())
    }

    fn keyboard_action(&mut self, command: ShortcutKey) -> Result<()> {
        use ShortcutKey::*;
        match command {
            Address => self.focus_address()?,
            NewTab => {
                self.open_tab(&Page::Home.url())?;
                self.focus_address()?;
            }
            CloseTab => self.close_tab(self.active)?,
            TabNumber(number) => {
                if let Some(index) = crate::keyboard::numbered_tab_index(number, self.tabs.len()) {
                    self.set_menu(false)?;
                    self.select(index)?;
                }
            }
            Find => {
                self.set_menu(true)?;
                self.menu_view.focus()?;
                self.menu_view.evaluate_script("window.openFind?.()")?;
            }
            SearchTabs => {
                self.set_menu(true)?;
                self.sync_sidebar()?;
                self.menu_view.focus()?;
                self.menu_view.evaluate_script("window.openTabSearch?.()")?;
            }
            _ => {
                let action = match command {
                    ReopenTab => "reopen-tab",
                    NextTab => "next-tab",
                    PreviousTab => "previous-tab",
                    Reload => "reload",
                    Bookmark => "bookmark",
                    History => "history",
                    Downloads => "downloads",
                    Back => "back",
                    Forward => "forward",
                    Home => "home",
                    ZoomIn => "zoom-in",
                    ZoomOut => "zoom-out",
                    ZoomReset => "zoom",
                    _ => unreachable!(),
                };
                self.sidebar_action(json!({"action": action}))?;
            }
        }
        Ok(())
    }

    fn save_open_tabs(&mut self, replace: bool) -> Result<()> {
        if self.session_path.try_exists()? && !replace {
            self.sync_sidebar()?;
            return Err(
                "Saved tabs already exist. Choose Save open tabs again to replace them.".into(),
            );
        }
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|tab| {
                tab.view
                    .url()
                    .map(|url| (url, tab.extension_mode, tab.pinned))
            })
            .collect::<wry::Result<_>>()?;
        let session = SavedSession::capture(&tabs, self.active)?;
        session.save(&self.session_path)?;
        self.sync_sidebar()?;
        self.status(&format!(
            "Saved {} tabs on this device.",
            session.tabs.len()
        ));
        Ok(())
    }

    fn set_tab_pinned(&mut self, index: usize, pinned: bool) -> Result<()> {
        if let Some(active) = tab_order::set_pinned(
            &mut self.tabs,
            self.active,
            index,
            pinned,
            |tab| tab.pinned,
            |tab, value| tab.pinned = value,
        ) {
            self.active = active;
            self.sync_sidebar()?;
        }
        Ok(())
    }

    fn open_saved_tabs(&mut self) -> Result<()> {
        let session = SavedSession::load(&self.session_path)?.ok_or("No saved tabs yet.")?;
        let tabs = session.resolved()?;
        let original_ids: HashSet<_> = self.tabs.iter().map(|tab| tab.id).collect();
        let original_active = self.tabs[self.active].id;
        let result = (|| -> Result<()> {
            let mut opened = Vec::with_capacity(tabs.len());
            for (url, extension_mode, pinned) in tabs {
                self.open_tab_mode(&url, extension_mode)?;
                let id = self.tabs[self.active].id;
                if pinned {
                    self.set_tab_pinned(self.active, true)?;
                }
                opened.push(id);
            }
            let id = opened[session.active];
            let index = self
                .tabs
                .iter()
                .position(|tab| tab.id == id)
                .ok_or("Restored tab is unavailable.")?;
            self.select(index)?;
            Ok(())
        })();
        if let Err(err) = result {
            self.tabs.retain(|tab| original_ids.contains(&tab.id));
            if let Some(index) = self.tabs.iter().position(|tab| tab.id == original_active) {
                let _ = self.select(index);
            }
            return Err(err);
        }
        Ok(())
    }

    fn remove_saved_tabs(&mut self) -> Result<()> {
        match fs::remove_file(&self.session_path) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
        self.sync_sidebar()?;
        self.status("Saved tabs removed.");
        Ok(())
    }

    fn sidebar_action(&mut self, msg: Value) -> Result<()> {
        match msg["action"].as_str().unwrap_or("") {
            "request-tabs" => self.sync_sidebar()?,
            "set-menu" => self.set_menu(msg["open"].as_bool().unwrap_or(false))?,
            "navigate" => self.navigate(msg["url"].as_str().unwrap_or(""))?,
            "new-tab" => self.open_tab(&Page::Home.url())?,
            "save-session" => self.save_open_tabs(msg["replace"].as_bool().unwrap_or(false))?,
            "open-session" => self.open_saved_tabs()?,
            "remove-session" => self.remove_saved_tabs()?,
            "toggle-mute" | "toggle-tab-audio" => {
                let index = if msg["action"] == "toggle-mute" {
                    Some(self.active)
                } else {
                    self.tabs
                        .iter()
                        .position(|tab| Some(tab.id) == msg["tabId"].as_u64())
                };
                if let Some(index) = index {
                    if windows_ui::audio_state(&self.tabs[index].view).is_none() {
                        return Err(
                            "Tab audio controls are unavailable in this WebView2 runtime.".into(),
                        );
                    }
                    windows_ui::toggle_audio(&self.tabs[index].view)?;
                    self.sync_sidebar()?;
                }
            }
            "pin-tab" => self.set_tab_pinned(self.active, !self.tabs[self.active].pinned)?,
            "duplicate-tab" => {
                let url = self.view().url()?;
                if Page::from_url(&url).is_some() || web_url(&url).is_some() {
                    self.open_tab_mode(&url, self.tabs[self.active].extension_mode)?;
                }
            }
            "move-tab" => {
                if let (Some(from), Some(target), Some(after)) = (
                    self.tabs
                        .iter()
                        .position(|tab| Some(tab.id) == msg["tabId"].as_u64()),
                    self.tabs
                        .iter()
                        .position(|tab| Some(tab.id) == msg["targetId"].as_u64()),
                    msg["after"].as_bool(),
                ) && let Some(active) = tab_order::move_within_group(
                    &mut self.tabs,
                    self.active,
                    from,
                    target,
                    after,
                    |tab| tab.pinned,
                ) {
                    self.active = active;
                    self.sync_sidebar()?;
                }
            }
            "switch-tab" | "close-tab" => {
                if let Some(index) = self
                    .tabs
                    .iter()
                    .position(|tab| Some(tab.id) == msg["tabId"].as_u64())
                {
                    if msg["action"] == "switch-tab" {
                        self.select(index)?;
                    } else {
                        self.close_tab(index)?;
                    }
                }
            }
            "reopen-tab" | "reopen-closed-tab" => {
                let tab = if msg["action"] == "reopen-tab" {
                    self.closed_tabs.latest().cloned()
                } else {
                    msg["tabId"]
                        .as_u64()
                        .and_then(|id| self.closed_tabs.get(id))
                        .cloned()
                };
                if let Some(tab) = tab {
                    self.open_tab_mode(&tab.url, tab.extension_mode)?;
                    if tab.pinned {
                        self.set_tab_pinned(self.active, true)?;
                    }
                    self.closed_tabs.remove(tab.id);
                    self.sync_sidebar()?;
                } else if msg["action"] == "reopen-tab" {
                    self.status("No recently closed tabs.");
                } else {
                    self.sync_sidebar()?;
                }
            }
            "clear-closed-tabs" => {
                self.closed_tabs.clear();
                self.sync_sidebar()?;
            }
            "close-duplicate-tabs" => {
                let proposed = serde_json::from_value::<Vec<tab_order::TabSnapshot>>(
                    msg["candidates"].clone(),
                );
                let current =
                    tab_order::duplicate_tabs(&self.tab_snapshots(), self.tabs[self.active].id);
                if current.is_empty() || proposed.ok().as_ref() != Some(&current) {
                    self.sync_sidebar()?;
                    self.status("Tabs changed. Review duplicates and try again.");
                } else {
                    let mut changed = false;
                    for candidate in current.iter().rev() {
                        if let Some(index) = self.tabs.iter().position(|tab| {
                            tab.id == candidate.id
                                && !tab.pinned
                                && tab.extension_mode == candidate.extension_mode
                                && tab.view.url().ok().as_deref() == Some(candidate.url.as_str())
                        }) && index != self.active
                        {
                            self.close_tab(index)?;
                        } else {
                            changed = true;
                        }
                    }
                    if changed {
                        self.status("Some tabs changed and were not closed.");
                    }
                }
            }
            "close-other-tabs" => {
                let active_id = self.tabs[self.active].id;
                for index in (0..self.tabs.len()).rev() {
                    if self.tabs[index].id != active_id {
                        self.close_tab(index)?;
                    }
                }
            }
            "close-tabs-right" => {
                for index in (self.active + 1..self.tabs.len()).rev() {
                    self.close_tab(index)?;
                }
            }
            "next-tab" => self.select((self.active + 1) % self.tabs.len())?,
            "previous-tab" => self.select((self.active + self.tabs.len() - 1) % self.tabs.len())?,
            "home" => {
                if self.tabs[self.active].extension_mode {
                    self.open_tab(&Page::Home.url())?;
                } else {
                    self.view().load_url(&Page::Home.url())?;
                }
            }
            "back" => {
                let core = windows_ui::core(self.view())?;
                unsafe {
                    let mut allowed = Default::default();
                    core.CanGoBack(&mut allowed)?;
                    if allowed.as_bool() {
                        core.GoBack()?;
                    }
                }
            }
            "forward" => {
                let core = windows_ui::core(self.view())?;
                unsafe {
                    let mut allowed = Default::default();
                    core.CanGoForward(&mut allowed)?;
                    if allowed.as_bool() {
                        core.GoForward()?;
                    }
                }
            }
            "reload" => unsafe {
                windows_ui::core(self.view())?.Reload()?;
            },
            "add-shortcut" => {
                let url = self.view().url()?;
                let title = windows_ui::page_metadata(self.view()).0;
                let mut saved = self.data.borrow().saved.clone();
                match saved.add_page_shortcut(&title, &url) {
                    Ok(()) => {
                        saved.save(&self.saved_path)?;
                        self.data.borrow_mut().saved = saved;
                        self.sync_shortcuts();
                        self.status("Page added to shortcuts.");
                    }
                    Err(message) => self.status(message),
                }
            }
            "toggle-bookmark" => {
                let url = self.view().url()?;
                if msg["tabId"].as_u64() == Some(self.tabs[self.active].id)
                    && msg["url"].as_str() == Some(url.as_str())
                    && web_url(&url).is_some()
                {
                    let mut saved = self.data.borrow().saved.clone();
                    let title = windows_ui::page_metadata(self.view()).0;
                    if saved.toggle_bookmark(&url, &title) {
                        saved.save(&self.saved_path)?;
                        self.data.borrow_mut().saved = saved;
                        self.refresh(Page::Bookmarks);
                    }
                }
                self.sync_sidebar()?;
            }
            "copy-page-address" => {
                let url = self.view().url()?;
                let current = msg["tabId"].as_u64() == Some(self.tabs[self.active].id)
                    && msg["url"].as_str() == Some(url.as_str())
                    && web_url(&url).is_some();
                let copied = current && windows_ui::copy_text(self.view(), &url).is_ok();
                self.toolbar.evaluate_script(&format!(
                    "window.copyAddressResult?.({copied},{},{})",
                    json!(msg["tabId"]),
                    json!(msg["url"])
                ))?;
                if !current {
                    self.sync_sidebar()?;
                }
            }
            "bookmark" => {
                let url = self.view().url()?;
                let title = windows_ui::page_metadata(self.view()).0;
                let mut saved = self.data.borrow().saved.clone();
                if saved.add_bookmark(url, &title) {
                    saved.save(&self.saved_path)?;
                    self.data.borrow_mut().saved = saved;
                    self.refresh(Page::Bookmarks);
                    self.sync_sidebar()?;
                    self.status("Bookmark saved.");
                }
            }
            "clear" => self.clear()?,
            "devtools" => self.view().open_devtools(),
            "zoom" | "zoom-in" | "zoom-out" => {
                let tab = &mut self.tabs[self.active];
                let zoom = match msg["action"].as_str().unwrap_or("") {
                    "zoom-in" => (tab.zoom + 0.1).min(5.0),
                    "zoom-out" => (tab.zoom - 0.1).max(0.25),
                    _ => 1.0,
                };
                tab.view.zoom(zoom)?;
                tab.zoom = zoom;
                self.sync_sidebar()?;
            }
            "print" => self.view().print()?,
            "find" => {
                if let Some(query) = msg["query"].as_str().filter(|q| !q.trim().is_empty()) {
                    let request_id = msg["requestId"].as_u64().unwrap_or(0);
                    let tab_id = self.tabs[self.active].id;
                    let url = self.view().url()?;
                    let query = query.to_owned();
                    let proxy = self.proxy.clone();
                    self.view().evaluate_script_with_callback(
                        &format!(
                            "({})({},{})",
                            include_str!("find.js"),
                            json!(query),
                            msg["backward"].as_bool().unwrap_or(false)
                        ),
                        move |result| {
                            let _ = proxy.send_event(Action::FindResult {
                                tab_id,
                                url: url.clone(),
                                request_id,
                                query: query.clone(),
                                result,
                            });
                        },
                    )?;
                }
            }
            "fullscreen" => self.window.set_fullscreen(
                self.window
                    .fullscreen()
                    .is_none()
                    .then_some(Fullscreen::Borderless(None)),
            ),
            name => {
                if let Some(page) = Page::named(name) {
                    if self.tabs[self.active].extension_mode {
                        self.open_tab(&page.url())?;
                    } else {
                        self.view().load_url(&page.url())?;
                    }
                }
            }
        }
        Ok(())
    }

    fn list_extensions(&mut self) -> Result<()> {
        let proxy = self.proxy.clone();
        extensions::list(self.ensure_extension_control()?, move |result| {
            let _ = proxy.send_event(Action::ExtensionsListed(result));
        })?;
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        if !self.clearing {
            let extension_ready = self.ensure_extension_control().is_ok();
            self.clearing = true;
            self.clear_remaining = 2;
            self.clear_ok = true;
            let mut views = vec![&self.sidebar];
            if extension_ready {
                views.push(self.extension_control.as_ref().unwrap());
            } else {
                let _ = self.proxy.send_event(Action::Cleared(false));
            }
            for view in views {
                let proxy = self.proxy.clone();
                let fallback = self.proxy.clone();
                if windows_ui::clear_data(view, move |success| {
                    let _ = proxy.send_event(Action::Cleared(success));
                })
                .is_err()
                {
                    let _ = fallback.send_event(Action::Cleared(false));
                }
            }
            self.status("Clearing browsing data…");
        }
        Ok(())
    }

    fn change_preference(&mut self, key: &str, value: &Value) -> Result<()> {
        let old = self.data.borrow().prefs;
        let mut prefs = old;
        prefs.update(key, value).ok_or("Invalid preference")?;
        if old == prefs {
            return Ok(());
        }
        if old.ad_blocker != prefs.ad_blocker {
            if let Err(err) = self.set_ad_blocker(prefs.ad_blocker) {
                let _ = self.set_ad_blocker(old.ad_blocker);
                return Err(err);
            }
        }
        if let Err(err) = save_preferences(&self.prefs_path, prefs) {
            if old.ad_blocker != prefs.ad_blocker {
                let _ = self.set_ad_blocker(old.ad_blocker);
            }
            return Err(err);
        }
        self.data.borrow_mut().prefs = prefs;
        self.sync_sidebar()?;
        for tab in &self.tabs {
            match tab.view.url().ok().as_deref().and_then(Page::from_url) {
                Some(Page::Settings) => {
                    let _ = tab
                        .view
                        .evaluate_script(&format!("window.setPreferences?.({})", json!(prefs)));
                }
                Some(page) => {
                    let _ = tab.view.evaluate_script(&format!(
                        "document.body.classList.toggle('minimal', {});",
                        page == Page::Home && !prefs.start_page
                    ));
                }
                None => {}
            }
        }
        if old.ad_blocker != prefs.ad_blocker {
            self.status(
                "Saved. Network blocking changed now; reload pages to update page filters.",
            );
        } else {
            self.status("Saved.");
        }
        Ok(())
    }

    fn set_ad_blocker(&mut self, enabled: bool) -> Result<()> {
        for tab in &mut self.tabs {
            if enabled && tab.blocker.is_none() {
                tab.blocker = Some(windows_ui::add_ad_blocker(&tab.view)?);
            } else if !enabled && let Some(id) = tab.blocker.as_deref() {
                windows_ui::remove_ad_blocker(&tab.view, id)?;
                tab.blocker = None;
            }
            tab.network_blocker.set(enabled);
        }
        Ok(())
    }
}

fn logo_response() -> wry::http::Response<Cow<'static, [u8]>> {
    wry::http::Response::builder()
        .status(200)
        .header("Content-Type", "image/png")
        .header("Cache-Control", "no-store")
        .body(Cow::Borrowed(LOGO))
        .unwrap()
}

fn internal_response(
    status: u16,
    body: Cow<'static, [u8]>,
) -> wry::http::Response<Cow<'static, [u8]>> {
    wry::http::Response::builder()
        .status(status)
        .header("Content-Type", "text/html; charset=utf-8")
        .header("Content-Security-Policy", "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'")
        .header("Cache-Control", "no-store")
        .body(body)
        .unwrap()
}

fn bounds(window: &Window) -> (Rect, Rect, Rect, Rect) {
    let size = window.inner_size();
    let layout = layout::layout(size.width, size.height, window.scale_factor());
    let rect = |bounds: layout::BoxRect| Rect {
        position: PhysicalPosition::new(bounds.x as i32, bounds.y as i32).into(),
        size: PhysicalSize::new(bounds.width, bounds.height).into(),
    };
    (
        rect(layout.rail),
        rect(layout.toolbar),
        rect(layout.content),
        rect(layout.menu),
    )
}

fn save_preferences(path: &Path, prefs: Preferences) -> Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec_pretty(&prefs)?)?;
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err.into());
    }
    Ok(())
}

fn render(page: Page, data: &Data) -> String {
    let theme = "";
    match page {
        Page::Home => include_str!("home.html")
            .replace("{{theme}}", theme)
            .replace(
                "{{home-mode}}",
                if data.prefs.start_page { "" } else { "minimal" },
            ),
        Page::Settings => include_str!("settings.html")
            .replace("{{theme}}", theme)
            .replace("{{preferences}}", &json!(data.prefs).to_string()),
        Page::Downloads => render_downloads(theme, &data.downloads),
        Page::History => render_library(theme, true, &data.history, &[]),
        Page::Bookmarks => render_library(
            theme,
            false,
            &data.saved.bookmarks,
            &data.saved.bookmark_titles,
        ),
    }
}
