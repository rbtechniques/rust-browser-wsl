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
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', shortcuts:[{name:'Example',url:'https://example.com/'},{name:'New',url:'https://new.example/'}]});
  element('shortcuts').children[0].children[1].events.click();
  element('shortcut-name').value = 'Updated';
  element('shortcut-form').events.submit({preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', shortcuts:[{name:'Updated',url:'https://example.com/'}]});
  element('shortcuts').children[0].children[1].events.click();
  element('shortcut-remove').events.click();
  assert.deepEqual(messages.pop(), {action:'set-shortcuts', shortcuts:[]});
});
