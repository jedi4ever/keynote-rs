# 0040. Table extras: merged cells in Keynote 6+, cell formats, controls, formulas, highlights

Status: accepted (2026-12-31).

## Context

A survey of other Keynote projects (owner's request: do every gap) listed merged cells in
Keynote 6+ tables, cell formats (number, currency, date, custom), formulas, conditional
highlighting, cell controls (checkbox, star rating, slider, stepper, pop-up), header and
footer rows and columns, and table names and captions. We read Keynote 2-5 merges and
header areas already; Keynote 6+ merges were known only as a hint (cupertino notes) and
none of the other extras were read. No public Keynote 6+ deck holds a merged cell, a
formatted number, a control or a rule; libetonyek prints none of these facts for Keynote
(it prints formats and formulas for Numbers files only, which `kn` does not open).

## Decision

- **Evidence from public Numbers files.** Keynote and Numbers tables are the same archives
  (table model 6001, tiles 6002, data lists 6005, cell styles 6004). The facts are read
  from public Numbers files that carry Apple's own `preview.jpg`: libetonyek's corpus
  (`Numbers/5`, `Numbers/6`) and cupertino-files fixtures (licensed data, downloaded to the
  scratch folder, never committed). Each fact in `docs/format/keynote-iwa.md` names the
  file and what its preview shows. The Keynote side is asked for in coverage deck slides
  71-76 (and 18 for merges).
- **Merged cells (Keynote 6+)** come from the model's merge formulas (field 47): each range
  node names first and last column and row. They are applied after the rows are placed
  (`TableGrid::merge`); a range outside the grid or overlapping another is skipped. The
  renderer already draws spans (`rowspan` / `colspan`).
- **The model.** `Cell` moves to `table_cell.rs` and gains `format: Option<CellFormat>`,
  `control: Option<CellControl>` and `formula: Option<Formula>` (`Text` for Keynote 2-5,
  which store it; `Tokens` for Keynote 6+, which store a token tree that is not turned into
  text). `Table` gains `name` and `name_shown`. `Cell::shown_text()` gives the value as
  shown; `kn table` keeps printing the plain values.
- **Shown text.** Number, currency, percentage, scientific, fraction, base, date
  (Unicode pattern letters, English names) and duration formats are drawn from the stored
  settings. The document's separators and currency symbols are used when the deck stores
  them (recent Keynote 6+); older decks name only their language and get `en_US` symbols,
  a stand-in that is said so in the format notes. Custom formats (kind 270) are shown as
  the plain value: their definitions are not read.
- **Controls** are drawn as Apple's previews show them: a checkbox as a grey rounded box
  with a tick, a star rating as stars and dots, sliders, steppers and pop-up menus as
  their value.
- **Conditional highlighting** uses the rule index the record stores (the first rule that
  applied, 15 = none): the rule's cell style fill and text colour are put on the cell
  after styling. We never evaluate a rule ourselves, so no comparison is guessed.
- **Table names are read, not drawn.** Keynote 2-5 store `name-is-visible` (always false in
  the public decks); for Keynote 6+ the visibility is not settled (two Numbers files with
  the same stored values differ), so `name_shown` stays `None` there. Captions were not
  found in any file. Coverage deck slide 73 settles both.

## Consequences

- No `make differential` fact changes: libetonyek prints none of these for Keynote. Its
  Numbers output (`librevenge:value-type`, `librevenge:formula`) served as evidence, and
  it prints the `cell-formats.numbers` date 400 s late and the duration 400 s short
  against Apple's preview (`docs/learnings/upstream-issues.md`, draft).
- Keynote 4-5 decks with formatted cells (dir 4 `table-format.key`, dir 5
  `table-format.key`, `table-merged.key`, `table-dates.key`) now show formatted text
  (`10.00 CZK`, `10 %`, `01.01.10 0:00`); the other 282 public decks' pages are
  byte-identical. Keynote's own 512 px preview of `table-dates.key` shows all 21 dates as
  we now draw them, and that slide's thumbnail score went from 3.8 to 2.6.
- Open: formula text for Keynote 6+, custom formats, table names in Keynote 6+, captions,
  locale symbols for decks that store only a language.
