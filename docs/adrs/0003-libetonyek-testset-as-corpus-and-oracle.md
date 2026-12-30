# 0003. libetonyek's test set as corpus and oracle

Status: accepted (2026-12-30)

## Context

We need real decks from every Keynote version and an independent reading of them. The libetonyek-test repository holds the same feature decks (bullets, shapes, tables, notes, ...) saved by Keynote 1 to 9, 326 Keynote files, each with libetonyek's own output committed next to it (`.raw` callback trace, `.fodp`, `.xhtml`). Licence: CC-BY-SA 4.0.

## Decision

`make corpus` clones it into `corpus/` (gitignored); it is never committed. The differential compares our reading with the committed `.raw` traces: slide count from `startSlide`, text from `insertText`. Tests use synthetic files built by `iwork-testkit`.

## Consequences

No third-party documents in git. A libetonyek bug shows up as a mismatch: we check the fact on the corpus before "fixing" ours and log real upstream bugs in `docs/learnings/upstream-issues.md`.
