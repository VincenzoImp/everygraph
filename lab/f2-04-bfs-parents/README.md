# f2-04-bfs-parents — BFS parents found during the traversal

Issue #437 (`plan/issues/f2-04-bfs-parents.md`) and the long-chain criterion of #438
(`plan/issues/f2-05-kernel-gaps.md`). All numbers are **exploratory**: the host was shared
by about ten agents, load average 20 to 240 during the runs (each row of the result
files holds the load at its start). Absolute times are not results; the in-process
ratios and the counts are.

## What changed in the product

- `Traversal::step` hands `claim` the frontier node that reaches the claimed node. BFS
  keeps the smallest: a top-down step does an atomic minimum on the parent, and a node
  claimed in the step stays open to the other frontier nodes of the step; a bottom-up
  step takes the first frontier node of the in-list, the smallest in a sorted list. The
  third pass over every reached node's list is gone.
- `NodeSet` marks are a 64-ary tree of levels up to one word. Listing and clearing a set
  visit only the marked words of each level; before, every round read `n / 2^18` words
  twice, whatever the frontier.

## Harness

`src/main.rs` (`f204`): one process, one symmetric CSR of the dataset registry, BFS from
each source of a file, 16 threads unless said. Arms, in turn per source, the first arm
rotating with the round: `found` (the product kernel with parents), `pass` (the
traversal without parents, then the old third pass, verbatim from
`2bff9311:crates/everygraph-kernels/src/traversal.rs`), `hops` (no parents). It panics if
`found` and `pass` give other parents on any source, and prints the drivers' lists and
entries (`Plan::work`) and the levels per source. `--arms found,hops` runs only those
arms (the frontier-layer A/B of #670 uses it). `ab.sh` alternates `f204` built at `2bff9311` (`base`) and on the
branch (`new`) with GAP's `bfs` (`OMP_NUM_THREADS=16`, 64 SourcePicker sources;
europe-osm: 2 trials from its first source), raw CSR in the heap for both, kernel in
process, generic build. `summary.py results orkut roadnet-ca europe-osm` prints the
ratios. `path.py K` writes the path of `2^K` nodes.

## Results

**Same parents** (`results/identity.jsonl`): on roadNet-CA and orkut, GAP's 64 sources,
at 1, 3 and 16 threads, `found` and `pass` give the same parents on every source (the
harness asserts it per source), and the hash of all parents is the same at every
thread count (roadNet-CA `b86197767b9af59e`, orkut `cf2fdd567d3eb4dd`). The oracle corpus
(`tests/oracle.rs`, `check_parents`) and the committed parent hashes of
`everygraph-determinism/tests/read_modes.hashes` pass unchanged.

**Work** (counts, per source, `Plan::work`):

| graph | entries, third pass | entries, found | lists, third pass | lists, found |
|---|--:|--:|--:|--:|
| orkut | 319,021,035 | 84,650,869 | 6,479,904 | 3,407,463 |
| roadNet-CA | 11,065,655 | 5,544,879 | 3,924,165 | 1,967,138 |
| europe-osm | 216,218,807 | 108,109,487 | 101,824,126 | 50,912,108 |

**Time, in process** (`results/ab-*.jsonl`, 5 rounds, median [min, max] of the per-round
ratios, 16 threads, raw CSR in the heap, u32 ids, exact):

| graph | found / pass (old kernel) | found / hops (cost of parents) |
|---|---|---|
| orkut | 0.26 [0.24, 0.28] | 1.18 [1.14, 1.23] |
| roadNet-CA | 1.05 [1.03, 1.10] | 1.17 [1.13, 1.26] |
| europe-osm | 1.04 [0.96, 1.30] (2 sources) | 1.11 [1.02, 1.24] |

On orkut the third pass was three quarters of the time. On the road graphs `found` is
not faster than the old kernel in time (it reads half the entries): the levels' own
cost dominates (below), and a top-down step now also offers each frontier node to the
nodes claimed in the same step.

**Against GAP** (same runs, separate processes, interleaved): the ratios move with the
load by more than their own size (GAP's roadNet-CA mean per source ranged from 14 ms to
186 ms between rounds), so only the least loaded rounds are quoted, as indications:
orkut `found` 1.29× GAP (round 4, load 140) where the old kernel was 5.0×; roadNet-CA
`found` 2.6× GAP (round 5, load 89); europe-osm 3.3× GAP (round 1, load 78). The
like-for-like official number is for the window of `f2-99-close` (`bench/specs/
references.toml`, cases `bfs-eg` and `bfs-gap`).

**Long chains** (`results/paths.txt`, a path from its first node: one node per level,
`n` levels, 16 threads, 3 rounds):

| graph | base, s | new, s |
|---|---|---|
| path-20 (1,048,576 levels) | 0.05–0.10 | 0.06–0.12 |
| path-24 (16,777,216 levels) | 2.4–4.2 | 1.0–1.7 |
| path-26 (67,108,864 levels) | 30–44 | 4.3–5.8 |

Before, a level cost more as `n` grew (about 50 ns at 2^20 nodes, 500 ns at 2^26): a
profile of path-24 put 36% of the time in `NodeSet::drain_into` and 32% in
`Marks::clear`, each reading `n / 2^18` words per round. Now a level costs about the same
at every `n`. At 2^20 nodes it costs about 39 instructions more than before
(`perf stat -e instructions:u`, 1 thread, 3 × 2^20 rounds: 4.397·10^9 against
4.514·10^9), 10–20% of the time of such a level. k-core on the paths was already fast
(path-26: 1.3–2.1 s before, 1.0–3.1 s after, eg-driver): the path-29 k-core that did
not finish in 10 minutes (PR #551) was not reproduced in memory; path-29 needs more than
the 8 GB limit of this work.

## The remaining gap on road graphs

europe-osm has 20,116 levels from its first source; the median level has 1,214 frontier
nodes, the largest 13,404 (a trace of the push steps). A level of a few thousand nodes
of degree 2 is about 10 µs of work on one core, and each one forks the frontier driver
into groups of 256 nodes and drains the next set. A profile of the old kernel on
europe-osm (load 4) gave 33% of the time to rayon's scheduling (`wait_until_cold`,
epoch pins, `sched_yield`), 12% to `NodeSet::insert` (workers that set bits of the same
words of a road graph's clustered ids), 10% to the parallel drain, which starts
`n / 2^18` tasks once more than 1,024 words are marked. GAP's top-down step pushes to
per-thread queue buffers and pays one OpenMP barrier per level. Running a frontier of at
most `RUN_ENTRIES` entries on the calling thread was tried and dropped: on roadNet-CA it
was 1.65× slower (median of 5 rounds, loaded). The cause is filed as a proposed issue
(the per-level cost of the frontier layer on graphs of many small levels).
