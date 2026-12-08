---
title: Adaptation at pass boundaries: the resident share and the raw copy from rates measured in the run
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:high, size:M
---
**Goal.** After the first streamed pass, the executor decides from the rates it measured how much of the data to keep resident for later passes, and whether to build a raw copy. The default fills the leftover budget; the measured rates hold residency back only when they show with margin that it gains nothing. "Always fill" and "never" are forced baselines in the validation matrix, and the rule that loses to always-fill is deleted. Every switch happens at a pass boundary, never changes bits and is a run fact.

**Context**
- ADR 0031, step 3, and ADR 0011 ("Streamed") hold the design. The decision was part of {{#f1-07-planner-v2}} and is split out so that planner v2 waits only for the registry and the sealed source.
- The model: time per pass ≈ max(C, (1 − f)·S/B), so `f* = max(0, 1 − C·B/S)`; C is the compute time of a pass, B the read rate, S the bytes of the data part (`docs/research/review-2026-12/r1-ooc/synthesis.md` § 2.3). It holds on sk-2005 and europe-osm at five machine shapes, within 0.03 where the drive dominates and 0.14 at the knee (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 2, exploratory).
- The regret is asymmetric (G1 § 2): too little residency costs up to T(0)/ram = 142 on a 150 MB/s drive; too much costs memory the user already granted. Components fall from 3.40× to 1.44× of in RAM from none to all resident; PageRank gains nothing (f* = 0, 3.5% between the ends) (r11 E2, `…/experiments/e2.md`).
- A resident share exists only with direct reads. With buffered reads it would hold the bytes the page cache already holds, and on macOS and Windows, which stream buffered, B cannot be measured apart from the page cache (runner probe, `…/experiments/runner-probe.md`).
- Near the M boundary the map can beat a direct stream: europe-osm PageRank at a 1.85 GB budget (S > M, so the plan streams direct) ran mapped in 0.72× [0.64, 1.34] of the direct stream's kernel time and read 30% fewer bytes (2.94 against 4.22 GB; 3 rounds, cold, 16 threads, load average 146–163, exploratory, PR #625). M subtracts the plan's peak, an upper bound, so the map keeps part of the data part cached: the resident share's case, not a change of the regime rule.
- Production practice: Spark's adaptive execution re-plans at stage boundaries from statistics measured at run time, with guards: switch only at no-loss points, a bounded number of switches (r11 T12, POP).
- Owners around this issue: the measurement of B, C and S, {{#f1-06-measured-rates}}; the mechanism that keeps records resident, {{#f2-01-read-mode-residency}}; the reclaimable kind, {{#f1-13-ledger-reclaim}}; counted passes left, {{#f2-11-pass-counts}}; the run facts, {{#f1-02-result-model}}.

**Design**
- After the first streamed pass with direct reads, and when the entry has passes left: the resident share is the leftover budget, up to the data part, unless C·B/S exceeds 1 by more than the spread of the measurement over the pass's blocks; then it is 0. Between the two, `f*` gives the share. The resident share is a reclaimable holder ({{#f1-13-ledger-reclaim}}).
- The raw copy: built at a pass boundary only when the measured decode time of the passes left exceeds the measured cost of one decode and the copy fits the leftover budget after the resident share. Also reclaimable.
- Guards: a switch only at a pass boundary; at most one change of the resident share and one raw-copy decision per run; never a change of bits (D14). Each change is a run fact (pass, what changed, the rates that decided).
- `Force`: `residency=fill|never|<bytes>` as an expert override, shown by `explain`; the validation matrix runs the two baselines through it in every streamed cell ({{#f1-09-validation-matrix}}).
- If the matrix shows that the f* rule does not beat always-fill in time, the rule is deleted and the policy is always-fill (ADR 0031, "What would change our mind").

**Acceptance criteria**
- [ ] Streamed plans with large regret in the matrix are explained or fixed: web-google WCC on one thread at 2.02× the mapped plan (PR #522, exploratory).
- [ ] With forced rates, a test shows the share at the leftover budget when C·B/S ≤ 1, at 0 when it is above 1 by more than the spread, and f* between; no resident share with buffered reads
- [ ] Adaptation never changes bits: the determinism grid forces every switch at every pass boundary and compares hashes
- [ ] A run that adapted has the change in its stored run facts and in `explain` after the run (a test forces one)
- [ ] The raw copy is built only when the measured decode time of the passes left exceeds one decode; a forced shrink of it at a later boundary leaves the hashes unchanged (a test)
- [ ] The matrix's streamed cells record regret of the chosen share against "always fill" and "never" ({{#f1-09-validation-matrix}}); the result is written in ADR 0031: the f* rule stays, with its evidence, or it is deleted
- [ ] A recorded interleaved comparison on Linux, Friendster under 8 GiB and one web and one road graph of the matrix, PageRank and components: the chosen share, always-fill, never and in RAM; time, bytes read, user and system CPU (exploratory; it also records {{#f2-01-read-mode-residency}}'s arms)
- [ ] Tier-2 review (planner, memory accounting)

**Design reference.** `docs/ux-contract.md` § 3.3 (changes at pass boundaries in `measured.changes`) and `docs/api-sketch.md` § 3.9 (`Plan`); the `design/DECISIONS.md` row of 2026-11-30 ("the resident share" in the plan).

**Depends on** {{#f1-07-planner-v2}}, {{#f1-06-measured-rates}}, {{#f1-13-ledger-reclaim}}, {{#f2-01-read-mode-residency}}, {{#f2-11-pass-counts}}
