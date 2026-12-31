# 0046. Keynote 6+ tables as current Keynote draws them: old cell records, own text styles, line switches, stored sizes

Status: accepted (2026-12-31).

## Context

On the downloaded ("wild") decks of the measuring machine, 90 of 110 table slides were
really different from Keynote's thumbnails by the blurred score (over 2 %), and the
owner's table slides fared no better (15 of 18). The public corpus has two Keynote 6+
table decks, both drawn well, so the causes had to come from the downloaded decks, read
as numbers only (ADR 0002, the privacy rules of the measuring round) and checked on a few
side-by-side pair images. A census of the 89 Keynote 6+ tables in 35 decks and the pairs
showed, largest first:

- 44 tables (15 decks) keep their rows in the older, pre-BNC record form: we left every
  such cell empty.
- Cells name their own paragraph style (BNC flag `0x40`); we drew every cell in its
  area's text style (the "every cell 52 px" table).
- The table style stores visibility switches next to its strokes; we drew every stored
  stroke, so tables Keynote shows without lines got a full grid.
- 45 tables have a drawable size that differs from their stored row heights and column
  widths by more than 2 pt; we stretched the rows to the drawable, Keynote does not.
- Plain cells lost their line breaks, long words ran out of their cells, and list labels
  in rich cells did not hang.

## Decision

- **Pre-BNC records** (`iwa_cell_old.rs`): versions 3 and 4, fields in ascending flag
  order, 4-byte keys first and the 8-byte value of number and boolean cells after them.
  Text, rich text, numbers, booleans and empty cells are read with their cell and text
  style keys; any other flag keeps only a lone leading cell style key, the value unread.
- **A cell's own text style** (`iwa_cell_text_style.rs`): BNC flag `0x40` and pre-BNC
  `0x4` name a paragraph style in the data store's style table; it replaces the area's
  text style and alignment (rich text runs keep their own).
- **Line switches** (`iwa_table_strokes.rs`): 33 body vertical lines, 34 body horizontal
  lines, 38 the outline, 43 / 44 lines between header column cells; only a stored 0 hides
  a line, custom strokes are drawn regardless. Fields 35, 36, 37, 42, 45 stay unread:
  the probe could not tell what they do, and guessing would hide lines Keynote draws.
- **Stored sizes win** (`TableStyle::natural_size`, `html_table_edges.rs`): a Keynote 6+
  table whose every row height and column width is stored is drawn at those sizes from
  the drawable's top left. The model keeps the drawable's frame as stored, so the
  geometry comparison with libetonyek (which prints that frame) is unchanged. Stored row
  heights are minimums: when the drawable is more than 2 pt taller than the stored rows,
  Keynote grew them for wrapped text, so there the text may grow its row (no clipping);
  elsewhere text stays clipped to the stored height, because our line metrics run a little
  taller than Keynote's and free growth made 32 table slides worse.
- **Cell text in the page**: `white-space:pre-wrap` and `overflow-wrap:break-word` on
  `table.kn td` (as text boxes have), and list labels hang in cells as in text boxes.
- **Banded rows under cell styles**: a cell style's fill covers the band only when the
  style stores it or inherits it from a parent other than its area (a fill unlike the
  area's); pre-BNC records give almost every cell a style key, and taking every inherited
  fill had removed the banding Keynote shows.

## Consequences

- Facts and counts are in `docs/format/keynote-iwa.md` ("Tables", "Table styles"), marked
  "downloaded decks, counts only"; no deck, name or text from them is in the repo.
- The switch meanings rest on a numbers-only line probe over thumbnails of 266 to 356
  pixels, not on a deck that toggles one switch at a time: coverage deck section T asks
  for that deck. Until then 43 and 44 are treated alike, and 35, 36, 42, 45 are open.
- Number cells in pre-BNC records show their value without the format the record names
  (format list, data store field 11), as BNC numbers without a stored format do.
