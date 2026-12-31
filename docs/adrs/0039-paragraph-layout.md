# 0039. Paragraph layout and document facts

Status: accepted (2026-12-31).

## Context

The owner asked for every feature libetonyek reads and we do not. At paragraph level that
is tab stops and tabs, first-line, left and right indents, space before and after, line
spacing, hyphenation, keep-together / widows / orphans, line breaks and spaces as text,
and the document's title, authors, keywords and comment. A census of libetonyek's traces
over the public corpus showed where each is printed (`librevenge:tab-stops` 529,
`fo:margin-*` 958, `fo:text-indent` 330, `fo:line-height` 35, `fo:hyphenate` 292,
`setDocumentMetaData` once with values). Our `Paragraph` held alignment, list values,
space before/after and a relative line spacing only, and only the last three were drawn.

## Decision

- **Model.** `Paragraph` gains `first_line_indent`, `left_indent`, `right_indent` (points
  from the box's inner edges; the first-line indent is measured from the edge like the left
  one, not from the left indent), `tab_stops` (`TabStop { position, alignment }`, four
  kinds), `tab_interval` and `line_spacing_mode` (`LineSpacingMode`: relative, at least,
  exactly, between). `Presentation::info()` returns a `DocumentInfo` (title, authors,
  keywords, comment), read once when the deck is opened.
- **Only stored modes and kinds are read.** The corpus holds relative line spacing only
  (Keynote 2-5 `sf:mode="relative"`, Keynote 6+ mode 0 or absent) and left tab stops only
  (Keynote 1 also `C`, `R`, `D`). A spacing in another mode and a Keynote 6+ stop with a
  stored kind are not read, rather than guessed; the renderer already draws all four modes
  so a confirmed mode is one line in the reader. The coverage deck lists the slides that
  would settle them.
- **Keynote 6+ indents are fields 7 (first line), 11 (left) and 19 (right)**, the tab
  interval 4 and the stops 25. Every corpus style stores 0 indents (libetonyek prints 0 for
  all), so the corpus cannot tell 7, 11 and 19 apart; the assignment is inferred from the
  `Quote` style of the cupertino-files v26 fixtures (7 = 13.3, 11 = 50.3 pt for an 85 pt
  italic quote: the first line starts left of the others, so the opening quote mark hangs)
  and from field 19 sitting with them. Marked inferred in the format notes.
- **Keynote 6+ space before is field 21, after is field 20** (the earlier note had them the
  other way round, from `list.key`, where both are equal). Two independent signs agree:
  libetonyek prints field 21 as `fo:margin-top` (dir 6-9 `notes2.key`, `text-format2.key`),
  and a PowerPoint deck imported into Keynote (cupertino-files fixture
  `zenodo-v26.1-pptx-lineage.key`) stores 7.68 pt in 21 for 32 pt Calibri: 20 % of a 1.2
  line, PowerPoint's default space *before*. No public slide shows the difference (the
  space before a box's first paragraph and after its last is not drawn).
- **Indentation of hand-formatted Keynote 2-5 files is not text.** Several public decks
  were edited by hand and indented; Keynote writes breaks and tabs as elements, never a
  line feed in character data. Whitespace holding a line feed between elements becomes one
  space between text and nothing at a paragraph's ends (Keynote's thumbnail of dir 5
  `styles.key` slide 1 shows `another text` on one line). Before, those line feeds were
  drawn as line breaks (the page uses `white-space: pre-wrap`).
- **Drawing.** Left indent = `padding-left`, first line = `text-indent` of the difference
  (an unset first-line indent is 0: dir 3 `text-long.key` has left 36 pt, no first-line
  indent and stops at 11 and 36 pt for `tab • tab text` hanging bullets), right indent =
  `padding-right`. List paragraphs keep their list indents. Line spacing per mode
  (`line-height` multiple of 1.2, points, `max()`, `calc()`), scaled by `--k` where in
  points. Tabs are `span.tab`; `tabs.js` (print pages and the viewer, before shrink-to-fit
  and inside its loop) sizes each to reach the next stop: own stops first (left, centre,
  right, decimal), then multiples of the interval; CSS `tab-size` is the fallback.
- **Not read:** hyphenation (no Keynote 2-5 deck stores a value; in Keynote 6+ every corpus
  style stores 1 in fields 5, 8, 26, 31 and 41 while libetonyek prints `hyphenate: true` for
  all, so the corpus cannot tell which field it is; PowerPoint imports store 0 in field 8, a
  hint only). Keep-together, widows and orphans: they decide page breaks, and a slide's
  text box has no pages, so they cannot change a slide. Not drawn: hyphenation (browsers
  hyphenate only with a language and their own dictionaries).
- **Differential.** New facts, each with its report, baseline and parity counts: `indents`,
  `paragraph-spacing`, `line-height`, `tab-stops`, `breaks` (tabs, line breaks, runs of
  spaces), `metadata`, `header-rows` (Keynote 2+; libetonyek prints no Keynote 1 tables).
  Values are compared as libetonyek prints them (inches, percent, `char` for a decimal
  stop); absent counts as zero. libetonyek's `fo:text-indent` is the stored first-line
  value (equal to the left indent in dir 2 `bullets.key`), so stored values are compared.

## Consequences

Keynote 2-5 decks with tabbed text (`text-long.key`) and hand indentation lay out like
Keynote; indented Keynote 2-3 paragraphs move right by their stored indent, which no
public thumbnail can check (Keynote 2-4 decks have only a first-slide preview). The public
thumbnail score did not move (no slide changed by more than 0.01). Three paragraph-spacing
files stay open (Keynote 1 bullet spacing, one Keynote 6+ first paragraph); see
`reports/known-differences.toml`.
