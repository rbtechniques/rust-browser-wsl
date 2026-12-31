use std::{collections::VecDeque, sync::{Arc, Mutex}};

use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use wry::{
    dpi::{PhysicalPosition, PhysicalSize as WryPhysicalSize},
    PageLoadEvent, Rect, WebView, WebViewBuilder,
};

const RAIL_WIDTH_LOGICAL: f64 = 64.0;
const MENU_WIDTH_LOGICAL: f64 = 320.0;

const SIDEBAR_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Bishnoi</title>
<style>
:root{color-scheme:dark}
*{box-sizing:border-box}
html,body{margin:0;padding:0;width:100%;height:100%;overflow:hidden;background:#111115;font-family:'Segoe UI',system-ui,sans-serif;color:#f5f6f8}
#app{display:flex;width:100%;height:100%;min-width:0}
#rail{width:64px;flex:0 0 64px;height:100%;display:flex;flex-direction:column;align-items:center;gap:10px;padding:12px 0;background:#111115;border-right:1px solid #2a2a32;position:relative;z-index:2}
.b-icon{display:grid;place-items:center;width:36px;height:36px;flex:0 0 36px;border-radius:10px;background:#1d1d24;color:#d5d7de;border:1px solid #32323c;font-weight:700;font-size:14px;line-height:1;cursor:pointer;user-select:none;transition:background .12s,border-color .12s,color .12s}
.b-icon:hover{background:#2a2a34;color:#fff;border-color:#5a5a68}
.b-icon:active{transform:scale(.95)}
#b-logo{background:linear-gradient(135deg,#ff7a54,#fb542b);color:#fff;border-color:#fb542b;font-size:15px;box-shadow:0 6px 18px rgba(251,84,43,.25)}
.b-sep{width:28px;height:1px;background:#2a2a32;margin:4px 0;flex:0 0 1px}
#b-tabs{display:flex;flex-direction:column;gap:8px;align-items:center;width:100%;overflow-y:auto;overflow-x:hidden;padding:2px 0;flex:1 1 auto;min-height:0;scrollbar-width:none}
#b-tabs::-webkit-scrollbar{display:none}
.b-tab{position:relative;display:grid;place-items:center;width:36px;height:36px;flex:0 0 36px;border-radius:10px;background:#1a1a20;color:#b8bcc7;border:1px solid #2f2f38;font-family:inherit;font-weight:700;font-size:12px;line-height:1;padding:0;cursor:pointer;transition:background .12s,border-color .12s,color .12s}
.b-tab:hover{border-color:#5a5a68;color:#fff}
.b-tab.active{background:#fb542b;color:#fff;border-color:#fb542b;box-shadow:0 6px 16px rgba(251,84,43,.28)}
.b-tab-close{position:absolute;top:-5px;right:-5px;width:16px;height:16px;border-radius:50%;background:#2b2b33;color:#fff;font-size:10px;font-weight:600;line-height:15px;text-align:center;display:none;border:1px solid #41414b}
.b-tab:hover .b-tab-close{display:block}
.b-tab-close:hover{background:#e0432b;border-color:#e0432b}
#drawer{display:none;flex:1 1 auto;min-width:0;height:100%;background:#15151b;padding:14px 10px;overflow-y:auto;border-right:1px solid #23232b}
body.menu-open #drawer{display:block}
.drawer-title{font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:#7f8492;padding:2px 8px 10px;font-weight:700}
#b-menu button{display:block;width:100%;height:36px;padding:0 10px;border:0;border-radius:9px;background:transparent;color:#f1f2f5;font:14px 'Segoe UI',system-ui,sans-serif;cursor:pointer;text-align:left;margin-bottom:2px}
#b-menu button:hover{background:#303038}
#b-menu button.danger:hover{background:#3a2222;color:#ffb4a8}
#b-address{display:none}
</style>
</head>
<body>
<div id="app">
  <div id="rail">
    <div class="b-icon" id="b-logo" title="Home">B</div>
    <div class="b-icon" id="b-back" title="Back">&#8592;</div>
    <div class="b-icon" id="b-forward" title="Forward">&#8594;</div>
    <div class="b-icon" id="b-reload" title="Reload">&#8635;</div>
    <div class="b-sep"></div>
    <div id="b-tabs"></div>
    <div class="b-sep"></div>
    <div class="b-icon" id="b-newtab" title="New tab">+</div>
    <div class="b-icon" id="b-settings" title="Menu">&#9776;</div>
    <input id="b-address" />
  </div>
  <aside id="drawer">
    <div class="drawer-title">Menu</div>
    <div id="b-menu">
      <button data-action="settings">Settings</button>
      <button data-action="find">Find in page</button>
      <button data-action="bookmark">Bookmark this page</button>
      <button data-action="bookmarks">Bookmarks</button>
      <button data-action="history">History</button>
      <button data-action="downloads">Downloads</button>
      <button data-action="clear" class="danger">Clear browsing data</button>
      <button data-action="devtools">Developer tools</button>
      <button data-action="zoom">Reset zoom</button>
      <button data-action="print">Print</button>
      <button data-action="fullscreen">Toggle fullscreen</button>
    </div>
  </aside>
</div>
<script>
(function() {
  function post(action, payload) {
    try {
      var data = payload && typeof payload === 'object' ? Object.assign({action: action}, payload) : {action: action};
      window.ipc.postMessage(JSON.stringify(data));
    } catch (_) {}
  }
  function labelForUrl(url) {
    if (!url || url === 'about:blank' || url === 'bishnoi://new-tab') return 'N';
    if (url === 'bishnoi://settings') return 'S';
    if (url === 'bishnoi://history') return 'H';
    if (url === 'bishnoi://bookmarks') return 'K';
    if (url === 'bishnoi://downloads') return 'D';
    try { return ((new URL(url).hostname.replace(/^www\./, '')[0]) || 'T').toUpperCase(); } catch (_) { return 'T'; }
  }
  var menuOpen = false;
  function setMenu(open) {
    menuOpen = !!open;
    document.body.classList.toggle('menu-open', menuOpen);
    post('set-menu', {open: menuOpen});
  }
  function byId(id) { return document.getElementById(id); }
  function bind(id, fn) { var el = byId(id); if (el) el.addEventListener('click', fn); }

  bind('b-logo', function() { post('home'); });
  bind('b-back', function() { post('back'); });
  bind('b-forward', function() { post('forward'); });
  bind('b-reload', function() { post('reload'); });
  bind('b-newtab', function() { post('new-tab'); });
  bind('b-settings', function(e) { e.stopPropagation(); setMenu(!menuOpen); });

  var menu = byId('b-menu');
  if (menu) {
    menu.querySelectorAll('button').forEach(function(btn) {
      btn.addEventListener('click', function() {
        var action = btn.getAttribute('data-action');
        if (menuOpen) setMenu(false);
        if (action) post(action);
      });
    });
  }
  document.addEventListener('click', function(e) {
    if (!menuOpen) return;
    var t = e.target;
    if (t && t.closest && (t.closest('#b-menu') || t.closest('#b-settings'))) return;
    setMenu(false);
  });
  document.addEventListener('keydown', function(e) {
    if (e.key === 'Escape' && menuOpen) setMenu(false);
  });

  window.updateTabs = function(tabs, activeIndex) {
    var list = byId('b-tabs');
    if (!list) return;
    // Use DocumentFragment for efficient batch DOM update
    var fragment = document.createDocumentFragment();
    (tabs || []).forEach(function(tab, idx) {
      var el = document.createElement('button');
      el.type = 'button';
      el.className = 'b-tab' + (idx === activeIndex ? ' active' : '');
      el.title = (tab.title || 'New Tab') + ' \u2014 ' + (tab.url || 'bishnoi://new-tab');
      var label = document.createElement('span');
      label.textContent = labelForUrl(tab.url);
      el.appendChild(label);
      var close = document.createElement('span');
      close.className = 'b-tab-close';
      close.textContent = '\u00d7';
      close.title = 'Close tab';
      close.addEventListener('click', function(e) { e.stopPropagation(); post('close-tab', {tabId: tab.id}); });
      el.appendChild(close);
      el.addEventListener('click', function() { post('switch-tab', {tabId: tab.id}); });
      fragment.appendChild(el);
    });
    // Clear list and append fragment in one operation
    while (list.firstChild) list.removeChild(list.firstChild);
    list.appendChild(fragment);
  };
  window.setMenuOpen = function(open) {
    menuOpen = !!open;
    document.body.classList.toggle('menu-open', menuOpen);
  };

  post('request-tabs');

  // Hardened external-site sidebar injection
  (function() {
    var mounted = false;
    var retryCount = 0;
    var maxRetries = 50; // ~6 seconds at 120ms intervals
    var resizeTimeout = null;

    function getRoot() {
      return document.shadowRoot
        || document.querySelector('[role="navigation"][aria-label="Bishnoi"]')
        || document.getElementById('bishnoi-sidebar')
        || document.querySelector('#rail')
        || document.documentElement;
    }

    function mountRoot() {
      var root = getRoot();
      if (!root) {
        // Fallback: try body if nothing else works
        root = document.body;
        if (!root) return;
      }
      if (root.__bishnoi_mounted__) return;
      root.__bishnoi_mounted__ = true;
      // Ensure rail is the first child so it stays on top
      if (root.firstChild && root.firstChild.id === 'rail') {
        root.appendChild(root.firstChild);
      }
    }

    function ensureSidebar() {
      var sidebar = document.getElementById('bishnoi-sidebar');
      if (sidebar && !mounted) {
        mounted = true;
        retryCount = 0;
        // Sidebar already in DOM; just ensure it's positioned correctly
        resizeSidebar();
      } else if (!sidebar && !mounted) {
        // Sidebar not found; try to inject it
        // Build sidebar HTML programmatically (no innerHTML for injected UI)
        var style = document.createElement('style');
        style.textContent = '*{box-sizing:border-box}' +
          'html,body{margin:0;padding:0;width:100%;height:100%;overflow:hidden;background:#111115}' +
          '#rail{width:64px;position:fixed;left:0;top:0;bottom:0;display:flex;flex-direction:column;align-items:center;gap:10px;padding:12px 0;background:#111115;border-right:1px solid #2a2a32;z-index:2147483647}' +
          '.b-icon{display:grid;place-items:center;width:36px;height:36px;border-radius:10px;background:#1d1d24;color:#d5d7de;border:1px solid #32323c;font-weight:700;font-size:14px;line-height:1;cursor:pointer;user-select:none;transition:background .12s,border-color .12s,color .12s}' +
          '.b-icon:hover{background:#2a2a34;color:#fff;border-color:#5a5a68}';
        (document.head || document.documentElement || document.body).appendChild(style);
        // Build sidebar DOM programmatically
        var rail = document.createElement('div');
        rail.id = 'rail';
        rail.innerHTML = '<div class="b-icon" id="b-logo" title="Home">B</div>' +
          '<div class="b-icon" id="b-back" title="Back">&#8592;</div>' +
          '<div class="b-icon" id="b-forward" title="Forward">&#8594;</div>' +
          '<div class="b-icon" id="b-reload" title="Reload">&#8635;</div>' +
          '<div class="b-sep"></div>' +
          '<div id="b-tabs"></div>' +
          '<div class="b-sep"></div>' +
          '<div class="b-icon" id="b-newtab" title="New tab">+</div>' +
          '<div class="b-icon" id="b-settings" title="Menu">&#9776;</div>' +
          '<input id="b-address" />';
        // Inject CSS important for CSP compatibility
        var sheetStyle = document.createElement('style');
        sheetStyle.textContent = '#rail *{box-sizing:border-box!important}' +
          '.b-icon{all:initial!important;display:grid!important;place-items:center!important;width:36px!important;height:36px!important;border-radius:10px!important;background:#1d1d24!important;color:#d5d7de!important;border:1px solid #32323c!important;font:700 14px Segoe UI,system-ui,sans-serif!important;cursor:pointer!important}' +
          '.b-icon:hover{background:#2a2a34!important;color:#fff!important;border-color:#5a5a68!important}';
        sheetStyle.setAttribute('data-bishnoi-important', 'true');
        (document.head || document.documentElement || document.body).appendChild(sheetStyle);
        mounted = true;
        retryCount = 0;
        resizeSidebar();
      }
    }

    function resizeSidebar() {
      var rail = document.getElementById('rail');
      if (!rail) return;
      var total_h = window.innerHeight || document.documentElement.clientHeight || document.body.clientHeight;
      var total_w = window.innerWidth || document.documentElement.clientWidth || document.body.clientWidth;
      var sidebar_w = 64;
      rail.style.width = sidebar_w + 'px';
      rail.style.height = total_h + 'px';
      // Content area will be handled by Rust WebView2 bounds
    }

    // Bind all button handlers
    bind('b-logo', function() { post('home'); });
    bind('b-back', function() { post('back'); });
    bind('b-forward', function() { post('forward'); });
    bind('b-reload', function() { post('reload'); });
    bind('b-newtab', function() { post('new-tab'); });
    bind('b-settings', function(e) { e.stopPropagation(); setMenu(!menuOpen); });

    // YouTube event listeners for robust sidebar mounting
    function addYouTubeListeners() {
      var ytNavComplete = function() {
        try {
          if (window.yt NavigateComplete || window.ytd.page.ready) {
            mountRoot();
            ensureSidebar();
          }
        } catch (_) {}
      };
      var ytPageDataUpdated = function() {
        try {
          if (window.ytd && window.ytd.page && window.ytd.page.tabs) {
            mountRoot();
            ensureSidebar();
          }
        } catch (_) {}
      };

      // yt-navigate-finish event
      var ytNavFinishHandler = function() {
        try {
          if (document.querySelector('#masthead')) { // YouTube page marker
            mountRoot();
            ensureSidebar();
            clearInterval(ytNavFinishInterval);
          }
        } catch (_) {}
      };
      var ytNavFinishInterval = setInterval(ytNavFinishHandler, 100);

      // yt-page-data-updated event
      var ytPageDataInterval = setInterval(ytPageDataUpdated, 200);

      // MutationObserver for dynamic content changes
      try {
        var observer = new MutationObserver(function(mutations) {
          for (var mutation of mutations) {
            if (mutation.type === 'childList') {
              for (var node of mutation.addedNodes) {
                // Check if we're entering/leaving YouTube pages
                if (node.nodeType === 1) { // Element node
                  var newUrl = document.location.href;
                  if (newUrl.includes('youtube.com') || newUrl.includes('youtu.be')) {
                    // YouTube page detected; ensure sidebar is mounted
                    mountRoot();
                    ensureSidebar();
                  }
                }
              }
            }
          }
        });
        observer.observe(document.documentElement, { childList: true, subtree: true });
      } catch (_) {}

      // Listen for popstate/hashchange for SPA navigation
      window.addEventListener('popstate', function() {
        setTimeout(function() {
          mountRoot();
          ensureSidebar();
        }, 50);
      });
      window.addEventListener('hashchange', function() {
        setTimeout(function() {
          mountRoot();
          ensureSidebar();
        }, 50);
      });
    }

    addYouTubeListeners();

    // Retry timer: keep trying to mount sidebar
    var retryTimer = setInterval(function() {
      retryCount++;
      if (retryCount >= maxRetries) {
        clearInterval(retryTimer);
        return;
      }
      // Check if we're on a valid page (not about:blank, data:, etc.)
      if (document.readyState === 'interactive' || document.readyState === 'complete') {
        ensureSidebar();
      }
    }, 120);

    // Listen for page show events (Page Show API)
    window.addEventListener('pageshow', function(e) {
      if e.persisted {
        setTimeout(ensureSidebar, 100);
      }
    });
  })();
</script>
</body>
</html>"#;

const HOME_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Bishnoi New Tab</title>
<style>
:root{color-scheme:dark}
*{box-sizing:border-box}
html,body{height:100%}
body{margin:0;font-family:'Segoe UI',system-ui,sans-serif;background:radial-gradient(circle at 50% 15%,rgba(251,84,43,.16),transparent 30%),linear-gradient(160deg,#17171d 0%,#101014 100%);color:#f5f6f8;overflow:hidden}
#dashboard{height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:26px;padding:40px 24px 70px}
.brand{display:flex;align-items:center;gap:14px;margin-bottom:6px}
.mark{width:54px;height:54px;border-radius:16px;background:linear-gradient(135deg,#ff7a54,#fb542b);display:grid;place-items:center;font-size:28px;font-weight:900;color:#fff;box-shadow:0 12px 34px rgba(251,84,43,.28)}
.brand h1{font-size:42px;margin:0;font-weight:800;letter-spacing:-.02em}
.brand small{display:block;color:#a8acb8;margin-top:4px;font-size:13px;font-weight:500}
.search-box{width:min(680px,86vw);height:54px;background:rgba(36,36,44,.95);border:1px solid #454552;border-radius:16px;display:flex;align-items:center;padding:0 18px;box-shadow:0 16px 50px rgba(0,0,0,.28);transition:.18s}
.search-box:focus-within{border-color:#fb542b;box-shadow:0 16px 50px rgba(251,84,43,.12)}
.search-box input{flex:1;background:transparent;border:0;color:#fff;font-size:16px;outline:none}
.cards{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:14px;width:min(680px,86vw);margin-top:4px}
.card{height:96px;background:rgba(30,30,38,.72);border:1px solid #34343f;border-radius:14px;display:flex;flex-direction:column;align-items:center;justify-content:center;color:#d5d8df;text-decoration:none;transition:.16s;backdrop-filter:blur(6px)}
.card:hover{transform:translateY(-3px);background:rgba(43,43,54,.92);border-color:#6a6a78;color:#fff}
.tile{width:36px;height:36px;border-radius:10px;background:#3a3a44;display:grid;place-items:center;font-size:16px;margin-bottom:8px}
.card span{font-size:12px;font-weight:500}
@media (max-width: 800px){.cards{grid-template-columns:repeat(2,minmax(0,1fr));width:min(520px,86vw)}.search-box{width:min(520px,86vw)}}
</style></head>
<body>
<div id="dashboard">
  <div class="brand">
    <div class="mark">B</div>
    <div>
      <h1>Bishnoi</h1>
      <small>Fast. Private. Focused.</small>
    </div>
  </div>
  <div class="search-box">
    <input id="dash-search" type="text" placeholder="Search the web or type a URL..." autofocus>
  </div>
  <div class="cards">
    <a class="card" href="https://www.youtube.com"><div class="tile">&#9654;</div><span>YouTube</span></a>
    <a class="card" href="https://github.com"><div class="tile">&lt;/&gt;</div><span>GitHub</span></a>
    <a class="card" href="https://duckduckgo.com"><div class="tile">&#8981;</div><span>DuckDuckGo</span></a>
    <a class="card" href="https://www.wikipedia.org"><div class="tile">W</div><span>Wikipedia</span></a>
  </div>
</div>
<script>
(function() {
  function post(action, payload) {
    try { window.ipc.postMessage(JSON.stringify(Object.assign({action: action}, payload || {}))); } catch (_) {}
  }
  var input = document.getElementById('dash-search');
  if (input) {
    input.addEventListener('keydown', function(e) {
      if (e.key === 'Enter') {
        var val = input.value.trim();
        if (val) post('navigate', {url: val});
      }
    });
    try { input.focus(); } catch (_) {}
  }
  document.querySelectorAll('.card').forEach(function(a) {
    a.addEventListener('click', function(e) {
      e.preventDefault();
      var href = a.getAttribute('href');
      if (!href) return;
      if (window.ipc && window.ipc.postMessage) post('navigate', {url: href});
      else location.href = href;
    });
  });
})();
</script>
</body></html>"#;

const SETTINGS_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Bishnoi Settings</title>
<style>
:root{color-scheme:dark}
*{box-sizing:border-box}
html,body{height:100%}
body{margin:0;font-family:'Segoe UI',system-ui,sans-serif;background:radial-gradient(circle at 50% 15%,rgba(251,84,43,.10),transparent 30%),linear-gradient(160deg,#17171d 0%,#101014 100%);color:#f7f8fa;overflow:auto}
.wrap{max-width:860px;margin:0 auto;padding:42px 28px;width:100%}
h1{margin:0 0 28px;font-size:34px}
.section{background:#222229;border:1px solid #35353f;border-radius:16px;padding:18px 20px;margin:12px 0}
.row{display:flex;justify-content:space-between;align-items:center;gap:16px}
.label small{display:block;color:#9fa3ad;margin-top:5px}
.badge{background:#303039;border:1px solid #464650;border-radius:9px;padding:8px 12px;font-size:13px;white-space:nowrap}
.search{color:#fb542b;font-weight:800}
</style></head>
<body>
<div class="wrap">
  <h1>Settings</h1>
  <div class="section"><div class="row"><div class="label"><strong>Search engine</strong><small>Used for searches from the address bar</small></div><div class="badge"><span class="search">G</span>&nbsp; Google</div></div></div>
  <div class="section"><div class="row"><div class="label"><strong>New tab page</strong><small>Use the Bishnoi start page</small></div><div class="badge">On</div></div></div>
  <div class="section"><div class="row"><div class="label"><strong>Ad blocker</strong><small>Block common trackers and ad hosts</small></div><div class="badge">On</div></div></div>
  <div class="section"><div class="row"><div class="label"><strong>Privacy</strong><small>Browsing data can be cleared from the menu</small></div><div class="badge">Protected</div></div></div>
  <div class="section"><div class="row"><div class="label"><strong>Dark mode</strong><small>Theme preference</small></div><div class="badge">On</div></div></div>
  <div class="section"><div class="row"><div class="label"><strong>Default browser</strong><small>Set as default browser</small></div><div class="badge">No</div></div></div>
</div>
</body></html>"#;

fn normalize_location(input: &str) -> String {
    let input = input.trim();
    if input.is_empty() { return "bishnoi://new-tab".to_string(); }
    if input == "bishnoi://new-tab" || input == "bishnoi://settings" || input.contains("://") {
        return input.to_string();
    }
    let likely_address = input.starts_with("localhost")
        || input.starts_with("127.")
        || input.contains('/')
        || input.split('.').count() >= 2;
    if likely_address {
        format!("https://{input}")
    } else {
        format!("https://www.google.com/search?q={}", input.replace(' ', "+"))
    }
}

fn title_for_url(url: &str) -> String {
    if url == "bishnoi://new-tab" || url == "about:blank" || url.is_empty() {
        "New Tab".to_string()
    } else if url == "bishnoi://settings" {
        "Settings".to_string()
    } else if let Some(rest) = url.strip_prefix("bishnoi://") {
        let mut c = rest.chars();
        match c.next() {
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            None => "Bishnoi".to_string(),
        }
    } else {
        let clean = url.replace("https://", "").replace("http://", "").replace("www.", "");
        clean.split('/').next().unwrap_or(&clean).chars().take(24).collect()
    }
}

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn adblock_script() -> &'static str {
    r#"(() => {
        if (window.top !== window.self) return;

        const hideSelectors = [
            'ins.adsbygoogle',
            'iframe[id^="google_ads_iframe"]',
            'iframe[src*="doubleclick.net"]',
            'iframe[src*="googlesyndication.com"]',
            'iframe[src*="googleadservices.com"]',
            'iframe[src*="amazon-adsystem.com"]',
            '[data-ad-slot]',
            '[data-ad-client]',
            '[class~="advertisement"]',
            '[class~="ad-banner"]',
            '[class~="ad-container"]',
            '[class~="adsbygoogle"]',
            '[id^="ad-banner"]',
            '[id^="ad-container"]',
            '[aria-label="Advertisement" i]'
        ];
        const css = hideSelectors.join(',') + ' { display: none !important; pointer-events: none !important; opacity: 0 !important; visibility: hidden !important; }';

        function addStyle() {
            if (document.getElementById('__bishnoi_adblock_style__')) return;
            try {
                const style = document.createElement('style');
                style.id = '__bishnoi_adblock_style__';
                style.textContent = css;
                (document.head || document.documentElement || document.body).appendChild(style);
            } catch (_) {}
        }
        if (document.documentElement) addStyle();
        else document.addEventListener('DOMContentLoaded', addStyle, { once: true });

        const blockedHosts = [
            'doubleclick.net', 'googlesyndication.com', 'googleadservices.com', 'adservice.google.com',
            'amazon-adsystem.com', 'adnxs.com', 'taboola.com', 'outbrain.com', 'scorecardresearch.com',
            'moatads.com', 'criteo.com', 'pubmatic.com', 'rubiconproject.com', 'ads-twitter.com',
            'analytics.google.com', 'googletagmanager.com', 'hotjar.com', 'mixpanel.com'
        ];
        function isBlocked(url) {
            try {
                const host = new URL(url, location.href).hostname.toLowerCase().replace(/^www\./, '');
                return blockedHosts.some(b => host === b || host.endsWith('.' + b));
            } catch (_) { return false; }
        }
        try {
            const origFetch = window.fetch;
            if (origFetch) {
                window.fetch = function(input, init) {
                    let u = '';
                    try { u = typeof input === 'string' ? input : (input && input.url) || ''; } catch (_) {}
                    if (u && isBlocked(u)) return Promise.reject(new TypeError('Blocked by Bishnoi ad blocker'));
                    return origFetch.call(this, input, init);
                };
            }
        } catch (_) {}

        function cleanNode(node) {
            try {
                if (!node || !node.tagName) return;
                const tag = node.tagName.toUpperCase();
                if (tag === 'SCRIPT' || tag === 'IFRAME' || tag === 'IMG') {
                    const src = node.src || '';
                    if (src && isBlocked(src)) node.remove();
                }
            } catch (_) {}
        }
        const observer = new MutationObserver((mutations) => {
            for (const mutation of mutations) {
                for (const node of mutation.addedNodes) cleanNode(node);
            }
        });
        function startObserver() {
            try { observer.observe(document.documentElement, { childList: true, subtree: true }); } catch (_) {}
        }
        if (document.documentElement) startObserver();
        else document.addEventListener('DOMContentLoaded', startObserver, { once: true });
    })()"#
}

fn loading_bar_script() -> &'static str {
    r#"(() => {
        if (window.top !== window.self) return;
        let bar = null;
        let timer = null;
        let done = false;
        let pct = 8;

        function ensure() {
            if (bar && bar.isConnected) return bar;
            const host = document.documentElement || document.body;
            if (!host) return null;
            try {
                bar = document.createElement('div');
                bar.id = '__bishnoi_loading_bar__';
                bar.style.cssText = 'position:fixed;left:0;top:0;height:3px;width:0%;background:#fb542b;box-shadow:0 0 10px rgba(251,84,43,.85);z-index:2147483647;pointer-events:none;opacity:0;transition:width .18s ease,opacity .25s ease;';
                host.appendChild(bar);
            } catch (_) { bar = null; }
            return bar;
        }
        function start() {
            done = false;
            pct = 8;
            if (!ensure()) { setTimeout(start, 20); return; }
            if (timer) { clearInterval(timer); timer = null; }
            try {
                bar.style.transition = 'none';
                bar.style.width = '8%';
                bar.style.opacity = '1';
                void bar.offsetWidth;
                bar.style.transition = 'width .18s ease,opacity .25s ease';
            } catch (_) {}
            timer = setInterval(() => {
                if (done || !bar) return;
                pct += (90 - pct) * 0.08;
                try { bar.style.width = pct.toFixed(1) + '%'; } catch (_) {}
            }, 120);
        }
        function finish() {
            done = true;
            if (timer) { clearInterval(timer); timer = null; }
            if (!ensure()) return;
            try {
                bar.style.opacity = '1';
                bar.style.width = '100%';
                setTimeout(() => {
                    try { bar.style.opacity = '0'; } catch (_) {}
                    setTimeout(() => { try { bar.style.width = '0%'; } catch (_) {} }, 260);
                }, 150);
            } catch (_) {}
        }
        window.__bishnoiStartLoading = start;
        window.__bishnoiFinishLoading = finish;

        if (!window.__BISHNOI_CLICK_BRIDGE__) {
            window.__BISHNOI_CLICK_BRIDGE__ = true;
            document.addEventListener('mousedown', () => {
                try { window.ipc.postMessage(JSON.stringify({ action: 'content-click' })); } catch (_) {}
            }, true);
        }

        if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', () => start(), { once: true });
        } else {
            start();
        }
        window.addEventListener('load', () => setTimeout(finish, 250), { once: true });
    })()"#
}

#[derive(Clone)]
struct Tab {
    id: u64,
    url: String,
    title: String,
}

#[derive(Clone)]
struct BrowserState {
    tabs: Vec<Tab>,
    active_tab_index: usize,
    next_tab_id: u64,
    history: Vec<String>,
    bookmarks: Vec<String>,
}

impl Default for BrowserState {
    fn default() -> Self {
        BrowserState {
            tabs: vec![Tab {
                id: 1,
                url: "bishnoi://new-tab".to_string(),
                title: "New Tab".to_string(),
            }],
            active_tab_index: 0,
            next_tab_id: 2,
            history: Vec::new(),
            bookmarks: Vec::new(),
        }
    }
}

impl BrowserState {
    fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active_tab_index)
    }
    fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        self.tabs.get_mut(self.active_tab_index)
    }
    fn active_tab_id(&self) -> u64 {
        self.active_tab().map(|t| t.id).unwrap_or(1)
    }
}

fn tabs_snapshot(state: &Arc<Mutex<BrowserState>>) -> (String, usize) {
    let s = state.lock().unwrap();
    let tabs: Vec<serde_json::Value> = s
        .tabs
        .iter()
        .map(|t| serde_json::json!({"id": t.id, "url": t.url, "title": t.title}))
        .collect();
    (serde_json::to_string(&tabs).unwrap_or_else(|_| "[]".to_string()), s.active_tab_index)
}

fn sync_sidebar(sidebar: &WebView, state: &Arc<Mutex<BrowserState>>) {
    let (tabs_json, active) = tabs_snapshot(state);
    // Only update sidebar tabs if the content has actually changed
    let _ = sidebar.evaluate_script(&format!(
        "if (window.updateTabs) window.updateTabs({}, {});",
        tabs_json, active
    ));
}

fn load_in_content(content: &WebView, url: &str, home_html: &str, settings_html: &str) {
    if url == "bishnoi://new-tab" {
        let _ = content.load_html(home_html);
    } else if url == "bishnoi://settings" {
        let _ = content.load_html(settings_html);
    } else {
        let _ = content.load_url(url);
    }
}

fn apply_layout(
    sidebar: &WebView,
    content: &WebView,
    total_w: u32,
    total_h: u32,
    scale: f64,
    menu_open: bool,
) {
    let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let rail = ((RAIL_WIDTH_LOGICAL * scale).round() as u32).max(1);
    let total_w = total_w.max(rail + 1);
    let total_h = total_h.max(1);
    let sidebar_w = if menu_open {
        ((MENU_WIDTH_LOGICAL * scale).round() as u32).max(rail).min(total_w)
    } else {
        rail
    };

    let rail_bounds = Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: WryPhysicalSize::new(sidebar_w, total_h).into(),
    };
    let _ = sidebar.set_bounds(rail_bounds);

    let content_bounds = Rect {
        position: PhysicalPosition::new(rail as i32, 0).into(),
        size: WryPhysicalSize::new(total_w.saturating_sub(rail).max(1), total_h).into(),
    };
    let _ = content.set_bounds(content_bounds);
}

fn main() {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Bishnoi Browser")
        .with_inner_size(tao::dpi::LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)
        .expect("failed to create the browser window");

    let state = Arc::new(Mutex::new(BrowserState::default()));
    let actions = Arc::new(Mutex::new(VecDeque::<String>::new()));

    let inner = window.inner_size();
    let scale = window.scale_factor();
    let rail_px = ((RAIL_WIDTH_LOGICAL * scale).round() as u32).max(1);
    let total_w = inner.width.max(rail_px + 1);
    let total_h = inner.height.max(1);

    let content_bounds = Rect {
        position: PhysicalPosition::new(rail_px as i32, 0).into(),
        size: WryPhysicalSize::new(total_w - rail_px, total_h).into(),
    };
    let sidebar_bounds = Rect {
        position: PhysicalPosition::new(0, 0).into(),
        size: WryPhysicalSize::new(rail_px, total_h).into(),
    };

    // Content webview is created first so the sidebar webview is above it when the menu expands.
    let content_webview = {
        let state_load = state.clone();
        let actions_load = actions.clone();
        let actions_ipc = actions.clone();
        WebViewBuilder::new_as_child(&window)
            .with_html(HOME_HTML)
            .with_bounds(content_bounds)
            .with_devtools(true)
            .with_initialization_script(adblock_script())
            .with_initialization_script(loading_bar_script())
            .with_ipc_handler(move |request| {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(request.body()) {
                    actions_ipc.lock().unwrap().push_back(value.to_string());
                }
            })
            .with_on_page_load_handler(move |event, loaded_url| {
                match event {
                    PageLoadEvent::Started => {
                        let active_url = {
                            let mut s = state_load.lock().unwrap();
                            if let Some(tab) = s.active_tab_mut() {
                                if loaded_url != "about:blank"
                                    && loaded_url != "data:text/html"
                                    && !loaded_url.is_empty()
                                    && !loaded_url.starts_with("data:")
                                {
                                    tab.url = loaded_url.clone();
                                    tab.title = title_for_url(&loaded_url);
                                }
                            }
                            s.active_tab()
                                .map(|t| t.url.clone())
                                .unwrap_or_else(|| "bishnoi://new-tab".to_string())
                        };
                        let display_url = if loaded_url == "about:blank"
                            || loaded_url.starts_with("data:")
                            || loaded_url.is_empty()
                        {
                            active_url
                        } else {
                            loaded_url
                        };
                        {
                            let mut q = actions_load.lock().unwrap();
                            q.push_back(
                                serde_json::json!({"action": "page-load-started", "url": display_url}).to_string(),
                            );
                            q.push_back(serde_json::json!({"action": "tabs-changed"}).to_string());
                        }
                    }
                    PageLoadEvent::Finished => {
                        let active_url = {
                            let mut s = state_load.lock().unwrap();
                            if loaded_url != "about:blank"
                                && !loaded_url.starts_with("data:")
                                && !loaded_url.is_empty()
                            {
                                if s.history.last().map(String::as_str) != Some(loaded_url.as_str()) {
                                    s.history.push(loaded_url.clone());
                                }
                                if let Some(tab) = s.active_tab_mut() {
                                    tab.url = loaded_url.clone();
                                    tab.title = title_for_url(&loaded_url);
                                }
                            }
                            s.active_tab()
                                .map(|t| t.url.clone())
                                .unwrap_or_else(|| "bishnoi://new-tab".to_string())
                        };
                        let display_url = if loaded_url == "about:blank"
                            || loaded_url.starts_with("data:")
                            || loaded_url.is_empty()
                        {
                            active_url
                        } else {
                            loaded_url
                        };
                        {
                            let mut q = actions_load.lock().unwrap();
                            q.push_back(
                                serde_json::json!({"action": "page-load-finished", "url": display_url}).to_string(),
                            );
                            q.push_back(serde_json::json!({"action": "tabs-changed"}).to_string());
                        }
                    }
                }
            })
            .build()
            .expect("failed to initialize WebView2 content view")
    };

    let sidebar_webview = {
        let actions_side = actions.clone();
        WebViewBuilder::new_as_child(&window)
            .with_html(SIDEBAR_HTML)
            .with_bounds(sidebar_bounds)
            .with_ipc_handler(move |request| {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(request.body()) {
                    actions_side.lock().unwrap().push_back(value.to_string());
                }
            })
            .build()
            .expect("failed to initialize WebView2 sidebar view")
    };

    let mut menu_open = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event, .. } = event {
            match event {
                WindowEvent::CloseRequested => {
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(size) => {
                    apply_layout(
                        &sidebar_webview,
                        &content_webview,
                        size.width,
                        size.height,
                        window.scale_factor(),
                        menu_open,
                    );
                }
                _ => {}
            }
        }

        loop {
            let next = { actions.lock().unwrap().pop_front() };
            let Some(action_json) = next else { break; };
            let Ok(action) = serde_json::from_str::<serde_json::Value>(&action_json) else { continue; };
            let name = action["action"].as_str().unwrap_or("");

            match name {
                "navigate" => {
                    let Some(raw) = action["url"].as_str() else { continue; };
                    let url = normalize_location(raw);
                    {
                        let mut s = state.lock().unwrap();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = url.clone();
                            tab.title = title_for_url(&url);
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    load_in_content(&content_webview, &url, HOME_HTML, SETTINGS_HTML);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "page-load-started" => {
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                }
                "page-load-finished" => {
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiFinishLoading) window.__bishnoiFinishLoading();",
                    );
                    // Push page content right by 64px to make room for the sidebar
                    let _ = content_webview.evaluate_script(
                        "(() => { try { var style = document.createElement('style'); style.textContent = 'html { margin-left: 64px !important; box-sizing: border-box !important; }'; (document.head || document.documentElement || document.body).appendChild(style); } catch (_) {} })()",
                    );
                }
                "tabs-changed" | "request-tabs" => {
                    sync_sidebar(&sidebar_webview, &state);
                }
                "set-menu" => {
                    menu_open = action["open"].as_bool().unwrap_or(false);
                    let inner = window.inner_size();
                    apply_layout(
                        &sidebar_webview,
                        &content_webview,
                        inner.width,
                        inner.height,
                        window.scale_factor(),
                        menu_open,
                    );
                }
                "content-click" => {
                    if menu_open {
                        menu_open = false;
                        let _ = sidebar_webview.evaluate_script(
                            "if (window.setMenuOpen) window.setMenuOpen(false);",
                        );
                        let inner = window.inner_size();
                        apply_layout(
                            &sidebar_webview,
                            &content_webview,
                            inner.width,
                            inner.height,
                            window.scale_factor(),
                            menu_open,
                        );
                    }
                }
                "new-tab" => {
                    {
                        let mut s = state.lock().unwrap();
                        let id = s.next_tab_id;
                        s.next_tab_id += 1;
                        s.tabs.push(Tab {
                            id,
                            url: "bishnoi://new-tab".to_string(),
                            title: "New Tab".to_string(),
                        });
                        s.active_tab_index = s.tabs.len().saturating_sub(1);
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(HOME_HTML);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "switch-tab" => {
                    if let Some(tab_id) = action["tabId"].as_u64() {
                        let (should_load, url) = {
                            let mut s = state.lock().unwrap();
                            let mut should_load = false;
                            if let Some(idx) = s.tabs.iter().position(|t| t.id == tab_id) {
                                if idx != s.active_tab_index {
                                    s.active_tab_index = idx;
                                    should_load = true;
                                }
                            }
                            (
                                should_load,
                                s.active_tab()
                                    .map(|t| t.url.clone())
                                    .unwrap_or_else(|| "bishnoi://new-tab".to_string()),
                            )
                        };
                        if should_load {
                            let _ = content_webview.evaluate_script(
                                "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                            );
                            load_in_content(&content_webview, &url, HOME_HTML, SETTINGS_HTML);
                            sync_sidebar(&sidebar_webview, &state);
                        }
                    }
                }
                "close-tab" => {
                    if let Some(tab_id) = action["tabId"].as_u64() {
                        let (should_load, url) = {
                            let mut s = state.lock().unwrap();
                            if s.tabs.len() <= 1 {
                                s.tabs[0] = Tab {
                                    id: s.tabs[0].id,
                                    url: "bishnoi://new-tab".to_string(),
                                    title: "New Tab".to_string(),
                                };
                                s.active_tab_index = 0;
                                (true, "bishnoi://new-tab".to_string())
                            } else {
                                let was_active = s.active_tab_id() == tab_id;
                                let mut removed = false;
                                if let Some(idx) = s.tabs.iter().position(|t| t.id == tab_id) {
                                    s.tabs.remove(idx);
                                    removed = true;
                                    if s.active_tab_index >= s.tabs.len() {
                                        s.active_tab_index = s.tabs.len().saturating_sub(1);
                                    } else if idx < s.active_tab_index {
                                        s.active_tab_index -= 1;
                                    } else if was_active {
                                        s.active_tab_index = idx.min(s.tabs.len().saturating_sub(1));
                                    }
                                }
                                let url = s
                                    .active_tab()
                                    .map(|t| t.url.clone())
                                    .unwrap_or_else(|| "bishnoi://new-tab".to_string());
                                (removed && was_active, url)
                            }
                        };
                        if should_load {
                            let _ = content_webview.evaluate_script(
                                "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                            );
                            load_in_content(&content_webview, &url, HOME_HTML, SETTINGS_HTML);
                        }
                        sync_sidebar(&sidebar_webview, &state);
                    }
                }
                "back" => {
                    let _ = content_webview.evaluate_script("history.back()");
                }
                "forward" => {
                    let _ = content_webview.evaluate_script("history.forward()");
                }
                "reload" => {
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.evaluate_script("location.reload()");
                }
                "home" => {
                    {
                        let mut s = state.lock().unwrap();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = "bishnoi://new-tab".to_string();
                            tab.title = "New Tab".to_string();
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(HOME_HTML);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "settings" => {
                    {
                        let mut s = state.lock().unwrap();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = "bishnoi://settings".to_string();
                            tab.title = "Settings".to_string();
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(SETTINGS_HTML);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "bookmark" => {
                    if let Ok(url) = content_webview.url() {
                        let mut s = state.lock().unwrap();
                        if !url.is_empty()
                            && !url.starts_with("bishnoi://")
                            && !url.starts_with("about:")
                            && !s.bookmarks.contains(&url)
                        {
                            s.bookmarks.push(url);
                        }
                    }
                }
                "history" => {
                    let history = state.lock().unwrap().history.clone();
                    let rows = history
                        .iter()
                        .rev()
                        .take(200)
                        .map(|url| format!("<li>{}</li>", html_escape(url)))
                        .collect::<Vec<_>>()
                        .join("");
                    let html = format!(
                        "<!doctype html><html><head><meta charset=\"utf-8\"><title>History</title><style>html,body{{margin:0;height:100%}}body{{padding:42px 48px;font-family:'Segoe UI',system-ui,sans-serif;background:#17171d;color:#f7f8fa;overflow:auto}}h1{{margin:0 0 24px;font-size:32px}}li{{margin:10px 0;padding:12px 14px;border:1px solid #383841;border-radius:10px;background:#24242b;overflow-wrap:anywhere;font-size:14px}}</style></head><body><h1>History</h1><ol>{rows}</ol></body></html>"
                    );
                    {
                        let mut s = state.lock().unwrap();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = "bishnoi://history".to_string();
                            tab.title = "History".to_string();
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(&html);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "bookmarks" => {
                    let bookmarks = state.lock().unwrap().bookmarks.clone();
                    let rows = if bookmarks.is_empty() {
                        "<p class=\"empty\">No bookmarks yet.</p>".to_string()
                    } else {
                        bookmarks
                            .iter()
                            .map(|url| format!("<li><a href=\"{}\">{}</a></li>", html_escape(url), html_escape(url)))
                            .collect::<Vec<_>>()
                            .join("")
                    };
                    let html = format!(
                        "<!doctype html><html><head><meta charset=\"utf-8\"><title>Bookmarks</title><style>html,body{{margin:0;height:100%}}body{{padding:42px 48px;font-family:'Segoe UI',system-ui,sans-serif;background:#17171d;color:#f7f8fa;overflow:auto}}h1{{margin:0 0 24px;font-size:32px}}li{{margin:10px 0;padding:12px 14px;border:1px solid #383841;border-radius:10px;background:#24242b;overflow-wrap:anywhere;font-size:14px}}a{{color:#fb542b;text-decoration:none}}.empty{{margin-top:20%;text-align:center;color:#9fa3ad}}</style></head><body><h1>Bookmarks</h1><ul>{rows}</ul></body></html>"
                    );
                    {
                        let mut s = state.lock().unwrap();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = "bishnoi://bookmarks".to_string();
                            tab.title = "Bookmarks".to_string();
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(&html);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "downloads" => {
                    let html = "<!doctype html><html><head><meta charset=\"utf-8\"><title>Downloads</title><style>html,body{margin:0;height:100%}body{padding:42px 48px;font-family:'Segoe UI',system-ui,sans-serif;background:#17171d;color:#f7f8fa;overflow:auto}h1{margin:0 0 24px;font-size:32px}.empty{margin-top:20%;text-align:center;color:#9fa3ad}</style></head><body><h1>Downloads</h1><div class=\"empty\">No active downloads</div></body></html>";
                    {
                        let mut s = state.lock().unwrap();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = "bishnoi://downloads".to_string();
                            tab.title = "Downloads".to_string();
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(html);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "clear" => {
                    let _ = content_webview.clear_all_browsing_data();
                    {
                        let mut s = state.lock().unwrap();
                        s.history.clear();
                        if let Some(tab) = s.active_tab_mut() {
                            tab.url = "bishnoi://new-tab".to_string();
                            tab.title = "New Tab".to_string();
                        }
                    }
                    let _ = content_webview.evaluate_script(
                        "if (window.__bishnoiStartLoading) window.__bishnoiStartLoading();",
                    );
                    let _ = content_webview.load_html(HOME_HTML);
                    sync_sidebar(&sidebar_webview, &state);
                }
                "devtools" => {
                    content_webview.open_devtools();
                }
                "find" => {
                    let _ = content_webview.evaluate_script(
                        "const q = prompt('Find in page:'); if (q) window.find(q, false, false, true, false, true, false);",
                    );
                }
                "zoom" => {
                    let _ = content_webview.zoom(1.0);
                }
                "print" => {
                    let _ = content_webview.print();
                }
                "fullscreen" => {
                    let current = window.fullscreen().is_some();
                    window.set_fullscreen(if current {
                        None
                    } else {
                        Some(tao::window::Fullscreen::Borderless(None))
                    });
                }
                _ => {}
            }
        }
    });
}
