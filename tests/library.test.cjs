const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function library(kind) {
  const html = fs.readFileSync('src/library.html', 'utf8');
  const script = html.match(/<script>([\s\S]*?)<\/script>/)[1].replace('{{kind}}', kind);
  function element(extra = {}) { return {events: {}, hidden: false, addEventListener(name, fn) { this.events[name] = fn; }, ...extra}; }
  const rows = ['First title https://one.example/', 'Second title https://two.example/'].map(text => element({querySelector: () => ({textContent:text})}));
  const button = element({dataset:{index:'1', url:'https://two.example/'}});
  const open = element({tagName:'BUTTON', dataset:{openIndex:'1', url:'https://two.example/'}});
  const link = element({tagName:'A', dataset:{openIndex:'1', url:'https://two.example/'}});
  const rename = element({dataset:{renameIndex:'1', url:'https://two.example/', title:'Example title'}});
  const elements = {filter:element({value:''}), empty:element(), 'clear-history':element(), 'bookmark-editor':element(), 'bookmark-name':element({value:'', focus(){}}), 'edit-error':element(), 'cancel-edit':element()};
  const document = {getElementById: id => elements[id], querySelectorAll: selector => selector === '[data-entry]' ? rows : selector === '[data-rename-index]' ? [rename] : selector === '[data-open-index]' ? [open,link] : [button]};
  const messages = [];
  let reloads = 0;
  const window = {ipc:{postMessage: data => messages.push(JSON.parse(data))}, location:{reload() { reloads++; }}};
  let confirmed = true;
  vm.runInNewContext(script, {document, window, confirm: () => confirmed});
  return {rows, button, open, link, rename, elements, messages, window, reloadCount: () => reloads, cancel: () => { confirmed = false; }};
}

test('open actions preserve normal links and support background tabs', () => {
  for (const kind of ['bookmarks','history']) {
    const {open,link,messages} = library(kind);
    open.events.click();
    assert.deepEqual(messages.pop(), {action:'open-entry',index:1,url:'https://two.example/',background:false});
    let prevented = false;
    link.events.click({ctrlKey:false,metaKey:false,preventDefault(){prevented=true;}});
    assert.equal(prevented,false);
    assert.equal(messages.length,0);
    link.events.click({ctrlKey:true,shiftKey:false,preventDefault(){prevented=true;}});
    assert.equal(prevented,true);
    assert.deepEqual(messages.pop(), {action:'open-entry',index:1,url:'https://two.example/',background:true});
    link.events.auxclick({button:1,shiftKey:true,preventDefault(){}});
    assert.deepEqual(messages.pop(), {action:'open-entry',index:1,url:'https://two.example/',background:false});
    link.events.auxclick({button:1,shiftKey:false,preventDefault(){}});
    assert.deepEqual(messages.pop(), {action:'open-entry',index:1,url:'https://two.example/',background:true});
  }
});

test('library filters addresses and removes the selected entry', () => {
  const {rows, button, elements, messages} = library('bookmarks');
  assert.equal(elements['clear-history'].hidden, true);
  elements.filter.value = ' TWO ';
  elements.filter.events.input();
  assert.equal(rows[0].hidden, true);
  assert.equal(rows[1].hidden, false);
  elements.filter.value = 'second title';
  elements.filter.events.input();
  assert.equal(rows[1].hidden, false);
  assert.equal(rows[0].hidden, true);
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


test('bookmark names can be edited without changing the address', () => {
  const {rename, elements, messages} = library('bookmarks');
  rename.events.click();
  assert.equal(elements['bookmark-editor'].hidden, false);
  assert.equal(elements['bookmark-name'].value, 'Example title');
  elements['bookmark-name'].value = '  Favorite page  ';
  elements['bookmark-editor'].events.submit({preventDefault(){}});
  assert.deepEqual(messages.pop(), {action:'rename-bookmark', index:1, url:'https://two.example/', expectedTitle:'Example title', title:'Favorite page'});
  elements['cancel-edit'].events.click();
  assert.equal(elements['bookmark-editor'].hidden, true);
});


test('changes in another tab preserve an open bookmark draft until canceled', () => {
  const {rename, elements, window, reloadCount, messages} = library('bookmarks');
  rename.events.click();
  elements['bookmark-name'].value = 'My draft';
  window.refreshBookmarksIfIdle();
  assert.equal(elements['bookmark-name'].value, 'My draft');
  assert.match(elements['edit-error'].textContent, /changed/);
  elements['bookmark-editor'].events.submit({preventDefault(){}});
  assert.equal(messages.length, 0);
  elements['cancel-edit'].events.click();
  assert.equal(reloadCount(), 1);
});
