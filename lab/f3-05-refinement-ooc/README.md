# f3-05 — refinement out of core: options B and D against today's rule (#532)

Question: how should deterministic Leiden's refinement read a graph that does not fit?
Today's rule draws a sub-round per node, so a pass reads each 4 KiB frame in many
sub-rounds (about 21.8 stores per pass on Friendster at 8 GiB, FINDINGS § F3-02). Options
B and D of `docs/research/review-2026-12/r3-communities/synthesis.md` § 2 read about one
and two stores. Do they keep today's quality?

**Label: exploratory** (CLAUDE.md § 3). Modularity, community counts, hashes and bytes
read do not depend on load and are quotable. Times are ratios to today's rule, paired by
seed (each seed is one round, arms in rotated order); other agents ran builds during the
runs (load recorded per row).

## What was built (lab only, `arms.patch`)

`arms.patch` applies to `everygraph-community` at the commit named in "Method". It adds
`src/level/arms.rs` and chooses the refinement by `EG_REFINE` in the deterministic mode
with greedy refinement (undirected, no skews). Local moving, aggregation and the split
are the product's.

- `today`: the product's rule, a sub-round drawn per node.
- `b` (option B): refinement draws a sub-round per block of local moving (the same blocks
  of at most `E` entries, ADR 0015 "Amendment"; drawn by `LEIDEN_REFINE_ROUND`). In a
  sub-round each block runs on one worker: it visits its nodes in id order and applies
  each join at once to a block-local overlay (its nodes' refined communities, and what it
  added to each refined mass). Other blocks see the state frozen at the sub-round's
  start. At the end every join is committed, except a join into a node that itself
  joined another community in the same sub-round (today's rule, now across blocks only).
  A block's result depends only on the frozen state and its own order, so the result
  does not depend on threads or the source. The sub-round's lists are announced to the
  source at its start (read-ahead).
- `d` (option D, pLeidenR, `gilbert-2026-pleiden` § V-B, Algorithm 6): one scan picks for
  each node one neighbour inside its community with a positive gain, drawn with
  probability proportional to the edge's weight (a seeded draw); a seeded rank keeps the
  edges that point to a lower rank, and a node left alone is flipped above every other
  node in reverse order (the paper's `2K − f`), which keeps its edge; pointer jumping
  finds each tree's root; a second scan sums each node's weight to the members of its
  tree of lower rank; each tree, sorted by rank, keeps its longest prefix in which every
  join has a positive gain, and the rest stay alone. Two scans in storage order, no
  sub-rounds. Every refined community is a connected prefix of a tree.
- `dbest`: `d` with the neighbour of the largest gain instead of a drawn one.
- The bench (`examples/leiden_bench.rs`) adds `refine_bytes` (bytes read from the file
  while refinement runs) to `--source cached`, and `extract --eg FILE --out STORE`, which
  copies a graph file's `adjacency.out` into a store.

Not built: option E (a seeded relabelled working copy). It is compared through its
recorded lab numbers (FINDINGS § M1-02) and arithmetic, labelled.

## Method

The rows were taken with the patch applied at `6c4d98ab` (`bin/lb1`); the full runs
through the cache (`res_sources`) with the same patch rebased to `76fa722a` (`bin/lb2`).
The patch differs only in line offsets, and the hashes of the two builds agree (below).
Build: `git apply arms.patch`, then
`cargo build --release -p everygraph-community --example leiden_bench`.

- Stores: `leiden_bench encode --graph CSR --out STORE` for web-google, roadNet-CA, lj,
  orkut (16 GiB) and twitter-sym (32 GiB); `leiden_bench extract --eg
  com-friendster.eg --out STORE` for Friendster (8 GiB).
- Plans: `gen_<name>.py > plan_<name>.txt`, then `run.py BINARY plan_<name>.txt
  res_<name>.jsonl`. Each case runs under `systemd-run --user --scope -p MemoryMax=LIMIT
  -p MemorySwapMax=0`, with `EG_REFINE=ARM`.
  - `quality`: 16 threads, seeds 1–7, one and three iterations, arms rotated per seed
    (8 GiB; twitter-sym one iteration at 32 GiB, seeds 1–3 first, then 4–7).
  - `hash`: seed 1, one iteration, 1 and 4 threads (16 threads come from `quality`).
  - `bytes`: level 0 only (`--levels 1`), `--source cached`, direct reads, K = 64, a
    cache of a quarter of the store (`--cache-mib`), seed 1, 16 threads, 8 GiB
    (twitter-sym 16 GiB); `louvain` is refinement off.
  - `friendster`: the same at 8 GiB with 2.5 GiB of frames, without `--seed` (the
    bench's seed 0), two rounds.
  - `sources`: every level through the cache, seed 1, 16 threads (B also 4), 16 GiB.
- Tables: `analyze.py res_quality.jsonl` (Q, time ratio, counts), `quotient.py
  res_quality.jsonl` (level-1 entries), `show_bytes.py res_bytes.jsonl` (stores read).
- The rows are in `bench/results/refinement-ooc/exploratory/20261201-*.jsonl`
  (`res_<name>` → `20261201-<name>`).

## Results (exploratory; load 3–52 per row)

**Bytes, level 0 through the block cache.** Stores read (bytes ÷ the store's data
part); "refinement" is the bytes read while refinement runs (one pass at level 0):

| Graph (store) | Limit | Today: refinement / total | B | D | dbest | Refinement off: total |
|---|---|---|---|---|---|---|
| web-google (0.02 GB) | 8G | 21.24 / 28.51 | 1.04 / 8.29 | 1.95 / 9.23 | 1.97 / 9.25 | 6.26 |
| roadNet-CA (0.01 GB) | 8G | 37.31 / 56.65 | 1.22 / 20.38 | 1.77 / 20.95 | 1.86 / 21.16 | 18.26 |
| lj (0.15 GB) | 8G | 60.03 / 69.38 | 1.04 / 10.35 | 1.96 / 11.31 | 1.97 / 11.32 | 8.32 |
| orkut (0.48 GB) | 8G | 25.09 / 34.43 | 1.05 / 10.43 | 1.96 / 11.37 | 1.95 / 11.33 | 8.38 |
| twitter-sym (4.75 GB) | 16G | 24.49 / 30.60 | 1.04 / 7.17 | 1.96 / 8.13 | 1.96 / 8.13 | 5.13 |
| Friendster (10.32 GB), 2 rounds | 8G | 21.53–21.65 / 28.62–28.74 | 1.01 / 8.11 | 1.89–1.96 / 9.00–9.10 | 1.90–1.96 / 8.96–9.06 | 6.12 |

Friendster in GB: today 295.4 and 296.7, B 83.7 (both rounds), D 92.9 and 94.0, dbest
92.5 and 93.5, refinement off 63.1 and 63.2. Refinement alone: today 222–223 GB, B 10.4,
D 19.5–20.2. D reads more in whole scans (50 GB against 30 GB) because it scans twice.
Peak RSS 6.78–6.93 GiB for every arm with refinement (5.86 off). Time ÷ today, paired
by round: B 0.37 and 0.41, D 0.38 and 0.39. At level 0 every arm gives the same
partition (`d6e3ae5f3626bed9` on Friendster): the output of one level is local moving's,
and refinement changes only the next level.

**Quality in RAM** (`analyze.py`; 16 threads; median [min, max] over 7 seeds; "against
today" places the median in today's range; time ÷ today is paired by seed; "refined" is
the community count after refinement at level 0; "capped" the levels at the sweep cap):

| Graph | Iter. | Arm | Q | Against today | Time ÷ today | Refined at level 0 | Capped | Communities | Disconnected |
|---|---|---|---|---|---|---|---|---|---|
| web-google | 1 | today | 0.97757 [0.97746, 0.97760] | – | 1 | 210,096 | 0 | 3,084 | 0 |
| web-google | 1 | b | 0.97757 [0.97751, 0.97761] | in | 1.04 [0.95, 1.07] | 208,972 | 0 | 3,096 | 0 |
| web-google | 1 | d | 0.97740 [0.97737, 0.97745] | **below** | 0.92 [0.71, 0.95] | 177,043 | 0 | 3,001 | 0 |
| web-google | 1 | dbest | 0.97751 [0.97749, 0.97753] | in | 0.90 [0.85, 0.96] | 212,053 | 0 | 3,038 | 0 |
| web-google | 3 | today | 0.97812 [0.97809, 0.97812] | – | 1 | 210,096 | 0 | 3,087 | 0 |
| web-google | 3 | b | 0.97812 [0.97809, 0.97813] | in | 1.01 [0.79, 1.04] | 208,972 | 0 | 3,098 | 0 |
| web-google | 3 | d | 0.97805 [0.97802, 0.97806] | **below** | 0.96 [0.76, 0.98] | 177,043 | 0 | 3,007 | 0 |
| web-google | 3 | dbest | 0.97807 [0.97804, 0.97808] | **below** | 0.89 [0.73, 0.92] | 212,053 | 0 | 3,041 | 0 |
| roadnet-ca | 1 | today | 0.99213 [0.99209, 0.99215] | – | 1 | 921,475 | 9 | 3,114 | 0 |
| roadnet-ca | 1 | b | 0.99232 [0.99228, 0.99234] | above | 0.99 [0.91, 1.15] | 900,480 | 8 | 3,026 | 0 |
| roadnet-ca | 1 | d | 0.99230 [0.99229, 0.99234] | above | 0.90 [0.76, 0.95] | 865,075 | 8 | 3,015 | 0 |
| roadnet-ca | 1 | dbest | 0.99232 [0.99227, 0.99238] | above | 0.90 [0.74, 0.91] | 864,751 | 8 | 3,021 | 0 |
| roadnet-ca | 3 | today | 0.99316 [0.99312, 0.99318] | – | 1 | 921,475 | 10 | 3,045 | 0 |
| roadnet-ca | 3 | b | 0.99317 [0.99315, 0.99318] | in | 0.89 [0.81, 0.93] | 900,480 | 10 | 3,014 | 0 |
| roadnet-ca | 3 | d | 0.99288 [0.99287, 0.99291] | **below** | 0.76 [0.72, 0.79] | 865,075 | 8 | 3,015 | 0 |
| roadnet-ca | 3 | dbest | 0.99310 [0.99303, 0.99314] | **below** | 0.79 [0.76, 1.11] | 864,751 | 10 | 3,016 | 0 |
| lj | 1 | today | 0.75250 [0.74644, 0.75630] | – | 1 | 1,236,338 | 0 | 1,468 | 0 |
| lj | 1 | b | 0.75211 [0.74611, 0.75656] | in | 0.96 [0.71, 1.07] | 1,177,578 | 0 | 1,477 | 0 |
| lj | 1 | d | 0.74384 [0.74116, 0.75098] | **below** | 0.86 [0.75, 1.00] | 884,503 | 0 | 1,395 | 0 |
| lj | 1 | dbest | 0.74829 [0.74413, 0.75444] | in | 0.94 [0.74, 1.14] | 1,296,143 | 0 | 1,415 | 0 |
| lj | 3 | today | 0.77015 [0.76573, 0.77103] | – | 1 | 1,236,338 | 1 | 1,292 | 0 |
| lj | 3 | b | 0.77027 [0.76562, 0.77099] | in | 1.00 [0.92, 1.24] | 1,177,578 | 0 | 1,326 | 0 |
| lj | 3 | d | 0.75995 [0.75943, 0.76398] | **below** | 0.85 [0.81, 0.91] | 884,503 | 0 | 1,291 | 0 |
| lj | 3 | dbest | 0.76769 [0.76336, 0.76824] | in | 0.93 [0.88, 0.95] | 1,296,143 | 0 | 1,270 | 0 |
| orkut | 1 | today | 0.67359 [0.66424, 0.67962] | – | 1 | 663,469 | 0 | 27 | 0 |
| orkut | 1 | b | 0.67163 [0.66681, 0.67990] | in | 0.99 [0.92, 1.03] | 614,659 | 0 | 30 | 0 |
| orkut | 1 | d | 0.66477 [0.65029, 0.67234] | in | 0.83 [0.74, 0.89] | 630,577 | 0 | 27 | 0 |
| orkut | 1 | dbest | 0.66935 [0.65159, 0.67567] | in | 0.78 [0.66, 0.85] | 620,960 | 0 | 27 | 0 |
| orkut | 3 | today | 0.68790 [0.68270, 0.69390] | – | 1 | 663,469 | 0 | 26 | 0 |
| orkut | 3 | b | 0.69352 [0.68624, 0.69429] | in | 1.01 [0.80, 1.28] | 614,659 | 0 | 29 | 0 |
| orkut | 3 | d | 0.68202 [0.66753, 0.69051] | **below** | 0.81 [0.65, 0.88] | 630,577 | 0 | 26 | 0 |
| orkut | 3 | dbest | 0.68558 [0.66678, 0.69197] | in | 0.79 [0.60, 0.89] | 620,960 | 1 | 27 | 0 |
| twitter-sym | 1 | today | 0.47802 [0.47675, 0.48036] | – | 1 | 7,365,155 | 0 | 2,936 | 0 |
| twitter-sym | 1 | b | 0.47789 [0.47480, 0.48014] | in | 1.00 [0.77, 1.09] | 7,138,884 | 0 | 2,879 | 0 |

- **twitter-sym**: with seeds 1–3, B's median 0.47667 was below today's range
  (0.47675–0.47829); with 7 seeds it is inside (0.47789 in 0.47675–0.48036; today's
  median 0.47802). The first run of today, seed 6, was killed (SIGKILL, exit −9) while
  other jobs used the machine; its peak in the other runs is 26–27 GiB of 32. Re-run
  alone with the same plan line, it completed (both rows are in the file; `analyze.py`
  uses the completed one); its time ratio is therefore not from a rotated round. Every D and dbest run of twitter-sym ended with
  SIGKILL under the 32 GiB limit on a loaded machine (which killer was not recorded).
  Paired by seed, B is lower than today on 5 of 7 seeds (mean −0.085%, worst −0.47%,
  seed 2); seeds 4–7 were added after seeds 1–3 (optional stopping).
- **Level-1 quotient entries** (`quotient.py`, median over seeds, one iteration, ÷ today):
  web-google B 0.99, D 0.90, dbest 1.10; roadNet-CA 0.99, 0.96, 0.96; lj 0.88, 1.12,
  1.35; orkut 0.87, 2.63, 2.64; twitter-sym B 0.95. A D run on twitter-sym stopped
  after two levels (`--levels 2`, seed 1) has a level-1 quotient of 1,596,107,192
  entries against today's 1,067,135,957 (1.50×) and a peak RSS of 33.6 GB
  (`20261201-twitter-sym-d-two-levels.json`).
- **Hashes** (`res_hash`, `quality` seed 1): one hash per graph and arm at 1, 4 and 16
  threads on web-google, roadNet-CA, lj, orkut (all four arms) and twitter-sym (today
  and B). The full runs through the block cache (`res_sources`, built from `76fa722a`)
  give the raw source's hash in all 20 cases: four graphs × today, B, B at 4 threads, D,
  dbest. Today's hash is the product's (lj seed 1 `14732a6849aafc89`, ADR 0015).

**Not done.** Greedy refinement on undirected graphs only (randomized and directed
refinement go to `m4-04-ooc-leiden`). Option E was not built (its lab numbers are FINDINGS § M1-02). No run at
three iterations on twitter-sym, none on sk-2005, and no budget below a quarter of the
store. D was not tried with more scans or a second pick per node.

**Decision** (ADR 0015, second amendment): option B, in RAM and out of core;
`m4-04-ooc-leiden` builds it. D is rejected: below today's range on 6 of 8 cells (dbest
2), two scans per pass, a level-1 quotient up to 2.6× larger. E stays the escape hatch.
