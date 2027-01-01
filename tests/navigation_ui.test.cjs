const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function page(path) {
  const html = fs.readFileSync(path, 'utf8');
  const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
  const elements = new Map();
  const document = {
    activeElement: null,
    addEventListener() {},
    body: { classList: { toggle() {} } },
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, {
        value: '', events: {}, attributes: {}, dataset: {},
        setAttribute(name, value) { this.attributes[name] = value; },
        querySelectorAll() { return []; },
        addEventListener(name, fn) { this.events[name] = fn; },
        select() { this.selected = true; },
        blur() { document.activeElement = null; this.events.blur?.(); },
        focus() { document.activeElement = this; },
      });
      return elements.get(id);
    },
  };
  const messages = [];
  const timers = new Map();
  let nextTimer = 0;
  const window = { ipc: { postMessage: value => messages.push(JSON.parse(value)) } };
  vm.runInNewContext(script, { window, document, setTimeout: fn => {const id=++nextTimer; timers.set(id,fn); return id;}, clearTimeout: id => timers.delete(id) });
  return { document, window, messages, element: id => document.getElementById(id), runTimers() {const queued=[...timers.values()]; timers.clear(); queued.forEach(fn=>fn());} };
}

function enter(element) {
  let prevented = false;
  element.events.keydown({ key: 'Enter', preventDefault() { prevented = true; } });
  assert.equal(prevented, true);
}

test('new tab search accepts Enter and the search button, ignoring blank input', () => {
  const { element, messages } = page('src/home.html');
  assert.deepEqual(messages.shift(), { action: 'request-shortcuts' });
  const input = element('dash-search');
  input.value = '  café & C++  ';
  enter(input);
  assert.deepEqual(messages.pop(), { action: 'navigate', url: 'café & C++' });
  input.value = 'example.com';
  element('search-button').events.click();
  assert.deepEqual(messages.pop(), { action: 'navigate', url: 'example.com' });
  input.value = '  ';
  enter(input);
  assert.equal(messages.length, 0);
});

test('address bar navigates and follows the active tab without overwriting edits', () => {
  const { document, window, element, messages } = page('src/toolbar.html');
  assert.deepEqual(messages.shift(), { action: 'request-tabs' });
  const input = element('address');
  window.updateAddress({ id: 1, url: 'https://example.com/' });
  assert.equal(input.value, 'https://example.com/');
  document.activeElement = input;
  input.value = 'draft search';
  window.updateAddress({ id: 1, url: 'https://example.com/next' });
  assert.equal(input.value, 'draft search');
  window.updateAddress({ id: 2, url: 'https://other.example/' });
  assert.equal(input.value, 'https://other.example/');
  input.value = '  search terms  ';
  enter(input);
  assert.deepEqual(messages.pop(), { action: 'navigate', url: 'search terms' });
  input.value = 'https://example.org/';
  document.activeElement = input;
  input.blur(); // A pointer or Tab can move focus before Go is activated.
  element('go').events.click();
  assert.deepEqual(messages.pop(), { action: 'navigate', url: 'https://example.org/' });
  window.updateAddress({ id: 3, url: 'bishnoi://new-tab' });
  assert.equal(input.value, '');
  input.value = '   ';
  element('go').events.click();
  assert.equal(messages.length, 0);
});


test('clear address keeps focus and Escape restores the current page', () => {
  const { document, window, element, messages } = page('src/toolbar.html');
  messages.shift();
  const input = element('address');
  window.updateAddress({ id: 1, url: 'https://example.com/' });
  element('clear').events.click();
  assert.equal(input.value, '');
  assert.equal(document.activeElement, input);
  assert.equal(messages.length, 0);
  input.events.keydown({ key: 'Escape' });
  assert.equal(input.value, 'https://example.com/');
});


test('find controls send the query and requested direction', () => {
  const { element, messages } = page('src/sidebar.html');
  messages.shift();
  const input = element('find-input');
  input.value = 'example';
  element('find-form').events.submit({ preventDefault() {} });
  assert.deepEqual(messages.pop(), { action: 'find', query: 'example', backward: false, requestId:1 });
  element('find-previous').events.click();
  assert.deepEqual(messages.pop(), { action: 'find', query: 'example', backward: true, requestId:2 });
  input.value = '  ';
  element('find-previous').events.click();
  assert.equal(messages.length, 0);
});

test('find searches while typing and ignores outdated results', () => {
  const {window,element,messages,runTimers} = page('src/sidebar.html');
  messages.shift();
  window.setMenuOpen(true);
  window.openFind();
  const input = element('find-input');
  const status = element('find-result');
  input.value='old'; input.events.input.call(input);
  input.value='new'; input.events.input.call(input);
  runTimers();
  const request=messages.pop();
  assert.equal(request.query,'new');
  assert.equal(request.backward,false);
  window.setFindResult(request.requestId-1,'old',[1,4]);
  assert.equal(status.textContent,'Searching…');
  window.setFindResult(request.requestId,'new',[2,4]);
  assert.equal(status.textContent,'2 of 4');
  input.events.keydown({key:'Enter',shiftKey:true,preventDefault(){}});
  const previous=messages.pop();
  assert.equal(previous.backward,true);
  window.setFindResult(previous.requestId,'new',[0,0]);
  assert.equal(status.textContent,'No matches');
  input.value=''; input.events.input.call(input);
  assert.equal(status.textContent,'');
  window.setFindResult(previous.requestId,'new',[1,1]);
  assert.equal(status.textContent,'');
});


test('address and find controls can be focused by browser keyboard commands', () => {
  const toolbar = page('src/toolbar.html');
  toolbar.window.focusAddress();
  assert.equal(toolbar.document.activeElement, toolbar.element('address'));
  assert.equal(toolbar.element('address').selected, true);
  const sidebar = page('src/sidebar.html');
  sidebar.element('find-form').hidden = true;
  sidebar.window.openFind();
  assert.equal(sidebar.element('find-form').hidden, false);
  assert.equal(sidebar.document.activeElement, sidebar.element('find-input'));
});

test('toolbar navigation controls send their corresponding browser actions', () => {
  const html = fs.readFileSync('src/toolbar.html', 'utf8');
  const sidebar = fs.readFileSync('src/sidebar.html', 'utf8');
  const { element, messages } = page('src/toolbar.html');
  messages.shift();
  for (const action of ['back', 'forward', 'reload', 'home']) {
    assert.match(html, new RegExp('<button[^>]*id="' + action + '"'));
    element(action).events.click();
    assert.deepEqual(messages.pop(), {action});
  }
  assert.doesNotMatch(sidebar, /id="b-(?:back|forward|reload)"/);
  assert.match(sidebar, /<div class="b-icon" id="b-logo" aria-hidden="true">/);
});

test('navigation availability follows active tab and changes to its history', () => {
  const {window, element, messages} = page('src/toolbar.html');
  messages.shift();
  const back = element('back');
  const forward = element('forward');
  window.updateAddress({id:1, url:'https://one.example/', canGoBack:false, canGoForward:false});
  assert.equal(back.disabled, true);
  assert.equal(forward.disabled, true);
  window.updateAddress({id:1, url:'https://one.example/next', canGoBack:true, canGoForward:false});
  assert.equal(back.disabled, false);
  assert.equal(forward.disabled, true);
  window.updateAddress({id:1, url:'https://one.example/', canGoBack:false, canGoForward:true});
  assert.equal(back.disabled, true);
  assert.equal(forward.disabled, false);
  window.updateAddress({id:2, url:'https://two.example/', canGoBack:true, canGoForward:true});
  assert.equal(back.disabled, false);
  assert.equal(forward.disabled, false);
  // A failed native state query leaves navigation available as a fallback.
  window.updateAddress({id:2, url:'https://two.example/'});
  assert.equal(back.disabled, false);
  assert.equal(forward.disabled, false);
  window.updateAddress(null);
  assert.equal(back.disabled, true);
  assert.equal(forward.disabled, true);
});

test('toolbar menu button requests the correct open state', () => {
  const {window, element, messages} = page('src/toolbar.html');
  messages.shift();
  element('menu-toggle').events.click();
  assert.deepEqual(messages.pop(), {action:'set-menu', open:true});
  window.setMenuOpen(true);
  element('menu-toggle').events.click();
  assert.deepEqual(messages.pop(), {action:'set-menu', open:false});
  element('address').events.mousedown();
  assert.deepEqual(messages.pop(), {action:'set-menu', open:false});
});

test('bookmark control reflects the active page and sends its identity', () => {
  const {window, element, messages} = page('src/toolbar.html');
  messages.shift();
  const bookmark = element('bookmark');
  window.updateAddress({id:1, url:'https://example.com/', bookmarkable:true, bookmarked:false});
  assert.equal(bookmark.disabled, false);
  assert.equal(bookmark.attributes['aria-label'], 'Bookmark this page');
  assert.equal(bookmark.attributes['aria-pressed'], 'false');
  bookmark.events.click();
  assert.deepEqual(messages.pop(), {action:'toggle-bookmark', tabId:1, url:'https://example.com/'});
  window.updateAddress({id:1, url:'https://example.com/', bookmarkable:true, bookmarked:true});
  assert.equal(bookmark.attributes['aria-label'], 'Remove bookmark');
  assert.equal(bookmark.attributes['aria-pressed'], 'true');
  window.updateAddress({id:2, url:'bishnoi://settings', bookmarkable:false, bookmarked:false});
  assert.equal(bookmark.disabled, true);
  bookmark.events.click();
  assert.equal(messages.length, 0);
});

test('copy control uses the loaded page, reports results, and ignores stale feedback', () => {
  const {document, window, element, messages} = page('src/toolbar.html');
  messages.shift();
  const copy = element('copy-address');
  const input = element('address');
  window.updateAddress({id:1,url:'https://example.com/page',bookmarkable:true});
  assert.equal(copy.disabled,false);
  input.focus(); input.value = 'unfinished search';
  copy.events.click();
  assert.deepEqual(messages.pop(),{action:'copy-page-address',tabId:1,url:'https://example.com/page'});
  assert.equal(input.value,'unfinished search');
  window.copyAddressResult(true,1,'https://example.com/page');
  assert.equal(copy.dataset.copyState,'success');
  assert.equal(element('copy-status').textContent,'Page address copied');
  window.updateAddress({id:2,url:'https://other.example/',bookmarkable:true});
  assert.equal(copy.dataset.copyState,undefined);
  window.copyAddressResult(true,1,'https://example.com/page');
  assert.equal(copy.dataset.copyState,undefined);
  window.copyAddressResult(false,2,'https://other.example/');
  assert.equal(copy.dataset.copyState,'failure');
  assert.equal(element('copy-status').textContent,'Could not copy page address');
  window.updateAddress({id:3,url:'bishnoi://new-tab',bookmarkable:false});
  assert.equal(copy.disabled,true);
  copy.events.click();
  assert.equal(messages.length,0);
});
