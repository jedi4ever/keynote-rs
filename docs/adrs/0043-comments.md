# 0043. Comments: place, time, colour and what they are on

Status: accepted (2026-12-31).

## Context

Comments were read as text, with the author in Keynote 6+ (fact `comments`, 21 of 25
files). Row 11 of the capability survey lists what other projects cover and we did not:
replies, timestamps, resolved state and where a comment sits on the slide (filens claims
all of these; its claim, not tested). Facts below come from the public corpus (dirs 3-9
`comment*.key`, `media.key`, `table-extra-content.key`), the cupertino-files public
fixture decks and Pages documents (data only, read with `kn dump`, never committed) and
libetonyek's output; no other project's notes or code were read.

## Decision

- **Model.** `Comment` (own module) gains `date` (seconds since 2001-01-01 UTC, like table
  dates), `color`, `frame` and `anchor: CommentAnchor` (`Note`, `Object(layer)`,
  `Text { layer, quote }`). `Comment::heading()` gives `author, time, on what` for every
  output. No field is added for replies or a resolved state: no deck stores either.
- **Keynote 3-5**: a comment is a free note (`SFDStickyNoteInfo`, `sticky-note`) with its
  own `sf:geometry` and a graphic style whose fill is its colour. Author and time are not
  stored: Keynote 4-5 type them into the first paragraph ("Name Today, 14:31"), which stays
  text (parsing a localised, relative date out of typed text would be a guess).
- **Keynote 6+**: a comment drawable (2014) is a free note at its geometry; its info
  (3056) holds the time (field 2 -> 1, a double) and the author (field 3 -> 212: 1 name,
  2 colour). A comment on an object is drawable field 6 -> 3056, whose field 1 holds the
  text; it sits on the object's frame (dirs 6-9 `comment3.key`: a title). A comment on a
  range of text is storage field 23 (`{1: UTF-16 index, 2: highlight}`, an entry without a
  reference ends the range) -> 2013 -> 3056; this is read from two public Pages documents
  (same text storage) and has no Keynote sample, so it is marked inferred and coverage
  slide 82 asks for one. The colour of a 6+ comment is its author's colour: the Keynote 4
  save of `comment2.key` fills the second author's note green, like that author's colour.
- **Time.** The stored time of dir 9 `comment2.key` is 2013-10-31 13:31 UTC; the Keynote 4
  copy types "Dnes, 14:31" (today, Prague, UTC+1), so the value is UTC seconds since 2001.
  Which time it is (written or last changed) is not settled: coverage slide 80.
- **Viewer and outputs.** Each comment gets a numbered pin at the top left of its place, in
  its colour, the full place outlined while the pointer is on the pin; `C` and a toolbar
  button switch the pins off and on (remembered like the panes); the info pane lists the
  comments with author, time and what they are on. `STYLE` hides the pins, so print and
  export pages never show them (Keynote's thumbnails never draw comments either), and the
  thumbnail comparison is unchanged. `kn text --comments` prints
  `comment (AUTHOR, TIME, on WHAT):` and with `--frames` the place; Markdown lists the
  comments after the notes.
- **Comparison.** The `comments` fact keeps comparing the text of free notes; comments on
  objects and on text are left out because libetonyek prints none. A new fact,
  `comment-frames`, compares each free note's position and size with libetonyek's
  `startComment` frame, which it prints for Keynote 4-5 only: 9 of 9 files.
- **Open differences.** The three Keynote 3 files and `5/media.key` stay open. A current
  libetonyek (`key2raw` 0.1.10) prints the `5/media.key` comment as we read it, so its
  committed 2013 trace is stale; whether a regenerated trace may replace it is the owner's
  call, so the entry records the evidence and stays open.

## Consequences

- Replies, resolved state, comments on master slides, on other object kinds and on text
  ranges in Keynote wait for coverage slides 79-84.
- Keynote 4-5 comments have no structured author or time; outputs show their typed text.
