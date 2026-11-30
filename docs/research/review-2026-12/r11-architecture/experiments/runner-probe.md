# r11-architecture: runner probe on the free GitHub-hosted runners (exploratory)

**Question.** `coherence.md` § 4 says every number of the review comes from one machine
(Ryzen 9 7950X, 61 GB, one NVMe, Linux). What do the four free GitHub-hosted runners
show: is the result the same bits on each (D14), do the planner's estimates hold on
each machine, do direct and buffered reads behave as on the owner's host, and what
breaks on macOS (arm64, 16 KiB pages) and Windows?

**Label: exploratory** (CLAUDE.md § 3). Runners are shared VMs with noisy neighbours.
Only ratios inside one job, byte counts, memory peaks and hashes are results. Seconds
are shown to compare with the planner's estimate (which is in seconds) and to give the
order of size; never compare seconds across jobs. Source: draft PR #389, workflow runs
46484161015 (run 1) and 46485563012 (run 2); raw outputs in `runner-probe/raw.tar.xz`;
tables made by `runner-probe/summarize.py` (`summary-run1.txt`, `summary-run2.txt`).

## 1. Method

- Build: `main` at 0561d39a, no patch. The Python wheel built by maturin 1.16.0
  `--release` on each runner (stable Rust, the runner's Python), the same way as
  `tools/check_python_package.sh`. Build time 2.0–4.8 min per runner.
- Runners: `ubuntu-latest` (x86-64), `ubuntu-24.04-arm`, `macos-latest` (arm64),
  `windows-latest`; a temporary workflow (`.github/workflows/runner-probe.yml`, removed
  before merge), 30 min timeout, raw output uploaded as an artifact. Every job took
  4–7 min.
- Probe: `runner-probe/probe.py` prints JSON lines:
  - machine facts: logical and physical cores (psutil), memory, page size, disk model;
  - drive: one 1 GiB file, read whole in 8 MiB reads, 5 rounds of: buffered after an
    eviction (`buffered_cold`), buffered again (`buffered_warm`), direct right after
    (`direct_after_warm`), direct after an eviction (`direct_cold`), the same two cold
    reads with 4 threads on 4 ranges (`*_4t`; run 2 only). Direct = `O_DIRECT` (Linux),
    `F_NOCACHE` (macOS), `FILE_FLAG_NO_BUFFERING` (Windows). Eviction:
    `posix_fadvise(DONTNEED)` (Linux), `sudo purge` (macOS), none on Windows (the file is
    written through an unbuffered handle, so the first read is cold);
  - memory: `numpy.copyto` of 256 MiB, 1 thread, best of 7, GB/s counting read and write;
  - graphs from SNAP, downloaded in the job: web-google (directed, 875,713 nodes,
    5,105,039 edges) and roadNet-CA (undirected, 1,965,206 nodes, 5,533,214 edges),
    ingested with `eg.read(..., out=...)`; the `.eg` made read-only so that no result is
    kept and every call computes;
  - calls: `pagerank(precision="full", max_iter=20, tol=0)` and `components()` (WCC), each
    at a small budget (web-google: 32 MiB for both; roadNet-CA: 112 MiB for PageRank,
    56 MiB for WCC; chosen on the owner's host as the smallest budgets that fit with the
    edges left on disk) and at 2 GiB (in memory); 5 rounds, budgets in alternate order,
    default threads; then one call of each at 1 thread. The file is evicted before each
    call. Each call records the plan (`dry_run=True`: regime, estimated seconds and
    peak), the time, the engine's `peak_memory_bytes`, the bytes read and a SHA-256 of
    the result's columns (as in `e4b/call.py`).
- Owner's host for comparison: the same probe, same commit, 5 rounds, under
  `systemd-run ... MemoryMax=8G`, load 2.3–3.4 (another experiment ran).
- Run 2 repeats run 1 with the cold direct and 4-thread reads added (run 1 showed that
  macOS's direct read after a buffered one came from the cache). No job failed or was
  flaky in either run. The full CI that the workflow change started was cancelled.

## 2. Raw tables

**Machines** (run 2; run 1 had the same shapes, except as noted). Storage = what the
planner's machine probe reported in the plan document.

| Runner | CPU | logical / physical | memory | page | disk | storage (planner) |
|---|---|---|---|---|---|---|
| owner host | Ryzen 9 7950X | 32 / 16 | 66.5 GB | 4 KiB | NVMe | NVMe |
| ubuntu-latest | EPYC 9V74 (VM) | 4 / 2 | 16.8 GB | 4 KiB | run 1: `MSFT NVMe Accelerator v1.0`; run 2: `sda Virtual Disk`, rotational=1 | run 1: NVMe; run 2: HDD |
| ubuntu-24.04-arm | arm64 (VM) | 4 / 4 | 16.7 GB | 4 KiB | `sda Virtual Disk`, rotational=1 | HDD |
| macos-latest | Apple M1 (Virtual) | 3 / 3 | 7.5 GB | **16 KiB** | APFS volume | unknown, 0 bytes free |
| windows-latest | run 1: AMD; run 2: Intel | 4 / 2 | 17.2 GB | 4 KiB (64 KiB allocation) | `Virtual_Disk NVME Premium` | unknown, 0 bytes free |

**Drive and memory**, GB/s, medians of 5 rounds (run 2; run 1 in brackets where it was
measured).

| Runner | buffered cold | buffered warm | direct after warm | direct cold | direct cold 4t | buffered cold 4t | copy |
|---|---|---|---|---|---|---|---|
| owner host | 1.86 | 11.30 | 6.57 | 6.50 | 7.37 | 5.74 | 35.7 |
| ubuntu-latest | 0.41 (0.37) | 16.35 (18.93) | 0.42 (0.43) | 0.41 | 0.41 | 0.41 | 37.4 (32.6) |
| ubuntu-24.04-arm | 0.41 (0.42) | 13.49 (13.62) | 0.43 (0.43) | 0.41 | 0.41 | 0.41 | 34.2 (33.4) |
| macos-latest | 1.04 (1.27) | 6.85 (7.13) | 6.59 (7.65) | 3.30 | 7.33 | 1.42 | 51.9 (47.9) |
| windows-latest | see below | 3.98 (10.44) | 0.44 (0.55) | 0.41 | 0.41 | 0.41 | 16.3 (49.3) |

Windows `buffered cold`: 0.41 in the first round of run 2, then 3.7–4.1 (no eviction:
the previous round's last read was buffered); in run 1, where a direct read came last in
each round, 0.56–0.58 in every round. macOS round by round (run 2): buffered cold
0.25, 1.04, 1.03, 1.54, 1.32; direct cold 1.28, 3.52, 3.30, 3.06, 4.92; direct cold 4t
8.59, 0.95, 7.33, 3.68, 8.25.

**Calls** (run 2; medians of 5 rounds at default threads; `1t` = one call at 1 thread;
read = the process's `read_bytes` during the call; peaks in MB).

| Runner | graph | op | budget | regime | est. s | s | s / est. | 1t s | read MB | engine peak | est. peak |
|---|---|---|---|---|---|---|---|---|---|---|---|
| owner host | web-google | PR | 32 MiB | mapped | 0.153 | 0.059 | 0.4 | 0.535 | 13.1 | 31.3 | 33.4 |
| owner host | web-google | PR | 2 GiB | in memory | 0.014 | 0.054 | 3.8 | 0.591 | 13.2 | 31.3 | 33.4 |
| owner host | web-google | WCC | 32 MiB | streamed | 0.0048 | 0.015 | 3.1 | 0.081 | 14.2 | 21.6 | 29.7 |
| owner host | web-google | WCC | 2 GiB | in memory | 0.0009 | 0.012 | 13.4 | 0.077 | 14.2 | 16.9 | 25.0 |
| owner host | roadNet-CA | PR | 112 MiB | streamed | 0.026 | 0.155 | 6.0 | 1.235 | 10.7 | 115.5 | 116.8 |
| owner host | roadNet-CA | PR | 2 GiB | in memory | 0.015 | 0.108 | 7.1 | 1.014 | 10.7 | 114.0 | 115.4 |
| owner host | roadNet-CA | WCC | 56 MiB | streamed (1t: in memory) | 0.0026 | 0.013 | 4.9 | 0.058 | 8.8 | 38.4 | 55.3 |
| owner host | roadNet-CA | WCC | 2 GiB | in memory | 0.0010 | 0.011 | 11.1 | 0.057 | 8.8 | 34.1 | 51.0 |
| ubuntu-latest | web-google | PR | 32 MiB | mapped | 5.028 | 0.589 | 0.1 | 1.238 | 13.1 | 30.8 | 31.2 |
| ubuntu-latest | web-google | PR | 2 GiB | in memory | 0.095 | 0.601 | 6.4 | 1.223 | 15.2 | 30.8 | 31.2 |
| ubuntu-latest | web-google | WCC | 32 MiB | streamed | 0.140 | 0.080 | 0.6 | 0.149 | 14.4 | 21.6 | 28.8 |
| ubuntu-latest | web-google | WCC | 2 GiB | in memory | 0.0051 | 0.072 | 14.1 | 0.127 | 14.2 | 16.7 | 23.9 |
| ubuntu-latest | roadNet-CA | PR | 112 MiB | streamed | 0.279 | 1.284 | 4.6 | 2.337 | 10.8 | 115.4 | 115.8 |
| ubuntu-latest | roadNet-CA | PR | 2 GiB | in memory | 0.103 | 0.977 | 9.5 | 1.869 | 10.8 | 113.7 | 114.1 |
| ubuntu-latest | roadNet-CA | WCC | 56 MiB | in memory (2 threads) | 0.0055 | 0.063 | 11.4 | 0.111 | 8.8 | 33.8 | 49.7 |
| ubuntu-latest | roadNet-CA | WCC | 2 GiB | in memory | 0.0055 | 0.064 | 11.5 | 0.110 | 8.8 | 33.8 | 49.7 |
| ubuntu-24.04-arm | web-google | PR | 32 MiB | mapped | 5.052 | 0.309 | 0.1 | 1.083 | 13.0 | 30.9 | 31.5 |
| ubuntu-24.04-arm | web-google | PR | 2 GiB | in memory | 0.050 | 0.308 | 6.1 | 1.102 | 13.3 | 30.9 | 31.5 |
| ubuntu-24.04-arm | web-google | WCC | 32 MiB | streamed | 0.141 | 0.058 | 0.4 | 0.162 | 14.2 | 21.6 | 28.9 |
| ubuntu-24.04-arm | web-google | WCC | 2 GiB | in memory | 0.0029 | 0.048 | 16.5 | 0.137 | 14.2 | 16.7 | 24.1 |
| ubuntu-24.04-arm | roadNet-CA | PR | 112 MiB | streamed | 0.263 | 0.514 | 2.0 | 1.731 | 10.6 | 115.4 | 116.0 |
| ubuntu-24.04-arm | roadNet-CA | PR | 2 GiB | in memory | 0.054 | 0.372 | 6.8 | 1.270 | 10.6 | 113.8 | 114.3 |
| ubuntu-24.04-arm | roadNet-CA | WCC | 56 MiB | streamed (1t: in memory) | 0.048 | 0.042 | 0.9 | 0.092 | 8.8 | 38.4 | 54.4 |
| ubuntu-24.04-arm | roadNet-CA | WCC | 2 GiB | in memory | 0.0031 | 0.033 | 10.7 | 0.089 | 8.8 | 33.9 | 49.9 |
| macos-latest | web-google | PR | 32 MiB | mapped | 5.033 | 0.472 | 0.1 | 1.518 | n/a | 30.9 | 31.3 |
| macos-latest | web-google | PR | 2 GiB | in memory | 0.065 | 0.461 | 7.1 | 0.736 | n/a | 30.9 | 31.3 |
| macos-latest | web-google | WCC | 32 MiB | streamed | 0.140 | 0.096 | 0.7 | 0.162 | n/a | 21.6 | 28.9 |
| macos-latest | web-google | WCC | 2 GiB | in memory | 0.0036 | 0.053 | 14.5 | 0.101 | n/a | 16.7 | 24.0 |
| macos-latest | roadNet-CA | PR | 112 MiB | streamed | 0.264 | 0.867 | 3.3 | 2.925 | n/a | 115.4 | 115.9 |
| macos-latest | roadNet-CA | PR | 2 GiB | in memory | 0.071 | 0.639 | 9.0 | 1.595 | n/a | 113.7 | 114.2 |
| macos-latest | roadNet-CA | WCC | 56 MiB | streamed (1t: in memory) | 0.048 | 0.063 | 1.3 | 0.208 | n/a | 38.4 | 54.3 |
| macos-latest | roadNet-CA | WCC | 2 GiB | in memory | 0.0040 | 0.057 | 14.5 | 0.251 | n/a | 33.8 | 49.8 |
| windows-latest | web-google | PR | 32 MiB | mapped | 5.052 | 0.584 | 0.1 | 1.568 | 0.0† | 30.9 | 31.5 |
| windows-latest | web-google | PR | 2 GiB | in memory | 0.050 | 0.584 | 11.6 | 1.545 | 0.0† | 30.9 | 31.5 |
| windows-latest | web-google | WCC | 32 MiB | streamed | 0.141 | 0.077 | 0.5 | 0.168 | 28.6† | 21.6 | 28.9 |
| windows-latest | web-google | WCC | 2 GiB | in memory | 0.0029 | 0.062 | 21.5 | 0.141 | 0.0† | 16.7 | 24.1 |
| windows-latest | roadNet-CA | PR | 112 MiB | streamed | 0.263 | 1.229 | 4.7 | 2.320 | 194.3† | 115.4 | 116.0 |
| windows-latest | roadNet-CA | PR | 2 GiB | in memory | 0.054 | 0.885 | 16.3 | 1.732 | 0.0† | 113.8 | 114.3 |
| windows-latest | roadNet-CA | WCC | 56 MiB | streamed (1t: in memory) | 0.048 | 0.075 | 1.5 | 0.115 | 8.9† | 38.4 | 54.4 |
| windows-latest | roadNet-CA | WCC | 2 GiB | in memory | 0.0031 | 0.058 | 18.6 | 0.114 | 0.0† | 33.9 | 49.9 |

n/a: macOS gives no per-process bytes read (`ru_inblock` stayed 0). †: Windows counts
`ReadFile` bytes (a streamed pass served from the cache counts again; mapped pages count
nothing), not drive reads; so it is not comparable with Linux's `read_bytes`.

**Ratios inside one job** (run 2): small budget ÷ 2 GiB, and 1 thread ÷ default threads
at 2 GiB; measured, then the same ratio of the planner's estimates.

| Runner | web-google PR | web-google WCC | roadNet-CA PR | roadNet-CA WCC | PR 1t÷default (web-google, roadNet-CA) | est. |
|---|---|---|---|---|---|---|
| owner host | 1.09 / est. 10.8 | 1.22 / 5.3 | 1.43 / 1.7 | 1.17 / 2.6 | 10.98, 9.35 | 12.6 |
| ubuntu-latest | 0.98 / 53.1 | 1.11 / 27.5 | 1.31 / 2.7 | 0.99 / 1.0 | 2.03, 1.91 | 1.88 |
| ubuntu-24.04-arm | 1.00 / 100.6 | 1.22 / 49.0 | 1.38 / 4.8 | 1.27 / 15.6 | 3.58, 3.42 | 3.55 |
| macos-latest | 1.02 / 77.0 | 1.81 / 38.4 | 1.36 / 3.7 | 1.11 / 12.1 | 1.60, 2.50 | 2.73 |
| windows-latest | 1.00 / 100.6 | 1.24 / 49.0 | 1.39 / 4.8 | 1.29 / 15.6 | 2.65, 1.96 | 3.55 |

Run 1 gives the same picture (`summary-run1.txt`); on ubuntu-latest in run 1, where the
disk was classed NVMe, the estimated small÷large ratios were 2.3, 1.7, 1.0, 1.0.

## 3. What it shows

**D14: the result hash matches everywhere.** Each of the four (graph, operation) pairs
gives one hash on all five machines, in both runs, at both budgets, in every regime
(in memory, mapped, streamed) and at 1 thread and the default threads: PageRank f64
web-google `5e81e72bf7ba0c69`, roadNet-CA `4688258b20f67e7a`; WCC web-google
`e25760a1b1188c56`, roadNet-CA `885bba8615c0c38d`. This covers x86-64 (AMD and Intel),
aarch64 Linux, aarch64 macOS with 16 KiB pages and Windows. It is one more line for
ADR 0014's table, for two kernels and two small graphs. The `.eg` files are the same
size everywhere but their bytes differ on every ingest, also on one host: the
provenance holds the start time (`everygraph-py/src/read.rs`), as intended.

**The planner's memory estimate holds; its time estimate does not.**
- Peak: the engine's peak is at or below the estimated peak on every machine and call
  (0.4–2.1 MB under it for PageRank, 7–17 MB for WCC). The peaks are the same on
  every platform to 0.1 MB, page size included.
- Regime: the same budget gives the same regime everywhere except where the thread
  count changes it (roadNet-CA WCC at 56 MiB is in memory at 1–2 threads, streamed at
  3–16). That is by design: buffers per thread.
- Time: the drive rate comes from the storage kind, and the kind is wrong on every
  runner. Linux classes the Azure disk by its device name or its rotational flag:
  `nvme…` gives 3.9 GB/s in the model, `rotational=1` gives "HDD" at 0.1 GB/s; both
  disks measured 0.41 GB/s. The same `ubuntu-latest` label gave NVMe in run 1 and HDD in
  run 2, so the estimate of the same call moved 23× between two runs (0.22 s → 5.03 s
  for web-google PageRank at 32 MiB). macOS and Windows have no storage probe
  (`everygraph-io` `storage()` is Linux only), so the planner assumes slow storage and
  writes `"kind": "unknown", "free_bytes": 0` in the plan document; 0 is "not known",
  printed as a measured zero. Result, where storage is "HDD" or unknown: the mapped PageRank
  estimate (web-google) is 8–16× too high and the streamed WCC one 1.4–2.5× too high,
  while streamed roadNet-CA PageRank is still 2–5× too low (compute dominates), and the small÷large measured
  ratio is 1.0–1.4 everywhere: the graphs fit in the page cache, so after the first pass
  no call waits on the drive.
- The in-memory estimates are 4–22× too low on every machine, the owner's host
  included (3.8–13.4 there). That is fixed cost on small graphs (about 10 ms for WCC,
  50 ms for PageRank on the host), not a machine effect; it is the "small graphs" gap of
  `coherence.md` § 4.
- Threads: the 1t÷default estimate follows the measure on the two Linux runners (1.88
  against 1.9–2.0; 3.55 against 3.4–3.6) and is 15–80% high on macOS, Windows and the
  host for these small graphs.
- The estimate is not monotone in the budget on the host for web-google PageRank:
  0.058 s mapped at 48 MiB, 0.095 s in memory at 56 MiB, 0.014 s at 64 MiB (dry runs
  while choosing the budgets; not in the raw files). A side note for G5.

**Direct against buffered (G1) does not behave as on the owner's host.**
- Owner's host: a cold direct read, 1 thread, 8 MiB reads, is 3.5× a cold buffered read
  (6.50 against 1.86 GB/s); 4 threads 7.37 against 5.74.
- Linux runners (x86-64 and arm64): all cold reads are 0.41–0.43 GB/s, direct or
  buffered, 1 or 4 threads: the disk is a capped network volume, and the cap is the
  bottleneck. Direct reads neither help nor hurt; the warm page cache is 33–51× faster.
- Windows: the same cap (0.41 GB/s) for every cold read. `FILE_FLAG_NO_BUFFERING` works.
  A direct read of a file drops its cached pages (run 1: a buffered read after a direct
  one was always cold). So on Windows a direct read is not free for a later buffered
  reader of the same file.
- macOS: `F_NOCACHE` works (no error), but reads pages already cached from the cache
  (direct after warm 6.59 GB/s ≈ warm 6.85). `sudo purge` does not reliably evict on
  this VM: the "cold" rates rise round by round (buffered 0.25 → 1.3–1.5, direct 1.28 →
  3–5). Only round 1 is plausibly cold (0.25 buffered, 1.28 direct). The macOS drive
  numbers are not usable beyond "direct is not slower".
- What this says for G1: the 1.07–1.11× streamed gap from direct reads is a property of
  a fast local drive. On a throughput-capped disk direct reads change nothing, so a
  default of direct reads costs nothing there either; the risk is Windows evicting the
  cache, and macOS where "direct" is served from the cache.

**What the probe would feed into a machine profile.** Measured in under 30 s per
machine: (1) the sequential read rate of the scratch and graph drive, cold, at 1 and 4
threads, direct and buffered (replaces the storage-kind guess; the runners show the
guess is wrong in both directions); (2) the page-cache rate (warm read) and a 1-thread
copy rate (33–52 GB/s; it varies 3× on one Windows label between runs, so take it per
machine, not per label); (3) physical cores and whether SMT gives anything (ubuntu-latest
and windows-latest: 2 cores, 4 threads; the planner's default of physical cores gave 2
threads there); (4) page and allocation granularity (16 KiB macOS, 64 KiB Windows
allocation); (5) whether eviction works (fadvise yes; purge unreliable; Windows none,
but a direct read evicts); (6) a fixed cost per call, from a small in-memory call, so
small-graph estimates stop being 4–22× low.

**What breaks on macOS or Windows.** Nothing in the build or the run: the wheel builds
on all four (2.3–4.8 min), every call finished, the hashes match, and 16 KiB pages give
the same peaks and bits. Open points:
- no storage probe off Linux: storage "unknown", free space reported as 0 bytes, the
  slow-storage time estimate (8–16× too high for mapped PageRank here);
- macOS: `F_NOCACHE` does not bypass pages already cached; no per-process read count;
- Windows: a direct read drops the file's cached pages; `read_bytes` counts logical
  reads, so the bytes-read evidence of the review cannot be taken from Windows this way.
- The page-size question of `coherence.md` § 4 is answered only for these calls (same
  bits and peaks at 16 KiB); the 4 KiB assumptions in ADR 0029's frames and in
  direct-read alignment were not exercised by a graph this small.

**Not done.** No graph larger than the page cache, so no out-of-core run actually
waited on the drive; no Leiden, k-core or BFS; one graph of each kind (web, road); no
official runner numbers (G18); no wasm. The `*_4t` reads and cold direct reads have one
run only (run 2).
