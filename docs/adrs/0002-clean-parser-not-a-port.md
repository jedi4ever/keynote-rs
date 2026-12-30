# 0002. Clean parser, not a port

Status: accepted (2026-12-30)

## Context

Several readers exist: libetonyek (C++, MPL-2.0), iwork-rs and patrickomatic/iwork (Rust), cupertino-files (TypeScript), keynote-parser and numbers-parser (Python). Most bundle protobuf schemas extracted from Apple's applications. None reads all three generations into one model or renders slides natively.

## Decision

We write our own reader with our own model and names. Facts come from published notes (Apple's TN2067/TN2073 and iWork XML schema guide for APXL; the cupertino-files and obriensp format documents for IWA), from libetonyek's output used as a black box, and from experiments on the corpus. No code is translated or copied from any reader, and no Apple `.proto` file or code generated from one is included. Each fact is cited in `docs/format/`.

## Consequences

The licence stays free (ADR 0004); we only read the fields we have evidence for; every field number needs a source line.
