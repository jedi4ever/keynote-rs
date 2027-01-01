# 0050. Pictures inside a line of text

Status: accepted (2027-01-01).

(0049 is taken by the PowerPoint export on its own branch; this ADR takes the next number
after it so the two do not collide when both are merged.)

## Context

Keynote 6+ lets an author paste a picture into a line of text. The text storage (2001)
then holds U+FFFC at that character, and its attachment table (storage field 9, the table
that already anchors slide-number fields, ADR 0041) points at an object of type 2003 whose
field 1 references the drawable. In 318 downloaded decks there are 337 such attachments in
28 decks: 312 pictures (3005), 21 text shapes (2011), 4 groups (3008). Each drawable is
referenced by its 2003 object only, so it is not on the slide in any other way; 306 sit in
text boxes (2011), 31 in placeholders (7); none in table cells, notes or comments. The
reader dropped every anchor but slide numbers, so these pictures were never drawn, while
Keynote's thumbnails show them in the line (licence badges under a caption, logos in
boxes). No Keynote 2-5 deck available has an attachment in its text (34 downloaded and 161
public decks: no `sf:attachment` element), and no public deck has a type 2003 object.

## Decision

1. **Model.** `Run` gets `picture: Option<Box<Media>>`: a run with a picture has empty
   text and stands at the anchor's place among the paragraph's runs, with the character
   style in effect there (its size sets the line). It is never merged with a neighbour.
   The picture is read as slide pictures are (`iwa_media::image`: crop from the mask,
   adjusted data field 15, Instant Alpha outline, flip and turn, opacity, shadow), but its
   frame is put at (0, 0): the stored position is where Keynote last laid it out, not its
   place (pictures in 166 pt wide boxes store positions such as (22, 162)). `Run` derives
   `Default` so callers can write `..Run::default()`.
2. **Plain text.** `TextBlock::paragraphs` stays text only: no U+FFFC, and a paragraph
   holding only a picture is left out of it (it has no text), while `TextBlock::styled`
   keeps that paragraph (`Paragraph::has_content`). So `paragraphs` and `styled` no longer
   always have the same length; `TextBlock::is_empty` looks at both.
3. **Drawing** (`keynote-render`): the picture is an inline box in the line at its stored
   size, standing on the baseline, scaled with the text in shrink-to-fit boxes (`--k`), and
   no wider than the text column (kept in proportion), as Keynote's thumbnails show it. Its
   files are listed by `used_entries_for`. Instant Alpha outlines and reflections are not
   applied to pictures in a line.
4. **Equations.** Pictures with fields 100-103 are equations (100 = source). Field 102 is
   the height of the equation's baseline above the picture's bottom; `Media::baseline`
   keeps it and an equation in a line stands on that baseline (checked on two downloaded
   slides). Keynote shows some inline equations larger than stored (about 1.2 times in two
   decks), probably because it typesets them from their source; we draw the stored picture
   at its stored size and leave that difference open.
5. **Not read yet:** inline text shapes and groups (25 of 337) are still dropped; they
   are counted in the format notes and listed under README "Not yet". Fields 2-5 of 2003
   are 0 in every attachment seen, so their meaning is not known and they are not read.

## Consequences

Every `Run { .. }` literal in other crates needs the new field (the unmerged PowerPoint
branch has five). Code that walks runs for text sees an empty run for a picture; code that
counts paragraphs of `styled` sees picture-only paragraphs too (builds by paragraph count
them, as a paragraph step). libetonyek's output is not affected: no public deck has the
structure.
