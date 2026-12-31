const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

test('extension controls post actions and render names as text', () => {
  const html = fs.readFileSync('src/settings.html', 'utf8');
  const code = html.match(/<script>([\s\S]*?)<\/script>/)[1]
    .replace('{{preferences}}', '{"search":"google","start_page":true,"ad_blocker":true,"dark_mode":false}');
  const elements = new Map();
  function element(id) {
    if (!elements.has(id)) elements.set(id, {
      id, value: '', checked: false, type: ['start_page', 'ad_blocker'].includes(id) ? 'checkbox' : 'text',
      children: [], events: {},
      addEventListener(name, fn) { this.events[name] = fn; },
      append(...nodes) { this.children.push(...nodes); },
      appendChild(node) { this.children.push(node); },
      replaceChildren() { this.children = []; },
      classList: { toggle() {} },
    });
    return elements.get(id);
  }
  const messages = [];
  const window = { ipc: { postMessage: value => messages.push(JSON.parse(value)) } };
  const document = { getElementById: element, createElement: name => ({...element(Symbol(name)), type: name}), body: element('body') };
  vm.runInNewContext(code, { window, document, confirm: () => true });
  assert.equal(messages.shift().action, 'extensions-list');
  assert.equal(elements.has('dark_mode'), false);
  assert.doesNotMatch(html, /id="dark_mode"/);
  element('extension-path').value = 'C:\\Extensions\\YouTube';
  element('extension-add').events.click();
  assert.equal(messages.pop().path, 'C:\\Extensions\\YouTube');
  window.setExtensions([{ id: 'example', name: '<img onerror=bad()>', enabled: true }]);
  const row = element('extensions-list').children[0];
  assert.equal(row.children[0].textContent, '<img onerror=bad()> ');
  row.children[1].events.click();
  assert.deepEqual(messages.pop(), {action:'extensions-change', id:'example', enabled:false});
  row.children[2].events.click();
  assert.deepEqual(messages.pop(), {action:'extensions-change', id:'example', remove:true});
  element('extension-youtube').events.click();
  assert.equal(messages.pop().action, 'extensions-youtube');
});
