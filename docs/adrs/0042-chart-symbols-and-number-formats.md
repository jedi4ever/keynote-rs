# 0042. Chart symbols, number formats and the second value axis

Status: accepted (2026-12-31)

## Context

A survey of other Keynote projects listed chart gaps: donut, radar, bubble and
interactive charts; logarithmic axes, axis ranges, number formats and axis titles;
series symbols, value labels, legends and chart titles; trendlines and error bars. A
census of every chart in the available decks decides what can be read and checked:

- Public corpus: charts only in `charts.key` of dirs 2-5 (Keynote 2-5). Kind codes 1-16,
  21, 23 and 24, all of them already drawn. No Keynote 6+ deck of dirs 6-9 has a chart.
- cupertino-files fixtures (81 decks): two charts, the Pages column chart and the Numbers
  pie already cited in `docs/format/charts.md` (kinds 1 and 5, both drawn).
- Apache Tika's `testNumbersCharts.numbers` (Numbers '09, the same `SFC` chart XML):
  kinds 1, 7 and 15, and value labels with currency and custom number formats.
- Every chart style in these files keeps the theme's defaults except paragraph styles
  and 3D scales: no logarithmic axis, no axis or chart title shown, trendline type 0 and
  error bar setting 0 on every series. No donut, radar, bubble or interactive chart.

Keynote's thumbnails of dir 5 are 60 pixels high, too small for symbols and labels. But
dirs 2-4 `charts.key` hold `imagedDrawable-*.pdf`: pictures of the mixed, two-axis and
scatter charts (and their legends), apparently drawn by Keynote when it saved the deck
in an older format: each folder holds pictures of exactly the kinds its format lacks
(scatter in dir 2 only, mixed and two-axis in dirs 2-4), as image drawables on those
slides. They are Keynote's own rendering at full size and the oracle for this ADR.

## Decision

- Model: `ChartSeries::symbol: Option<ChartSymbol>` (stored code, size when stored, fill,
  stroke) and `ChartSeries::label_format`; `ValueAxis::format` and `second_format`
  (`NumberFormat`: format type, pattern, decimals unless automatic, thousands flag,
  currency code).
- Reading (Keynote 2-5): `SFC2D{Line,Area,Scatter,MixedLine,MixedArea}DataPointSymbol`,
  `...SymbolSize`, `...DataPointFill`, `...DataPointStroke` and the two "use stroke
  colour" / "use series fill" flags of the series style; symbol 0 is no symbol.
  `SFCValueAxis(Y2)NumberFormatProperty`; `SFCSeriesValueLabelNumberFormatProperty`, or
  `SFCSeriesValueLabelPieNumberFormatProperty` for pies shown in percent.
- Drawing, measured on Keynote's pictures: symbol 1 (line) a ring of the 6 pt data point
  stroke, 20 pt across (line charts store no size: 14 pt is used); symbol 6 a ring of the
  stored size 10 with a 2 pt stroke; symbol 7 a plus 0.6 of the size across. Other codes
  have no sample and are drawn as circles, so a stored symbol is never lost; the coverage
  deck asks for every symbol. Legend: a line series shows a line of the swatch's width
  with its symbol, a scatter series its symbol, others the square swatch as before.
- Number formats: the stored pattern is applied (prefix and suffix text, quoted text,
  `¤` currency sign, `%` times 100, `0` / `#` decimals), digits grouped when the
  thousands flag is set, `.` as decimal mark. Keynote's pictures show `52,5`: the author's
  locale, which the file does not store; a reader's locale is not guessed.
- The second value axis runs from 0 (or its lowest value) to exactly its highest value in
  the first axis' steps (Keynote's pictures: 0 to 70 in steps of 17.5), not to a rounded
  value like the first axis.
- Scatter series take the name of the column (or row) at their pair index: Keynote's
  legend of dir 5 slide 17's chart reads 2007 and 2008 for the pairs (2007, 2008) and
  (2009, 2010), not 2007 and 2009 as `docs/format/charts.md` said from the thumbnail.
- Not read or drawn, for want of any sample: donut, radar, bubble and interactive chart
  kinds; logarithmic axes; axis and chart titles of Keynote 2-5; trendlines and error
  bars; Keynote 6+ symbols, formats and axes. Where Keynote 2-5 keeps their settings is
  recorded in `docs/format/charts.md`; coverage deck section N asks for each.

## Consequences

- Line, mixed and scatter charts of dir 5 show symbols and legends as Keynote's pictures
  do; pie labels follow the stored percent format (`35 %` with a no-break space).
- libetonyek prints nothing for charts, so there is no differential fact to compare.
- A deck with symbol codes other than 1, 6 and 7, or a format pattern with parts beyond
  the subset above (scientific, fractions, dates), is drawn approximately until a sample
  shows Keynote's rendering.
