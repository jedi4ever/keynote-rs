# Dead ends

Failed approaches, each as *tried / observed / why*. ## `sf:br` as `\n`, then splitting paragraphs at `\n`

- Tried: map `<sf:br/>` to `\n` and split paragraph text at every `\n`.
- Observed: hand-indented test files split one paragraph into several, because the
  indentation between inline elements is character data containing newlines (3 `styles.key`
  files and `text-long.key` went from "differ by whitespace" to "differ by paragraphs").
- Why: newlines in character data are not paragraph breaks. Now `sf:br` maps to U+2029 and
  only U+2029 splits.

## Keynote 4's stored callout outline as the reference for Keynote 5+ callouts

- Tried: take the bezier Keynote 4 stores for the same callouts (`4/callout-shapes.key`) as
  Keynote's own outline and fit the Keynote 5+ tail base (`sf:callout2-path`, path source 6)
  to it.
- Observed: it differs from both readers on callouts where ours and libetonyek agree (the
  square callout's upper base point at 47.3 pt, ours and libetonyek's at 66.5), and its
  base points on slide 5 sit symmetric about the corner centre, not about the box centre.
- Why (inferred): Keynote 4 writes its own, older callout shape; the newer callout
  (`callout2`) is a different definition. Keynote 5+ callouts are checked against Keynote's
  thumbnails of dirs 6-9 instead.

## Callout tail base measured on the rounded outline

- Tried: put the tail's base points the tail size each way from the crossing point measured
  along the rounded outline (arc length on the corners), then the tail base as a wedge from
  the tip through points beside the box centre.
- Observed: libetonyek's base points for 5-9 `callout-shapes.key` were off by 0.5-2 pt on
  rounded corners (slide 2: 2.2 pt instead of 3.8 pt each way) and the wedge was 10 pt off.
- Why: the distances are measured on the square box and the points then moved onto the
  corner arcs from their centres; that matches libetonyek's four public callouts aimed at the
  centre within 0.05 pt.

## 3D chart colours from the texture package's diffuse colour

- Tried: paint Keynote 5 3D charts with `SFCTextureBaseDiffuse{Red,Green,Blue}Key` of the
  series' `SFC3DColumnFillProperty` texture package.
- Observed: the diffuse colours are 0.9 or 1.0 grey for every series in dir 5
  `charts.key`; the look of Keynote's 3D bars (stone, dark and light) comes from the layer
  pictures (`theme-files/stone_marble_*.jpg`), which Keynote 5 does not store.
- Why: the diffuse colour only tints the picture. 3D charts are drawn flat with their 2D
  paint instead (ADR 0023).

## Heavier strokes for Helvetica Neue Medium titles

- Tried: draw `HelveticaNeue-Medium` without the font as Liberation Sans Bold (plain, or
  scaled 96%), or as the regular face with a CSS text stroke of 0.01-0.03 em.
- Observed: thumbnail differences stayed the same or grew (dir 7 `macwrite.key`: top third
  4.67% -> 4.69-5.16%); a 4% larger regular face with Helvetica Neue's line metrics gave
  3.79%.
- Why: the difference comes from where and how large glyphs are, not their stroke. See ADR
  0022.
