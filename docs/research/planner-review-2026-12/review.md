# Design review of the planner (Fable, high, 2026-12-01)

Read at `main` ad89379f and PR #578 at 86dd2989; code and documents only, nothing run. The decisions taken from it are in `plan/issues/` (see `f1-07-planner-v2.md`).


VERDICT. Keep the planner as the admission step. Do not make it the only defence. Change three things before slices 2, 6 and 7: holders per stage with a range; one planning function called again at stage boundaries with measured counts; kernels whose state has a fixed capacity. No memory arbiter.

1. THE MODEL (Q1)
1.1 One mechanism per guarantee.
 - No OOM comes from enforcement, not estimates. DuckDB, Velox, ClickHouse and Spark all enforce at allocation and spill; none trusts a pre-run figure. Neo4j GDS estimates a range and "only blocks executions that are certain to not fit" (its docs). Here the ledger already enforces (ux-contract P-7), and `.stats` is unverified by its own spec (eg-adjacency § 3.3), so the mid-run typed refusal is a first-class path.
 - "Smallest budget named" is exact only when state is a function of counts in the file. GDS gets this by fixed-size arrays per node. Our loose bounds are growable containers: BFS declares 32 bytes a node, 24 of them for `SegVec` doubling (traversal/entry.rs); k-core 36 bytes of doubling vectors. Every node enters one level once, so one n-id array filled by count-then-fill holds all frontiers: about 12 n. That matches the measured 1.9-2.3x. This is my proposal from reading, not a measurement.
 - Sizes known only after reading (Leiden quotients, hub buckets, ingest's distinct ids, SCC pairs) cannot be both safe and tight before the run. Use the same `work(args, counts)` formula again at each stage boundary, with counts measured so far. `Hints` and ingest's "cut" already do this ad hoc; ADR 0032 "What would change our mind" allows it.
1.2 Admission rule I would adopt: high <= budget runs; least > budget is refused before work; in between, run to the first checkpoint (a counting pass with exact holders), then continue or refuse with the exact figure. This is the only way to stop refusing what fits (Leiden 3.95-10x).
1.3 The contract contradicts ADR 0031 today. § 3.5 says every refusal is before any work; ADR 0031 has three mid-run decisions (frontier pass bound, thrash refusal #296, adaptation), and ingest refuses at the cut. Define the checkpoint refusal in ux-contract: typed, exact smallest budget, graph file unchanged.
1.4 No arbiter. One ledger, an atomic grant at admission, and reclaimable holders dropped on demand (DuckDB's eviction of unpinned blocks) are enough for an embedded engine. Velox-style arbitration between queries is over-engineering here.
1.5 Defect in slice 2's rule: M = available - budget (`cache_room`, mod.rs; ADR 0031 step 2). With the new default budget (available - reserve), M is about the reserve, so every cold graph plans streamed and direct by default on a loaded machine. Use M = min(machine available, limit available + cached) - the ledger's use - this plan's peak. Under `MemoryMax` = budget this equals today's `data <= room` rule, so one formula replaces two.
1.6 Allocator, the PR #576 question: neither "pages for everything" nor `mallopt`. Ship one allocator inside both the CLI and the Python extension (Polars does; ADR 0031 already rejects `mallopt` for Python), keep large blocks on pages, and wrap it with a counting layer. Then "allocated - ledger" is a run fact and a test assertion, and the 16 MiB + 2 MiB a thread reserve (P-21: "above 4 threads rests on one host") becomes a checked count. Set thread stack sizes explicitly.

2. THE SLICING (Q2)
2.1 Merge slice 1 as it is; its mechanism is sound. But it puts a flat `holders` list and a closed `kind` enum into the plan schema.
2.2 Add slice 1b before 6 and 7: holders belong to phases, peak = max over phases; a holder is `{least, most|null, elastic}`. This deletes `Holder::dominated`, the fabricated 0-byte holders, `Cost::at_peak`'s branches, and `Unbounded`/`Spillable(most)` as special cases.
2.3 Pull f2-29 into F1, as kernel work (fixed-capacity state), in parallel: it touches kernels and entry.rs, not planner/. Slice 2's regime and thread choice inherit 2-4x errors otherwise; part of the 16-to-1 thread collapse is the overestimate.
2.4 Order: 1, 1b, 4, 2; slice 3 in parallel (io and core); start slice 6's preview now, because it waits on the owner.
2.5 Slice 5 (advice A/B) is I/O-layer work, not planning. Remove the false "warmed ahead" text now and move the A/B out of f1-07.
2.6 Slice 7 is too small. Ingest has a second planner: `ingest/src/build/estimate.rs`, `cli/src/plan.rs` (525 lines, its own `Regime`, hand-written JSON, placeholders `OUTPUT_BYTES_PER_ENTRY = 3`, `MODEL_COMPRESSION_RATIO = 4`). It guards the operation where promise 2 actually broke. Replace slice 7 with: ingest plans through the same stages and holders, basis `sampled`, with the cut as its checkpoint.
2.7 Missing slice: admission in the engine (`Plan::admit(root) -> Grant`). The claim arithmetic lives in `py/src/kernels.rs` (`budget_of`), again in `bench/src/matrix/cell.rs`, and f1-08 will write a third copy.
2.8 Before the formats freeze:
 - slice 4's in-lists criterion has no source today: `in_stats` is `None` when a file has no in-adjacency, and `.stats` holds no in-degree count. Ingest must write the longest in-list and the in-data bytes; that is a byte-level decision.
 - check that a kept result's record can carry declared and measured bytes per holder and the measured counts (levels, communities and quotient entries per level). I did not verify this.
 - the plan and refusal schema (public at 0.1): final holder shape, no closed `kind` enum, a refusal's `when`.

3. WEAK OR OVER-ENGINEERED (Q3)
3.1 `Spillable` has no production user (only test toys), yet `dominated` and the high-end arithmetic exist for it; the two entries that need elasticity (SCC pairs, Leiden quotients) are `Unknown` and `Upper`. Build SCC's spill, or delete the kind until its first user.
3.2 "No code per operation" holds; "no code per representation" does not. `Cost` has fields `raw`, `inn`, `projection`, `building`; `supplies`, `uses` and `Session::drop_for` name each one. A fourth representation (ADR 0032 lists oriented lists, quotients, the flat index) needs edits in five places. Stages fix it. File it as a design defect (CLAUDE.md, "one declaration").
3.3 The smallest budget is the 1-thread plan. A user who types it gets the slowest run. The refusal should offer two lines: the smallest, and the budget for the default threads.
3.4 `planner/tests` is 3,227 lines of mostly hand-written cases; the planner is a pure function, so properties should carry the weight (4.3).
3.5 Constants still in: `RAW_SHARE`, `UNKNOWN_FREE_BUDGET` (slices 2-3 delete them), the reserve terms, ingest's placeholders.

4. HOW TO KNOW IT IS RIGHT (Q4)
4.1 Tightness as a count: per entry, family and thread count, binary-search the true smallest ledger limit B* and record named / B*. Exact holders must give 1. It is load-independent, so CI can hold a ratchet.
4.2 Every upper holder has a witness: an adversarial graph (star, path, clique, bipartite hub on the in-side, many components) where use reaches the bound. A bound with no witness is not known to be tight.
4.3 Property tests on synthetic counts, no graph: monotone at every budget, fits(S) and not fits(S - 1), threads never fall as the budget rises, holders sum to the peak, no saturation at 2^32 nodes and 2^40 entries.
4.4 Fail the k-th reservation, for every k (SQLite's OOM test): a typed refusal, the ledger back at its baseline, the file passing `verify --deep`. This targets the repeated must-fix "reservations not given back".
4.5 Truth from the OS in every matrix cell, ingest at 1, 4 and 16 threads and directed included: cgroup `memory.peak` and `oom_kill = 0` at `MemoryMax` = named budget; a Windows job object with a memory limit, which turns "measured" into "enforced" there; and the counting allocator's untracked peak against the reserve.
4.6 Corrupt `.stats` in the fuzz corpus: lying counts must give a typed refusal, never a kill.
4.7 Two calls in one process at a budget that fits one: one is refused or waits before work; none fails mid-run.
4.8 Mutation audit of `cost.rs` and each `work`: a mutant that drops a term must die on 4.1 or 4.2.
