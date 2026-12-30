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
