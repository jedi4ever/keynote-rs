# 0041. Object facts: descriptions, reflections, slide numbers, locking

Status: accepted (2026-12-31).

## Context

A survey of other Keynote projects (rows 2, 6, 7, 10 and 19 of the capability survey)
listed what they cover and we did not: accessibility descriptions (alt text) on pictures,
movies and shapes, reflections, slide-number placeholders, object titles and captions,
paragraph borders, rules and fills, and object locking. Pictures were drawn with an empty
`alt`. Other projects' claims say a feature exists, not how it is stored, so every fact
below comes from the public corpus, the cupertino-files public fixture decks (data only,
never committed) and libetonyek's output, by comparing objects that have a feature with
objects that have not.

## Decision

- **Model.** `Media` and `Shape` gain `reflection: Option<Reflection>` (the opacity where
  the mirror image touches the object) and `info: ObjectInfo` (`description`, `locked`).
  Both are additive fields beside `opacity` and `shadow`. `Presentation::slide_number(i)`
  gives the number Keynote shows on slide `i`.
- **Descriptions are drawable field 8** (Keynote 6+; Keynote 1-5 have no such feature).
  Pictures write it as `alt`, movies as `aria-label`, drawn shapes as `role="img"
  aria-label`. A picture without one keeps `alt=""` (decorative), as before. Text boxes
  are not labelled: their text is already read out.
- **Reflections** are read from both generations (Keynote 2-5 graphic style `reflection`
  -> `sf:reflect sf:opacity`, `sf:null` = none; Keynote 6+ media style 11 -> 4 and shape
  style 11 -> 5, `{1: opacity}`, an empty message = none) and drawn with
  `-webkit-box-reflect`: mirrored at the object's bottom edge, starting at the stored
  opacity and fading linearly to nothing 0.37 of the object's height below it. The length
  was measured on Keynote's own thumbnail of `shape-style.key` slide 9 (two 100 pt squares,
  opacity 0.5 and 0.86, both fade out about 37 pt down). Only one object size is in the
  corpus, so whether the fade grows with the object is inferred; coverage-deck slide 54
  settles it. In Keynote 2-5 only the theme picture styles store one (0.5); of the three
  public pictures that inherit it, two sit on the masters named `Photo - Horizontal
  Reflection` and `Photo - Vertical Reflection` (dir 4 `masters.key`, slides 9 and 11), the
  third on dir 4 `media.key` slide 3. Keynote 2-4 decks have no per-slide thumbnails, so
  their look is not measured. Firefox has no `box-reflect` and draws no reflection; Chrome
  (print, the comparison) and Safari do. The pair image of `shape-style.key` slide 9 (ours
  beside Keynote's) matches.
- **Slide numbers (Keynote 6+)** are a text field: the slide-number placeholder (slide field
  20, placeholder kind 1) holds a storage whose U+FFFC anchors an attachment (storage field
  9) of type 2043 (`{4: "decimal"}`). The reader puts a private mark there and, once the
  slides are in order, writes each slide's number. **Skipped slides are not numbered and do
  not count**: Keynote's User Guide ("Show or hide slide numbers": "Skipped slides aren't
  numbered") says so; no deck with both a skipped slide and a shown number is available,
  so coverage-deck slides 59-61 confirm it. A hidden placeholder is not in slide field 7 and
  is not drawn, as before.
- **Locking** is model only: Keynote 1 `locked="true"`, Keynote 2-5 `sf:locked="true"`,
  Keynote 6+ drawable field 5 = 1 (inferred: set only on the theme pictures of a public
  deck's masters, as Keynote 2-5 themes lock theirs; field 7, set on pictures and not on
  shapes, is the proportions lock). Compared with libetonyek's `style:protect` in
  `reports/locks.md` (3 of 3 files).
- **No sample, no guess.** Object titles and captions (Keynote 6+ drawable fields 10 and
  11 point to type 3097 objects, empty in every available deck; 12 and 13 are 0), paragraph
  borders and fills (Keynote 2-5 `paragraphStroke` / `paragraphFill`, all `sf:null`;
  Keynote 6+ paragraph properties 32, a stroke with pattern "none", and 6, a colour with
  alpha 0, everywhere) and slide numbers in Keynote 1-5 (Keynote 1 master `page-number`
  and Keynote 2-5 `slideNumberPlaceholderVisibility` are hidden in every deck) are
  documented as stored but not read or drawn. Coverage-deck section N (slides 54-65) lists
  the slides that would show them.

## Consequences

- Screen readers get the deck's own descriptions on pictures, movies and shapes.
- Reflections are drawn in Chrome and Safari; one fade length is assumed until the
  coverage deck shows two sizes.
- Text outputs (`kn text`, Markdown) show slide numbers as Keynote does.
- Titles, captions, paragraph borders and fills and Keynote 1-5 slide numbers stay open
  until a deck shows them.
