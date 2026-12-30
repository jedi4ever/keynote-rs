# 0014. Licence: MIT

Status: accepted (2026-12-30); supersedes [0004](0004-license-mit-or-apache.md)

## Context

ADR 0004 chose `MIT OR Apache-2.0`. The owner wants the project under MIT alone: one short
licence, the same freedoms, nothing to choose between.

## Decision

The project is licensed under MIT (`LICENSE`). `NOTICE` keeps the AI-authorship and
clean-room statements. Dependencies must still be permissive (`make deny`); Apache-2.0
dependencies stay allowed, since they are compatible with distributing under MIT.

## Consequences

`LICENSE-APACHE` is removed and every crate declares `license = "MIT"`. No copyleft
dependency, not even MPL-2.0, as before.
