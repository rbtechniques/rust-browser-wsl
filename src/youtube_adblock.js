(() => {
    // YouTube returns ad metadata alongside the real playback information.
    // Match complete domain labels so unrelated pages keep their native APIs.
    const host = location.hostname;
    if (!/(^|\.)(youtube\.com|youtube-nocookie\.com|youtubekids\.com)$/.test(host)) return;

    const prune = (player, knownPlayer = false) => {
        if (!player || typeof player !== "object") return;
        if (!knownPlayer && !player.streamingData && !player.playabilityStatus) return;
        delete player.playerAds;
        delete player.adPlacements;
        delete player.adSlots;
    };

    function pruneResponse(value) {
        if (Array.isArray(value)) {
            for (const entry of value) prune(entry?.playerResponse);
        } else {
            prune(value);
            prune(value?.playerResponse);
        }
        return value;
    }

    // The initial player payload can also arrive as an inline object literal.
    const key = "ytInitialPlayerResponse";
    const descriptor = Object.getOwnPropertyDescriptor(window, key);
    if (!descriptor) {
        let initialPlayer;
        Object.defineProperty(window, key, {
            configurable: true,
            enumerable: true,
            get: () => initialPlayer,
            set: value => {
                prune(value, true);
                initialPlayer = value;
            },
        });
    } else {
        prune(window[key], true);
    }

    JSON.parse = new Proxy(JSON.parse, {
        apply(parse, receiver, args) {
            return pruneResponse(Reflect.apply(parse, receiver, args));
        },
    });

    Response.prototype.json = new Proxy(Response.prototype.json, {
        apply(json, receiver, args) {
            const result = Reflect.apply(json, receiver, args);
            const url = receiver.url;
            if (!url) return result;
            const response = new URL(url);
            if (response.origin !== location.origin || response.pathname !== "/youtubei/v1/player") {
                return result;
            }
            return result.then(pruneResponse);
        },
    });
})();
