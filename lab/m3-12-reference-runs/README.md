# m3-12 — reference runs: Everygraph against the best-known kernel codes (#55, #265)

Question: on this machine, how do Everygraph's production kernels compare with the best
tools — GAP, GBBS, ConnectIt, Parallel-KCore, PASGAL, the COST line, NetworKit,
python-igraph, GVE-Leiden — on the same graphs, inputs and thread counts?

**There are no speed ratios between tools here.** Such a ratio is a result only from an
official run on an idle machine, with intervals (CLAUDE.md § 3; #265): exploratory
rounds on this shared machine changed the sign of one between rounds (#265 quotes it).
The official orkut run is `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`;
[`bench/results/README.md`](../../bench/results/README.md) gives its times and ratios.

What this directory holds, all independent of the machine's load:

- **validated outputs**: every tool's result checked against Everygraph's (below);
- **memory peaks** of one run of each orkut, roadnet-ca, web-google and Friendster case;
- two same-code A/B ratios (below), and the method, in `bench/specs/references.toml`.

## Official commands

The window's commands, in order, are in the header of `bench/specs/references.toml`:
preparation before the window (builds, conversions, downloads), then validation, the
timed cases of every graph, Friendster, `-march=native` against generic, the capacity
curve, and the order check. The orkut window already ran (the review's experiment F4:
every reference tool, validated, 6 repetitions):
`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`.

Duration, estimates from exploratory passes on a loaded machine: one repetition of the
orkut cases took 32 min (`results/once.jsonl`); one of the forest-20, rmat-20-a570,
uk-2005 and europe-osm cases took 38 min (`results/once-families.jsonl`, with the two
SSSP cases on europe-osm stopped after 3 min each: they can take up to the spec's
40-minute timeout). The whole spec at 6 repetitions is therefore more than 10 h (an
extrapolation: lj, roadnet-ca, web-google and twitter-sym were not timed in these
passes). The native cases took 23 min and the order check 6 min.

## Method

`bench/specs/references.toml` holds every rule; in short:

- **Same input.** The raw CSR that `everygraph-bench export` writes from each graph
  file (`export/<graph>`: symmetric, sorted, no self-loops, the graph file's node ids;
  `bench/README.md`, "Inputs"), converted once to each tool's format by
  `bench/runners/run.py convert`. No graph has isolated vertices (counted from
  `offsets.u64`):

  | graph | family | n | undirected edges | isolated |
  |---|---|---|---|---|
  | lj | social | 3,997,962 | 34,681,189 | 0 |
  | orkut | social | 3,072,441 | 117,185,083 | 0 |
  | roadnet-ca | road | 1,965,206 | 2,766,607 | 0 |
  | web-google | web | 875,713 | 4,322,051 | 0 |
  | forest-20 | many components (190,391; the largest 0.9%) | 1,048,576 | 1,263,881 | 0 |
  | rmat-20-a570 | R-MAT, a = 0.57 | 645,696 | 15,700,585 | 0 |
  | twitter-sym | social | 41,652,230 | 1,202,513,046 | 0 |
  | uk-2005 | web, crawl order | 39,454,463 | 783,027,125 | 0 (5,462 dropped) |
  | europe-osm | road | 50,912,018 | 54,054,660 | 0 |
  | friendster | social | 65,608,366 | 1,806,067,135 | 0 |

  twitter-sym and web-google are the union of the out- and in-lists of their directed
  graph files; uk-2005 also drops the 5,462 nodes its crawl leaves without a link, with
  the order of the others kept. Every export but twitter-dir and twitter-dir-in (which
  drop 298 self-loops) and uk-2005 (no graph file yet: the product reads no BVGraph)
  equals, byte for byte, the CSR the earlier runs read; on orkut
  Everygraph's result hashes equal those of the official window
  (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`).

- **Same work.**
  - PageRank: f64, damping 0.85, 20 iterations, tolerance 0. GAP's damping and 1/n
    constants stay f32 (only its `ScoreT` is double), which is why its L1 distance to
    ours is about 4e-8 and the others' about 1e-16.
  - BFS and SSSP: from the same 64 seeded non-zero-degree sources, GAP's own
    (`gap_sources.cc` prints SourcePicker's list). BFS returns parents (Everygraph, GAP,
    GBBS, igraph) or distances (PASGAL, NetworKit).
  - SSSP costs: every tool gets the cost of the undirected pair, an integer from 1 to
    255 drawn from {min(u, v), max(u, v)} (`pair_costs` in `run.py`). A graph with equal
    costs both ways stays symmetric, so PASGAL keeps its pull step. Precision: f64
    (Everygraph, GAP with `WeightT = double`) and integers (GAP int32, PASGAL uint32);
    integer sums are exact in both, so the distances are equal. Everygraph computes its
    bucket width once, before the timed searches; GAP's Δ = 2 came from an untimed sweep.
    On twitter-sym there is no f64 GAP: its 16-byte records would need 38 GB.
  - Leiden: 2 Leiden iterations for the lab Leiden, NetworKit's `ParallelLeiden` and
    igraph, each tool's defaults otherwise. GVE-Leiden has no iteration count and runs to
    its own convergence. The settings are not equal, so the communities group gives no
    time ratio: each time stands next to its modularity and that modularity's spread
    over the repetitions (`tables.py --times`).
- **Same statistic.** Every process runs a whole-graph kernel 5 times and reports the
  median. It runs a search once per source and reports the mean, and runs Leiden once.
  The harness repeats the process.
- **Same flags.** Every C++ tool and Everygraph without `-march=native` /
  `target-cpu=native` (`bench/references/build.sh generic`; GBBS's makefile flag
  removed), each with its own optimization level (`-O3`; Rust release with fat LTO).
- **Placement.** Every process runs under `bench/references/pin.sh` on the 16 physical
  cores (`taskset -c 0-15`). OpenMP threads (GAP, NetworKit, GVE) are bound one per
  core; Rayon and Parlay threads (Everygraph, the lab Leiden, GBBS, ConnectIt,
  Parallel-KCore, PASGAL) keep only the mask, because those runtimes have no such
  binding. Each row's `placement` condition says which.
- **Storage stated.** GBBS maps its graph file (`-b`); the lab Leiden maps the CSR;
  every other tool reads the graph into the heap. Load time is apart from kernel time
  where the tool reports it.

## Validated outputs

`bench/runners/run.py validate` runs each tool once at 16 threads, its result written
out, and compares it with Everygraph's:

- the partition into components (labels renumbered by first appearance);
- every core number;
- every distance from the first of the 64 sources (a parent array is turned into depths,
  and every parent must be a neighbour);
- PageRank by L1 distance (at most 1e-6);
- triangle counts between the tools (Everygraph has no triangle kernel);
- Leiden and Louvain: each modularity within 0.10 of the best tool's on the graph. The
  partitions legitimately differ: the working tools lie up to 0.049 below the best
  (GVE-Leiden f64 on orkut), and a broken run falls far below. The validation run's
  checks were made with a floor of 0.05, which every tool passed; the files show the
  floor of 0.10, computed from the same modularities.

The 1-thread rows are not validated; these kernels' outputs do not depend on the thread
count. A `validate` case fails when a check fails or is skipped (`invalid` and `skipped`
must be 0), and `tables.py` drops every row whose tool did not pass the last
validation of its graph and kernel (`test_tables.py`). Results:
`results/validation-<graph>.json` (one line each, as `run.py validate` prints it), from
the spec's `validate` cases (rows: `results/validate.jsonl`; forest-20, rmat-20-a570
and europe-osm: `results/validate-families.jsonl`, exploratory, 16 GiB). uk-2005's
validation ran out of 16 GiB (the validator's arrays and a tool's graph at once): it runs
in the official window at the spec's 40 GiB. On forest-20 the first source reaches 7
nodes: a search there checks little, the components and the core numbers check the
graph. On europe-osm the BFS has 20,130 levels; the validator computes depths by pointer
doubling, since one step per level took hours there.

| kernel | tool | lj | orkut | roadnet-ca | web-google | forest-20 | rmat-20-a570 | twitter-sym | europe-osm | friendster |
|---|---|---|---|---|---|---|---|---|---|---|
| bfs | gap | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| bfs | gbbs | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| bfs | igraph | yes | yes | yes | yes | yes | yes | — | — | — |
| bfs | networkit | yes | yes | yes | yes | yes | yes | — | — | — |
| bfs | pasgal | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| cc | connectit | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| cc | cost | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| cc | gap | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| cc | gbbs | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| cc | igraph | yes | yes | yes | yes | yes | yes | — | — | — |
| cc | networkit | yes | yes | yes | yes | yes | yes | — | — | — |
| kcore | gbbs | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| kcore | igraph | yes | yes | yes | yes | yes | yes | — | — | — |
| kcore | networkit | yes | yes | yes | yes | yes | yes | — | — | — |
| kcore | pkc | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| leiden | gve-f32 | yes | yes | yes | yes | yes | yes | — | — | — |
| leiden | gve-f64 | yes | yes | yes | yes | yes | yes | — | — | — |
| leiden | igraph | yes | yes | yes | yes | yes | yes | — | — | — |
| leiden | lab | yes | yes | yes | yes | yes | yes | — | — | — |
| leiden | lab-det | yes | yes | yes | yes | yes | yes | — | — | — |
| leiden | networkit-leiden | yes | yes | yes | yes | yes | yes | — | — | — |
| leiden | networkit-plm | yes | yes | yes | yes | yes | yes | — | — | — |
| pr64 | cost | yes | yes | yes | yes | yes | yes | yes | yes | — |
| pr64 | gap | yes | yes | yes | yes | yes | yes | yes | yes | — |
| pr64 | gbbs | yes | yes | yes | yes | yes | yes | yes | yes | — |
| pr64 | networkit | yes | yes | yes | yes | yes | yes | — | — | — |
| sssp | gap | yes | yes | yes | yes | yes | yes | yes | yes | — |
| sssp | gap-f64 | yes | yes | yes | yes | yes | yes | — | — | — |
| sssp | pasgal | yes | yes | yes | yes | yes | yes | yes | yes | — |
| tc | gap | yes | yes | yes | yes | yes | yes | — | — | — |
| tc | gbbs | yes | yes | yes | yes | yes | yes | — | — | — |
| tc | networkit | yes | yes | yes | yes | yes | yes | — | — | — |

| kernel | lj | orkut | roadnet-ca | web-google | forest-20 | rmat-20-a570 | twitter-sym | europe-osm | friendster |
|---|---|---|---|---|---|---|---|---|---|
| cc | 1 components | 1 components | 2638 components | 2746 components | 190391 components | 208 components | 1 components | 1 components | 1 components |
| kcore | max core 360 | max core 253 | max core 3 | max core 44 | max core 3 | max core 613 | max core 2488 | max core 3 | max core 304 |
| bfs | 3997962 reached, max distance 14 | 3072441 reached, max distance 8 | 1957027 reached, max distance 794 | 855802 reached, max distance 15 | 7 reached, max distance 3 | 645282 reached, max distance 6 | 41652230 reached, max distance 15 | 50912018 reached, max distance 20130 | 65608366 reached, max distance 22 |
| sssp | 3997962 reached, max distance 1156 | 3072441 reached, max distance 600 | 1957027 reached, max distance 91320 | 855802 reached, max distance 1556 | 7 reached, max distance 344 | 645282 reached, max distance 515 | 41652230 reached, max distance 1256 | 50912018 reached, max distance 2.5447e+06 | — |
| tc | 177820130 triangles | 627584181 triangles | 120676 triangles | 13391903 triangles | 180626 triangles | 423865535 triangles | — | — | — |

"—": not run there. NetworKit and igraph run only on the medium graphs. Triangles
and Leiden do not run on the big ones. Friendster runs components, k-core and BFS only.
The second table gives Everygraph's values, which every tool above matches.

GBBS's PageRank is validated after a one-line patch (`build.sh`): it zeroes `p_curr`
while it sums the change and then swaps, so at the iteration cap its result is in
`p_curr`, not in the `p_next` it returned. Unpatched, its output was all zeros: L1
distance to ours 1 (`results/first-check-lj.json`, with the builds of that first check).
The patch does not change the timed iterations. igraph's PageRank is not run: it is PRPACK's exact solve, not 20
iterations.

## Memory peaks (one run of each case)

From the cgroup of each run (`results/once.jsonl`: exploratory harness rows of every
case of orkut, roadnet-ca, web-google and Friendster, all `ok`; the table shows orkut at
16 threads and Friendster). The SSSP, COST-line, GBBS PageRank and Leiden rows come from
a second pass at revision 83167c3, after their commands changed; the others are from
revision a6cd2c9, whose commands for them are the same. `anon` is the heap. `memory.peak` adds
the page cache charged to the run, which depends on which run read a file first, so
`anon` is the column to compare. GBBS's `anon` holds the graph even though it maps the
file. The Python tools include the interpreter and the arrays they build the graph
from. The CSR itself is 0.90 GiB (orkut) and 13.9 GiB (Friendster). Only rows whose tool
passed its validation are shown.

| case | anon peak GiB | memory.peak GiB |
|---|---|---|
| pagerank-eg/graph=orkut/t16 | 1.02 | 1.03 |
| pagerank-gap/graph=orkut/t16 | 1.88 | 1.89 |
| pagerank-networkit/graph=orkut/t16 | 6.26 | 6.28 |
| cc-eg/graph=orkut/t16 | 0.96 | 0.96 |
| cc-gap/graph=orkut/t16 | 1.84 | 1.87 |
| cc-gbbs/graph=orkut/t16 | 1.07 | 1.09 |
| cc-connectit/graph=orkut/t16 | 1.06 | 1.07 |
| cc-networkit/graph=orkut/t16 | 6.26 | 6.28 |
| kcore-eg/graph=orkut/t16 | 1.04 | 1.04 |
| kcore-gbbs/graph=orkut/t16 | 1.16 | 1.16 |
| kcore-pkc/graph=orkut/t16 | 2.40 | 2.42 |
| kcore-networkit/graph=orkut/t16 | 6.26 | 6.28 |
| bfs-eg/graph=orkut/t16 | 0.98 | 1.85 |
| bfs-gap/graph=orkut/t16 | 1.85 | 1.92 |
| bfs-gbbs/graph=orkut/t16 | 1.08 | 1.71 |
| bfs-pasgal/graph=orkut/t16 | 2.19 | 2.22 |
| sssp-eg/graph=orkut/t16 | 2.74 | 2.75 |
| sssp-gap/graph=orkut/t16 | 2.80 | 4.58 |
| sssp-gap-f64/graph=orkut/t16 | 4.55 | 8.09 |
| sssp-pasgal/graph=orkut/t16 | 2.78 | 2.81 |
| tc-gap/graph=orkut/t16 | 2.90 | 3.83 |
| tc-gbbs/graph=orkut/t16 | 1.60 | 1.85 |
| tc-networkit/graph=orkut/t16 | 8.46 | 8.51 |
| leiden-lab/graph=orkut/t16 | 2.88 | 3.00 |
| leiden-lab-det/graph=orkut/t16 | 3.16 | 3.22 |
| leiden-gve/graph=orkut/type=f32/t16 | 8.50 | 10.17 |
| leiden-gve/graph=orkut/type=f64/t16 | 10.93 | 10.95 |
| leiden-networkit/graph=orkut/t16 | 8.99 | 9.09 |
| louvain-networkit/graph=orkut/t16 | 8.50 | 8.52 |
| friendster-eg/kernel=cc/t16 | 15.16 | 22.06 |
| friendster-eg/kernel=kcore/t16 | 16.11 | 22.97 |
| friendster-eg/kernel=bfs/t16 | 15.48 | 28.70 |
| friendster-gap/kernel=cc/t16 | 28.89 | 31.29 |
| friendster-gap/kernel=bfs64/t16 | 28.85 | 40.00 |
| friendster-gbbs/kernel=cc/t16 | 16.23 | 37.42 |
| friendster-gbbs/kernel=connectit/t16 | 15.97 | 22.67 |
| friendster-gbbs/kernel=kcore/t16 | 17.04 | 22.61 |
| friendster-gbbs/kernel=bfs64/t16 | 16.20 | 21.71 |
| friendster-ucr/kernel=pkc/kcore/t16 | 37.31 | 37.41 |
| friendster-ucr/kernel=pasgal/bfs/t16 | 34.21 | 40.00 |
| friendster-cost | 14.48 | 21.19 |
| pagerank-gbbs/graph=orkut/t16 | 1.17 | 1.20 |

### The other families (one exploratory pass under 16 GiB)

`results/once-families.jsonl`: one process of every case of forest-20, rmat-20-a570,
uk-2005 and europe-osm, under 16 GiB instead of the spec's limits (the brief of this
pass); 163 of 170 `ok`. Out of memory at 16 GiB on uk-2005: Parallel-KCore, PASGAL BFS
and SSSP, Everygraph's and GAP's SSSP (the spec gives them 24 and 32 GiB). Stopped by
hand after 2.6 and 3.5 minutes: Everygraph's and GAP's SSSP on europe-osm (64 sources,
costs 1 to 255, 20,130 BFS levels): the official window needs the spec's 40-minute
timeout there. europe-osm, 16 threads, the validated tools:

| case | anon peak GiB | memory.peak GiB |
|---|---|---|
| pagerank-eg/graph=europe-osm/t16 | 2.69 | 3.15 |
| pagerank-gap/graph=europe-osm/t16 | 2.72 | 3.16 |
| pagerank-gbbs/graph=europe-osm/t16 | 4.13 | 4.16 |
| cc-eg/graph=europe-osm/t16 | 1.72 | 1.74 |
| cc-gap/graph=europe-osm/t16 | 2.27 | 2.35 |
| cc-gbbs/graph=europe-osm/t16 | 6.70 | 6.73 |
| cc-connectit/graph=europe-osm/t16 | 2.37 | 2.39 |
| cc-cost/graph=europe-osm/t1 | 1.21 | 1.22 |
| kcore-eg/graph=europe-osm/t16 | 2.42 | 2.46 |
| kcore-gbbs/graph=europe-osm/t16 | 4.33 | 4.36 |
| kcore-pkc/graph=europe-osm/t16 | 10.97 | 10.99 |
| bfs-eg/graph=europe-osm/t16 | 1.93 | 1.95 |
| bfs-gap/graph=europe-osm/t16 | 2.35 | 2.39 |
| bfs-gbbs/graph=europe-osm/t16 | 2.19 | 2.21 |
| bfs-pasgal/graph=europe-osm/t16 | 7.60 | 7.63 |
| sssp-pasgal/graph=europe-osm/t16 | 3.35 | 3.37 |


## -march=native against generic, and the order check (exploratory, a loaded machine)

Both ran once, on orkut at 16 threads, while other work kept the 1-minute load average
between 11 and 30: they show that the cases run, not a result. The official runs are in
the window of f2-99-close (the commands are in the header of `bench/specs/references.toml`).

**-march=native** (`results/native-orkut.jsonl`, run 20261201T045507Z-db130c6398f9): each
tool built both ways (`build.sh native`, `RUSTFLAGS=-C target-cpu=native`), 12 interleaved
rounds, the paired-round gate (`--compare-by flavour=generic`, δ = 1%, each interval at
99.6% so that the 13 pairs together hold 95%). The intervals are too wide for a verdict:

| case | rounds | ratio [interval] | verdict |
|---|---|---|---|
| gbbs/flavour=native/kernel=kcore | 12 | 1.047 [0.550, 1.852] | no detectable change |
| gbbs/flavour=native/kernel=pr | 12 | 0.920 [0.392, 2.250] | no detectable change |
| gap/flavour=native/kernel=pr | 12 | 0.968 [0.462, 1.425] | no detectable change |
| ucr/flavour=native/kernel=pasgal/bfs | 12 | 1.058 [0.812, 2.213] | no detectable change |
| eg/flavour=native/kernel=bfs | 12 | 1.013 [0.897, 1.297] | no detectable change |
| gap/flavour=native/kernel=bfs64 | 12 | 1.019 [0.794, 1.205] | no detectable change |
| gbbs/flavour=native/kernel=bfs64 | 12 | 1.049 [0.599, 1.301] | no detectable change |
| eg/flavour=native/kernel=kcore | 12 | 0.872 [0.727, 0.997] | no detectable change |
| eg/flavour=native/kernel=cc | 12 | 0.813 [0.590, 1.377] | no detectable change |
| eg/flavour=native/kernel=pr64 | 12 | 0.844 [0.299, 1.031] | no detectable change |
| ucr/flavour=native/kernel=pkc/kcore | 12 | 0.960 [0.872, 1.355] | no detectable change |
| gap/flavour=native/kernel=cc | 12 | 0.765 [0.293, 3.930] | no detectable change |
| gbbs/flavour=native/kernel=cc | 12 | 0.998 [0.633, 2.364] | no detectable change |

0 slower, 0 faster, 13 no detectable change, 0 not comparable.

**Consecutive against interleaved order** (#265; `results/order-consecutive-orkut.jsonl`,
run 20261201T051816Z-b5d51b8c0cf8, then `results/order-interleaved-orkut.jsonl`, run
20261201T052112Z-b5d51b8c0cf8): the same 7 cases, 6 repetitions each, first one case after
the other, then in seeded interleaved rounds. Ratio interleaved / consecutive of the
medians, 95% percentile bootstrap (`tables.py --order`). Two runs a few minutes apart on
a loaded machine: the intervals hold the order effect and the load's drift together.

| case | consecutive s | interleaved s | ratio [95% interval] | n |
|---|---|---|---|---|
| pagerank-eg/graph=orkut/t16 | 0.5975 | 0.5887 | 0.985 [0.613, 1.195] | 6, 6 |
| pagerank-gap/graph=orkut/t16 | 0.4991 | 0.5915 | 1.185 [0.849, 1.293] | 6, 6 |
| pagerank-gbbs/graph=orkut/t16 | 0.7138 | 0.6106 | 0.855 [0.727, 1.043] | 6, 6 |
| cc-eg/graph=orkut/t16 | 0.02648 | 0.01976 | 0.746 [0.557, 0.979] | 6, 6 |
| cc-gap/graph=orkut/t16 | 0.01582 | 0.01559 | 0.985 [0.788, 1.907] | 6, 6 |
| kcore-eg/graph=orkut/t16 | 0.9146 | 0.7632 | 0.834 [0.644, 1.001] | 6, 6 |
| kcore-pkc/graph=orkut/t16 | 0.5055 | 0.5978 | 1.183 [0.845, 1.313] | 6, 6 |

## The capacity curve on Friendster (exploratory, a loaded machine, up to 16 GiB)

`results/capacity-friendster.jsonl` (run 20261201T052812Z-b5d51b8c0cf8; the `capacity`
group of the spec with one run per process, one PageRank run inside Everygraph's process
instead of 3, and a 12-minute timeout, under this pass's 16 GiB). Each process ran with
its input evicted from the page cache first, so every byte it read was charged to its
cgroup: `read` is the bytes it read from storage, the peaks are `memory.stat`'s. Times
are exploratory and not to be quoted; the outcomes and the counters do not depend on
the load. `tables.py --capacity`:

| tool | kernel | budget GiB | outcome | anon peak GiB | file peak GiB | read GiB | major faults |
|---|---|---|---|---|---|---|---|
| COST line | pr | 2 | oom | 1.99 | 0.99 | 1.99 | 0 |
| COST line | pr | 4 | oom | 3.98 | 1.99 | 3.98 | 0 |
| COST line | pr | 8 | oom | 7.97 | 3.99 | 7.97 | 0 |
| COST line | pr | 16 | timeout | 15.90 | 7.98 | 13.95 | 0 |
| COST line | uf | 2 | oom | 1.98 | 0.99 | 1.99 | 0 |
| COST line | uf | 4 | oom | 3.98 | 1.99 | 3.98 | 0 |
| COST line | uf | 8 | oom | 7.97 | 3.98 | 7.97 | 0 |
| COST line | uf | 16 | 29 s | 14.48 | 7.97 | 13.95 | 0 |
| Everygraph | pagerank | 2 | refused | 0.28 | 0.13 | 0.13 | 4 |
| Everygraph | pagerank | 4 | 106 s | 2.24 | 3.22 | 194.07 | 4 |
| Everygraph | pagerank | 8 | 105 s | 2.24 | 7.22 | 118.55 | 3 |
| Everygraph | pagerank | 16 | 75 s | 2.11 | 9.74 | 9.74 | 191 |
| Everygraph | wcc | 2 | 2.53 s | 1.25 | 1.47 | 9.80 | 3 |
| Everygraph | wcc | 4 | 3.52 s | 1.25 | 3.47 | 9.78 | 3 |
| Everygraph | wcc | 8 | 2.3 s | 1.25 | 7.46 | 9.76 | 4 |
| Everygraph | wcc | 16 | 1.93 s | 1.13 | 9.74 | 9.74 | 516 |
| GAP | cc | 2 | oom | 1.99 | 0.98 | 2.01 | 0 |
| GAP | cc | 4 | oom | 3.99 | 1.98 | 3.99 | 0 |
| GAP | cc | 8 | oom | 7.98 | 3.98 | 7.97 | 0 |
| GAP | cc | 16 | oom | 15.96 | 7.97 | 15.78 | 0 |
| GAP | pr | 2 | oom | 1.99 | 0.98 | 2.01 | 0 |
| GAP | pr | 4 | oom | 3.98 | 1.98 | 4.01 | 0 |
| GAP | pr | 8 | oom | 7.97 | 3.93 | 7.99 | 0 |
| GAP | pr | 16 | oom | 15.95 | 7.98 | 15.88 | 0 |
| GBBS | cc | 4 | oom | 3.98 | 1.99 | 3.98 | 0 |
| GBBS | cc | 16 | oom | 15.90 | 7.98 | 34.71 | 175489 |
| GBBS | pr | 4 | oom | 3.99 | 1.98 | 3.97 | 0 |
| GBBS | pr | 16 | oom | 15.89 | 7.98 | 14.43 | 104 |

What it shows: Everygraph runs components from 2 GiB and PageRank from 4 GiB, streamed
below the in-memory need (194 GiB read at 4 GiB: about 20 passes over the 9.7 GiB file)
and in memory at 16 GiB (9.7 GiB read once). The heap tools (GAP, the COST line)
need the whole graph: they run out of memory at every budget up to 16 GiB, except the
COST line at 16 GiB (union-find ran; PageRank, one thread, hit this pass's 12-minute
timeout). GBBS maps its file, yet its anonymous peak reaches the limit too: it runs out
of memory at 16 GiB. Two findings on Everygraph: at 2 GiB it refuses PageRank without
naming a smallest budget (`smallest_budget_bytes` is null in the refusal); at 8 GiB the
plan stays streamed with the same 2.2 GiB anonymous peak as at 4 GiB, and only the
larger page cache lowers the bytes read (119 against 194 GiB): the budget between the
streamed need and the in-memory need is not used (f2-14-planner-adaptation,
f2-01-read-mode-residency).

## Same-code A/B ratios (exploratory, interleaved)

- **Everygraph's BFS with parents takes about 4.3 times as long as its BFS without
  them** (orkut, 16 threads, from the hub, 4 interleaved rounds of one binary;
  `results/ab-bfs-parents-orkut.txt`). The cause is in
  `crates/everygraph-kernels/src/traversal.rs`. The deterministic parent (the smallest
  node one hop closer, `docs/api-sketch.md` § 2.12) is found by a second pass over every
  reached node's whole list, with an atomic minimum per hit. That pass runs after the
  direction-optimizing traversal, which reads far fewer entries. GAP and GBBS keep the
  first parent their traversal writes. The spec times BFS with parents, as the GAP
  rules ask, so this cost is in every BFS row of the official run. It is a candidate for
  the M3 performance pass.
- **The COST line with safe indexing takes 1.2–1.3 times as long as with COST's own
  unchecked indexing** (orkut, one thread, union-find and PageRank, 3 interleaved
  rounds; `results/ab-cost-indexing-orkut.txt`). The line therefore uses the unchecked
  form, as COST does.

## What each tool runs

| tool | version | kernels | statistic | load |
|---|---|---|---|---|
| Everygraph | this branch, `bench/references/eg-driver` (the product kernels unchanged) | `pagerank` (pull, Jacobi, f64, strength included), `components::wcc` (hybrid sampling), `kcore` (Liu et al.), `traversal::bfs` (direction-optimizing, parents), `sssp` (Δ-stepping, data-rule width, f64) | median of 5; searches: mean of 64 | arrays read into the heap, timed apart |
| GAP | 941462c | `pr_spmv` (Jacobi) with `ScoreT = double`, `cc` (Afforest), `bfs` (direction-optimizing, parents), `sssp` (Δ-stepping, Δ = 2; int32, and `WeightT = double`), `tc` | its trial timer: median of 5; searches: mean of 64 | `.sg` read and built, timed apart |
| GBBS | b1a90f5 (2023-05-18, the last commit with makefiles), `gbbs_driver.cc` | `PageRank` (dense edgeMapReduce, double; the return patched), `WorkEfficientSDB14` connectivity, `JulienneDBS17` k-core, `NonDeterministicBFS` (parents), `ShunTangwongsan15` triangles | median of 5 rounds; BFS mean of 64 | binary graph memory-mapped, not timed |
| ConnectIt | in the GBBS tree | UF-Rem-CAS, k-out sampling, FindAtomicSplit, SplitAtomicOne | median of 5 | as GBBS |
| Parallel-KCore | b4966c8 (no licence: built here, never committed), `ucr_driver.cc` | `KCore::kcore()` | median of 5 | `.bin` read into the heap |
| PASGAL | f7817ba, `ucr_driver.cc` | BFS (distances), rho-stepping SSSP (uint32, symmetric) | mean of 64 | `.bin` read into the heap |
| COST line | frankmcsherry/COST d5bef75 (MIT), `bench/references/cost-line` | union-find by rank, PageRank (f64), one thread, edges in CSR order, unchecked indexing | median of 5 | arrays read into the heap |
| NetworKit | 11.3 | `PageRank` (f64, 20 iterations), `ParallelConnectedComponents`, `CoreDecomposition`, `BFS` (sequential, distances), `TriangleEdgeScore` (+ `indexEdges`), `ParallelLeiden` (2 iterations), `PLM` | median of 5 calls; BFS mean of 64; Leiden one | graph built from the CSR arrays, timed apart |
| python-igraph | 1.0.0 | `connected_components`, `coreness`, `bfs` (parents, Python lists), `community_leiden` (2 iterations) | median of 5 calls; BFS mean of 64; Leiden one | text edge list read, timed apart |
| GVE-Leiden | f741a40 | `leidenStaticOmp`, f32 and f64, its own convergence | the binary's own time, one run | MatrixMarket read by the binary |
| lab Leiden | `lab/b2-leiden`, this branch | Leiden, asynchronous and `--det`, 2 iterations | `time_s`, one run | CSR memory-mapped |

## Not done

- The official runs of every graph but orkut, of the `-march=native` cases, of the
  capacity curve and of the order check: the commands are in the header of
  `bench/specs/references.toml`, for the window of f2-99-close.
- uk-2005's validation: it needs more than the 16 GiB this pass had (the validator's
  arrays and a tool's graph at once); the spec gives it 40 GiB.
- An unbound variant (#265).
- Vertex orders other than the input order (protocol rule 1: degree, reverse degree).
- GBBS SSSP; scipy, DuckDB and the F2 query engines in this spec (they are in the
  `baselines` and `engines` specs); COST's Hilbert order; PageRank and SSSP on
  Friendster; NetworKit and igraph on the big graphs.

## Files

- `tables.py`: the tables above, from `results/validation-*.json` and harness rows
  (`python3 tables.py results results/once.jsonl`; `--times` for official rows; `--best`
  for the per-kernel table of `bench/results/README.md`; `--order` for the order check);
  `test_tables.py`: the rule that drops unvalidated rows, and the per-kernel table.
- `results/`: the validation files and rows, the one-run pass (`once.jsonl`), the two
  A/B files.
