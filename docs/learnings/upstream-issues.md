# Upstream issues

Findings in other projects we compare against, written so each can be filed as it stands.
We never file them ourselves (AGENTS.md rule 12); the owner decides. Clean room (ADR 0002):
every finding comes from the other project's **output** (for libetonyek the committed
`corpus/libetonyek-test/testset/Keynote/*/*.raw` traces), Keynote's own thumbnails in the
decks, and our measurements. Nobody read libetonyek's source to write this.

Status: **ready** (reproduction and expected behaviour checked against Keynote's thumbnail or
the same deck saved by another Keynote), **draft** (needs one more check), **not a bug**,
**note** (worth knowing, nothing to fix).

Deck paths are relative to `corpus/libetonyek-test/testset/Keynote/` (libetonyek's own test
set, so its maintainers have every file).

## libetonyek: ready to file

### 1. Keynote 6: slides nested under another slide come out before their parent

- **Reproduction**: `6/slide-hierarchy.key` (six slides, slides 2-6 indented under slide 1).
  libetonyek's masters per slide: `MasterSlide0` ×4, `MasterSlide1`, `MasterSlide0`; the
  title slide (the only one on its master) is printed 5th.
- **Expected**: the order Keynote shows, title slide first, as libetonyek itself prints for the
  same deck saved by Keynote 5 (`5/slide-hierarchy.key`: `Title & Subtitle`, then
  `Title & Bullets` ×5) and by Keynote 7 and 9 (`MasterSlide0`, then `MasterSlide1` ×5).
- **Proposed fix**: walk the Keynote 6 slide tree parent first, then its children (depth
  first, pre-order), as for Keynote 7+.
- **Impact**: slide order wrong for every Keynote 6 deck with indented slides.
- **Status**: ready (`reports/masters.md`); open in `reports/known-differences.toml`: the
  deck's own thumbnails are blank, so only the other saves show the order.

### 2. Keynote 1: fractional object sizes are truncated to whole points

- **Reproduction**: `1/test2.key` slide 3, a text box stored with `size="199.5 35"`.
  libetonyek prints `svg:width: 2.7639in` (199 pt); 199.5 pt is 2.7708 in.
- **Expected**: 2.7708 in, the stored size.
- **Proposed fix**: read Keynote 1 sizes and positions as decimal numbers.
- **Impact**: frames off by up to 1 pt.
- **Status**: ready (`reports/geometry.md`); open in `reports/known-differences.toml`: half a
  point of a text frame does not show in Keynote's thumbnails.

### 3. Keynote 6+: custom bullet characters and picture bullets print as `•`

- **Reproduction**: `9/list.key` slide 1 (also 6, 7, 8). Keynote's thumbnail shows a `★`
  bullet on level 1 and a small picture bullet on level 2; libetonyek prints
  `text:bullet-char: •` for both.
- **Expected**: `text:bullet-char: ★` on level 1; a picture bullet (or at least not a plain
  dot) on level 2.
- **Proposed fix**: take the bullet text and the bullet picture from the list style's level,
  not a default bullet.
- **Impact**: 4 of the 5 list differences in `reports/lists.md`.
- **Status**: ready.

### 4. Keynote 6+: contact shadows print as sideways drop shadows

- **Reproduction**: `9/shape-style.key` slide 8 (also 5-8): nine squares with nine shadow
  styles, three of them contact shadows. libetonyek prints those as drop shadows offset
  straight right (red `draw:shadow-offset-x: 10pt`, green `27pt`, y 0). Keynote's thumbnail
  shows no shadow to the right of any square; the red and green ones are flat soft bands
  under the bottom edge.
- **Expected**: a shadow under the shape (ODF has no contact shadow; a downward offset is
  closest), not a copy of the outline beside it.
- **Proposed fix**: honour the kind stored with the shadow (drop, contact, curved); for a
  contact shadow, put it under the bottom edge.
- **Impact**: contact shadows point the wrong way.
- **Status**: ready.

### 5. Keynote 2-3: cells under a merge print as ordinary empty cells

- **Reproduction**: `2/tables.key` slide 4 (also 3): the first cell spans two columns
  (`table:number-columns-spanned: 2`), yet the cell it covers is opened as a normal empty cell
  (`openTableCell(librevenge:column: 1, librevenge:row: 0)`), so the row has one cell too
  many. The Keynote 4 and 5 saves of the same deck print `insertCoveredTableCell`.
- **Expected**: `insertCoveredTableCell` for every cell under a merge, as for Keynote 4-5.
- **Proposed fix**: mark the cells a span covers in Keynote 2-3 tables as covered.
- **Status**: ready (`reports/tables.md` counts them as equal only by tolerating this).

### 6. Keynote 3: comments are not printed

- **Reproduction**: `3/comment.key` slide 1 holds one comment, "A comment"; libetonyek prints
  none. The Keynote 4 save (`4/comment.key`) prints `insertText(A comment)`.
- **Expected**: the comment, as for Keynote 4-5.
- **Proposed fix**: read Keynote 3 comments the way Keynote 4 comments are read.
- **Status**: ready (`reports/comments.md`, "Ours only").

### 7. Keynote 6+: banded table rows start one row early

- **Reproduction**: `9/table-borders-colors.key` (one header row): libetonyek prints the
  banded fill `#e3e5e8` on table rows 1 and 3; `8/group_complex.key` likewise (`#efefef`).
- **Expected**: rows 2 and 4, the second and fourth body rows, as Keynote's `preview.jpg`
  of both decks shows (the first body row stays white).
- **Proposed fix**: band every second body row counting from the first body row, so the
  first body row is never banded.
- **Impact**: every banded Keynote 6+ table has its stripes on the wrong rows.
- **Status**: ready (`reports/cell-styles.md`).
### 7. Keynote 2-5: list labels are read one level too shallow

- **Reproduction**: `5/bullets.key` slide 1. The body paragraphs "bullet 1" and "bullet 2"
  have `sf:list-level="1"`; their list style's `listLabelTypes` array starts with the title
  level (`none`), then `text` bullets. libetonyek prints "bullet 1" and "bullet 2" with no
  list, and "bullet 2.1" (`list-level` 2) with a 171 % `•`, item 1's.
- **Expected**: what Keynote's own thumbnail (`thumbs/st0.jpg`) shows: a bullet before
  "bullet 1" and "bullet 2", smaller bullets on the second level; label item N for
  `sf:list-level` N. Same in `5/styles.key` slide 1, `5/styles2.key`, `5/text-format.key`
  slide 2.
- **Proposed fix**: index the per-level arrays (`listLabelTypes`, `listLabelIndents`,
  `listTextIndents`, `listLabelGeometries`) with `sf:list-level` itself.
- **Impact**: missing first-level bullets and wrong bullet sizes on every Keynote 2-5 body.
- **Status**: ready (ADR 0021; the lists gate leaves Keynote 2-5 out).

### 8. Keynote 4-5: banded table rows are not printed

- **Reproduction**: `5/tables.key` slide 6 (banded rows on, banded fill a 30 % grey) and
  `4/tables.key` slide 6 (the same table): libetonyek prints no `fo:background-color` on
  any body row. `5/table-borders-colors.key` (banded fill `#dcdfe2`): libetonyek prints
  `#ffffff` on every body cell without an own style.
- **Expected**: the second (and fourth, ...) body row filled, as Keynote's thumbnail of
  `5/tables.key` slide 6 (`thumbs/st5.jpg`, the middle row grey) and the preview of the
  same table saved by Keynote 6 (`6/table-borders-colors.key`, rows 2 and 4 grey) show.
- **Proposed fix**: apply `SFTTableBandedCellFillProperty` to every second body row when
  `SFTTableBandedRowsProperty` is set, unless the cell's own style sets a fill.
- **Impact**: banded Keynote 4-5 tables come out unstriped.
- **Status**: ready (`reports/cell-styles.md`: 7 cells).

### 9. Keynote 6+: some list items lose their bullet

- **Reproduction**: `7/macwrite.key`. Slide 4: the first body paragraph (a URL) is printed
  as a plain paragraph before the list, outside any `openListElement`. Slide 8: the item
  `a text can be stored normally, ...` opens a list level without `text:bullet-char`.
- **Expected**: what Keynote's thumbnails of slides 4 and 8 (266 x 200 px) show: a bullet
  before the URL, and a small mark before `a text can be stored normally`.
- **Impact**: bullets missing on some Keynote 6+ list items (with finding 3, all of
  `reports/lists.md`'s differences in this deck).
- **Status**: ready (`reports/known-differences.toml`, lists, proven).

### 10. Keynote 5-9: a theme picture that is not in the package is dropped or flattened

- **Reproduction**: `5/masters.key` slides 8-12: photo placeholders whose picture lives in
  Keynote's theme (`Shared/...`, not in the file); libetonyek prints no picture. `6/slide-bg.key`
  slide 5: a texture background not in the file; libetonyek prints no fill; `7-9/slide-bg.key`
  slide 5: it prints solid `#a8a8a8`.
- **Expected**: what Keynote's thumbnails show: a photo at the placeholder's frame on slides
  8-12, a grey grained texture on slide 5. Without the picture, at least a picture fill (or
  a placeholder), not "nothing" or a flat colour.
- **Status**: ready (`reports/known-differences.toml`, media and backgrounds, proven).

### 11. Keynote 2-5: a turned picture prints as an unturned box with a wrong height

- **Reproduction**: `2/media.key` slide 3 (also 3, 4): a picture 182 x 192 pt turned by
  37.4 degrees (`sf:angle`). libetonyek prints `svg:width: 3.6282in, svg:height: 0.5806in`
  (261 x 42 pt) and no rotation: the width is the turned picture's width
  (182 cos + 192 sin), the height `|182 sin - 192 cos|` instead of `182 sin + 192 cos`.
  The Keynote 5 save prints width and height swapped (`5/media.key`, 2013 trace).
- **Expected**: the stored frame with a rotation (or at least the turned picture's full
  bounding box, 261 x 263 pt).
- **Status**: draft: Keynote 2-4 decks hold no slide thumbnails; the Keynote 5 save's
  thumbnail shows the picture turned about its centre.

## libetonyek: drafts

| Finding | Evidence | Still to check | Status |
| --- | --- | --- | --- |
| Text boxes that grow with their text store a zero size; libetonyek invents a size from the text and places the box on the stored point by alignment | `8/test_alignement.key` slide 1 (six boxes), `7/macwrite.key` slide 2 (`reports/geometry.md`); `preview.jpg` of `8/test_alignement.key` draws each text where libetonyek's box is (left edge, centre or right edge on the point, vertically centred) | nothing | not a bug: a different representation; open in `reports/geometry.md` (ADR 0036) |
| Numbers cell values 400 s off: the date prints as 2012-01-03 00:06:40 and the duration as 82943:53:20 | `Numbers/6/cell-formats.numbers` (stored seconds 347241600 and 298598400); Apple's `preview.jpg` shows `1/3/12 12:00 AM` and `82944h 0m 0s` | the same file in `Numbers/5` | draft (Numbers, outside our comparison) |
| Keynote 1 tables (plug-in data) are not printed at all | `1/*.key`; libetonyek prints no table | a feature request, not a bug | draft |
| Keynote 6+ table text gets a text shadow that the style stores switched off (`fo:text-shadow: #000000 212* -212*` = 5 pt at 315 degrees, character property 21 with field 6 = 0) | `8/group_complex.key` header cells `B1`, `A2`; 6-9 `table-borders-colors.key` (8 cells); Keynote's `preview.jpg` of `group_complex.key` (1024 px) shows both labels without any shadow | the unit of `212*` (fitted: 1/60 pt) | draft (table text is outside `reports/characters.md`, ADR 0038) |

## libetonyek: checked, not bugs

| Finding | Evidence | Verdict |
| --- | --- | --- |
| Whitespace-only character data between inline elements is dropped (`another` + newline + `text` gives "anothertext") | 2, 3, 5 `styles.key`, 3 `text-long.key`; hand-indented files, Keynote writes no such whitespace | not a bug (ambiguous input); our reader keeps it |
| Repeated master names get a counter (`Title & Bullets0`) | 2-4 `themes.key` (16 themes) | not a bug (ODF needs unique page names) |
| Colour channels come out as `unsigned(v * 256 - 0.5)`, not rounded `v * 255` (0.5124 gives 0x82, not 0x83) | 9 `text-format.key` | note: colours one step off |
| Table grid lines from the table style (header separators, outer frame, body lines) and picture cell fills are not printed; only a cell's own borders and colour fills are | 6-9 `table-borders-colors.key`: the dashed purple frame and blue body lines of Keynote's preview are missing | note: a gap, not wrong output |
| Older traces prefix calls with `RawPainter::` | `5/media.key.raw` | not a bug (old trace format) |
| Radial gradients look swapped (`start-color #00397a`, `end-color #0065c0`) | 6-9 `slide-bg.key` slide 4; Keynote's thumbnail is lighter in the centre | not a bug: an ODF radial gradient runs from the edge (start) to the centre (end) |
| A picture fill whose picture is not in the file prints as solid `#a8a8a8` | 7-9 `slide-bg.key` slide 5; Keynote's thumbnail shows a grey grained texture | wrong kind of fill: see finding 10 (proven in `reports/known-differences.toml`) |
| Callouts: libetonyek draws a path with a tail where we draw a box | 5-9 `callout-shapes.key`, `shapes.key` shape 12; Keynote's thumbnail shows the tail | not a bug; fixed on our side (`iwa_shape_callout.rs`) |
| A flipped Keynote 2-5 square: libetonyek at y 308-408 pt, ours at 220-320 | 3-5 `shape-transformations.key` slide 4; Keynote's 60 × 45 px thumbnail has it on rows 18-23 (307-410 pt) | not a bug; fixed on our side (group flips) |
| A callout tail whose base runs round a rounded corner continues on the next side from the end of that corner by the distance it ran past the corner on the square box (`L 512 434` = radius 45.9 + 3.9), so the tail is a straight wedge to the middle of the bottom | 5-9 `callout-shapes.key` slide 5 (radius 45.9, tail 11.5); Keynote's thumbnail (dir 9, 266 x 200 px) shows a concave notch between tail and body where ours has it: the 19 px that only libetonyek's outline covers average grey 183 (fill 96, white 255), and no pixel is covered by ours only. Keynote 4's stored bezier (`4/callout-shapes.key`) is no reference: it differs from both readers on the other callouts too (square callout base 19 pt apart). Checked again by eye on the enlarged dir 7, 8 and 9 thumbnails with both tail edges drawn on them: libetonyek's straight edge runs through the white notch | ready for dirs 7-9 (proven in `reports/known-differences.toml`); dirs 5-6 open (60 x 45 px thumbnails) |
| A Keynote 5 graphic style with `sf:fill` = `sf:null` is drawn with its parent's picture fill | `5/shape-style.key` slide 1 (`draw:fill: bitmap`); the same slide saved by Keynote 6-9 prints `draw:fill: none`, and Keynote's own thumbnail of it (dir 6) is an empty slide | draft: explicit none ignored |
| A Keynote 5 shape with text whose fill comes from the theme's shape style (a picture fill) prints as a text object with `draw:fill: none` | `5/styles2.key` slide 7 (white text on a 100 x 100 square at 245, 200); Keynote's thumbnail (60 x 45 px) shows a dark filled square at pixels 14-20 x 12-18 | ready (proven in `reports/known-differences.toml`, shapes) |
| A Keynote 2-4 shape with text and a fill prints as a filled text object, not a path | 2-4 `styles2.key` slide 9, `4/shape-text.key` | not a bug (same picture); `make differential` counts such text objects as rectangles |
| Shadow direction: offset x = offset × cos(angle), y = offset × sin(angle), y down | 9 `shape-style.key` slide 8: (14.9, 10.0) pt falls down-right in Keynote's thumbnail | agrees with Keynote for drop shadows; a 315° shadow is in the public set only switched off (`9/images.key`), so that case is unchecked |

## Other tools

| Tool | Finding | Status |
| --- | --- | --- |
| keynote-parser-lib | used to cross-check list-style and numbering facts; no disagreement found | nothing to file |
| Keynote's own thumbnails | newer Keynote writes them in Display P3; compared as plain sRGB, colours look wrong (one private 85-slide deck: 6 slides close before reading the colour profile, 37 after) | note: a measurement pitfall, not a bug |
| Headless Chrome (print to PDF) | long decks printed in one go lost pictures; fixed on our side with a print page that loads every picture and printing in batches of 15 slides | not filed: no minimal reproduction outside `kn` yet |
