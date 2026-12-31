const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { test } = require("node:test");
const vm = require("node:vm");

const script = readFileSync(new URL("../src/youtube_adblock.js", require("node:url").pathToFileURL(__filename)), "utf8");
const player = '{"streamingData":{"formats":[{"itag":18}]},"playerAds":[1],"adPlacements":[2],"adSlots":[3]}';

function load(host) {
    const context = vm.createContext({ location: new URL("https://" + host), URL });
    vm.runInContext(`
        window = globalThis;
        Response = class {
            constructor(url, data) { this.url = url; this.data = data; }
            json() { return Promise.resolve(this.data); }
        };
    `, context);
    vm.runInContext(script, context);
    return source => vm.runInContext(source, context);
}

test("cleans initial and parsed YouTube player data while keeping playback formats", () => {
    const run = load("www.youtube.com");
    run(`var ytInitialPlayerResponse = ${player};`);
    const expected = '{"streamingData":{"formats":[{"itag":18}]}}';
    assert.equal(run("JSON.stringify(ytInitialPlayerResponse)"), expected);
    assert.equal(run(`JSON.stringify(JSON.parse('{"playerResponse":${player}}').playerResponse)`), expected);
    assert.equal(run(`JSON.parse('{"adSlots":[3]}').adSlots[0]`), 3);
});

test("filters player endpoint JSON and leaves other endpoints and lookalike domains intact", async () => {
    const run = load("www.youtube.com");
    const result = await run(`new Response("https://www.youtube.com/youtubei/v1/player?key=test", ${player}).json()`);
    assert.equal(result.adPlacements, undefined);
    assert.equal(result.streamingData.formats[0].itag, 18);
    const other = await run(`new Response("https://www.youtube.com/other", ${player}).json()`);
    assert.equal(other.adPlacements[0], 2);
    assert.equal(load("youtube.com.example.org")(`JSON.parse('${player}').playerAds[0]`), 1);
});
