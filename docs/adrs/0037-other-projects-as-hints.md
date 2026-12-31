# 0037. Other projects as a source of hints

Status: accepted (2026-12-31)

## Context

ADR 0002 says where format facts come from: published notes, libetonyek's output and
experiments on the corpus; no code is copied from any reader and no Apple `.proto` file is
included. Many facts about Keynote 6+ are still marked "inferred" (build and transition
directions, corner connection lines, 3D chart settings, cell padding order), and the public
decks hold no sample for several of them. Other projects know some of these. The owner
asked to look at them for hints, where their licences permit, and to keep track of them.

## Decision

Other projects may be read for hints, within these limits:

1. **Licence first.** Source code is read only in projects with a free licence (MIT,
   Apache-2.0, BSD and the like). A project without a stated licence is read through its
   documentation, README and issue tracker only. `docs/prior-art.md` lists every project,
   its licence and what has been read.
2. **Facts and ideas, never text.** Nothing is copied, translated or paraphrased line by
   line: no code, no schema or message definition, no test file. We keep our own names.
3. **Apple's extracted message definitions stay out.** Files extracted from Apple's
   applications (`.proto` dumps and code generated from them) are not ours or the other
   project's to license. They are not added to the repository and not transcribed.
4. **A hint is not a fact.** A hint says where to look. It enters `docs/format/` only after
   a file confirms it (a corpus deck, the owner's coverage deck, or a deck built for it and
   checked against Keynote's thumbnail), and the entry cites that file and names the project
   the hint came from. Unconfirmed, it stays "inferred".
5. **libetonyek stays a black box** (ADR 0003): output only.
6. Apple's published Keynote Interchange Format (`.keyx`) and the Creator Studio API are a
   separate decision the owner has put off; nothing here covers them.

## Consequences

ADR 0002 stands: the parser is still ours, and the licence stays free. Agents get the list
of open questions and may look for answers in the listed projects. The prior-art list makes
it visible what influenced the code. The risk is that reading others' code shapes ours;
rules 2 and 4 are the guard, and reviews check new format facts for a confirming file.
