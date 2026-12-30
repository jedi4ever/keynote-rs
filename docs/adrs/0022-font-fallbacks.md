# 0022. Font fallbacks with Keynote's line metrics

Status: accepted (2026-12-30)

## Context

Most decks use Mac fonts (a private set of 65 decks is almost all Helvetica Neue: Medium
titles, regular body). Without them the browser falls back to Arial or Liberation Sans:
the widths match Helvetica Neue regular, but the lines do not (Arial's baseline sits 0.905
em below the line top, Helvetica Neue's about 0.98 em) and Medium titles are about 4%
wider than Arial. Titles drew too high, wrapped and shrank differently, and a cleared bold
flag turned `HelveticaNeue-Medium` into weight 400. Facts in `docs/format/fonts.md`.

## Decision

- The PostScript name decides weight, slant and width (`font_face.rs`); the bold flag only
  makes a lighter face bold, never a named face lighter.
- Our own `@font-face` families, in the page style (`fonts.css`): `kn Helvetica Neue`
  (Arial / Liberation Sans / Arimo faces by `local()`, with `ascent-override: 98%`,
  `descent-override: 21.3%`, no line gap) and `kn Helvetica Neue Medium` (the same at
  `size-adjust: 104%`). They come after the real names in the font stack, so a machine
  with Helvetica Neue uses it unchanged.
- No synthetic weight (stroke or bold): measured, it does not help.
- Print pages run the shrink-to-fit script too, and paragraph spacing shrinks with the text.

## Consequences

Values were chosen by measurement against Keynote's thumbnails (public decks and, as
counts only, the private set: 104% beat 100, 102, 106 and 108%). Other Mac families keep
their plain metric twins until measured; adding one is a `fonts.css` block and a
`fallback_face` arm.
