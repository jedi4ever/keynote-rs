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
  const panes = ['files', 'info', 'notes', 'skipped', 'comments'];
  for (const pane of panes) body.classList.toggle('no-' + pane, !remember.get(pane, pane !== 'notes' && pane !== 'skipped'));
  let recentre = () => {};
  /* Toggling a pane resizes the slides: keep the current one in view. */
  body.classList.toggle('grid', remember.get('grid', false));
  body.classList.toggle('thumbs', remember.get('thumbs', false));

  /* Diff overlay (D): Keynote's thumbnail over the whole slide, as a difference (identical
     areas go black, changes light up), then as a 50% onion skin, then off; remembered. A
     slide without a thumbnail says so while the overlay is on. */
  const overlays = ['off', 'diff', 'onion'];
  const overlayNow = () => overlays.find((mode) => body.classList.contains(mode)) || 'off';
  const overlay = (mode) => {
    for (const m of overlays) body.classList.toggle(m, m === mode && m !== 'off');
    try { localStorage.setItem('kn.overlay', mode); } catch (e) { /* private mode */ }
    for (const button of document.querySelectorAll('[data-action=diff]')) {
      button.textContent = mode === 'onion' ? 'Onion' : 'Diff';
      button.setAttribute('aria-pressed', String(mode !== 'off'));
    }
  };
  const nextOverlay = () => overlay(overlays[(overlays.indexOf(overlayNow()) + 1) % overlays.length]);
  for (const frame of frames) {
    if (frame.querySelector('.thumb-overlay')) continue;
    const note = document.createElement('span');
    note.className = 'no-thumb';
    note.textContent = 'no thumbnail';
    frame.appendChild(note);
  }
  let savedOverlay = 'off';
  try { savedOverlay = localStorage.getItem('kn.overlay') || 'off'; } catch (e) { /* private mode */ }
  overlay(overlays.includes(savedOverlay) ? savedOverlay : 'off');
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

  /* Shrink text to fit: the largest text scale (--k) at which the text fits the box. */
  const shrinkText = () => {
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
  shrinkText();
  if (document.fonts) document.fonts.ready.then(shrinkText);

  /* Fit every slide to the slide area (width and height) from measured sizes; the CSS
     container-unit sizing stays as the fallback for pages without this script. */
  const fit = () => {
    if (!deck || body.classList.contains('print')) return;
    const box = deck.getBoundingClientRect();
    const style = getComputedStyle(deck);
    const padX = parseFloat(style.paddingLeft) + parseFloat(style.paddingRight);
    const padY = parseFloat(style.paddingTop) + parseFloat(style.paddingBottom);
    const grid = body.classList.contains('grid') && !presenting();
    const margin = presenting() ? 0 : 32;
    for (const frame of frames) {
      const slide = frame.querySelector('.slide');
      const w = parseFloat(slide.style.width) || 1024;
      const h = parseFloat(slide.style.height) || 768;
      let width;
      if (grid) width = Math.min(240, box.width - padX - margin);
      else width = Math.min(box.width - padX - margin, (box.height - padY - margin) * (w / h));
      width = Math.max(40, Math.floor(width));
      frame.style.width = width + 'px';
      frame.style.height = Math.floor(width * h / w) + 'px';
      slide.style.transform = 'scale(' + (width / w) + ')';
    }
  };
  if ('ResizeObserver' in window && deck) new ResizeObserver(() => fit()).observe(deck);
  window.addEventListener('resize', fit);
  fit();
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
  /* A movie may hang over the slide's edge: put its play button in the middle of the part
     that shows (layout units, so the slide's scaling does not matter). */
  function centreOnVisible(button, box, slide) {
    if (!slide || box.offsetParent !== slide) return;
    const middle = (start, size, limit) => {
      const from = Math.max(0, start), to = Math.min(limit, start + size);
      return to > from ? (from + to) / 2 - start : size / 2;
    };
    button.style.left = middle(box.offsetLeft, box.offsetWidth, slide.offsetWidth) + 'px';
    button.style.top = middle(box.offsetTop, box.offsetHeight, slide.offsetHeight) + 'px';
  }

  /* Slide view: a Keynote-style play button over each movie's poster instead of the
     browser's controls; the controls come back once it plays. */
  for (const video of document.querySelectorAll('.slide video')) {
    video.controls = false;
    const button = document.createElement('button');
    button.className = 'play';
    button.type = 'button';
    button.setAttribute('aria-label', 'Play movie');
    video.parentElement.appendChild(button);
    centreOnVisible(button, video.parentElement, video.closest('.slide'));
    const start = (event) => {
      event.stopPropagation();
      video.controls = true;
      button.hidden = true;
      video.play().catch(() => {});
    };
    button.addEventListener('click', start);
    video.addEventListener('play', () => { button.hidden = true; video.controls = true; });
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
    /* No address to keep the slide number in when the page has none of its own (the web
       player shows it in a frame without a URL): replaceState throws there. */
    if (frames.length) try { history.replaceState(null, '', '#' + (current + 1)); } catch { /* stay */ }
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
  const go = (index, step = index >= current ? 1 : -1, fresh = false) => {
    if (!frames.length) return;
    const from = current;
    current = shown(index, step);
    show();
    /* Present mode: transitions and builds (viewer_builds.js). */
    if (window.KnAnim) window.KnAnim.arrive(frames, from, current, presenting(), () => nextSlide(), fresh);
    if (!presenting()) {
      following = false;
      frames[current].scrollIntoView({ block: 'center' });
      setTimeout(() => { following = true; }, 600);
    }
    selfPlay();
  };

  /* Show settings (`data-show` on the deck, ADR 0044), read when used: `loop` starts again
     after the last slide, `self-playing` moves on by itself after the stored delays,
     `links-only` ignores clicks and keys, `restart` goes back to the first slide after
     `idle` seconds without input, `autoplay` presents on open. Stored values only: a
     self-playing show without a stored delay waits for the viewer. */
  const settings = () => {
    try { return JSON.parse((deck && deck.dataset.show) || '{}'); } catch (e) { return {}; }
  };
  /* After the last shown slide: the first again when the show loops, else nowhere. */
  const nextSlide = () => {
    const last = shown(frames.length - 1, -1);
    if (presenting() && settings().loop === true && current >= last) go(shown(0, 1), 1, true);
    else go(current + 1);
  };
  let autoTimer = 0;
  const selfPlay = () => {
    clearTimeout(autoTimer);
    const s = settings();
    if (!presenting() || s.kind !== 'self-playing') return;
    const builds = window.KnAnim && window.KnAnim.remaining(frames[current]);
    if (!builds && s.loop !== true && current >= shown(frames.length - 1, -1)) return;
    const wait = builds ? s.build : s.slide;
    if (typeof wait !== 'number') return;
    autoTimer = setTimeout(() => advance(), wait * 1000);
  };
  let idleTimer = 0;
  const idleWatch = () => {
    clearTimeout(idleTimer);
    const s = settings();
    if (!presenting() || s.restart !== true || typeof s.idle !== 'number') return;
    idleTimer = setTimeout(() => go(shown(0, 1), 1, true), s.idle * 1000);
  };
  for (const name of ['keydown', 'pointerdown', 'wheel']) document.addEventListener(name, idleWatch, true);

  /* Next: the current slide's next build in present mode, else the next slide. */
  const advance = () => {
    if (presenting() && window.KnAnim && window.KnAnim.next(frames[current], () => nextSlide())) {
      selfPlay();
      return;
    }
    nextSlide();
  };
  const forward = () => {
    if (presenting() && settings().kind === 'links-only') return;
    advance();
  };

  /* Fit the slides to the resized slide area first: the ResizeObserver runs after this
     animation frame, and centring at the old size leaves the slide partly scrolled out. */
  recentre = () => { fit(); go(current); };
  const grid = (on) => {
    remember.set('grid', body.classList.toggle('grid', on));
    fit();
    requestAnimationFrame(() => go(current));
  };

  const present = (on) => {
    body.classList.toggle('present', on);
    fit();
    if (on && document.documentElement.requestFullscreen && !document.fullscreenElement) {
      document.documentElement.requestFullscreen().catch(() => {});
    }
    if (!on && document.fullscreenElement) document.exitFullscreen().catch(() => {});
    go(current);
    idleWatch();
  };
  document.addEventListener('fullscreenchange', () => {
    if (!document.fullscreenElement && presenting()) present(false);
  });

  /* Which slide is in view while scrolling. */
  /* While scrolling: the shown slide nearest the middle of the slide area becomes current
     (once per animation frame), so the info and notes panes follow the scroll. */
  let scrollPending = false;
  const track = () => {
    scrollPending = false;
    if (!following || presenting() || !frames.length) return;
    const box = deck.getBoundingClientRect();
    const middle = box.top + box.height / 2;
    let index = -1;
    let best = Infinity;
    frames.forEach((frame, i) => {
      const r = frame.getBoundingClientRect();
      if (r.height === 0 || r.bottom < box.top || r.top > box.bottom) return;
      const distance = r.top <= middle && r.bottom >= middle ? 0 : Math.min(Math.abs(r.top - middle), Math.abs(r.bottom - middle));
      if (distance < best) { best = distance; index = i; }
    });
    if (index >= 0 && index !== current) { current = index; show(); }
  };
  if (deck) {
    deck.addEventListener('scroll', () => {
      if (!scrollPending) { scrollPending = true; requestAnimationFrame(track); }
    }, { passive: true });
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
    if (presenting() && !event.target.closest('video, a, button')) forward();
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
  const actions = { next: () => forward(), prev: () => go(current - 1), present: () => present(!presenting()), grid: () => grid(!body.classList.contains('grid')), export: () => exportDialog(), thumbs: () => remember.set('thumbs', body.classList.toggle('thumbs')), diff: () => nextOverlay() };
  for (const button of document.querySelectorAll('[data-action]')) {
    button.addEventListener('click', () => actions[button.dataset.action]?.());
  }

  /* Keys. */
  document.addEventListener('keydown', (event) => {
    if (event.target.closest('input, textarea, select') || event.metaKey || event.ctrlKey || event.altKey) return;
    if (!lightbox.hidden) { if (event.key === 'Escape') closeLightbox(); return; }
    const onVideo = event.target.closest('video');
    const keys = {
      ArrowRight: () => forward(), ArrowDown: () => forward(), PageDown: () => forward(),
      ' ': () => (onVideo ? null : forward()), ArrowLeft: () => go(current - 1), ArrowUp: () => go(current - 1),
      PageUp: () => go(current - 1), Home: () => go(0, 1), End: () => go(frames.length - 1, -1),
      h: () => toggle('skipped'),
      g: () => grid(!body.classList.contains('grid')),
      t: () => remember.set('thumbs', body.classList.toggle('thumbs')),
      d: () => nextOverlay(),
      x: () => exportDialog(),
      p: () => present(!presenting()), Escape: () => presenting() && present(false),
      b: () => toggle('files'), i: () => toggle('info'), n: () => toggle('notes'), c: () => toggle('comments'),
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
    if (settings().autoplay === true) present(true);
  }
})();
