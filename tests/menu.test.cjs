const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

test('floating menu keeps zoom open, closes for navigation and responds to Escape', () => {
  const html = fs.readFileSync('src/sidebar.html', 'utf8');
  const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
  function element(extra = {}) {
    return {events:{}, hidden:false, value:'', dataset:{}, classList:{toggle(){}},
      setAttribute(){}, addEventListener(name, fn){this.events[name]=fn;}, focus(){}, ...extra};
  }
  const buttons = ['zoom-in','history','find'].map(action => element({getAttribute:()=>action}));
  const nodes = new Map([['b-menu',element({querySelectorAll:()=>buttons})]]);
  const events = {};
  const document = {body:{classList:{toggle(){}}}, activeElement:null, addEventListener(name, fn){events[name]=fn;},
    getElementById(id){if(id === 'b-menu-toggle') return null; if(!nodes.has(id)) nodes.set(id, element()); return nodes.get(id);}};
  const messages = [];
  const window = {ipc:{postMessage: value => messages.push(JSON.parse(value))}};
  vm.runInNewContext(script, {document, window, URL, confirm:()=>true});
  messages.shift();
  window.setMenuOpen(true);
  buttons[0].events.click();
  assert.deepEqual(messages.pop(), {action:'zoom-in'});
  assert.equal(messages.length, 0);
  buttons[2].events.click();
  assert.equal(document.getElementById('find-form').hidden, false);
  buttons[1].events.click();
  assert.deepEqual(messages.shift(), {action:'set-menu',open:false});
  assert.deepEqual(messages.shift(), {action:'history'});
  window.setMenuOpen(true);
  events.keydown({key:'Escape'});
  assert.deepEqual(messages.pop(), {action:'set-menu',open:false});
  assert.match(html, /class="tab-list"/);
});
