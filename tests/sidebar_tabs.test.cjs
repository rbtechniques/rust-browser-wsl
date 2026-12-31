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

test('tabs can be reordered by drag or keyboard while keeping tab focus', () => {
  const script = fs.readFileSync('src/sidebar.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  const document = {activeElement:null, body:{classList:{toggle(){}}}, addEventListener(){}, querySelectorAll(){ return []; }};
  function element() {
    return {children:[], dataset:{}, attrs:{}, events:{}, value:'', hidden:false,
      classList:{add(){}, remove(){}, toggle(){}},
      get firstChild() { return this.children[0]; },
      removeChild(child) { this.children.splice(this.children.indexOf(child), 1); },
      appendChild(child) { if (child.fragment) this.children.push(...child.children); else this.children.push(child); },
      setAttribute(key, value) { this.attrs[key] = value; },
      addEventListener(key, fn) { this.events[key] = fn; }, querySelectorAll() { return []; },
      getBoundingClientRect() { return {top:10, height:40}; },
      focus() { document.activeElement = this; }};
  }
  const nodes = new Map();
  document.getElementById = id => { if (!nodes.has(id)) nodes.set(id, element()); return nodes.get(id); };
  document.createElement = element;
  document.createDocumentFragment = () => { const fragment = element(); fragment.fragment = true; return fragment; };
  const messages = [];
  const window = {ipc:{postMessage: value => messages.push(JSON.parse(value))}};
  vm.runInNewContext(script, {document, window, URL});
  messages.shift();
  const tabs = [{id:1, url:'https://one.example/', title:'One'}, {id:2, url:'https://two.example/', title:'Two'}, {id:3, url:'https://three.example/', title:'Three'}];
  window.updateTabs(tabs, 0);
  const rail = document.getElementById('b-tabs');
  const expanded = document.getElementById('expanded-tabs');
  const first = rail.children[0], second = rail.children[1];
  assert.equal(first.draggable, true);
  const transfer = {setData() {}};
  first.events.dragstart({target:{closest:() => null}, dataTransfer:transfer});
  let prevented = false;
  second.events.dragover({clientY:45, dataTransfer:transfer, preventDefault(){ prevented = true; }});
  assert.equal(prevented, true);
  second.events.drop({clientY:45, preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'move-tab', tabId:1, targetId:2, after:true});
  // A drag originating outside the tab list cannot trigger a move.
  second.events.drop({clientY:15, preventDefault(){}});
  assert.equal(messages.length, 0);
  expanded.children[1].focus();
  let keyPrevented = false;
  expanded.children[1].events.keydown({key:'ArrowUp', altKey:true, shiftKey:true, preventDefault(){keyPrevented = true;}});
  assert.equal(keyPrevented, true);
  assert.deepEqual(messages.pop(), {action:'move-tab', tabId:2, targetId:1, after:false});
  window.updateTabs([tabs[1], tabs[0], tabs[2]], 1);
  assert.equal(document.activeElement, expanded.children[0]);
  assert.equal(document.activeElement.dataset.tabId, '2');
  expanded.children[0].events.keydown({key:'ArrowUp', altKey:true, shiftKey:true, preventDefault(){}});
  assert.equal(messages.length, 0);
  const grouped = [{id:1, url:'https://one.example/', title:'One', pinned:true}, {id:2, url:'https://two.example/', title:'Two', pinned:false}, {id:3, url:'https://three.example/', title:'Three', pinned:false}];
  window.updateTabs(grouped, 0);
  assert.equal(document.getElementById('pin-tab').textContent, 'Unpin tab');
  assert.match(rail.children[0].attrs['aria-label'], /^Pinned: /);
  assert.match(rail.children[0].className, /pinned/);
  window.updateTabs(grouped, 1);
  assert.equal(document.getElementById('pin-tab').textContent, 'Pin tab');
  rail.children[1].events.keydown({key:'ArrowUp', altKey:true, shiftKey:true, preventDefault(){}});
  assert.equal(messages.length, 0);
  rail.children[1].events.dragstart({target:{closest:() => null}, dataTransfer:transfer});
  let accepted = false;
  rail.children[0].events.dragover({clientY:15, dataTransfer:transfer, preventDefault(){accepted = true;}});
  assert.equal(accepted, false);
  rail.children[0].events.drop({clientY:15, preventDefault(){}});
  assert.equal(messages.length, 0);
  const audioTabs = [{id:1, url:'https://one.example/', title:'One', audioSupported:true, playing:true, muted:false}, {id:2, url:'https://two.example/', title:'Two', audioSupported:true, playing:false, muted:true}];
  window.updateTabs(audioTabs, 0);
  assert.equal(document.getElementById('toggle-mute').disabled, false);
  assert.equal(document.getElementById('toggle-mute').textContent, 'Mute tab');
  assert.match(rail.children[0].attrs['aria-label'], /Playing audio/);
  let stopped = false;
  rail.children[1].children[1].events.click({stopPropagation(){stopped = true;}});
  assert.equal(stopped, true);
  assert.deepEqual(messages.pop(), {action:'toggle-tab-audio', tabId:2});
  rail.children[0].events.keydown({key:'m', preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'toggle-tab-audio', tabId:1});
  window.updateTabs(audioTabs, 1);
  assert.equal(document.getElementById('toggle-mute').textContent, 'Unmute tab');
  assert.match(rail.children[1].attrs['aria-label'], /Muted/);
  window.updateTabs([{id:4,url:'about:blank',title:'No audio support',audioSupported:false}],0);
  assert.equal(document.getElementById('toggle-mute').disabled, true);
});

test('tab search opens, filters and switches matches using the keyboard', () => {
  const script = fs.readFileSync('src/sidebar.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  const document = {activeElement:null, body:{classList:{toggle(){}}}, addEventListener(){}, querySelectorAll(){return [];}};
  function element() {
    return {children:[], dataset:{}, events:{}, value:'', hidden:false, classList:{add(){},remove(){},toggle(){}},
      get firstChild(){return this.children[0];},
      removeChild(child){this.children.splice(this.children.indexOf(child), 1);},
      appendChild(child){if (child.fragment) this.children.push(...child.children); else this.children.push(child);},
      setAttribute(){}, addEventListener(key, fn){this.events[key]=fn;}, querySelectorAll(){return [];},
      focus(){document.activeElement=this;}, select(){this.selected=true;}};
  }
  const nodes = new Map();
  document.getElementById = id => {if (!nodes.has(id)) nodes.set(id,element()); return nodes.get(id);};
  document.createElement = element;
  document.createDocumentFragment = () => {const el=element(); el.fragment=true; return el;};
  const messages = [];
  const window = {ipc:{postMessage:value=>messages.push(JSON.parse(value))}};
  vm.runInNewContext(script, {document,window,URL});
  messages.shift();
  window.updateTabs([{id:1,url:'https://first.example/',title:'First'}, {id:2,url:'https://work.example/',title:'Work notes'}, {id:3,url:'https://work.example/chat',title:'Work chat'}],0);
  window.setMenuOpen(true);
  window.openTabSearch();
  const filter = document.getElementById('tab-filter');
  const expanded = document.getElementById('expanded-tabs');
  assert.equal(document.getElementById('tab-list').open, true);
  assert.equal(document.activeElement, filter);
  assert.equal(filter.selected, true);
  filter.value = 'work'; filter.events.input();
  assert.equal(expanded.children[0].hidden, true);
  filter.events.keydown({key:'ArrowDown',preventDefault(){}});
  assert.equal(document.activeElement, expanded.children[1]);
  expanded.children[1].events.keydown({key:'ArrowDown',preventDefault(){}});
  assert.equal(document.activeElement, expanded.children[2]);
  expanded.children[2].events.keydown({key:'ArrowUp',preventDefault(){}});
  expanded.children[1].events.keydown({key:'ArrowUp',preventDefault(){}});
  assert.equal(document.activeElement, filter);
  filter.events.keydown({key:'Enter',preventDefault(){}});
  assert.deepEqual(messages.shift(), {action:'set-menu',open:false});
  assert.deepEqual(messages.shift(), {action:'switch-tab',tabId:2});
  filter.value = 'no match'; filter.events.input();
  filter.events.keydown({key:'Enter',preventDefault(){}});
  assert.equal(messages.length, 0);
});

test('recently closed entries reopen by identity and can be cleared', () => {
  const script = fs.readFileSync('src/sidebar.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  const document = {activeElement:null,body:{classList:{toggle(){}}},addEventListener(){}};
  function element() {
    return {children:[],dataset:{},events:{},value:'',
      get firstChild(){return this.children[0];},
      removeChild(child){this.children.splice(this.children.indexOf(child),1);},
      appendChild(child){this.children.push(child);},setAttribute(){},querySelectorAll(){return [];},
      addEventListener(key,fn){this.events[key]=fn;},focus(){document.activeElement=this;}};
  }
  const nodes = new Map();
  document.getElementById = id => {if (!nodes.has(id)) nodes.set(id,element()); return nodes.get(id);};
  document.createElement = element;
  const messages = [];
  const window = {ipc:{postMessage:value=>messages.push(JSON.parse(value))}};
  vm.runInNewContext(script,{document,window,URL});
  messages.shift();
  window.updateClosedTabs([]);
  assert.equal(document.getElementById('closed-empty').hidden,false);
  assert.equal(document.getElementById('clear-closed').disabled,true);
  const entries = [{id:20,url:'https://example.com/',title:'<script>one</script>',pinned:true,extensionMode:true}, {id:19,url:'https://example.com/',title:'Other'}];
  window.updateClosedTabs(entries);
  const list = document.getElementById('closed-tabs');
  assert.equal(list.children.length,2);
  assert.equal(list.children[0].children[0].textContent,'◆ <script>one</script>');
  assert.match(list.children[0].children[1].textContent,/Extensions profile/);
  list.children[1].focus();
  window.updateClosedTabs(entries);
  assert.equal(document.activeElement,list.children[1]);
  window.setMenuOpen(true);
  list.children[1].events.click();
  assert.deepEqual(messages.shift(),{action:'set-menu',open:false});
  assert.deepEqual(messages.shift(),{action:'reopen-closed-tab',tabId:19});
  document.getElementById('clear-closed').events.click();
  assert.deepEqual(messages.shift(),{action:'clear-closed-tabs'});
  window.updateClosedTabs([]);
  assert.equal(list.children.length,0);
  assert.equal(document.getElementById('clear-closed').disabled,true);
});
