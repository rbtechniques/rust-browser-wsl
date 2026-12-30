use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{PageLoadEvent, WebViewBuilder};

const HOME_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Bishnoi New Tab</title>
<style>
:root{color-scheme:dark}*{box-sizing:border-box}body{margin:54px 0 0;font-family:Segoe UI,system-ui,sans-serif;color:#f7f8fa;background:radial-gradient(circle at 50% 20%,rgba(251,84,43,.10),transparent 28%),linear-gradient(145deg,#17171d,#0e0e12);min-height:calc(100vh - 54px);display:grid;place-items:center}main{width:min(760px,86vw);text-align:center}.brand{display:flex;align-items:center;justify-content:center;gap:12px;margin-bottom:28px}.mark{width:54px;height:54px;border-radius:16px;background:linear-gradient(135deg,#ff7652,#fb542b);display:grid;place-items:center;font-size:29px;font-weight:900;box-shadow:0 12px 34px rgba(251,84,43,.22)}h1{font-size:43px;line-height:1;margin:0}.brand small{display:block;color:#aaaeba;margin-top:7px;font-size:13px}form{height:54px;display:flex;align-items:center;background:rgba(35,35,43,.96);border:1px solid #41414b;border-radius:15px;padding:6px 7px 6px 16px;box-shadow:0 14px 45px rgba(0,0,0,.25)}input{flex:1;border:0;background:transparent;color:#fff;font-size:16px;outline:none}button{height:40px;border:0;border-radius:11px;padding:0 16px;background:#fb542b;color:white;font-weight:750;cursor:pointer}.cards{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin-top:24px}.card{height:92px;border:1px solid #34343d;border-radius:14px;background:rgba(30,30,37,.75);display:flex;flex-direction:column;align-items:center;justify-content:center;color:#cdd0d8;text-decoration:none;transition:.16s}.card:hover{transform:translateY(-3px);border-color:#6b6b78;background:#292930}.tile{width:38px;height:38px;border-radius:10px;background:#383842;display:grid;place-items:center;margin-bottom:8px;font-size:18px}.card span{font-size:12px}
</style></head>
<body><main>
<div class="brand"><div class="mark">B</div><div style="text-align:left"><h1>Bishnoi</h1><small>Fast &amp; private</small></div></div>
<form action="https://www.google.com/search" method="get"><input name="q" autofocus placeholder="Search the web or enter address"><button>Search</button></form>
<div class="cards">
<a class="card" href="https://duckduckgo.com"><div class="tile">&#8981;</div><span>Search</span></a>
<a class="card" href="https://www.youtube.com"><div class="tile">&#9654;</div><span>YouTube</span></a>
<a class="card" href="https://github.com"><div class="tile">&lt;/&gt;</div><span>GitHub</span></a>
<a class="card" href="https://www.wikipedia.org"><div class="tile">W</div><span>Wikipedia</span></a>
</div></main></body></html>"#;

const SETTINGS_HTML: &str = r#"<!doctype html><html><head><meta charset="utf-8"><title>Bishnoi Settings</title><style>:root{color-scheme:dark}*{box-sizing:border-box}body{margin:54px 0 0;font-family:Segoe UI,system-ui,sans-serif;background:#17171d;color:#f7f8fa}.wrap{max-width:760px;margin:0 auto;padding:48px 28px}h1{margin:0 0 28px;font-size:32px}.section{background:#222229;border:1px solid #35353f;border-radius:16px;padding:18px 20px;margin:12px 0}.row{display:flex;justify-content:space-between;align-items:center}.label small{display:block;color:#9fa3ad;margin-top:5px}.badge{background:#303039;border:1px solid #464650;border-radius:9px;padding:8px 12px;font-size:13px}.search{color:#fb542b;font-weight:800}</style></head><body><div class="wrap"><h1>Settings</h1><div class="section"><div class="row"><div class="label"><strong>Search engine</strong><small>Used for searches from the address bar</small></div><div class="badge"><span class="search">G</span>&nbsp; Google</div></div></div><div class="section"><div class="row"><div class="label"><strong>New tab page</strong><small>Use the Bishnoi start page</small></div><div class="badge">On</div></div></div><div class="section"><div class="row"><div class="label"><strong>Ad blocker</strong><small>Block common trackers and ad hosts</small></div><div class="badge">On</div></div></div><div class="section"><div class="row"><div class="label"><strong>Privacy</strong><small>Browsing data can be cleared from the menu</small></div><div class="badge">Protected</div></div></div></div></body></html>"#;

#[derive(Default)]
struct BrowserState {
    history: Vec<String>,
    bookmarks: Vec<String>,
}

fn normalize_location(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() {
        return "bishnoi://new-tab".to_string();
    }
    if input == "bishnoi://new-tab" || input.contains("://") {
        return input.to_string();
    }
    let likely_address =
        input.starts_with("localhost") || input.starts_with("127.") || input.contains('/') || input.split('.').count() >= 2;
    if likely_address {
        format!("https://{input}")
    } else {
        format!("https://www.google.com/search?q={}", input.replace(' ', "+"))
    }
}

fn adblock_script() -> &'static str {
    r#"(() => {
const style = document.createElement('style');
style.textContent = "[id*='ad' i],[class*='ad' i],[id*='sponsored' i],[class*='sponsored' i],[class*='advert' i]{display:none!important}";
document.documentElement.appendChild(style);
const blocked = ['doubleclick.net','googlesyndication.com','googleadservices.com','adservice.google.com','amazon-adsystem.com','adnxs.com','taboola.com','outbrain.com','scorecardresearch.com','moatads.com','criteo.com','pubmatic.com','rubiconproject.com'];
const isBlocked = (url) => { try { const host=new URL(url,location.href).hostname.replace(/^www\./,''); return blocked.some((b)=>host===b||host.endsWith('.'+b)); } catch(_) { return false; } };
if(window.fetch){const originalFetch=window.fetch;window.fetch=function(input,init){const url=typeof input==='string'?input:(input&&input.url);if(url&&isBlocked(url))return Promise.reject(new Error('Blocked by Bishnoi'));return originalFetch.apply(this,arguments);};}
})()"#
}

fn toolbar_script() -> String {
    format!(
        r#"(() => {{
if(document.getElementById('bishnoi-toolbar')) return;
document.documentElement.style.paddingTop='54px';
const toolbar=document.createElement('div');
toolbar.id='bishnoi-toolbar';
toolbar.innerHTML=`
<style>
#bishnoi-toolbar{{all:initial;position:fixed;z-index:2147483647;left:0;top:0;width:100%;height:54px;display:flex;align-items:center;gap:7px;padding:8px 10px;background:#17171d!important;border-bottom:1px solid #303039;font-family:Segoe UI,system-ui,sans-serif}}
#bishnoi-toolbar button{{all:initial;box-sizing:border-box;width:38px;height:38px;display:grid;place-items:center;border-radius:10px;background:transparent!important;color:#d4d6de!important;font-family:Segoe UI,system-ui,sans-serif;font-size:17px;cursor:pointer;text-align:center}}
#bishnoi-toolbar button:hover{{background:#303038!important;color:#fff!important}}
#bishnoi-address{{all:initial;box-sizing:border-box;flex:1;height:38px;border:1px solid #3a3a44;border-radius:12px;padding:0 14px;background:#24242b!important;color:#fff!important;font-family:Segoe UI,system-ui,sans-serif;font-size:15px;outline:none}}
#bishnoi-address:focus{{border-color:#fb542b}}
#bishnoi-menu{{display:none;position:fixed;z-index:2147483647;right:10px;top:50px;width:250px;background:#202027;border:1px solid #41414b;border-radius:14px;padding:8px;box-shadow:0 14px 38px rgba(0,0,0,.45)}}
#bishnoi-menu button{{all:initial;box-sizing:border-box;display:block;width:100%;height:38px;padding:0 10px;border-radius:9px;color:#f1f2f5!important;font-family:Segoe UI,system-ui,sans-serif;font-size:14px;cursor:pointer}}
#bishnoi-menu button:hover{{background:#303038!important}}
</style>
<button id="bishnoi-back" title="Back">&#8592;</button><button id="bishnoi-forward" title="Forward">&#8594;</button><button id="bishnoi-reload" title="Reload">&#8635;</button><button id="bishnoi-home" title="New tab">H</button><input id="bishnoi-address" autocomplete="off"><button id="bishnoi-settings" title="Menu">&#9776;</button>
<div id="bishnoi-menu"><button data-action="new-tab">New tab</button><button data-action="settings">Settings</button><button data-action="find">Find in page</button><button data-action="bookmark">Bookmark this page</button><button data-action="history">History</button><button data-action="downloads">Downloads</button><button data-action="clear">Clear browsing data</button><button data-action="devtools">Developer tools</button><button data-action="zoom">Reset zoom</button><button data-action="print">Print</button><button data-action="fullscreen">Toggle fullscreen</button></div>`;
document.documentElement.appendChild(toolbar);
const address=document.getElementById('bishnoi-address');
address.value=location.href==='about:blank'?'bishnoi://new-tab':location.href;
const post=(action,url)=>window.ipc.postMessage(JSON.stringify(url?{{action,url}}:{{action}}));
document.getElementById('bishnoi-back').onclick=()=>post('back');
document.getElementById('bishnoi-forward').onclick=()=>post('forward');
document.getElementById('bishnoi-reload').onclick=()=>post('reload');
document.getElementById('bishnoi-home').onclick=()=>post('home');
document.getElementById('bishnoi-settings').onclick=()=>{{const m=document.getElementById('bishnoi-menu');m.style.display=m.style.display==='block'?'none':'block';}};
address.addEventListener('keydown',(event)=>{{if(event.key==='Enter'){{event.preventDefault();post('navigate',address.value);}}}});
document.querySelectorAll('#bishnoi-menu button').forEach((button)=>button.addEventListener('click',()=>post(button.dataset.action)));
document.addEventListener('click',(event)=>{{const link=event.target.closest&&event.target.closest('a[href]');if(link&&link.href&&!link.download&&link.protocol!== 'bishnoi:'){{const target=new URL(link.href,location.href);if(target.hash===location.hash||target.origin!==location.origin||target.protocol.startsWith('http')){{event.preventDefault();post('navigate',target.href);}}}}}});
window.addEventListener('message',()=>{{
 const el=document.getElementById('bishnoi-address');if(el)el.value=location.href;
}});
document.getElementById('bishnoi-menu').addEventListener('mouseleave',()=>document.getElementById('bishnoi-menu').style.display='none');
setTimeout(()=>{{address.value=location.href==='about:blank'?'bishnoi://new-tab':location.href;}},100);
}})()
"#
    )
}

fn main() {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Bishnoi Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)
        .expect("failed to create the browser window");

    let actions = Arc::new(Mutex::new(VecDeque::<String>::new()));
    let state = Arc::new(Mutex::new(BrowserState::default()));
    let actions_for_ipc = actions.clone();
    let zoom = Arc::new(Mutex::new(1.0));

    let webview = WebViewBuilder::new(&window)
        .with_html(HOME_HTML)
        .with_devtools(true)
        .with_initialization_script(adblock_script())
        .with_initialization_script(&toolbar_script())
        .with_ipc_handler(move |request| {
            if let Ok(action) = serde_json::from_slice::<serde_json::Value>(request.body().as_bytes()) {
                actions_for_ipc.lock().unwrap().push_back(action.to_string());
            }
        })
        .with_on_page_load_handler({
            let state = state.clone();
            move |event, loaded_url| {
                if matches!(event, PageLoadEvent::Finished) && loaded_url != "about:blank" {
                    let mut state = state.lock().unwrap();
                    if state.history.last().map(String::as_str) != Some(loaded_url.as_str()) {
                        state.history.push(loaded_url);
                    }
                }
            }
        })
        .build()
        .expect("failed to initialize WebView2");

    let fullscreen = Arc::new(Mutex::new(false));
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
        }

        while let Some(action_json) = actions.lock().unwrap().pop_front() {
            if let Ok(action) = serde_json::from_str::<serde_json::Value>(&action_json) {
                let name = action["action"].as_str().unwrap_or("");
                match name {
                    "navigate" => {
                        if let Some(url) = action["url"].as_str() {
                            let url = normalize_location(url);
                            if url == "bishnoi://new-tab" {
                                let _ = webview.load_html(HOME_HTML);
                            } else {
                                let _ = webview.load_url(&url);
                            }
                        }
                    }
                    "back" => { let _ = webview.evaluate_script("history.back()"); }
                    "forward" => { let _ = webview.evaluate_script("history.forward()"); }
                    "reload" => { let _ = webview.evaluate_script("location.reload()"); }
                    "home" | "new-tab" => { let _ = webview.load_html(HOME_HTML); }
                    "settings" => { let _ = webview.load_html(SETTINGS_HTML); }
                    "bookmark" => {
                        if let Ok(url) = webview.url() {
                            let mut state = state.lock().unwrap();
                            if url != "bishnoi://new-tab" && !state.bookmarks.contains(&url) {
                                state.bookmarks.push(url);
                            }
                        }
                    }
                    "history" => {
                        let history = state.lock().unwrap().history.clone();
                        let rows = history.iter().rev().take(100).map(|url| format!("<li>{}</li>", url)).collect::<Vec<_>>().join("");
                        let html = format!("<html><head><meta charset=\"utf-8\"><title>History</title><style>body{{margin:54px 0 0;padding:40px;font-family:Segoe UI,system-ui;background:#17171d;color:#f7f8fa}}li{{margin:10px 0;padding:12px;border:1px solid #383841;border-radius:10px;background:#24242b;overflow-wrap:anywhere}}</style></head><body><h1>History</h1><ol>{rows}</ol></body></html>");
                        let _ = webview.load_html(&html);
                    }
                    "downloads" => {
                        let html = "<html><head><meta charset=\"utf-8\"><title>Downloads</title><style>body{margin:54px 0 0;padding:40px;font-family:Segoe UI,system-ui;background:#17171d;color:#f7f8fa}.empty{margin-top:20%;text-align:center;color:#9fa3ad}</style></head><body><h1>Downloads</h1><div class=\"empty\">No downloads yet</div></body></html>";
                        let _ = webview.load_html(html);
                    }
                    "clear" => {
                        let _ = webview.clear_all_browsing_data();
                        state.lock().unwrap().history.clear();
                        let _ = webview.load_html(HOME_HTML);
                    }
                    "devtools" => webview.open_devtools(),
                    "print" => { let _ = webview.print(); }
                    "zoom" => {
                        *zoom.lock().unwrap() = 1.0;
                        let _ = webview.zoom(1.0);
                    }
                    "find" => {
                        let _ = webview.evaluate_script("const q=prompt('Find in page');if(q)window.find(q,false,false,true,false,true,false)");
                    }
                    "fullscreen" => {
                        let mut fullscreen = fullscreen.lock().unwrap();
                        *fullscreen = !*fullscreen;
                        window.set_fullscreen(if *fullscreen { Some(tao::window::Fullscreen::Borderless(None)) } else { None });
                    }
                    _ => {}
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::normalize_location;

    #[test]
    fn normalizes_searches_and_addresses() {
        assert_eq!(normalize_location(""), "bishnoi://new-tab");
        assert_eq!(normalize_location("rust browser"), "https://www.google.com/search?q=rust+browser");
        assert_eq!(normalize_location("example.com"), "https://example.com");
        assert_eq!(normalize_location("https://example.com"), "https://example.com");
    }
}
