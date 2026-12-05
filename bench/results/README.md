# Official results

This directory holds the rows of **official** benchmark runs: an idle machine, the
benchmark harness, one result file per run (CLAUDE.md § 3; the protocol is in
[bench/README.md](../README.md)). Each file is named `<spec>/<timestamp>-<revision>.jsonl`.
Every row records the command, the machine, the load, the memory limit and the peak, and
the conditions of the case.

The tables below are a short summary of the newest product results. **They come from
development builds on one machine.** They say where the code stands today. They are not
the numbers of a release, and they change as the kernel work of F2 lands. The
measurements of the research prototypes are in [docs/FINDINGS.md](../../docs/FINDINGS.md).

The machine: AMD Ryzen 9 7950X (16 cores, 32 threads), 61 GB RAM, NVMe, Linux 6.12.
Builds: release, fat LTO, without `target-cpu=native`.

## Everygraph's kernels and reference codes, on orkut

[`references/20261127T023349Z-2510b9c16c0a.jsonl`](references/20261127T023349Z-2510b9c16c0a.jsonl)
(revision 2510b9c1). Before the timed cases, every tool's output was checked against
Everygraph's: 32 checks, 0 invalid
([`references/20261127T022357Z-2510b9c16c0a.jsonl`](references/20261127T022357Z-2510b9c16c0a.jsonl)).

com-Orkut: 3,072,441 nodes, 117,185,083 undirected edges, as uncompressed arrays in
memory (GBBS maps its own binary file). 1 and 16 threads, on the 16 physical cores. Seconds of
kernel time: the median of 6 processes, each of which reports the median of 5 runs (BFS
and SSSP: the mean over the same 64 sources). NetworKit is called from Python. The method
is in [`bench/specs/references.toml`](../specs/references.toml).

One row per 0.1 kernel and thread count: Everygraph against the fastest other tool that
passed its validation, at the same precision, with each side's algorithm, precision,
storage and measurement level in the row, and the cause and issue of each gap
(`python3 -I lab/m3-12-reference-runs/tables.py lab/m3-12-reference-runs/results
<rows> --best`). Seconds are medians over the processes. These rows were written before
the harness recorded levels: every tool timed its kernel inside the process, as the
spec says (the median of 5 runs, or the mean over the 64 sources). PageRank changed
after this run (PR #339); the next table is after it. The other graph families (web in
crawl order, road, R-MAT, many components) get their rows from the next official window
(`bench/specs/references.toml`, f2-99-close).

| kernel | graph | threads | Everygraph: algorithm; precision; storage; level | s | best known: tool; algorithm; precision; storage; level | s | ratio | gap: cause and issue |
|---|---|---|---|---|---|---|---|---|
| bfs | orkut | 1 | everygraph_kernels::traversal::bfs, direction-optimizing, parents and distances; exact; heap; kernel in process, level not recorded | 0.4966 | gap: bfs.cc direction-optimizing, parents, 64 sources of SourcePicker, mean per source; exact; heap; kernel in process, level not recorded | 0.08709 | 5.70 | the parents: a second pass over each reached list, for the same result at any thread count (f2-04-bfs-parents) |
| bfs | orkut | 16 | everygraph_kernels::traversal::bfs, direction-optimizing, parents and distances; exact; heap; kernel in process, level not recorded | 0.08358 | gap: bfs.cc direction-optimizing, parents, 64 sources of SourcePicker, mean per source; exact; heap; kernel in process, level not recorded | 0.01562 | 5.35 | the parents: a second pass over each reached list, for the same result at any thread count (f2-04-bfs-parents) |
| cc | orkut | 1 | everygraph_kernels::components::wcc, hybrid sampling (edge_map_bench --kernel cc); exact; heap; kernel in process, level not recorded | 0.1261 | igraph: igraph.Graph.connected_components; exact; heap; kernel in process, level not recorded | 0.07016 | 1.80 | cause not isolated; Afforest's sampled skip against our hybrid sampling (f2-05-kernel-gaps, components arms) |
| cc | orkut | 16 | everygraph_kernels::components::wcc, hybrid sampling (edge_map_bench --kernel cc); exact; heap; kernel in process, level not recorded | 0.01813 | gap: cc.cc Afforest (neighbour rounds 2, sampled skip); exact; heap; kernel in process, level not recorded | 0.01266 | 1.43 | cause not isolated; Afforest's sampled skip against our hybrid sampling (f2-05-kernel-gaps, components arms) |
| kcore | orkut | 1 | everygraph_kernels::kcore (Liu et al. SIGMOD 2025); exact; heap; kernel in process, level not recorded | 1.477 | networkit: networkit.centrality.CoreDecomposition; exact; heap; kernel in process, level not recorded | 2.477 | 0.60 | none: Everygraph is the fastest here |
| kcore | orkut | 16 | everygraph_kernels::kcore (Liu et al. SIGMOD 2025); exact; heap; kernel in process, level not recorded | 0.5718 | pkc: Parallel-KCore (Liu et al., SIGMOD'25) KCore::kcore(); exact; heap; kernel in process, level not recorded | 0.4554 | 1.26 | sampled hub degrees read again: 1.47x the graph on twitter-sym (f2-05-kernel-gaps, k-core arm) |
| pr64 | orkut | 1 | everygraph_kernels::pagerank (pull, Jacobi), f64, strength included; f64; heap; kernel in process, level not recorded | 4.693 | gap: pr_spmv.cc Jacobi pull, ScoreT=double (kDamp and 1.0f / n stay float), 20 iterations, tol 0; f64 (ScoreT = double; kDamp and 1/n stay f32); heap; kernel in process, level not recorded | 3.635 | 1.29 | cause not isolated; candidates: the strength pass, f64 strengths read per iteration, the inner loop (f2-05-kernel-gaps, PageRank arm) |
| pr64 | orkut | 16 | everygraph_kernels::pagerank (pull, Jacobi), f64, strength included; f64; heap; kernel in process, level not recorded | 0.505 | gap: pr_spmv.cc Jacobi pull, ScoreT=double (kDamp and 1.0f / n stay float), 20 iterations, tol 0; f64 (ScoreT = double; kDamp and 1/n stay f32); heap; kernel in process, level not recorded | 0.4563 | 1.11 | cause not isolated; candidates: the strength pass, f64 strengths read per iteration, the inner loop (f2-05-kernel-gaps, PageRank arm) |
| sssp | orkut | 16 | everygraph_kernels::sssp, delta-stepping, width of the data rule; f64 costs and distances; heap; kernel in process, level not recorded | 0.2319 | gap-f64: sssp.cc delta-stepping -d 2, WeightT=double, pair costs 1..255, 64 sources of SourcePicker, mean per source; f64 costs and distances; heap; kernel in process, level not recorded | 0.1852 | 1.25 | cause not isolated; candidates: the bucket width, the f64 representation (f2-05-kernel-gaps, SSSP arm) |
| triangles | — | — | no official run of the Everygraph kernel yet (`tc-eg`, #51); GAP, GBBS and NetworKit run | | | | | |
| label propagation | — | — | no Everygraph kernel yet (m4-09-label-propagation) | | | | | |
| Leiden | — | — | the lab Leiden, not the product (f3-01-leiden-registry); settings differ, so time stands next to modularity, no ratio | | | | | |

## PageRank on the default storage, orkut

[`edge-map/20261127T062155Z-3b3befb5cf63.jsonl`](edge-map/20261127T062155Z-3b3befb5cf63.jsonl)
(revision 3b3befb5). PageRank, 20 iterations, graph in memory. Seconds of kernel time:
the median of 3 processes, each of which reports the best of 5 runs. Peak memory of the
process, from its cgroup.

| State | Storage | 1 thread | 16 threads | Peak memory |
|---|---|---|---|---|
| f32 | uncompressed arrays | 3.65 | 0.405 | 0.98 GiB |
| f32 | compressed (the default) | 5.12 | 0.369 | 0.55 GiB |
| f64 | uncompressed arrays | 4.39 | 0.462 | 1.04 GiB |
| f64 | compressed (the default) | 5.60 | 0.419 | 0.61 GiB |

## Connected components on four graphs, default storage

[`components-kcore/20261127T064455Z-3b3befb5cf63.jsonl`](components-kcore/20261127T064455Z-3b3befb5cf63.jsonl)
(revision 3b3befb5). The compressed graph read into memory. Seconds of kernel time, as
in the table above.

| Graph | Undirected edges | 1 thread | 16 threads | Peak memory |
|---|---|---|---|---|
| lj | 34,681,189 | 0.124 | 0.0152 | 0.22 GiB |
| orkut | 117,185,083 | 0.109 | 0.0137 | 0.52 GiB |
| twitter-sym | 1,202,513,046 | 2.28 | 0.189 | 5.10 GiB |
| friendster | 1,806,067,135 | 5.22 | 0.476 | 10.65 GiB |

## PageRank on Friendster under a budget smaller than the graph

[`semi-external/20261127T002845Z-2510b9c16c0a.jsonl`](semi-external/20261127T002845Z-2510b9c16c0a.jsonl)
(revision 2510b9c1, before PR #339). PageRank f32, 10 iterations, 16 threads, the
compressed graph streamed in 4 MiB windows with buffered reads, against the compressed graph in the heap.
Seconds of kernel time: the median of 3 processes. Anonymous peak of the process, from
its cgroup.

| Budget | Seconds | ÷ in memory | Anonymous peak |
|---|---|---|---|
| in memory (20 GiB limit) | 34.7 | 1.00 | 11.6 GiB |
| 8 GiB | 46.8 | 1.35 | 1.58 GiB |
| 4 GiB | 50.0 | 1.44 | 1.58 GiB |
| 2 GiB | 51.0 | 1.47 | 1.58 GiB |

This run missed the three targets of #46: 1.47× at 2 GiB against 1.35×, an anonymous
peak of 1.70 GB (1.58 GiB) against 1.6 GB, and 1.87× for raw ÷ compressed repeated scans of twitter-sym
against 4×. The cause is the buffered read mode
([ADR 0011](../../docs/adr/0011-execution-regimes.md); `docs/FINDINGS.md`, "Official
product runs against their targets").

Not in these tables: the product's ingest and community detection. They have no official
product run yet.

## Reading a file

```sh
everygraph-bench report bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl
```

prints each case with its statistics. The other spec directories hold earlier runs and
the runs of the research prototypes; [docs/FINDINGS.md](../../docs/FINDINGS.md) says
which file backs each of its numbers.
