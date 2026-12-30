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
