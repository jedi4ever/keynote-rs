# Dead ends

Failed approaches, each as *tried / observed / why*. ## `sf:br` as `\n`, then splitting paragraphs at `\n`

- Tried: map `<sf:br/>` to `\n` and split paragraph text at every `\n`.
- Observed: hand-indented test files split one paragraph into several, because the
  indentation between inline elements is character data containing newlines (3 `styles.key`
  files and `text-long.key` went from "differ by whitespace" to "differ by paragraphs").
- Why: newlines in character data are not paragraph breaks. Now `sf:br` maps to U+2029 and
  only U+2029 splits.

## Heavier strokes for Helvetica Neue Medium titles

- Tried: draw `HelveticaNeue-Medium` without the font as Liberation Sans Bold (plain, or
  scaled 96%), or as the regular face with a CSS text stroke of 0.01-0.03 em.
- Observed: thumbnail differences stayed the same or grew (dir 7 `macwrite.key`: top third
  4.67% -> 4.69-5.16%); a 4% larger regular face with Helvetica Neue's line metrics gave
  3.79%.
- Why: the difference comes from where and how large glyphs are, not their stroke. See ADR
  0022.
