const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function setup() {
  const script = fs.readFileSync('src/home.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  function element() {
    return { value: '', hidden: false, textContent: '', events: {}, children: [],
      addEventListener(name, fn) { this.events[name] = fn; },
      setAttribute() {}, focus() {}, append(...children) { this.children.push(...children); },
      appendChild(child) { this.children.push(child); }, replaceChildren() { this.children = []; } };
  }
  const elements = new Map();
  const document = { getElementById(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); }, createElement: element };
  const messages = [];
  const window = {ipc: {postMessage: data => messages.push(JSON.parse(data))}};
  vm.runInNewContext(script, {document, window, URL});
  return {element: id => document.getElementById(id), window, messages};
}

test('shortcuts add, edit and remove with safe destinations', () => {
  const {element, window, messages} = setup();
  assert.deepEqual(messages.shift(), {action:'request-shortcuts'});
  window.setShortcuts([{name:'Example', url:'https://example.com/'}]);
  element('add-shortcut').events.click();
  element('shortcut-name').value = 'New'; element('shortcut-url').value = 'javascript:alert(1)';
  element('shortcut-form').events.submit({preventDefault(){}});
  assert.equal(messages.length, 0);
  assert.match(element('shortcut-error').textContent, /valid HTTP/);
  element('shortcut-url').value = 'https://new.example/';
  element('shortcut-form').events.submit({preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', base:[{name:'Example',url:'https://example.com/'}], shortcuts:[{name:'Example',url:'https://example.com/'},{name:'New',url:'https://new.example/'}]});
  window.shortcutSaveResult(true, '');
  element('shortcuts').children[0].children[1].events.click();
  element('shortcut-name').value = 'Updated';
  element('shortcut-form').events.submit({preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', base:[{name:'Example',url:'https://example.com/'}], shortcuts:[{name:'Updated',url:'https://example.com/'}]});
  window.shortcutSaveResult(true, '');
  element('shortcuts').children[0].children[1].events.click();
  element('shortcut-remove').events.click();
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', base:[{name:'Example',url:'https://example.com/'}], shortcuts:[]});
  window.shortcutSaveResult(true, '');
});


test('shortcut cards display the destination safely', () => {
  const {element, window} = setup();
  window.setShortcuts([{name:'<img src=x>', url:'https://www.example.com/path'}, {name:'Settings', url:'bishnoi://settings'}]);
  const cards = element('shortcuts').children;
  const copy = cards[0].children[0].children[1];
  assert.equal(copy.children[0].textContent, '<img src=x>');
  assert.equal(copy.children[1].textContent, 'example.com');
  assert.equal(cards[1].children[0].children[1].children[1].textContent, 'Browser settings');
});


test('shortcut order is saved and failed saves keep the editor and draft', () => {
  const {element, window, messages} = setup();
  messages.shift();
  const items = [{name:'One', url:'https://one.example/'}, {name:'Two', url:'https://two.example/'}];
  window.setShortcuts(items);
  element('shortcuts').children[1].children[1].events.click();
  element('shortcut-name').value = 'Second';
  element('shortcut-position').value = '0';
  element('shortcut-form').events.submit({preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', base:items, shortcuts:[{name:'Second',url:'https://two.example/'},items[0]]});
  assert.equal(element('shortcut-save').disabled, true);
  window.shortcutSaveResult(false, 'Disk full');
  assert.equal(element('shortcut-form').hidden, false);
  assert.equal(element('shortcut-name').value, 'Second');
  assert.equal(element('shortcut-error').textContent, 'Disk full');
  assert.equal(element('shortcut-save').disabled, false);
  element('shortcut-form').events.submit({preventDefault(){}});
  messages.pop();
  window.shortcutSaveResult(true, '');
  assert.equal(element('shortcut-form').hidden, true);
});

test('shortcut edits do not overwrite updates from another tab', () => {
  const {element, window, messages} = setup();
  messages.shift();
  window.setShortcuts([{name:'One',url:'https://one.example/'}]);
  element('shortcuts').children[0].children[1].events.click();
  window.setShortcuts([{name:'Other',url:'https://other.example/'}]);
  element('shortcut-form').events.submit({preventDefault(){}});
  assert.equal(messages.length, 0);
  assert.match(element('shortcut-error').textContent, /changed elsewhere/);
});
