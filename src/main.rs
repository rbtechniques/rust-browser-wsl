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
<html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Bishnoi New Tab</title>
<style>
:root{color-scheme:dark}*{box-sizing:border-box}body{margin:54px 0 0;font:14px Segoe UI,system-ui,sans-serif;color:#fff;height:calc(100vh - 54px);overflow:hidden;background:radial-gradient(ellipse at 50% 49%,#ff8050 0,#b94832 28%,#38212e 62%,#161419 100%)}main{height:100%;position:relative;background:linear-gradient(0deg,rgba(12,9,15,.5),rgba(10,10,15,.1))}.tiles{display:flex;justify-content:center;gap:14px;padding-top:28px}.card{width:47px;text-align:center;color:#eee;text-decoration:none;font-size:11px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.tile{height:48px;width:48px;border-radius:14px;background:#a99c99;display:grid;place-items:center;margin-bottom:8px;font-size:24px;color:#ff1742}.search{position:absolute;top:145px;left:50%;transform:translateX(-50%);width:min(352px,80vw);height:42px;border-radius:11px;background:#171717;display:flex;align-items:center;padding:0 14px;box-shadow:0 8px 25px #0005}.search b{color:#ff623e;margin-right:13px}.search input{border:0;outline:0;background:none;color:#fff;flex:1;font-size:12px}.gear{position:absolute;right:25px;top:25px;cursor:pointer;color:#ddd}.sponsor{position:absolute;left:10%;bottom:13px;width:160px;text-align:center;font-size:11px;text-shadow:0 1px 4px #000}.sponsor button{border:0;border-radius:20px;background:white;color:#111;padding:8px 32px;margin-top:8px;font-weight:bold}.stats{position:absolute;bottom:12px;left:50%;transform:translateX(-50%);width:min(434px,90vw);height:108px;background:#111012eF;border-radius:14px;display:flex;justify-content:space-around;align-items:center}.stat small{display:block;font-size:10px;color:#ccc;margin-bottom:20px}.stat strong{font-size:17px}.stat span{display:block;font-size:10px;margin-top:3px}.settings{display:none;position:absolute;right:18px;top:50px;background:#1d1d1d;padding:14px 18px;border-radius:8px;box-shadow:0 8px 24px #0008}.dots{text-align:center;color:white;margin-top:14px}
</style></head><body><main><div class="gear" id="gear">?</div><div class="settings" id="settings">Customize new tab<br><small>Shortcuts - Background - Search</small></div><div class="tiles"><a class="card" href="https://youtube.com"><div class="tile">?</div>YouTube</a><a class="card" href="https://deta.space"><div class="tile">?</div>Deta</a><a class="card" href="https://hdhub4u.com"><div class="tile">HD</div>HDHub4u</a><a class="card" href="https://github.com"><div class="tile">?</div>Feed</a><a class="card" href="https://spotify.com"><div class="tile">?</div>Spotify</a><a class="card" href="https://web.whatsapp.com"><div class="tile">5</div>WhatsApp</a><a class="card" href="https://bollyflix.foo"><div class="tile">b</div>Bollyflix</a></div><div class="dots">? ?</div><form class="search" action="https://www.google.com/search"><b>?</b><input name="q" placeholder="Ask anything, find anything..."></form><div class="sponsor"><div style="font-size:26px">?</div><b>The Brave Technologist<br>Podcast: Episode 151</b><br>AI Lets Anyone Code. So<br>What Makes Developers<br>Different?<br><button type="button">Listen Now</button><p>Sponsored</p></div><section class="stats"><div class="stat"><small>STATS</small><strong style="color:#ff7049">70,820</strong><span>Trackers &amp; ads blocked</span></div><div class="stat"><strong>1.09 GB</strong><span>Bandwidth saved</span></div><div class="stat"><strong>60 Minutes</strong><span>Time saved</span></div></section></main><script>document.getElementById('gear').onclick=()=>{let s=document.getElementById('settings');s.style.display=s.style.display==='block'?'none':'block'}</script></body></html>"#;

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
