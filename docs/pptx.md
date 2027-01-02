# PowerPoint export (`kn pptx`)

`kn pptx` writes a deck as a PowerPoint file (ADR 0049). Level 1: static slides. Every
object is placed directly on its slide, in the slide's drawing order, with the master's
objects under the slide's own; the file has one blank master and layout and no
placeholders. Builds, transitions, charts and comments are not written; what a deck holds
that the file does not show is counted on one line on standard error:

```text
$ kn pptx talk.key
talk.pptx: 24 slides
kn pptx: not carried over: 12 builds, 3 transitions, 1 chart
```

Two crates do the work: `crates/pptx-writer` writes PresentationML from a small model of
its own and knows nothing about Keynote (it may move into a repository of its own);
`crates/keynote-pptx` maps the Keynote model to it, one module per kind of object.

## What maps to what

Lengths: one Keynote point is one PowerPoint point (12,700 EMU), so a 1024 x 768 deck is
1024 x 768 points in PowerPoint and font sizes keep their proportion to the slide.

| Keynote (model) | PowerPoint (DrawingML) | Notes |
| --- | --- | --- |
| slide size | `p:sldSz` | 1024 x 768 when the deck stores none |
| slide background (own, else the master's) | `p:bg` colour, gradient or picture | pictures scaled as below |
| master's objects | drawn on every slide, under the slide's objects | no PowerPoint master |
| skipped slide | hidden slide (`show="0"`) | still in the file |
| speaker notes | notes page, one paragraph per line | |
| text box frame | text box at the frame, insets as stored (0 when none) | turn: Keynote counter-clockwise, DrawingML clockwise |
| text box of width 0 | as wide as the slide, placed from its point by alignment (left: from it, centred: around it, right: up to it), wrapping | the renderer's rule; `spAutoFit` |
| text box of height 0 | estimated height, placed around its top by vertical alignment | see "Boxes that grow" |
| Keynote 1-5 box without a layout | frame as a minimum: taller when the estimate needs it, growing down | |
| shape of height 0 painted, followed by its text | the text box painted with the shape's fill and line | the renderer's grown box |
| vertical alignment | `anchor` t / ctr / b | |
| shrink text to fit | `normAutofit` | PowerPoint recomputes it when the text is edited |
| columns | `numCol`, `spcCol` (gap x inner width) | |
| text box opacity | text colours' alpha | |
| run font (PostScript name) | family name plus bold/italic flags | `HelveticaNeue-LightItalic` is `Helvetica Neue Light`, italic; weights without a flag (Light, Medium, ...) stay in the name |
| size, colour, bold, italic | `sz`, `solidFill`, `b`, `i` | 24 pt and black when not stored (cells: 14 pt) |
| underline, strike-through (single, double) | `u`, `strike` | |
| all capitals, small capitals | `cap` | |
| title case | the text itself capitalised | DrawingML has no title case |
| letter spacing (fraction of the size) | `spc` in points | |
| superscript, subscript, baseline shift | `baseline` 30 %, -25 %, shift / size | |
| highlight | `highlight` | |
| language | `lang` (`en_GB` as `en-GB`) | |
| link on a run | `hlinkClick` to the address | |
| outlined text, text shadow | not written | counted |
| alignment, right to left | `algn`, `rtl` | natural alignment of right-to-left text is right |
| line spacing: lines / exactly / at least / between | `spcPct` / `spcPts` / `spcPts` (at least 1.2 em) / `spcPts` (1.2 em + value) | |
| space before and after | `spcBef`, `spcAft` | Keynote keeps the larger of one paragraph's after and the next one's before, none above the first and below the last; PowerPoint adds both, so the before is what is left |
| left and first-line indents | `marL`, `indent` | |
| right indent | not written | counted |
| tab stops | `tabLst` | |
| empty paragraphs before a paragraph | empty paragraphs of its size | |
| bullet label | `buChar` with the list style's font, colour and size | text starts after the label width (6+), else the text indent (2-5), else about the label's width: the renderer's rule |
| number label (`3.`, `(iv)`) | the label as text and a tab to where the text starts | |
| picture bullet | `•` | counted |
| shape path | custom geometry in the path's bounding box | the model's path is already scaled, turned and mirrored on the slide |
| fill colour, linear and radial gradient | `solidFill`, `gradFill` | gradient angle turned to clockwise |
| picture fill: stretch / fill / fit / original / tile | stretched / cropped (`srcRect`) / inset (`fillRect`) / cropped or inset per side / `tile` at 96/72 | tile size inferred, not checked |
| picture fill not in the file, theme picture | grey `#A8A8A8` | counted; theme pictures with a measured stand-in arrive as that colour |
| stroke width, colour, round ends | `ln w`, `solidFill`, `cap="rnd"` and round joins | |
| dash pattern | the nearest preset: dot, dash, long dash | ONLYOFFICE draws custom dashes solid |
| line-end marks | filled (or outlined) shapes of their own, placed by the model | DrawingML's sized presets cannot match Keynote's marks |
| shape opacity | every colour's alpha (fill, line, shadow) | |
| drop shadow | `outerShdw`: offset as distance and direction, blur, colour | |
| contact and curved shadow | drop shadow with the same offset and blur | counted |
| reflection | `reflection` from the stored opacity, fading over 0.37 of the height, at most 110 pt | the renderer's reach |
| picture | picture at the visible part, the crop as `srcRect` | |
| picture or movie flipped or turned | `flipH` / `flipV` and `rot` on its box | Keynote counter-clockwise, DrawingML clockwise; the flip comes first in both |
| picture turned inside its mask | the mask at its angle, the picture unturned in it | counted: a crop cannot turn the picture in its box |
| picture opacity | `alphaModFix` | |
| Instant Alpha outline | the picture's custom geometry | sub-paths turned so holes stay holes under the non-zero rule |
| TIFF and PDF pictures | PNG | `keynote-render`'s `browser_bytes` |
| picture not in the file, or HEIC | not drawn | counted |
| movie, sound | embedded (`videoFile` / `audioFile` plus `p14:media`) with the poster | the playable file (Keynote 2-5 reference movies point at the real one) |
| movie without a playable file | its poster as a picture | counted |
| table | table at its stored column widths and row heights | |
| merged cells | `gridSpan` / `rowSpan`, covered cells `hMerge` / `vMerge` | |
| cell text | rich paragraphs, else the value as Keynote shows it | cell alignment where a paragraph has none |
| cell fill, padding, vertical alignment | `tcPr` fill, margins, `anchor` | padding 4 / 2 pt when none |
| grid lines | each cell edge from the line segment it sits on, written on both cells | programs differ in which neighbour's border wins |
| charts, builds, transitions, comments | not written | counted |

## Boxes that grow

Keynote grows some text boxes with their text: boxes stored with height 0 (Keynote 6+),
boxes stored with width 0, and Keynote 1-5 boxes without a layout, whose frame is a
minimum. A pptx needs a size. It gets an estimate, and `spAutoFit` so that PowerPoint
recomputes it once the text is edited:

- an average character is half an em wide;
- a line is 1.2 em times the paragraph's line spacing (or its fixed spacing);
- lines wrap at the box's inner width less the paragraph's left margin; forced line
  breaks start new lines; spaces before and after add.

The box is then placed around its stored top by vertical alignment, so a wrong estimate
moves the text as little as possible: a middle-aligned box stays centred on its point.
Until the text is edited, PowerPoint and ONLYOFFICE show the estimate.

## Checking the output

The Rust tests read every written package back (`cargo test -p pptx-writer -p
keynote-pptx`). Two outside checkers, neither committed nor part of `make check`:

```sh
tools/pptx/setup.sh              # ECMA-376 schemas + ONLYOFFICE Document Builder, git-ignored
tools/pptx/check.sh talk.pptx    # package, schema, ONLYOFFICE render (PDF + PNG per slide)
make pptx-check                  # the writer's examples and every public deck
```

ONLYOFFICE (AGPL) runs as a separate program in a throwaway `debian:bookworm-slim`
container. It is lenient (a slide whose XML is cut in half renders blank with exit 0), so
the package and schema checks are the gate and the render is for looking. It draws no
shadow blur and draws custom dashes solid. It is not PowerPoint, and PowerPoint itself
has not been used to check the output yet.

`tools/pptx/compare.py` scores the ONLYOFFICE renders of the converted public decks
against Keynote's own thumbnails, as `tools/thumbs/compare.py` scores the HTML renderer.
