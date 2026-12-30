# 0011. Geometry in points, framed text blocks

Status: accepted (2026-12-30)

## Context

Every later step (styles, rendering) needs to know where objects sit. Keynote stores
frames in points everywhere, but in many places: Keynote 1 attributes, Keynote 2-5
`sf:geometry` on objects, inside placeholder styles or on the master, Keynote 6+ nested
protobuf messages with group-relative positions. libetonyek prints the slide size and
every text object's and table's frame in inches.

## Decision

- `Size` and `Frame { x, y, width, height }` in points, origin top left, y downwards;
  frames are the unrotated bounding box. `Presentation::slide_size()`, `TextBlock::frame`,
  `Table::frame`. Group-relative positions are resolved to slide coordinates.
- A text block is one text-bearing object. Keynote 1-3 title and bullets therefore become
  one title block and one body block (as Keynote and libetonyek treat them), framed by the
  placeholder geometry.
- Placeholder frames: placeholder styles (slide, then master) before own geometry, because
  Keynote 2-4 slides carry dummy geometry on their placeholders.
- Stored values are reported as stored: a zero size stays zero (auto-growing text boxes)
  and a fractional Keynote 1 size stays fractional. Estimating sizes from text belongs to
  the renderer.
- The geometry differential compares libetonyek's inches at its 4-decimal precision, with
  one unit of tolerance in the last digit.

## Consequences

283/286 files match. Paragraph levels inside the Keynote 1-3 body block are not kept yet
(styles slice). Rotation and other transforms are not read yet.
