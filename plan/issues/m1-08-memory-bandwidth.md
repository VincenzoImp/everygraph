---
title: Past the memory-bandwidth ceiling: roofline first, then partition-centric PageRank with lane bits
milestone: Research
labels: type:experiment, area:engine, P2, risk:high, size:M, lab-evidence
---
**Goal.** Know where PageRank on graphs whose state is far larger than the L3 cache loses its time, and whether a partition-centric layout recovers it with the same bits. The track may end "not worth it".

**Context**
- PageRank per entry costs far more on Friendster than on orkut, whose state fits in L3; about one cache line per entry in pull (REPORT § 4.2). There is no same-host reference for PageRank with state ≫ L3.
- r2's counts expect a partition-centric gain nearer 1.75× than 4× on Friendster against a GAP-class pull (r2 T3; `docs/research/review-2026-12/r2-kernels/counts/png-count.md`; arithmetic, not measured). Beamer et al. (IPDPS'17) report 1.75× on the friends graph and 1.48× on Twitter for propagation blocking (2 × 8-core Ivy Bridge, their machine).
- Bit identity is possible if each entry carries its lane (position mod 4 in the in-list, tail to lane 0) in the derived layout (`docs/research/review-2026-12/r2-kernels/primitives.md` § 3). r8's lane rule for the fully external regime is a second claim on the same bits: freeze neither layout before r8 E2 (REPORT § 6.11; `docs/research/review-2026-12/coherence.md` § 3.11).
- ADR 0013 still waits on an idle scaling curve on Friendster (ADR 0013 l. 54, 60).
- Earlier text claimed a flat curve from 8 threads up; it was read off a screen on a loaded machine and is not a measurement.

**Design.** Production first (REPORT § 6.13 rule): GAP's pull and GPOP/PCPM's partition-centric code are the references read (cards `lakhotia-2018-pcpm`, `lakhotia-2020-gpop`).
1. **r2 P0, roofline, no new code:** DRAM bytes per adjacency entry of the product pull kernel on Friendster at 1, 4, 8, 16 and 32 threads, from the AMD UMC counters where `perf_event_paranoid` allows (else the owner's hands, REPORT § 10 item 8), and the idle scaling curve ADR 0013 needs, in the official window.
2. **r2 P1, only if P0 shows the kernel is bandwidth-bound:** a lab partition-centric PageRank with lane bits, sized by the budget in fixed source chunks so the bits do not depend on the chunk count (primitives.md § 4). Interleaved A/B against the product pull on Friendster and twitter-sym, orkut as control, 16 threads; hashes compared.
3. Kill rule: no gain over the product pull beyond the A/B interval, or no bit identity → the track ends "not worth it", recorded in FINDINGS.

**Acceptance criteria**
- [ ] P0: bytes per entry and the idle scaling curve in a result file; ADR 0013 updated from it
- [ ] P1 (if run): the A/B table with intervals and hashes; a go/no-go in FINDINGS; on go, a strategy slot as r11 A8 describes, through {{#f1-01-engine-registry}}
- [ ] The lane layout is not frozen before r8 E2 reports

**Depends on** {{#f1-01-engine-registry}}
