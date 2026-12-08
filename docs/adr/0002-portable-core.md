# ADR 0002 — A core portable by construction

- **Status:** accepted
- **Decision:** D2 in [DESIGN.md](../DESIGN.md#4-decisions)
- **Date:** 2026-11-25
- **Amended:** 2026-11-30, by the review of 2026-12 (`docs/research/review-2026-12/REPORT.md`
  § 6.5): the segment rule. One segment as large as needed on 64-bit native targets;
  1 GiB segments on wasm32 only. The array type that applies the rule is ADR 0034.

## Context

The same core must run as a native library, out of core on a laptop, and in a browser
tab (D22). Each target removes something the others take for granted: the browser has no
file system, no mmap and no OS threads in the usual sense; out-of-core execution must
re-read its input; wasm32 caps memory.

## Decision

I/O goes through a chunked, positional, re-readable `ByteSource`; builders are two-pass;
allocations are fallible and estimated before they are made; parallelism sits behind a
facade. `everygraph-core` assumes no file system, no mmap and no OS threads.

**The segment rule.** A large array is held in segments whose size depends on the
target, never on the graph:

- on 64-bit native targets, one segment as large as the array needs, limited only by the
  memory budget;
- on wasm32, segments of at most 1 GiB, because wasm32 refuses a single allocation above
  2 GiB and has 4 GiB in total.

Kernels index per-node state directly on 64-bit targets. They never index through a
segment table in a hot loop there. `everygraph_core::MAX_SEGMENT_BYTES` states the rule;
`NodeArray` and the growing `SegVec` apply it, and so do the raw copy's parts and the
buffers a build reads back from a file sink that is not mapped.

**Windows** gets the 64-bit rule. Windows commits memory when it is allocated, not when
a page is first touched, so an allocation beyond the commit charge fails at once. Two
things keep that failure out of a run: an array is reserved whole in the ledger before
it is allocated, so the ledger counts every committed byte first; and the memory probe
reads, on Windows, the commit charge left and the limits of the process's innermost job
object, so the budget stays below what Windows can commit. An array beyond it is
refused by the ledger (`crates/everygraph-io/tests/commit_limit.rs`, on the Windows
runner). A job-wide limit is shared with the job's other processes: what it leaves is
the limit less the job's peak commit, never read high
(`crates/everygraph-io/tests/job_memory_limit.rs`). A limit set only on an outer job is
not read (ADR 0031).

## Evidence

All from the browser experiment (FINDINGS § G; shared machine; sizes and pass/fail, not
timings, carry the argument):
- wasm32 has a 4 GiB linear memory and refuses any single allocation above 2 GiB. With the
  two-pass build, Chromium (16 threads) built and ran PageRank and components on a
  generated graph of 265 M undirected edges (529 M entries); two other Chromium runs in
  the same file failed with `RuntimeError: unreachable`, their input size not recorded
  (`9f0476a5d069:lab/g-wasm/results/ceiling.jsonl`). wasm64 in Node went to 300 M edges (5.5 GB).
- Two-pass ingest halves peak memory on lj in Chromium: wasm memory 850 MB with the
  one-pass text build against 438–505 MB with the two-pass build
  (`9f0476a5d069:lab/g-wasm/results/chromium.jsonl`, `wasm_mem_bytes`, modes `text` and
  `text-2pass`). One graph.
- memory64 is not a way out: PageRank was 3.1× slower in wasm64 than in wasm32 in Node
  with the optimizing tier forced (8.15 vs 2.59 s, lj, 1 thread,
  `9f0476a5d069:lab/g-wasm/results/node.jsonl`), and Safari has no memory64 (FINDINGS § G).
- The constraint list itself is FINDINGS § G "Constraints on the core from day one".

What is not measured: the cost of the `ByteSource` indirection on native kernels. The
prototypes used flat slices. *Segmented arrays, measured 2026-11-25 by #31* (idle,
16 threads, pull PageRank f32 on raw CSR, interleaved in one process;
`bench/results/segvec/20261125T210132Z-14b90a211e8d.jsonl`): `SegVec` with its default
1 GiB segments took 0.97–1.02× the time of `Vec` on lj, orkut and Friendster (14 segments
there); with segments of 2^16 elements, a stand-in for state arrays above one segment,
1.71–1.84× on lj and orkut.

*One segment or 1 GiB segments, measured by the review of 2026-12* (r8 E1, exploratory,
`docs/research/review-2026-12/r8-scale/experiments/e1.md`; 16 threads; synthetic graphs
of 2^29 nodes, `uniform` with 6 random targets per node and `path`; ratios paired by
round, ABBA order):

- PageRank pull, f32: 1 GiB segments ÷ one segment = 1.00× on both graphs. Its random
  reads wait on DRAM, which hides the segment lookup.
- Union–find (pointer chasing through per-node state): 1.47–1.56×. Each hop pays the
  segment lookup on its critical path.
- Memory peaks are equal for both layouts (to 0.0001%).
- The product with one large segment (a lab patch on `main` 8c2e8cdd) runs WCC and
  PageRank (f32 and f64, weighted and not) on a 2^29-node path in memory. Engine peaks
  are within 0.3% of the planner's estimate for PageRank; WCC's estimate is high
  (12.54 GiB estimated, 8.53 GiB used). The same patch removes audit defect D-01: the
  default weighted `pagerank()` on a ring lattice of 8.4 M nodes with more than 2^27
  entries fails on `main` after a plan that fits, and runs with the patch.

Case measured: two lab kernels, two synthetic graphs, this host. Not measured: an R-MAT
graph, sizes between 2^27 and 2^28 nodes, wasm32. Windows: pass/fail only, a job object's
limit refused by the ledger (above).

## Consequences

- `everygraph-core` has no `std::fs`, no mmap and no thread spawning; the I/O layer (#29)
  and the arrays and memory accountant (#31) implement the contract.
- Every builder that could make one large allocation is written in two passes.
- The 2^27-node limit (audit C1) and the limits of the same origin (C2 weights, C21 and
  C22 sibling and raw copies, the raw tier's cap) are gone on 64-bit targets. The
  per-node array type of ADR 0034 applies the rule.
- A growing array that doubles its one segment holds the old and the new range at once.
  Per-node state is sized once, so it does not grow; a growing array reserves both
  ranges in the ledger.
- The planner keeps the wasm32 limit in its feasibility rules: on wasm32 an array still
  needs segments, and an operation whose per-node state or pair weights would need more
  than one segment is refused there with the reason, as are the raw copy and the
  in-lists built in memory beyond one segment.

## What would change our mind

- The validation matrix (ADR 0030) finds a 64-bit platform where one large allocation
  fails while the budget allows it (Windows commit limits, a fragmented address space).
  Then that platform gets the wasm32 rule, by an amendment.
- The browser tier (D22) is dropped, which removes the reason for the 1 GiB segments on
  wasm32.
