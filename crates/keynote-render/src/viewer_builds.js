/* Keynote viewer, present mode: slide transitions and builds (ADR 0025, 0034). Each slide's
   `data-anim` holds its transition (t) and builds (b); built objects are wrapped in
   `.layer[data-layer]` elements without a box of their own, and built text marks its
   paragraphs `[data-p][data-lv]`. Outside present mode every object shows, as in Keynote's
   slide editor and thumbnails. Loaded before viewer.js. */
(() => {
  'use strict';
  const reduced = () => window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const states = new WeakMap();
  const data = (frame) => {
    try { return JSON.parse(frame.dataset.anim || '{}'); } catch (e) { return {}; }
  };
  const wrappers = (frame, name) => Array.from(frame.querySelectorAll('.layer[data-layer="' + name + '"]'));
  const allWrappers = (frame) => Array.from(frame.querySelectorAll('.layer[data-layer]'));
  const paragraphs = (wrapper) => Array.from(wrapper.querySelectorAll('[data-p]'));

  /* The paragraph groups of a text delivered step by step (p): one paragraph each, or a
     top-level paragraph with the deeper ones after it (group). Empty: not text. */
  const groups = (frame, build) => {
    if (!build.p) return [];
    const out = [];
    for (const name of build.l) {
      for (const wrapper of wrappers(frame, name)) {
        for (const p of paragraphs(wrapper)) {
          const level = Number(p.dataset.lv || 0);
          const top = out.length ? Number(out[out.length - 1][0].dataset.lv || 0) : 0;
          if (build.p === 'group' && out.length && level > top) out[out.length - 1].push(p);
          else out.push([p]);
        }
      }
    }
    return out;
  };

  /* One entry per paragraph step: a build that is not chunked (no c) plays its first step
     on its own trigger, each later one on a click or, with i, after the previous plus i.
     A chunk (c: [index, count]) plays step `index`; the last chunk plays every step left. */
  const expand = (frame, builds) => {
    const out = [];
    for (const build of builds) {
      const all = groups(frame, build);
      if (!all.length) { out.push(build); continue; }
      /* Objects of the build without paragraphs (a text's shape) go with the first step. */
      const plain = build.l.filter((name) => !wrappers(frame, name).some((w) => paragraphs(w).length));
      let from = 0, to = all.length;
      if (build.c) {
        from = Math.min(build.c[0], all.length);
        to = build.c[0] === build.c[1] - 1 ? all.length : Math.min(from + 1, all.length);
        if (from >= to) { out.push(Object.assign({}, build, { l: [], s: [] })); continue; }
      }
      for (let n = from; n < to; n++) {
        const later = n > from;
        const g = !later ? build.g : (build.c || build.i === undefined ? 'click' : 'after');
        const w = !later ? build.w : (build.i || 0);
        const l = n === 0 ? plain : [];
        out.push(Object.assign({}, build, { g, w, l, s: all[n], h: all.slice(0, n).flat() }));
      }
    }
    return out;
  };

  /* Click steps: a click build opens a step, after/with builds join the open one; builds
     before the first click build form step 0, played when the slide arrives. */
  const steps = (builds) => {
    const out = [];
    for (const build of builds) {
      if (build.g === 'click' || !out.length) out.push({ auto: build.g !== 'click', builds: [] });
      out[out.length - 1].builds.push(build);
    }
    return out;
  };

  /* Where a moving effect starts, from its direction (r: the way it moves, so `lr` starts
     off the left edge), `far` beyond the edge; builds move left to right when unknown. */
  const offset = (r, far) => {
    const x = { l: '-' + far, r: far, '': '0' }, y = { t: '-' + far, b: far, '': '0' };
    const codes = { lr: ['l', ''], rl: ['r', ''], tb: ['', 't'], bt: ['', 'b'],
      tlbr: ['l', 't'], trbl: ['r', 't'], bltr: ['l', 'b'], brtl: ['r', 'b'] };
    const [h, v] = codes[r] || codes.lr;
    return x[h] + ' ' + y[v];
  };
  const wipes = {
    lr: 'inset(0 100% 0 0)', rl: 'inset(0 0 0 100%)', tb: 'inset(0 0 100% 0)', bt: 'inset(100% 0 0 0)',
  };
  const turns = { lr: 'rotateY(-90deg)', rl: 'rotateY(90deg)', tb: 'rotateX(90deg)', bt: 'rotateX(-90deg)' };
  const scales = { up: '0.5', down: '0.5', out: '0.5', in: '1.5' };
  const inFrames = (effect, r, far) => {
    switch (effect) {
      case 'movein': case 'push': case 'reveal':
        return [{ translate: offset(r, far || '120%') }, { translate: '0 0' }];
      case 'wipe':
        return [{ clipPath: wipes[r] || 'inset(0 100% 0 0)' }, { clipPath: 'inset(0 0 0 0)' }];
      case 'iris':
        return [{ clipPath: 'circle(0% at 50% 50%)' }, { clipPath: 'circle(75% at 50% 50%)' }];
      case 'scale':
        return [{ scale: scales[r] || '0', opacity: 0 }, { scale: '1', opacity: 1 }];
      case 'cube': case 'flip':
        return [{ transform: 'perspective(1200px) ' + (turns[r] || turns.rl), opacity: 0 },
          { transform: 'perspective(1200px) rotateY(0deg)', opacity: 1 }];
      case 'spin':
        return [{ rotate: '-360deg', scale: '0', opacity: 0 }, { rotate: '0deg', scale: '1', opacity: 1 }];
      case 'dissolve': case 'other':
        return [{ opacity: 0 }, { opacity: 1 }];
      default:
        return null; /* appear: at once */
    }
  };
  const emphasis = [{ scale: '1' }, { scale: '1.15' }, { scale: '1' }];
  const animate = (element, keyframes, seconds) => {
    if (!keyframes || !element.animate || reduced() || seconds <= 0) return null;
    return element.animate(keyframes, { duration: seconds * 1000, easing: 'ease-in-out' });
  };

  /* Shows or hides one element (a built object's wrapper or one of its paragraphs). */
  const show = (element, on) => { element.style.visibility = on ? '' : 'hidden'; };

  /* One build, now: show (in), hide (out), pulse (action) or start a movie. A paragraph
     step (s) works on its paragraphs only; highlighted delivery dims the earlier ones (h). */
  const apply = (frame, build, instant) => {
    const seconds = instant ? 0 : build.d;
    const keyframes = inFrames(build.e, build.r);
    if (build.s) {
      for (const p of build.s) {
        if (build.k === 'in') { show(p, true); p.style.opacity = ''; animate(p, keyframes, seconds); }
        else if (build.k === 'out') {
          const running = animate(p, keyframes ? [...keyframes].reverse() : null, seconds);
          const hide = () => show(p, false);
          if (running) running.finished.then(hide, hide); else hide();
        } else animate(p, emphasis, seconds);
      }
      if (build.p === 'hilite' && build.k === 'in') for (const p of build.h || []) p.style.opacity = '0.4';
    }
    for (const name of build.l) {
      for (const wrapper of wrappers(frame, name)) {
        const children = Array.from(wrapper.children);
        if (build.e === 'media') {
          for (const video of wrapper.querySelectorAll('video')) if (!instant) video.play().catch(() => {});
          if (build.k === 'in') show(wrapper, true);
          continue;
        }
        if (build.k === 'in') {
          show(wrapper, true);
          for (const child of children) animate(child, keyframes, seconds);
        } else if (build.k === 'out') {
          const back = keyframes ? [...keyframes].reverse() : null;
          const running = children.map((child) => animate(child, back, seconds)).filter(Boolean);
          const hide = () => show(wrapper, false);
          if (running.length) running[0].finished.then(hide, hide); else hide();
        } else {
          for (const child of children) animate(child, emphasis, seconds);
        }
      }
    }
  };

  const clear = (frame) => {
    const state = states.get(frame);
    if (state) for (const timer of state.timers) clearTimeout(timer);
    states.delete(frame);
    for (const element of frame.querySelectorAll('.layer, .layer > *, .layer [data-p], .slide')) {
      if (element.getAnimations) for (const a of element.getAnimations()) a.cancel();
    }
    if (frame.getAnimations) for (const a of frame.getAnimations()) a.cancel();
  };
  /* Every object shown, nothing pending (outside present mode). */
  const reset = (frame) => {
    clear(frame);
    for (const wrapper of allWrappers(frame)) {
      show(wrapper, true);
      for (const p of paragraphs(wrapper)) { show(p, true); p.style.opacity = ''; }
    }
  };
  /* The state after every build (arriving backwards). */
  const finish = (frame) => {
    reset(frame);
    for (const build of expand(frame, data(frame).b || [])) apply(frame, build, true);
    states.set(frame, { steps: [], next: 0, timers: [], pending: [] });
  };

  /* Plays step `index`: start times chain from the step's start (after: the previous
     build's end, with: its start, each plus its delay). */
  const play = (frame, state, index, offset, advance) => {
    let start = offset, end = offset;
    for (const [n, build] of state.steps[index].builds.entries()) {
      const at = n === 0 || build.g === 'after' ? end + build.w : start + build.w;
      start = at; end = at + build.d;
      const run = () => { state.pending = state.pending.filter((b) => b !== build); apply(frame, build, false); };
      state.pending.push(build);
      state.timers.push(setTimeout(run, reduced() ? 0 : at * 1000));
    }
    state.next = index + 1;
    if (state.next >= state.steps.length) automatic(frame, state, end, advance);
  };
  /* An automatic transition moves on after the last build and its delay. */
  const automatic = (frame, state, after, advance) => {
    const t = data(frame).t;
    if (t && t.a) state.timers.push(setTimeout(advance, (after + t.w) * 1000));
  };
  /* Hides what the slide's builds bring in and plays its first step when automatic. The
     caller resets the frame first (before starting the transition, which a reset cancels). */
  const enter = (frame, delay, advance) => {
    const builds = expand(frame, data(frame).b || []);
    const state = { steps: steps(builds), next: 0, timers: [], pending: [] };
    states.set(frame, state);
    /* An object (or paragraph) whose first build brings it in starts hidden. */
    const seen = new Set();
    for (const build of builds) {
      if (build.s) {
        for (const p of build.s) {
          if (!seen.has(p) && build.k === 'in') show(p, false);
          seen.add(p);
        }
      }
      for (const name of build.l) {
        if (seen.has(name)) continue;
        if (build.k === 'in' && build.e !== 'media') for (const w of wrappers(frame, name)) show(w, false);
        seen.add(name);
      }
    }
    if (state.steps.length && state.steps[0].auto) play(frame, state, 0, delay, advance);
    else if (!state.steps.length) automatic(frame, state, delay, advance);
  };

  /* Slide transition, approximated on the arriving slide: moving effects come in along
     their stored direction (r: the way the content moves, so `lr` enters from the left;
     from the right when unknown), wipes uncover along it, cubes and flips turn about it,
     scale and iris grow, the rest fade. */
  const transition = (from, to) => {
    const t = data(from).t;
    if (!t || reduced()) return 0;
    const slide = to.querySelector('.slide');
    const moves = { push: 1, movein: 1, reveal: 1, cube: 1, flip: 1 };
    if (moves[t.e] && slide) animate(slide, inFrames(t.e, t.r || 'rl', '100%'), t.d);
    else if (t.e === 'wipe') animate(to, inFrames('wipe', t.r || 'rl'), t.d);
    else if (t.e === 'scale' || t.e === 'iris') animate(to, inFrames(t.e, t.r || 'up'), t.d);
    else if (t.e !== 'appear') animate(to, [{ opacity: 0 }, { opacity: 1 }], t.d);
    return t.d;
  };

  window.KnAnim = {
    /* After the viewer moved from slide `from` to `to` (indices into `all`). */
    /* `fresh`: play the slide from its start even when arriving backwards (a loop). */
    arrive(all, from, to, presenting, advance, fresh) {
      for (const frame of all) if (!presenting || frame !== all[to]) reset(frame);
      if (!presenting || !all[to]) return;
      if (to === from && !fresh && states.has(all[to])) return; /* a refit, not a move */
      reset(all[to]);
      if (to === from + 1 || (fresh && all[from])) enter(all[to], transition(all[from], all[to]), advance);
      else if (to < from) finish(all[to]);
      else enter(all[to], 0, advance);
    },
    /* Whether the slide still has a build to play (self-playing shows wait the build
       delay for it, else the slide delay). */
    remaining(frame) {
      const state = states.get(frame);
      return Boolean(state) && (state.pending.length > 0 || state.next < state.steps.length);
    },
    /* A click: ends the running step at once, else plays the next; false when the slide
       has no step left (the viewer then moves on). */
    next(frame, advance) {
      const state = states.get(frame);
      if (!state) return false;
      if (state.pending.length) {
        for (const timer of state.timers) clearTimeout(timer);
        state.timers = [];
        for (const build of state.pending.splice(0)) apply(frame, build, true);
        if (state.next >= state.steps.length) automatic(frame, state, 0, advance);
        return true;
      }
      if (state.next >= state.steps.length) return false;
      play(frame, state, state.next, 0, advance);
      return true;
    },
  };
})();
