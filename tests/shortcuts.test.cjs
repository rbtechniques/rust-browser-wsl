const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function setup(width = 1024) {
  const script = fs.readFileSync('src/home.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  function element() {
    return { value: '', hidden: false, textContent: '', events: {}, children: [], attrs: {},
      addEventListener(name, fn) { this.events[name] = fn; },
      setAttribute(key, value) { this.attrs[key] = value; }, focus() { this.focused = true; }, querySelector() { return {hidden:false}; }, append(...children) { this.children.push(...children); },
      appendChild(child) { this.children.push(child); }, replaceChildren() { this.children = []; } };
  }
  const elements = new Map();
  const document = { getElementById(id) { if (!elements.has(id)) elements.set(id, element()); return elements.get(id); }, createElement: element };
  const messages = [];
  const window = {innerWidth:width, events:{}, addEventListener(key, fn) { this.events[key] = fn; }, ipc: {postMessage: data => messages.push(JSON.parse(data))}};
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
  assert.equal(copy.children.length, 1);
  assert.equal(cards[1].children[0].children[1].children[0].textContent, 'Settings');
  const icon = cards[0].children[0].children[0].children[0];
  assert.equal(icon.src, 'https://www.example.com/favicon.ico');
  assert.equal(icon.referrerPolicy, 'no-referrer');
  assert.equal(icon.crossOrigin, 'anonymous');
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


test('shortcut pages remain usable on wide and narrow windows', () => {
  const {element, window} = setup();
  const items = Array.from({length:9}, (_, index) => ({name:'Site '+index, url:'https://site'+index+'.example/'}));
  window.setShortcuts(items);
  const cards = element('shortcuts'), pages = element('shortcut-pages');
  assert.equal(cards.children.length, 7);
  assert.equal(pages.children.length, 2);
  assert.equal(pages.children[0].attrs['aria-current'], 'page');
  pages.children[1].events.click();
  assert.equal(cards.children.length, 2);
  assert.equal(cards.children[0].children[0].children[1].children[0].textContent, 'Site 7');
  assert.equal(pages.children[1].focused, true);
  cards.children[0].children[1].events.click();
  assert.equal(element('shortcut-name').value, 'Site 7');
  window.innerWidth = 400;
  window.events.resize();
  assert.equal(pages.children.length, 3);
  assert.equal(cards.children[0].children[0].children[1].children[0].textContent, 'Site 6');
  window.innerWidth = 200;
  window.events.resize();
  assert.equal(cards.children.length, 1);
  assert.equal(pages.children.length, 9);
});

test('favicon requests use only the origin and fall back on errors', () => {
  const {element, window} = setup();
  window.setShortcuts([{name:'Private',url:'https://user:pass@example.com/path?token=secret'}]);
  const tile = element('shortcuts').children[0].children[0].children[0];
  const icon = tile.children[0];
  assert.equal(icon.src, 'https://example.com/favicon.ico');
  icon.events.error();
  assert.equal(icon.hidden, true);
  icon.events.load();
  assert.equal(icon.hidden, false);
});


test('newly saved shortcuts open their page if the data arrives before confirmation', () => {
  const {element, window, messages} = setup();
  messages.shift();
  const items = Array.from({length:7}, (_, index) => ({name:'Site '+index, url:'https://site'+index+'.example/'}));
  window.setShortcuts(items);
  element('add-shortcut').events.click();
  element('shortcut-name').value = 'New site';
  element('shortcut-url').value = 'https://new.example/';
  element('shortcut-form').events.submit({preventDefault(){}});
  const request = messages.pop();
  window.setShortcuts(request.shortcuts);
  window.shortcutSaveResult(true, '');
  assert.equal(element('shortcuts').children.length, 1);
  assert.equal(element('shortcuts').children[0].children[0].children[1].children[0].textContent, 'New site');
});
