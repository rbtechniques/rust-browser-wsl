use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::WebViewBuilder;

const SHELL_HTML: &str = r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <style>
    * { box-sizing: border-box; }
    html, body { width: 100%; height: 100%; margin: 0; overflow: hidden; }
    body { display: grid; grid-template-rows: 54px 1fr; background: #17171d; color: #f7f8fa; font-family: Segoe UI, system-ui, sans-serif; }
    .toolbar { display: flex; align-items: center; gap: 7px; padding: 8px 10px; background: #17171d; border-bottom: 1px solid #303039; }
    button { width: 38px; height: 38px; border: 0; border-radius: 10px; background: transparent; color: #d4d6de; font-size: 17px; cursor: pointer; }
    button:hover { background: #303038; color: white; }
    form { flex: 1; display: flex; }
    input { width: 100%; height: 38px; border: 1px solid #3a3a44; border-radius: 12px; padding: 0 14px; background: #24242b; color: white; outline: none; font-size: 15px; }
    input:focus { border-color: #fb542b; }
    iframe { width: 100%; height: 100%; border: 0; background: white; }
  </style>
</head>
<body>
  <div class="toolbar">
    <button id="back" title="Back" aria-label="Back">&#x2190;</button>
    <button id="forward" title="Forward" aria-label="Forward">&#x2192;</button>
    <button id="reload" title="Reload" aria-label="Reload">&#x21bb;</button>
    <button id="home" title="New tab" aria-label="New tab">H</button>
    <form id="address-form"><input id="address" value="bishnoi://new-tab" placeholder="Search or enter address" autocomplete="off"></form>
  </div>
  <iframe id="page" title="Web page"></iframe>
  <script>
    const page = document.getElementById('page');
    const address = document.getElementById('address');
    const homeHtml = `<!doctype html><html><head><meta charset="utf-8"><title>Bishnoi New Tab</title><style>*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;place-items:center;background:linear-gradient(145deg,#17171d,#0e0e12);color:#f7f8fa;font-family:Segoe UI,system-ui,sans-serif}main{width:min(760px,86vw);text-align:center}.brand{display:flex;align-items:center;justify-content:center;gap:12px;margin-bottom:28px}.mark{width:54px;height:54px;border-radius:16px;background:#fb542b;display:grid;place-items:center;font-size:29px;font-weight:900}h1{font-size:43px;margin:0}small{color:#aaaeba}form{height:54px;display:flex;gap:8px;margin-top:24px;background:#23232b;border:1px solid #41414b;border-radius:15px;padding:6px}input{flex:1;border:0;background:transparent;color:white;font-size:16px;outline:none;padding:0 10px}button{border:0;border-radius:11px;padding:0 18px;background:#fb542b;color:white;font-weight:700}.cards{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin-top:24px}.card{height:92px;border:1px solid #34343d;border-radius:14px;background:#1e1e25;display:flex;flex-direction:column;align-items:center;justify-content:center;color:#cdd0d8;text-decoration:none}</style></head><body><main><div class="brand"><div class="mark">B</div><div style="text-align:left"><h1>Bishnoi</h1><small>Fast &amp; private</small></div></div><form action="https://www.google.com/search"><input name="q" placeholder="Search the web or enter address"><button>Search</button></form><div class="cards"><a class="card" href="https://duckduckgo.com">Search</a><a class="card" href="https://www.youtube.com">YouTube</a><a class="card" href="https://github.com">GitHub</a><a class="card" href="https://www.wikipedia.org">Wikipedia</a></div></main></body></html>`;

    function showHome() {
      address.value = 'bishnoi://new-tab';
      page.removeAttribute('src');
      page.setAttribute('srcdoc', homeHtml);
    }

    function normalize(input) {
      input = input.trim();
      if (!input) return 'bishnoi://new-tab';
      if (input === 'bishnoi://new-tab') return input;
      if (input.includes('://')) return input;
      const likelyAddress = input.startsWith('localhost') || input.startsWith('127.') || input.includes('/') || input.split('.').length >= 2;
      return likelyAddress ? 'https://' + input : 'https://www.google.com/search?q=' + encodeURIComponent(input).replace(/%20/g, '+');
    }

    document.getElementById('address-form').addEventListener('submit', (event) => {
      event.preventDefault();
      const location = normalize(address.value);
      address.value = location;
      if (location === 'bishnoi://new-tab') showHome();
      else page.setAttribute('src', location);
    });
    document.getElementById('back').addEventListener('click', () => { try { page.contentWindow.history.back(); } catch (_) {} });
    document.getElementById('forward').addEventListener('click', () => { try { page.contentWindow.history.forward(); } catch (_) {} });
    document.getElementById('reload').addEventListener('click', () => { try { page.contentWindow.location.reload(); } catch (_) {} });
    document.getElementById('home').addEventListener('click', showHome);
    page.addEventListener('load', () => {
      try { if (page.contentWindow.location.href !== 'about:blank') address.value = page.contentWindow.location.href; } catch (_) {}
    });
    showHome();
  </script>
</body>
</html>"#;

fn main() {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Bishnoi Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)
        .expect("failed to create the browser window");

    let webview = WebViewBuilder::new(&window)
        .with_html(SHELL_HTML)
        .with_devtools(true)
        .build()
        .expect("failed to initialize WebView2");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
        let _ = &webview;
    });
}
