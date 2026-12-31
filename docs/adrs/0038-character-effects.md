# 0038. Character effects: letter spacing, lines, baseline, capitals, highlight, language

Status: accepted (2026-12-31).

## Context

The character model (`CharStyle`) held font, size, bold, italic and colour only. A census
of libetonyek's output over the public corpus (`openSpan` attributes in every `*.key.raw`)
showed character properties it reads and we did not: `fo:letter-spacing` (524),
`fo:text-shadow` (54, all inside table cells), `style:text-underline-type` (50),
`style:text-line-through-type` (16), `style:text-outline` (16), `style:text-position` (12),
`fo:text-transform` (12), `fo:font-variant` (4), `fo:background-color` (65 on spans) and
`fo:language` / `fo:country` / `fo:script` (284).

Where the decks store them (facts with their files in `docs/format/apxl.md` and
`docs/format/keynote-iwa.md`, "Character effects"):

| Property | Keynote 2-5 (`sf:property-map`) | Keynote 6+ (character properties, style field 11) |
| --- | --- | --- |
| Letter spacing | `tracking` (fraction of the size) | 27 (float; corpus holds only 0) |
| Underline / strike-through | `underline` / `strikethru` (1 single) | 11 / 12 (0 none, 1 single) |
| Outline | `outline` (1) | 19 width, 18 colour (corpus holds only 0) |
| Shadow | not in the corpus | 21 (shadow message, 6 = shown) |
| Superscript / subscript, baseline shift | `superscript` (1, 2), `baselineShift` (points) | 10, 14 (corpus holds only 0) |
| Capitals | `capitalization` (1 all, 2 small, 3 title) | 13 (same codes; 3 in `text-format.key`) |
| Highlight | `textBackground` (a colour) | 26 (not in the corpus) |
| Language | only `sf:null` in the corpus | text storage field 19 `{1: index, 2: tag}*`; 9 (not in the corpus) |

The Keynote 6+ field numbers that the public corpus holds only at their default value
(10, 12, 14, 18, 19, 26, 27, 9) come from cupertino-files' published notes (a hint, ADR
0037); the corpus confirms that each sits in the character properties of every base style
with the type the hint gives and the default value, and that libetonyek prints 100 %
letter spacing for every Keynote 6+ span, which is what 27 = 0 means.

## Decision

- **Model**: one new field `CharStyle::effects: TextEffects` (`text_effects.rs`) holding
  every new property as an `Option`, so existing struct literals with
  `..CharStyle::default()` and the paragraph work in parallel stay untouched. Lines,
  scripts and capitals are enums with an explicit "none" so a nearer style can clear an
  inherited value; a switched-off shadow is resolved while reading (`None`).
- **Reading**: Keynote 2-5 takes the nearest stored value of the same chain as the other
  character properties (`apxl_char_effects.rs`); Keynote 6+ the first stored value along
  the character style chain, then the paragraph style chain (`iwa_text_effects.rs`), and the
  language per character from the storage's language table (an entry without a tag ends
  the previous one; `__none` is no language). Unknown codes are not read (no guessing).
- **Drawing** (`html_char_effects.rs`): `letter-spacing` in `em` (tracking is a share of
  the font size, so it scales with shrink-to-fit text), `text-decoration-line` (double
  lines as `text-decoration-style:double`), outline as a stroke in the text colour with a
  transparent fill, `text-shadow`, superscript/subscript as `vertical-align` at 2/3 of the
  size (inferred), a baseline shift as `vertical-align` in points, `text-transform` /
  `font-variant-caps`, `background-color`, and the language as the span's `lang`
  attribute (`en_US` -> `en-US`).
- **Comparison**: a new fact `characters` (`reports/characters.md`): per slide (masters,
  notes, comments and tables excluded, like the styles fact) the multiset of runs that
  carry an effect, keyed by libetonyek's printed values (`99.0000%`, `single`, `super`,
  `3.12% 100%`, `capitalize`, `small-caps`, `#f7f7f7`, `en`). Country and script are
  derived by libetonyek, not stored, so only the language is compared. Text shadows are
  keyed as libetonyek prints them (`#rrggbb X* Y*`, 1/60 pt, fitted to its only sample);
  libetonyek prints them only in table cells, which this fact leaves out.

## Consequences

- 286 of 286 files match; 52 of them carry an effect other than the language on a slide (letter
  spacing and language in every Keynote 6+ deck with text, the dir 2-5 `styles2.key`
  decks, underlines in `text-format2.key` and `styles.key`, capitals in `text-format.key`,
  highlights in dir 4 `text-long.key`).
- Not in the public corpus, so drawn from the hint or inferred and not checked on a slide:
  non-zero Keynote 6+ letter spacing, strike-through, outline, superscript, baseline shift
  and highlight; any Keynote 2-5 text shadow or language; the superscript size; how
  Keynote draws an outline (hollow in 2-5, inferred the same for 6+). The coverage deck
  (`docs/coverage-deck.md`, slides 4, 5 and 48) is where they get their reference.
- Keynote 1 (`presentation.apxl`): neither corpus deck stores any of these properties (no
  attribute naming underline, strike-through, tracking, baseline, capitals, shadow or
  language on text), so nothing is read there.
- libetonyek prints a text shadow for table header cells whose stored shadow is switched
  off (dir 6-9 `table-borders-colors.key`, dir 8 `group_complex.key`); table text is not in
  this comparison, and we do not draw a switched-off shadow (as for shapes).
