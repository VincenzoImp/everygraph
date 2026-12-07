---
title: Ingest ids: compare the dictionary and perfect hash with a sort-based mapping, keep the simpler
milestone: F1 · Foundations
labels: type:experiment, area:ingest, P0, risk:medium, size:L
---
**Goal.** The id mapping of ingest is the simplest code that meets the scale path. Today's dictionary with a minimal perfect hash is compared, like for like, with a mapping by sorting; the simpler one that meets the scale path stays, and the other is deleted.

**The next ingest work, time-boxed.** This issue is P0: {{#f2-12-dictionary-untracked-heap}} (P0) and {{#f2-23-dictionary-read-errors}} wait for its decision, because a fix to a mapping that may be deleted is waste. It is in F1 because {{#m2-33-signed-integer-ids}}, a P0 of F1, depends on it. Its files (`ingest/src/ids/`) do not overlap the planner path, so it runs beside the planner work. Steps 1–3 get one working day of agent time. If the comparison has not decided when the time box ends, today's mapping stays: the cap lift (the refusal above about 67 M non-integer keys, `ids/prefix.rs` and `table.rs`) and the mutation audit of `ids/` go on today's code as one new issue, the dependants above move to it, and the comparison is finished as part of {{#x-scale-01-ingest-at-scale}}.

**Context**
- `crates/everygraph-ingest/src/ids/` holds about 6,400 source lines without its 1,305-line `tests.rs`: `build.rs` 1,483, `dict.rs` 1,316, `kind.rs` 862, `mphf.rs` 653, `scratch.rs` 640, `table.rs` 453, `mod.rs` 364, `dense.rs` 336, `prefix.rs` 211, `hash.rs` 143 (`wc -l` at `45aa0d7c`). REPORT § 6.13 names it as the largest rework candidate in the product.
- ADR 0008 chose typed keys, a rank bitmap for integers and a minimal perfect hash (`ptr_hash`) with an id-ordered key store for other keys. Measured: 500 M 20-byte keys under a 4 GiB budget in 76.4 s, and 3.6 B mappings in 34–37 s, both official (`bench/results/id-dictionary/20261126T042659Z-c0d7f248bb47.jsonl`, `…/20261125T220117Z-c855fdd77cf9.jsonl`; audit `issues.md` § 6, #34).
- The scale path of REPORT § 6.12 needs ingest of 10^11 edges with an external sort and bounded memory. On the scale path disk binds before RAM: today's build writes 25.0–30.7 B of scratch per edge on Friendster (m1-21), so about 2.5–3 TB at 10^11 edges (extrapolation), above a 1–2 TB workstation. So the scale path states a scratch requirement ({{#x-scale-01-ingest-at-scale}}): scratch within about 1–2× the output, with sorted runs written compressed, as webgraph-rs writes its batches (`ParSortPairs`, gap-coded runs). A mapping by sorting distinct keys and joining endpoints to their ranks needs no hash function and no dictionary structure, and it reuses the external sort the build needs anyway (REPORT § 6.13: "compare with a sort-based mapping, as production loaders use").
- The refusal above about 67 M non-integer keys hits the owner's hex-keyed graphs; 38.7 B per node of heap outside the ledger is {{#f2-12-dictionary-untracked-heap}}'s; `ids/` has had no mutation audit, and its in-source `tests.rs` holds 1,293 lines (F0 retrospective, finding 2).
- Dense ids follow graph order: results are ordered and tie-broken by the original keys (`docs/api-sketch.md` § 2.2, § 2.12). A rank in sorted key order gives that order by construction.

**Design.**
1. Read how production loaders map keys to dense ids, with code references: DuckDB (hash aggregate and join with spilling), Kùzu/LadybugDB (`COPY` into a node table), Neo4j's `neo4j-admin import`, Spark/GraphFrames. Write the finding in the pull request: which use sorting, which hashing, and why.
2. Build a sort-based mapping on the product's external sort, as a lab arm or behind a test-only switch: distinct keys sorted, ids = ranks; endpoints mapped by a sort-merge pass in bounded memory.
3. Compare it with today's code, interleaved, same process, same budgets: Friendster-shaped input with 42-byte hex keys and with URL-like keys, 500 M and 3.6 B endpoints, under 4 and 16 GiB (`systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`). Record time ratio with interval, ledger and anonymous peaks, scratch bytes written and read, and source lines of each.
4. Keep the one with fewer lines that meets the scale path: bounded memory at any key count, no allocation above the budget, scratch within the requirement above (or a stated way to meet it with compressed runs), the same ids at any thread count and budget. If both meet it, fewer lines wins unless the other is faster by a recorded margin the pull request explains.
5. Delete the other. Amend ADR 0008 with the measurement (CLAUDE.md § 5).

The type rules of `kind.rs` (integers, hex, strings; `docs/spec/graph-semantics.md` § 2) do not change.

**Result (2026-12-05).** The dictionary stays: the mapping by sorting wrote 82–111 bytes of scratch per edge against the dictionary's 22–58 and took longer in all 16 interleaved pairs (pair ratios 0.36–0.84, wide intervals; the sort arm untuned), and it cannot delete the stored dictionary that the `.eg` file holds (ADR 0008, amendment of 2026-12-05). The 1 GiB caps of `prefix.rs` and `table.rs` follow the segment rule. The mutation audit of `ids/` (1,874 mutants) moves to {{#f1-30-ids-mutation-audit}}; the per-worker tables' scratch (21–28 run records per distinct key) goes to {{#x-scale-01-ingest-at-scale}}.

**Acceptance criteria**
- [x] The production-loader reading, with code references, in the pull request
- [x] The comparison table (time ratio with interval, peaks, scratch bytes, lines), exploratory, from interleaved runs; the commands in the pull request
- [x] The kept mapping gives byte-identical `.eg` files on the oracle corpus to today's (same ids), at 1 and 16 threads and two budgets
- [x] The other mapping is deleted; source lines of `ids/` before and after
- [x] ADR 0008 amended with the result
- [x] The fault-injection sweep of the dictionary build ({{#m2-29-fault-injection-io}}) still covers the kept code
- [x] Scratch bytes per edge of each arm stated against the scale path's requirement
- [x] The kept mapping builds above 2^26 keys: the prefix index of `ids/` still refuses above about 67 M keys (`MAX_ALLOCATION_BYTES` in `ingest/src/ids/prefix.rs` and `table.rs`, found by PR #551); a test ingests more keys than that limit allowed, under the counting allocator.
- A mutation audit of the kept `ids/` code: moved to {{#f1-30-ids-mutation-audit}}
