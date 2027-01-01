const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function downloads(storage = new Map(), storageBlocked = false) {
  const script = fs.readFileSync('src/downloads.html', 'utf8').match(/<script>([\s\S]*?)<\/script>/)[1];
  function element(extra = {}) {
    return {events:{},hidden:false,value:'',addEventListener(name,fn){this.events[name]=fn;}, ...extra};
  }
  const rows = [
    element({dataset:{state:'completed'},querySelector:()=>({textContent:'Report.PDF'})}),
    element({dataset:{state:'incomplete'},querySelector:()=>({textContent:'photo.png'})}),
    element({dataset:{state:'completed'},querySelector:()=>({textContent:'photo-final.png'})}),
  ];
  const show = element({dataset:{showId:'7'}});
  const remove = element({dataset:{removeId:'8'}});
  const elements = {filter:element(), 'status-filter':element({value:'all'}), 'result-count':element(), 'no-results':element(), clear:element()};
  const document = {getElementById:id=>elements[id], querySelectorAll:selector=>({
    '[data-download]':rows, '[data-show-id]':[show], '[data-remove-id]':[remove],
  })[selector]};
  const messages = [];
  const window = {ipc:{postMessage:value=>messages.push(JSON.parse(value))},sessionStorage:{
    getItem(key){if(storageBlocked) throw Error('blocked'); return storage.get(key) || null;},
    setItem(key,value){if(storageBlocked) throw Error('blocked'); storage.set(key,value);},
  }};
  vm.runInNewContext(script,{document,window});
  return {rows,show,remove,elements,messages};
}

test('downloads filter by filename and status and retain filters on reload', () => {
  const storage = new Map();
  const first = downloads(storage);
  first.elements.filter.value = 'PHOTO'; first.elements.filter.events.input();
  first.elements['status-filter'].value = 'completed'; first.elements['status-filter'].events.change();
  assert.deepEqual(first.rows.map(row=>row.hidden),[true,true,false]);
  assert.equal(first.elements['result-count'].textContent,'1 download shown');
  const reloaded = downloads(storage);
  assert.equal(reloaded.elements.filter.value,'PHOTO');
  assert.equal(reloaded.elements['status-filter'].value,'completed');
  assert.deepEqual(reloaded.rows.map(row=>row.hidden),[true,true,false]);
  reloaded.elements.filter.value = 'missing'; reloaded.elements.filter.events.input();
  assert.equal(reloaded.elements['no-results'].hidden,false);
});

test('download actions send only their selected id and work without storage', () => {
  const {show,remove,elements,messages} = downloads(new Map(),true);
  show.events.click();
  remove.events.click();
  elements.clear.events.click();
  assert.deepEqual(messages,[{action:'show-download',id:7},{action:'remove-download',id:8},{action:'clear-downloads'}]);
});
