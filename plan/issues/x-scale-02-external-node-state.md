---
title: Node state on disk for PageRank and WCC when it does not fit the budget
milestone: 0.x · Scale
labels: type:feature, area:engine, P1, risk:high, size:L
---
**Goal.** PageRank and WCC run when the per-node state itself exceeds the budget (for example Software Heritage, about 39 G nodes), with the same bits as in memory, instead of a refusal.

**Context**
- Today the planner refuses when per-node state exceeds the budget (`planner/mod.rs:447-448`, audit C15, r8 L14). Semi-external PageRank keeps about 12–16 B per node: in 128 GB that is about 8 G nodes (arithmetic, REPORT § 6.12).
- The form is decided by {{#rs-04-fully-external-form}} (2-D streaming over a grid artifact, or vertex passing through spill buckets), from r8 E3's pair counts. This issue builds the chosen form.
- State is read in explicit batches, never through mmap (r8 § 2). The same grid artifact serves ids beyond 2^32 ({{#m9-07-u64-ids-server-scale}}).
- D14 requires the in-memory bits: each destination adds its in-neighbours in ascending source order, each term's lane fixed by its position in the list (r8 § 2). The lane rule may change once ({{#m1-08-memory-bandwidth}}, r8 E2); freeze neither layout before it (REPORT § 6.11).

**Design**
- Production practice: GraphChi and GridGraph's grid partitions; Haveliwala's block-based PageRank (r8 § 2).
- A derived grid artifact (sparse cell index) built under the budget; the planner's feasibility step counts the state batches and the artifact; the regime appears in `explain` with its bytes and passes.
- WCC by the form's natural kernel with a unique answer (min-label), PageRank by ordered destination ranges.

**Acceptance criteria**
- [ ] On graphs where both regimes run, the fully external results equal the in-memory results bit for bit at several budgets and thread counts (test on the matrix graphs).
- [ ] A graph whose node state exceeds the budget runs PageRank and WCC under it; peak and bytes read are within the plan (result file).
- [ ] Interleaved A/B against the semi-external regime where both fit, and against the best published fully external system on the same graph where one runs here, recorded.

**Depends on** {{#rs-04-fully-external-form}}, {{#f1-07-planner-v2}}
