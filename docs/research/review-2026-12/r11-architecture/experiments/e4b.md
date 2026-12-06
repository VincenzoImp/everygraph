# r11-architecture / r7-trust E4b: measured time over a budget sweep at the in-memory switch (exploratory)

r7-trust E4a found the planner's estimate monotone in the budget, with no step above 1.2×
on Friendster, and asked the measured side (E4b): around the switch from streamed to in
memory (11–13 GiB in E4a's model), is there a cliff in the machine that the estimate
smooths over? r11's cliffs (`synthesis.md`, E3) are the same question for the time model.

**Label: exploratory** (CLAUDE.md § 3). No other agent used the machine; the load is our
own 16 threads. The results are ratios between neighbouring budgets, paired over 2
rounds, byte counts and memory peaks; the seconds are shown to give the spread and to
compare with the planner's estimate, which is in seconds. Raw outputs: `e4b/`.

## 1. Method

- Build: Python wheel of `main` at 8c2e8cdd (maturin, `--release`), in a scratch
  virtualenv. No patch.
- Graph: Friendster ingested by `eg.read(bench/work/inputs/friendster.txt, directed=False)`
  in 73 s: 65,608,366 nodes, 1,806,067,135 edges, a 10,475,819,008 B `.eg` file
  (data part 10,320,908,773 B). The file is read-only, so no result is kept and every
  call computes.
- Calls (`e4b/call.py`), the planner choosing everything but the budget, 16 threads:
  - PageRank f32: `pagerank(weight=False, precision="low", max_iter=10, tol=0)`
    (10 iterations every time);
  - WCC: `components()`.
- Budgets: 8, 10, 11, 11.5, 12, 12.5, 13, 14, 16 GiB (`memory="<b>GiB"`), then 10.25,
  10.5, 10.75 GiB added after the first sweep showed the PageRank switch between 10 and
  11. 2 rounds: budgets ascending, then descending.
- Each call: `systemd-run --user --scope -p MemoryMax=<b + 1 GiB> -p MemorySwapMax=0`
  (the planner refuses a budget above the scope's memory, so the limit follows the
  budget; 1 GiB covers Python); the `.eg` file evicted from the page cache first
  (`posix_fadvise` DONTNEED), so every call reads cold; the scope's `memory.peak` after
  the call (`e4b/case.sh`); the process's `read_bytes`. Time = the Python call, which
  includes opening the data part and reading it.
- Load: 4.54 at the start (the end of our ingest), 9–13 during the sweep (our threads),
  11.5 at the end (`raw/rounds.log`, in git history:
  `02ef002c:docs/research/review-2026-12/r11-architecture/experiments/e4b/raw.tar.xz`). 48 calls, all exited 0.
- Same result: every PageRank call gives hash `82b3f033a4c8934d`, every WCC call
  `c5f8c32f176b945f`, in both regimes and at every budget.

## 2. Raw table

Medians of 2 rounds (both in `e4b/summary.txt`). Est. = the plan's estimate. Peaks in GiB:
engine = the call's own `peak_memory_bytes`; scope = the cgroup's `memory.peak`, page
cache included.

| Budget | PR regime | PR est. s | PR s | PR read GB | PR engine / scope peak | WCC regime | WCC est. s | WCC s | WCC engine / scope peak |
|---|---|---|---|---|---|---|---|---|---|
| 8 | streamed | 15.28 | 45.68 | 59.6–60.5 | 1.49 / 9.00 | streamed | 2.41 | 1.96 | 1.25 / 9.00 |
| 10 | streamed | 8.67 | 42.26 | 17.1–18.4 | 1.49 / 11.00 | streamed | 1.31 | 1.72 | 1.25 / 11.00 |
| 10.25 | streamed | 7.85 | 42.18 | 11.9–15.5 | 1.49 / 11.25 | streamed | 1.17 | 1.68 | 1.25 / 11.05 |
| 10.5 | streamed | 7.02 | 41.27 | 10.48 | 1.49 / 11.30 | streamed | 1.03 | 1.68 | 1.25 / 11.05 |
| 10.75 | streamed | 6.20 | 41.43 | 10.48 | 1.49 / 11.30 | streamed | 0.90 | 1.69 | 1.25 / 11.05 |
| 11 | **in memory** | 5.46 | 34.55 | 10.48 | 1.37 / 11.19 | streamed | 0.76 | 1.69 | 1.25 / 11.05 |
| 11.5 | in memory | 5.46 | 34.52 | 10.48 | 1.37 / 11.19 | **in memory** | 0.64 | 1.67 | 1.12 / 10.94 |
| 12 | in memory | 5.46 | 34.51 | 10.48 | 1.37 / 11.19 | in memory | 0.64 | 1.67 | 1.12 / 10.94 |
| 12.5 | in memory | 5.46 | 34.36 | 10.48 | 1.37 / 11.19 | in memory | 0.64 | 1.68 | 1.12 / 10.94 |
| 13 | in memory | 5.46 | 35.11 | 10.48 | 1.37 / 11.19 | in memory | 0.64 | 1.66 | 1.12 / 10.94 |
| 14 | in memory | 5.46 | 34.86 | 10.48 | 1.37 / 11.19 | in memory | 0.64 | 1.68 | 1.12 / 10.94 |
| 16 | in memory | 5.46 | 34.32 | 10.48 | 1.37 / 11.19 | in memory | 0.64 | 1.68 | 1.12 / 10.94 |

WCC reads 10.48–10.49 GB at every budget (one pass). Round-to-round spread: at most
3.7% (PageRank at 11.5 GiB), mostly under 1.5%.

## 3. Ratios between neighbouring budgets

Measured = time at the lower budget ÷ time at the higher (median of rounds; above 1 =
the lower budget is slower). Estimated = the same ratio of the plan's estimates.

| Step (GiB) | PR measured | PR estimated | WCC measured | WCC estimated |
|---|---|---|---|---|
| 8 → 10 | 1.081 | 1.762 | 1.140 | 1.842 |
| 10 → 10.25 | 1.002 | 1.105 | 1.022 | 1.118 |
| 10.25 → 10.5 | 1.022 | 1.118 | 1.001 | 1.133 |
| 10.5 → 10.75 | 0.996 | 1.133 | 0.997 | 1.154 |
| **10.75 → 11** | **1.199** | 1.134 | 0.997 | 1.182 |
| 11 → 11.5 | 1.001 | 1.000 | 1.013 | 1.179 |
| 11.5 → 16, each step | 0.979–1.016 | 1.000 | 0.989–1.011 | 1.000 |

## 4. What the numbers say

- **Yes, there is one measured cliff where the estimate is smooth: PageRank at the
  streamed → in-memory switch, 1.20× in one quarter GiB** (41.4 s at 10.75 GiB, 34.6 s at
  11 GiB). The estimate takes the same step as its neighbours there (1.13×): it falls
  linearly with the budget on the streamed side and meets the in-memory value at the
  switch, as E4a found.
- **The streamed side is flat in the machine, not linear.** From 10.5 GiB on, the
  streamed PageRank reads the data part once (10.48 GB for 11 passes: every later pass
  hits the page cache), yet it stays at 41.3–41.4 s, 1.20× the in-memory time. The
  estimate's "uncached share" model predicts 6.20 s → 5.46 s, a smooth approach that
  does not happen. The extra time is the cost of the streamed path itself with buffered
  reads from a warm cache, which r1-ooc P3 measured at 1.147× for the same kernel
  (`r1-ooc/experiments/p1-p3.md` § 3). Below 10.5 GiB the reads grow (17–18 GB at
  10 GiB, 60 GB at 8 GiB) but the time grows only 1.08× from 10 to 8 GiB, against the
  estimate's 1.76×.
- **WCC has no cliff**: 1.66–1.72 s from 10 GiB up, across its own switch
  (11 → 11.5 GiB: 1.01×); 1.96 s at 8 GiB. It reads the data part once in either regime,
  so the regime does not matter; the estimate still falls 1.84× from 8 to 10 GiB and
  1.18× across the switch, which the machine does not show.
- **The level is wrong as in r11 E3**: in memory, PageRank's estimate is 5.46 s against
  34.5 s measured (6.3×; this call includes the cold read of 10.3 GB), WCC 0.64 s
  against 1.67 s (2.6×).
- **Peaks follow the plan.** Engine peaks are 1.37 GiB (PR in memory), 1.49 GiB (PR
  streamed), 1.12–1.25 GiB (WCC), within 0.01–0.5 GiB of the estimates (WCC over-estimated). The scope's peak
  is the data part in the page cache (about 11 GiB) in both regimes; streamed runs fill
  the cgroup to its limit.
- **Where the switch is.** PageRank goes in memory at 11 GiB, WCC at 11.5 GiB, on the
  real file (E4a's 11.3–13.4 GiB used an estimated index size).

## 5. What it confirms or refutes

- Confirms r7 E4a's warning: the estimate is monotone and smooth, but the machine has a
  1.20× step for PageRank f32 on Friendster at the switch, at the level of a Python
  call, 16 threads, cold start.
- Refutes the streamed model's shape: time does not fall with the budget once the data
  part is cached; it is set by the streamed path's per-byte cost. Below the switch the
  model overstates the gain of more budget (8 → 10 GiB: 1.76× estimated, 1.08×
  measured).
- **Decision it supports.** (1) The planner should not try to approach the switch
  smoothly: model the streamed regime as "in-memory time × a streamed factor (≈ 1.2× for
  PageRank with buffered reads) + uncached bytes", with the cyclic-scan pass model of
  r1 for the bytes. (2) Since the streamed path costs 1.2× even when every byte is in
  the cache, the direct-read stream of r1 P1 (1.08×) also shrinks this cliff; with it the
  step at the switch would be about 1.08× (extrapolation from r1, not measured here).
  (3) For WCC the regime choice does not matter on this graph; its estimate should not
  promise a 1.8× gain from budget.

## 6. Not done

Budgets below 8 GiB and the mapped regime; other graphs (twitter-sym has its switch at
7.6–8.0 GiB in E4a); direct reads; PageRank with the default tolerance (10 fixed
iterations here); kernel time alone (the call time includes the cold read); an idle
official run.
