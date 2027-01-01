# Fonts and text placement

How Keynote's text looks, for the HTML renderer: which face a run uses, and where its lines
sit in the box. Sources as in [README.md](README.md); **thumbs** means measured on Keynote's
own slide thumbnails against our rendering (`tools/thumbs/compare.py --pairs`).

## Faces

| Fact | Source |
| --- | --- |
| A run names its face by PostScript name (`HelveticaNeue-Medium`, `GillSans-Light`); the bold and italic flags are stored as well and may disagree with the name (`HelveticaNeue-Medium` with bold off) | corpus: dir 7 `macwrite.key`; `kn text --styles` |
| The name decides the face: a title stored as `HelveticaNeue-Medium`, bold off, draws as Medium (heavier than regular) | thumbs: dir 7 `macwrite.key` slides 1-12 |
| Weight words after the `-`: Thin/Hairline 100, UltraLight/ExtraLight 200, Light 300, Medium 500, SemiBold/DemiBold 600, Bold 700, ExtraBold/UltraBold/Heavy 800, Black/ExtraBlack 900; `W1`..`W9` (Hiragino) = 100..900; Italic/Oblique/`It` = italic; Condensed/Narrow/Compressed/Extended = width | OpenType `usWeightClass` naming convention; corpus names: see census below |
| Public corpus fonts (runs): GillSans 255, Helvetica-Light 223, Times-Roman 194, Courier 116, HoeflerText-Regular 104, HelveticaNeue 53, HelveticaNeue-Medium 15, HelveticaNeue-Bold 12, Menlo-Regular 10, GillSans-Light 4, Geneva 4, MarkerFelt-Thin 1; 792 runs name no font | corpus: all 9 dirs, `tools/thumbs/font_census.py` |
| A private set of 65 Keynote 6+ decks is almost all Helvetica Neue (runs): HelveticaNeue-Medium 18,901, HelveticaNeue 15,106, HelveticaNeue-Bold 1,493, Times-Roman 474, ArialMT 123, Helvetica-Light 112, GillSans 89, Helvetica 88; titles are mostly 112 pt, body 48 pt | private census (counts only) |

## Fallbacks without the Mac fonts

| Fact | Source |
| --- | --- |
| Helvetica Neue regular has about Arial's widths (Liberation Sans, Arimo): body lines in the thumbnails end within 1% of ours | thumbs: dir 7 `macwrite.key` slide 5 |
| Helvetica Neue Medium is about 4-5% wider than Arial regular (`MacWrite format`: 633 vs 603 px; `Formats`: 308 vs 296) | thumbs: dir 7 `macwrite.key` slides 1, 4, 7 |
| Helvetica Neue's lines: baseline about 0.98 em below the line top, descent 0.21 em, lines about 1.19-1.2 em apart (Arial: 0.905, 0.212, 1.149): a bottom-aligned title ends 0.21 em below its baseline | thumbs: dir 7 `macwrite.key` slides 1, 2, 5 |
| Our `kn Helvetica Neue` faces (`fonts.css`) are Arial / Liberation Sans / Arimo with those line metrics (`ascent-override: 98%`, `descent-override: 21.3%`, no line gap); `kn Helvetica Neue Medium` is the regular face 4% larger. They are used only when Helvetica Neue itself is missing. Best of the tried variants (bold face scaled 96%, plain bold, synthetic stroke, size 102/106%, line height 1.193 / 1.2) | thumbs: dir 7 `macwrite.key`, dir 8 `test_alignement.key` |
| Helvetica (the old PostScript family, `Helvetica`, `Helvetica-Bold`, `Helvetica-Light`...) stores a 1 em line in the free stand-ins' terms; Keynote draws its lines 1.15 em apart. Our `kn Helvetica` faces carry that (`ascent-override: 92%`, `descent-override: 23%`, no line gap). Times and Courier were tried the same way and taken out: no slide better, a Courier deck worse by up to 1.1 points | thumbs: downloaded sample, a Helvetica deck |
| A heavier stroke alone (CSS text stroke, or bold) does not bring titles closer: pixel differences come from glyph position and size | thumbs: same decks |
| A face that is not installed falls back by its kind, read from its name alone (`font_kind.rs`, ADR 0048): monospace words (mono, courier, menlo, consol, code, ...) first, sans words (sans, gothic, grotesk) before serif words (serif, times, garamond, antiqua, charter, century, mincho, ...), handwriting words to `cursive`, else `sans-serif`; condensed and rounded names try narrow and rounded faces first; Palatino and Book Antiqua (a copy of Palatino's design) try each other | downloaded decks, counts only: 386 font names; faces missing on the measuring machine that fell to the wrong kind before: Fira Code (1,671 runs), PragmataPro (693), Book Antiqua (416), Consolas (310), Charter (304), American Typewriter (283), Merriweather (164), Bookman Old Style (151), Century Schoolbook (41); a Book Antiqua title shows as a serif in Keynote's thumbnail |

## Shrink to fit

| Fact | Source |
| --- | --- |
| Shrink-to-fit boxes (titles) draw their text smaller until it fits, also when printed: a two-line 80 pt title in a 170 pt box shows at about 67 pt | thumbs: dir 7 `macwrite.key` slide 5 |
| Print pages run the same shrink script as the viewer (before, printed titles kept their full size) | `tools/thumbs/compare.py`: dir 7 `macwrite.key` 6.0% -> 4.9% |
| Paragraph space before and after shrinks with the text: a 32 pt list with 42 pt space after, shrunk to about 21 pt, keeps its ten lines in the box at about 54 pt apart | thumbs: dir 7 `macwrite.key` slide 7 |
| A list label's width (stored in ems of the text, Keynote 6+) shrinks with the text too; the label indent (points) does not: a 112 pt list shrunk to about 0.4 starts its text 46 pt after the bullet, not the unshrunk 117 pt | thumbs: own decks, three decks 21 slides better and none worse (8.4% -> 5.8%, 9.3% -> 7.5%); downloaded sample 6 better, 2 worse by under 0.5 points |
| A label wider than its stored width pushes its text along (the width is a minimum): in a numbered list with labels 0.78 em wide, "10." and "12." are followed by their text, not drawn over it | thumbs: downloaded sample 8 slides better, none worse; own decks none moved |
