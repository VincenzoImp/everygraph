# ADR 0012 — One edge-map framework

- **Status:** accepted
- **Decision:** D12 in [DESIGN.md](../DESIGN.md#4-decisions)
- **Date:** 2026-11-25
- **Amended:** 2026-11-30, by the review of 2026-12 (`docs/research/review-2026-12/REPORT.md`
  § 6.3–6.6, § 6.13): a sealed `Source` with three implementations, shared primitives,
  and operations wired through the registry of ADR 0032.

## Context

Each kernel must run over in-memory slices, mmap, sequential streams (ADR 0011),
compressed blocks (ADR 0004) and in WebAssembly (ADR 0002). Writing each kernel once per
source multiplies code and the chance that results differ between regimes (ADR 0014).

## Decision

One edge-map framework: each kernel body is written once and runs over every source,
called as many short calls so WebAssembly engines optimize it.

**The `Source` trait is sealed**, and every method beyond the core ones has a default.
A source outside the framework cannot implement it, so a new method does not touch every
implementation (adding one touched six). There are three sources: the **compressed**
source, with a read mode (mapped, streamed buffered, streamed direct) and a resident
share (ADR 0011); the **raw** source, a decode cache built under the budget (ADR 0004);
and the **view** (ADR 0010). The flat index, the raw tier, the in-lists, the undirected
projection and the oriented lists are derived representations, each built by a registry
entry with counted work, under the budget (ADR 0032).

**Kernels are written on shared primitives**, each added when its second user needs it,
in this order (r2):
1. one per-node array type (ADR 0034);
2. a frontier layer, with a direction switch only for kernels with a unique answer
   (ADR 0014's kernel classes); out of core it reads the lists of active nodes, sparse
   or dense per level by bytes (ADR 0011);
3. bucketing: nodes kept in buckets by an integer priority, the lowest bucket processed
   next (GBBS's Julienne), whose two users are k-core's peeling and SSSP's buckets;
4. edge-balanced splitting of hub lists, public to every kernel;
5. a deterministic group-by;
6. sorted-list intersection;
7. kernel bodies that return a result instead of writing through captured state.

**Operations are wired once**, by a registry entry beside the kernel (ADR 0032). No
operation adds an arm to a central `match`.

## Evidence

- **Same body, two sources — but copied, not shared**: in the prototype the per-vertex
  loop of in-RAM PageRank (`79446ebc88b2:lab/b1-core/crates/glab-core/src/kernels.rs`, `pagerank`) and
  of semi-external PageRank (`79446ebc88b2:lab/b1-core/crates/glab-core/src/extmem.rs`,
  `pagerank_semiext`) is the same code, the second receiving each chunk's targets from a
  stream. No framework was built. Components used two different algorithms (Afforest in
  RAM, streaming union-find out of core), so for them "one body" was not shown.
- **WebAssembly tiering** (FINDINGS § G; shared; lj, PageRank 20 iterations, 1 thread,
  one long call; `9f0476a5d069:lab/g-wasm/results/chromium.jsonl`): 25.3 s with Chromium's defaults
  against 5.5 s with the optimizing tier forced (`--no-liftoff`) — 4.6×. 25.3 s against
  native single-threaded 2.81 s
  (`9f0476a5d069:lab/g-wasm/results/native.jsonl`) is 9.0×, but that mixes tiering with wasm-vs-native.
- Not measured: the overhead of a generic framework over hand-written kernels; compressed
  blocks as a source.

- **Before the review of 2026-12** (`docs/research/review-2026-12/r11-architecture/synthesis.md`
  § 3.1, code read at 8c2e8cdd): six `Source` implementations; the trait public and
  `unsafe`; the frontier loop written four times; `push_with` private to its crate;
  union–find's `unite` copied; one operation spread over 8 files. GBBS's BFS is about 40
  lines because its `edgeMap` owns these idioms; a registry shortens the wiring, and only
  primitives shorten the kernels (r2, r11 T6).

## Consequences

- The framework (#44) runs PageRank, WCC and BFS written once, byte-identical over every
  source, compiled to wasm32 with native-identical output. Its cost against the
  `79446ebc88b2:lab/b1-core` kernels is in "Measured" below. A kernel is compared with the best known
  implementation, not with our lab (`CONTRIBUTING.md`, "A kernel or a format is done only
  with").
- The F0 rework (`docs/research/review-2026-12/REPORT.md` § 6.13) seals the trait,
  reduces the sources to three, and replaces the four frontier loops with the frontier
  primitive.
- Kernels that need a different algorithm per regime (components) declare their variants
  to the planner, which may switch only between variants that give the identical result
  (ADR 0014).

## What would change our mind

- A kernel written on the framework stays slower than a hand-written kernel of the best
  known implementation, like for like, and the cause is the framework: then that kernel
  gets a body of its own, behind the same registry entry.
- More than half of the core kernels need regime-specific algorithms, so that the
  framework saves little.

## Measured

The framework's cost against the lab on orkut, raw source, 16 threads: PageRank `pr32`
1.10× and `pr64` 1.09×; WCC 1.05×; BFS 0.93× (official, medians of 3,
`bench/results/edge-map/20261127T062155Z-3b3befb5cf63.jsonl`). Against GAP on the same
host the gaps are per kernel, and their causes are per kernel (REPORT § 4.2): BFS with
parents 5.4× is a third pass, not the framework (r2 T5).
