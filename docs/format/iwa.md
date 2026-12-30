# IWA components

| Fact | Source |
| --- | --- |
| A component is chunks of `00`, 24-bit LE length, one raw Snappy block (no stream id, no CRC) | cupertino §3, obriensp |
| Decompress every chunk and concatenate; objects straddle chunk boundaries | cupertino §3 |
| A component starting with `bvx` is LZFSE, not Snappy (collaboration `OperationStorage.iwa`) | cupertino §3; corpus: none |
| The stream is archives: varint L, `ArchiveInfo` (L bytes), then each message payload | cupertino §4, obriensp |
| `ArchiveInfo`: 1 identifier, 2 repeated `MessageInfo`, 3 should_merge | cupertino §4 |
| `MessageInfo`: 1 type, 2 packed version, 3 payload length, 5 object references, 6 data references | cupertino §4 |
| Object identifiers are unique across all components of a document | cupertino §5.2 |
| Keynote's document root is `KN.DocumentArchive`, type 1, usually object 1 | cupertino §5.2 |
| `TSWP.StorageArchive` (type 2001) holds one text flow, plain text in field 3 | cupertino §7 |
| Every IWA component in the corpus decodes with these rules | corpus: 154 IWA files, 0 damaged |
