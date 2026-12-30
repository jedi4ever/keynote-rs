/* Keynote viewer: keyboard navigation, present mode, panes, playback, picture zoom.
   The page works without it (slides one below the other); this only adds behaviour. */
(() => {
  'use strict';
  const body = document.body;
  const deck = document.querySelector('.deck');
  const frames = Array.from(document.querySelectorAll('.frame'));
  const $ = (selector) => document.querySelector(selector);

  /* Print page: load every picture, then open the print dialog ("Save as PDF"). */
  if (body.classList.contains('print')) {
    const pictures = Array.from(document.images);
    pictures.forEach((img) => { img.loading = 'eager'; });
    const loaded = pictures.map((img) => (img.complete ? Promise.resolve() : new Promise((done) => {
      img.addEventListener('load', done, { once: true });
      img.addEventListener('error', done, { once: true });
    })));
    Promise.all(loaded).then(() => setTimeout(() => window.print(), 300));
    return;
  }

  /* Pane visibility, remembered across visits. */
  const remember = {
    get(key, fallback) {
      try { const v = localStorage.getItem('kn.' + key); return v === null ? fallback : v === '1'; } catch (e) { return fallback; }
    },
    set(key, on) { try { localStorage.setItem('kn.' + key, on ? '1' : '0'); } catch (e) { /* private mode */ } },
  };
  const panes = ['files', 'info', 'notes', 'skipped'];
  for (const pane of panes) body.classList.toggle('no-' + pane, !remember.get(pane, pane !== 'notes' && pane !== 'skipped'));
  let recentre = () => {};
  /* Toggling a pane resizes the slides: keep the current one in view. */
  body.classList.toggle('grid', remember.get('grid', false));
  body.classList.toggle('thumbs', remember.get('thumbs', false));
  const toggle = (pane) => {
    remember.set(pane, !body.classList.toggle('no-' + pane));
    requestAnimationFrame(() => recentre());
  };

  /* File browser filter. */
  const filter = $('.files-pane input');
  if (filter) {
    filter.addEventListener('input', () => {
      const query = filter.value.trim().toLowerCase();
      for (const item of document.querySelectorAll('.files-pane li[data-path]')) {
        item.hidden = query !== '' && !item.dataset.path.toLowerCase().includes(query);
      }
      for (const folder of document.querySelectorAll('.files-pane details')) {
        const visible = folder.querySelector('li[data-path]:not([hidden])');
        folder.hidden = query !== '' && !visible;
        if (query !== '') folder.open = true;
      }
    });
  }
  const here = $('.files-pane .here');
  if (here) here.scrollIntoView({ block: 'center' });

  let current = 0;
  const presenting = () => body.classList.contains('present');
  const fromHash = () => {
    const n = parseInt(location.hash.slice(1), 10);
    return Number.isInteger(n) && n >= 1 && n <= frames.length ? n - 1 : 0;
  };

  /* Movies: start/end times and looping from data attributes; in present mode the current
     slide's movies play and every other movie pauses. */
  for (const video of document.querySelectorAll('video')) {
    const start = parseFloat(video.dataset.start || '0');
    const end = parseFloat(video.dataset.end || '0');
    if (video.dataset.volume) video.volume = Math.min(1, Math.max(0, parseFloat(video.dataset.volume)));
    video.addEventListener('loadedmetadata', () => { if (start > 0) video.currentTime = start; });
    video.addEventListener('timeupdate', () => {
      if (end > start && video.currentTime >= end) {
        if (video.dataset.loop) { video.currentTime = start; } else { video.pause(); }
      }
    });
    video.addEventListener('ended', () => {
      if (video.dataset.loop) { video.currentTime = start; video.play().catch(() => {}); }
    });
  }
  const playback = () => {
    for (const video of document.querySelectorAll('video')) {
      const inCurrent = frames[current] && frames[current].contains(video);
      if (!inCurrent) { if (!video.paused) video.pause(); continue; }
      if (presenting() && video.dataset.autoplay !== 'no') { video.preload = 'auto'; video.play().catch(() => {}); }
    }
  };

  const show = () => {
    frames.forEach((frame, index) => frame.classList.toggle('current', index === current));
    const counter = $('.counter');
    if (counter) counter.textContent = frames.length ? (current + 1) + ' / ' + frames.length + (frames[current].classList.contains('skipped') ? ' (skipped)' : '') : '';
    const frame = frames[current];
    const info = $('.info-pane');
    const notes = $('.notes-pane');
    if (frame && info) info.innerHTML = frame.querySelector('.slide-meta')?.innerHTML || '';
    if (frame && notes) {
      const text = frame.querySelector('.slide-notes')?.innerHTML || '';
      notes.innerHTML = text || '<p class="empty">No speaker notes.</p>';
    }
    if (frames.length) history.replaceState(null, '', '#' + (current + 1));
    playback();
  };

  let following = true; /* scroll tracking is off while a keyboard jump scrolls */
  const hidden = (index) => body.classList.contains('no-skipped') && frames[index].classList.contains('skipped');
  /* The nearest shown slide from `index` in direction `step` (or back the other way). */
  const shown = (index, step) => {
    const clamp = (i) => Math.max(0, Math.min(frames.length - 1, i));
    for (let i = clamp(index); i >= 0 && i < frames.length; i += step) if (!hidden(i)) return i;
    for (let i = clamp(index); i >= 0 && i < frames.length; i -= step) if (!hidden(i)) return i;
    return clamp(index);
  };
  const go = (index, step = index >= current ? 1 : -1) => {
    if (!frames.length) return;
    current = shown(index, step);
    show();
    if (!presenting()) {
      following = false;
      frames[current].scrollIntoView({ block: 'center' });
      setTimeout(() => { following = true; }, 300);
    }
  };

  recentre = () => go(current);
  const grid = (on) => {
    remember.set('grid', body.classList.toggle('grid', on));
    requestAnimationFrame(() => go(current));
  };

  const present = (on) => {
    body.classList.toggle('present', on);
    if (on && document.documentElement.requestFullscreen && !document.fullscreenElement) {
      document.documentElement.requestFullscreen().catch(() => {});
    }
    if (!on && document.fullscreenElement) document.exitFullscreen().catch(() => {});
    go(current);
  };
  document.addEventListener('fullscreenchange', () => {
    if (!document.fullscreenElement && presenting()) present(false);
  });

  /* Which slide is in view while scrolling. */
  if ('IntersectionObserver' in window && deck) {
    const observer = new IntersectionObserver((entries) => {
      if (!following || presenting()) return;
      if (!entries.some((e) => e.isIntersecting)) return;
      /* The shown slide nearest the middle of the slide area. */
      const box = deck.getBoundingClientRect();
      const middle = box.top + box.height / 2;
      let index = -1;
      let best = Infinity;
      frames.forEach((frame, i) => {
        const r = frame.getBoundingClientRect();
        if (r.height === 0 || r.bottom < box.top || r.top > box.bottom) return;
        const distance = Math.abs(r.top + r.height / 2 - middle);
        if (distance < best) { best = distance; index = i; }
      });
      if (index >= 0 && index !== current) { current = index; show(); }
    }, { root: deck, threshold: [0.55] });
    frames.forEach((frame) => observer.observe(frame));
  }

  /* Picture zoom. */
  const lightbox = document.createElement('div');
  lightbox.className = 'lightbox';
  lightbox.hidden = true;
  body.appendChild(lightbox);
  const closeLightbox = () => { lightbox.hidden = true; lightbox.replaceChildren(); };
  lightbox.addEventListener('click', closeLightbox);
  document.addEventListener('click', (event) => {
    const picture = event.target.closest('.media img');
    if (picture && !presenting() && !body.classList.contains('grid')) {
      const big = document.createElement('img');
      big.src = picture.src;
      big.alt = '';
      lightbox.replaceChildren(big);
      lightbox.hidden = false;
      return;
    }
    const tile = body.classList.contains('grid') && !presenting() && event.target.closest('.frame');
    if (tile) { current = frames.indexOf(tile); grid(false); return; }
    if (presenting() && !event.target.closest('video, a, button')) go(current + 1);
  });

  /* Export dialog: slides as a list (`1-3, 7`), as an HTML zip or a print page (PDF). */
  const deckPath = location.pathname.startsWith('/deck/') ? location.pathname.slice('/deck/'.length) : null;
  const ranges = (numbers) => {
    const parts = [];
    for (let i = 0; i < numbers.length; i++) {
      let j = i;
      while (j + 1 < numbers.length && numbers[j + 1] === numbers[j] + 1) j++;
      parts.push(i === j ? String(numbers[i]) : numbers[i] + '-' + numbers[j]);
      i = j;
    }
    return parts.join(', ');
  };
  let dialog = null;
  const exportDialog = () => {
    if (!deckPath) return;
    if (!dialog) {
      dialog = document.createElement('dialog');
      dialog.className = 'export';
      dialog.innerHTML = '<form method="dialog"><h3>Export slides</h3>'
        + '<label>Slides <input name="slides" value="all" autocomplete="off"></label>'
        + '<div class="quick"><button type="button" data-pick="current">Current</button>'
        + '<button type="button" data-pick="shown">All shown</button><button type="button" data-pick="all">All</button></div>'
        + '<label><input type="radio" name="format" value="pdf" checked> PDF (print, then Save as PDF)</label>'
        + '<label><input type="radio" name="format" value="html"> HTML (zip with media)</label>'
        + '<p class="error"></p><div class="actions"><button value="cancel">Cancel</button><button value="go" class="go">Export</button></div></form>';
      body.appendChild(dialog);
      const input = dialog.querySelector('input[name=slides]');
      dialog.querySelector('.quick').addEventListener('click', (event) => {
        const pick = event.target.dataset.pick;
        if (pick === 'current') input.value = String(current + 1);
        if (pick === 'all') input.value = 'all';
        if (pick === 'shown') input.value = ranges(frames.map((f, i) => (hidden(i) ? 0 : i + 1)).filter(Boolean)) || 'all';
      });
      dialog.addEventListener('close', () => {
        if (dialog.returnValue !== 'go') return;
        const slides = encodeURIComponent(input.value.trim() || 'all');
        const format = dialog.querySelector('input[name=format]:checked').value;
        if (format === 'html') location.href = '/export/' + deckPath + '?slides=' + slides;
        else window.open('/deck/' + deckPath + '?view=print&slides=' + slides, '_blank', 'noopener');
      });
    }
    dialog.showModal();
  };

  /* Toolbar. */
  for (const button of document.querySelectorAll('[data-toggle]')) {
    button.addEventListener('click', () => toggle(button.dataset.toggle));
  }
  const actions = { next: () => go(current + 1), prev: () => go(current - 1), present: () => present(!presenting()), grid: () => grid(!body.classList.contains('grid')), export: () => exportDialog(), thumbs: () => remember.set('thumbs', body.classList.toggle('thumbs')) };
  for (const button of document.querySelectorAll('[data-action]')) {
    button.addEventListener('click', () => actions[button.dataset.action]?.());
  }

  /* Keys. */
  document.addEventListener('keydown', (event) => {
    if (event.target.closest('input, textarea, select') || event.metaKey || event.ctrlKey || event.altKey) return;
    if (!lightbox.hidden) { if (event.key === 'Escape') closeLightbox(); return; }
    const onVideo = event.target.closest('video');
    const keys = {
      ArrowRight: () => go(current + 1), ArrowDown: () => go(current + 1), PageDown: () => go(current + 1),
      ' ': () => (onVideo ? null : go(current + 1)), ArrowLeft: () => go(current - 1), ArrowUp: () => go(current - 1),
      PageUp: () => go(current - 1), Home: () => go(0, 1), End: () => go(frames.length - 1, -1),
      h: () => toggle('skipped'),
      g: () => grid(!body.classList.contains('grid')),
      t: () => remember.set('thumbs', body.classList.toggle('thumbs')),
      x: () => exportDialog(),
      p: () => present(!presenting()), Escape: () => presenting() && present(false),
      b: () => toggle('files'), i: () => toggle('info'), n: () => toggle('notes'),
    };
    const action = keys[event.key] || keys[event.key.toLowerCase()];
    if (!action || (onVideo && event.key === ' ')) return;
    event.preventDefault();
    action();
  });
  window.addEventListener('hashchange', () => { const index = fromHash(); if (index !== current) go(index); });

  current = fromHash();
  if (frames.length) {
    show();
    requestAnimationFrame(() => frames[current].scrollIntoView({ block: 'center' }));
  }
})();
