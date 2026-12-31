(() => {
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

    })()
