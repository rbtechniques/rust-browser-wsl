const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

test('sidebar renders descriptive tab names, icons and actions', () => {
  const script = fs.readFileSync('src/sidebar.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  function element() {
    return {children:[], dataset:{}, attrs:{}, events:{}, value:'',
      get firstChild() { return this.children[0]; },
      removeChild(child) { this.children.splice(this.children.indexOf(child), 1); },
      appendChild(child) { if (child.fragment) this.children.push(...child.children); else this.children.push(child); },
      setAttribute(key, value) { this.attrs[key] = value; },
      addEventListener(key, fn) { this.events[key] = fn; }, querySelectorAll() { return []; }, focus() {} };
  }
  const nodes = new Map();
  const document = {activeElement:null, body:{classList:{toggle(){}}}, addEventListener(){},
    getElementById(id) { if (!nodes.has(id)) nodes.set(id, element()); return nodes.get(id); },
    createElement:element, createDocumentFragment() { const node = element(); node.fragment = true; return node; }};
  const messages = [];
  const window = {ipc:{postMessage: value => messages.push(JSON.parse(value))}};
  vm.runInNewContext(script, {document, window, URL});
  messages.shift();
  window.updateTabs([{id:3, url:'https://example.com/', title:'Example page', icon:'https://example.com/icon.png'}], 0);
  const compact = document.getElementById('b-tabs').children[0];
  const expanded = document.getElementById('expanded-tabs').children[0];
  assert.equal(compact.attrs['aria-label'], 'Example page — https://example.com/');
  assert.equal(compact.attrs['aria-pressed'], 'true');
  assert.equal(compact.children[1].src, 'https://example.com/icon.png');
  assert.equal(expanded.children[2].textContent, 'Example page');
  expanded.events.click();
  assert.deepEqual(messages.pop(), {action:'switch-tab', tabId:3});
  compact.events.keydown({key:'Delete'});
  assert.deepEqual(messages.pop(), {action:'close-tab', tabId:3});
  const filter = document.getElementById('tab-filter');
  filter.value = 'missing'; filter.events.input();
  assert.equal(expanded.hidden, true);
  assert.equal(document.getElementById('no-matching-tabs').hidden, false);
  filter.value = 'EXAMPLE.COM'; filter.events.input();
  assert.equal(expanded.hidden, false);
  assert.equal(document.getElementById('no-matching-tabs').hidden, true);
});
