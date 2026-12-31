# 0048. What a slide takes from its layout, grown text shapes, PDF art boxes, font kinds

Status: accepted (2026-12-31).

## Context

The downloaded ("wild") decks on the measuring machine showed faults the owner's decks
never did. Four were reproduced on named slides (pair images, layout terms only) and sized
over all 321 downloaded decks (counts only, by `tools/thumbs/triage.py` categories and
numbers-only census scripts):

- **Master objects drawn on slides that Keynote does not show.** A Keynote 6+ master lists
  in its field 28 entries `{1: tag, 2: object}` (the tag a short name such as `Media`).
  The tagged objects are the master's object placeholders: slides made from the master
  carry their own copy (deleted or replaced by the author), and Keynote never shows the
  master's one on a slide. Keynote's User Guide ("Add and edit slide layouts") says a text
  box, shape, image or video on a layout becomes a text or media placeholder when the
  author defines it so, and that placeholders are tagged by type (`Media`). We dropped
  only text placeholders (type 7) and pictures marked
  as media placeholders (picture field 7 = 3), so a tagged stock photo (field 7 = 1),
  tagged sample text boxes, badges and code boxes were drawn over the slides. Downloaded
  decks: 4,751 field-28 entries on masters (2,844 text shapes, 1,880 pictures, 27 movies);
  up to 2,075 slides in 125 decks use a master with one, 740 of them really different
  (blurred score > 2 %).
- **A filled text shape with no height.** A text shape (2011) can store height 0 with its
  width fixed (geometry field 3 = 1 on the one looked at): it grows with its text.
  Keynote paints its fill and
  border around the text; we drew a flat outline of no height, so a title band across the
  top of the slide was missing and its white title invisible on white. 874 slides have
  such a shape, 653 of them really different (74.7 %, lift 2.0 over the set's 37 %).
- **PDF pictures shown whole instead of their art box.** Every PDF picture rasterises
  (1,764 of 1,764), but a diagram drawn on a whole sheet of paper (612 x 792 page, art box
  217 x 99) was squeezed into its 401 x 183 frame as a speck. Of 419 placed PDFs whose
  boxes differ from the media box, 15 have an art box that changes the page's shape: all
  15 are placed with the shape of the crop box cut to the art box, none with the crop
  box's; 348 others match both (the art box changes nothing there) and 56 match neither
  (stretched or masked pictures). Trim and bleed boxes play no part.
- **Font fallback by kind.** A deck's face that is not installed fell back to
  `sans-serif` unless its name held one of nine serif or four monospace words, so Book
  Antiqua, Charter, Fira Code, Consolas and many more came out in the wrong kind.

## Decision

- **Master field 28 objects are prompts** (`iwa_slide_parts::tagged`, `is_prompt`): when a
  master's drawables are read for its slides, an object it tags is left out like its
  placeholders. Slides' own objects are untouched.
- **A shape that grows with its text paints its text box**
  (`keynote-render/src/html_grown_box.rs`): when a shape of width > 0 and height 0 with a
  fill or stroke is directly followed in drawing order by a text box with the same left
  edge, top and width (one drawable read as shape then text), the shape is not drawn;
  the text box loses its zero height, grows with its text and carries the fill as its
  background and the stroke as an outline centred on its edge. It sits around its stored
  top by its vertical alignment, as text in a 0 x 0 box does: grows down from it (top),
  is centred on it (middle) or ends at it (bottom); a first version that grew every box
  down left middle-aligned boxes half their height too low (one slide 21.9 % blurred with
  the shapes as lines, 16.0 % grown down, 2.0 % centred). The shape's own opacity is
  not applied. The model is unchanged: the reader still gives a shape and a text block.
- **PDF pictures show the crop box cut to the art box** (`browser_pdf_art.rs`): the page is
  rendered as before and the part inside `/ArtBox` (when it is smaller than the page and
  the page is not turned) is cut out.
- **The `font-family` chain ends in the face's kind** (`font_kind.rs`), from its name only:
  monospace words first (mono, courier, menlo, consol, code, ...), then sans words (sans,
  gothic, grotesk) win over serif words (serif, times, garamond, antiqua, charter,
  century, mincho, ...), then handwriting words (`cursive`); condensed names try narrow
  faces (`Arial Narrow`, `Liberation Sans Narrow`, ...) and rounded names rounded faces
  before `sans-serif`; Palatino and Book Antiqua try each other and Palatino's free twins.
  No font is shipped; `font-stretch` for condensed names was already written.

## Consequences

- The differential facts are unchanged (`masters` 284 of 286): libetonyek prints no master
  objects of this kind.
- Keynote 2-5 decks are not touched by the first decision; the grown-shape rule applies to
  every generation but only Keynote 6+ stores such shapes in the downloaded decks.
- Measured numbers (downloaded decks, public corpus) are in the branch report and in
  `docs/format/keynote-iwa.md`, `docs/format/apxl.md` and `docs/format/fonts.md`.
- Seen, not done: Keynote 2-5 background photos drawn darker and more saturated than
  Keynote's (two decks sharing one untagged JPEG: Keynote's border colour is close to the
  picture's values read as gamma 1.8, as Mac OS X then treated untagged pictures; a third
  deck's untagged PNG goes the other way). Left open: one rule does not fit both.
