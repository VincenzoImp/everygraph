---
title: Deterministic Leiden schedule chosen by r3 E1, built and made the only one
milestone: F3 · Communities and hierarchy
labels: type:feature, area:community, P0, risk:high, size:L
---
**Goal.** Deterministic Leiden uses one schedule of sub-rounds that reads the store about once per sweep out of core, keeps the quality of today's rule, and stays a fixed function of the graph, the seed and the level (D14). The choice between the candidate schedules is made from the r3 E1 measurement, not assumed.

**Context.**
- Today's rule: at level 0, local moving draws a sub-round per group of 16 consecutive ranked nodes and refinement draws one per node; the count is `clamp(next_pow2(m / 65,536), 4, 1,024)` (`crates/everygraph-community/src/level.rs` l. 89 `ROUND_SHIFT`, l. 584). A 4 KiB frame of Friendster holds about 26 nodes' lists, so refinement scatters each frame over about 26 sub-rounds (`docs/research/review-2026-12/r3-communities/synthesis.md` § 1.1).
- Effect out of core: the product's deterministic Leiden read 305–331 GB at 8 GiB on Friendster, against 263 GB for `MADV_RANDOM` (ADR 0029); about 70% of the level-0 bytes come from per-node refinement draws (r3 T1; confirmed by `coherence.md` § 2.2 row 14 for one graph, one budget and one cache size).
- Quality risk of today's rule: groups of 16 already make 48% of roadNet-CA's edges decide together (r3 T3, `r3-communities/data/locality.jsonl`).
- The options are in `r3-communities/synthesis.md` § 2: **A** block-granular draws; **B** block-sequential inside a block, synchronous across blocks, with a per-block overlay and a commutative commit; **D** pLeidenR refinement (no sub-rounds); **E** a seeded relabelled working copy (escape hatch); C and F are not pursued. A block is a run of consecutive nodes holding about E adjacency entries, from the prefix sums of degrees; a hub larger than E is a block alone. Every source and codec then gives the same blocks.
- Option B has no published source; only E1 can support it (`coherence.md` § 2.2 row 18, § 6). The closest production practice: Mt-KaHyPar's deterministic mode splits work into fixed chunks (`parallel::chunking`) and draws per element from 256 fixed chunks (gottesburen-2022-detmtkahypar § 2); Akhremtsev's semi-external label propagation decides a disk block against the state at the block's start and applies its moves at the block's end (akhremtsev-2014-semiexternal § 4.1).
- The cost of determinism is in the parallel execution, not in locality: 2.4–3.0× async at 16 threads, 0.95–1.24× at one thread (`lab/m1-04-det-leiden-scaling/README.md`, exploratory). Fewer sub-rounds raised the work 1.4–2.3× there. Like for like, deterministic clustering elsewhere costs 1.16–1.24× (krause-2025-detjet § 7.2; r3 § 2.5). So E1 also profiles the phases and tests swap prevention.

**Decision step (first; no code before it).** r3 E1 runs in Batch C of the review ({{#rs-06-review-batch-c}}; `r3-communities/synthesis.md` § 5, row E1): E-entry blocks with E ∈ {2^10, 2^12, 2^14}, options A and B, with and without swap prevention (krause-2025-detjet § 6), on lj, orkut, roadNet-CA, web-google and twitter-sym; 7 seeds; 1 and 3 iterations; 16 threads; Q, sweeps, capped levels, refined community count, the hash at 1, 4 and 16 threads; and a phase profile (decide, barrier wait, commit per sub-round) of today's rule against the fast mode. Its write-up is `docs/research/review-2026-12/r3-communities/experiments/e1.md`, summarised in REPORT § 5.2.
1. Read the write-up. Apply E1's own rule: adopt B if its Q is within the seed spread of today's rule on every graph (and better on roadNet-CA); abandon B if it is below the spread on two graphs.
2. If B is abandoned: take A if its Q is within the spread and B's overlay was the cost; else measure D for refinement (r3 E4: a lab prototype on lj and orkut, Q within the seed spread of greedy refinement); else keep today's rule for in-RAM levels and rely on option E out of core ({{#m4-04-ooc-leiden}}).
3. Swap prevention stays only if E1 shows it raises Q or lowers sweeps.
4. E is a constant. Accept it only where Q and sweeps are flat across the E1 graphs and the families of the validation matrix ({{#m1-10-graph-families}}); otherwise derive it from counts (REPORT § 8.1).
5. Record the choice, with the E1 table, in an amendment of ADR 0015 (visiting order and schedule) and judge ADR 0014's trigger from E1's phase profile (REPORT § 6.11; `coherence.md` § 3.2). Do not cite the "64–128 against 1–16 sub-rounds" argument (r3 § 2.5).
6. If no schedule keeps one hash in RAM and out of core, the narrowing ladder of ADR 0014 applies: identity across budgets and storage tiers yields first, identity across threads and platforms stays. The schedule chosen here keeps the second rung in any case.
7. Float accumulation in the schedule (modularity gains, volumes) stays order-free: integer sums of the fixed-point weights of {{#m4-02-weights-resolution}}, never a float sum whose order the schedule would have to pin (ADR 0014, "Float scans: order-free sums first").

If E1 is not written when this issue starts, the issue waits for it: nothing below depends on a guess.

**Design (for B, the recommended option; adapt to the decision).**
- Blocks from the prefix sums of degrees at each level, a hub alone in its block. The schedule depends on the graph, the seed and the level only; never on the budget, the thread count or the encoding.
- Inside a block one worker visits the nodes in the seeded order and applies its moves at once to a block-local overlay (node → community, community → volume delta); other blocks of the sub-round see the frozen state; overlays commit at the sub-round end with integer adds (the i64 fixed-point sums of {{#m4-02-weights-resolution}}).
- The same schedule for local moving and refinement, at every level read through a source (in RAM and streamed), so in-RAM and out-of-core runs give the same bits.
- Keep the schedule inside the community crate. It becomes a shared primitive (REPORT § 6.4: "a schedule of blocks, a frozen state, a per-block overlay and a commutative commit") only when a second user lands, as the primitives rule says.
- The variants the decision drops (today's per-node refinement draws, the group-of-16 rule, A or B, whichever loses) are deleted, with their tests moved to the remaining schedule. Hashes change once; the change is recorded in the ADR amendment.

**Acceptance criteria**
- [x] The decision is written in the ADR 0015 amendment with E1's table and the rule applied; ADR 0014's trigger is judged there.
- [x] One hash per graph and seed at 1, 4 and 16 threads, on the raw, mapped and streamed sources, and at two budgets (determinism grid, {{#m3-11-determinism-ci}}).
- [x] Out-of-core bytes per level-0 sweep on Friendster at one budget below the in-RAM need, counted, against the model (about one store per sweep for A and B) and against today's 305–331 GB at 8 GiB (ADR 0029). Counts are load-independent; the run is under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0` with the limit stated. Outcome: local moving reads 1.04 stores per sweep; refinement keeps its draw per node (option D unmeasured) and its bytes move to {{#m4-04-ooc-leiden}}, with r3 E4 in {{#rs-01-io-aware-leiden}}. — local moving done; refinement moved to {{#m4-04-ooc-leiden}} (audit of 2026-12-07)
- [x] Q per graph and seed on the E1 graphs, compared with today's rule and with the fast mode, recorded in FINDINGS (deterministic metric).
- [x] No other deterministic schedule remains in the code (`rg` for the old sub-round rule); the oracle and metamorphic tests of Leiden pass on the one schedule.

**Depends on** {{#m1-10-graph-families}}, {{#rs-06-review-batch-c}} (the r3 E1 write-up, `docs/research/review-2026-12/r3-communities/experiments/e1.md`)
