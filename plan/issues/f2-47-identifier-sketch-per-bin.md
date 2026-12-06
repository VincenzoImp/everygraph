---
title: The identifiers checkpoint names a budget close to the true need for rare long identifiers
milestone: F2 · Engine on every machine
labels: type:feature, area:ingest, P1, risk:medium, size:M
---
**Goal.** At the ingest's identifiers checkpoint, the budget named for an input with a few long identifiers is close to what the dictionary needs, not several times it.

**Context.** The identifiers checkpoint ({{#f1-39-ingest-holds-what-it-plans}}, PR #744) counts the distinct identifiers with one k-minimum-values sketch (4,096 smallest hashes, with their lengths) and bounds each length bin from what it kept. A bin with few kept keys gets a wide bound, so a rare class of long identifiers is counted far above its size: with 1 in 700 identifiers of 60,000 bytes the named budget is +83 % read twice and +315 % read 16 times over the exact plan (131 MB and 268 MB named against about 58 MB needed); a class at 1.5 % of the identifiers holding most bytes is still counted 1.86–1.97 times. Keys of ordinary lengths pay about +5 % at the median. The review of round 3 found the trigger is any length bin with fewer than about 200 keys kept. The budget named works (a typed refusal, then a build that completes), so this is cost, not correctness.

**Design.** A sketch per length bin (about 72 KiB per worker, proposed in PR #744), or a second pass over the long keys only, so each bin's bound rests on enough kept keys; the plan stays monotone in its inputs and in room.

**Acceptance criteria**
- [ ] On the rare-long families of PR #744's tests (1 in 100 to 1 in 20,000 identifiers of 300 B to 65,536 B, read 2 to 16 times), the budget named at the identifiers checkpoint is within a small stated factor of the smallest budget that completes (a table in the PR)
- [ ] The honest-input tests of PR #744 still complete at the first budget named, with no replan
- [ ] The memory per worker for the sketch is reserved and its cost in the plan stated

**Depends on** {{#f1-39-ingest-holds-what-it-plans}}
