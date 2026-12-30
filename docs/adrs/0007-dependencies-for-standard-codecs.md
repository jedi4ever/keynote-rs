# 0007. Well-known crates for standard codecs

Status: accepted (2026-12-30)

## Context

Zip, deflate, gzip and Snappy are standard algorithms with mature pure-Rust implementations.

## Decision

Use `zip` (deflate only), `flate2` (rust backend) and `snap` (raw Snappy blocks), versions pinned in `Cargo.lock`. Everything format-specific is our own code. Every size from a file is checked against `Limits` before allocating; `parse_with`-style entry points (`open_with`, `open_bytes_with`) take the limits.

## Consequences

Few dependencies, all permissive; untrusted input is bounded.
