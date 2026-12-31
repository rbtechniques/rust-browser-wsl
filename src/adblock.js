(() => {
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
    })()
