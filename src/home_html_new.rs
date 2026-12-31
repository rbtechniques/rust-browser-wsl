const HOME_HTML: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
:root{--sidebar-width:54px; --toolbar-height:84px; color-scheme:dark}
body{margin:0; padding:0; font-family:Segoe UI,system-ui,sans-serif; background:radial-gradient(circle at 50% 20%,rgba(251,84,43,.12),transparent 35%),linear-gradient(145deg,#17171d,#0e0e12); height:100vh; display:flex; overflow:hidden}
#sidebar{width:var(--sidebar-width); background:#121216; display:flex; flex-direction:column; align-items:center; padding:12px 0; gap:16px; border-right:1px solid #282830; z-index:100}
.sidebar-icon{width:34px; height:34px; background:#1e1e24; border-radius:8px; display:grid; place-items:center; color:#cdd0d8; cursor:pointer; font-size:14px; font-weight:600; border:1px solid #2c2c35; transition:.15s}
.sidebar-icon:hover{background:#2a2a35; color:#fff; border-color:#50505e}
#main-content{flex:1; display:flex; flex-direction:column; position:relative}
#toolbar-container{height:var(--toolbar-height); width:100%}
#dashboard{flex:1; display:flex; flex-direction:column; align-items:center; justify-content:center; gap:24px; padding-bottom:60px}
.brand{display:flex; align-items:center; gap:14px; margin-bottom:10px}
.mark{width:48px; height:48px; border-radius:14px; background:linear-gradient(135deg,#ff7652,#fb542b); display:grid; place-items:center; font-size:26px; font-weight:900; box-shadow:0 10px 30px rgba(251,84,43,.3)}
h1{font-size:38px; margin:0; font-weight:750; color:#fff}
.search-box{width:min(580px,80vw); height:50px; background:rgba(30,30,37,.9); border:1px solid #3f3f4c; border-radius:14px; display:flex; align-items:center; padding:0 16px; box-shadow:0 12px 40px rgba(0,0,0,.3); transition:.2s}
.search-box:focus-within{border-color:#fb542b; box-shadow:0 12px 40px rgba(251,84,43,.15)}
.search-box input{flex:1; background:transparent; border:0; color:#fff; font-size:15px; outline:none}
.cards{display:grid; grid-template-columns:repeat(4,1fr); gap:14px; width:min(580px,80vw); margin-top:10px}
.card{height:84px; background:rgba(30,30,37,.6); border:1px solid #34343d; border-radius:12px; display:flex; flex-direction:column; align-items:center; justify-content:center; color:#cdd0d8; text-decoration:none; transition:.15s}
.card:hover{transform:translateY(-2px); background:rgba(42,42,52,.8); border-color:#6b6b78; color:#fff}
.tile{width:32px; height:32px; border-radius:8px; background:#383842; display:grid; place-items:center; font-size:15px; margin-bottom:6px}
.card span{font-size:11px}
</style></head>
<body>
    <div id="sidebar">
        <div class="sidebar-icon" title="Workspace V">V</div>
        <div class="sidebar-icon" title="GitHub">G</div>
        <div class="sidebar-icon" title="YouTube">Y</div>
        <div class="sidebar-icon" title="Add">+</div>
    </div>
    <div id="main-content">
        <div id="toolbar-container"></div>
        <div id="dashboard">
            <div class="brand">
                <div class="mark">B</div>
                <h1>Bishnoi</h1>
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
    </div>
    <script>
        (function() {
            const root = document.createElement('div');
            root.id = 'bishnoi-toolbar-root';
            document.getElementById('toolbar-container').appendChild(root);
            const shadow = root.attachShadow({mode: 'open'});
            shadow.innerHTML = `TOOLBAR_HTML_PLACEHOLDER`;
            const script = document.createElement('script');
            script.textContent = `TOOLBAR_JS_PLACEHOLDER`;
            shadow.appendChild(script);

            const searchInput = document.getElementById('dash-search');
            if (searchInput) {
                searchInput.addEventListener('keydown', (e) => {
                    if (e.key === 'Enter') {
                        const val = searchInput.value;
                        if (val && window.ipc && window.ipc.postMessage) {
                            window.ipc.postMessage(JSON.stringify({action: 'navigate', url: val}));
                        }
                    }
                });
            }
        })();
    </script>
</body></html>"#;