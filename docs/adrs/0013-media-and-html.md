# 0013. Media model and HTML renderer

Status: accepted (2026-12-30)

## Context

Seeing results needs pictures and movies and a renderer. Keynote stores pictures with
crops and adjusted versions, movies with posters, and positions objects in groups
relative to the group (from Keynote 3 on). Browsers already lay out styled text.

## Decision

- `Slide::media`: `Media { kind (Image, Movie), frame, entry, poster, crop }`. `entry` and
  `poster` are package entry names, read with `Presentation::read_entry`, so opening a
  deck never loads media data. `crop` is relative to `frame`; `visible_frame()` gives the
  visible part on the slide. Pictures use the adjusted version Keynote shows.
- A new crate `keynote-render` renders HTML: one box per slide at the stored size (one CSS
  pixel per point), objects absolutely positioned, media first, then text, then tables.
  The browser wraps text. Pictures and movies are loaded through a caller-supplied URL
  mapping, so the same HTML serves files written to disk (`kn html`) and a server.
- The media differential compares per slide (type, visible frame, data hash) with
  libetonyek's `drawGraphicObject`.

## Consequences

24/29 files with media match. Not drawn yet: master slide content, backgrounds, shapes,
rotation, TIFF in browsers other than Safari. Line breaks can differ from Keynote's.
