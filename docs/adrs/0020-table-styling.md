# 0020. Table styling as grid-line segments by area

Status: accepted (2026-12-30)

## Context

Tables rendered as plain grey grids. Keynote styles a table in three layers: a table style
(header rows and columns, footers, banded rows, one stroke per kind of grid line), cell
styles (per area and per cell: fill, text, edge strokes) and, in both formats, explicit
strokes for single grid-line runs (Keynote 6+ "stroke layers", Keynote 4-5
`*-gridline-styles`). libetonyek prints cell fills and a cell's own borders only; Keynote's
previews show the table style's lines too. The public corpus has five Keynote 6+ tables (four
copies of one deck) and a few Keynote 4-5 ones, so not every Keynote 6+ stroke field can be
identified.

## Decision

- **Model.** `Table.style` (`TableStyle`): header row, header column and footer counts,
  stored column widths and row heights, and `GridLines`: one optional `Stroke` per grid-line
  segment (one cell long), `None` = no line. `Cell` gains `fill`, `text_style` and
  `alignment`. Grid lines are `None` (not read) when a table has no style information, and
  renderers then keep their default grid.
- **One resolution for both formats.** Each format reads its table-style strokes into roles
  per area (inner horizontal / vertical, outer border, separator from the body;
  `table_strokes.rs`); the roles become segments, then cell-own and explicit strokes
  override segments in stored order. Segments inside merged cells are removed.
- **Unidentified Keynote 6+ stroke fields draw nothing.** Fields named by cupertino or
  pinned down by the two previews are read; the rest (lines inside header rows among
  them) are left out, and both previews show no line there. This follows "never guess":
  a missing line is a smaller error than an invented one.
- **Rendering.** The HTML `<table>` keeps its cells (text, fills, spans) sized by the stored
  widths and heights; read grid lines are drawn on top as one SVG, equal runs joined into
  one path so dash patterns run on across cells. Cell text is clipped to its row.
- **Differential.** `reports/cell-styles.md` counts table cells whose fill and printed
  borders match libetonyek; the known banding disagreement (libetonyek starts one row
  early, Keynote's previews show otherwise) is logged upstream rather than matched.

## Consequences

- `table-borders-colors.key` (dirs 6-9) goes from about 19% to about 2% different from
  Keynote's thumbnail; Keynote 4-5 header fills and banded rows show.
- New Keynote 6+ decks with footers or several header rows may miss lines until the
  remaining stroke fields are identified from more decks (the private collection can tell).
- Keynote 6+ picture cell fills whose picture is a theme asset fall back to the generic grey.
