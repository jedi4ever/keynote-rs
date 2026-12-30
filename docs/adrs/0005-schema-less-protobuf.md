# 0005. Schema-less protobuf reading

Status: accepted (2026-12-30)

## Context

IWA objects are protobuf messages. Generated code would need Apple's schemas, which we do not ship (ADR 0002), and Apple renames message types between releases while field numbers stay stable.

## Decision

`iwork-core::protobuf` is a small wire reader: a message parses completely or is rejected; callers ask for documented field numbers (`message.varint(1)`, `message.message(4)`). Type identifiers and field numbers live in named constants next to the reader that uses them, with their source in `docs/format/`.

## Consequences

No build step, no schema drift; unknown fields are kept in the raw bytes. `kn dump --fields` is the research tool for new structures.
