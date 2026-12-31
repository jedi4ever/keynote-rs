/* Tab stops (ADR 0039): every `span.tab` of a paragraph with `data-tabs` (own stops,
   `position kind` with kinds l c r d, in points from the paragraph's left edge, which is
   the text box's inner edge; from the right edge in a right-to-left paragraph) or
   `data-tab` (the default interval after the last own stop)
   becomes as wide as the way to its stop. A tab with no stop keeps the browser's tab.
   `knTabs(root)` runs on load and again from the shrink-to-fit loop. */
window.knTabs = (root) => {
  'use strict';
  const segment = (tab, next, p, kind) => {
    const range = document.createRange();
    range.setStartAfter(tab);
    if (next) range.setEndBefore(next); else range.setEndAfter(p.lastChild);
    if (kind === 'd') {
      const walker = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!range.intersectsNode(node) || tab.contains(node)) continue;
        const at = node.data.indexOf('.');
        if (at >= 0) { range.setEnd(node, at); break; }
      }
    }
    return range.getBoundingClientRect().width;
  };
  for (const p of (root || document).querySelectorAll('p[data-tabs], p[data-tab]')) {
    const tabs = [...p.querySelectorAll('span.tab')];
    if (!tabs.length) continue;
    const stops = (p.dataset.tabs || '').split(',').filter(Boolean).map((s) => {
      const [at, kind] = s.trim().split(' ');
      return { at: Number(at), kind };
    });
    const every = Number(p.dataset.tab) || 0;
    for (const tab of tabs) {
      tab.textContent = '';
      tab.style.cssText = 'display:inline-block;width:0';
    }
    const scale = p.offsetWidth ? p.getBoundingClientRect().width / p.offsetWidth : 1;
    // A right-to-left paragraph measures its stops from the right edge (ADR 0045).
    const rtl = getComputedStyle(p).direction === 'rtl';
    tabs.forEach((tab, index) => {
      const box = p.getBoundingClientRect();
      const at = tab.getBoundingClientRect();
      const left = (rtl ? box.right - at.right : at.left - box.left) / scale;
      let stop = stops.find((s) => s.at > left + 0.5);
      if (!stop && every > 0) stop = { at: (Math.floor((left + 0.5) / every) + 1) * every, kind: 'l' };
      if (!stop) {
        tab.style.cssText = '';
        tab.textContent = '\t';
        return;
      }
      const shift = { l: 0, c: 0.5, r: 1, d: 1 }[stop.kind] || 0;
      const text = shift ? segment(tab, tabs[index + 1], p, stop.kind) / scale : 0;
      tab.style.width = `${Math.max(0, stop.at - left - shift * text)}px`;
    });
  }
};
window.knTabs(document);
if (document.fonts) document.fonts.ready.then(() => window.knTabs(document));
