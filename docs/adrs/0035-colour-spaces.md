# 0035. Colour spaces in the model and in the page

Status: accepted (2026-12-31).

## Context

Keynote stores colours in more than one space, and the reader flattened all of them to sRGB:

- **Keynote 6+ colour field 12** is the colour space: 1 = sRGB, 2 = Display P3
  (`docs/format/keynote-iwa.md`). The reader converted P3 colours to sRGB on reading and
  clipped what fell outside sRGB, so a wide-gamut colour lost its saturation even on a P3
  screen that could show it.
- **Pictures converted for browsers** (TIFF to PNG in `browser_image`) lost their ICC profile
  (TIFF tag 34675): the pixels were shown as if they were sRGB.
- **Keynote 2-5 `sf:color`** has an `xsi:type`; the reader knew RGB (`r g b`) and grey (`w`)
  only, so device-CMYK colours (`c m y k`) were dropped.

Census of the public corpus (counts only, `tools/thumbs/color_models.py` over
`kn dump --fields` of every deck, plus scans of the Keynote 2-5 XML and of the TIFFs):

| What | Count |
| --- | --- |
| Keynote 6+ colour messages, model 1, fields 1 3 4 5 6 12, space 1 | 221 807 |
| Keynote 6+ colour messages, model 1, fields 1 3 4 5 6, no space | 69 876 |
| Keynote 6+ colour messages with space 2, another model, or other fields | 0 |
| Keynote 2-5 `calibrated-rgb` / `device-rgb` / `calibrated-white` colours | 53 309 / 374 / 24 512 |
| Keynote 2-5 `device-cmyk` colours (dirs 2-4 `themes.key`) | 68 |
| Keynote 2-5 colours with a `sfa:custom-space-color` child (ICC components) | 2 013 |
| TIFF pictures with an ICC profile: Apple RGB / sRGB / Adobe RGB | 87 / 31 / 3 (of 178) |

So the P3 fact comes from newer private decks only; public decks have no P3 colour, no grey
or CMYK model in field 1 and no extra colour fields.

## Decision

- **The model keeps the stored colour.** `Color` gains `space: ColorSpace` (`Srgb`, the
  default, or `DisplayP3`); `Color` derives `Default`, and `Color::new(r, g, b, a)` makes an
  sRGB colour, so literals with `..Default::default()` and constructor calls keep compiling.
  `Color::to_srgb()` is the old conversion (linearise, 3x3 matrix, encode, clip) for every
  output that only knows sRGB: text and Markdown outputs, the style listing, and the
  theme-picture tint mix (whose grey is an sRGB value). The differential crate is unchanged
  (it compares stored values; the public corpus has no P3 colour to compare).
- **The page writes P3 twice where CSS allows it** (`keynote-render/src/css_color.rs`):
  `background:rgba(...);background:color(display-p3 r g b / a);`, the same for `color`,
  gradients (the whole gradient again with the P3 stops in their own space) and
  `filter:drop-shadow(...)`. A browser that does not know `color()` drops the second
  declaration and shows the sRGB fallback, which is exactly what it showed before; one that
  knows it shows the full colour on a wide-gamut screen and maps it to the screen otherwise.
  sRGB colours are written once, as before, so pages of decks without P3 colours do not
  change by a byte.
- **SVG attributes hold one value** (`fill`, `stroke`, `stop-color` in shapes, line ends,
  table lines and charts), so there a P3 colour is written as `color(display-p3 ...)` alone.
  Current Chrome, Safari and Firefox read it; a browser too old for `color()` paints such a
  colour as the attribute's default. sRGB colours stay `rgba(...)`.
- **A TIFF's ICC profile goes into the PNG** (`browser_png.rs`): an `iCCP` chunk named
  `ICC Profile` holding the zlib-compressed profile, before `IDAT`. Pixels are not converted
  (no colour-management code, no new dependency); the browser converts as it does for any
  tagged PNG or JPEG. The profile is carried only when it describes the PNG's pixels, as the
  PNG specification requires: an `RGB ` profile for RGB(A) PNGs, `GRAY` for grey ones, at
  least the 128-byte ICC header with the `acsp` signature, at most 4 MB. A CMYK TIFF becomes
  RGB through the naive ink formula, so its CMYK profile is dropped (as before).
- **PDF pictures need nothing new**: `hayro` converts ICC-based and calibrated colour spaces
  to sRGB while rendering (its `color/icc.rs` converts to an sRGB destination profile through
  `moxcms`), so its PNG is sRGB and is written without a profile, which browsers read as sRGB.
- **Keynote 2-5 device CMYK** is read as RGB with `(1 - ink)(1 - black)`, the same formula
  the TIFF path uses. Inferred: no Keynote rendering of those 68 colours was checked (dirs
  2-4 have no per-slide thumbnails, and they sit in theme styles). The `custom-space-color`
  child some colours carry is not read: the colour's own `r g b` attributes are Keynote's
  device-space version of it, and converting the ICC components would need a colour
  management module.

## Consequences

- P3 colours are faithful on P3 screens in the page and the web player; sRGB-only paths
  (text outputs, the PDF print through a browser that maps to sRGB) show what they showed.
- Decks without P3 colours render byte-for-byte as before; public thumbnail scores cannot
  move from the P3 part (none in the public corpus). The TIFF profiles change the colours
  of 121 pictures in Keynote 1-4 decks (Apple RGB's gamma 1.8 is the visible one), which
  have no per-slide thumbnails to score against.
- Not done: Keynote 2-5 `calibrated-rgb` is Apple's calibrated (generic) RGB rather than
  sRGB; it is still treated as sRGB. Changing that would move every
  Keynote 2-5 colour on a guess.
