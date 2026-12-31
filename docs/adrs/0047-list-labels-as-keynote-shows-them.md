# 0047. List labels: pictures, colours, indents and spacing as Keynote shows them

Status: accepted (2026-12-31).

## Context

Bulleted and numbered lists were the most common text feature on the downloaded decks
that scored badly against Keynote's own thumbnails: 2,111 slides with bullets, 49 % of
them really different by the blurred score, and 76 % of the Keynote 2-5 list slides
(counts only; the decks stay on the measuring machine, see the round brief). Pair images
of those slides (ours next to Keynote's) and numbers-only probes of their pages showed
these faults, largest first:

- Keynote 2-5 text overlapped its bullet: `listTextIndents` was read as a position from
  the box edge, but the public dir 3 `bullets.key` stores label indents 25, 60, 95 with
  the same text indent 45 on every level, which only makes sense counted from the label.
- The space between two paragraphs was the sum of the first's space after and the
  second's space before; Keynote shows the larger of the two (below).
- Labels were drawn in the first run's colour: Keynote draws them in the colour the list
  style gives them (Keynote 6+ list style field 21; Keynote 2-5 `labelCharacterStyleN`),
  else the paragraph style's.
- Picture bullets were drawn as a plain dot, whether the picture is in the deck or only
  named from Keynote's own theme.
- A label scaled larger or smaller than its text sat on the baseline; Keynote centres it
  on the text (libetonyek prints `style:vertical-pos: center` for these levels).

## Decision

- **Text indent (Keynote 2-5)** counts from the label indent: the text starts at label
  indent + `listTextIndents`. `Paragraph::text_indent` keeps the stored value, now
  documented as relative.
- **Paragraph spacing collapses**: the page writes space before and after as CSS margins,
  which collapse to the larger of the two between neighbours (and are dropped at the top
  and bottom of a box, as the padding was). Evidence: downloaded decks of both
  generations whose paragraphs store unequal values: Keynote's line pitch is smaller than
  the sum by the smaller value on several pairs, and an A/B of the two rules (nothing
  else changed) on the 23 decks holding unequal values scores 49 slides better and 5
  worse with the larger value; split by slide: equal before and after (Keynote 2-5) 32
  better, 0 worse; equal (6+) 5 better, 1 worse; unequal (6+) 12 better, 3 worse. Over
  all downloaded decks the slides with equal values went 206 better, 10 worse with the
  whole change. It is not exact: one worse pair shows a gap close to the sum (open).
- **Label colour and font**: Keynote 6+ list style field 21 is one colour for every
  level's label, field 23 one label font; Keynote 2-5 `labelCharacterStyle{N + 1}` is the
  character style of level N's label (its `fontColor` and `fontName` are read). Without a
  colour of its own a label takes the paragraph style's text colour, not a run's (pairs:
  numbers stay black before items that start in red, dashes stay grey before items that
  end in red, bullets stay white before items that start in yellow; one pair disagrees,
  a bullet in the colour of its item's first run, so this part is inferred and open; the
  thumbnail score cannot tell, no slide of 54 decks moved by 0.05).
- **Picture bullets**: Keynote 6+ list style field 17 holds per level `{3: data
  reference}`; Keynote 2-5 `sf:list-label-typeinfo sf:type="image"` holds `sf:binary` /
  `sf:data sf:path`. A stored picture is drawn (`ListLabel::Image(Some(entry))`, exported
  with the slide's media). A picture the deck only names (6+ data record without a file,
  field 5 = `theme/name`; 2-5 path missing from the package) keeps its name in
  `Paragraph::label_asset` and is drawn as a plain shape in the colour and size
  Keynote's thumbnails show (`label_stand_in.rs`: a disc or star per measured
  name); unknown names keep the dot. No picture of Apple's is stored or shipped.
- **Scaled labels** keep their middle where the text's x-height middle is (0.26 em of
  the text above the baseline); picture labels and stand-ins are centred the same way.
- `triage.py` gets list categories (`triage_lists.py`): picture bullet by kind (picture,
  theme stand-in, dot), numbered list, text bullet, two or more list levels, more than 6
  list items, and the deck's generation.

## Consequences

- Not read yet, with counts from the downloaded decks: Keynote 6+ label geometry field 14
  -> 2 (non-zero on about 1,400 levels in 53 decks: probably a baseline shift, sign and
  unit unknown); number formats with codes above 14 (8 decks); list style flags 20 and
  22; Keynote 2-5 label `fontSize` (30 decks; in the public sample it equals the text
  size times the label scale).
- Picture bullets inside table cells and comments still draw a dot (no data map there).
- The stand-in sizes and colours come from few slides per name; a name seen on more
  slides later should be re-measured.
- Tests: `list_label_test.rs`, `list_label_apxl_test.rs`, `html_label_tests.rs`,
  `label_stand_in.rs`, the spacing test in `html_paragraph.rs`.
