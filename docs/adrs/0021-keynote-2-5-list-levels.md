# 0021. Keynote 2-5 list levels follow Keynote's thumbnails, not libetonyek

Status: accepted (2026-12-30)

## Context

Keynote 2-5 list styles store per-level arrays (`listLabelTypes`, `listLabelIndents`,
`listTextIndents`, `listLabelGeometries`) whose item 0 is the title level. We read
`sf:list-level` N from item N - 1, as libetonyek does, so first-level body bullets were never
drawn and second-level bullets took the first level's size. Keynote's thumbnails in dir 5
(`bullets.key`, `styles.key`, `styles2.key`, `text-format.key`) show a bullet on every
first-level paragraph: Keynote reads item N.

The lists fact in `make differential` compares with libetonyek, so reading item N makes all
nine Keynote 2-5 decks with labels differ from libetonyek (25 matches drop to 16).

## Decision

- Read `sf:list-level` N from item N (no `list-level`: item 0). `Paragraph::level` stays
  `list-level - 1` (0 for the first body level).
- The lists comparison leaves Keynote 2-5 decks out (libetonyek is wrong there, see
  `docs/learnings/upstream-issues.md` item 7); its baseline becomes 16, the count for
  Keynote 6+ decks, which did not change.
- Keynote's thumbnails are the check for Keynote 2-5 lists (`tools/thumbs/compare.py`).

## Consequences

- Keynote 2-5 bodies get their bullets and bullet sizes; dir 5 `bullets.key`, `styles.key`
  and `styles2.key` render closer to Keynote.
- Keynote 2-5 lists have no automatic oracle until libetonyek is fixed; when it is, compare
  them again and restore the baseline.
