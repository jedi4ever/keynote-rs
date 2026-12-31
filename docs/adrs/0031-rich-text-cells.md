# 0031. Rich text in table cells

Status: accepted (2026-12-31)

## Context

Table cells held one plain value. Keynote cells can hold rich text: several runs with their
own font, size, weight and colour, several paragraphs, each with its alignment. Keynote 2-5
store it as a text body inside the cell (`cell-storage` / `so`, Keynote 2-3
`tableCellContent/text-storage`); Keynote 6+ as a cell record of type 9 whose rich id
(flag `0x10`) keys the data store's rich text table (field 17), an entry of which
references a payload (6218) that references an ordinary text storage (2001). The public
libetonyek corpus has no Keynote 6+ rich text cell; one public Keynote 13 deck (CC BY 4.0,
in the cupertino-files fixtures) has one and confirms the chain. Cells also carry a
vertical alignment and padding in their style, which libetonyek prints
(`style:vertical-align`, `fo:padding-*`) and which decide where the text sits.

## Decision

- **Model.** `Cell` gains `paragraphs` (styled paragraphs, empty for a plain value),
  `vertical` and `padding`. A rich cell's `value` stays `CellValue::Text` with the plain
  text, so `kn table`, Markdown and the table comparison are unchanged.
- **One text reader.** Cell text is read by the same functions as text boxes
  (`iwa_text_style::styled_paragraphs`, `apxl_styled_text::styled_paragraphs`) and
  cleaned by `TextBlock::from_styled` (empty paragraphs become `blank_before`); no second
  text reader.
- **One paragraph renderer.** The HTML table draws a rich cell's paragraphs with
  `html_paragraph::paragraph_html`; what a run leaves unset (font, size, colour) comes from
  the cell's area or own style on the `<td>`. The `<td>` takes the stored padding and
  vertical alignment; the clip box under the row height subtracts the stored padding.
- **Own cell styles in Keynote 4.** Keynote 4 names a cell's own style in a
  `cell-style-ref` child, Keynote 5 in `sf:s`; both are read (an own style without a fill
  ends banding for that cell, as in Keynote 5's thumbnail of the same table).

## Consequences

- Keynote 2-3 text cells always come with their paragraphs (their text is always a text
  storage), so they render with their stored fonts and sizes; these decks have no
  per-slide thumbnails, so the change cannot be scored there.
- Underline, strike-through and outline (printed by libetonyek for dir 4-5
  `table-text.key`) are not in `CharStyle` and are not drawn.
- The padding field order of Keynote 6+ (`{1..4}` = left, top, right, bottom) is inferred
  from text box insets: every corpus cell pads all sides alike.
