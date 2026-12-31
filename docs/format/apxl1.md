# Keynote 1 (APXL 1, `presentation.apxl`)

Keynote 1 stores a deck as one XML file, `presentation.apxl` (root `presentation
version="36"` in both public files), next to its pictures. Sources: the two public decks
`corpus/libetonyek-test/testset/Keynote/1/test1.key` and `test2.key` (5 slides), libetonyek's
output for them (`*.key.raw`) and Keynote's own slide thumbnails inside them. A fact checked
only against the XML is marked *inferred*. Slide list, masters, notes and the slide size are
in [apxl.md](apxl.md).

## Values

| Fact | Source |
| --- | --- |
| Colours are attribute text: `g<level>` is a grey (`g1` white, `g0` black), `r g b` or `r g b a` are 0-1 channels | `font-color="g1"` printed `#ffffff` and `0.625797 1 0.133601` printed `#9fff21` by libetonyek (`test1.key`); `fill-color="0.843137 0.651623 0.322174 0.25"` (`test2.key`) |
| Points are slide points, y down; pairs are `"x y"` / `"w h"` | libetonyek frames, e.g. `shape transformation="1 0 0 1 249 189"` at 3.4583 in, 2.625 in (`test1.key`) |
| `transformation="a b c d tx ty"` is an affine map: x' = a x + c y + tx, y' = b x + d y + ty; absent means none | `test2.key` picture `0.78125 0 0 0.78125 0 0` with `natural-size="1024 768"` printed 800 x 600 at 0, 0; rotation terms (b, c) are *inferred*, never non-zero in the corpus |

## Prototypes

| Fact | Source |
| --- | --- |
| `theme/prototype-drawables` holds one `shape`, `line`, `image`, `textbox` with the default style of new objects; a master may have its own `prototype-drawables` (`test2.key`: every master) | `test1.key`, `test2.key` |
| An object without a style attribute or `styles/*` child takes it from the master's prototype of its kind, then the theme's | slide 2 of `test1.key`: shapes with no styles printed the theme prototype's tiled `tile_blackboard_yellow.jpg` and no stroke; slide 3 of `test2.key`: the text box printed the master prototype's shadow (`offset 3 angle 45 opacity 0.75` -> 2.1213 pt x and y, 75 %) |
| Geometry (`transformation`, `size`) is not inherited from prototypes | `test1.key` master pictures have no `transformation` and fill the slide (identity); the prototype's `0.78125` would not |

## Objects and drawing order

| Fact | Source |
| --- | --- |
| A slide's objects are the children of `drawables`: `title`, `body`, `textbox`, `shape`, `line`, `image`, `plugin`, in drawing order, back to front | `test1.key` slide 2; the order is *inferred* from Keynote 2-5 (no overlap in the corpus decides it) |
| `shape path="M .. L .. C .. Z"` in the shape's own units, placed by `transformation` | `test1.key` slide 2: five shapes match libetonyek's `drawPath` points |
| A path may end with a lone `M` (`... Z M 0 100`); it draws nothing | `test1.key`; libetonyek prints no trailing move |
| `line tail="x y" head="x y"`, slide points, no `transformation` | `test1.key`: libetonyek `drawPolyline` from 125, 131 to 648, 131 |
| `image image-data natural-size [transformation] opacity`: the picture is its natural size under the transformation | `test2.key` master `Photo - Vertical`, libetonyek `drawGraphicObject` 800 x 600 at 0, 0 |
| `textbox size="w h" transformation` with a `content` child | `test2.key` slide 3 (libetonyek prints 199 pt wide for `size="199.5 35"`; ours keeps 199.5) |
| Fill: `styles/fill-style fill-type` `none`, `color` (`fill-color`), `image` (`image-data`, `image-scale` `tile` or `scale-to-fit`), `gradient` (child `gradient start-color end-color gradient-angle`) | `test1.key` slide 2 and prototypes; libetonyek prints `tile` as `style:repeat: repeat` and `scale-to-fit` as `stretch`; gradients only occur in chart prototypes (direction *inferred*) |
| Stroke: `stroke-color`, `stroke-width` attributes, drawn only when `styles/dash-style pattern="solid"` (`none` draws no outline) | libetonyek: `draw:stroke: none` for the theme shape prototype (`pattern="none"`), solid 2 pt white for the line (`pattern="solid"`, `g1`) |
| Shadow: `styles/shadow-style offset angle radius opacity [color]`, none at opacity 0, black without `color` | `test2.key` slide 3 (above) |
| `opacity` attribute, 0-1 | `test1.key`, `test2.key` (always 1 in the corpus) |

## Text

| Fact | Source |
| --- | --- |
| `content` attributes style its whole text: `font-name` (PostScript), `font-size`, `font-color`, `paragraph-alignment` (`center`, `right`, `justified`; absent = left), `paragraph-head-indent`, `paragraph-first-line-indent`, `tab-stops` | `test2.key` slide 2: libetonyek prints `center`, `right`, `justify` and #343434 for `0.205645` grey |
| `paragraph-head-indent` (left indent) and `paragraph-first-line-indent` in points; `tab-stops` = pairs `kind position`, kinds `L` left, `C` centre, `R` right, `D` decimal (ADR 0039) | `test1.key`, `test2.key` (`L 75 D 124.5 L 137.5 R 181.5 C 194.5` = libetonyek's left, char `.`, left, right, center stops) |
| `metadata` holds only `application-name`, `application-version`, `time-stamp`: no title, authors or keywords | `test1.key`, `test2.key` |
| Line feeds in `content` are paragraph breaks; text in CDATA is surrounded by the file's indentation | `test1.key` table cell `true`, `test2.key` notes |
| A slide's title and body are its `bullets`: `bullet level` 0 is the title, deeper levels the body; empty ones are dropped | libetonyek: one text object each, the empty title of `test2.key` slide 2 not printed |
| The title and body frames are `drawables/title` and `body` (`size`, `location`) of the slide, else of its master; `visibility` and `vertical-alignment` `tracks-master` take the master's value | `test1.key`, `test2.key` (libetonyek frames) |
| `visibility="hidden"` hides the title or body | masters `Blank`, `Photo - *` in both decks; *inferred* (no slide of the corpus uses one with text) |
| `bullet marker-type` `inherited` takes the master's `prototype-bullets/bullet` of the same level: its `marker-type`, bullet style and `spacing`; `none`, `character` (`character-bullet-style size-technique size` with `bullet-characters` text), `sequence` (`sequence-bullet-style sequence-type="arabic" format-string="%@."`), `image` (`image-bullet-style image-data`) | `test2.key` slides 1-2; libetonyek prints Keynote 1 bullets as plain paragraphs (no list), so labels are checked against the thumbnails only |
| A bullet's `content` with no attributes takes them from the master's prototype bullet of its level | *inferred*; every stored `content` in the corpus repeats them |
| `spacing` (points) is the space between bullets | thumbnail of `test2.key` slide 2: 30 pt lines with `spacing="27"` repeat every 66 pt; *inferred* that it goes above each bullet but the first |
| `body bullet-indentation="0 20 48 75 102 130"`: the indent of each level, in points | `test1.key`, `test2.key`; *inferred* (Keynote's thumbnails put level-1 labels at the body's left) |
| Characters bullets keep the left indent while centred or right-aligned text moves | thumbnail of `test2.key` slide 2; not reproduced: our labels sit in front of the text |

## Backgrounds and masters

| Fact | Source |
| --- | --- |
| A master's background is its `background-fill-style` (`fill-type` `color` or `image`, as fill styles); slides show their master's | libetonyek prints it on `startMasterSlide` (bitmap of `Gradient_BK.jpg`, solid #1b1e24 for `0.10748 0.119763 0.14433`) |
| A slide's own `background-fill-style` | *inferred*: read when present, none in the corpus |
| A master's `drawables` hold its placeholders (`title`, `body`, `page-number`, prompts only) and objects drawn on its slides (the `Photo - *` masters' locked full-slide `image`) | libetonyek prints the picture in the master layer of `test2.key` |
| `page-number` (with `text-attributes`) is hidden on every master of the corpus | `test1.key`, `test2.key`; not drawn |
| `locked="true"` on a drawable: locked (`ObjectInfo::locked`, drawn as usual; ADR 0041) | `test1.key`, `test2.key`: the `Photo - *` masters' full-slide pictures |
| `thumbnails/thumbnail file="thumbs/st0.tiff" size="60 45"`: Keynote's slide thumbnail (`mtN.tiff` for masters) | `test1.key`, `test2.key` |

## Tables

| Fact | Source |
| --- | --- |
| A table is a `plugin` with `plugin-data/plugin:table key="root" size="{w, h}"` and `string key="MIMEType"` `application/apple-sticks`; the `plugin` `transformation` places it | `test1.key` slide 2; libetonyek prints nothing for it, the thumbnail shows the grid at 413, 171 |
| Grid points are `plugin:node pos="{x, y}" ident`, y up from the table's bottom (`y = h` is the top row) | `test1.key`: the cell holding `3` has nodes at y 350 and 233.333; the thumbnail shows `3` in the top row |
| Each `plugin:element tl tr bl br type="text"` is a cell from node `tl` to node `br` (a merged cell spans several grid steps) with a `content` and a `dict` (empty in the corpus) | `test1.key` |
| Each `plugin:segment direction start end` is one drawn piece of grid line between two nodes | `test1.key` (24 segments for a 3 x 3 grid) |
| The master's `prototype-plugin key="Sticks"` (else the theme's) gives the defaults as `string` key / value pairs in `prototype-data`: `CPTextProperty` (`content`), `CPFillProperty` (`fill-style`), `CPBorderColorProperty` (`color`), `CPStrokeWidthProperty`, `CPBorderOpacityProperty`, `CPCellOpacityProperty`, `CPVerticalAlignmentProperty` (`number`), `CPStrokePatternProperty` (`dash-style`, or `reference id-ref` naming one) | `test1.key` (white 2 pt borders, as in the thumbnail), `test2.key` |
| Other `prototype-plugin` keys hold chart defaults (`PieDefaults`, `LineGeometry`, ...) | `test1.key`; no chart on a slide of the corpus |

## Not read yet

- Cell `dict`s and segment `dict`s (per-cell and per-line overrides): empty in the corpus.
- `CPVerticalAlignmentProperty`, `CPCellOpacityProperty`, bullet label colours and fonts
  (`bullet-characters font-color`), the shadow of text boxes, picture borders
  (`stroke-color` / `stroke-width` on `image`), `line-head-style` / `line-tail-style`
  (`is-filled`; no arrow kind is stored in the corpus).
- Charts (`plugin` with chart data), groups, movies, builds and transitions
  (`transition-style`), rotated objects: none on a slide of the public corpus.
- The `page-number` placeholder (hidden everywhere in the corpus), `guides`, `ui-state`.

## Document facts

| Fact | Source |
| --- | --- |
| `metadata` holds `application-name` and `application-version` (`Keynote`, `92`) and a `time-stamp` (`1970-01-03 02:33:54 +0100`); read as the application and the time stamp, as stored (ADR 0044) | `test1.key`, `test2.key` |
