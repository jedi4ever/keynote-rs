# Keynote 6+ objects

Type identifiers are `MessageInfo.type`; fields are protobuf field numbers. References are
`TSP.Reference` messages with the object identifier in field 1.

| Fact | Source |
| --- | --- |
| Object 1, type 1, is the document (`KN.DocumentArchive`) | cupertino §5.2; corpus: 124/124 IWA files |
| Document field 2 references the show (type 2) | corpus: `kn dump`, dirs 6 and 9 |
| Show field 3 is the slide tree; show field 4 is the slide size (two floats, 1024 x 768 in the corpus) | corpus: `kn dump` |
| Newer files: slide tree field 2 is the flat, ordered list of slide nodes (type 4) | corpus: dir 9 `slide-hierarchy.key` (6 nodes, 6 slides) |
| Keynote 6: slide tree field 1 is one root node without a slide; node field 1 lists child nodes | corpus: dir 6 `slide-hierarchy.key` |
| Slide node field 2 references the slide (type 5) | corpus: dirs 6 and 9 |
| Reading the tree depth first gives libetonyek's slide count for every IWA file | corpus: 124/124 (`make differential`) |
| Master slides are type 5 objects in `Index/MasterSlide-*.iwa`, reached from other nodes, not from the slide tree | corpus: dir 9 `bullets.key` |

## Slide text and notes

| Fact | Source |
| --- | --- |
| Slide field 7 lists the visible drawables in order; hidden placeholders (e.g. slide number, slide field 20) are not in it | corpus: dir 9 `notes1.key`; libetonyek omits the hidden ones too |
| Slide fields 5 and 6 reference the title and body placeholders | corpus: dir 9 `notes1.key` |
| Drawable types on slides: 2011 text shape, 7 placeholder, 3005 image, 2014 comment, 3008 group, 6000 table | corpus: census of slide field 7 over dirs 6-9 (526 / 250 / 38 / 20 / 13 / 4) |
| Placeholder (7): field 1 is its text shape; shape field 2 references the owned text storage (type 2001) | corpus: dir 9 `notes1.key` |
| Group (3008): repeated field 2 references the child drawables | corpus: dir 9 `shape-groups.key` |
| Storage (2001) field 3 is the plain text; paragraphs end with `\n`; U+FFFC anchors attachments and fields | cupertino §7 |
| Slide field 27 references the note (type 15); note field 1 references its storage | corpus: dir 9 `notes1.key` |
| Reading text this way matches libetonyek's slide text and notes | corpus: 124/124 IWA files (`reports/text.md`) |

## Tables

| Fact | Source |
| --- | --- |
| A slide's table is a drawable of type 6000 (`TableInfoArchive`); field 2 references the model (6001) | corpus: dir 9 `table-borders-colors.key`, dir 8 `group_complex.key` (inside a group) |
| Model field 6 = rows, 7 = columns, 8 = name; field 4 = data store | cupertino 14.1; corpus |
| Data store field 3 = tiles `{1: tile id, 2: Tile (6002)}`; field 4 = string table (6005) | cupertino 14.1; corpus: dir 8 `group_complex.key` |
| Tile field 5 = row infos `{1: row in tile, 6: records, 7: i16 LE offsets per column (-1 none), 8: wide offsets x4}`; table row = tile id x 256 + row in tile | cupertino 14.1-14.2; corpus |
| Version-5 record: `[5, type, 0 x4, extras u16, flags u32]`, then the flagged fields in ascending bit order (decimal128 16, double 8, seconds 8, then 4-byte ids) | cupertino 14.2; corpus: `05 03 .. 08 10 02 00` = text, string id, suggest id, format id |
| Types: 0 empty, 1 covered, 2 number / 10 currency (decimal128), 3 text (string id), 5 date (seconds), 6 bool, 7 duration, 4 formula placeholder, 8 formula error, 9 rich text | cupertino 14.2 |
| Rich text (type 9): flag `0x10` = rich id, a key into the data store's rich text table (field 17, a `TableDataList` of list type 8) with entries `{1: key, 2: refcount, 9: payload ref}`; the payload (6218) field 1 references a text storage (2001) read like a text box's (paragraph and character style tables) | cupertino 14.1-14.2 (field 17, flag `0x10`); fixture: a public Keynote 13 deck (Zenodo record 18975601, CC BY 4.0, in cupertino-files `fixtures/`): entry `{1: 1, 2: 1, 9: 85855}`, 6218 `{1: 85762}`, storage "Rhizopus spp." with an italic run; the dir 1-9 corpus has none |
| String table entries: `{1: key, 2: refcount, 3: string}` | cupertino 14.3; corpus |
| Version-5 flag `0x40` = the cell's own text style key: a paragraph style (2022) in the same style table as the cell styles (data store field 5); it replaces the area's text style (field 24-27) and alignment | downloaded decks, counts only: 2,301 records carry `0x40`, every key names a 2022; the 1,992 `0x20` keys all name a 6004. Pair images: plain cells that Keynote draws in their own size and colour came out in the area's size and colour before |
| Merges are formulas in the model's merge owner (field 47 -> 2: `{2: count, 3: {1: index, 2: formula}*}`); a formula's token list (2 -> 1, repeated field 1) holds a range node whose field 40 names the columns (3) and rows (4) as `{1: first, 2: last}`, `last` left out when equal to `first`; covered cells store no record | cupertino-files fixtures `iwork-mcp-v14.5-earnings.numbers` (columns 0-3 of rows 0 and 1: only column 0 has records, the title and subtitle; Apple's `preview.jpg` shows them across the table), `numbers-parser-v26.0-issue102.numbers` (rows 2-5 of column 0 = "Test" spanning four rows in its preview; columns 2-9 of row 0 = "Cats" over eight columns), `numbers-parser-v26.1-xlsx-lineage.numbers` (12 ranges of four columns); every Keynote deck stores field 47 with count 0. Numbers files: the table model is the same archive; no Keynote deck with merged cells is public (coverage deck slide 18) |

## Cell formats and controls

Read by `iwa_cell_extras.rs` and `iwa_cell_lists.rs`, shown by `cell_display*.rs`. No
public Keynote 6+ deck holds a formatted number, a control or a conditional rule; the
facts come from public Numbers files, whose tables are the same archives (libetonyek
corpus `Numbers/5`, `Numbers/6` with Apple's own `preview.jpg`; cupertino-files fixtures). Coverage deck
slides 74-77 ask for the Keynote side.

| Fact | Source |
| --- | --- |
| Record flags after the cell style key (0x20): 0x40 text style key, 0x80 conditional rule set key, 0x100 index of the rule that applied (15 = none), 0x200 formula key, 0x400 control key, 0x1000 suggestion key, then the format keys by value type: 0x2000 number (also percentages, scientific, fraction, base), 0x4000 currency, 0x8000 date, 0x10000 duration, 0x20000 text, 0x40000 boolean | `Numbers/6/cell-formats.numbers`: each value type carries its own flag (dates 0x8000, durations 0x10000, booleans 0x40000, currency 0x4000); `Numbers/6/formulas.numbers`: the 30 records with 0x200 are the 30 cells libetonyek prints with `librevenge:formula`; rule index: cupertino-files fixture `olekristensen-v26.3-mac-conditional-rules.numbers` (values 6-10 under "greater than 5" store 0, 1-5 store 15; "pear", "pear tart", "pearl" under "contains pear" 0, others 15; blanks under "is blank" 0) |
| Data store lists are typed (6005 field 1): 2 formats, 9 conditional rule sets, 12 controls; format lists sit in data store field 11 and/or 22 (both hold the same keys when both are filled) | `Numbers/6/cell-formats.numbers` (11 and 22), cupertino-files fixture `numbers-parser-v26.1-custom-formats.numbers` (22 only) |
| Format entry `{1: key, 2: refcount, 6: format}`; format field 1 = kind: 256 number, 257 currency, 258 percentage, 259 scientific, 260 text, 261 date, 262 fraction, 263 checkbox, 268 duration, 269 base, 270 custom (264-266 belong to controls) | `Numbers/6/cell-formats.numbers` against libetonyek's `librevenge:value-type` per cell and Apple's preview (`US$22,00`, `57,00 %`, `27/50`, `234`, `3E+06`, `1/3/12 12:00 AM`, `82944h 0m 0s`, a ticked box) |
| Format fields: 2 decimal places (253 and above in a custom-format file: read as automatic, *inferred*), 3 currency code, 5 thousands separator, 8 base, 9 base digits, 11 fraction accuracy (unsigned 32-bit, -3 = up to three digits), 14 date pattern (Unicode letters), 15 / 16 largest / smallest duration unit (4 hours, 16 seconds) | same file: `USD` / 2 places = `US$22,00`; accuracy -3: 0.54 = `27/50`; pattern `M/d/yy h:mm a`; units 4..16 = `82944h 0m 0s` |
| The document's number symbols: object 1 field 3 -> 1 -> 17: 32 decimal separator, 33 thousands separator, 45 percent pattern, 46 currency pattern, 48 currency symbols `{1: code, 2: symbol}`; older files name only the language (field 3 -> 1 -> 4, e.g. `fr_FR`) and are shown with `en_US` symbols (*a stand-in*, not Keynote's) | cupertino-files fixtures `olekristensen-v26.0-mac-authored.key` (`da_DK`: `,` and `.`, `#,##0.00 ¤`), `zenodo-v13.1-tables-images.key` (`en_IN`); dir 8 `group_complex.key` stores only `fr_FR` |
| Control entry `{1: key, 12: spec}`; spec field 1 = kind: 4 stepper, 5 slider, 6 star rating, 7 pop-up menu (6 = its item list), 8 checkbox; 3 / 4 / 5 minimum, maximum, step (doubles) | cupertino-files fixture `olekristensen-v26.3-demo07-rules-round3.numbers` (its own text: "checkbox (checked), star rating (4 of 5), slider (60 of 0-100), stepper (25, step 5)": controls 2-5 = kinds 8, 6 (0-5), 5 (0-100 step 5), 4 (0-100 step 5)) |
| Apple draws a checkbox as a small grey rounded box with a tick, a star rating as one star per point and a dot for each missing one, and sliders, steppers and pop-up menus as their value only | Apple's `preview.jpg` of `Numbers/6/cell-formats.numbers` and of the demo07 fixture (`★★★★ •`, `60`, `25`, `OK`) |
| Conditional rule set (6010) field 2 = rules: `{1: {2: comparison, ...}, 2: cell style (6004, its fill), 3: paragraph style (2022, text colour)}`; comparisons 5 equal, 6 not equal, 7 greater, 8 greater or equal, 3 text contains, 34 is blank. Only the stored rule index is used, so no rule is evaluated by us | demo07 fixture ("> 5" green 0.31/0.60/0.32 on 7, 9 and 6; "= 4" yellow; "<> 4" blue: the preview shows exactly these fills), cupertino-files fixture `olekristensen-v26.3-mac-conditional-rules.numbers` (its own instructions name rules 7, 8, 3 and 34) |
| Formula cells keep their result as the value; the formula itself is a token tree in the calculation engine, not text (not turned into text) | `Numbers/6/formulas.numbers` |
| Table name: model field 8. Whether it is shown is not settled: Keynote decks store 13 = 0 and no 12 (names hidden: dir 8 `group_complex.key` preview has none), but a Numbers file with the same two values shows its name, and one with 12 = 13 = 1 does too | cupertino-files fixtures `numbers-parser-v26.0-issue102.numbers`, `demo07-rules-round3.numbers` previews; coverage deck slide 73 |

## Table styles

Read by `iwa_table_style.rs` and `iwa_table_strokes.rs`; checked against Keynote's previews
(`preview.jpg`) and libetonyek's `openTableCell` (`reports/cell-styles.md`).

| Fact | Source |
| --- | --- |
| Model field 9 = header rows, 10 = header columns, 11 = footer rows; 3 = table style (6003); 18-21 = cell styles (6004) of body, header row, header column, footer; 16 / 17 = default row height / column width (doubles) | cupertino 14.1; corpus: dir 9 `table-borders-colors.key` (9 = 10 = 1) |
| Model fields 24-27 = paragraph styles (2022) of body, header row, header column, footer cells | corpus: dir 9 `table-borders-colors.key` (25 = 26 = the bold white style libetonyek prints for the header row and column) |
| Data store field 1 `{2: bucket}` = row sizes, field 2 = column sizes: header bucket (6006) entries `{1: index, 2: size}` | corpus: dir 9 `table-borders-colors.key` (5 x 113.6 = 568, 4 x 206 = 824, the frame) |
| Record flag `0x20` = cell style key into the data store's style table (field 5, entries `{1: key, 4: style}`) | cupertino 14.2, 14.6; corpus: dir 9 `table-borders-colors.key` (keys 1-3 = brown, yellow, picture cells) |
| Pre-BNC rows (no field 6) keep their records in field 3 with i16 byte offsets in field 4. Header (12 bytes): version 4 with the cell type in byte 1, or version 3 with the type in byte 2 (byte 3 is `0xff`, 0 or 5: a second own set has 25 rows with 5 or 0, and flags `0x08f00000` that carry no bytes, the record lengths fit; thumbs: a table read empty, 24% -> 2.6%); flags u32 at 4-7, a second flag word at 8-11. Then 4-byte fields in ascending flag order: `0x2` cell style key (6004), `0x4` text style key (2022), `0x10` a key into the format list (data store field 11), `0x80` string key, `0x200` rich text key; `0x10000` has no bytes. Text without `0x80` keeps its string key in `0x10`. Number (2) and boolean (6) cells store an 8-byte double (`0x20`) AFTER all 4-byte fields, then the second word's fields | corpus: dir 6 `table-borders-colors.key` (keys 2, 1, 3 = brown, yellow, picture as libetonyek and the preview show); downloaded decks, counts only: 44 of 89 tables in 15 of 35 decks use these rows; `0x2` names a 6004 in 927 records, `0x4` a 2022 in 659; the `0x80` word is a string key in 841 of 841 text records; 135 text records without `0x80` hold a string key in `0x10` (127 only in the string table); number doubles read this way fill cells that were blank in ours and hold values in Keynote's thumbnail (one pair image) |
| Cell style (6004): parent in field 1 -> 3; properties in field 11: 1 fill (as other fills; an empty fill message is "no fill"), 8 vertical alignment, 9 padding, 10-13 top / right / bottom / left strokes | cupertino 14.6; corpus: dir 8 `group_complex.key` (empty body fill, libetonyek prints none) |
| Vertical alignment (cell style field 8): 0 top, 1 middle, (2 bottom inferred); padding (field 9) `{1..4}` floats in points, read as left, top, right, bottom like text box insets (inferred: every corpus cell pads all sides alike); a cell's own style wins over its area's | corpus: dir 9 `table-borders-colors.key` (8 = 1, 9 = 4 x 4: libetonyek's `middle`, `fo:padding-*: 4pt`), dir 8 `group_complex.key` (area styles 8 = 0: libetonyek's `top`) |
| A cell's fill: its own cell style, else its area's; header rows win over header columns at the corner | corpus: dir 9 `table-borders-colors.key` (corner = header row colour in preview and libetonyek) |
| Banded rows and a cell's own style: a fill the cell style stores itself, or inherits from a parent other than its area's (a different fill), covers the band; a cell style without a fill, or inheriting the area's fill, leaves the band | downloaded decks, counts only: pre-BNC records give nearly every cell a style key (927 records); pair images of two decks: one shows the band under such cells (their styles add no fill), one shows one dark fill on every body row (the cells' styles inherit a fill unlike the area's) |
| Table style (6003) properties: 1 banded rows, 2 banded fill; Keynote fills the second, fourth, ... body row | cupertino 14.6; corpus: dir 9 `table-borders-colors.key`, dir 8 `group_complex.key` previews (libetonyek bands the first body row: `docs/learnings/upstream-issues.md` 7) |
| Table style strokes: 46 header row separator, 58 / 59 body horizontal / vertical border, 60 / 61 body horizontal / vertical lines | cupertino 14.6 |
| Strokes 47, 50, 55 are the outer border of the header row, header column and footer: a styled outer frame sets them together with 58 and 59; which field is which area is inferred from the field order | corpus: dir 9 `table-borders-colors.key` (all five purple dashed, preview: the whole frame) |
| Stroke 51 = header column separator, 53 = lines between header column cells | corpus: dir 8 `group_complex.key` preview (0.5 pt separator, 0.25 pt lines: 53 is the only 0.25 pt slot among those empty in dir 9, 51 one of the 0.5 pt ones) |
| Lines inside the header row are not drawn in either preview; other stroke fields (48, 49, 52, 54, 56, 57, 62-81) are not identified | corpus: dirs 8, 9 previews |
| Table style switches (varints, 0 = off): 33 body vertical lines (61), 34 body horizontal lines (60), 38 the outline (every border stroke), 43 and 44 lines between header column cells (53; always equal, so which is which is open). A stored 0 hides the line even when its stroke is set; custom strokes (6305) are drawn whatever the switches. 35, 36, 37, 42 and 45 are not identified (37 is 1 in every table) | downloaded decks, counts only: 89 tables; a numbers-only probe of where Keynote's thumbnails show a line (each cell edge sampled across the line against both sides): body column lines found in 10 of 131 segments where 33 = 0 (11 tables) against 1,860 of 2,874 where 33 = 1; body row lines in 6 of 73 where 34 = 0 (6 tables) against 1,634 of 3,343; outer lines in 105 of 974 where 38 = 0 (37 tables) against 415 of 1,468; header column lines in 20 of 165 where 43 = 44 = 0 (22 tables) against 95 of 171. (36 = 0 shows no header column separator, 0 of 199, but 19 of those 20 tables are one deck, so it stays open.) The public decks store 33 = 34 = 38 = 1 (dir 9 `table-borders-colors.key`, 43 = 44 = 0 with stroke 53 empty there) or all 1 (dir 8 `group_complex.key`), so they draw as before |
| A table is drawn at its stored row heights and column widths from the drawable's top left; the drawable's own size can be stale | downloaded decks, counts only: 89 tables, 44 within 2 pt of the stored sizes (the frame is about 1 pt larger: the outline), 45 off by more, in 16 decks, the frame both larger and smaller; pair images of two decks with a frame 1.6 times the rows' height show Keynote's table at the rows' height. Rows are minimum heights: in one deck (two slides) the frame is the true size and Keynote's rows grew with wrapped text beyond the stored heights. So text may grow rows only when the drawable is more than 2 pt taller than the stored rows; letting every table's rows grow made 32 table slides worse (our text runs slightly taller than Keynote's) |
| Custom strokes: model field 49 -> 6305 `{2: columns, 3: rows, 4: left, 5: right, 6: top, 7: bottom}` layers (6306) `{1: column or row, 2: runs {1: first row or column, 2: length, 3: stroke, 4: order}}` | corpus: dir 9 `table-borders-colors.key` (left/right/top/bottom of cell (3, 1) dotted, top of (4, 2) 3 pt green: libetonyek's `fo:border-*`) |
| Stroke dashes are in line widths; a dash of 0.001 with a round cap is a dot | corpus: dir 9 `table-borders-colors.key` (`{0.001, 2}` = libetonyek's `dotted`, preview dots) |

## Comments

| Fact | Source |
| --- | --- |
| A comment is a slide drawable of type 2014; field 1 is its shape, whose field 2 references the text storage | corpus: dir 6-9 `comment*.key` |
| Comment field 2 references type 3056; its field 3 references the author (type 212, field 1 = name, in `AnnotationAuthorStorage.iwa`) | corpus: dir 9 `comment2.key` (two authors) |
| A free comment (2014) sits at its own geometry (shape -> drawable -> geometry, as for text shapes); libetonyek prints no frame for 6+ comments, the Keynote 4-5 copies of the same decks store the same frames | corpus: dirs 6-9 `comment2.key` (370, 321, 270 x 110) against dirs 4-5 `comment2.key` |
| Comment info (3056) field 2 `{1: double}` is the time in seconds since 2001-01-01 UTC; one time per comment (written or last changed: not settled) | corpus: dir 9 `comment2.key` 404919074.1 = 2013-10-31 13:31 UTC; the dir 4 copy types "Dnes, 14:31" (Prague, UTC+1) |
| Author (212) field 2 is the author's colour (a colour message); comments are drawn in it. Field 3 and 5 hold an account id string, field 4 is 0 (meaning unknown, not read) | corpus: dir 9 `comment2.key` (yellow, green); the Keynote 4 copy fills the second author's note green; cupertino-files fixtures (ids) |
| Comment info field 1 holds the text of a comment that has no note of its own; free notes leave it empty and keep the text in their storage. Newer decks add field 5 `{1, 2}` (two 64-bit numbers, an id; not read) | corpus: dirs 6-9 `comment3.key`; cupertino-files `olekristensen-v26.0-*.key` |
| A comment on an object: the object's drawable field 6 references a 3056 (placeholder: placeholder -> shape -> 1 -> drawable). Seen on a title placeholder only; other kinds are read at their drawable (field 1 of pictures, tables, groups, charts; inferred) | corpus: dirs 6-9 `comment3.key` (`Comment for a text frame` on the title, 100, 254, 824 x 260) |
| A comment on a range of text: storage field 23 `{1: {1: UTF-16 index, 2: ref}}*` (an entry without a ref ends the range) -> highlight 2013 field 1 -> 3056. Inferred for Keynote: seen only in Pages documents, which share the text storage | cupertino-files `desmarais-notes-comments-tables.pages` (six ranges), `draftjs-v2.3-comments.pages` (three) |

## Master slides

| Fact | Source |
| --- | --- |
| Show field 2 references the theme (type 10); theme repeated field 2 references slide nodes (type 4), each naming a master slide (type 5, in `MasterSlide*.iwa`) | corpus: dir 9 `notes1.key` (12 masters) |
| Slide field 17 references the slide's master; slide (and master) field 10 is the name | corpus: dir 9 `notes1.key`, dir 6 `slide-hierarchy.key` |

## Geometry

| Fact | Source |
| --- | --- |
| Slide size: show field 4 `{1: width, 2: height}` floats | corpus: dir 6 `wide.key` (1920 x 1080) |
| Text shape (2011), placeholder (7, via its field 1 text shape), comment (2014, same): shape field 1 -> drawable field 1 -> geometry `{1: position {1: x, 2: y}, 2: size {1: w, 2: h}}`, floats in points | corpus: dir 9 `notes1.key` (100, 129, 824 x 260) |
| Table (6000) and group (3008): field 1 is the drawable, its field 1 the geometry | corpus: dir 8 `group_complex.key` |
| Group children are positioned relative to the group | corpus: dir 8 `group_complex.key` (offset 40.2, 32.6 matches libetonyek) |
| Text boxes that grow with their text store a zero size; libetonyek estimates the size from the text and centres it on the stored point | corpus: dir 7 `macwrite.key`, dir 8 `test_alignement.key` |

## Text styles

| Fact | Source |
| --- | --- |
| Storage (2001) attribute tables `{1: {1: UTF-16 index, 2: object ref}}*`: field 5 paragraph styles, 8 character styles, 11 hyperlinks; an entry without a ref ends the previous one | corpus: dir 7 `macwrite.key` #85462 |
| Paragraph style 2022, character style 2021: field 1 -> field 3 parent ref; field 11 character properties {1 bold, 2 italic, 3 size float, 5 font name, 7 colour}; field 12 paragraph properties {1 alignment, 0 left 1 right 2 centre 3 justified 4 natural} | corpus: dir 9 `text-format.key`; cupertino-files sections 7-8 |
| Colour: {1: model, 3 r, 4 g, 5 b, 6 a floats} | corpus: dir 9 `text-format.key` (0.5124, 0.0651, 0 = libetonyek #821000) |
| Colour field 12 is the colour space: 1 = sRGB, 2 = Display P3 (same r, g, b fields, in that space) | own decks from recent Keynote: a slide background stored as (0.859, 0.231, 0.149) with 12 = 2 shows as sRGB (238, 32, 13) in Keynote's thumbnail, which is that colour converted from Display P3; colours with 12 = 1 show unconverted |
| Colour census: every Keynote 6+ colour message of the public corpus has model 1 (RGB) and fields 1, 3-6, with 12 = 1 (221 807) or without 12 (69 876); none has 12 = 2, another model or other fields. Display P3 colours are kept in the model and written as `color(display-p3 ...)` after an sRGB fallback (ADR 0035) | corpus: `tools/thumbs/color_models.py` over `kn dump --fields` of every deck |
| Character property 46 is a text fill `{1: colour}`; when a style has it, it is the text colour and property 7 is ignored | own decks from recent Keynote (hundreds of styles carry both, with different values); the public corpus has no 46. Inferred: no slide gets worse with it, but it is not yet checked on a slide where the two differ |
| Empty paragraphs (nothing between two paragraph breaks) take a line of their own | Keynote's thumbnails: gaps of one line between bullets where the text has an empty paragraph |
| An empty paragraph's line is as tall as the text before it (that run's font and size), not the text after it and not the size the empty paragraph itself stores; in a shrink-to-fit box it counts towards the shrink (`Paragraph::blank_styles`) | Keynote's thumbnails: own decks, a 368 pt title, an empty paragraph and a 133 pt line (16.1% -> 8.1%); downloaded: 12 pt empty paragraphs between 24 pt items are 24 pt lines (tried and measured: the empty paragraph's own stored size leaves those gaps half as tall) |
| Hyperlink 2032: field 2 URL | corpus: dir 7 `macwrite.key` #91224 |
| Character properties: character style chain first, then the paragraph style chain | libetonyek output: 123/123 IWA decks match |

## Character effects

ADR 0038. Character properties (style field 11 of 2021 and 2022), first stored value along
the character style chain, then the paragraph style chain. Field numbers marked *hint* come
from cupertino-files' published notes (ADR 0037): the corpus confirms that every base style
stores them with the hinted type and the default value, nothing more.

| Fact | Source |
| --- | --- |
| 11 underline: 0 none, 1 single (`style:text-underline-type: single`) | corpus: dir 6-9 `text-format2.key` (30 spans) |
| 13 capitals: 0 none, 3 title caps (`fo:text-transform: capitalize`); 1 all, 2 small caps as in Keynote 2-5 (*hint*) | corpus: dir 6-9 `text-format.key` |
| 27 letter spacing, a float fraction of the size (*hint*); every base style stores 0, and libetonyek prints `fo:letter-spacing: 100.0000%` on every Keynote 6+ span | corpus: all 122 Keynote 6+ decks (14 977 styles, all 0) |
| 10 superscript (0, 1 super, 2 sub), 12 strike-through (0, 1, 2 double), 14 baseline shift (float, points), 19 outline width (float; > 0 = outlined), 18 outline colour (*hint*, every base style holds 0) | corpus census: all 0 / no colour |
| 21 shadow: the shadow message of shapes (1 colour, 2 angle, 3 offset, 4 blur, 5 opacity, 6 shown); every theme text style stores one with 6 = 0 | corpus: dir 8 `group_complex.key` (5 shadows, one shown) |
| 26 highlight colour, 9 language string (*hint*); not in the corpus decks (`en_US`, `__none` in cupertino-files fixtures) | — |
| Checked on real decks (counts only): 12 strike-through is 1 on 99 slides of the owner's decks and Keynote's thumbnail of a checked slide strikes the same three lines we do; 26 highlight is set on 76 of his slides and the thumbnail of a checked slide shows the highlight behind the same text. 27 letter spacing carries values on 173 slides of the downloaded decks (2 styles with -0.02 in his): not yet checked on a slide. 10, 14, 18 and 19 hold no value other than 0 in any deck seen: still hints | pair images, looked at and deleted |
| Text storage (2001) field 19 is the language table `{1: {1: UTF-16 index, 2: tag}}*`; an entry without a tag ends the previous language (`fo:language`; libetonyek derives `fo:country` and `fo:script` from it) | corpus: dir 6-9 `text-format2.key` (`en`), dir 7 `macwrite.key` (`fr`, a gap at 65-96), dir 6-9 `text-format-nonascii.key` (`ru`) |

## Media

| Fact | Source |
| --- | --- |
| Package metadata (11006, `Index/Metadata.iwa`) field 4: data entries `{1: id, 2: digest, 3: file name, 4: stored name, 5: asset (not embedded), 18: id}`; the data is `Data/<stored name>` | corpus: dir 9 `images.key` (id 129 -> `Data/mt13@2x-129.jpg`) |
| A data entry with field 5 and no file in the package is a picture of the application's own theme, named `theme/picture` (383 distinct names in 317 downloaded decks, none stored: paper and blackboard textures, picture bullets such as `bullets/bullet_gbutton_gray`, the themes' sample photos). `Fill::Image` keeps the name (`asset`); for 18 background textures the fill is drawn as Keynote's own slide thumbnails show it (`crates/keynote/src/theme_assets.rs`, measured by `tools/thumbs/asset_colours.py`): one colour for 14 even ones, a top-to-bottom gradient for `gradient_*` (near black to grey-violet), `spotlight_*`, `blackboard_10x7` and `showroom2_1024x768`; a stored tint is mixed over every colour; others stay grey | downloaded decks, counts only: 826 slides name such a background; with the stand-ins 727 slides score better and 16 worse (two themes whose border is not their background: `handdrawn_*`, `renaissance_background-*`, left out); "different" slides 1,705 -> 1,262 of 10,504; with the gradients 298 more slides better and 3 worse (one deck: slides whose black cover we draw wrongly), "different" 1,161 |
| Measured stand-ins are checked against the median of a deck's thumbnails just inside the slide's edge, not at the edge itself, where a theme can draw a frame: `leatherbook_plain_hd` is cream (244, 237, 221) inside a darker frame (224, 217, 202), which is not drawn | downloaded: one deck, 56 of 68 slides better, one worse |
| Picture (3005): field 1 drawable, 5 mask ref, 9 natural size, 11 data id, 12 data id (both on nearly every picture; 11 is used) | corpus: dir 9 `images.key`; private set field census |
| A mask's (3006) geometry is in its picture's own, unturned space: its position from the picture's top left and an angle of its own on top of the picture's. The mask is carried round the picture's centre by the picture's angle and then turned by its own about its centre; a mask kept upright while the picture turns stores minus the picture's angle (22.6 and 337.4 degrees on one slide) | downloaded decks, counts only: 377 turned masked pictures in 54 decks (370 with mask angle 0, 1 cancelling, 6 other); those decks 20 slides better, none worse; a second own set 16 better, none worse; no public deck has one |
| Picture field 10 is the Instant Alpha outline: a path (elements as in shape paths) in the picture's own pixels (field 9); only its inside shows, enclosed holes are cut away | own decks: a screenshot with a hole cut in it shows the movie behind it in Keynote's thumbnail; with the outline as an even-odd clip the slide goes from 36 % to 2 % difference |
| Mask (3006): its drawable geometry is the visible part, relative to the picture | corpus: dir 9 `images.key` #2899 (37.5, -12.5 + 475, 397 = libetonyek's 512.5, 384.5) |
| Movie (3007): field 1 drawable, 3 start and 4 end in seconds (floats; 0 = untrimmed), 5 poster time, 24 repeat (0 none, 1 loop, 2 back and forth), 14 movie data id (`.mov`/`.mp4`), 15 poster picture data id, 19 media style (3016). A second kind (fields 1, 15, 19, 30, 100) has a poster but no data | private set census (counts only) |
| 3097: an empty object referenced from drawables (fields 10, 11 of the drawable) | private set census |

## Fills and masters

| Fact | Source |
| --- | --- |
| Slide (5) field 1 -> slide style (9); style field 11 = properties, whose field 1 is the background fill; parent style in style field 1 -> field 3 | corpus: dir 6 `black.key`, dir 9 `slide-bg.key` |
| A slide style whose properties hold field 1 as an empty message stores "no fill": Keynote shows the slide black, not the parent style's fill | a second own set: 10 such styles in 9 of 132 decks, two used by a slide; thumbs: that slide (white parent, white text) 41.5% -> 2.2% in both decks, nothing else moved |
| Fill: field 1 colour, field 2 gradient {1 kind (0 linear, 1 radial), 2 stops {1 colour, 2 position, 3 inflection}, 3 opacity, 5 {2 angle in radians}}, field 3 image {2 technique (2 = tile), 4 tile size, 6 data id} | corpus: dir 9 `slide-bg.key` (libetonyek: linear / radial / bitmap) |
| A slide without its own fill shows its master's (slide field 17 -> master's style) | corpus: 118/122 Keynote 6+ decks match libetonyek's `startSlide` fill |
| Keynote draws a tiled picture fill at the picture's own pixel size over black; the stored tile size (fill 3 field 4) is half of it in the one sample | thumbnail of dir 9 `slide-bg.key` slide 6 |
| A picture fill can name a theme asset (data entry field 5) that is not in the file; the thumbnail shows the texture, libetonyek and we show grey | dir 9 `slide-bg.key` slide 5 |
| libetonyek prints radial gradients with start and end colours swapped; an image fill whose data is not in the file becomes grey `#a8a8a8` | corpus: dir 6-9 `slide-bg.key` |
| Masters live in `Index/TemplateSlide-*.iwa` and carry drawables (slide field 7) like slides; their placeholders are prompts | private set census (counts only) |
| Shapes (2011) field 1 = shape {1 drawable, 2 style ref, 3 path source {1 h-flip, 2 v-flip, 5 bezier source {2 natural size, 3 path {1: elements {1 kind (1 move, 4 curve, 5 close...), 2 points}}}}}: not read yet | corpus: dir 9 `editable-shapes.key` |

## Skipped slides

| Fact | Source |
| --- | --- |
| Slide node (4) field 4 = 1: the slide is skipped ("Skip Slide"); always written, 0 otherwise | private set census, counts only (6,528 of 15,406 nodes); not in the public corpus |
| Slide node field 16 -> data reference: the slide's thumbnail (`Data/st-*.jpg`) | private set probe, counts only (374 references in 5 decks) |
| Slide node field 8 = 1 on slides with speaker notes | corpus: dir 7-9 `notes2.key` (the 4 slides with notes) |

## Lists and paragraph spacing

| Fact | Source |
| --- | --- |
| Text storage (2001): field 5 paragraph styles, 6 paragraph levels `{1: index, 2: level from 0}`, 7 list styles `{1: index, 2: ref}`, 8 character styles, 11 links; indices in UTF-16 code units | corpus: dir 9 `list.key` (levels 0-4 on `1`, `1.1`, ... `after`) |
| List style (2023), one entry per level: 11 label kind (0 none, 1 picture, 2 bullet, 3 number), 12 text indent, 13 label indent, 14 `{1: scale}`, 15 number format, 16 bullet text, 17 picture `{3: data ref}`, 25 tiered numbering; parent in field 1 -> 3 | corpus: dir 9 `list.key` vs libetonyek (`bullet-relative-size: 161%` = 14.1 = 1.61); keynote-parser-lib (`table_list_style`) |
| Number format = style x 3 + punctuation: style 0 1-2-3, 1 I-II, 2 i-ii, 3 A-B, 4 a-b; punctuation 0 `1.`, 1 `(1)`, 2 `1)` (7 = `(i)`, 10 = `(A)`) | corpus: dir 9 `list.key` vs libetonyek; libetonyek's list-style reading |
| Paragraph properties (paragraph style field 12): 1 alignment, 13 line spacing `{1: mode (0 relative), 2: amount}`, 21 space before, 20 space after (points; the other way round until ADR 0039: `list.key` stores both alike) | corpus: dir 9 `list.key` (48 pt = libetonyek's 0.6667 in), dir 9 `notes1.key` (1.25 = `line-height: 125%`); before/after: dir 6-9 `notes2.key`, `text-format2.key` (only 21 set, libetonyek's `fo:margin-top`) and cupertino-files `zenodo-v26.1-pptx-lineage.key` (21 = 7.68 for 32 pt Calibri, PowerPoint's default 20 % space before) |
| Slide node field 4 = skipped confirmed by keynote-parser-lib (`isSkipped`) | keynote-parser-lib `parsers/ordering.py` |
| List style field 17, one entry per level: a picture label's `{3: {1: data id}}` (or `{2: 1}`); the data record (metadata 11006 field 4) holds the file, or only names a picture of Keynote's own theme in field 5 (`Bullets/bullet_gbutton_gray`). Drawn: the stored file, else a measured stand-in shape (ADR 0047) | downloaded decks, counts only: field 17 on 3,352 levels in 277 decks; picture bullets on slides: stored pictures on 41 slides (9 decks); theme pictures `bullet_star-silver` 22 slides (9 decks), `bullet_gbutton-blue` 10 (1), `bullet_blackmetal` 9 (2), `bullet_gbutton_gray` 9 (6) |
| List style field 21 = one label colour for every level (a colour message); field 23 = one label font (PostScript name) | downloaded decks, counts only: 21 in 620 styles of 117 decks, 23 in 552 styles of 108 decks; a pair image shows the field 21 blue on bullets of white text. Field 23 is *inferred* (no pair checked) |
| A label without its own colour is drawn in the paragraph style's colour, not a run's: *inferred* | downloaded decks: 136 list slides whose first and last runs differ in colour; three pairs agree, one disagrees (a bullet in the colour of the first run); the thumbnail score does not move either way (54 decks, no slide moved by 0.05) |
| Space between paragraphs = the larger of the first's space after and the second's space before, not their sum (both generations): *inferred*, the better of the two rules but not exact | downloaded decks, counts only: 30 slides store unequal values on two or more paragraphs; A/B of the two rules on their 23 decks: 49 slides better, 5 worse with the larger value (equal values in Keynote 2-5: 32 better, 0 worse; unequal in 6+: 12 better, 3 worse); one worse pair shows a gap close to the sum |
| Not read: label geometry 14 -> 2 (non-zero on about 1,400 levels in 53 decks, likely a baseline shift), number format codes above 14 (8 decks), flags 20 and 22 | downloaded decks, counts only |

## Paragraph layout

Read by `iwa_paragraph_layout.rs` (ADR 0039). Paragraph properties = paragraph style field 12.

| Fact | Source |
| --- | --- |
| 4 = tab interval (36 pt in most styles, also 46, 65) | corpus census (`paratext` field census of dirs 6-9) |
| 7 = first-line indent, 11 = left indent, 19 = right indent, points from the box's inner edges: *inferred*. Every corpus style stores 0 in all three (libetonyek prints 0 for `fo:text-indent`, `fo:margin-left`, `fo:margin-right`), so the corpus cannot tell them apart | cupertino-files v26 fixtures, style `Quote` (85 pt Palatino Italic): 7 = 13.31, 11 = 50.31, i.e. a first line starting left of the others so the quote mark hangs |
| 25 = tab stops `{1: stop {1: position, 2: kind, 3: leader}}`; no public deck stores a kind (all left); stops with a kind are not read | corpus: dirs 6-9 (72, 93, 131 pt), fixtures (leader `" "`); libetonyek prints no Keynote 6+ tab stops |
| 13 line spacing: only mode 0 / absent is stored in the corpus; a `{3: 0.8}` without mode or amount appears in 3395 styles (meaning unknown, not read) | corpus census |
| Hyphenation: not identified. libetonyek prints `hyphenate: true` for every styled paragraph; fields 5, 8, 26, 31 and 41 are 1 in every corpus style. PowerPoint imports store 0 in field 8 (a hint) | corpus census; cupertino-files `zenodo-v26.1-pptx-lineage.key` |
| No author, keywords or comment: every Keynote 6+ trace has an empty `setDocumentMetaData()` | corpus |

## Opacity and movie start

| Fact | Source |
| --- | --- |
| Shape (2011) style at 1 -> 2 (shape style 2025); its field 1 graphic style holds properties in 11: 1 fill, 2 stroke, 3 opacity, 4 shadow; parent at 1 -> 1 -> 3 | corpus: dir 9 `shape-style.key` (0.6631 x fill alpha 0.5 = libetonyek's 33.1553%) |
| Picture (3005) style at field 3, movie (3007) style at field 19 (field 3 of a movie is its start time); both a media style 3016: properties in 11: 1 stroke, 2 opacity, 3 shadow (angle, offset, radius, opacity), 4 reflection | corpus: dir 9 `images.key` (style #3169: 11.3 shadow 315 deg, 11.4 reflection 0.5); own decks: a movie whose field 19 style has opacity 0.49 shows dimmed by that much in Keynote's thumbnail |
| Pictures (3005) and movies (3007) are flipped and turned like shapes: drawable geometry field 3 flags (3 on nearly every picture; 4 set = flipped horizontally) and field 4 the angle in degrees counter-clockwise about the frame's centre. Keynote 2-5: `sf:geometry` `sf:horizontalFlip`, `sf:verticalFlip`, `sf:angle` (`Media::flip`, `Media::rotation`). A cropped and turned picture is turned about its visible part (not seen in any deck) | corpus: dir 2-5 `media.key` slide 3 (angle 37.4), dir 2-4 `themes.key` (a flipped ornament); own decks: of 17,344 pictures one has flags 7 and one an angle (180), both drawn so in Keynote's thumbnails (16.4% -> 3.6%, 16.7% -> 10.1%); no movie of 1,985 has either |
| A picture with image adjustments (3005 field 14: `{1: exposure as a float, ...}`) also stores the adjusted picture as data in field 15 and a small copy of it in field 16; field 11 stays the original. Keynote shows the adjusted one | own decks: of 116 pictures in one deck, 4 have fields 14, 15 and 16 together and no other has any of them; Keynote's thumbnail of a full-page picture with exposure -0.84 is darker than its original |
| Movie field 28 = start automatically (1 on 1,761 of 1,861 private movies) | private census (counts only) |

## Text box layout

| Fact | Source |
| --- | --- |
| Shape style (2025) field 11: 1 shrink text to fit, 2 vertical alignment (0 top, 1 middle, 2 bottom), 4 columns, 6 insets `{1..4}` points; nearest set value along the parents wins | corpus: dir 9 `text-format.key` (bottom, top, middle, middle and `shrink-to-fit: true` as libetonyek prints; insets 3 pt placeholders, 4 pt text boxes = `fo:padding: 4pt`) |
| Columns (11 -> 4): 1 equal columns `{1: count, 2: gap as a fraction of the width}`, 2 columns of their own widths (only `{1: 1}`, one column, seen). Two columns with gap 0.05 only on a master body placeholder no slide uses; the Keynote 2-5 two columns of width 0.475 and spacing 0.05 are the same layout (ADR 0045) | corpus: dirs 6-9 (one two-column style per deck, `MasterSlide-6` placeholder); 1 263 one-column styles |
| A box that grows (libetonyek's `draw:auto-grow-height: true`) is a 0 x 0 box | corpus: dir 7 `macwrite.key` (3 boxes), dir 8 `test_alignement.key` (6) |
| Writing direction, vertical text, ligatures: not found. No public deck has right-to-left or vertical text or ligatures off; the one Hebrew sample (a Pages seed among cupertino fixtures) was never edited in Pages, so its stored values do not show where the direction lives | cupertino-files `olekristensen-v26.3-ios-rtl-direction.pages` (dumped only) |
| A text box may have size 0 x 0: its text is placed by alignment around the stored point (middle = centred on it) and the box grows to the text | private census: a 0 x 0 middle-aligned box at y 1036 on a 1080-high slide shows fully inside in Keynote's thumbnail |
| A text shape (2011) may store width > 0 and height 0 (geometry field 3 = 1 on the one looked at, where fixed boxes store 3 and 0 x 0 boxes 0): it grows with its text, and its fill and border are painted around the text, however tall it sets; like text in a 0 x 0 box it sits around its stored top by vertical alignment: down from it (top), centred on it (middle), up to it (bottom) (ADR 0048) | downloaded decks, counts only: 874 slides hold such a shape with a fill or stroke, 653 of them scored really different while we drew it as a flat line; a 1926 x 0 shape at the top of a slide shows in Keynote's thumbnail as a band as tall as its one-line title; two middle-aligned boxes of different heights on one slide sit centred on their stored points (2,346 of 3,370 such boxes are middle-aligned) |
| A text shape's geometry flags (field 3) say which stored sizes hold: 1 the width, 2 the height (3 a fixed box, 1 a box that grows down, 0 a box as wide and tall as its text). A size whose flag is off can still be stored, stale, beside it and is not used: the box is the text's own in that direction and the stored position is the point the text is aligned around (a centred 910 x 309 box with flags 0 at x 512 on a 1024-wide slide has its text from 55 to 951 and 150 pt above where the stored box would put it). No flags field: both hold | Keynote's thumbnails: downloaded sample 147 slides better, 9 worse in one deck whose pair shows the text where Keynote has it (its blurred score halves); own decks 5 better, none worse |
| A text shape whose width is the text's own (width 0, with or without a height) and that has a fill or a line is painted around its text, like one of height 0 (ADR 0048) | Keynote's thumbnails, downloaded decks: red labels behind three lines (about 25% -> 1%), a black band behind a turned caption |

## Shapes

| Fact | Source |
| --- | --- |
| Shape (2011) field 1: 1 drawable (1 geometry: 1 position, 2 size, 3 flags with 4 = flipped horizontally, 4 angle in degrees counter-clockwise about the box centre), 2 style (2025), 3 path source | corpus: dir 9 `shape-transformations.key` vs libetonyek (270 deg arrow points down, 29 deg square corners within 0.5 pt) |
| Path source: 1 / 2 flips, then one of 3 point path `{1: type, 2: point, 3: size}` (1 arrow, 10 double arrow: point = head length, shaft inset as a fraction of the height; 100 star: points, inner radius ratio), 4 scalar path `{1: type, 2: value, 3: size}` (0 rounded rectangle, value = corner radius; 1 regular polygon, value = sides, first vertex top centre), 5 bezier `{2: size, 3: path}`, 6 callout, 8 editable bezier (nodes `{1 in, 2 point, 3 out}`) | corpus: dir 9 `point-shapes.key`, `scalar-shapes.key`, `polygons.key` vs libetonyek paths |
| Path elements `{1: type (1 move, 2 line, 4 curve with 3 points, 5 close), 2: points}` | corpus: dir 9 `polygons.key` |
| Shape style properties (1 -> 11): 1 fill (as slide fills), 2 stroke `{1: colour, 2: width, 6: pattern {1: 0 dashed, 1 solid, 2 none; 3: count; 4: dashes}}`, 3 opacity | corpus: dir 9 `shape-style.key` (12 none, 9 solid, 5 dashed patterns vs libetonyek's `draw:stroke`) |
| A bezier or editable path is fitted by its true bounds (curves included) to the frame: the stored size can be stale after a resize, and a circle's stored points are its 45 degree points | corpus: dir 9 `shapes-move.key` (points span 100, frame 150, Keynote's thumbnail shows 150), dir 9 `shapes.key` circle |
| A path that ends on its start point is drawn closed | corpus: dir 9 `shapes.key` circle (libetonyek closes it) |
| An auto-sizing text box (width 0) grows with its text up to the width of the slide, wherever it starts, and wraps beyond that (drawn so; inferred from Keynote's thumbnails) | own decks, counts only: a long link starting at x 102 wraps; a shorter one starting at x 911 runs off the right edge in one line; a centred one about 1870 wide stays on one line; 4 decks (2,282 slides): 276 slides better, 2 worse |
| A shape of size 0 x 0 is auto-sizing text, not drawn | corpus: dir 8 `test_alignement.key`, dir 7 `macwrite.key` (libetonyek draws none) |
| A group (3008) geometry's flip and angle apply to its children about the group's centre | corpus: dir 9 `shape-transformations.key` (flip + 180 deg = children flipped vertically) |
| Picture fill (fill field 3): 2 scaling (0 original size, 1 stretch, 2 tile, 3 scale to fill, 4 scale to fit), 3 colour shown when the picture is not in the file, 4 picture size, 6 data | corpus: dir 9 `shape-style.key` slide 5 (five shapes vs Keynote's thumbnail and libetonyek's `style:repeat`), dir 9 `shapes-move.key` (colour #009bfd) |
| A picture fill's field 3 is a tint: its colour is laid over the picture at its alpha, also over a stored picture (`Fill::Image::tint`), not only over a theme picture that is not in the file | corpus: dir 9 `shape-style.key` slide 6 (a picture under 50% green matches Keynote's thumbnail, 1.4%); downloaded: a background photo under 50% white, 7 slides from about 34% to 2-6% |
| Drawing order: slide field 7 (and group children) back to front | renderer: thumbnails of dir 9 decks |
| Shape (2011) field 6 = 1: a text box (Keynote's Text object); without fill and stroke it draws nothing and libetonyek draws no path for it | corpus: dir 8 `group_complex.key` ("Un petit texte ici", 248 x 127), dir 7 `macwrite.key`, dir 8 `test_alignement.key` (all 0 x 0 boxes have 6 = 1) |
| Connection line (drawable type 3009): laid out as a shape (2011): field 1 = `{1 drawable, 2 style, 3 path source}`; the path source is field 7 `{1: {2: size, 3: path}, 2: type}`, the path three points (move, line, line): start, a middle point, end. Type 0: the quadratic curve from start to end whose half-way point is the middle point (control = 2 x middle - (start + end) / 2); its true bounds are the stored frame. Other types (corner lines): none seen, drawn through the stored points (inferred). Drawable fields 10 / 11 name the two connected objects (not needed to draw) | own decks (15 in 7 decks, all type 0; numbers only): the curve through (0, 113.03), (433.63, 157.26), (883.08, 0) has bounds 883.08 x 165.19, exactly the stored frame size; the two slides looked at match Keynote's thumbnails (a straight line, four curved arrows). None in the public corpus: slide field 7 and group children over dirs 6-9 hold only 7, 3005, 2011, 2014, 3008, 6000, nor in 30 other public Keynote 6-14 decks |

## Callouts

| Fact | Source |
| --- | --- |
| Path source field 6 = callout `{1: size, 2: tail tip (natural units, outside the box), 3: tail size (sign ignored), 4: corner radius, 5: 1 = tail aims at the centre}`; Keynote 5 writes the same as `sf:callout2-path` (`sf:tailPositionX/Y`, `sf:tailSize`, `sf:cornerRadius`, `sf:tailAtCenter`, `sf:size`) | corpus: dir 5-9 `callout-shapes.key` (5 callouts), `shapes.key` shapes 12-13; dir 4 stores the same callouts as bezier paths |
| Outline: the rounded box (corners as arcs, drawn as quadratic curves with the control where the end tangents meet), from (w - r, h) counter-clockwise on screen; the tail leaves the box where the line from the tip to the centre crosses the square box, its base the tail size each way along the square box, base points in a corner zone moved onto the arc from the corner's centre | libetonyek's paths: the four callouts aimed at the centre within 0.05 pt (test `callout_test.rs`), 6 of the 7 public callouts within 1.5 pt (`reports/shapes.md`; the seventh is the draft upstream issue) |
| Tail not at the centre (5 = 0): aims at the nearest point of the box shrunk by the radius (perpendicular to the side) | dir 4 `callout-shapes.key` slide 4 bezier (base 49.84 ± 27.9 on the left side = tip height ± tail size) |
| A tip in the top half is traced mirrored (from the top right, clockwise): libetonyek's order, same outline | dir 5-9 `callout-shapes.key` slide 4 |

## Line ends

| Fact | Source |
| --- | --- |
| Shape style properties (1 -> 11) field 6 = end mark, 7 = start mark: `{1: path {1: elements}, 3: end point, 4: 1 when filled, 5: name ("filled arrow", "simple arrow", "none")}`; an empty message or path is none; nearest set value up the parents wins | corpus: dir 9 `shapes.key` (style with only 7 = libetonyek's `marker-start`), dir 8 `group_complex.key` (6 = `marker-end`) |
| The mark is stored pointing down (+y), the end point where the line meets it (arrow `M 0 0 L 3 6 L 6 0 Z`, end point (3, 0)); Keynote draws its tip on the line's end, along the line, at 0.75 x the line width per unit | dir 8 `group_complex.key` preview (1024 x 768): a 2 pt line's arrow tip at the path end (558.5, 304.5), base 8.8 px wide = 6 units x 1.5 |

## List label width, stroke patterns, text box rotation

| Fact | Source |
| --- | --- |
| List style (2023) field 12 is the label width in ems of the text, not a text indent: text starts at label indent + width x font size | corpus: dir 9 `list.key` (values 1.0-2.6 with libetonyek's `text:min-label-width` scaled by font size) |
| Stroke field 6 pattern: 1 type (0 dashed, 1 solid, 2 none), 3 dash count, 4 dash lengths in line widths; field 3 cap (1 round). A dash of length 0 with round caps is a dot | corpus: dir 9 `shape-style.key`; private census (dotted group outlines) |
| A text box turns with its geometry angle (shape -> drawable -> geometry field 4) | private census (vertical labels at 90 deg) |

## Shadows

| Fact | Source |
| --- | --- |
| Shape style (2025) graphic style 11 -> 4 and media style (3016) 11 -> 3: shadow `{1: colour, 2: angle in degrees, 3: offset, 4: blur, 5: opacity, 6: shown (0/1), 7: kind (0 drop, 1 contact, 2 curved)}`; nearest set value up the parents wins | corpus: dir 7-9 `shape-style.key` vs libetonyek (`draw:shadow` visible only when 6 = 1; offset x = offset cos(angle), y = offset sin(angle), y downwards; opacity = field 5) and Keynote's thumbnails (slide 8: shadows fall down / down-right) |
| A curved shadow (kind 2) with a real offset looks like an offset drop shadow; a contact shadow (kind 1) is a flat soft ellipse below the bottom edge | Keynote's thumbnails, dir 9 `shape-style.key` slide 8 |
| A picture fill whose picture is not in the file (a theme asset) shows its tint colour (field 3) over a neutral grey of about 0.36 | Keynote's thumbnails, dir 9 `shapes-move.key` and `shape-style.key`: a 50% `#009bfd` tint shows as (46, 124, 172) |

## Master photo placeholders

| Fact | Source |
| --- | --- |
| A master picture (3005) with field 7 = 3 is a media placeholder (Keynote's stock photo, labelled in drawable field 8): it prompts for a picture on slides and is not drawn there; slides carry their own pictures. Field 7 = 1 master pictures are decoration and are drawn | private census: 441 master pictures with 7 = 3 (all labelled), 3 with 7 = 1; Keynote's thumbnails show none of the stock photos |
| Master field 28 lists tagged objects `{1: tag, 2: object}` (tags such as `Media`): object placeholders. Slides made from the master carry their own copy; the master's object is never shown on a slide, also a picture with field 7 = 1, text boxes and shapes (ADR 0048) | Keynote User Guide, "Add and edit slide layouts" (on a layout, a text box, shape, image or video becomes a text or media placeholder, and "placeholders are automatically tagged according to type", e.g. `Media`); downloaded decks, counts only: 4,751 entries (2,844 text shapes, 1,598 pictures with 7 = 1, 282 with 7 = 3, 27 movies); Keynote's thumbnails show neither the tagged stock photo nor the tagged sample text and badges we drew (2,075 slides in 125 decks use such a master, 740 scored really different); dir 9 `notes1.key` master `Fotografie - na výšku` tags its 7 = 1 picture `Media` |

## Painted placeholders

| Fact | Source |
| --- | --- |
| A slide placeholder (type 7, title or body) has a shape style like any shape: when that style (or a parent) sets a fill or stroke, Keynote paints the placeholder's box behind its text | private census (a title with a white fill over a full-slide picture; Keynote's thumbnail shows the box); libetonyek comparison unchanged |

## Transitions and builds

Private set census, counts only (65 decks, 14,444 slides); the public Keynote 6+ decks hold
no transition and no build (all 2,115 slides `none`).

| Fact | Source |
| --- | --- |
| Slide field 4 -> 2 -> 8 is the transition: `{1: "Transition", 2: kind, 3: duration (double, 1), 5: delay (double, 0), 6, 11, 16}`; kind `none` = no transition | corpus: dirs 6-9 (2,115 slides, all `none`); private census (14,444 slides, all `none`) |
| Duration (3) and delay (5) are read by analogy with the build effect message below (same layout: 1 label, 2 name, 3 duration, 5 delay); automatic start and direction are not known yet | inferred |
| Slide field 2 lists the builds (type 8); field 43 lists the build chunks (type 153) in play order; both on the same 1,750 slides | private census |
| Build (8): 1 drawable (a slide field 7 object; nearly all movies 3007, a few shapes 2011 and pictures 3005), 2 delivery name (`All at Once` on all 1,847), 3 double (0), 4 attributes -> 18 effect `{1: In / Out / Action, 2: effect name, 3: duration, 5: delay}` | private census |
| Effect names: `apple:movie-start` (1,797 In), `apple:bc-appear` (25 In, 17 Out), `apple:web-video-start` (5 In), `apple:action-pulse` (2 Action), `apple:dissolve` (1 In) | private census |
| Build chunk (153): 1 build, 3 delay (s; 0, or 4 on 17 chunks), 4 duration (s; equals the effect's 3 on 1,802), 5 automatic (1,111 on, 736 off), 6 referent (1 on 1,845, 0 on 2), 7 and 8 identifiers | private census |
| Automatic chunks with referent 1 come first on a slide (1,092: after the transition) or after a build with a delay (17 Outs 4 s after their In); the 2 with referent 0 are later automatic chunks: with the previous build | private census (position, 5, 6 and delay counted together) |
| `By Paragraph`, `By Bullet`, `By Bullet Group`, `By Highlighted Bullet`: Keynote's other delivery names, read as such but not seen (and their `Paragraph Group` / `Highlighted Paragraph` spellings); each chunk (153) of such a build is one paragraph step, numbered by its place among the build's chunks; other names play all at once | inferred from Keynote's build inspector; no public Keynote 6+ deck has a build |
| Build direction: no field for it identified in the build (8) or effect (18) messages; Keynote 6+ builds play the viewer's default way | not looked for in the census yet |
| Object hyperlinks: no link-like string is stored on any drawable (shapes, pictures, movies, groups, placeholders); links sit only in text (storage 2001 field 11 -> 2032) | private census (10,436 text links, 0 on drawables) |

## Object facts

Read by `iwa_object_info.rs` and `iwa_text_style.rs` (ADR 0041). "Fixture" = a
cupertino-files public fixture deck (downloaded for `kn dump` only, never committed).

| Fact | Source |
| --- | --- |
| Drawable field 8 (picture/movie field 1 -> 8, shape and placeholder 1 -> 1 -> 8) is the accessibility description, a string | fixtures `olekristensen-v26.0-mac-authored.key` and others: the theme's sample pictures carry "Avocados and limes", "Bowl with salmon cakes, salad, and hummus" (118 pictures); `zenodo-v26.1-pptx-lineage.key`: shapes imported from PowerPoint carry "Text 2", "Shape 0" (82 shapes); none in the dir 6-9 corpus |
| Drawable field 5 = 1: locked (Arrange > Lock). *Inferred*: 1 only on the 9 master pictures of fixture `tika-testKeynote2018.key` (the theme's backgrounds, as Keynote 2-5 themes lock theirs), 0 on 1,879 other drawables | census of 926 pictures and 962 shapes in dirs 6-9 and the fixtures |
| Drawable field 7 = 1 on 914 of 926 pictures and 4 of 962 shapes: the proportions lock (pictures keep their proportions by default); not read | same census |
| Drawable fields 10 and 11 reference type 3097 objects, fields 12 and 13 are 0: *probably* the object's title and caption and whether they show; every 3097 object in every available deck is empty (0 bytes), so which is which is unknown: not read (coverage deck 57-58) | census: 284 shapes, 130 pictures in the fixtures |
| Reflection: media style (3016) properties 11 -> 4, shape style (2025) graphic properties 1 -> 11 -> 5: `{1: opacity}`; an empty message (821 media styles) is no reflection; nearest set value along the parents wins | dirs 6-9 `shape-style.key` slide 9: two squares with 0.5 and 0.856, both reflected in Keynote's thumbnail, starting at about that opacity and fading out linearly about 37 pt (0.37 of their height) below them; `shape-transformations.key` slide 7 |
| Slide field 20 is the slide-number placeholder (type 7, placeholder field 2 = 1; title 2, body 3); shown when it is also in slide field 7 | fixture `tika-testKeynote2018.key` slide 1 (shown, number at (960.9, 1048), a 0 x 0 auto-growing box); 385 other slides hide it |
| Its storage's text is one U+FFFC whose attachment (storage field 9, `{1: index, 2: object}`) is a type 2043 object `{4: "decimal"}`: the slide-number field | 445 type 2043 objects over dirs 6-9 and the fixtures, all `decimal`, one per slide-number placeholder |
| Skipped slides are not numbered and do not count | Keynote User Guide, "Show or hide slide numbers" ("Skipped slides aren't numbered"); no deck shows both (coverage deck 59-61) |
| Paragraph properties (paragraph style 12) field 32: a stroke `{1: colour, 2: width, 5: 4, 6: pattern {1: 2 none}}`; field 6: a colour with alpha 0. *Probably* the paragraph border and background fill; every stored one draws nothing: not read (coverage deck 63-64) | census of 19,254 paragraph styles (32 in 165, 6 in 489) |

## Objects in a line of text

ADR 0050. Census of 318 downloaded decks (counts only), read with `kn dump --fields`;
checked against Keynote's own slide thumbnails (pair images, looked at and deleted).

| Fact | Source |
| --- | --- |
| A text storage (2001) holds U+FFFC where an object sits in the line; its attachment table (field 9, `{1: UTF-16 index, 2: object}`) points at a type 2003 object (or at a slide-number field 2043, see "Object facts") | downloaded decks: 337 type 2003 objects in 28 decks, each at a U+FFFC of a storage's field 9 |
| 2003: field 1 `{1: drawable}` references the object; fields 2 (varint), 3 (fixed32), 4 (varint), 5 (fixed32) are 0 in all 337, so what they hold is not known | same census |
| The drawable is a picture (3005) in 312, a text shape (2011) in 21, a group (3008) in 4; none is referenced by anything but its 2003 object (it is not on the slide otherwise). A picture's drawable field 2 references the storage it sits in | same census |
| The storages sit in text boxes (2011) 306 times and in placeholders (7) 31 times; none in table cells, notes or comments | same census |
| The picture's stored position is not its place (pictures in 166 pt wide boxes store (22, 162) and similar); its stored size is the size it shows at. A picture wider than its text column (56 of 281 pictures in boxes with a stored width) shows scaled down to the column, in proportion | Keynote's thumbnail of a downloaded slide with six 166 pt wide boxes: licence badges stored 471 x 166 fill the column width; logos stored 80 x 45 show at that size |
| It stands on the line's baseline like a letter: the line grows to hold it, and a paragraph holding only a picture is a line of its own | same thumbnail; downloaded slides with small pictures between words |
| Picture fields 100-103 mark an equation: 100 its source (a string: LaTeX, starting with a backslash or `$`, in 100 inline pictures, MathML in 19, other 99), 101 character properties (3 = size, 7 = colour, 46 = fill), 102 a float, 103 a string. 218 of the 312 inline pictures have them; 118 pictures placed on slides have 101-103 without 100 | census of all pictures in the 28 decks (4,337 pictures) |
| Field 102 is how far the equation's baseline sits above the picture's bottom edge, in points (negative: below it, e.g. a lone superscript 16.5 pt tall stores -2.35); in the line the equation stands on that baseline, not on its bottom edge | Keynote's thumbnails of two downloaded slides: subscripts of equations go below the text's baseline (`E = J_ρω` rests on the baseline of the words before it) once the picture is lowered by 102; with the bottom edge on the baseline every equation sat high |
| Inline equations that carry their source (field 100) show in some decks larger than their stored size (about 1.2 times in two decks, about the same in two others); equations placed on slides (no field 100) show at their stored size. *Inferred*: Keynote draws an equation from its source with its own typesetting; we draw the stored picture at its stored size | pair images of four downloaded slides |
| A picture in a shrink-to-fit box keeps its size relative to the text. *Inferred*: the one slide checked (36 inline pictures sit in shrink-to-fit boxes) does not show whether Keynote shrank that box | pair image of one downloaded slide |
| Inline text shapes and groups are not read yet (25 of 337) | — |
| No Keynote 2-5 deck available has an object in its text: no `sf:attachment` element in 34 downloaded and 161 public Keynote 2-5 decks; no public deck has a type 2003 object | `index.apxl` census, `kn dump` of the public corpus |

## Show settings, slide groups, language (ADR 0044)

| Fact | Source |
| --- | --- |
| Show fields 10 and 11 (doubles) are the self-playing slide and build delays in seconds | corpus: 122 IWA decks and 19 cupertino fixtures, all 5 and 2, Keynote 2-5's `kiosk-slide-delay` / `kiosk-build-delay` values; *inferred* from that match |
| Show field 16 (double) is the idle time before a restart, in seconds | same: 900 everywhere (15 minutes, Keynote's default); *inferred* |
| Show fields 8, 9, 15 and 18 (varints) are 0 everywhere: the presentation type, loop, restart when idle and play on open are probably among them, which is which is unknown; not decoded, listed by `kn info` when set | no sample (coverage deck 85, 87, 88) |
| Slide node field 21 is the outline level plus 1 (1 at the top) | corpus: dirs 7-9 `slide-hierarchy.key` (1, 2, 3, 3, 2, 1 for the deck whose Keynote 2-5 versions store depths 0, 1, 2, 2, 1, 0); master nodes 1 |
| Keynote 6 nests the slide nodes instead (node field 1): a child is one level deeper | corpus: dir 6 `slide-hierarchy.key` (same four indented slides) |
| Slide node field 20 is 0 on slide nodes only; whether it is the collapsed flag is unknown | no sample (coverage deck 86) |
| Document field 3 -> 3 is the document's language tag (`en-GB`, `fr`, `cs`, `da`, `de`, `id`, `en`); 3 -> 1 -> 4 a locale (`en_FR`, `fr_FR`, `cs_CZ`, `da_DK`); 3 -> 1 -> 9 another locale (`fr_FR`, `en_CZ`, `en_US`; not read) | census: 122 corpus decks and 19 fixtures; which one Keynote's Language & Region setting writes: coverage deck 90 |
| `Metadata/BuildVersionHistory.plist` is an XML property list of the builds that saved the file (`M6.0-1473-1`, `M7.3.1-5249-2`, `M9.0-6194-2`) | corpus: dirs 6-9 |
