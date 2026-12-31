# Working on keynote-rs

Rules for anyone changing this repo, human or agent.

1. **Tests first.** Write the failing test (unit test next to the code, or an integration test
   in `crates/*/tests/` using `iwork-testkit` builders), watch it fail, then implement.
2. **Small files.** No `.rs`, `.py` or `.sh` file over 200 lines (`scripts/check_file_size.py`
   enforces it). One module per structure of the format.
3. **Names say what things are.** Types and functions are named after the format concept
   (`ArchiveObject`, `decompress_component`), never `utils` or `helpers`.
4. **Never guess, no fallbacks.** Only data from the file itself. A structure that does not
   validate is skipped (and reported), not half-decoded; no panics on bad input.
5. **Clean parser, not a port.** Never translate or paste code from libetonyek or any other
   reader, and never add Apple `.proto` files or code generated from them. Take facts from
   published notes, libetonyek's output and corpus experiments, and cite each fact's source in
   `docs/format/` (ADR 0002, 0005). Other projects may be read for hints only, as
   ADR 0037 allows; list what you read in `docs/prior-art.md`.
6. **Differential gate.** After a parser change run `make differential`. Matching counts may
   not drop below `reports/*-baseline.txt`; raise the baseline when they grow.
7. **Record decisions and dead ends.** A new decision gets an ADR in `docs/adrs/`; a failed
   approach gets an entry in `docs/DEAD-ENDS.md` (tried / observed / why).
8. **No third-party files in git.** The corpus is fetched by `make corpus` into `corpus/`.
9. **Lint clean.** Rust (clippy pedantic), Python (ruff), shell (shellcheck) and Markdown are
   linted. An exception is a local `#[allow]`/`noqa` with a comment saying why.
10. **Document the public API.** Library crates have `missing_docs`; `make doc` checks it.
11. **Cap before you allocate.** A length, count or size read from the file never sizes an
    allocation on its own: check it against `Limits` first. New dependencies must pass
    `make deny` (permissive licences only).
12. **Log upstream bugs.** When libetonyek or another tool is wrong (not just different), add a
    row to `docs/learnings/upstream-issues.md`. Never file issues yourself.
13. **Gates.** `make check` must pass; the hooks run it on commit and (in a clean worktree) on
    push. Commit with the path form (`git commit -- <paths>`).
