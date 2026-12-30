# 0026. Keynote 2-5 lists are compared with libetonyek one level apart

Status: accepted (2026-12-30). Supersedes the comparison part of [0021](0021-keynote-2-5-list-levels.md).

## Context

ADR 0021 made Keynote 2-5 read `sf:list-level` N from item N of the list style's arrays, as
Keynote's thumbnails show, where libetonyek reads item N - 1. It then left Keynote 2-5 decks
out of the lists comparison, which lowered `reports/lists-baseline.txt` from 25 to 16.
Baselines only go up: a lower number hides nine decks whose list reading is no longer
checked by anything automatic.

## Decision

- `Paragraph::parent_label` holds the label the list style gives the level above the
  paragraph's (item N - 1; the title level for a first-level paragraph). It is read from
  the same arrays as `label`.
- For Keynote 2-5 decks the lists comparison uses `parent_label`: exactly what libetonyek
  prints. The file facts (list style chain, label kinds, levels) are checked again; the one
  thing not checked against libetonyek is the item offset, which Keynote's thumbnails decide.
- The baseline goes back to at least 25.

## Consequences

- No fact is left without an oracle because the oracle is wrong in one known way: encode
  the known difference in the comparison instead of dropping the files.
- When libetonyek fixes its offset, compare `label` directly and drop `parent_label` if
  nothing else uses it.
