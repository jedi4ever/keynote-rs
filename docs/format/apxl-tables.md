# Tables in Keynote 2-5 XML

Facts used by `apxl_tables.rs`, `apxl_cell_value.rs`, `apxl_obsolete_table.rs`,
`apxl_table_style.rs` and `apxl_table_lines.rs`.
Corpus = libetonyek test set (ADR 0003); every row was checked against the `.raw` traces
through `reports/tables.md`.

## Keynote 4-5: `sf:tabular-info`

| Fact | Source |
| --- | --- |
| `tabular-info/tabular-model/grid` carries `numrows` and `numcols`; cells are the children of `grid/datasource` in row-major order | corpus: dir 4, 5 `tables.key` |
| Keynote 4 cells name their place with `col` and `row` | corpus: dir 4 `table-format.key` |
| Keynote 5 cells are placed by `ct`: a step from the previous cell (absent = 1) in positions `row * 256 + column`; the first cell's `ct` is absolute | corpus: dir 5 (`ct="254"` after the last cell of a 3-column row moves to the next row) |
| Short (5) / long (4) cell names: `g`/`generic-cell` empty, `s`/`span-cell` covered, `n`/`number-cell` (`v`/`value`), `d`/`date-cell` (`cell-date`), `du`/`duration-cell` (`du`), `b`/`bool-cell`, `t`/`text-cell`, `f`/`formula-cell` | corpus census over dirs 4-5 |
| Keynote 5 dates are seconds since 2001-01-01 UTC; Keynote 4 dates are ISO 8601 (`2010-01-01T00:00:00+0000`) | corpus: dir 4, 5 `table-format.key`; libetonyek prints `1/1/2010` for both |
| Numbers are stored unformatted: 10% is `0.1`, currency keeps only the amount | corpus: dir 5 `table-format.key` |
| Text: `ct`/`cell-text` with an `s`/`string` attribute, or rich text in `so`/`cell-storage` (a text body) | corpus: dir 4, 5 `table-text.key` |
| Formula results: `r`/`result-cell` holding `rn`, `rt`, `rb`, ... or `result-number-cell`, ...; a boolean result without `v` is false | corpus: dir 5 `table-format.key` (`=NOT(TRUE())`, libetonyek prints `false`) |
| `col-span` / `row-span` sit on the anchor cell; the cells it covers are `s`/`span-cell` | corpus: dir 4, 5 `tables.key` |

## Keynote 4-5: cell formats, formulas and names

| Fact | Source |
| --- | --- |
| A cell style's `SFTCellStylePropertyFormatType` holds the format kind with the Keynote 6+ codes (256 number, 257 currency, 258 percentage, 261 date, 268 duration, ...) | corpus: dir 5 `table-format.key` (`SFTCellStyle-174` 256 on `10`, `-180` 257, `-179` 258, `-177` 261, `-176` 268) |
| `SFTCellStylePropertyNumberFormat` holds a `number-format` (or `-ref`): `format-type`, `format-string` (`positive;negative`, `¤` = the currency symbol, its side and spacing), `format-decimal-places` (65534 = automatic), `format-currency-code`, `format-show-thousands-separator`, `format-fraction-accuracy` | corpus: dir 5 `table-format.key` (`#,##0.00 ¤` with `CZK`, `#,##0 %`, `#E+00`) |
| `SFTCellStylePropertyDateTimeFormat` -> `date-format fmt` (Unicode date pattern), `SFTCellStylePropertyDurationFormat` -> `duration-format fmt` (`hhh mmm sss`: the letters name the units; shown like Keynote 6+'s `10h 0m 0s`, *inferred*: no Keynote 5 picture shows a duration) | corpus: dir 5 `table-format.key` (`dd.MM.yy H:mm`); dir 5 `table-dates.key`: Keynote's own `QuickLook/Thumbnail.jpg` shows its 21 dates as that pattern gives them (`30.12.00 0:00`, `31.12.00 23:59`, `06.06.06 6:06`), and so does our page |
| Formula text: Keynote 5 `f/fo` attribute `fs`, Keynote 4 `formula-cell/formula/formula-string` attribute `string` | corpus: dir 5 `table-format.key` (`=CLEAN("abcd")`), dir 4 `table-extra-content.key` (`=TRUE()`) |
| `tabular-model` carries `name` and `name-is-visible`; every public deck has `false` | corpus: dirs 4, 5 (`Unnamed Table`) |
| libetonyek prints cell values in its own format (`1e+01`, `10.000000CZK`, `10:0:0`), not Keynote's, so the shown text is not compared with it | corpus: dir 5 `table-format.key.raw` |

## Keynote 2-3: `sf:table-info`

| Fact | Source |
| --- | --- |
| `table-info/tableInfoTable` holds `table-vector`s (grid lines: `tableVectorAxis` 1 vertical, 0 horizontal; position `tableVectorAlong`) and `table-cell`s | corpus: dir 3 `tables.key` |
| A cell references its four sides (`tableCellMinXSide-ref` to `tableCellMaxYSide-ref`); its columns and rows run between those lines' positions among the distinct positions on that axis | corpus: dir 2, 3 `tables.key` (merged cells span several positions) |
| Text is in `tableCellContent/text-storage`; a stored value in `tableCellValue/number` (formula results, formatted numbers) | corpus: dir 3 `table-extra-content.key` (`=TRUE()` shows `TRUE`, stores 1), `table-format.key` (shows `10,00 Kč`, stores 10) |
| libetonyek prints the cells under a merge as empty cells, not covered ones | corpus: dir 2, 3 `tables.key` slide 4 |

## Keynote 4-5: table styles

Checked against Keynote's slide thumbnails (dir 5) and libetonyek's `openTableCell` in
dir 5 `table-borders-colors.key` (`reports/cell-styles.md`).

| Fact | Source |
| --- | --- |
| `tabular-model` carries `sf:num-header-rows`, `sf:num-header-columns`, `sf:num-footer-rows`; `grid/columns/grid-column sf:width` and `grid/rows/grid-row sf:height` in points | corpus: dir 5 `tables.key` (3 x 275 = 825 = frame width), `table-borders-colors.key` |
| The table style is `tabular-model/tabular-style-ref` (a `tabular-style` with `sf:parent-ident` parents) | corpus: dir 5 `tables.key` |
| Table style properties `SFTDefaultBodyCellStyleProperty`, `...HeaderRowCellStyleProperty`, `...HeaderColumnCellStyleProperty`, `...FooterRowCellStyleProperty` hold the areas' `cell-style`s | corpus: dir 5 `tables.key` |
| A cell style's `fill` is the cell background (`sf:color`, or `sf:textured-fill` holding `filtered-image/unfiltered/data`); its text is `SFTCellStylePropertyParagraphStyle`, then its `SFTCellStylePropertyLayoutStyle`'s `layoutParagraphStyle` | corpus: dir 5 `tables.key` (textured header row in the thumbnail), `table-borders-colors.key` (libetonyek's colours and font sizes) |
| A datasource cell's `sf:s` names its own cell style | corpus: dir 5 `table-borders-colors.key` (brown, yellow, picture cells) |
| Keynote 4 names a cell's own style in a `cell-style-ref` child (`sfa:IDREF`) instead of `sf:s`; an own style whose chain stores no fill (the body cell style's `sf:null`) ends banding for that cell | corpus: dir 4 `styles.key` slide 3 (every cell has one; libetonyek prints no band) and dir 5 `styles.key` (the same table with `sf:s`, thumbnail shows no band) |
| A cell style's `SFTCellStylePropertyLayoutStyle` holds `verticalAlignment` (1 = middle; 0 top, 2 bottom inferred) and `padding` (`sf:padding` with `sf:top`, `sf:left`, `sf:bottom`, `sf:right` in points) | corpus: dir 5 `table-text.key` (1 and 4 pt: libetonyek's `style:vertical-align: middle`, `fo:padding-*: 4pt`) |
| Rich cell text (`so` / `cell-storage`, Keynote 2-3 `tableCellContent/text-storage`) is a text body like a text box's: `sf:p sf:style` paragraphs with `sf:span sf:style` runs | corpus: dir 5 `table-text.key` (libetonyek prints one span per character style and the paragraph style's centring), dir 3 `text-table.key` |
| Theme textures name files of the application (`theme-files/...`) not stored in the package: drawn as a missing picture | corpus: dir 5 `tables.key` |
| `SFTTableBandedRowsProperty` (number) and `SFTTableBandedCellFillProperty` (a fill): every second body row from the second | corpus: dir 5 `tables.key` slide 6 thumbnail (middle row) |
| Vector styles (`vector-style`, property `SFTStrokeProperty` = `sf:stroke`): `SFTDefaultBodyVectorStyleProperty` lines inside the body, `...BorderVectorStyleProperty` its outer edge, `...HeaderBody`, `...HeaderBorder`, `...HeaderSeparator` the same for header rows and columns, `...FooterBody`, `...FooterBorder`, `...FooterSeparator` for footers | corpus: dir 5 `tables.key`, `table-borders-colors.key` (the gridline runs below use styles derived from them in these places) |
| `sf:pattern sf:type="pattern"` lists dashes as `sf:element sf:val` in line widths; `empty` draws nothing | corpus: dir 5 `table-borders-colors.key` (2, 2 at width 2 = libetonyek's `2pt dashed`) |
| `grid/vertical-gridline-styles` and `horizontal-gridline-styles`: `style-run sf:gridline-index` (0 = left / top edge) of `vector-style-ref sf:start-index sf:stop-index` (rows or columns, stop exclusive), overriding the table style | corpus: dir 5 `table-borders-colors.key` (custom borders of cells (3, 1) and (4, 2) as libetonyek prints them) |
