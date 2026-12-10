# Later

Polish (test power, comments, a speed idea) and ideas that no open issue takes (CLAUDE.md
§ 2). One line each: the idea, its area, its source (a pull request, an issue, a review or
a document). A bug never goes here, nor a finding that a milestone's exit needs. A milestone's close reads this file when it writes the next
wave, and moves each line it takes into an issue.

| Idea | Area | Source |
|---|---|---|
- A wider x86 decoder (AVX2) for the adjacency codec: SSSE3 only today; `docs/research/sota-storage.md` challenge 10 calls it unexplored (from m2-03).
- A `Held` whose representation is degrees, events or a property panics in `represent::built` from the planner's keep-or-drop loop; sessions hold only raw lists, in-lists and projections today (from the review of PR #809).
- A benchmark repository apart from this one, once the product is settled: every operation on every graph, machine and budget, the timing grids, the comparisons with the best known implementations and their plots; this repository keeps the targeted checks of the guarantees (owner, 2026-12-08).
- `STATS_HEAP_BYTES` (format `stats.rs`) is 3,728 B above the real peak of the statistics (it sizes a partial count by `FIXED`, 640 B, not `size_of::<DegreeProfile>()`, 592 B): tighten it to the peak the test of PR #820 models, so that a test at the edge kills a smaller cut. A fixed size below 1 MiB, so not a finding (ADR 0035, decision 1); area format (from f2-13).
- A thrashing mapped run changes to the direct stream at a pass boundary, in place of the refusal of m3-30: only if the matrix records runs that the refusal stops and that the change would have finished (ADR 0035, "What would change our mind"); area engine (from m3-30).
- The mutants of the macOS and Windows code of `everygraph-io` (94 of its survivors on Linux are code of other platforms), run on the hosted runners of those systems (the io mutant audit, PR #850).
- Reserve before taking a lock, or release the GIL, where a caller holds its own lock across a root's `try_reserve`: ingest `dense.rs`, `collect.rs`, `rows.rs`, Python's `graph.rs` and `table.rs`, the CLI's stdout lock; only a delay of other threads, no deadlock (the audit of PR #882).
- One `lock<T>(&Mutex<T>)` helper for everygraph-ingest instead of three copies (`ids/build/mod.rs`, `ids/dense.rs`, `build/rows.rs`) (the review of PR #897).
- Upstream in ruzstd (KillingSpark/zstd-rs): stop each Huffman stream at its share of the regenerated size and an FSE description's zero runs at max_symbol + 1, as libzstd does; then the shared decoder bound drops its ~3 MiB term for damaged literals. A pull request from the owner's account (PR #905's lane).
- A power-cut test of `persist`'s directory sync (dm-flakey or a VM) and `reopen_direct` on a disk file system that refuses O_DIRECT: both need root, which the development host lacks (the review of PR #912).
- The graph file's index and `Counts` carry the number of reciprocated arcs (or the projection's entries), so the triangles entry on a directed graph and the projection's cost are tight, not up to 2× the use (PR #918's lane)
- Test power of PRs #922 and #923 (polish after the product works): a column whose footer is damaged past `expect`'s first 64 KiB chunk is refused by a test; `ColumnLayout::read_bytes`' doc states the real peaks (about 3.2·len in parse, 3.8·len in an unmapped identity open) with an unmapped one-row-batch case that fails at 3×; a `Layout` test fails without `scatter_rest` in the cut; a counted test fails without `fill.rs`' "scatter table" reservation
- The determinism suite's polish (the review of PR #924): the large tests take another turn of `grid` so their streams meet 8 or 32 threads and the large chunking; `oracle.yml`'s cache saves on `dev` only; `threads-required` covers `directed_kernels_give_the_same_bits_everywhere`; the coverage test checks calls, not operations; a `same` failure names only the labels that differ
- The slab heap's speed (PR #930): a paired A/B of build time against glibc on an idle host, `KEPT` at 1, 2 and 8 MiB, 16 and 32 threads
- `plan/publish.py` validates each label description against GitHub's 100 characters before it sends (a 122-character one failed the publish of 2026-12-09)
- `components::WccOptions::sample` is used by no product path and by no memory test since PR #938, only by kernel tests: delete it, or give it a caller
- The read-mode determinism corpus has unit weights, so `weight=edges` hashes equal `pairs` on all 12 graphs; wide weights only in the large-graph suite (the review of PR #938)
- `tools/gate.sh merge` runs the whole workspace's tests on a batch that changes only documents and the plan (PR #939, 2026-12-09: 1,421 tests for 42 plan and preview files); the plan and document checks alone would decide it
- No test runs a stream on more than one thread at its named budget and checks the ledger: counting `readers` as 1 is caught only by goldens and default-budget tests (the review of PR #948)
- The page cache's index may be capped by the control group's memory (the shadow-node shrinker): a cold map read and a cold build at file-to-limit ratios of 16, 50 and 200 on two kernels would show it; if it holds, the index term becomes a share of the budget and decision 7's coupling of the read mode goes (Fable's evaluation of 2026-12-10; only when a user runs files far larger than the budget)
- The writeback test of `written.rs` (PR #930) waits for its hook with no bound: a `settle` without `checked` hangs until nextest's slow-timeout instead of failing in seconds; bound the loop (the review of PR #930)
- `memtest/src/ops.rs` `ops()`'s doc says the command line never chooses the in-memory regime for a graph file, but `planner::choose::regime` picks it when the data fits the page-cache room: reword or test it; `represent`'s `the_in_lists_build_reserves_its_counted_peak` cannot see the batch's reservation on its graph (a dense graph where the block decides the peak); the first value of `buffered = held()` in `cgroup.rs` is unread (the review of PR #938)
