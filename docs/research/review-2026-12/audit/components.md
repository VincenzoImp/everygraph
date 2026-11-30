# Audit: components

Area `a0-audit`, review of 2026-12. Repository at `3ca779a7` (origin/main, 2026-11-27).
One section per crate: what it owns, who reaches it, its contracts and invariants, its
tests, its `unsafe` code, its dependencies and its known gaps. It starts from engine.txt,
community.txt and q8-history.txt of the audit of 2026-11-27 and re-checks their key
claims (section 17).

Marks: **[V]** the line was read at this commit; **[I]** inferred, not run; **[M]**
measured here (commands in `cliffs.md`, appendix). Line counts and test counts come from
one script over the tree (method in section 18); they count lines with `\n`, comments
included.

Status words (AREAS.md): **product** (code a user reaches or will reach), **lab**,
**benchmark**, **tool** (harness, oracle, test suites), **released** (nothing is released:
`docs/STATE.md`), **not yet built**.

## 1. Summary

| Crate | Status | Owns | Src lines | Test lines | `#[test]` + `proptest!` | `unsafe` | Reached by users |
|---|---|---|---|---|---|---|---|
| everygraph-core | product | portable types, `ByteSource`, memory accountant, `SegVec`, `par`, RNG, `BlockCache` | 6,112 | 1,475 in src + 168 | 112 + 0 | none (forbidden) | through every crate |
| everygraph-io | product | native sources and sinks, mmap, page allocator, `ReadPool`, tables (Parquet/IPC/CSV/JSON) | 3,856 | 2,414 | 50 + 0 | `src/sys.rs`, `src/pages.rs` | yes |
| everygraph-format | product | `.eg` container, adjacency codec, columns, verify, results | 10,592 | 403 + 5,610 | 125 + 7 | `src/adjacency/simd.rs` | yes |
| everygraph-ingest | product | text reader, id dictionary, graph build, transpose, `native` file build | 14,071 | 3,677 + 2,362 | 116 + 3 | none in src; one test module | yes |
| everygraph-kernels | product | edge-map framework, 6 sources, kernels, planner, `run` dispatch | 11,720 | 812 + 6,184 | 81 + 3 | `src/edge_map/` | 5 operations of 11 algorithms |
| everygraph-community | product | Leiden, quality, hierarchy, map tree | 6,449 | 452 + 5,195 | 58 + 0 | none | `verify` only |
| everygraph-query | product | point queries, views | 2,546 | 2,689 | 22 + 3 | none | no |
| everygraph-map | product | `.egmap` format only | 3,080 | 1,760 | 21 + 1 | none | no |
| everygraph-cli | product | the `everygraph` command | 5,063 | 1,962 | 54 + 0 | none | yes |
| everygraph-py | product | `everygraph._native` + `python/everygraph` | 2,619 Rust | 65 pytest functions | 0 Rust | none | yes |
| everygraph-wasm | not yet built | — | 6 | 0 | 0 | none | no |
| everygraph-memtest | tool | no-OOM suite (#53) | 1,956 | 880 | 14 + 0 | `src/counting.rs` | no |
| everygraph-determinism | tool | determinism suite (#54) | 535 | 876 | 9 + 0 | none | no |
| everygraph-oracle | tool | correctness oracle (#6), generators | 7,595 | 1,283 | 72 + 2 | none | no |
| everygraph-bench | tool / benchmark | dataset registry, benchmark harness | 12,599 | 582 + 1,383 | 133 + 0 | none | no |

Lab: `lab/` holds 29 directories of prototypes and experiments (`lab/README.md`); none is a
workspace member. The Python oracle is under `oracle/`. [V `ls`]

## 2. Dependency structure

```
core ← io ← (format, ingest, kernels, …: dev or native only)
core ← format ← ingest
core, format ← kernels ← community
kernels, ingest, format ← query
core ← map
cli → core, io, format, ingest, kernels, community (verify only)
py  → core, io, format, ingest, kernels            (no community, no query)
```

- **Dispatch sits below the algorithms it must call.** `run.rs` and the planner are in
  `everygraph-kernels`; `everygraph-community` depends on kernels
  (`crates/everygraph-community/Cargo.toml`). So `run::Operation` cannot name Leiden, and
  neither front end can reach it through the planner. [V]
- **Python reaches no community and no query code**: `crates/everygraph-py/Cargo.toml`
  lists neither crate. [V]
- **The CLI links community only for `verify`** (`crates/everygraph-cli/src/verify.rs`). [V]
- **Threads** go only through `everygraph_core::par`; `deny.toml` bans `rayon` outside
  core (`[bans] deny`, wrapper `everygraph-core`). [V]

## 3. everygraph-core — product

**Owns** (`src/lib.rs` docs, [V]): `NodeId` (u32) and `EdgeOffset` (u64) with checked
conversions (D3); `ByteSource` / `ByteSink` and `MemorySource`; `Segments` and
`SegmentReader`; `BlockCache` (a `ByteSource` over a `ByteSource`); the memory accountant
(`Memory`, `Budget`, `Reservation`); `SegVec`; `ScratchPool`; `par` (the rayon facade);
the counter-based RNG (`rng.rs`); `ExactSum`; `libm` maths for portable floats.

**Contracts and invariants** [V]:
- `MAX_ALLOCATION_BYTES = 1 << 30` (`src/seg_vec.rs:18`): no single allocation above 1 GiB,
  for wasm32 (D2).
- `SegVec` reserves every byte of capacity before it allocates, also during reallocation;
  no `Clone`; elements are `Copy` (`seg_vec.rs:26-60`). `as_slice` returns `None` above one
  segment (`seg_vec.rs:174-190`), and many callers then fail: C1, C2 in `cliffs.md`.
- A result must not depend on segment ends; chunks are placed by grain only
  (`seg_vec.rs:56-60`).
- `Budget`: one ledger, a fixed limit, lock-free, 64 purpose slots; it limits anonymous
  memory and records file-backed memory (engine.txt Q5: `memory/budget.rs:29`,
  `memory.rs:99-108`). No priorities, no way to ask a holder to give memory back. [V via
  engine.txt; spot-checked `Reservation` users]
- `unsafe` is forbidden in the crate root, and the crate must stay free of it
  (`src/lib.rs:58-67`, CONTRIBUTING.md "`unsafe`"). [V]

**Tests.** 112 `#[test]` (most in `src/**/tests.rs`), 168 lines under `tests/`. Miri on
`par::` with many seeds in `.github/workflows/determinism.yml:106-107`; ThreadSanitizer on
core tests through `tools/check_tsan.py` (`ci.yml` sanitizers job). The refusing allocator
that reaches `SegVec`'s failure paths lives in `everygraph-io/tests/allocation_failure.rs`,
because core forbids `unsafe` even in tests. [V]

**Dependencies.** `rayon`, `libm`; dev `xsum`. All used. [V]

**Gaps.**
- `ScratchPool` has no product user: only `everygraph-io/src/pages.rs` tests use it. [V grep]
- `BlockCache` has no product user: kernels, CLI and Python never build one; it is used by
  `everygraph-memtest/src/ops.rs` and by tests and benches. Its size is fixed at
  construction; there is no resize. [V grep; engine.txt Q5]
- No reclaimable memory: nothing moves memory between live holders (engine.txt Q5). [V]

## 4. everygraph-io — product

**Owns** [V `src/lib.rs`]: `MmapSource`, `FileSource` (buffered and `O_DIRECT`), sinks
(`AppendSink`, `BlockWriter`, `SpillLogs`, `FileSink`, `persist`), `ReadPool`,
`ProcMemoryProbe`, storage probing, and with feature `tables` a writer of result tables as
Parquet, Arrow IPC, CSV or JSON (`src/table.rs`); with feature `faults`, `faults::Faulty`
fault injection.

**Contracts** [V]: no writer changes a mapped file or truncates it under a map (the
soundness condition of the `MmapOptions::map` block, `src/sys.rs:254`, and
CONTRIBUTING.md's `unsafe` table); `FileSink` writes with `fsync`; `persist` renames
durably.

**`unsafe`** [V]: `src/sys.rs` — four calls (`fcntl F_NOCACHE` :152, `fallocate` :192,
`posix_fadvise` :226, `MmapOptions::map` :254), each in its own block with `SAFETY`;
`src/pages.rs` — the page allocator (`unsafe impl Allocator`, `mmap`, `munmap`, `mremap`).
Counted by grep: 30 blocks, 9 `unsafe fn`, 2 `unsafe impl` in the crate, 36 `SAFETY`
comments. Miri: `pages::` and `tests/allocation_failure.rs` (`ci.yml` sanitizers job). The
`sys.rs` blocks are not under Miri (Miri has no `fallocate`/`fadvise`); they are reached by
native tests. Workspace lints `undocumented_unsafe_blocks` and
`multiple_unsafe_ops_per_block` are `deny` (`Cargo.toml:49-51`). [V]

**Tests.** 50 `#[test]`, all under `tests/`. [V]

**Dependencies.** `everygraph-core`, `memmap2`; optional `arrow-array`, `arrow-ipc`,
`arrow-schema`, `parquet` behind feature `tables` (`Cargo.toml:19-31`). [V]

**Gaps.** `ReadPool` has no product user (it feeds `BlockCache`, which has none). The
Parquet **reader** (#33) is not built; the crate only writes Parquet. [V]

## 5. everygraph-format — product

**Owns** [V `src/lib.rs`]: the compressed adjacency codec (`docs/spec/eg-adjacency.md`,
v1; D4), the `.eg` container (`docs/spec/eg-container.md`, v1.0; D7) with BLAKE3-hashed
sections, a table of contents and a crash-safe commit over `ByteSink`; results kept in the
container with a graph identity and a cache key (#39); property columns as Arrow IPC
(`docs/spec/eg-columns.md`, D9); `verify` (what `everygraph verify` checks); the adjacency
merge (undirected projection, union degrees).

**Contracts** [V spec headings; sampled]: each spec has "What a reader checks" or
"Reading", "Versions" and "Decided here" sections. The container's update protocol and
compaction are specified (`eg-container.md` §§ 8–9). The format freeze is #273 (m2-36);
it depends on #174 (chunked hub records). Open issues that would change bytes but are not
its dependencies are listed in coverage.txt § 4.3 and in `issues.md`. [V]

**`unsafe`** [V]: only `src/adjacency/simd.rs` (Stream VByte decode with SSSE3, NEON and
wasm `simd128`): 32 blocks and 33 `unsafe fn` (feature-enabled functions), 41 `SAFETY`
comments by grep. Miri runs the adjacency tests scalar and with SSSE3 (`ci.yml`
sanitizers job); NEON on the arm64 runner; `simd128` in Node (`tools/check_wasm_codec.py`). [V]

**Tests.** 125 `#[test]`, 7 `proptest!` blocks; fuzz targets `adjacency`, `container`,
`columns`, `hierarchy`, `egmap` in `crates/everygraph-format/fuzz/` (the fuzz crate also
depends on community, kernels and map), corpora replayed on every pull request
(`ci.yml:733-734`, `tools/fuzz.sh replay`), longer runs in `fuzz.yml`. Fault injection via
`everygraph-io` `faults`. [V]

**Dependencies.** `blake3`, `everygraph-core`. [V]

**Gaps.** The spec's provenance record has no field for the plan's figures (#295 m3-29
changes it). Results of a view cannot be stored ("a result on the whole graph",
`eg-container.md` § 6); result values have no string, categorical or signed type
(coverage.txt § 4.2). [V spec, I consequence]

## 6. everygraph-ingest — product

**Owns** [V `src/lib.rs`, `src/build/mod.rs:1-35`]: the text reader (`text`, #32: CSV/TSV,
gz and zstd), the identifier dictionary (`ids`, #34, XXH3-based), the graph build (`build`,
#35) with budget-bounded buckets that spill to 6-byte records when they do not fit, the
in-adjacency (`build/transpose.rs`, built for every directed graph unless told not to,
`transpose.rs:21-22`), columns, and with feature `native` a graph file from a file (scratch
directory, output name, never half-written). Sections: `adjacency.{out,in}.{data,index,events}`
(`build/mod.rs:85-97`). [V]

**Contracts** [V]: the bytes of the output do not depend on the thread count or the budget
(every budget-dependent boundary is followed by a sort of each list,
`build/mod.rs:31-35`; transpose likewise, `transpose.rs:8-10`).

**`unsafe`**: none in `src` (`#![forbid(unsafe_code)]`, `src/lib.rs:11`). One test module
replaces the global allocator: `tests/heap_peak.rs`, `counting` (Miri, Tree Borrows). [V]

**Tests.** 116 `#[test]`, 3 `proptest!`; fuzz target `text`
(`crates/everygraph-ingest/fuzz/fuzz_targets/text.rs`). [V]

**Dependencies.** core, format, io, `flate2`, `ruzstd`, `xxhash-rust`. All used. [V]

**Gaps.** No Parquet reader (#33; the crate doc says "Still to come"). No fuzz target for
the dictionary bytes on their own (the container target covers sections generically). [V
`ls fuzz_targets`; I for coverage]

## 7. everygraph-kernels — product

**Owns** [V `src/lib.rs`]: the edge-map framework (`edge_map`: the `Source` trait and six
sources — `Csr`, `RawCopy`, `Compressed`, `Stream`, `CompressedStream`, `View`; the `Plan`
and its drivers; node state types; `Buckets`), the kernels (PageRank and eigenvector,
DO-BFS and multi-source BFS, Δ*-stepping SSSP, WCC, SCC, k-core, degrees), the planner
(`planner/`: cost model, plan documents) and `run` (the `Operation` dispatch, stored
results).

**Crate doc drift** [V]: `src/lib.rs:4` says the crate holds "triangles". There is no
triangle code (#51 open). "Centrality" is true only for eigenvector.

**Reached by users** [V `run.rs:118`]: `NAMES = ["pagerank", "components", "kcore",
"degrees", "bfs"]`. SSSP, eigenvector and multi-source BFS have no `Operation`, so no
planner entry, no CLI and no Python. SCC is in `run` and Python, not in the CLI
(`crates/everygraph-cli/src/run.rs:191`, `strong: false`).

**Contracts and invariants** [V]:
- `pub unsafe trait Source: Sync` (`src/edge_map/source.rs:61`). Each source checks its
  lists once; a `Node<'g>` with a generative lifetime brand carries the proof that an id is
  in range (CONTRIBUTING.md `unsafe` table). The trait is public in a crate that will be
  published; it is not sealed.
- D14: one kernel body, every source, the same bits; blocks are cut by node count only;
  no float `Reduce`; `ExactSum` for float sums. Enforced by `everygraph-determinism` and
  by `tests/planner.rs` (`every_choice_gives_the_bits_of_the_in_memory_run_*`). [V via
  engine.txt Q4, determinism crate docs]
- A plan "never changes a result" (`planner/mod.rs:53-55`); the planner chooses regime,
  tier, threads, advice, window and view form. [V]
- One `VERSION = 1` for every operation's stored result (`run.rs:120-122`). [V]
- `unsupported` refuses above 2^27 nodes and checks nothing else about size
  (`run.rs:372-388`): C1 and C2 in `cliffs.md`. [V, M]

**Tests.** 81 `#[test]` + 3 `proptest!`; 6,184 lines under `tests/` (kernels, oracle,
stream, ldbc, planner). Brand `compile_fail` doc tests on nightly. Miri on
`edge_map::` (Tree Borrows). Kernels on every source: covered by the determinism grid for
four sources (`Kind`), not for `View`; Leiden on `Stream` and `CompressedStream`
(engine.txt; algorithms.txt). Per-kernel × per-regime coverage through the planner is in
`tests/planner.rs` for the five operations only. [V partly; per-pair grid not checked line
by line]

**`unsafe`** [V grep]: all in `src/edge_map/` (`mod.rs` 18 lines, `node.rs` 15,
`source.rs` 8, `compressed_stream.rs` 1, `view.rs` 1): 31 blocks, 3 `unsafe fn`, 7
`unsafe impl Source`, 1 `unsafe trait`; 41 `SAFETY`/`# Safety` comments. Registered in
CONTRIBUTING.md. Measured reason: bounds checks cost up to a third of WCC time on orkut at
one thread (PR #202). [V]

**Dependencies.** core, format, `serde_json` (plan documents). [V]

**Gaps** [V unless marked]:
- Duplicated idioms across kernels: four reserved atomic per-node arrays (BFS, SSSP, k-core,
  SCC `Pieces` at `scc.rs:95`), `Mutex<Option<Error>>` error capture (SSSP, k-core), the
  frontier loop, per-kernel grain constants (engine.txt Q2). [V `Pieces`; rest via engine.txt]
- `push_with` is `pub(crate)` (`edge_map/mod.rs:1212`): community and query cannot use it.
- `unite` is `pub(crate)` (`components.rs:74`) and copied into community
  (`level.rs:1232`).
- Streamed WCC samples (`run.rs:823-826`): C17.
- Weights are `&[f64]` slices in RAM, not read through the `Source` (C2).
- Cost-model arms restate each kernel's allocations by hand (`planner/cost.rs:200-300`);
  only `tests/planner.rs` ties them to the real peaks.

## 8. everygraph-community — product, library only

**Owns** [V `src/lib.rs`]: Leiden (deterministic and fast modes; modularity, directed
modularity, CPM; weighted through integer-scaled weights), the community table and
modularity of a partition, the hierarchy artifact (every level with exact counts and its
quotient graph), and the map tree (`map/`).

**Reached by users**: only `hierarchy::check`, through `everygraph verify`
(`crates/everygraph-cli/src/verify.rs:15`). No CLI command, no Python, no planner entry. [V]

**Contracts** [V community.txt, spot-checked `level.rs:584`, `level.rs:1232`,
`column.rs:22-30`, `table.rs:50-62`]: deterministic mode gives the same bits at any
thread count, chunking and source (`tests/leiden.rs:383`); weights in fixed point; ties by
seeded salt then label; communities named by the smallest node; refusals inside bodies
are returned after the driver, never a silent change.

**Tests.** 58 `#[test]`; 5,195 lines under `tests/`; fuzz target `hierarchy` in the
format crate. No `proptest!`. [V]

**`unsafe`**: none (`unsafe_code` forbidden at the root, `src/lib.rs:41`). [V]

**Dependencies.** core, format, kernels. [V]

**Gaps** [V]:
- A fifth per-node container type, `Column` (one allocation, `column.rs:22-30`, "#261"),
  beside `SegVec`, `Vec<Atomic>` + `Reservation`, `NodeCells` and `Pieces`.
- The fast-mode block order (`level.rs:612-614`, a `Vec<(u64, u32)>` of n / 64 entries) is
  allocated without a reservation. Small (about 0.25 B/node), but it breaks the rule that
  every allocation is reserved. [V]
- Leiden's reserved peak grows with threads (C19, #316) and Leiden has no fallback.
- Levels ≥ 1 in RAM (C20, #60). The hierarchy store rebuilds every quotient from level 0
  (`hierarchy/write.rs:151-174`).
- Map store's sibling graph must be one segment (C21).
- Duplicates: `unite`; per-entry weight checks (`weights.rs` here and in kernels); five
  forms of "number by size, then smallest node"; three prefix sums (community.txt 1.5).

## 9. everygraph-query — product, library only

**Owns** [V `src/lib.rs`]: point queries (neighbours, degrees, has-edge, common
neighbours, edges between two sets, k-hop) with a row `limit`, over any `Source`; a
`Reader` per thread; bulk id lookup; filtered views (`views.rs`: node, pair and event
predicates; mask or materialized).

**Reached by users**: no CLI command, no Python. The planner knows views only for their
accounting (`planner/mod.rs`, `view_form`). [V]

**Contracts** [V]: every source gives the same rows; k-hop orders rows by graph order; a
query checks `memory.available()` before it runs (`src/graph.rs:410-436`). That check does
not reserve, so concurrent readers can pass it and fail later at a reservation: a clean
error, not an OOM (engine.txt; [I]).

**Tests.** 22 `#[test]`, 3 `proptest!`; 2,689 lines. No fuzz target for the view filter
grammar (there is no parser yet: views are built in Rust). [V]

**`unsafe`**: none. **Dependencies**: core, format, ingest, kernels. [V]

**Gaps.** Point queries are 2.1–2.5× slower on the compressed default than on raw (C23).
A list in doubling parts (`graph.rs`, `Parts`) duplicates `scan_until`'s pieces. [V STATE.md;
engine.txt]

## 10. everygraph-map — product, format only

**Owns** [V `src/lib.rs:1-3`]: the `.egmap` file format (`docs/spec/egmap.md` v1.0:
PMTiles v3 plus a section table of chunked arrays): reader, writer, verify, census. "The
layout is #67 and the builder is #69": neither is built.

**Tests.** 21 `#[test]`, 1 `proptest!`; fuzz target `egmap` (in the format crate's fuzz
directory); `tools/check_egmap_readers.py`, `tools/egmap.py`. [V]

**`unsafe`**: none. **Dependencies**: core, `flate2`, `serde_json`. [V]

**Gaps** [V coverage.txt § 4.1, spot-checked `pmtiles.rs:186`, `write.rs:100`]: root
directory in the first 16 KiB, one level of leaves; no f64, signed, string or dictionary
element type; no node → region array; no provenance keys in the metadata, which the
approved "About this map" panel needs; `.egmap` freeze is assigned to closed #68.

## 11. everygraph-cli — product

**Owns** [V `src/main.rs`, `src/lib.rs`]: the `everygraph` command: `ingest`, `run
{pagerank, components, kcore, degrees, bfs}`, `info`, `export`, `verify`, `compact`.
Reading the command line by hand (`design/DECISIONS.md`).

**Contracts** [V]: JSON documents of `docs/ux-contract.md` with keys in schema order
(`serde_json` with `preserve_order`); exit statuses of ux-contract § 6.4; results kept in
the `.eg` with provenance.

**Gaps** [V]:
- `run` does not use the planner: it always maps the compressed out-lists with default
  settings (`src/run.rs:370-383`). No refusal before work, no regime choice (#247).
- `run` passes only the out-lists, so on a directed file (which has its in-lists by
  default) `pagerank` and `kcore` are refused with a false reason, and `bfs --direction
  in|both` says "no graph file holds yet" (`src/run.rs:200-203`) (C27; #274 m8-15).
- `run components --strong` is not exposed (`src/run.rs:191`).
- Real weight columns are refused (`src/run.rs:245-251`).
- `Cargo.toml:30-32` declares `xxhash-rust` "for the job's fingerprint", but no file of the
  crate uses it; the fingerprint is computed in `everygraph-ingest/src/native.rs:126`.
  An unused dependency (defect D-04, low).
- `src/table.rs:150`: `v.as_slice().expect("a result column of one segment")` panics on a
  result column above 1 GiB. Today C1 keeps columns at or below 1 GiB (2^27 × 8 B), so it
  cannot fire; it will when C1 is lifted. [V code, I reachability]

**Tests.** 54 `#[test]`, 1,962 lines (`tests/commands.rs` and others, JSON documents
checked against the schemas with `jsonschema`). [V]

## 12. everygraph-py — product

**Owns** [V `src/lib.rs`]: `everygraph._native` (PyO3, abi3): graphs opened or built,
whole-graph operations planned and run with the interpreter released (through
`planner` and `run::execute`), results as Arrow C streams. The Python package
(`python/everygraph`) owns the public API.

**Reached**: `eg.read`, `eg.open`, `eg.inspect`; `Graph.nodes`, `degrees`, `pagerank`,
`components` (with `strong=True`), `kcore`, `bfs`, `top`, `explain`/`dry_run`. No
communities, views, subgraph, queries or map. [V `_graph.py`]

**Gaps** [V, M]:
- `pagerank()`'s default `weight=True` uses pair multiplicities on a multigraph, which fails
  above 2^27 entries after the plan accepted it (C2, defect D-01).
- `pyarrow` is needed for `to_arrow()` but is not a dependency (`pyproject.toml`
  `dependencies = []`; it is in the `test` extra). A user calling `Table.to_arrow()`
  without it gets `ModuleNotFoundError` (seen while running C2). That may be intended
  (zero-dependency install); the error is not wrapped in an Everygraph message. [M, I]
- No Rust `#[test]`; 65 pytest functions (`tests/test_kernels.py` 31, `test_read.py` 28,
  `test_stories.py` 6). [V]

## 13. everygraph-wasm — not yet built

`src/lib.rs`: 6 lines, "Empty until issue #108". [V]

## 14. Tool crates

- **everygraph-memtest** (#53): counting global allocator, ledger, generated graphs, the
  operations "as the command line calls them", slope fits, refusal sweeps, a hill climb
  towards more untracked heap per node. 14 `#[test]`. `unsafe` in `src/counting.rs`
  (`unsafe impl GlobalAlloc`), under Miri. It builds a `BlockCache` over a
  `CompressedStream` (`src/ops.rs:489-490`): the only "product-like" user of the cache. [V]
- **everygraph-determinism** (#54): grid of 1, 2, 3, 8, 32 threads, tasks of 64 and 65,536
  entries, four sources (`Kind`); a sample on pull requests and the full grid nightly
  (`determinism.yml`). Covers the whole-graph kernels and Leiden; not `View`, not SSSP
  through `run` (SSSP has no `Operation`). [V crate doc; I for the exact list]
- **everygraph-oracle** (#6): event-level graph model, deterministic generators, proptest
  strategies, an exchange form shared with the Python oracle (`oracle/`), the analytic
  projection of `m2-09`. 72 `#[test]`, 2 `proptest!`. Generators live here only, not in the
  product. [V]
- **everygraph-bench** (#4, #5): dataset registry and fetcher (`md-5` for published MD5s,
  `sha2`, `ureq` with `rustls`), the harness (`harness/`: specs, gates, rows, idle check).
  133 `#[test]`. The `cache.mode` of a row is the spec's or `warm` by default
  (`src/harness/spec.rs:817`), never what the command did (defect D-05). [V]

## 15. Formats and documents: where each is specified, written, read and tested

| Format | Spec | Written by | Read by | Tests |
|---|---|---|---|---|
| `.eg` container | `docs/spec/eg-container.md` v1.0 | format `container::Writer` | format `Container`, `verify` | format tests, fuzz `container`, Python `tools/eg_container.py` |
| adjacency `.data/.index` | `docs/spec/eg-adjacency.md` v1 | ingest `build`, format `encode`, `merge` | format `Adjacency`, kernels sources | fuzz `adjacency`, Miri scalar/SSSE3 |
| `.events` (ADR 0028) | `eg-adjacency.md` §§ 3.1, 5 | ingest `build`, `transpose` | format `AdjacencyEvents`; kernels `Weight::Edges` | format tests |
| columns, layout, statistics | `docs/spec/eg-columns.md` v1 | ingest `build/columns.rs` | format `columns` | fuzz `columns`, `tools/check_columns_python.py` |
| dictionary | ADR 0008; `eg-container.md` kinds | ingest `ids` | ingest `ids`, CLI, Python | ingest tests, `heap_peak` |
| results + provenance | `eg-container.md` § 6 | kernels `run::store` (CLI, Python) | kernels `run::stored`, `kept` | kernels and CLI tests |
| hierarchy, map tree | `docs/spec/eg-communities.md` v1 | community `hierarchy`, `map::store` | community `check` (`verify --deep`) | fuzz `hierarchy` |
| `.egmap` | `docs/spec/egmap.md` v1.0 | map `egmap::write` | map `egmap::read`, `tools/egmap.py` | fuzz `egmap`, `tools/check_egmap_readers.py` |
| plan, progress, error documents | `docs/ux-contract.md` §§ 3, 4, 6 and its schemas | kernels `planner/document.rs`, CLI, Python | users, tests | `docs/tools/check_schemas.py`, CLI `jsonschema` tests, `tests/planner.rs:1222` (closed schemas) |
| bench result rows (JSONL, schema 1) | harness `row.rs` | everygraph-bench | humans, `docs/FINDINGS.md` | bench tests |

Graph semantics (what each operation does on each kind of graph) is
`docs/spec/graph-semantics.md`, checked by `docs/tools/check_graph_semantics.py` and the
oracle. [V file list; tests by name]

## 16. Cross-crate gaps that matter for decisions

1. **Exposure.** 11 distinct algorithms exist; 5 reach users; weights reach no kernel from
   the user side except pair multiplicity; views and queries are Rust-only. [V]
2. **Dispatch below the algorithms** (section 2): a registry or a dispatch crate above
   kernels and community is the decision engine.txt Q9 names. [V]
3. **Five per-node container types** with different limits (`SegVec`, `Vec<Atomic>` +
   `Reservation`, `NodeCells`, `Pieces`, `Column`): the state abstraction is the gate for C1. [V]
4. **Two front ends with different behaviour**: CLI without the planner (no refusal before
   work, out-lists only), Python with it. [V]
5. **Built but unused infrastructure**: `BlockCache`, `ReadPool`, `ScratchPool`, the
   `Stream` and `Csr` sources outside tests. [V]
6. **The `Source` trait is public, `unsafe` and not sealed.** [V]

## 17. Verification of the 2026-11-27 notes

| Claim (note) | Verdict | Evidence |
|---|---|---|
| InMemory and Mapped are one code path (engine Q1.1) | confirmed | `run.rs:570` `Compressed::mapped` for both; `planner/mod.rs:507-515` |
| Raw copy is a tier, chosen only for unbounded BFS (Q1.2) | confirmed | `planner/mod.rs:463-474`, `traverses` at :651 |
| Block cache not wired into the product (Q1.3) | confirmed | grep: only memtest, tests, benches; `leiden.rs:160` mentions it in a comment |
| Per-node state must fit one 1 GiB segment; > 2^27 nodes runs nothing (Q1.6) | confirmed, measured | `run.rs:379`; [M] path of 134,217,730 nodes refused |
| M3-30 not implemented (Q1.7) | confirmed | #296 open; refaults read only in `bench/harness/row.rs` |
| WCC always `sample: true` (Q1) | confirmed | `run.rs:823-826` |
| `push_with` crate-private (Q3) | confirmed | `edge_map/mod.rs:1212` |
| C2 weighted PageRank above 2^27 entries fails at run time, "inferred, not run" (Q7) | **confirmed by a run**, and worse: it is the Python default | [M] `cliffs.md` C2 |
| C5 mapped avoidance without a time comparison | confirmed | `planner/mod.rs:428-435` |
| C7 RAW_SHARE 9/10 "chosen, not measured" | confirmed | `cost.rs:97-99` |
| C9 KCORE_SAMPLED_DEGREE 20,000 | confirmed | `cost.rs:104-105` |
| C11 window 4 KiB..8 MiB | confirmed | `compressed_stream.rs:50, 174-181` |
| C13 default budget available / 2 | confirmed | `cost.rs:465-468` |
| `Source` is `pub unsafe trait` at source.rs:61 (Q9) | confirmed | `source.rs:61` |
| One `VERSION` for every operation (Q9) | confirmed | `run.rs:120-122` |
| `NAMES` has 5 entries (q8) | confirmed | `run.rs:118` |
| CLI does not use the planner (Q5) | confirmed | `cli/src/run.rs:370-383` |
| `unite` copied verbatim (community 1.5) | confirmed | `components.rs:74`, `level.rs:1232` |
| `Column` is one allocation (community) | confirmed | `column.rs:22-30` |
| Fast-mode block order not reserved (community 1.4) | confirmed | `level.rs:612-614` |
| Leiden rounds `clamp(next_pow2(m/65536), 4, 1024)` | confirmed | `level.rs:584` |
| Table never shrinks within a level | confirmed | `table.rs:50-62` (grows only) |
| Sibling graph must be one segment (community 4) | confirmed | `map/store.rs:248-250` |
| `ScratchPool` has no product user (Q5) | confirmed | grep |
| kernels `lib.rs` names "triangles" (algorithms.txt; corrected in coverage.txt to l.4 not l.1-2) | confirmed; coverage.txt's correction (line 4) is right | `src/lib.rs:4` |
| Ingest at 134 M nodes | new | [M] 5.4 s for 134,217,729 edges: ingest is not where C1 bites |

Not re-checked here (taken from the notes, marked so): the byte-per-node estimates of
Leiden (70–90 B/node), the git-history counts of q8-history.txt, and the per-kernel
allocation lists of engine.txt Q2.

## 18. Method

- Lines: a Python script over `crates/*/src/**/*.rs` (product lines exclude `tests.rs` files),
  and `tests/`, `benches/`, `examples/` (test lines). `#[test]` and `proptest!` counted by
  regular expression; `unsafe` blocks by `unsafe\s*\{`, functions by `unsafe fn`, impls by
  `unsafe impl`. Counts include comments and doc tests are not counted.
- Unused dependencies: a name search for `dep::` or `use dep` in `src/`. It found
  `xxhash-rust` in the CLI (confirmed by hand) and flagged `md-5` in the bench (a false
  positive: the crate is imported as `md5`).
- Not done: `cargo udeps`, `cargo deny check` (not run: it needs the network database and
  is CI's job), `cargo-mutants` results, a line-by-line map of which test reaches which
  `unsafe` block.
