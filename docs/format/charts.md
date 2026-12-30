# Charts

Facts used by `apxl_chart.rs`, `apxl_chart_style.rs`, `iwa_chart.rs`, `iwa_chart_style.rs`
and `chart_fill.rs`; rendering choices are in ADR 0023. The public corpus has charts only
in Keynote 2-5 (`charts.key` in dirs 2-5, 16-19 slides each); Keynote 6+ facts come from
two public files outside the corpus, read with `kn dump --fields`: a Pages document
(cupertino-files fixture `draftjs-v2.3-comments.pages`, MIT) and a Numbers sheet (Apache
Tika test file `testNumbers2013.numbers`, Apache-2.0). Pages, Numbers and Keynote share
the chart archives (cupertino §14.10). libetonyek prints nothing for charts, so Keynote's
thumbnails (dir 5) are the oracle.

## Keynote 2-5: `sf:chart-info`

| Fact | Source |
| --- | --- |
| A chart is a page drawable `sf:chart-info` with `sf:chart-type`, `sf:geometry`, `sf:style/sf:chart-style-ref`, `sf:chart-model` and `sf:chart-legendInfo` (own `sf:geometry`, slide coordinates) | corpus: dirs 2-5 `charts.key` |
| `chart-type`: 1 pie, 2 column, 3 stacked column, 4 bar, 5 stacked bar, 6-10 the 3D pie, column, stacked column, bar, stacked bar, 11 area, 12 stacked area, 13 line, 14 3D line, 15 3D area, 16 3D stacked area, 21 scatter, 23 mixed, 24 mixed with two value axes | corpus: dir 5 `charts.key` slides 1-19 vs Keynote's thumbnails |
| Keynote 2 writes 3D charts with the 2D code and a `chart-perspectivemultiplier` attribute | corpus: dir 2 slide 2 (type 2 + multiplier) vs dir 3-5 slide 2 (type 7) |
| `chart-model`: `chart-row_names` and `chart-column_names` (`sf:string sfa:string`), `chart-data` = one `mutable-array` per column holding one `sf:number sfa:number` per row | corpus: dir 5 slide 1 (4 arrays of 2 for 2 rows x 4 columns) |
| `chart-direction` 0: each row is a series (legend lists row names); 1: each column is a series | corpus: dir 5 slides 1 (0, legend Region 1, 2) and 15 (1, legend 2007-2012) |
| Pie: one wedge per series (its first value), clockwise from 12 o'clock; scatter: series in pairs (x, y), named after the first | corpus: dir 5 slides 15, 17 (legend 2007, 2009 of four columns) |
| Mixed (23, 24): `model-property-bag` pair `SFCChartModelSeriesStorageKey` holds one dictionary per series: `SFC2DMixedChartSeriesTypeProperty` 0 line, 2 column; `SFC2DPlotSeriesOnYAxisProperty` 2 = right-hand axis | corpus: dir 5 slides 18, 19 (series 0 line, series 1 columns on a 0-80 right axis) |
| Chart style: `chart-style` with `parent-ident="chart-style-default"`; the theme's default holds `SFCValueAxisNumberOfStepsProperty` (4), `SFCValueAxisMinimum/MaximumValueProperty` (`sf:null` = automatic), `SFC2DShowValueDirectionGridLinesProperty` + `SFC2DValueDirectionGridLineStrokeProperty`, `SFC2DShowBottomBorderProperty` + `SFC2DBottomBorderStrokeProperty`, `SFCInterSetGapProperty` (40), `SFCInterBarGapProperty` (0), `SFCShowPieLabelAsPercentageProperty`, paragraph styles for axis labels and legend (`SFCValueAxisParagraphStyleProperty`, `SFCLegendParagraphStyleProperty`) | corpus: dir 5 `SFCChartStyle-0` |
| Properties `Series_0` ... `Series_5` of the chart style name `chart-series-style`s (`parent-ident` `Series_N` = theme style); `SFCNumberOfDefinedSeriesStylesProperty` (6) is how many exist | corpus: dir 5 (54 series styles) |
| Series style: one fill per kind (`SFC2DColumnFillProperty`, `...BarFill...`, `...AreaFill...`, `...PieFill...`, `...MixedColumnFill...`), `SFC2DLineStrokeProperty` / `SFC2DMixedLineStrokeProperty`, scatter `SFC2DScatterDataPointFill/StrokeProperty`, value labels `SFC{Bar,Line,Area,Pie,Mixed}ShowValueLabelProperty`, pie label text `SFCPieSeriesValueParagraphStyleProperty` | corpus: dir 5 `SFCSeriesStyle-0` |
| Theme fills are tiled pictures `sf:textured-fill/sf:filtered-image/sf:unfiltered(-ref)` with `sf:size` (300 x 300) and `sf:data`: `theme-files/tile_paper_*.jpg` in dirs 2-4 | corpus: dirs 2-4 `charts.key` |
| Keynote 5 names them `Charts/Fills/Images/Construction Paper.sfcimage/...` but does not store them; Keynote's thumbnail shows the paper colours (bars about (96, 112, 136) and (144, 88, 88)); the series' line colours are (53, 78, 102) and (140, 70, 74) | corpus: dir 5 `charts.key` (zip without `theme-files`), thumbnail of slide 1 |
| 3D fills are `sf:texture-fill` packages (lighting, layer pictures in `theme-files`); not read | corpus: dir 5 `SFC3DColumnFillProperty` |

## Keynote 6+: `TSCH` archives

| Fact | Source |
| --- | --- |
| A chart is a drawable of type 5021 (`ChartDrawableArchive`): field 1 the drawable (geometry as for tables), extension field 10000 the chart | cupertino §14.10; Pages sample #19495 |
| Chart: 1 kind, 3 legend frame `{1 origin, 2 size}` relative to the chart's position, 4 preset (5020), 5 series direction, 7 grid, 10 non-style (5023), 17 theme series styles (5028, six), 18 private series styles `{1 count, 2 {1 index, 2 ref}}` | cupertino §14.10; Pages and Numbers samples |
| Grid: 1 row names, 2 column names, 3 rows `{1 value {1 double}}*`; an empty value has no field 1 | cupertino §14.10; Pages sample (Region 1, 2 x April-July = Keynote 5's default data) |
| Kind 1 is a column chart, 5 a pie | cupertino §14.10.1 (default column chart, the Pages sample); Numbers sample's preview (a pie) |
| Direction 1: each row is a series (pie: one wedge per row) | Numbers sample (rows Home ... Entertainment = the five wedges and legend entries of its preview) |
| Non-style (5023) extension 10000: 23 title text, shown when 21 = 1 | Numbers sample ("Expenditure by Category" above the pie, 21 = 1; Pages sample 21 = 0, no title) |
| Series style (5028) extension 10000 fills: 11 area, 12 bar, 13 column, 14 default, 15 mixed area, 16 mixed column, 17 pie (`TSD.FillArchive`, as slide fills); parent in field 1 -> 3 | cupertino §14.10.1; Numbers sample (private style #4168 pie fill (0.51, 0.59, 0.44) = the green "Home" wedge, parent #3871) |
| Open: other kind codes, legend visibility, axis styles (5026), series lines | no public sample |
