# 0023. Chart model and SVG rendering

Status: accepted (2026-12-30)

## Context

Keynote 2-5 store charts as `sf:chart-info` (a data grid, a chart type code and a chain
of chart and series styles); Keynote 6+ as `TSCH` archives (a chart drawable with the
grid inline and series styles in the stylesheet). libetonyek prints nothing for charts,
so the only oracle is Keynote's own slide thumbnails: 19 chart slides in dir 5
`charts.key` (dirs 2-4 hold the same charts without thumbnails). The public corpus has no
Keynote 6+ chart; two public files outside it (a Pages and a Numbers document, see
`docs/format/charts.md`) show the archive layout. Facts are in `docs/format/charts.md`.

## Decision

- One model for both generations: `Chart { kind, stacked, three_d, frame, legend, title,
  categories, series, value_axis, style }`, `ChartSeries { name, values, x_values, fill,
  stroke, color, kind, second_axis, value_labels }`. The data grid is split into series
  at read time (series direction), scatter series as (x, y) pairs. `ChartKind` is column,
  bar, line, area, pie, scatter, mixed, or `Other(code)` for codes without a sample.
- `Slide::charts` and `Layer::Chart(i)` join the drawing order (Keynote 6+: stored order;
  Keynote 2-5: after tables, as all objects there have no stored order yet).
- Rendering: inline SVG in an absolutely positioned box at the chart's frame; the legend
  is drawn from the same SVG at its own frame. 3D charts are drawn flat with their 2D
  paint (3D fills are lighting packages with pictures Keynote 5 does not store).
- Layout fitted on Keynote's 512 x 384 picture of dir 5 slide 1: plot top 2/3 em below the
  frame, bottom 5/3 em above it, left = widest value label + 0.85 em; categories in equal
  slots with a group gap (`SFCInterSetGapProperty`, 40% of a bar); line and area charts
  spread categories edge to edge; automatic value range = `steps` equal steps of 1, 2,
  2.5 or 5 x 10^k from 0. Text widths are estimated (half an em per character).
- A theme picture fill that is not in the file (Keynote 5's `Charts/Fills/...`) paints
  with the series' own line colour, the only colour the file stores for the series.
- Markdown: a table per chart, categories across, one row per series.

## Consequences

Public thumbnail score, dir 5 `charts.key`: mean 10.7% -> 5.8%, close 2 -> 3 of 19,
different 16 -> 6. All 689 public slides: close 625 -> 626, partial 27 -> 36, different
37 -> 27; 15 slides better, none outside the charts deck changed. The 2D charts are
within 1.5-5.5%; the 3D ones stay 8-12% (flat vs textured 3D): slides 2 (10.8 -> 11.7)
and 10 (3.5 -> 4.2) are slightly further from the thumbnail than the empty frame was.
`make differential` is unchanged.
Keynote 5 bars come out darker than Keynote's paper texture (line colour vs. picture).
Not read yet: Keynote 6+ kinds other than column and pie, legend visibility and axis
styles; axis titles, chart titles in Keynote 2-5, data point symbols, error bars, trend
lines, number formats.
