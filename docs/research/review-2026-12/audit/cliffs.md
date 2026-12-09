# Audit: performance cliffs and hard limits

Area `a0-audit`, review of 2026-12. Repository at `3ca779a7` (origin/main, 2026-11-27).
This file lists every place where a small change of input or budget gives a large change
of behaviour: a refusal, a failure after the plan said "fits", a step in time or in bytes
read. It starts from engine.txt Q7 (C1–C15) of the audit of 2026-11-27, checks each item
at its line, and adds the cliffs found outside the planner.

Marks:
- **[V]** verified: the line was read at this commit.
- **[I]** inferred from code that was read, not run.
- **[M]** measured here. Each [M] row has its command in the appendix. These are
  exploratory runs (CLAUDE.md § 3): pass or fail, and counts. No time from them is a result.

Classes (engine.txt): **intrinsic** (the algorithm needs it), **hardware**, **architecture**
(a design choice that could be changed), **avoidable** (a fix is known and small),
**cost-model** (the planner's model, not the run, makes the step).

## 1. Summary

| Id | Cliff or limit | Fires when | Effect | Class | Mark | Issue |
|---|---|---|---|---|---|---|
| C1 | Per-node state in one 1 GiB segment | nodes > 134,217,728 (2^27) | every operation refused, at any budget, also `dry_run` | architecture | [M] | #169 (measures only) |
| C2 | Per-entry weights in one segment | `weight=edges` PageRank, entries > 2^27, some pair repeats | plan says "fits", run fails; wrong error text | architecture + planner gap | [M] | none: **defect D-01** |
| C3 | InMemory to Mapped/Streamed step | budget < peak + data | time model continuous, real time not | cost-model, hardware | [V] | #46, #296 |
| C4 | Directed file with in-lists cannot stream | data does not fit, op is not WCC | PageRank, BFS, SCC, degrees go Mapped, unguarded | architecture | [V] | #46 |
| C5 | Mapped avoided by dropping threads | plan would be Mapped | thread count falls without a time comparison | cost-model | [V] | none |
| C6 | Threads dropped while peak > budget | hub lists, small budget | each thread holds a hub-sized buffer | architecture | [V] | none |
| C7 | Raw tier is binary | 9/10 share, break-even count, `raw_fits` | step in time at one byte of budget | cost-model | [V] | #240 |
| C8 | Undirected projection must fit in the heap | k-core, BFS both, directed | refusal, no streamed form | architecture | [V] | none |
| C9 | k-core sampler threshold | max degree 19,999 → 20,000 | +8 B/node | intrinsic | [V] | — |
| C10 | BFS bottom-up needs in-lists | directed without in-lists | slower algorithm, fewer buffers | intrinsic | [V] | — |
| C11 | Stream window clamp | left/2/readers outside 4 KiB..8 MiB | step at 8 MiB; tiny windows not costed | cost-model | [V] | #46 |
| C12 | Stream frontier reads are random | k-core, BFS streamed | time model charges sequential rate | cost-model | [V] | #46 |
| C13 | Default budget = available / 2 | any run without a budget | same command plans differently | environment | [V] | — |
| C14 | SCC pair set unbounded | large SCC workloads | refusal mid-run after work | intrinsic + architecture | [V] | — |
| C15 | Semi-external state refusal | peak > budget | refusal; only a fully external regime removes it | intrinsic | [V] | #114 |
| C16 | Semi-external PageRank time and bytes | budget 20 → 8 → 2 GiB on Friendster | kernel 1.00 → 1.35 → 1.47×; bytes read 10.6 → 68.7 → 123.4 GB | architecture | [V] result file | #46, #240 |
| C17 | WCC in the streamed regime always samples | every streamed WCC | a choice the planner cannot make; the cost is not measured | cost-model | [V] | none |
| C18 | Thrashing is never refused | Mapped run whose pages do not fit | runs to its end, any slowdown | architecture | [V] | #296 |
| C19 | Leiden peak grows with threads | Leiden with hubs | budget that fits on 1 thread refused on 8 | architecture | [V] (PR #285) | #316 (m4-19) |
| C20 | Leiden coarse levels in RAM | quotient > budget | refusal; no streamed level ≥ 1 | architecture | [V] | #60 |
| C21 | Map store: sibling graph in one segment | sibling pairs > 1 GiB | error "a sibling graph longer than one segment" | architecture | [V] | none |
| C22 | Raw copy needs max degree ≤ 2^28 | a list of more than 268,435,456 entries | no raw tier | architecture | [V] | — |
| C23 | Point queries: compressed vs raw | every point query | 2.1–2.5× slower than raw (exploratory) | architecture | [V] STATE.md | ADR 0004 trigger, #337 (m7-08) |
| C24 | `.egmap` directory and section table | many tiles or arrays | build refused: root must end in 16 KiB | format | [V] | #69 |
| C25 | u32 node ids | nodes ≥ 2^32 | not representable | format (ADR 0003) | [V] | #114 |
| C26 | Leiden sub-round count | m / 65,536 crosses a power of two | a different schedule, a different (valid) result | intrinsic to D14 | [V] | — |
| C27 | CLI on directed graphs | `run pagerank`, `kcore`, `bfs --direction in` | refused with a false reason | avoidable | [V] | #274 (m8-15) |

C1, C2, C8, C14, C20, C21 and C25 are **hard limits**: no budget makes them pass. C2 is the
only one that is not stated before the run, and the only one in this list that is a defect.

## 2. Hard limits

### C1. More than 2^27 nodes: nothing runs [M]

- `run::unsupported` refuses every operation when `nodes × 8 > MAX_ALLOCATION_BYTES`
  (`crates/everygraph-kernels/src/run.rs:379`; `MAX_ALLOCATION_BYTES = 1 << 30`,
  `crates/everygraph-core/src/seg_vec.rs:18`). The planner calls it
  (`crates/everygraph-kernels/src/planner/mod.rs:438`), and `run::run` calls it again
  (`run.rs:785`). [V]
- The rule takes 8 bytes per node for every operation. `degrees` (4 B/node) and f32
  PageRank are refused at the same count. [V]
- Measured: a path of 134,217,730 nodes (ingest 5.4 s, so ingest is not limited).
  `degrees()`, `components()` and `pagerank(weight=False, precision="low")` are each refused,
  in `dry_run` and in a run, with "it needs per-node state of more than one segment (more
  than 134,217,728 nodes) … #169 lifts this limit". [M]
- The message promises a fix that #169 (`m3-15`) does not contain: its scope is a
  measurement and an ADR ("keep the cap everywhere, or lift it on 64-bit native targets").
  No issue owns the code change. [V]
- Graphs above the limit that the plan names: graph500-30 (#209 "every dataset"), the WDC
  hyperlink graph (#310), any graph of m9-07. Friendster (65.6 M nodes) and twitter-2010
  (41.7 M) are below it. [V issue texts]
- The cost of a fix is known in part: random access over 2^16-element segments took
  1.71–1.84× of one allocation (`bench/results/segvec/20261125T210132Z-14b90a211e8d.jsonl`,
  ADR 0002). With 1 GiB segments the cost is not measured. [V]

### C2. Weighted PageRank above 2^27 entries fails at run time [M] — defect D-01

- `run::edge_weights` builds a `SegVec<f64>` of one value per entry, then takes it as one
  slice: `one_segment_mut(&mut w)?` (`run.rs:715`), and `run::run` takes the weights with
  `one_slice` (`run.rs:797`, `run.rs:897-901`). A `SegVec<f64>` has segments of 2^27
  elements (`seg_vec.rs:72-83`), so above 2^27 entries both fail. [V]
- `unsupported` checks only the node count (`run.rs:372-388`). The cost model counts the
  weights (`planner/cost.rs:212-214`, 8 bytes per entry per list) but no rule refuses them. [V]
- In Python, `weight=True` is the **default** of `Graph.pagerank`
  (`crates/everygraph-py/python/everygraph/_graph.py:359`), and it maps to `Weight::Edges`
  when the graph keeps events (`crates/everygraph-py/src/kernels.rs:91-97`). The CLI uses
  `Weight::Pairs` only (`crates/everygraph-cli/src/run.rs:185`), so it is not affected. [V]
- Measured on two synthetic undirected multigraphs (a ring lattice: node i joined to
  i+1 … i+8, so degree 16; the pair 0–1 written twice), budget 12 GB, under `MemoryMax=16G`:
  - 8,000,000 nodes, 64,000,001 edges, 128,000,000 entries: `pagerank()` runs. [M]
  - 8,400,000 nodes, 67,200,001 edges, 134,400,000 entries: `pagerank(dry_run=True)` says
    "fits, peak 1.4 GB of 12.0 GB"; `pagerank()` then fails with "not a graph: node state
    longer than one segment, which this version does not run; …/issues/169 lifts this
    limit." The same with `precision="low"`. `weight=False` and `degrees()` run. [M]
- So a default call fails on a graph of 8.4 M nodes, far below C1, after a plan that
  accepted it. The text names the wrong cause (node state, "not a graph") and the wrong fix
  (#169). [M]
- The weights are 8 bytes per entry and in RAM in every regime, also when streamed
  (`run.rs:564`). That is a second, softer cliff: weighted PageRank on Friendster
  (3.6 G entries) needs about 29 GB of weights alone (arithmetic: 3.61 × 10^9 × 8 B), so a
  run that fits at `weight=False` is refused with weights. [I]

### C8. The undirected projection must fit in the heap [V]

- k-core and `bfs(direction="both")` on a directed graph merge both adjacencies into one
  `Vec<u8>` (`run.rs:645-664`, `projects` at `run.rs:268-277`). The planner costs it
  (`planner/cost.rs:342-372`); above the budget the run is refused. There is no mapped or
  streamed projection and no stored one. [V]
- The projection is one allocation, not a `SegVec`: on 64-bit it works, but it breaks the
  1 GiB-per-allocation rule of ADR 0002 that `SegVec` exists for. [I]

### C14. SCC's pair set is unbounded [V]

- The cost model marks SCC `bounded = false` (`planner/cost.rs:226-229`). `Pairs::make_room`
  can fail with `Memory` mid-run (`crates/everygraph-kernels/src/scc.rs:239-259`). The plan
  cannot give a smallest budget. [V]

### C20. Leiden levels ≥ 1 are in RAM [V]

- Level 0 reads any `Source`; levels ≥ 1 are an in-RAM quotient (`Csr`) with 4 + 8 bytes per
  quotient entry (`crates/everygraph-community/src/aggregate.rs:146-167`,
  `leiden.rs:610-646`). community.txt estimates 70–90 B/node plus 12 B per quotient entry at
  the level-0 peak [I there; not measured here]. #60 owns the out-of-core form. [V]

### C21. Map store: the sibling graph must be one segment [V]

- `crates/everygraph-community/src/map/store.rs:248-250`: `siblings.as_mut_slice()` or the
  error "a sibling graph longer than one segment". The limit is in elements of the sibling
  array (1 GiB). No plan check exists before the build. [V]

### C22. Raw copy and long lists [V]

- `raw_fits` needs `8 (n + 1) ≤ 1 GiB` and `max_degree ≤ RawCopy::PART_ENTRIES = 2^28`
  (`planner/cost.rs:458-463`; `edge_map/source.rs:387`). Above either, no raw tier. [V]

### C25. u32 ids [V]

- Node ids are u32 in the trait (`Source::nodes() -> u32`), in the file (ADR 0003) and in
  `.egmap` (`docs/spec/egmap.md` § 4.2, § 5.1). C1 bites first, at 2^27. [V]

## 3. Planner cliffs

The planner decides once, from fit rules. It computes a time estimate for the chosen plan
(`planner/cost.rs:528-570`) but never compares the estimates of two candidate plans. [V]

- **C3. Regime step** at `cost.data <= room` (`planner/mod.rs:507-515`). The time model
  charges `uncached = data − (budget − peak)` per pass (`cost.rs:565-569`), the same for
  Mapped and Streamed. A `CompressedStream` reads every byte of every pass from the source;
  only the page cache can serve some of them again. C16 shows the real step. [V]
- **C4. Directed files with in-lists stream only WCC**: `streams(op) = !graph.has_in() ||
  op == WCC` (`planner/mod.rs:644-646`). A directed file built by ingest has in-lists by
  default (`crates/everygraph-ingest/src/build/transpose.rs:21-22`), so PageRank, SCC, BFS
  and degrees on it go Mapped when the data does not fit. [V]
- **C5. Fewer threads instead of Mapped** (`planner/mod.rs:428-435`): the planner takes the
  highest thread count whose plan is not Mapped, with no time comparison. One GiB of budget
  can change both regime and thread count. [V]
- **C6. Thread loop** (`planner/mod.rs:419-424`): threads fall one by one while the peak
  exceeds the budget. Readers grow with threads; a reader holds the longest list twice
  (`cost.rs:425-437`), and BFS and k-core hold two readers per worker (`cost.rs:259, 289`).
  On a graph with one hub of 10^8 entries each thread costs about 0.8 GB (arithmetic:
  2 × 10^8 × 4 B). [V code, I size]
- **C7. Raw tier**: built only for BFS without a hop limit, on a graph without in-lists,
  after `break_even(threads)` traversals or with a copy held, and only when the copy and the
  state take at most 9/10 of the budget (`planner/mod.rs:463-474`, `cost.rs:97-99, 452-455`).
  The 9/10 margin is "chosen, not measured" (`cost.rs:97-98`). PageRank never gets the raw
  tier, although it is the fastest form measured (#339). [V]
- **C9. k-core sampler** at `max_degree ≥ 20,000` (`cost.rs:104-105, 248-252`). [V]
- **C10. BFS** holds 2 readers and 2 sets when bottom-up is possible, else 1 (`cost.rs:282-290`). [V]
- **C11. Stream window**: `window_for` = available / 2 / readers, clamped to 4 KiB..8 MiB
  (`edge_map/compressed_stream.rs:174-181`, `MAX_WINDOW` at line 50). The time model has no
  term for the window size. [V]
- **C12. Streamed frontier kernels**: `CompressedStream::lists` reads node by node
  (`compressed_stream.rs:555-563`), but the time model uses the sequential rate
  (`NVME_BYTES_PER_SECOND`, `cost.rs:574-580`). [V]
- **C13. Default budget**: half of the memory available now (`cost.rs:465-468`). The plan of
  the same command changes with the page cache and other processes. [V]
- **Estimate spread**: every estimate is `value / 2 .. value × 2` (`SPREAD = 2.0`,
  `cost.rs:91-93`), a placeholder "until the harness measures the coverage of P-7". [V]

## 4. Measured steps

### C16. Semi-external PageRank on Friendster [V result file]

`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (official, idle gate,
commit 2510b9c1, PageRank f32, 10 iterations, 16 threads, in-process kernel time, 3
repetitions, recomputed here; the handoff's medians match):

| Limit | Source | Kernel s, median (max) | Wall s, median | Anon peak GiB | Read GB, median (max) | File refaults |
|---|---|---|---|---|---|---|
| 20 GiB | compressed, heap | 34.669 (34.798) | 43.27 | 11.62 | 10.60 (10.60) | 0–68 K |
| 8 GiB | streamed, alternating | 46.823 (47.079) | 48.58 | 1.58 | 68.68 (68.98) | 14.0–14.3 M |
| 4 GiB | streamed, alternating | 50.041 (50.144) | 51.36 | 1.58 | 111.69 (115.14) | 24.3–25.6 M |
| 2 GiB | streamed, alternating | 50.999 (51.047) | 52.31 | 1.58 | 123.42 (123.52) | 27.6 M |

- Kernel ratios to the heap: 1.351× at 8 GiB, 1.443× at 4 GiB, 1.471× at 2 GiB. M3-03's goal
  is ≤ 1.35× at 2 GiB. The maxima are within 1% of the medians. [V]
- The anonymous peak is flat at 1.58 GiB from 8 to 2 GiB; the cgroup peak equals the limit in
  every run, because the page cache fills it. Bytes read grow 11.6× from the heap to 2 GiB.
  At 2 GiB every pass reads the whole data part again: 12 passes (10 iterations, the
  strengths, the kept loops; `planner/cost.rs:544-545`) × 10.32 GB (`adjacency.data` of the
  store) = 124 GB, against 123.4 GB read. [V]
- The rows say `cache.mode = "warm"`, but the command drops the data part from the page
  cache first (`posix_fadvise(DONTNEED)`, in the row's `command`), and the spec says "the
  first pass is cold" (`bench/specs/semi-external.toml:8`). The field is the harness's
  default (`crates/everygraph-bench/src/harness/spec.rs:817`). The label is wrong; the run is
  cold for the data part (defect D-05). [V]
- Without alternating scans at 8 GiB, reads rise from 67.3 to 82.7 GB (median) for the
  same time (`pr-order` rows). [V]

### C17. Streamed WCC always samples [V]

- `run::run` always passes `WccOptions { sample: true }` (`run.rs:823-826`), also in the
  streamed regime. `WccOptions::sample` says `false` "is what a streamed source wants"
  (`components.rs:49-51`), and the cost model counts 2 passes (`cost.rs:553-555`). [V]
- engine.txt called this "about 2× avoidable". The result file does not support that. The
  `wcc-stream` rows run the kernel 3 times in one process (`--reps 3`, "best of 3 in one
  process") and read 20.0–20.8 GB per row, so about 6.9 GB per run: 0.65 of the 10.3 GB data
  part, because the finish reads only the lists outside the giant component. And the
  one-pass kernel took 3.49 s against 0.40 s for the sampled one in RAM on Friendster at
  16 threads (`9f0476a5d069:bench/results/components-kcore/20261127T010952Z-2510b9c16c0a.jsonl`,
  `engine-wcc-large`; found by the M3–M4 issue pass, not recomputed here). Which form is
  faster from a cold drive is not measured. The gap is that the plan cannot choose. [V]

### C18. No thrashing guard [V]

- M3-30 (#296) is open. No product code reads refaults; only the harness does
  (`crates/everygraph-bench/src/harness/row.rs`). A Mapped run that thrashes runs to its end. [V]

### C19. Leiden's peak grows with threads [V via PR #285]

- A worker's table keeps its largest size for the level (`crates/everygraph-community/src/table.rs:50-62`).
  PR #285 measured a 1-thread budget refused at 8 threads (895,608 bytes needed, 344,576
  available; exploratory; `plan/issues/m4-19-leiden-thread-budget.md`, #316). Leiden has no fallback; the map
  builder re-solves regions one at a time (`map/split.rs:96-110`). [V]

### C23. Point queries on the compressed default [V]

- STATE.md: neighbours 2.1–2.5× slower compressed than raw on orkut at 16 threads (PR #307,
  exploratory, loaded machine), above ADR 0004's 1.5× threshold. The idle run of m7-08
  decides it. [V]

## 5. Format limits

- **C24. `.egmap`**: the root directory must end within the first 16,384 bytes
  (`crates/everygraph-map/src/egmap/pmtiles.rs:186`); leaves hold at most 65,536 entries
  (`write.rs:100`); one level of leaves. The section table shares the same 16 KiB.
  coverage.txt estimates roughly 10^8–2 × 10^8 tiles and about 250 arrays at most [I there,
  not re-derived]. Sibling matrices stop at 65,535 children (16-bit ranks). [V]
- **Map census**: 64 bytes reserved per distinct entity; a whole-pyramid census on
  Friendster reserves at least ~4.5 GB [I, coverage.txt § 4.1]. It is a verify tool.
- **Leiden schedule (C26)**: sub-rounds = `clamp(next_pow2(m / 65,536), 4, 1024)`
  (`crates/everygraph-community/src/level.rs:584`). The result is deterministic for a given
  graph, but adding edges can change the round count and so the partition. Not a defect;
  users comparing runs on two versions of a graph should know it. [V]

## 6. Front-end limits

- **C27. CLI on directed graphs.** `everygraph run` reads the out-lists only
  (`crates/everygraph-cli/src/run.rs:370-383`, `Lanes::out`). On a directed file, which holds
  its in-lists by default, `run pagerank` is refused with "it needs the in-adjacency, which
  this file does not hold" (`run.rs:362`, via `run::run` → `unsupported`), and
  `bfs --direction in|both` with "They need the in-adjacency, which no graph file holds yet"
  (`crates/everygraph-cli/src/run.rs:200-203`). Both reasons are false for such a file.
  m8-15 (#274) owns the fix; the false text is its known
  state. [V]
- The CLI does not use the planner: no regime choice, no refusal before work, the
  mapped compressed source with default settings for every run
  (`crates/everygraph-cli/src/run.rs:370-383`; #247). So the planner's cliffs above apply to
  Python only. [V]

## 7. What would remove the largest cliffs

| Cliff | Smallest change that removes it | Evidence it would work | Cost |
|---|---|---|---|
| C1 | per-node state through `SegVec` slices per block, not one slice (the drivers already cut blocks by node count) | segmented random access cost 1.71–1.84× at 2^16-element segments; 1 GiB segments not measured | the measurement of #169, then a change in `one_segment` users |
| C2 | refuse in `unsupported` when weights exceed one segment, with the right text (a stop-gap); then read weights per block | the code path is short | small |
| C4 | a second stream for the in-lists under the same brand (`Plan::with_pair` exists) | WCC already streams | medium |
| C5, C3 | compare the `seconds` of the candidate plans | the estimates exist | small, but the time model must first be checked (C11, C12, SPREAD) |
| C16 | cause analysis first (r1-ooc); the lab's ~1.08× shows the gap is not intrinsic | lab vs product, different variants | profiling |
| C17 | measure sampled vs one-pass WCC streamed from a cold drive, then let the plan choose | both forms exist and are tested | one experiment |

## Appendix: commands of the [M] rows

Build: `crates/everygraph-py` with `maturin develop --release` into a scratch virtualenv
(`CARGO_BUILD_JOBS=4`, `nice -n 19`, `systemd-run --user --scope -p MemoryMax=16G -p
MemorySwapMax=0`), at `3ca779a7`, 2026-11-30. Every run below ran under the same scope.
The machine was not idle-gated; only pass/fail and counts are reported.

Inputs (scratch, deleted after the run):
- ring lattice: `awk -v n=$n 'BEGIN{print "0 1"; for(i=0;i<n;i++){for(j=1;j<=8;j++){print i, (i+j)%n}}}'`
  for n = 8,000,000 and 8,400,000 (the first line repeats the pair 0–1);
- path: `awk 'BEGIN{for(i=0;i<134217729;i++) print i, i+1}'`.

C2 script (`python -I c2.py ring-$n.txt ring-$n.eg`):

```python
import sys, time, os
import everygraph as eg
src, out = sys.argv[1], sys.argv[2]
if not os.path.exists(out):
    eg.read(src, directed=False, out=out, progress=False)
g = eg.open(out, memory="12GB")
print(g.pagerank(max_iter=2, tol=0.0, dry_run=True, progress=False))
try:
    g.pagerank(max_iter=2, tol=0.0, progress=False); print("OK")
except Exception as e:
    print("ERROR", repr(e))
```

Output, n = 8,400,000: the plan says `fits peak 1.4 GB of 12.0 GB budget … weight edges`;
the run raises `EverygraphError('pagerank() failed: not a graph: node state longer than
one segment, which this version does not run; https://github.com/everygraph-org/everygraph/issues/169
lifts this limit. Nothing was changed.')`. With `precision="low"` the same error;
with `weight=False`, and `degrees()`, no error. n = 8,000,000: no error.

C1 script: `eg.read(path, directed=False, …)` (5.4 s), then `degrees()`, `components()` and
`pagerank(weight=False, precision="low", max_iter=1)`, each with `dry_run=True` and without.
All six calls raise `Unsupported('… it needs per-node state of more than one segment (more
than 134,217,728 nodes) …')`.
