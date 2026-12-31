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
        value: '', events: {},
        setAttribute() {},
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
  const window = { ipc: { postMessage: value => messages.push(JSON.parse(value)) } };
  vm.runInNewContext(script, { window, document });
  return { document, window, messages, element: id => document.getElementById(id) };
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
  assert.deepEqual(messages.pop(), { action: 'find', query: 'example', backward: false });
  element('find-previous').events.click();
  assert.deepEqual(messages.pop(), { action: 'find', query: 'example', backward: true });
  input.value = '  ';
  element('find-previous').events.click();
  assert.equal(messages.length, 0);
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
