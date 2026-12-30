/* Keynote viewer, present mode: slide transitions and builds (ADR 0025). Each slide's
   `data-anim` holds its transition (t) and builds (b); built objects are wrapped in
   `.layer[data-layer]` elements without a box of their own. Outside present mode every
   object shows, as in Keynote's slide editor and thumbnails. Loaded before viewer.js. */
(() => {
  'use strict';
  const reduced = () => window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const states = new WeakMap();
  const data = (frame) => {
    try { return JSON.parse(frame.dataset.anim || '{}'); } catch (e) { return {}; }
  };
  const wrappers = (frame, name) => Array.from(frame.querySelectorAll('.layer[data-layer="' + name + '"]'));
  const allWrappers = (frame) => Array.from(frame.querySelectorAll('.layer[data-layer]'));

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

  const frames = {
    in: {
      dissolve: [{ opacity: 0 }, { opacity: 1 }], other: [{ opacity: 0 }, { opacity: 1 }],
      movein: [{ translate: '-120% 0' }, { translate: '0 0' }], push: [{ translate: '-120% 0' }, { translate: '0 0' }],
      reveal: [{ translate: '-120% 0' }, { translate: '0 0' }],
      wipe: [{ clipPath: 'inset(0 100% 0 0)' }, { clipPath: 'inset(0 0 0 0)' }],
      scale: [{ scale: '0', opacity: 0 }, { scale: '1', opacity: 1 }],
    },
    emphasis: [{ scale: '1' }, { scale: '1.15' }, { scale: '1' }],
  };
  const animate = (element, keyframes, seconds) => {
    if (!keyframes || !element.animate || reduced() || seconds <= 0) return null;
    return element.animate(keyframes, { duration: seconds * 1000, easing: 'ease-in-out' });
  };

  /* One build, now: show (in), hide (out), pulse (action) or start a movie. */
  const apply = (frame, build, instant) => {
    const seconds = instant ? 0 : build.d;
    for (const name of build.l) {
      for (const wrapper of wrappers(frame, name)) {
        const children = Array.from(wrapper.children);
        if (build.e === 'media') {
          for (const video of wrapper.querySelectorAll('video')) if (!instant) video.play().catch(() => {});
          if (build.k === 'in') wrapper.style.visibility = '';
          continue;
        }
        if (build.k === 'in') {
          wrapper.style.visibility = '';
          for (const child of children) animate(child, frames.in[build.e], seconds);
        } else if (build.k === 'out') {
          const keyframes = frames.in[build.e] ? [...frames.in[build.e]].reverse() : null;
          const running = children.map((child) => animate(child, keyframes, seconds)).filter(Boolean);
          const hide = () => { wrapper.style.visibility = 'hidden'; };
          if (running.length) running[0].finished.then(hide, hide); else hide();
        } else {
          for (const child of children) animate(child, frames.emphasis, seconds);
        }
      }
    }
  };

  const clear = (frame) => {
    const state = states.get(frame);
    if (state) for (const timer of state.timers) clearTimeout(timer);
    states.delete(frame);
    for (const element of frame.querySelectorAll('.layer, .layer > *, .slide')) {
      if (element.getAnimations) for (const a of element.getAnimations()) a.cancel();
    }
    if (frame.getAnimations) for (const a of frame.getAnimations()) a.cancel();
  };
  /* Every object shown, nothing pending (outside present mode). */
  const reset = (frame) => {
    clear(frame);
    for (const wrapper of allWrappers(frame)) wrapper.style.visibility = '';
  };
  /* The state after every build (arriving backwards). */
  const finish = (frame) => {
    reset(frame);
    for (const build of data(frame).b || []) apply(frame, build, true);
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
  const enter = (frame, delay, advance) => {
    reset(frame);
    const builds = data(frame).b || [];
    const state = { steps: steps(builds), next: 0, timers: [], pending: [] };
    states.set(frame, state);
    /* An object whose first build brings it in starts hidden. */
    const seen = new Set();
    for (const build of builds) {
      for (const name of build.l) {
        if (seen.has(name)) continue;
        if (build.k === 'in' && build.e !== 'media') for (const w of wrappers(frame, name)) w.style.visibility = 'hidden';
        seen.add(name);
      }
    }
    if (state.steps.length && state.steps[0].auto) play(frame, state, 0, delay, advance);
    else if (!state.steps.length) automatic(frame, state, delay, advance);
  };

  /* Slide transition, approximated on the arriving slide: fade (default), push / move in /
     reveal from the right, wipe from the right, scale up. */
  const transition = (from, to) => {
    const t = data(from).t;
    if (!t || reduced()) return 0;
    const slide = to.querySelector('.slide');
    const moves = { push: 1, movein: 1, reveal: 1 };
    if (moves[t.e] && slide) animate(slide, [{ translate: '100% 0' }, { translate: '0 0' }], t.d);
    else if (t.e === 'wipe') animate(to, [{ clipPath: 'inset(0 0 0 100%)' }, { clipPath: 'inset(0 0 0 0)' }], t.d);
    else if (t.e === 'scale') animate(to, [{ scale: '0.5', opacity: 0 }, { scale: '1', opacity: 1 }], t.d);
    else if (t.e !== 'appear') animate(to, [{ opacity: 0 }, { opacity: 1 }], t.d);
    return t.d;
  };

  window.KnAnim = {
    /* After the viewer moved from slide `from` to `to` (indices into `all`). */
    arrive(all, from, to, presenting, advance) {
      for (const frame of all) if (!presenting || frame !== all[to]) reset(frame);
      if (!presenting || !all[to]) return;
      if (to === from && states.has(all[to])) return; /* a refit, not a move */
      if (to === from + 1) enter(all[to], transition(all[from], all[to]), advance);
      else if (to < from) finish(all[to]);
      else enter(all[to], 0, advance);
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
