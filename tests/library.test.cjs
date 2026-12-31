const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function library(kind) {
  const html = fs.readFileSync('src/library.html', 'utf8');
  const script = html.match(/<script>([\s\S]*?)<\/script>/)[1].replace('{{kind}}', kind);
  function element(extra = {}) { return {events: {}, hidden: false, addEventListener(name, fn) { this.events[name] = fn; }, ...extra}; }
  const rows = ['https://one.example/', 'https://two.example/'].map(text => element({querySelector: () => ({textContent:text})}));
  const button = element({dataset:{index:'1', url:'https://two.example/'}});
  const elements = {filter:element({value:''}), empty:element(), 'clear-history':element()};
  const document = {getElementById: id => elements[id], querySelectorAll: selector => selector === '[data-entry]' ? rows : [button]};
  const messages = [];
  const window = {ipc:{postMessage: data => messages.push(JSON.parse(data))}};
  let confirmed = true;
  vm.runInNewContext(script, {document, window, confirm: () => confirmed});
  return {rows, button, elements, messages, cancel: () => { confirmed = false; }};
}

test('library filters addresses and removes the selected entry', () => {
  const {rows, button, elements, messages} = library('bookmarks');
  assert.equal(elements['clear-history'].hidden, true);
  elements.filter.value = ' TWO ';
  elements.filter.events.input();
  assert.equal(rows[0].hidden, true);
  assert.equal(rows[1].hidden, false);
  elements.filter.value = 'missing';
  elements.filter.events.input();
  assert.equal(elements.empty.hidden, false);
  button.events.click();
  assert.deepEqual(messages.pop(), {action:'remove-entry', index:1, url:'https://two.example/'});
});

test('history clearing requires confirmation', () => {
  const {elements, messages, cancel} = library('history');
  assert.equal(elements['clear-history'].hidden, false);
  cancel();
  elements['clear-history'].events.click();
  assert.equal(messages.length, 0);
  const accepted = library('history');
  accepted.elements['clear-history'].events.click();
  assert.deepEqual(accepted.messages.pop(), {action:'clear-history'});
});
