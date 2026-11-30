---
title: Verification: deep verify measured on Friendster; damage always reported as damage
milestone: F2 · Engine on every machine
labels: type:feature, area:format, P2, risk:low, size:S, lab-evidence
---
**Goal.** `everygraph verify --deep` is measured on a 10^9-edge file, and damage is reported as damage: a damaged section of the newest commit is never reported as older data, and more than one flip per section kind is detected.

**Context**
- Built (PRs #212, #237, #269): `everygraph_format::verify`, `Dictionary::verify`, `everygraph verify FILE [--deep] [--strict] [--json]`; every single-bit flip injected into a test file is detected; `.events` content checks; column layouts, statistics and rows checked against their scope (`crates/everygraph-format/src/columns/check.rs`).
- Not measured: deep verify on a large file. It must be parallel and streaming, usable on files larger than RAM.
- The huge-list guard of the codec (audit D-19) moved to {{#f1-10-defects}}.
- r7 (`docs/research/review-2026-12/r7-trust/synthesis.md` § 6, row #41; CORDS, ganesan-2017-cords; zheng-2013-ssd): damage in a section of the newest commit must be reported as damage, never as "older data"; tests so far flip one bit per kind.

**Design**
- Measure `verify --deep` on Friendster: `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0 /usr/bin/time -v target/release/everygraph verify --deep friendster.eg`. Compare with a plain sequential read of the same file on the same drive (the drive bound, like for like), and record bytes read, peak memory and the ratio (exploratory).
- The damage rule in `docs/spec/eg-container.md` § 7 (reading): a failed check in a section of the newest commit is reported as damage of that section, with the stored results that read it; the reader never falls back silently to an older commit. Tests flip several bits per section kind, and in pairs of sections.

**Acceptance criteria**
- [ ] The Friendster measurement (time against a sequential read, bytes read, peak) in the pull request, exploratory; a gap to the read bound is recorded with its cause
- [ ] The damage rule in the specification; tests per section kind with several flips and with pairs of damaged sections check that `verify --json` reports damage, never older data

**Pointers.** `glab verify` and `glc checksym` in the lab prototypes.
