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
    body: { classList: { toggle() {} } },
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, {
        value: '', events: {},
        addEventListener(name, fn) { this.events[name] = fn; },
        blur() { document.activeElement = null; this.events.blur?.(); },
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
