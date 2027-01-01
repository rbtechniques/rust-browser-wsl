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

test('saved tabs require confirmation before replacing or removing', () => {
  const script = fs.readFileSync('src/sidebar.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  function element(extra = {}) {
    return {events:{}, hidden:false, value:'', dataset:{}, classList:{toggle(){}},
      setAttribute(){}, addEventListener(name, fn){this.events[name]=fn;}, focus(){}, ...extra};
  }
  const save = element({getAttribute:()=>'save-session'});
  const open = element({getAttribute:()=>'open-session'});
  const remove = element({getAttribute:()=>'remove-session'});
  const nodes = new Map([['b-menu',element({querySelectorAll:()=>[save,open,remove]})], ['open-saved-tabs',open], ['remove-saved-tabs',remove]]);
  const document = {body:{classList:{toggle(){}}}, addEventListener(){},
    getElementById(id){if(id === 'b-menu-toggle') return null; if(!nodes.has(id)) nodes.set(id,element()); return nodes.get(id);}};
  const messages = [];
  const window = {ipc:{postMessage: value => messages.push(JSON.parse(value))}};
  let confirmed = false;
  vm.runInNewContext(script,{document,window,URL,confirm:()=>confirmed});
  messages.shift();
  window.setSessionAvailable(false);
  assert.equal(open.disabled,true);
  save.events.click();
  assert.deepEqual(messages.pop(), {action:'save-session', replace:false});
  window.setSessionAvailable(true);
  assert.equal(open.disabled,false);
  save.events.click();
  remove.events.click();
  assert.equal(messages.length,0);
  confirmed = true;
  save.events.click();
  assert.deepEqual(messages.pop(), {action:'save-session', replace:true});
  remove.events.click();
  assert.deepEqual(messages.pop(), {action:'remove-session'});
  open.events.click();
  assert.deepEqual(messages.pop(), {action:'open-session'});
});

test('closing duplicate tabs confirms the displayed set', () => {
  const script = fs.readFileSync('src/sidebar.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  function element(extra = {}) {
    return {events:{}, hidden:false, value:'', dataset:{}, classList:{toggle(){}},
      setAttribute(){}, addEventListener(name, fn){this.events[name]=fn;}, focus(){}, ...extra};
  }
  const close = element({getAttribute:()=>'close-duplicate-tabs'});
  const nodes = new Map([['b-menu',element({querySelectorAll:()=>[close]})],['close-duplicate-tabs',close]]);
  const document = {body:{classList:{toggle(){}}},addEventListener(){},
    getElementById(id){if(id==='b-menu-toggle') return null; if(!nodes.has(id)) nodes.set(id,element()); return nodes.get(id);}};
  const messages=[];
  let confirmed=false, prompt='';
  const window={ipc:{postMessage:value=>messages.push(JSON.parse(value))}};
  vm.runInNewContext(script,{document,window,URL,confirm:message=>{prompt=message; return confirmed;}});
  messages.shift();
  window.setDuplicateTabs([]);
  assert.equal(close.disabled,true);
  close.events.click();
  assert.equal(messages.length,0);
  const candidates=[{id:7,url:'https://example.com/',extension_mode:false,pinned:false}];
  window.setDuplicateTabs(candidates);
  assert.equal(close.disabled,false);
  assert.equal(close.textContent,'Close duplicate tabs (1)');
  close.events.click();
  assert.match(prompt,/Unsaved page changes may be lost/);
  assert.equal(messages.length,0);
  confirmed=true;
  close.events.click();
  assert.deepEqual(messages.pop(),{action:'close-duplicate-tabs',candidates});
});
