---
title: Past the memory-bandwidth ceiling: roofline first, then partition-centric PageRank with lane bits
milestone: Research
labels: type:experiment, area:engine, P2, risk:high, size:M, lab-evidence, later
---
**Goal.** Know where PageRank on graphs whose state is far larger than the L3 cache loses its time, and whether a partition-centric layout recovers it with the same bits. The track may end "not worth it".

**Context**
- PageRank per entry costs far more on Friendster than on orkut, whose state fits in L3; about one cache line per entry in pull (REPORT § 4.2). There is no same-host reference for PageRank with state ≫ L3.
- r2's counts expect a partition-centric gain nearer 1.75× than 4× on Friendster against a GAP-class pull (r2 T3; `docs/research/review-2026-12/r2-kernels/counts/png-count.md`; arithmetic, not measured). Beamer et al. (IPDPS'17) report 1.75× on the friends graph and 1.48× on Twitter for propagation blocking (2 × 8-core Ivy Bridge, their machine).
- Bit identity is possible if each entry carries its lane (position mod 4 in the in-list, tail to lane 0) in the derived layout (`docs/research/review-2026-12/r2-kernels/primitives.md` § 3). r8's lane rule for the fully external regime is a second claim on the same bits: freeze neither layout before r8 E2 (REPORT § 6.11; `docs/research/review-2026-12/coherence.md` § 3.11).
- D14 pins the order of additions per destination, which blocks propagation blocking and partition-centric PageRank unless the order is kept by lanes. A sum that does not depend on the order removes the constraint: ADR 0014 ("Float scans: order-free sums first") asks that fixed-point integer accumulation be evaluated before any lane layout is fixed, as Leiden's weights already are (#58) and as decomposition-invariant sums are in climate models (Hallberg–Adcroft 2014).
- ADR 0013 still waits on an idle scaling curve on Friendster (ADR 0013, "Evidence" and "Consequences").
- Earlier text claimed a flat curve from 8 threads up; it was read off a screen on a loaded machine and is not a measurement.

**Design.** Production first (REPORT § 6.13 rule): GAP's pull and GPOP/PCPM's partition-centric code are the references read (cards `lakhotia-2018-pcpm`, `lakhotia-2020-gpop`).
1. **r2 P0, roofline, no new code:** DRAM bytes per adjacency entry of the product pull kernel on Friendster at 1, 4, 8, 16 and 32 threads, from the AMD UMC counters where `perf_event_paranoid` allows (else the owner's hands, REPORT § 10 item 8), and the idle scaling curve ADR 0013 needs, in the official window.
2. **Order-free sums first:** in the product pull kernel, each contribution converted once to a scaled integer (i128 or two i64 limbs, the scale fixed from the graph's degree range and the iteration's mass) and summed exactly. Interleaved A/B against today's pull on orkut, Friendster and twitter-sym at 16 threads, hashes against today's and across thread counts, and the error against an f64 reference. If it costs no more than the A/B interval, it becomes the rule (ADR 0014 amendment) and the lane bits below are not needed.
3. **r2 P1, only if P0 shows the kernel is bandwidth-bound:** a lab partition-centric PageRank, with order-free sums if step 2 adopted them, else with lane bits, sized by the budget in fixed source chunks so the bits do not depend on the chunk count (primitives.md § 4). Interleaved A/B against the product pull on Friendster and twitter-sym, orkut as control, 16 threads; hashes compared.
4. Kill rule: no gain over the product pull beyond the A/B interval, or no bit identity → the track ends "not worth it", recorded in FINDINGS.

**Acceptance criteria**
- [ ] P0: bytes per entry and the idle scaling curve in a result file; ADR 0013 updated from it
- [ ] P1 (if run): the A/B table with intervals and hashes; a go/no-go in FINDINGS; on go, a strategy slot as r11 A8 describes, through {{#f1-01-engine-registry}}
- [ ] Step 2's A/B table with intervals, hashes and errors; the decision written in ADR 0014
- [ ] No lane layout is fixed before step 2 and r8 E2 report

**Depends on** {{#f1-01-engine-registry}}
