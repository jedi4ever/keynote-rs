# Upstream issues

Findings in other projects (libetonyek, decoder crates). One table per project:
finding / evidence (sample file + numbers) / impact / status (draft, ready, filed, not a bug).

## libetonyek

| Finding | Evidence | Impact | Status |
| --- | --- | --- | --- |
| Whitespace-only character data between inline elements of a paragraph is dropped (`<sf:span>another</sf:span>`, newline + indentation, `<sf:span>text</sf:span>` gives "anothertext") | test set 2, 3, 5 `styles.key`, 3 `text-long.key`; the files are hand-indented, Keynote itself writes no such whitespace | none for real Keynote files | not a bug (ambiguous input); our reader keeps XML character data |
| Keynote 6 nested slide trees come out children-first: in `6/slide-hierarchy.key` the title slide (the tree root, `Index/Slide1.iwa`) is printed 5th | the same deck saved by Keynote 2-5 and 7-9 has it 1st in libetonyek's own output (`reports/masters.md`) | slide order wrong for every Keynote 6 deck with indented slides | ready to file |
| Repeated master names get a counter appended (`Title & Bullets0`) | 2-4 `themes.key` (16 themes) | output naming only | not a bug (ODF needs unique page names) |
| libetonyek writes colour channels as `unsigned(v * 256 - 0.5)`, not rounded `v * 255` (0.5124 prints 0x82, not 0x83) | dir 9 `text-format.key` | colours one step off | note only |
| Keynote 1 fractional sizes are read as integers (`size="199.5 35"` gives a 199 pt width) | dir 1 `test2.key` slide 3 | frames off by up to 1 pt | ready to file |
| Older committed `.raw` traces prefix calls with `RawPainter::` | 5/media.key.raw | oracle readers must accept both forms | not a bug (old trace format) |
