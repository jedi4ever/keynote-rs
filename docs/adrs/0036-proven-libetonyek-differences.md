# 0036. Proven libetonyek differences: a pinned, reviewed list and a corrected count

Status: accepted (2026-12-31).

## Context

`make differential` compares what we read from the public test decks with libetonyek's
output traces and gates each fact's plain match count (`min_matches`, only goes up). Some
of the remaining differences are libetonyek's errors, some cannot be settled, and until
now the reports did not say which. The owner wants per fact: files (or cells) matching
libetonyek, files where libetonyek is proven wrong, the corrected total (matches plus
proven) of all files, and what is still open, with the proof visible and nothing hidden.

Earlier answers to a wrong oracle changed the comparison itself (ADR 0026 compares Keynote
2-5 list labels one level apart). That keeps a file checked, but it imitates libetonyek's
bug in code and does not show the reader which side is right.

## Decision

- `reports/known-differences.toml` lists reviewed differences, one `[[difference]]` per fact
  and file: `verdict = "proven"` with `ours`, `theirs`, `evidence` and a `pin`, or
  `verdict = "open"` with `why` (what is missing, what would settle it). It is data, read
  by the differential (a small TOML subset, no new dependency).
- *Proven* means certain: Keynote's own thumbnail or preview **inside that deck** shows
  what we read. Another save of the same deck, a plausible argument, the stored value of a
  field or a thumbnail too small to show the detail are not proof; such cases stay open.
- Every comparison computes a pin per file: a hash of everything it compared in that file,
  ours and libetonyek's (`crates/differential/src/pin.rs`). A proven entry counts only
  while the file still differs with exactly that pin. A changed pin, or a proven entry
  whose file now matches or is no longer compared, fails the gate until the entry is
  reviewed. For cell styles an entry names how many of the file's differing cells it
  covers (`cells`).
- Each fact's report starts with a Parity table (matches, proven wrong, corrected of all,
  still open), the proven entries with their evidence and every open file with its pin
  and the reason (or "not classified yet"). The README shows the same table for all facts.
- The plain count and `min_matches` stay exactly as before. Each baseline also holds
  `min_corrected`, which only goes up like `min_matches`.
- Growing text boxes (stored as a point with size 0 x 0): we keep the stored point;
  libetonyek prints a box measured from the text. Keynote's preview draws the text where
  libetonyek's box is, so this is no libetonyek error, and measuring text in the reader
  would break rule 4 (only data from the file). These files stay open, with that reason.
- Nothing is filed upstream; libetonyek findings go to `docs/learnings/upstream-issues.md`.

## Consequences

- The reports say per difference which side Keynote supports, and the corrected count
  cannot rise without a reviewed entry and evidence.
- Any change to our reading or to a trace of a listed file makes it a plain difference
  again: the list must be re-reviewed, not silently carried along.
- Open cases stay visible with what would settle them (mostly: a Keynote 2-4 rendering,
  which those decks do not contain, or a current libetonyek trace for the 2013 trace).
