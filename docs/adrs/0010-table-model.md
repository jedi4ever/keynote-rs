# 0010. One table model for every generation

Status: accepted (2026-12-30)

## Context

Keynote stores tables four ways: Keynote 1 plug-in data, Keynote 2-3 cells bounded by
grid lines, Keynote 4-5 grids of typed cells (long names in 4, short step-positioned
names in 5), and Keynote 6+ tiles of binary cell records. libetonyek prints formatted
text per cell (`1e+01`, `10%`, `1/1/2010`), not values.

## Decision

- `Table { rows, columns, cells }` in row-major order; `Cell { value, row_span,
  column_span }`; `CellValue` is empty, covered, unread, text, number, bool, date (seconds
  since 2001-01-01 UTC) or duration (seconds).
- Values, not display strings: a formula cell holds its stored result, a percentage its
  fraction, currency its amount. Formatting belongs to styles, read later.
- A table whose cells do not fit its grid is dropped rather than half-read; a table above
  `Limits::max_table_cells` is an error. Cells that cannot be decoded are `Unread`, never
  guessed.
- Keynote 1 plug-in tables are left out: libetonyek prints none, so there is no oracle yet.
- The table differential parses libetonyek's text back into a value and compares it.

## Consequences

34/34 corpus files with tables match. Not read yet: Keynote 6+ merges (stored as
formulas), pre-BNC (version 4) records, rich-text cells, Keynote 1 tables, cell styles
and number formats.
