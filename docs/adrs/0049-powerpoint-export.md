# 0049. PowerPoint export: our own writer crate, a mapping crate, level 1

Status: accepted (2027-01-01).

## Context

The owner asked for a PowerPoint export. A spike (outside the repository) compared four
Rust pptx libraries with a small writer of our own on one test deck of ten features (slide
size; text runs, alignment and line spacing; two-level lists; picture crop, rotation and
opacity; bezier paths, gradients, dashes and shadows; tables with merges and per-side
borders; backgrounds; notes; links; movies). Only the own writer expressed all ten
features and passed the ECMA-376 schema check without injecting raw XML, with no new
dependency (the `zip` crate the workspace has), permissive by construction and building
for wasm32. The libraries that could express everything needed raw XML for exactly what
Keynote needs most (custom paths, picture opacity) or failed the licence or wasm checks.
Real corpus slides converted in the spike showed that the work is the mapping, not the
packaging. The owner chose the own writer, in crates of their own.

## Decision

- **`crates/pptx-writer`** writes a `.pptx` package from a small model of its own
  (`Presentation`, `Slide`, `Shape`, `TextBody`, `Paragraph`, `Run`, `Picture`, `Table`,
  `Movie`, fills, lines, shadows, reflections, paths). It knows nothing about Keynote, has
  its own version (0.1.0), licence and README, depends only on `zip`, has no `unsafe`,
  keeps every value inside what the schemas allow (no input makes it panic; a slide size
  PowerPoint cannot open is an `Error`), and stores each distinct picture or movie once.
  Its tests need nothing else: they unzip the package and read it back (well-formed
  parts, content types, relationships, and what a user would notice). Moving it into a
  repository of its own is a copy of the folder.
  Deliberately left out of 0.1: masters, layouts, themes and placeholders of the caller's
  own, charts, SmartArt, groups, animations and transitions, embedded fonts, comments,
  links to slides, reading files.
- **`crates/keynote-pptx`** maps a `keynote::Presentation` to that model, one module per
  kind of object in drawing order (slide size, backgrounds, text boxes, runs, paragraphs,
  shapes, pictures, movies, tables, notes, links). It uses `keynote-render` only for
  `browser_bytes` (TIFF and PDF pictures as PNG).
- **Level 1: static slides.** Every object is placed directly on its slide in the
  slide's drawing order, the master's objects under the slide's own, one blank master and
  layout in the file. Skipped slides stay in the file, hidden.
- **Nothing is dropped silently.** Builds, transitions, charts (not drawn in this round),
  comments, pictures and movies not in the file or in formats PowerPoint does not take,
  theme pictures without a stand-in, text shadows, outlined text, right indents and
  picture bullets are counted and printed by `kn pptx` as one line on standard error.
- **Mapping decisions where PowerPoint has no equivalent** (each in `docs/pptx.md`):
  - contact and curved shadows: drop shadows with the same offset and blur (counted);
  - Instant Alpha cut-outs: the picture's custom geometry, sub-paths turned so that the
    even-odd outline fills the same under the non-zero rule (ONLYOFFICE fills by non-zero;
    PowerPoint's rule is not verified);
  - tinted picture fills: the model has no tint on picture fills, so nothing to map;
  - theme stand-ins: the reader's measured colours arrive as colours; pictures without
    one are grey, as in the HTML renderer (counted);
  - title case: the text itself capitalised (DrawingML has all and small capitals only);
  - auto-growing text boxes: an estimated height (half an em per character, 1.2 em lines
    times the line spacing, wrapped at the inner width), placed around the stored top by
    vertical alignment, with `spAutoFit` so PowerPoint recomputes it on editing; boxes of
    width 0 span the slide's width from their point by alignment, as the renderer does;
  - reflections: `a:reflection` from the stored opacity, fading over the renderer's reach
    (0.37 of the height, at most 110 points);
  - line-end marks: filled or outlined shapes of their own, placed by the model
    (DrawingML's three preset sizes cannot match Keynote's marks);
  - dash patterns: the nearest preset dash (ONLYOFFICE draws custom dashes solid);
  - paragraph spacing: Keynote keeps the larger of one paragraph's space after and the
    next one's space before, PowerPoint adds both: the space before written is what is
    left;
  - list labels: bullets as `buChar` with the list style's font, colour and size; numbers
    as text and a tab (Keynote stores them formatted); text indents by the renderer's
    rule;
  - table grid lines: each cell edge taken from the segment it sits on and written on
    both cells sharing it (consumers differ in which neighbour wins);
  - a shape of height 0 painted and followed by its text: the text box painted with it
    (the renderer's grown box).
- **Checking outside the Rust tests.** `tools/pptx/` holds a package check, an ECMA-376
  Transitional schema check and an ONLYOFFICE render (Document Builder's converter in a
  throwaway `debian:bookworm-slim` container; AGPL, run as a separate program, never
  linked or shipped). `setup.sh` fetches the schemas from Ecma International and
  ONLYOFFICE from its releases into a git-ignored folder; `make pptx-check` runs the
  checks on the writer's examples and every public deck; neither is part of `make check`.
  The checker was shown to fail on broken files (a slide cut in half, a missing part, no
  content types, schema order) before its passes were trusted. ONLYOFFICE is lenient, so
  the schema check is the gate; the render is for looking and for
  `tools/pptx/compare.py`, which scores the renders against Keynote's thumbnails as the
  HTML renderer is scored.

## Consequences

- The export works without a browser and builds for wasm32, but text is laid out by the
  program that opens the file, with the deck's font names: where the font is missing or
  measures differently, lines wrap differently (as in our HTML).
- ONLYOFFICE is not PowerPoint. It draws no shadow blur and draws custom dashes solid;
  PowerPoint may still ask to repair files neither checker faults. A pass with real
  PowerPoint (or Keynote importing the file) is the open check.
- Model facts the export would need and the reader does not provide are listed in the
  round's report, not added here: this work changes neither the reader nor the renderer.
