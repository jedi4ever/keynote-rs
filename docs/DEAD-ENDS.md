# Dead ends

Failed approaches, each as *tried / observed / why*. ## `sf:br` as `\n`, then splitting paragraphs at `\n`

- Tried: map `<sf:br/>` to `\n` and split paragraph text at every `\n`.
- Observed: hand-indented test files split one paragraph into several, because the
  indentation between inline elements is character data containing newlines (3 `styles.key`
  files and `text-long.key` went from "differ by whitespace" to "differ by paragraphs").
- Why: newlines in character data are not paragraph breaks. Now `sf:br` maps to U+2029 and
  only U+2029 splits.

## 3D chart colours from the texture package's diffuse colour

- Tried: paint Keynote 5 3D charts with `SFCTextureBaseDiffuse{Red,Green,Blue}Key` of the
  series' `SFC3DColumnFillProperty` texture package.
- Observed: the diffuse colours are 0.9 or 1.0 grey for every series in dir 5
  `charts.key`; the look of Keynote's 3D bars (stone, dark and light) comes from the layer
  pictures (`theme-files/stone_marble_*.jpg`), which Keynote 5 does not store.
- Why: the diffuse colour only tints the picture. 3D charts are drawn flat with their 2D
  paint instead (ADR 0023).
