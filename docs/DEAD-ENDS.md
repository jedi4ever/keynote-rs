# Dead ends

Failed approaches, each as *tried / observed / why*. ## `sf:br` as `\n`, then splitting paragraphs at `\n`

- Tried: map `<sf:br/>` to `\n` and split paragraph text at every `\n`.
- Observed: hand-indented test files split one paragraph into several, because the
  indentation between inline elements is character data containing newlines (3 `styles.key`
  files and `text-long.key` went from "differ by whitespace" to "differ by paragraphs").
- Why: newlines in character data are not paragraph breaks. Now `sf:br` maps to U+2029 and
  only U+2029 splits.

## Callout tail base measured on the rounded outline

- Tried: put the tail's base points the tail size each way from the crossing point measured
  along the rounded outline (arc length on the corners), then the tail base as a wedge from
  the tip through points beside the box centre.
- Observed: libetonyek's base points for 5-9 `callout-shapes.key` were off by 0.5-2 pt on
  rounded corners (slide 2: 2.2 pt instead of 3.8 pt each way) and the wedge was 10 pt off.
- Why: the distances are measured on the square box and the points then moved onto the
  corner arcs from their centres; that matches libetonyek's four public callouts aimed at the
  centre within 0.05 pt.
