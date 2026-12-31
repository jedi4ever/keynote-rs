# 0033. 3D chart projection and shading

Status: accepted (2026-12-31)

## Context

ADR 0023 drew 3D charts flat with their 2D paint. Keynote 3-5 store the 3D settings in
the chart style (`SFC3D*` properties: rotation, per-kind scale vectors, depth gap, bar
shape, lighting and material packages) and give every series a 3D fill per kind, a
texture package naming a marble picture; Keynote 5 names those pictures inside the
application and does not store them, so the flat charts came out in the wrong colours and
two 3D slides of dir 5 `charts.key` scored worse than before charts were drawn. Keynote 2
marks 3D charts only with `chart-perspectivemultiplier`. No public Keynote 6+ deck holds a
3D chart. Keynote's own thumbnails of dir 5 (slides 2-16) are the oracle for angles,
depth and shading. Facts are in `docs/format/charts.md`.

## Decision

- Model: `Chart::view: Option<ChartView>` (rotation, scale vector of the chart's kind,
  depth gap, bar shape, lighting package name, perspective multiplier), set for 3D charts
  only; `ChartView::default()` holds Keynote 3-5's theme values for decks that store none
  (Keynote 2). `ChartSeries::material`: the series' 3D colour, the mean colour of its
  enabled texture picture (a table of the twelve theme marble pictures, measured on the
  dir 4 copies) times the stored diffuse colour; unknown pictures leave it `None` and the
  2D paint is used.
- Rendering (no new dependency: SVG polygons and paths): the plot becomes a scene box in
  plot pixels (x right, y up, z away). It is turned about the vertical axis by the stored
  y angle and tilted by the x angle, projected with a mild perspective (the nearest point
  drawn `multiplier` times the size of the farthest), and fitted into the plot rectangle;
  the scene's height is chosen so that the picture fills the rectangle at one scale both
  ways. Columns and bars are boxes as deep as wide; line and area series are slabs one
  row deep, series 0 in front (stacked areas share a row); a line is a thin slab around
  its values. Solids are painted back to front by the depth of their centre at floor level
  (lower ones first in stacks), faces turned away are culled and each solid's front face
  comes last.
- Shading: one fixed light from above, front and a little left; a face's brightness is
  0.7 + 0.5 x (normal . light), so fronts show the material colour, tops are lighter,
  right-hand sides darker. Solid colours are shaded directly; picture fills get a black
  or white veil. Columns cast a soft blurred floor shadow to the right.
- The 3D pie is the 2D pie seen nearly from above: a disc flattened by the cosine of the
  stored tilt on a thin darker rim along its front half.
- Axes: gridlines on the back wall; value labels right of the back wall (columns, lines,
  areas) or in one row above it (bars); category labels under the front edge (left of
  it for bars). Columns keep the 2D plot's left edge.
- Fitted, not derived (marked as such in the code): bar charts are turned 1.5 times the
  stored angle, the row depth and gap of lines and areas, the ribbon thickness, the pie's
  thickness and the shadow's offset. The stored scale vectors are read but not used:
  their proportions do not match Keynote's pictures.
- 2D charts are unchanged byte for byte.

## Consequences

- All eight 3D slides of dir 5 score better (11.7 -> 3.3 for the column chart); no 2D
  chart slide moves.
- No textures: series are flat colours, so the marble grain and the specular highlights
  Keynote draws are missing. Bar shapes other than boxes (cylinders and the like), bevels,
  floors and back walls (all off in the theme) are not drawn.
- Keynote 6+ 3D charts are not recognised until a public sample shows their codes; the
  renderer draws any chart with a view, so only the reader needs them.
