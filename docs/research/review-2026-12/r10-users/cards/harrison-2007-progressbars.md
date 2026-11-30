---
id: harrison-2007-progressbars
title: Rethinking the progress bar
authors: Chris Harrison, Brian Amento, Stacey Kuznetsov, Robert Bell
year: 2007
venue: UIST 2007
doi: 10.1145/1294211.1294231
record: crossref:10.1145/1294211.1294231
fulltext: https://www.chrisharrison.net/projects/progressbars/ProgBarHarrison.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2007-harrison-progressbar.pdf sha256:2967eba85a8306b73b403a2ddd96ade16518285ddb6fcd7f3e57a8985bcb30e6
read: full
read_parts: [whole paper (4 pages), Table 2, Fig. 3]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**What it is.** 22 participants compared pairs of 5-second progress bars of equal duration
but different progress functions (linear, accelerating, decelerating, with pauses), 990
paired comparisons. Bars with pauses were perceived as slower; accelerating progress was
perceived as faster; and participants tended to prefer whichever bar they saw first (38% vs
26%, 36% no preference). The authors suggest shaping progress (and ordering phases) so
that a process looks faster.

**Limits.** 5-second synthetic bars, no real task, no cost of being misled.

**Takeaways for Everygraph.** The suggestion to *shape* progress to look faster conflicts
with `docs/ux-contract.md` § 4.4 (G-5 to G-9: the percentage is the true done/total, the
time left comes from the observed rate, no time left during convergence). Keep the
contract: honesty is a product promise. What can be used honestly: pauses are what feel
slow, so a phase whose count does not move (a long sort, a sync) should still show that
work goes on (the rate, or a pass counter), which § 4.4 already allows. No change proposed.

**Safe claims and do-not-claim.** Safe: "pauses make a progress bar feel slower (Harrison
et al. 2007)". Do not use it to justify non-linear or invented progress.

**Citation leads.** Myers 1985 (percent-done indicators); Harrison et al. 2010 "Faster
progress bars".

**Decision proposed.** reject the manipulation; monitor.
