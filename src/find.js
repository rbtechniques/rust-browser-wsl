function (query, backward) {
    const root = document.body;
    if (!root || !query) return { index: 0, total: 0 };
    const selection = window.getSelection();
    if (!selection) return { index: 0, total: 0 };
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
        acceptNode(node) {
            const parent = node.parentElement;
            if (!parent || parent.closest('script,style,noscript,textarea') ||
                !parent.getClientRects().length || getComputedStyle(parent).visibility !== 'visible') {
                return NodeFilter.FILTER_REJECT;
            }
            return NodeFilter.FILTER_ACCEPT;
        }
    });
    const needle = query.toLowerCase();
    const matches = [];
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const text = node.data.toLowerCase();
        for (let start = text.indexOf(needle); start >= 0; start = text.indexOf(needle, start + needle.length)) {
            matches.push({ node, start });
        }
    }
    if (!matches.length) {
        selection.removeAllRanges();
        return { index: 0, total: 0 };
    }
    const current = matches.findIndex(({ node, start }) =>
        node === selection.anchorNode && start === selection.anchorOffset && selection.toString().toLowerCase() === needle);
    const next = backward
        ? (current < 0 ? matches.length - 1 : (current - 1 + matches.length) % matches.length)
        : (current + 1) % matches.length;
    const { node, start } = matches[next];
    const range = document.createRange();
    range.setStart(node, start);
    range.setEnd(node, Math.min(node.length, start + query.length));
    selection.removeAllRanges();
    selection.addRange(range);
    node.parentElement.scrollIntoView({ block: 'center', inline: 'nearest' });
    return { index: next + 1, total: matches.length };
}
