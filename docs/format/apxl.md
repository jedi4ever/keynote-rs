# Keynote 1 to 5 (APXL XML)

| Fact | Source |
| --- | --- |
| Keynote 1: root `presentation`, slides are `slide` children of `slide-list`; masters in `master-slides` | TN2067; corpus: dir 1 (2 files) |
| Keynote 2-5: root `key:presentation`, slides are `key:slide` children of `key:slide-list` | iWork XML schema guide; corpus: dirs 2-5 |
| `key:slide` carries `key:depth` (0, 1, 2 ...) for the slide outline | corpus: dir 5 `slide-hierarchy.key` |
| Counting those elements gives libetonyek's slide count | corpus: 162/162 APXL files (`make differential`) |
| Keynote 1 XML uses prefixes (e.g. `plugin:`) that it never declares; a namespace-checking parser rejects it | libetonyek's warnings on dir 1 `test1.key` |

## Slide text and notes

| Fact | Source |
| --- | --- |
| Keynote 1: title and bullets are `bullets/bullet/content` (level 0 = title); text boxes are `drawables/textbox/content`; tables are `plugin` data that libetonyek does not print | TN2067; corpus: dir 1 |
| Keynote 2-3: title and bullets are `key:bullets/key:headline` text storages; the placeholders are empty | corpus: dir 2 `bullets.key` |
| Keynote 4-5: text lives in `key:title-placeholder` / `key:body-placeholder`; a placeholder shows only if the page layer's `sf:drawables` holds a `*-placeholder-ref` with its `ID` | corpus: dir 4 `notes1.key`, `styles2.key` |
| Inline drawables (`sf:shape`, groups) carry `sf:text/sf:text-storage` | corpus: dir 3 `text-box.key` |
| Paragraphs are `sf:p` in `sf:text-body` (possibly inside `sf:layout`); `sf:tab` tab, `sf:lnbr` line break, `sf:br` paragraph break (usually closing the `p`) | libetonyek output: dir 3 `text-long.key` (`insertLineBreak` only for `lnbr`) |
| Comments: `sticky-note` (Keynote 4-5) or `SFDStickyNoteInfo` (Keynote 3) elements with a text storage, as page drawables or in the slide's `sticky-notes` list; Keynote 4-5 comment text starts with the author and time as typed text | corpus: dir 3, 4 `comment*.key`, 4 `media.key` (slide-level list) |
| A comment's place is its own `sf:geometry` (libetonyek prints the same frame on `startComment` for Keynote 4-5: 9 of 9 files, `reports/comment-frames.md`); its colour is the fill of its graphic style or the styles it inherits from (`stickyNoteStyleID`). Dir 2 `comment.key` (Keynote 2) stores no comment element at all | corpus: dir 3 `comment.key` (407, 292, 210 x 184.19, fill 0.98 0.94 0.53), dir 4 `comment2.key` (two yellow notes, one green) |
| Notes: `key:notes` text storage (Keynote 2-5), `notes/content` (Keynote 1) | corpus: `notes1.key` per dir |
| Tables (`sf:table-info`, `sf:tabular-info`) are left out of slide text for now | ADR 0009 |
| Reading text this way matches libetonyek for 158 of 162 APXL files; the 4 others are hand-indented test files (whitespace between inline elements, see upstream-issues) | `reports/text.md` |

## Master slides

| Fact | Source |
| --- | --- |
| Keynote 1: `master-slide` elements with `id` and `name`; a slide names its master with `master-slide-id` | corpus: dir 1 `test1.key` |
| Keynote 2-5: `key:master-slide` (`sfa:ID`, `key:name`) under `key:theme/key:master-slides`, possibly in several themes; a slide references its master with `key:master-ref sfa:IDREF` | corpus: dir 2-5 `masters.key`, `themes.key` (16 themes, 225 masters) |
| Master names repeat across themes | corpus: `themes.key` (libetonyek appends a counter) |

## Geometry

| Fact | Source |
| --- | --- |
| Slide size: Keynote 1 `theme slide-size="W H"`; Keynote 2-5 the root's `key:size sfa:w sfa:h` (points) | corpus: dir 1 (800 x 600), dir 3-5 `wide.key` (1920 x 1080) |
| Keynote 1 title/body: `size="W H"` and `location="X Y"` on `drawables/title` / `body`; a slide that tracks its master has no size, the master's `drawables` has it. Text boxes: `size` and `transformation="1 0 0 1 X Y"` | corpus: dir 1 `test1.key`, `test2.key` |
| Keynote 1-3 title and bullets are one title object (level / depth 0) and one body object (deeper levels) | libetonyek output: one text object each |
| Keynote 2-5 objects: `sf:geometry` with `sf:size sfa:w sfa:h` and `sf:position sfa:x sfa:y`, or `sf:geometry-ref` to one elsewhere | corpus: dir 4 `shape-text.key`, dir 2 `table-format.key` |
| Placeholders: the frame is in the placeholder style (`sf:style/sf:placeholder-style-ref` -> style -> property map: a `geometry` property wrapping a `geometry`; parents via `parent-ref`), slide before master; only then own geometry. Keynote 2-4 slides carry a dummy 100 x 100 geometry at the origin on placeholders | corpus: dir 2-5 `bullets.key`, `styles.key` (libetonyek frames = master style geometry) |
| Reading frames this way matches libetonyek's text-object and table frames for 160/162 XML decks | `reports/geometry.md` |

## Text styles

| Fact | Source |
| --- | --- |
| `sf:p sf:style` names a paragraph style, `sf:span sf:style` a character style; `sf:link href` wraps link text | corpus: dir 4 `text-format2.key`, `text-long.key` |
| A style's parent is `sf:parent-ident`, looked up in the style's stylesheet and then the stylesheet's parents (`sf:parent-ref`); masters and slides each have a stylesheet | corpus: dir 3 `text-box.key` (slide sheet 15 -> master sheet 10 -> theme sheet 0) |
| A style may name a parent with its own ident: it refines the same-named style of the *parent* stylesheet | corpus: dir 3 `text-box.key` `SFWPParagraphStyle-58` |
| Styles outside any stylesheet (inline in a text storage) resolve parents in the storage's `sf:stylesheet-ref` | corpus: dir 3 `text-box.key` `SFWPParagraphStyle-294` |
| Properties live in `sf:property-map/NAME/value`: `fontName` (`sf:string`), `fontSize`, `bold`, `italic`, `alignment` (0 left, 1 right, 2 centre, 3 justified, 4 natural) (`sf:number`), `fontColor` (`sf:color` r g b a, or w a) | corpus: dir 2-5 `text-format.key` |
| `sf:color` `xsi:type`: `sfa:calibrated-rgb-color-type` / `sfa:device-rgb-color-type` (`r g b a`), `sfa:calibrated-white-color-type` (`w a`), `sfa:device-cmyk-color-type` (`c m y k a`); some hold a `sfa:custom-space-color` child (`sfa:components`, sometimes a `sfa:profile-data-ref`) next to the attributes. CMYK is read as `(1 - ink)(1 - black)` (inferred, not checked against Keynote) and the custom-space child is not read (ADR 0035) | corpus: dirs 2-5 (53 309 RGB, 24 512 white, 68 CMYK in dirs 2-4 `themes.key`, 2 013 custom-space children) |
| An empty property element (`<sf:bold/>`, `<sf:fontColor/>`) stops inheritance: the value is unset, not the parent's | corpus: dir 4 `text-format2.key` slide 3, dir 4 `styles.key` (libetonyek prints no bold / no colour) |
| Reading styles this way matches libetonyek's spans and alignment for 160 of 162 Keynote 2-5 decks; Keynote 1 `content` attributes and master bullet styles: see [apxl1.md](apxl1.md) (2 of 2 decks) | `reports/styles.md` |

## Character effects

ADR 0038. Each is a `sf:property-map` entry of paragraph and character styles, read along
the same chain as the other character properties (an empty element unsets it).

| Fact | Source |
| --- | --- |
| `tracking` (`sf:number`, float) is the letter spacing as a fraction of the font size: -0.01 = libetonyek's `fo:letter-spacing: 99.0000%` | corpus: dir 2-5 `styles2.key` slide 2 "tighten" (`SFWPParagraphStyle-464`); dirs 2-4 `themes.key` styles hold -0.02, 0.02 and 0.05, none on slide text |
| `underline` and `strikethru` 1 = a single line (`style:text-underline-type` / `style:text-line-through-type: single`); 0 = none | corpus: dir 2-5 `styles2.key` "underlined", "strikethrough", dir 3-4 `text-format2.key`, dir 4-5 `table-text.key` |
| `outline` 1 = outlined letters (`style:text-outline: true`); drawn hollow in the text colour (inferred: no deck with a thumbnail shows one) | corpus: dir 2-5 `styles2.key` "outline", dir 4-5 `table-text.key` |
| `superscript` 1 superscript, 2 subscript (`style:text-position: super` / `sub`); `baselineShift` is points upwards: 1 at 32 pt = `3.12% 100%`; an empty `superscript` lets the shift through | corpus: dir 2-5 `styles2.key` "superscript", "subscript", "raise" (`SFWPCharacterStyle-56`) |
| `capitalization` 1 all caps (`fo:text-transform: uppercase`), 2 small caps (`fo:font-variant: small-caps`), 3 title caps (`capitalize`), 0 none | corpus: dir 2-5 `styles2.key` "all caps", "small caps", "title caps"; dir 4-5 `text-format.key` |
| `textBackground` (`sf:color`) is the colour behind the letters (`fo:background-color`) | corpus: dir 4 `text-long.key` (`#f7f7f7` behind code) |
| `language` holds only `sf:null` in the corpus, and no paragraph or character style has a `shadow`: not read | corpus census of dirs 2-5 (4 704 null languages) |
| `ligatures` 0 = none (`font-variant-ligatures: none`); 1 default and 2 all are inferred. libetonyek prints nothing for it | corpus: dir 3-4 `text-long.key` body paragraph style (`SFWPParagraphStyle-477`) |
| `writingDirection` (paragraph styles) is in the property maps but always empty: right-to-left text has no sample (ADR 0045) | corpus census of dirs 2-5 (570 empty) |

## Text box layout

Read by `apxl_text_layout.rs` (ADR 0045).

| Fact | Source |
| --- | --- |
| A text frame (`sf:text` / `key:text`, the parent of the `text-storage`) names its layout style in `sf:layoutstyle` (an `ID`; Keynote 4-5); in Keynote 2-3 files the text body holds `sf:layout sf:style` (an ident such as `layout-style-default`). Its parents (`sf:parent-ident`) follow, then the drawable style's own properties, then the style its `layoutStyle` property names | corpus: dir 5 `text-box.key` (`sf:text sf:layoutstyle="SFWPLayoutStyle-263"`, parent `textboxLayoutStyleID`); dir 2 `text-box.key` (`sf:layout sf:style`) |
| Layout style properties: `verticalAlignment` (0 top, 1 middle, 2 bottom), `padding` (`sf:padding sf:top sf:left sf:bottom sf:right`, points), `shrinkTextToFit` (1 on), `columns`, `verticalText`, `layoutMargins`, `minimumHorizontalInset`, `layoutParagraphStyle`, `followingLayoutStyle`, `layoutContinuous` | corpus: dir 5 `text-box.key` default layout style (the full list); middle and bottom match libetonyek's `draw:textarea-vertical-align` on the 29 Keynote 2-5 files where it prints one (`reports/text-boxes.md`) |
| Keynote 2 placeholder styles hold `verticalAlignment` themselves, with `layoutStyle` null; the slide's placeholders have no style, the master's count (bullet outlines) | corpus: dir 2 `bullets.key`, `text-content.key` (middle and bottom as libetonyek prints) |
| `columns` holds `sf:columns sf:equal-columns="true"` with `sf:column sf:index sf:width sf:spacing` as fractions of the width (two columns: 0.475, spacing 0.05); `equal-columns="false"` with one column of width 1 = no columns. Only master placeholders hold two columns, no slide uses them | corpus: dirs 3-4 `themes.key` (76 two-column styles), dir 4-5 `tables.key` |
| `verticalText` is in every layout style's property map but always empty: vertical text has no sample | corpus census of dirs 2-5 |
| libetonyek's `fo:padding-*` on text objects (4, 1, 4, 4 pt) matches no stored `sf:padding` (all 4 or 20 on all sides): not compared | corpus: dir 2 `text-box.key` |

## Media

| Fact | Source |
| --- | --- |
| Keynote 2-3 pictures: `sf:image` with `sf:geometry` and `sf:binary/sf:data sf:path`; Keynote 4-5: `sf:media` with `sf:content/sf:image-media/sf:filtered-image` | corpus: dir 2 `images.key`, dir 4 `media.key` |
| An adjusted picture keeps the original in `sf:unfiltered` (or `sf:unfiltered-ref`) and the shown version in `sf:filtered` or `sf:leveled`; libetonyek uses `filtered`, then `leveled` | corpus: dir 3-5 `image-adjust.key` |
| A PDF picture shows the page's crop box cut to its art box (`/ArtBox`); trim and bleed boxes play no part. A drawing program's page is often a whole sheet with the drawing marked by the art box. Same in Keynote 6+ (ADR 0048) | downloaded decks, counts only: of 419 placed PDFs whose boxes differ from the media box, the 15 whose art box changes the page's shape are all placed with the cut page's shape, none with the crop box's; a 612 x 792 page with a 217 x 99 art box, placed 401 x 183, shows only the drawing in Keynote's thumbnail |
| `sf:crop-geometry` is the visible part, in slide coordinates; libetonyek prints that frame | corpus: dir 2-5 `masters.key`, dir 4 `images.key` slide 5 |
| A turned masked picture: `sf:geometry` and `sf:crop-geometry` each carry their own `sf:angle`, and the `sf:position` of a turned one is the top left of its TURNED outline on the slide (the box around it), not of the unturned box. Read so for masked pictures only; other turned objects are not checked | corpus: dir 2-4 `themes.key` slide 13 (three dashed strips turned 90 degrees fall inside their masks only under this reading; no thumbnail there). A second own set, counts only: three readings measured on 13 decks, this one 11 slides better (6.3 % -> 0.5 %), none worse; the other two moved nothing |
| Instant Alpha (Keynote 4-5): `sf:image-media/sf:alpha-mask-path sfa:path` is the outline of what stays visible, in the picture's natural size (`sf:geometry/sf:naturalSize`, y down like the picture); areas enclosed an even number of times are cut away (an outer rectangle plus the removed regions is common) | a second own set: 430 outlines in 70 of 128 decks, the largest coordinates run to the natural size (equal to the stored file's pixels to one decimal in all 390 complete ones); thumbs: three slides 32% -> under 3%, the cut-out upright |
| Keynote 2-4 store vector pictures (charts pasted as pictures, icons with soft shadows) as PDF in the package (`imagedDrawable*.pdf`), referenced like any other picture; each has one page and no background (transparent outside the art); theme bullets and strokes are PDFs too (`theme-files/*.pdf`). `kn` hands browsers the page as PNG (ADR 0028; not the wasm web player) | corpus: dir 2 `images.key`, `media.key`, dir 2-4 `charts.key`, `themes.key` (every page tree that is not in a compressed object stream says `/Count 1`) |
| Movies: `sf:movie-media/sf:self-contained-movie/sf:main-movie sf:path`, still in `sf:poster-image`; attributes `sf:looping` (`no`, `yes`, `palindrome`), `sf:volume`, `sf:muted`, `sf:start-time` / `sf:end-time` | corpus: dir 4 `media.key` |
| Keynote 2-4 `sf:self-contained-movie`: `sf:other-datas` holds the file as inserted (a `.wav`, a 3 MB `.mov`), `sf:main-movie` a small QuickTime movie Keynote made from it (1-22 KB, a `moov` header that refers to the inserted file). A second use of the same media refers to both: `sf:data-ref` and `sf:main-movie-ref sfa:IDREF` (read like `sf:main-movie`) | corpus: dir 2-4 `media.key` slides 5-13 (file sizes, `xxd`); libetonyek prints the `main-movie` file |
| The main movie is a reference movie: only a `moov` whose data reference (`dref`, type `alis`) names the file in `sf:other-datas`; it holds no samples, so a player needs that file. `Media::source` is the `sf:other-datas` file, `Media::playable()` what the page plays; `Media::entry` stays the stored main movie (what libetonyek prints) | dir 5 `media.key`: `sample_iTunes-22.mov` (22 KB, no `mdat`) holds an alias record naming `sample_iTunes-2.mov` (3.3 MB), the `sf:other-datas` entry of the same movie; dirs 2-5: all 9 movies of `media.key` now play their `.mov` or `.wav` |
| Start and end times are in the movie's own time units (the `mvhd` time scale): 48-1566 at 600/s is 0.08-2.61 s of a 2.9 s clip, 7218-76080 at 1000/s is 7.2-76.1 s of 85.5 s | corpus: dir 4 `media.key` (`test-2-stereo-23.mov`, `sample_iTunes-32.mov`) |
| Data is referenced by `*-ref sfa:IDREF` anywhere (`sf:data-ref`, `sf:unfiltered-ref`) | corpus: dir 2 `media.key`, dir 4 `images.key` |
| Group children: Keynote 2 (`key:version` 2004102100) stores slide coordinates, Keynote 3 on (2005112100 and later) coordinates relative to the group | corpus: dir 2 vs dir 3 `media.key` slide 2 |

## Thumbnails

| Fact | Source |
| --- | --- |
| Keynote 2-5: `key:slide/key:thumbnails/key:binary/sf:data sf:path` (`thumbs/stN.jpg`, about 60 x 45) | corpus: dir 5 `images.key` |

## Lists and paragraph spacing

| Fact | Source |
| --- | --- |
| `sf:p sf:list-level` is the level from 1; the label comes from the paragraph style's `listStyle` (`sf:liststyle-ref`) | corpus: dir 3-5 `bullets.key` |
| The per-level arrays start with the title level: `sf:list-level` N reads item N (no `list-level`: item 0). libetonyek reads item N - 1 (upstream issue 7) | Keynote's thumbnails: dir 5 `bullets.key` slide 1 (bullets on level 1, item 0 is `none`), `styles.key`, `styles2.key`, `text-format.key` slide 2 (ADR 0021) |
| `sf:liststyle` properties are per-level arrays: `listLabelTypes` (`sf:list-label-typeinfo sf:type` none, text, image; text holds `sf:text-label sf:type="bullet" sf:format`), `listLabelIndents`, `listTextIndents`, `listLabelGeometries` (`sf:scale`); items may be `*-ref`s | corpus: dir 4 `bullets.key` (`SFWPListStyle-41`) |
| `spaceBefore`, `spaceAfter` in points; `lineSpacing` `sf:linespacing sf:mode="relative" sf:amt` | corpus: dir 3-5 (446 `lineSpacing` properties) |
| libetonyek writes empty list items for skipped levels (2 -> 5); they hold no text | corpus: dir 3-5 `styles2.key` |
| `listTextIndents` counts from the label indent: the text starts at label indent + text indent (ADR 0047) | corpus: dir 3 `bullets.key` (label indents 25, 60, 95 with text indent 45 on every level); downloaded decks: pair images of list slides where text overlapped its bullet before |
| `labelCharacterStyleN` (in the list style) is the character style of the label of item N - 1 (`labelCharacterStyle1` = the title level); its `fontColor` and `fontName` are read, `fontSize` is not | corpus: dir 3 `bullets.key` (`labelCharacterStyle2`-`9` with `fontSize` 70 = 42 pt text x scale 1.71); downloaded decks, counts only: `fontColor` in 9 decks, `fontName` in 8, `fontSize` in 30 |
| A picture label is `sf:list-label-typeinfo sf:type="image"` holding `sf:binary` (or `-ref`) with `sf:data sf:path`; a path missing from the package names a theme picture (kept as `label_asset`) | corpus: dirs 2-4 `themes.key` (`theme-files/Brown Bullet 1.pdf` and others); downloaded decks: 3 slides with a missing `bullet_bb_round` picture |
| Space between paragraphs = the larger of space after and the next space before | downloaded decks: inferred, the better of the two rules (A/B in `keynote-iwa.md`) |

## Paragraph layout

Read by `apxl_paragraph_layout.rs` (ADR 0039).

| Fact | Source |
| --- | --- |
| Paragraph style properties `firstLineIndent`, `leftIndent`, `rightIndent` in points from the box's inner edges; the first-line indent is where the first line starts (not relative to the left indent) | corpus: dir 2 `bullets.key` (both 19.57544: libetonyek prints `fo:margin-left` and `fo:text-indent` 0.2719in); dir 3 `text-long.key` (left 36, no first-line indent, stops 11 and 36 for `tab • tab text` lines: hanging bullets need the first line at 0) |
| `rightIndent` is in the property maps but empty in every public deck | corpus census: no value stored |
| `defaultTabStops` = the interval of the default stops (46 pt in every theme) | corpus: dir 2-5 themes |
| `tabs` holds `sf:tabs` (or `sf:tabs-ref`) of `sf:tabstop sf:pos sf:align` (`sf:leader` optional); only `left` is stored in the corpus, `center` / `right` / `decimal` are inferred names | corpus: dir 3 `text-long.key` (11 and 36 = libetonyek's 0.1528in, 0.5000in), dir 2 titles (72 = 1.0000in) |
| `lineSpacing` modes other than `relative` are not in the corpus (not read) | corpus census: 420 `sf:linespacing`, all `relative` |
| `hyphenate` is in the property maps but empty in every public deck; libetonyek prints no hyphenation for Keynote 2-5 | corpus census |
| Whitespace holding a line feed between elements of a text body is a hand-edited file's indentation (Keynote writes breaks as `sf:br`/`sf:lnbr`): one space between text, none at a paragraph's ends | dir 5 `styles.key` thumbnail: `another text` on one line; libetonyek drops it |

## Document facts

| Fact | Source |
| --- | --- |
| `key:metadata` (after the theme list) holds `key:title`, `key:keywords`, `key:authors`, `key:comment`, each a `key:string sfa:string`; libetonyek prints them as `dc:subject`, `meta:keyword`, `meta:initial-creator`, `librevenge:comments` | corpus: dir 5 `metadata.key` |

## Show settings and slide groups

ADR 0044. Every public deck stores Keynote's defaults, so only those values are decoded;
any other value of these attributes is kept as stored and listed by `kn info`.

| Fact | Source |
| --- | --- |
| `key:presentation` carries `key:play-mode` (`interactive` = the Normal presentation type, the default), `key:mode` (`once` = no loop, the default), `key:kiosk-slide-delay` (5) and `key:kiosk-build-delay` (2), the self-playing delays in seconds | corpus: census of 162 decks in dirs 2-5 (Tika's 5 public decks too), every one with these four values; the iWork Programming Guide shows the same attributes in its example; *inferred*: which values mean the other types and looping (coverage deck 85, 87, 88) |
| `key:idle-timer-active="false"` = do not restart when idle | corpus: 8 decks; `true` and the idle time never seen |
| `key:version` is the format version: `2004102100` (dir 2), `2005112100` (dir 3), `72007061400` (dir 4), `92008102400` (dir 5) | corpus census by folder |
| `key:slide key:depth` is the slide's outline level in the navigator: 0 at the top, 1 indented under the slide before it, 2 under that | corpus: dirs 2-5 `slide-hierarchy.key` (0, 1, 2, 2, 1, 0); 810 other slides 0 |
| Collapsed groups: no attribute in any deck | no sample (coverage deck 86) |
| `buildVersionHistory.plist` (dirs 4-5) is an XML property list: an array of the builds that saved the file | corpus: `local build-Oct 16 2012` |

## Opacity

| Fact | Source |
| --- | --- |
| A drawable's `sf:style` holds a `sf:graphic-style-ref`; the graphic style's `opacity` property (`sf:number`) is its opacity, inherited through parents | corpus: dir 5 `shape-style.key` (0.6631, 0.3336), dir 4 `themes.key` (0.7) |

## Shapes

| Fact | Source |
| --- | --- |
| `sf:shape`: `sf:geometry` (`sf:angle` degrees, `sf:horizontalFlip`, `sf:verticalFlip`), `sf:style` graphic style, `sf:path` holding `sf:point-path` (`sf:type` right, double, star; `sf:point`; `sf:size`), `sf:scalar-path` (`sf:type` 0 rounded rectangle, 1 polygon; `sf:scalar`), `sf:bezier-path` or `sf:editable-bezier-path` (`sf:bezier sfa:path` with `M L C Z`) | corpus: dir 2-5 `shapes.key`, `point-shapes.key`, `editable-shapes.key` vs libetonyek paths (same formulas as Keynote 6+) |
| Graphic style `fill`: `sf:color`, `sf:angle-gradient` (`sf:angle` radians, `sf:stops` with `sf:fraction`), `sf:textured-fill` (`sf:technique` natural, stretch, tile, fill, fit; `sf:image-ref`) or `sf:null`; `stroke`: `sf:stroke` (`sf:width`, `sf:color`, `sf:pattern sf:type` empty, solid, pattern) | corpus: dir 3-5 (8283 solid, 16765 empty, 156 pattern strokes) |
| A shape without fill and stroke that holds text is a text box (libetonyek draws no path for it) | corpus: dir 2 `text-box.key` |
| A shape without fill and stroke and without text is still a shape: it paints nothing but is kept (libetonyek draws its path) | corpus: dir 5 `shape-style.key` slide 1 (`sf:fill` = `sf:null`); the same deck in dir 6 (Keynote 6) stores it as shape 2011 with no fill, libetonyek prints `draw:fill: none` and a path there, and Keynote's thumbnail of that slide is empty |
| `sf:fill` = `sf:null` in a shape's own style is no fill: it overrides the parent's (theme's) picture fill | dir 5 vs dir 6 `shape-style.key` slide 1 (above); libetonyek reads it as the parent's picture fill in dir 5 |
| `sf:callout2-path` (Keynote 5): callout, drawn as Keynote 6+ path source 6 (see keynote-iwa.md, "Callouts"); Keynote 2-4 store callouts as `sf:bezier-path` | corpus: dir 5-6 `callout-shapes.key`, `shapes.key`; dir 2-4 `callout-shapes.key` |
| Graphic style `headLineEnd` (end of the path) and `tailLineEnd` (start): `sf:line-end` (`sf:filled`, `sf:identifier`) with `sf:path sfa:path` and `sf:end-point`, or `sf:null` | corpus: dir 2-5 `shapes.key` (tail only = libetonyek's `marker-start`), `shape-transformations.key` (filled circle) |
| Connection lines (dir 2-4 `connector.key`, `connectors2.key`) are plain `sf:shape`s with an open `sf:bezier-path` | corpus: dir 2 `connectors2.key` (`M 0 22.9 C ...` curves) |
| Keynote 3+ group geometry (`sf:horizontalFlip`, `sf:verticalFlip`, `sf:angle`) moves the group's shapes about the group's centre; Keynote 2 stores the children already moved | corpus: dir 3-5 `shape-transformations.key` slide 4 vs libetonyek (square at y 308-408); dir 2 (children flipped in place) |

## Shadows

| Fact | Source |
| --- | --- |
| Graphic style `shadow`: `sf:shadow` (`sf:angle` degrees, `sf:offset`, `sf:radius` blur, `sf:opacity`, `sf:disabled="true"` or `sf:is-null` when off) holding `sf:color`, or `sf:shadow-ref` | corpus: dir 2-5 (341 shown, 384 disabled) vs libetonyek `draw:shadow` |

## Themes and masters

| Fact | Source |
| --- | --- |
| A Keynote 2-5 slide or master names its `sf:slide-style` with `key:style-ref sfa:IDREF`; the style's `fill` property is the background (`sf:color`, gradients, `sf:textured-fill` holding a `sf:filtered-image` with `sf:unfiltered`/`-ref` data). A slide's style inherits the master's through `sf:parent-ident="slideStyleID"` | corpus: dir 5 `styles2.key` (`BGSlideStyle-17` -> master `BGSlideStyle-2`); libetonyek `startSlide draw:fill` for 279 of 284 Keynote 2-9 decks (`reports/backgrounds.md`) |
| Keynote 2-4 copy theme pictures into the package (`theme-files/*.jpg`); Keynote 5 names them under `Shared/` and does not store them (they come with the application), so their pixels are not in the file | corpus: dir 2-4 vs dir 5 `styles2.key`, `masters.key` (`Shared/Stockbook_hires.jpg`, `Shared/Happy Girls.jpg`; libetonyek prints `draw:fill: none` for dir 5 `styles2.key`) |
| Keynote shows those missing theme pictures (dir 5 `styles2.key`'s light blue paper, `masters.key` slides 8-12 photos); we leave a missing background unset and a missing shape picture as a grey stand-in | Keynote's thumbnails, dir 5 |
| A missing slide-background picture whose name (extension and copy number `-1` left off, any case) has a measured look is drawn as that stand-in, as in Keynote 6+ (`theme_assets`): `Storyboard_plain` a near-black gradient, `Showroom_1024x768` / `Showroom2_1024x768` light grey, `blackboard_bk` grey (two decks only) | a second own set: 461 slides of 61 decks had no background; median of Keynote's thumbnails per picture name; thumbs (every 4th deck, 2,510 slides, with Instant Alpha): 273 better, none worse, different 137 -> 85 |
| A title or body placeholder whose `sf:placeholder-style` stores a `fill` (a colour in all cases seen) is painted behind its text, at the style's frame; one without text paints nothing. The same styles often store a `stroke` (1,023 placeholders), which we do not draw: no pair shows an outline | a second own set: 69 placeholders with a fill in 128 decks; thumbs: six slides of two decks 18-27% -> 2-4% |
| A slide's `page/layers` are `BGSlideBackgroundLayer`, a `proxy-master-layer` (type `BGMasterSlideLayer`, `layer-ref` to the master's layer) and `BGSlideForegroundLayer`, back to front | corpus: dir 5 `styles2.key`, `masters.key` |
| A master's `BGMasterSlideLayer` holds what every slide shows (groups, shapes, lines, pictures; placeholder refs are prompts); `BGMasterSlidePrototypeLayer` holds media placeholders (`sf:placeholder="true"`) and shapes copied onto new slides, not drawn on slides | corpus: dir 4 `themes.key` (49 media, 34 shapes, 78 groups in master layers; 120 media placeholders in prototype layers), dir 5 `masters.key` (slide 8 holds its own copy of the master's photo placeholder) |
| Drawables in a layer are drawn in stored order, later on top | corpus: Keynote 6+ (`Slide.order`); dir 5 thumbnails |
| A group's `sf:geometry` `sf:verticalFlip` / `sf:horizontalFlip` / `sf:angle` mirror and turn its children about the group's centre | dir 2-5 `shape-transformations.key` slide 4: group 199 x 188 at (276, 220) flipped vertically; libetonyek draws the child square (0, 0) at y 308-408 pt and the diamond (99, 88) at y 220-320 |

## Reflections, locking and slide numbers

ADR 0041.

| Fact | Source |
| --- | --- |
| Graphic style property `reflection`: `sf:reflect sf:opacity="0.5"`, or `sf:null` (none); inherited along the style chain like `shadow` | corpus: dir 4 (theme picture styles `imageStyleID` store 0.5; pictures in `media.key` slide 3 and `masters.key` slides 9 and 11 inherit it; those two are the slides on the masters named `Photo - Horizontal Reflection` and `Photo - Vertical Reflection`, the only reflection masters), dir 3 (all `sf:null`); libetonyek prints no reflection, and Keynote 2-4 decks have no per-slide thumbnails, so the look is taken from the Keynote 6+ thumbnails |
| `sf:locked="true"` on a drawable (`sf:shape`, `sf:image`, `sf:media`, `sf:line`, `sf:group`; also on styles, not read): locked | corpus: dirs 2-4 `connector.key` slide 2 (two shapes; libetonyek prints `style:protect: position size` for both), dirs 2-4 `themes.key` (1,200 master objects) |
| Slide numbers: the master's `key:slide-number-placeholder` names a placeholder style (`slideNumberPlaceholderStyleID`: geometry, paragraph style, vertical alignment, padding); `sf:slideNumberPlaceholderVisibility` in the slide style says whether it shows. 0 in all 2,855 stored values: not read (no sample, and current Keynote cannot write this generation) | corpus: dir 4 `themes.key` |
| Paragraph style `paragraphFill` and `paragraphStroke`: `sf:null` in all 27,099 stored values: not read | corpus census over dirs 2-5 |
