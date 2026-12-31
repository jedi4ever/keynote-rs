# 0034. Paragraph builds, directions and more effect families

Status: accepted (2026-12-31)

## Context

ADR 0025 left three gaps in present mode: text delivered by paragraph or bullet played as
all at once, direction codes were kept but not decoded (moving effects always came from
the right), and several stored effects (cube, flip, iris, spin) fell into `other`. The
public corpus shows only all-at-once builds and one deck of transitions; the census of
stored values and what each mapping rests on is in `docs/format/apxl-animation.md`
("Census of stored values", "Directions", "Text delivery").

## Decision

- **Model (additive).** `Delivery` gains `ByBulletGroup` and `ByHighlightedBullet`; Keynote
  2-5 `key:chunking` 1 and 2 read as by bullet and by bullet group (inferred). `Build`
  gains `chunk: Option<Chunk>` (its place among the chunks of the same build, in play
  order), `interchunk` (the automatic step delay of a build without chunks), and
  `direction` / `heading` like `Transition`. `Direction` is a small enum (four sides,
  four corners, four ways to scale); `Direction::of(effect, code)` decodes per family and
  returns `None` for anything not in a table, so unknown codes keep the old playback.
  `Effect` gains `Iris`, `Cube`, `Flip`, `Spin`.
- **Later chunks take the interchunk timing.** A Keynote 4-5 chunk after the first of its
  build that defers to the build starts on a click, or with `animationInterchunkAuto` 1
  after the previous step plus `animationInterchunkDelay`.
- **Paragraphs are addressable only where a build needs them.** Text of a built object
  marks each paragraph `data-p` (index) and `data-lv` (list level); other text is
  unchanged, so the normal view and the thumbnail comparison do not move.
- **The viewer expands steps.** `data-anim` builds carry `p` (`para`, `group`, `hilite`),
  `c` (`[index, count]`) or `i`, and `r` (the direction). `viewer_builds.js` splits a
  paragraph build into one step per paragraph (or per top-level paragraph with its deeper
  ones for groups); a chunk plays its step and the last chunk plays any left over. The
  text's own shape shows with the first step. Highlighted delivery dims earlier steps.
  Moving effects start off the side their direction names (`lr` enters from the left);
  wipes, cubes and flips follow it; iris and spin get their own keyframes.
- **Transition playback fix.** The arriving frame is reset before its transition starts;
  before, the reset cancelled the transition it had just started.

## Consequences

Keynote 6+ builds by paragraph play per chunk; their directions are not read (no field
found). Every direction table is inferred from the one public transitions deck and needs a
deck that names its directions to confirm.
