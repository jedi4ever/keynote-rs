/* Shrink text to fit, for print pages (viewer.js does the same on viewer pages): each
   `.box[data-shrink]` gets the largest text scale (--k) at which its text fits the box. */
(() => {
  'use strict';
  const shrink = () => {
    for (const box of document.querySelectorAll('.box[data-shrink]')) {
      const flow = box.firstElementChild;
      box.style.removeProperty('--k');
      const style = getComputedStyle(box);
      const room = box.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
      const fits = () => {
        if (window.knTabs) window.knTabs(box);
        return flow.offsetHeight <= room + 0.5 && flow.scrollWidth <= flow.clientWidth + 0.5;
      };
      if (fits()) continue;
      let low = 0.1, high = 1;
      for (let step = 0; step < 12; step += 1) {
        const k = (low + high) / 2;
        box.style.setProperty('--k', k);
        if (fits()) low = k; else high = k;
      }
      box.style.setProperty('--k', low);
    }
  };
  shrink();
  if (document.fonts) document.fonts.ready.then(shrink);
})();
