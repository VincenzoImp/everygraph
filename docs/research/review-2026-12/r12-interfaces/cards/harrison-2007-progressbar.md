---
id: harrison-2007-progressbar
title: "Rethinking the Progress Bar"
authors: Chris Harrison, Brian Amento, Stacey Kuznetsov, Robert Bell
year: 2007
venue: UIST 2007, 115-118
doi: 10.1145/1294211.1294231
fulltext: https://www.chrisharrison.net/projects/progressbars/ProgBarHarrison.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2007-harrison-progressbar.pdf sha256:2967eba85a8306b73b403a2ddd96ade16518285ddb6fcd7f3e57a8985bcb30e6
read: full
read_parts: [all sections, Tables 1-2, Fig. 3-4]
retrieved: 2026-11-30
area: r12-interfaces
record: DOI from the publisher page as cited by the author's site; confirm in references.bib
cites: []
cited_by: []
---
**Problem and contract.** How does the shape of a progress bar's motion change how long
the wait feels? Nine progress functions of equal duration (linear, accelerating,
decelerating, early and late pauses, wavy, stepped) compared in pairs.

**Results, with their conditions.** 22 participants from two research labs, 990 paired
comparisons of bars of equal length. The first bar shown was preferred more often (38%
vs 26%). Functions clustered in three significant groups: bars with pauses near the
end were perceived as slower than linear; accelerating bars as faster (peak-and-end
effect). Each bar lasted 5.5 s; lab setting.

**Limits.** Seconds-long waits, not minutes; perception, not trust or decisions.

**Takeaways for Everygraph.**
- Everygraph's contract favours honest progress (ux-contract § 4.4 "What a running line
  may claim"; per-phase estimates worded "about … left"). Harrison's tricks (accelerating
  bars) would mislead and should not be used.
- The useful lesson is the end pause: a bar that sits still near the end feels slowest.
  The last phases of a long job (`checking`, the durable rename of a large file, `fsync`)
  must keep emitting progress, not freeze at 100%. Where: ux-contract § 4.1 phases;
  m8-12 tests. Cost: progress events in finalization. Test: a golden transcript where the
  last phase reports bytes made durable.

**Safe claims and do-not-claim.** Safe: "progress bars that pause near the end are
perceived as slower (n = 22)". Do not apply the result to multi-minute jobs as fact.

**Citation leads.** Myers 1985 (percent-done indicators); Harrison et al. CHI 2010
(faster progress bars); Kahneman's peak-end rule.

**Decision proposed.** adopt (no frozen final phase; no perceptual tricks).
