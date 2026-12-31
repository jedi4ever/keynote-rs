# 0030. Keynote 1 read into the shared model; compared where libetonyek prints the fact

Status: accepted (2026-12-31).

## Context

Keynote 1 decks (`presentation.apxl`) were read for slide text, notes, master names and the
title/body frames only: no styles, shapes, pictures, backgrounds or tables. Their XML is not
the Keynote 2-5 schema: styles are plain attributes on each object (`font-size`,
`stroke-color`, `fill-style`, ...), defaults come from prototype objects (the theme's and
each master's `prototype-drawables`, `prototype-bullets`, `prototype-plugins`), objects sit
in one `drawables` list, and tables are a plug-in (`application/apple-sticks`) with a grid of
nodes and segments. The facts are in `docs/format/apxl1.md`.

libetonyek's trace, the differential oracle, prints Keynote 1 text with its styles and
frames, master backgrounds, shapes and lines, and master pictures, but it prints **no
tables** (the plug-in data is skipped) and **no lists** (bullets come out as plain
paragraphs).

## Decision

- Keynote 1 gets its own small reader (`apxl1_*.rs`) that fills the shared model (`Slide`,
  `Master`, `TextBlock`, `Paragraph`, `Shape`, `Media`, `Table`, `Fill`), so the HTML
  renderer and every other output draw it unchanged. A slide is read the Keynote 1 way when
  it names its master with `master-slide-id`, or holds `drawables` or `bullet`s and no
  `page`; everything else takes the Keynote 2-5 path untouched. Keynote 2-5 helpers are
  reused where the XML has the same shape (path syntax, frame attributes, table grid and
  cell model, shape bounds).
- Style lookup is an ordered chain: the object, then the master's prototype of its kind,
  then the theme's. Geometry is never inherited.
- Text keeps its stored order in `Slide::text` (text boxes, title, body, as before);
  `Slide::order` gives the drawing order, with the title and body drawn where their
  `title` / `body` elements stand in `drawables`.
- Differential comparisons are extended to Keynote 1 where the trace has the fact:
  - **styles**: now compared (both decks match);
  - **backgrounds**: libetonyek prints a Keynote 1 background on the `startMasterSlide`
    right before each slide, so the oracle takes that fill for the slide;
  - **shapes**: Keynote 1 lines are printed as `drawPolyline`; for Keynote 1 those count as
    shapes (`M x y L x y`), as our lines do.
- Where the trace does not have the fact, the comparison compares what it prints:
  - **geometry**: for Keynote 1 the table frames are left out (libetonyek prints none) and
    the text frames are compared as before, so `1/test1.key` stays compared and stays Same;
  - **tables** and **lists**: Keynote 1 decks are not rows there (they were not before
    either: we read no Keynote 1 tables or labels). Tables and bullet labels are checked
    against Keynote's own thumbnails instead.

## Consequences

- Baselines rise: styles 284 -> 286, backgrounds 279 -> 281, shapes 104 -> 105; geometry
  stays 283 (`1/test2.key` still differs by libetonyek's 199 pt width for a 199.5 pt text
  box), no other number moves.
- Keynote 1 thumbnails (`thumbs/stN.tiff`) are now read, so the thumbnail comparison scores
  the 5 Keynote 1 slides; the public set grows by those 5 slides.
- A Keynote 1 deck with a table or bullets has no libetonyek check for them: a regression
  there shows only in the builder tests and the thumbnail score.
