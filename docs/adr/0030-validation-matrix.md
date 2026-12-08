# ADR 0030 — Every graph, every machine: the validation matrix

- **Status:** accepted, partly validated
- **Decision:** § 4 in [DESIGN.md](../DESIGN.md#4-decisions), row D26 (and the success criteria of § 6)
- **Date:** 2026-11-30

## Context

Everygraph is for every graph and every machine (DESIGN § 2). Until the review of 2026-12
almost every default rested on four symmetric social graphs (lj, orkut, twitter-sym,
Friendster) and one host: 16 cores, one socket, one NVMe, Linux
(`docs/research/review-2026-12/coherence.md` § 4). Three errors followed from that:

- the planner's time constants came from orkut on this host, and were off by up to 7.8×
  on other graphs (r11 E3);
- the planner guessed the storage kind from the device name; on one GitHub runner label
  the guess changed from one run to the next, and one estimate moved 23× (runner probe);
- acceptance criteria were fixed ratios (for example "within 1.35× of in RAM"), set
  before any measurement. Several were missed and the misses were not recorded (audit
  D-08, the M3 bar of GAP parity).

The owner's rule (2026-11-30): no product decision, default or constant rests on a few
graphs or on one machine, and there are no numeric targets. A result is judged by the
guarantees and by a like-for-like comparison with the best known implementation.

## Decision

**A default, a constant or a planner rule enters the product only after it passes the
validation matrix.** The matrix has four axes:

| Axis | Values |
|---|---|
| Graph families | social and skewed (lj, orkut, twitter-sym, Friendster); web in crawl order (web-google, uk-2005, the WDC 2012 host graph); road (roadNet-CA, europe-osm); a real bipartite graph; citation or DAG (cit-Patents, an OpenAlex extract); natural weights (an OSM extract); Kronecker or R-MAT with swept skew; uniform random; lattice and path; many components with none giant; temporal multigraphs |
| Sizes | tiny (10^3–10^5 edges), 10^6–10^7, 10^8, 10^9; above 2^27 nodes (path and uniform at 2^29, R-MAT at 2^28–2^29, graph500-30); above 2^32 nodes once u64 ids exist (#114) |
| Budgets | from the smallest feasible budget to twice the in-memory need: fine steps for estimates (they cost no run), and a few measured points on both sides of every switch of regime, read mode or resident share |
| Machine shapes | this host restricted (threads, `CPUQuota`, `MemoryMax`); a slow drive emulated by a rate limiter in the read path; free GitHub-hosted runners: x86-64 Linux, arm64 Linux, macOS arm64 (16 KiB pages), Windows; the owner's laptop through a probe-and-run script; rented many-core and NUMA servers only with the owner's payment |

**What every cell checks: guarantees.**
- No OOM. Every refusal names a smallest budget, and that budget then runs.
- The same bits for a deterministic operation on every machine, budget, regime and
  thread count (ADR 0014).
- Memory estimates are monotone in the budget; a view never needs more than its parent.

**What every cell records: the operating system's peaks.** The ledger's peak, and beside
it the process's peak as the operating system counts it: the cgroup's `memory.peak` and
the anonymous and page-table parts on Linux; the peak resident memory and the peak
footprint on macOS; the peak commit charge on Windows. On macOS and Windows these records
are the guarantee of promise 2 (ADR 0031).

**What the budget bounds.** The budget covers the engine's memory (the owner's rule),
not the clean pages of a mapped graph file: those are the file's, and the system drops
them under pressure. So a cell is within its budget when the part of its peak that the
budget covers is: the anonymous peak of its cgroup on Linux, the peak of its footprint
(`phys_footprint`, Apple's figure for the memory of a process: anonymous pages,
compressed or not, IOKit mappings, non-volatile purgeable memory and page tables, and no
file-backed pages, clean or dirty) on macOS, the peak commit charge on Windows. A
writable shared mapping of a spill file would not show in the footprint; the product's
writable maps are anonymous today, and a future one backed by a file needs its own count.
The peak resident memory stays in the record. On macOS it counts the mapped graph's pages,
and at small budgets it is above the budget by about the size of the graph file (below).

**What every cell records: comparisons, not bars.**
- The chosen plan's time against the best measured alternative at the same budget (its
  regret). For the resident share, "always fill the leftover budget" and "never" are
  forced baselines in every streamed cell.
- Steps in time across neighbouring budgets.
- The gap to the best known implementation, like for like (docs/WORKER.md § 1): same
  algorithm, precision, thread count, measurement level and storage.

A large regret, a step or a gap is a finding with an issue and a named cause. It is not a
failed bar, and it is not quietly accepted.

**Calibration and validation subsets.** Whatever is fitted or chosen from measurements
(a constant, a rule, a resident share policy) names its calibration subset before the run
and is checked on the other cells (r11 E3's lesson: shapes fitted on three graphs failed
out of sample).

**Fixed constants.** A segment size, block size, window or grain stays fixed only where
the result is flat across the matrix. Otherwise it comes from counts of the graph and the
operation, or from rates measured during the run (ADR 0031).

**On runners**, results are counts, memory peaks, bits, refusals, ratios inside one job,
and the rates each run measured. Absolute times from a shared runner are never results.

## Evidence

- r11 E3 (`docs/research/review-2026-12/r11-architecture/experiments/e3.md`, exploratory):
  the time model is 0.36–7.8× off out of sample; the per-entry cost of random-state
  kernels grows 11× from orkut to Friendster; two pass counts are wrong.
- Runner probe (`docs/research/review-2026-12/r11-architecture/experiments/runner-probe.md`,
  exploratory): on five machines (this host, x86-64 Linux AMD and Intel, arm64 Linux,
  macOS arm64, Windows), PageRank and WCC on web-google and roadNet-CA give one hash per
  case in every regime; memory peaks are under the estimate everywhere and equal across
  platforms to 0.1 MB; every time estimate fails. So bits, peaks and refusals carry
  across machines and can be checked on free runners; seconds cannot.
- r7 E4a (`docs/research/review-2026-12/r7-trust/experiments/e4a.md`, exploratory):
  estimates are monotone in the budget over 48,384 steps. The check needs no timing.
- r7 E5: the old regression gate raised false alarms on 47% of unchanged cases; a
  paired-round gate stays at 0–2% per case. Comparisons in the matrix use paired rounds.
- Audit (`docs/research/review-2026-12/audit/issues.md` § 2–3): fixed targets were missed
  and not recorded (D-08), and ADR triggers fired with no change (0004, 0011, 0014, 0029).

- macOS footprint (#573, exploratory,
  `bench/results/matrix/exploratory/20261206T152248Z-runner-footprint-macos-latest.jsonl.xz`;
  run 47666549335 of `matrix.yml`, `macos-latest`, macOS 25.6, arm64, 16 KiB pages):
  the `runner` subset on com-youtube, web-google and roadnet-ca, PageRank and WCC, 912
  rows bound by a budget. `tools/matrix.py` reads the lifetime peak of the child's
  footprint from outside it (`proc_pid_rusage`) once the child has ended; in this run it also
  sampled the footprint every 2 ms (the `sampled` field of each row; the tool no longer
  samples, since the judged figure is the lifetime peak). The peak resident memory is
  above the budget in 22 cells (graph, operation, budget and threads; 175 rows); the peak
  footprint is within the budget in all 912 rows (at most 0.89 of it). The resident
  memory minus the footprint, at the sample of the largest resident memory, is constant
  per graph, operation and regime, and close to the size of the graph file or the part
  of it that the operation reads: the mapped graph's pages and the binary's code.

  | graph (file) | op | regime | rows | budgets | peak resident | peak footprint | footprint / budget | resident − footprint |
  |---|---|---|--:|--:|--:|--:|--:|--:|
  | com-youtube (19.2 MiB) | PageRank | in-memory | 17 | 55.2–63.4 MiB | 60.0–66.8 MiB | 39.0–45.8 MiB | 0.69–0.72 | 21.0 MiB |
  | com-youtube | PageRank | mapped | 6 | 55.2 MiB | 59.9–60.0 MiB | 38.9–39.0 MiB | 0.71 | 21.0 MiB |
  | com-youtube | WCC | in-memory | 24 | 33.0–37.9 MiB | 37.7–40.0 MiB | 16.8–19.3 MiB | 0.45–0.51 | 20.8 MiB |
  | com-youtube | WCC | mapped | 12 | 33.0–37.9 MiB | 37.7–40.9 MiB | 16.9–20.1 MiB | 0.48–0.53 | 20.8 MiB |
  | web-google (31.9 MiB) | PageRank | in-memory | 36 | 48.1–63.5 MiB | 66.4–83.0 MiB | 31.8–48.5 MiB | 0.52–0.88 | 34.5 MiB |
  | web-google | PageRank | mapped | 6 | 48.1 MiB | 52.7–52.9 MiB | 31.7–31.9 MiB | 0.66 | 20.9–21.0 MiB |
  | web-google | WCC | in-memory | 24 | 31.0–35.6 MiB | 36.6–38.8 MiB | 14.8–17.0 MiB | 0.42–0.48 | 21.8–21.9 MiB |
  | web-google | WCC | mapped | 12 | 31.0–35.6 MiB | 36.7–37.9 MiB | 14.8–16.0 MiB | 0.42–0.48 | 21.9 MiB |
  | roadnet-ca (18.0 MiB) | PageRank | in-memory | 12 | 81.2 MiB | 81.3–81.4 MiB | 64.7–64.8 MiB | 0.80 | 16.6 MiB |
  | roadnet-ca | PageRank | mapped | 6 | 81.2 MiB | 81.3–81.4 MiB | 64.7–64.8 MiB | 0.80 | 16.6 MiB |
  | roadnet-ca | WCC | in-memory | 14 | 43.1–49.5 MiB | 43.3–50.0 MiB | 26.8–33.5 MiB | 0.62–0.68 | 16.5 MiB |
  | roadnet-ca | WCC | mapped | 6 | 43.1 MiB | 43.3 MiB | 26.8 MiB | 0.62 | 16.5 MiB |

  Each row groups the rows of that graph, operation and regime (the cell's `regime`)
  whose peak resident memory is above their budget; every range is the least and largest
  over them. File sizes are of this host's `.eg` files from the same registry entry. WCC
  on the directed web-google reads its out-lists only, so fewer of the file's pages are
  resident; PageRank on it holds about as few in the mapped regime (21.0 MiB, against
  34.5 MiB in memory).

Not yet measured: everything the matrix adds. No web graph in crawl order, road graph as
a kernel input, graph without a giant component, slow drive or NUMA machine has run
through the product. Above 2^27 nodes the `scale` subset has run once (exploratory,
`bench/results/matrix/exploratory/20261201T104500Z-scale-linux-x86_64.jsonl.xz`).

## Consequences

- The matrix harness is `f1-09-validation-matrix`: datasets (`datasets/datasets.toml`),
  generators, budget sweeps, regret and step metrics, scheduled workflows on free GitHub
  runners within the free quota (no self-hosted runner: the repository is public). It is
  `bench/matrix.toml` (the subsets, calibration and validation among them, and the
  machine shapes), `tools/matrix.py` (runs a subset on any machine),
  `everygraph-bench matrix cell|sweep|report` (`crates/everygraph-bench/src/matrix/`) and
  `.github/workflows/matrix.yml`; `bench/README.md`, "The validation matrix", describes
  a run.
- Issue acceptance criteria are guarantees and recorded comparisons, each checkable by a
  test, a result file or a command. No issue sets a fixed ratio, size or time as its bar.
- The 0.1 exit criteria in DESIGN § 6 are the guarantees in every cell of the validation
  subset, plus a recorded like-for-like comparison for every kernel.
- Public numbers stay official runs on an idle machine (docs/WORKER.md § 1), and name their
  graph family, machine shape and the case measured.
- Slow drives, NUMA and many cores need the owner's hardware or payment (REPORT § 10);
  until then they are emulated or listed as not measured.

## What would change our mind

- The matrix costs more runner time than the free quota allows: the subset that runs on
  every change shrinks, and the full matrix runs once per milestone on this host
  restricted.
- A rule passes on every cell of the calibration subset and fails on most of the
  validation subset: the rule is replaced by counts or measured rates, not refitted.

## Closed by

#417 (the F1 exit: the guarantees in every cell of the validation subset); #711 (`f1-39-ingest-holds-what-it-plans`: no OOM under
`MemoryMax` = the budget at every thread count); #566 (`f2-21-cgroup-monitor`: the monitor
and the peaks of macOS and Windows); #447
(the resident share's three ways); #451 (the official runs of the paired-round gate and the references).
