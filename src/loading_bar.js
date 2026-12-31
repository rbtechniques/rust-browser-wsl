(() => {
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
                bar.style.cssText = 'position:fixed;left:0;top:0;height:3px;width:0%;background:#bdbdbd;box-shadow:0 0 10px rgba(255,255,255,.45);z-index:2147483647;pointer-events:none;opacity:0;transition:width .18s ease,opacity .25s ease;';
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
    })()
