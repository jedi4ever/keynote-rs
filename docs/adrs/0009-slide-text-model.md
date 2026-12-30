# 0009. Slide text model and its differential

Status: accepted (2026-12-30)

## Context

Slide text is spread over placeholders, text boxes, shapes, groups, bullets (Keynote 1-3),
tables and comments, differently per generation. libetonyek's `.raw` trace prints text as
`insertText` calls in paragraphs and list elements, notes between `startNotes`/`endNotes`.

## Decision

- `Slide { reference, text: Vec<TextBlock>, notes: Vec<String> }`: one block per visible
  text-bearing object in stored order; a tab is `\t`, a line break inside a paragraph is
  U+2028; U+FFFC anchors and empty paragraphs are dropped.
- Tables and comments are not slide text yet (tables get their own model and differential;
  comments are a separate list later). The oracle reader skips table and comment text too.
- XML character data is kept as XML defines it, including whitespace between inline
  elements; we do not guess which whitespace was indentation.
- Differential: per slide, paragraphs compared as multisets after collapsing whitespace
  (libetonyek emits Keynote 2-3 bullets before the title); notes separately. Verdicts match,
  contained (ours is a subset), differ. Gate: `reports/text-baseline.txt`.

## Consequences

282 of 286 files match. The 4 others are hand-indented test files where libetonyek drops
indentation whitespace inside a paragraph (recorded as a reference quirk, not fixed on our
side). Paragraph order is not checked yet.
