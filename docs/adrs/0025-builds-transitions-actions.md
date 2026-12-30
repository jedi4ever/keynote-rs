# 0025. Builds, transitions and actions

Status: accepted (2026-12-30)

## Context

Keynote stores how a show plays: a transition per slide and builds (object animations) in
play order. Nothing of it was read. Facts are thin: libetonyek prints none of it, the public
corpus holds one deck of transitions (`4/transitions.key`) and two builds per Keynote 2-5
`media.key`; the Keynote 6+ structure comes from a counts-only census of the private set
(`docs/format/apxl-animation.md`, `docs/format/keynote-iwa.md`).

## Decision

- **Model (additive).** `Slide::transition: Option<Transition>` (kind as stored, effect
  family, duration, delay, automatic, raw direction code) and `Slide::builds: Vec<Build>` in
  play order (targets, `BuildKind` in / out / action, effect name as stored and family,
  `Delivery`, duration, delay, `Trigger` on click / after previous / with previous).
  `Effect` is a small family enum (appear, dissolve, move in, push, reveal, wipe, scale,
  media start, emphasis, other); the raw name is always kept.
- **Targets are layers.** A build names a drawable; the reader records which `Layer`s
  (shape, media, text, table) each drawable became, so a shape with text targets both. A
  build of an object not on the slide is left out. Keynote 2-5 XML has no drawing order
  yet, so layers (not positions in `Slide::order`) are the stable reference.
- **Unknowns stay raw or unread.** Direction codes are kept, not decoded; Keynote 6+
  automatic transitions and directions are not read (no sample); one build is read per
  chunk; by-paragraph delivery plays as all at once.
- **Object actions and hyperlinks** are not modelled: no drawable in either corpus stores a
  link (only text does, already read as runs).
- **Viewer.** `html.rs` puts a `data-anim` JSON attribute on each slide frame and wraps
  built objects in `div.layer[data-layer]` (`display: contents`, so the static page and the
  thumbnail comparison are unchanged). `viewer_builds.js`, served before `viewer.js` as one
  `VIEWER_JS` (and concatenated the same way into the web player), plays them only in
  present mode: build-ins start hidden, a click or arrow plays the next click step,
  after/with builds chain with their delays, build-outs hide, actions pulse, movie builds
  start the movie. Transitions are approximated on the arriving slide with the Web
  Animations API (fade; push, move in and reveal slide in; wipe; scale), every other kind
  fades; `prefers-reduced-motion` turns motion off. Going back shows a slide fully built.
  Outside present mode every object shows, as in Keynote's editor and thumbnails.

## Consequences

The info pane and Markdown list each slide's transition and builds. New effect names only
need a family match in `Effect::of`. Decoding direction codes, by-paragraph delivery and
Keynote 6+ transition timing need decks that use them.
