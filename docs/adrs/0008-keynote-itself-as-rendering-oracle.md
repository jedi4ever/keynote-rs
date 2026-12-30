# 0008. Keynote itself as rendering oracle

Status: proposed (2026-12-30)

## Context

libetonyek's output checks structure and text, not how a slide looks. Keynote can export a
deck unattended through AppleScript: PDF (also with notes), one PNG per slide or per build
stage, and a Keynote '09 copy (an APXL twin of a modern deck). Current Keynote opens files
of every older version. Running it needs macOS: on Apple hardware (a Tart VM keeps it
isolated and repeatable), or in QEMU on Linux, where current macOS lacks Metal graphics (or
translates it), the App Store is hard to reach and Apple's licence does not allow it. Old
Keynotes (1-3 on PowerPC Mac OS X 10.4, '09 on 10.6) run in QEMU on Linux and predate Metal.

## Decision (proposed)

Use current Keynote in a macOS VM on Apple hardware as the primary rendering oracle;
use QEMU on Linux only for the original old Keynotes, following the safe-emulator rules:
downloads only from known archives with checksums, no network for the guest, scripts and
learnings committed, never Apple software or disk images. Validate with the spikes in
`docs/specs/roadmap.md` before building.

## Consequences

Per-slide images become a visual differential for the renderer, the '09 export gives
cross-generation pairs, and private files can be scored on the same VM by count only.
