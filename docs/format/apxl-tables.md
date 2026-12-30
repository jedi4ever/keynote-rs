# Tables in Keynote 2-5 XML

Facts used by `apxl_tables.rs`, `apxl_cell_value.rs` and `apxl_obsolete_table.rs`.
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

## Keynote 2-3: `sf:table-info`

| Fact | Source |
| --- | --- |
| `table-info/tableInfoTable` holds `table-vector`s (grid lines: `tableVectorAxis` 1 vertical, 0 horizontal; position `tableVectorAlong`) and `table-cell`s | corpus: dir 3 `tables.key` |
| A cell references its four sides (`tableCellMinXSide-ref` to `tableCellMaxYSide-ref`); its columns and rows run between those lines' positions among the distinct positions on that axis | corpus: dir 2, 3 `tables.key` (merged cells span several positions) |
| Text is in `tableCellContent/text-storage`; a stored value in `tableCellValue/number` (formula results, formatted numbers) | corpus: dir 3 `table-extra-content.key` (`=TRUE()` shows `TRUE`, stores 1), `table-format.key` (shows `10,00 Kč`, stores 10) |
| libetonyek prints the cells under a merge as empty cells, not covered ones | corpus: dir 2, 3 `tables.key` slide 4 |
