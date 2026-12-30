# 0015. Install with curl, update through the same script

Status: accepted (2026-12-30)

## Context

Users should get `kn` without a Rust toolchain, and keep it current. A self-updater inside
the binary would need an HTTP client with TLS (more dependencies, C code in `ring`, more to
audit) for a command run rarely.

## Decision

- A `release` workflow builds static Linux binaries (x86_64, arm64 musl, with
  `cargo zigbuild`) and one universal macOS binary on every `v*` tag, packs each with
  `README.md`, `LICENSE`, `NOTICE` and generated third-party licences
  (`scripts/package.sh`, file names without version so `releases/latest/download/` works),
  and publishes them with `SHA256SUMS`.
- `install.sh` (POSIX `sh`) picks the archive for the machine, downloads it with `curl` or
  `wget`, refuses it unless it matches `SHA256SUMS`, and installs to `~/.local/bin`. When the
  plain download fails and `gh` is logged in (private repository), it uses `gh`.
- `kn version [--check]` and `kn update` run `curl`/`gh` and that same `install.sh`, with the
  folder of the running `kn` as target: one install path, no network code in the binary.
- End-to-end tests (`crates/keynote-cli/tests/update_e2e.rs`) run the real binary and
  script against a fake release over `file://` URLs: fresh install, update, a tampered
  download and a missing release leaving the binary unchanged, usage errors.

## Consequences

`kn update` needs `sh` and `curl` or `wget` (present on macOS and nearly every Linux), and
works only for the release targets; other platforms build from source. Paths of the build
machine are remapped out of the binaries (`--remap-path-prefix` for the checkout and
`~/.cargo`).
