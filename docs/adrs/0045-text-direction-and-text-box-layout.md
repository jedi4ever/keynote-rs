# 0045. Text direction, text box layout in Keynote 2-5, columns, ligatures, script fonts

Status: accepted (2026-12-31).

## Context

Row 15 of the capability survey (right-to-left and vertical text) and the rows next to it
(text box insets, vertical alignment, shrink to fit, columns, ligatures, hyphenation) list
what other projects cover and we did not. Their claims say a feature exists, not how it is
stored, so every fact below comes from the public corpus, the cupertino-files public
fixture decks (dumped with `kn dump`, never committed) and libetonyek's output. A census
found:

- No public deck, in either generation, has right-to-left, vertical, CJK or Devanagari
  text (one cupertino Pages fixture holds a Hebrew line; it is a seed its author had not
  yet sent back from Pages, and its own text says the values it stores were set by the
  author and still drew left to right, so it settles nothing). libetonyek prints no
  `style:writing-mode` or direction anywhere.
- Keynote 2-5 property maps name `writingDirection` (paragraph styles) and `verticalText`
  (layout styles), but every one of them is empty.
- Keynote 2-5 text boxes were drawn without their layout: the layout style a text frame
  names was never read, so vertical alignment, insets and shrink-to-fit were missing,
  while libetonyek prints `draw:textarea-vertical-align` for them.
- Both generations store equal columns: Keynote 2-5 layout styles `sf:columns
  sf:equal-columns="true"` with two `sf:column` of width 0.475 and spacing 0.05, Keynote
  6+ shape style 11 -> 4 -> 1 `{1: 2, 2: 0.05}`; in the public decks only on master
  placeholders no slide uses.
- Keynote 2-5 `ligatures` is set (0) on the body paragraph style of dir 3 and 4
  `text-long.key`; no Keynote 6+ deck sets ligatures off.
- Hyphenation: Keynote 2-5 `hyphenate` is always empty; for Keynote 6+ libetonyek prints
  `fo:hyphenate: true` on every styled paragraph of dirs 6-9, so its output does not say
  which stored value it comes from.

## Decision

- **Keynote 2-5 text box layout is read** (`apxl_text_layout.rs`): the text frame's
  `sf:layoutstyle` (an `ID`, Keynote 4-5) or the text body's `sf:layout sf:style` (an
  ident, Keynote 2-3) with its parents, then the drawable style's own properties (Keynote
  2 placeholder styles hold `verticalAlignment` themselves) and its `layoutStyle`; Keynote
  2-3 bullet outlines take the slide's, else the master's, placeholder. Values:
  `verticalAlignment` 0 top, 1 middle, 2 bottom; `padding` (left, top, right, bottom in
  points); `shrinkTextToFit`; `columns`. Nothing stored = no layout, as before. Drawn like
  Keynote 6+ boxes: the stored frame, aligned, padded, shrunk to fit.
- **Compared with libetonyek** in a new `text-boxes` report (`make differential`): per
  slide each text object's vertical alignment, shrink-to-fit and auto-growing height,
  where printed, matched by frame. 63 of 68 files match; the five open ones are Keynote
  6+ boxes whose style chain stores no shrink value (we read off, libetonyek prints true
  for every box that does not grow), entered as `open` in `reports/known-differences.toml`.
  libetonyek's `fo:padding-*` (4, 1, 4, 4 pt) matches no stored padding in those files and
  is not compared.
- **Columns** (`TextLayout::columns`, equal columns only): CSS columns on the text flow,
  filled one after the other in a box of fixed size (`column-fill:auto`), balanced in a
  growing one. The fill order is inferred: coverage-deck slide 94.
- **Writing direction.** `Paragraph::direction` holds a stored direction; no reader sets
  it yet (no sample, slides 91-92). With none stored ('natural'),
  `Paragraph::writing_direction` takes the direction of the first strongly directed
  letter, the Unicode bidirectional algorithm's rules P2-P3 (inferred for Keynote). A
  right-to-left paragraph is written with `dir="rtl"`; its left and right indents, the
  list label and its indent swap sides; 'natural' alignment (and none) is right-aligned,
  a stored left alignment stays left; `tabs.js` measures its stops from the right edge;
  an auto-growing box grows to the left from its point. Pages without right-to-left text
  are unchanged.
- **Ligatures** (`TextEffects::ligatures`, Keynote 2-5 only): 0 none, 1 the font's
  default, 2 all (1 and 2 inferred), drawn with `font-variant-ligatures`.
- **Fonts for other scripts**: every font list ends with `kn Scripts` before the generic
  family, a family of `@font-face` rules over `local()` system fonts (macOS, Windows,
  common Linux) for Arabic, Hebrew, Devanagari, Hangul and CJK, each limited to its
  script by `unicode-range`, so Latin text keeps the deck's font or its stand-in. No font
  is shipped; a machine without any font for a script still shows empty boxes.
- **Not read, no sample**: vertical text (Keynote 2-5 `verticalText`, Keynote 6+ unknown),
  hyphenation, Keynote 6+ ligatures, columns of unequal widths: coverage-deck section S,
  slides 91-96.

## Consequences

- Keynote 2-5 text boxes now sit where their layout puts them: 46 public decks' pages
  change (dirs 2-5 only); Keynote 1 and 6+ pages are byte-identical apart from the font
  list and the tab script.
- Every page carries five more `@font-face` rules and every font list one more family.
- Han characters use one face for Chinese, Japanese and Korean text; the run's `lang` does
  not pick a regional face.
- When the coverage deck shows where Keynote stores a direction, only the reader is
  missing: the model field and the drawing exist and are tested.
