# Upstream issues

Findings in other projects (libetonyek, decoder crates). One table per project:
finding / evidence (sample file + numbers) / impact / status (draft, ready, filed, not a bug).

## libetonyek

| Finding | Evidence | Impact | Status |
| --- | --- | --- | --- |
| Whitespace-only character data between inline elements of a paragraph is dropped (`<sf:span>another</sf:span>`, newline + indentation, `<sf:span>text</sf:span>` gives "anothertext") | test set 2, 3, 5 `styles.key`, 3 `text-long.key`; the files are hand-indented, Keynote itself writes no such whitespace | none for real Keynote files | not a bug (ambiguous input); our reader keeps XML character data |
| Older committed `.raw` traces prefix calls with `RawPainter::` | 5/media.key.raw | oracle readers must accept both forms | not a bug (old trace format) |
