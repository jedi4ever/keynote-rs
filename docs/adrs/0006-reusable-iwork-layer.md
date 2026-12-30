# 0006. A reusable iWork layer

Status: accepted (2026-12-30)

## Context

Pages and Numbers use the same container and object archive as Keynote 6+.

## Decision

`iwork-core` holds everything app-neutral: package (zip, nested `Index.zip`, bundle), IWA chunks and archives, protobuf reader, object store, limits. `keynote` holds the Keynote model and generations. `iwork-testkit` builds synthetic packages for tests.

## Consequences

Pages and Numbers readers can be added later as sibling crates without touching `keynote`.
