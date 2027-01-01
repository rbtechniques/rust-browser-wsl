const test = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');

function findFixture(text) {
  const node = { data: text, length: text.length, parentElement: {
    closest: () => null, getClientRects: () => [1], scrollIntoView() {},
  } };
  const selection = {
    anchorNode: null, anchorOffset: 0, selected: '',
    toString() { return this.selected; },
    removeAllRanges() { this.anchorNode = null; this.selected = ''; },
    addRange(range) {
      this.anchorNode = range.node;
      this.anchorOffset = range.start;
      this.selected = range.node.data.slice(range.start, range.end);
    },
  };
  const document = {
    body: {},
    createTreeWalker() {
      let done = false;
      return { nextNode() { if (done) return null; done = true; return node; } };
    },
    createRange() {
      return { setStart(node, start) { this.node = node; this.start = start; },
        setEnd(_node, end) { this.end = end; } };
    },
  };
  const find = vm.runInNewContext(`(${fs.readFileSync('src/find.js', 'utf8')})`, {
    document, window: { getSelection: () => selection },
    NodeFilter: { SHOW_TEXT: 4, FILTER_REJECT: 2, FILTER_ACCEPT: 1 },
    getComputedStyle: () => ({ visibility: 'visible' }),
  });
  return { find, selection };
}

test('find navigates forward and backward, wrapping at both ends', () => {
  const { find, selection } = findFixture('one two ONE');
  let result = find('one', false);
  assert.equal(result.index, 1);
  assert.equal(result.total, 2);
  assert.equal(selection.anchorOffset, 0);
  result = find('one', false);
  assert.equal(result.index, 2);
  assert.equal(selection.anchorOffset, 8);
  find('one', false);
  assert.equal(selection.anchorOffset, 0);
  find('one', true);
  assert.equal(selection.anchorOffset, 8);
  find('one', true);
  assert.equal(selection.anchorOffset, 0);
  result = find('missing', true);
  assert.equal(result.index, 0);
  assert.equal(result.total, 0);
  assert.equal(selection.anchorNode, null);
  find('one', true);
  assert.equal(selection.anchorOffset, 8);
});
