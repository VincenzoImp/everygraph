# r1-ooc: synthesis (checkpoint 2)

Area: out of core, memory, I/O, adaptive execution. Review of 2026-12. Checkpoint 1 was
written on 2026-11-30 from `main` at 2c861d69. Checkpoint 2 adds the exploratory
experiments P1 and P3 ([experiments/p1-p3.md](experiments/p1-p3.md), `main` at
f95d5749), the triage of the citation graph, and full reads (§ 11 lists them).

This is not the final synthesis. What it covers and what it does not is in § 11. Nothing
here is a decision (PROTOCOL.md, "Not a decision document").

**Labels.** *Measured* means a number read from a result file of this repository, named
beside it. *Exploratory* means a ratio or a count from P1/P3 (CLAUDE.md § 3: interleaved
rounds on a machine with background readers; no absolute time is a result). *Arithmetic*
means a number I derived from measured numbers. *Paper* means a number from a paper, on
the paper's machine. *Hypothesis* means a cause not yet tested.

**Read depth of each takeaway.** § 12 marks each takeaway *full* (every source it rests on
was read in full, or it rests on our own measurement) or *partial* (it rests on at least
one partial read, named there).

---

## 1. Why the semi-external PageRank is 1.35–1.47× of in RAM

### 1.1 What the official run says

Source: `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (official,
gate load ≤ 1.0 at start, Ryzen 9 7950X, 16 threads, Friendster, PageRank f32, 10
iterations, compressed store: data part 10,320,908,773 B). Medians of 3; the maxima are
within 0.6% of the medians in every case, so the medians are safe here.

| Case | Kernel s | Ratio | User s | System s | Read GB | Read ÷ data part | (user+sys) ÷ (16 × kernel s) |
|---|---|---|---|---|---|---|---|
| in RAM (20 GiB limit, data in the heap) | 34.669 | 1.000 | 542.7 | 4.4 | 10.60 | 1.03 | 0.99 |
| streamed, 8 GiB | 46.823 | 1.351 | 634.6 | 93.8 | 68.68 | 6.65 | 0.97 |
| streamed, 4 GiB | 50.041 | 1.443 | 617.4 | 160.0 | 111.69 | 10.82 | 0.97 |
| streamed, 2 GiB | 50.999 | 1.471 | 622.3 | 179.3 | 123.42 | 11.96 | 0.98 |
| 8 GiB, forward-only scans | 47.074 | 1.358 | 623.0 | 110.0 | 82.72 | 8.01 | 0.97 |

User and system seconds are for the whole process; read GB is the cgroup's `io` read bytes.
The last column is arithmetic. It slightly overstates the kernel's CPU share for the
in-RAM case, whose process also read 10.6 GB into the heap before the timer.

Four facts follow from the file, with no new run:

1. **Both runs are CPU-bound.** In every case the process used 15.5–15.9 of 16 cores for
   the whole kernel time (last column). The streamed run is slower because it burns more
   CPU, not because it waits for the drive.
2. **The extra CPU explains the whole gap.** Wall time ≈ total CPU ÷ 16 holds within 2% in
   every row (arithmetic). At 2 GiB the streamed run used about 175 s more system time
   and about 80 s more user time than the in-RAM run: 255 s ÷ 16 ≈ 16 s, against a gap of
   16.3 s. About two thirds of the gap is system time and one third is user time.
3. **The system time grows with the bytes read from the device, at about 1.4 core-seconds
   per GB.** 179.3 s for 123.4 GB at 2 GiB, 160.0 s for 111.7 GB at 4 GiB, 93.8 s for
   68.7 GB at 8 GiB, 110.0 s for 82.7 GB forward-only (1.33–1.45 s/GB, arithmetic). The
   streamed components (`wcc-stream`, 1.42 s/GB) and the raw twitter stream (1.02 s/GB)
   agree. Every pass copies all 10.3 GB from the page cache to the window, but the cost
   follows the misses, not the copies: at 8 GiB the copies are the same as at 2 GiB and
   the system time is half. So the cost is in filling the page cache under the cgroup's
   limit, not in the copy.
4. **The drive is far from saturated.** 123.4 GB in 51.0 s is 2.42 GB/s; the same drive
   reads 7.07 GB/s with direct `pread` (`bench/results/io/20261125T205022Z-21498df39590.jsonl`,
   official). 11 passes of 10.32 GB at 7.07 GB/s take 16.1 s, less than half of the
   in-RAM kernel time (arithmetic). So with reads that cost no CPU and overlap the
   compute, 1.0× is reachable in principle on this machine for this kernel.

Two smaller facts:

- **The pass count is 12, not 11.** PageRank here makes 11 passes: one for the strengths
  (an undirected graph without weights counts its loops, `degrees.rs` `count` with
  `Loop::Twice`, which scans the lists) and 10 iterations. At 2 GiB the device read 11.96
  data parts. The extra 0.96 pass is not explained by the window rounding (≤ 2% by the
  code's own bound). Hypothesis: kernel read-ahead pages are reclaimed before use under
  the 2 GiB limit and read again. Direct I/O would show the true count.
- **The cgroup stood at its limit.** At 2 GiB, `memory.peak` equals the limit
  (2,147,483,648 B), the anonymous peak is 1.58 GiB, and the file pages took the rest. The
  refaults (113 GB at 2 GiB) are nearly all the bytes read. This is the page cache working
  against a hard limit, as § B1 of FINDINGS warned for mmap.

### 1.2 Why the lab reached 1.08×

The lab's semi-external reader (`lab/b1-core/crates/glab-core/src/extmem.rs`) differs from
the product's in four ways. Each one moves the ratio in the lab's favour:

| | Lab (`lab/b1-core/results/bench/semiext.jsonl`) | Product (the run above) |
|---|---|---|
| Read mode | `O_DIRECT` (`io: direct` in every row) | buffered `pread`: the bench opens the file with `FileSource::open` unless `--direct 1`, and the spec does not pass it |
| Format | raw `u32` targets, 14.46 GB per pass, no decode | compressed, 10.32 GB per pass, decoded |
| Threads | 32 on 16 cores (SMT on) | 16 on 16 cores |
| Machine | load 30–45 at the end of each row | idle at the start (gate) |

- With 32 threads on 16 cores, a thread that blocks on a read leaves its core to its SMT
  sibling, so reads overlap compute for free. With 16 threads, a blocked thread is an
  idle core.
- On a loaded machine the compute is slower, so the same reads are a smaller fraction.
- The lab's denominator was raw in RAM, which is slower than compressed in RAM
  (#22: Friendster 3.36 against 3.19 s/iteration).

So 1.08× and 1.47× are not the same experiment, and the lab number does not prove that
the product loses 0.39× to a defect. It does show the two levers: **direct reads** and
**overlap**. The lab's own buffered row at 8 GB took 5.54–5.64 s/iteration against
4.62–5.33 direct, at load 38–45 (`lab/b1-core/results/ooc_friendster.jsonl`): buffered was
slower there too, though that is a loaded-machine observation, not a measurement.

### 1.3 Causes, ranked, with the test that would falsify each

| # | Hypothesis | Evidence now | Prediction if true | Falsified if |
|---|---|---|---|---|
| H1 | System CPU of buffered reads under a hard cgroup limit (page-cache insertion and reclaim) | 1.4 s of system time per GB read, in every streamed row; flat in bytes copied | `--direct 1` at 2 GiB: system time < 15 s, read bytes ≈ 11 data parts, kernel time ≈ (622 + ~10) ÷ 16 ≈ 40 s, ratio ≈ 1.15 | direct at 2 GiB keeps system time > 60 s, or the time does not fall |
| H2 | No overlap of reads and compute within a worker: a blocked worker is an idle core | code: `CompressedStream::fill` reads synchronously in the worker; nothing reads ahead of the next window | with direct reads, the remaining gap shrinks when threads exceed cores (24, 32) or with one window of read-ahead | 32 threads direct is no faster than 16 threads direct |
| H3 | Extra user CPU in the stream path (about 80 s): per-batch `batch_end` walks over Elias–Fano degrees, `Window::shift` copies, `Adjacency::window` per batch, decode of data that is no longer in the CPU caches, or idle spinning of Rayon workers at the end of passes | the user-time delta, nothing finer | user-space `perf` shows it in one of these frames | user time is equal once system time is gone (it was spinning caused by H1/H2) |
| H4 | One extra pass of bytes at 2 GiB from read-ahead thrash | 11.96 parts read against 11 needed | direct reads give 11.0–11.2 parts | direct still reads ≈ 12 parts (then a twelfth pass exists in the code) |
| H5 | The strength pass: 1 of 11 passes exists only to count loops | `degrees.rs` `count`, `Loop::Twice` | a strength from degrees (when the file records no kept loops) removes 9% of the bytes and about 1/11 of the stream's I/O cost | the pass is needed for another reason |

**Status after P1 and P3 (exploratory, § 1.6):** H1 confirmed; H2 consistent, not
tested; H3 falsified as a cost of the stream path; H4 falsified (the twelfth pass was in
the code, removed by PR #339); H5 not tested.

H1 and H2 are the main ones. They are also exactly what FlashGraph (SAFS, own cache,
asynchronous I/O), Graphene (direct I/O plus kernel AIO "to avoid the OS-level page cache…
double copy") and Blaze (direct I/O, one I/O thread per drive) were built to avoid; see
the cards `zheng-2015-flashgraph`, `liu-2017-graphene`, `kim-2022-blaze`. FlashGraph also
found its semi-external applications "saturate CPU before saturating I/O" and reached "up
to 80%" of its in-memory version in its best applications and more than 40% in the worst
(FAST'15 § 5.1; their 32-core machine, 15-SSD array, full read). Its PageRank is a
converging delta-push, not our fixed dense iterations, so this calibrates our 1.35× goal
(0.74) but is not a comparison with P1's 1.08×.

### 1.4 The profiling proposed (P1 and P3 ran: § 1.6; P2, P4, P5, P6 did not)

All runs under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`, Friendster,
the store already under `bench/work/stores/friendster`, `edge_map_bench`, PageRank f32, 10
iterations. Each run takes 35–55 s of 16 cores (in the result file).

| Step | What | Cost (machine time, estimate) | Decides |
|---|---|---|---|
| P1 | **The decisive A/B.** Interleaved, 3 rounds: in RAM (20 GiB); streamed buffered at 2 GiB; streamed `--direct 1` at 2, 4 and 8 GiB. Record user, system, read bytes, refaults, and the cgroup's `memory.stat` (`pgscan_direct`, `pgsteal_direct`, `workingset_refault_file`) and `memory.pressure` before and after each run. The bench needs no change: `--direct 1` exists | 15 runs × ~55 s ≈ 15 min | H1, H4. If direct alone gives ≤ 1.35× at 2 GiB, #46's acceptance can be met by a planner rule (direct for the streamed regime) |
| P2 | Threads above cores: direct at 2 GiB with 16, 24 and 32 threads, 3 rounds | 9 × 45 s ≈ 7 min | H2, and how much a read-ahead would give before anyone builds it |
| P3 | Warm stream: streamed buffered at 20 GiB after one untimed warm-up, so every read hits the page cache and nothing is reclaimed | 4 × 45 s ≈ 3 min | the pure CPU cost of the stream path (copy, windows, batches) without device reads; H3 |
| P4 | User-space profile: `perf record -e cycles:u -F 999 --call-graph dwarf` for 2 iterations of in RAM and of direct at 2 GiB (a build with debug symbols; `perf_event_paranoid` is 2 here, so only user space can be sampled) | 2 runs plus a release build with debug info, ≈ 15 min | H3: which frames hold the 80 s |
| P5 | Kernel profile of the buffered run, to split system time into copy, page-cache insertion and reclaim | needs `perf_event_paranoid` ≤ 1, which needs the owner's `sudo` for one session | H1's mechanism. Optional: P1 already falsifies or confirms H1 |
| P6 | Window size with direct reads: 1, 4 and 8 MiB at 2 GiB | 6 × 45 s ≈ 5 min | the window the planner should pick |

Total about 45–60 minutes of a quiet machine, run one at a time. P1 alone answers most of
the question; P2 and P4 decide whether a read-ahead is worth building.

### 1.5 What follows if H1 and H2 hold (H1 now holds; H2 is still open)

- **A planner rule:** the streamed regime reads the data part with direct I/O when the data
  part does not fit beside the state (today no product caller of `FileSource::open_direct`
  exists; the Python path opens the file with the buffered `FileSource::open`,
  `crates/everygraph-py/src/kernels.rs` l. 112–116, and streams its `OUT_DATA` section). #46 ticks "Buffered and direct modes chosen by the planner", but in the
  code only the benchmark examples open the file for direct reads. The audit (a0) should
  check this tick.
- **Overlap:** one window of read-ahead per worker (double buffering), or a shared reader
  pool (`everygraph_io::ReadPool` exists for the block cache, PR #303). Results do not
  change: reductions follow fixed node blocks (ADR 0012), so the order in which reads
  finish cannot change a sum.
- **The direct mode loses the page cache's free partial residency** (the 8 GiB run read
  68.7 GB instead of 113.5 GB). § 2 gives the explicit replacement.
- **The strength pass** (H5) should take its loop count from the file, or the format
  should record that a graph has no kept loops.

### 1.6 What P1 and P3 found (exploratory)

Source: [experiments/p1-p3.md](experiments/p1-p3.md), raw files in `experiments/p1-p3/`.
`main` at f95d5749 (after PR #339), Friendster, PageRank f32, 10 iterations, 16 threads,
compressed store, in-process kernel time, 3 interleaved rounds of 6 cases, the result
hash equal to the official run's in all 18 runs. Ratios are kernel time ÷ the in-RAM
kernel time of the same round, median [min, max].

| Case | Ratio | System s | Parts read | Direct reclaim (pages) |
|---|---|---|---|---|
| buffered, 2 GiB | 1.403 [1.392, 1.444] | 152.9 | 10.98 | 27.6 M |
| direct, 2 GiB | **1.081** [1.080, 1.110] | 8.0 | 11.005 | 0 |
| direct, 4 GiB | 1.087 | 7.8 | 11.005 | 0 |
| direct, 8 GiB | 1.090 | 7.8 | 11.005 | 0 |
| buffered, 20 GiB, every read a cache hit (P3) | 1.147 [1.144, 1.149] | 35.3 | 0 | 0 |

What changes in this synthesis:

1. **Direct reads alone reach the lab's 1.08×** at 2 GiB on the product's compressed
   stream with 16 threads. So the lab's number (§ 1.2) did not need raw `u32`, 32
   threads or a loaded machine: the read mode was the difference. This meets #46's
   ≤ 1.35× target in an exploratory A/B; an official run is still needed before it is
   written as a result.
2. **The whole gap between 1.40× and 1.08× comes from buffered reads**, about 2/3 as
   system time and 1/3 as extra user time that buffered reads cause. With direct reads
   the user time equals in RAM's (570.7 s against 568.9 s), so windows, batches,
   `batch_end` and decode cost no measurable user time. H3, as a cost of the stream
   path, is falsified. The mechanism of the user time that buffered reads add is not
   measured (hypothesis: cache pollution by the copy, or Rayon workers spinning while
   others are in the kernel; P4 would tell).
3. **Even a fully cached buffered stream is slower than a direct stream from the drive**
   (1.147 against 1.081 in every round). The copy from the page cache costs about 0.24
   core-s per GB; under the 2 GiB limit, insertion, reclaim and refault cost about 1.0
   core-s per GB more (arithmetic, by difference). So "let the page cache hold the
   resident part" is not free even when it hits; this strengthens T5.
4. **With direct reads the limit does not matter between 2 and 8 GiB** (within 1%), and
   the memory peak is 1.58–1.70 GiB whatever the limit. The extra budget is unused, as
   § 2.3 predicted for this kernel on this drive (f* = 0).
5. **The remaining 8% is idle-core time** (about 49 core-s, against a gap of about 3 s of
   16 cores, arithmetic). Overlap of reads and compute (H2), or a resident fraction, can
   give at most this 8% for this kernel on this graph and drive.
6. **The pass count is 11, not 12, on current code.** The twelfth pass of the official
   run was `loops()` in `pagerank`, removed by PR #339. The official 1.471 and the
   1.403 here are not the same code. H5 (the strength pass) is still there: 11.005
   parts with 10 iterations.
7. `rss_peak_bytes` is 1.68–1.69 GB in the streamed runs; #46 asks for ≤ 1.6 GB, which
   the official run (1.698 GB) did not meet either.

Not done: P2 (threads above cores, the test of H2), P4 (user-space profile), P5 (kernel
profile), P6 (window size), buffered runs at 4 and 8 GiB on the new code, and an
official run.

---

## 2. Smooth use of the budget

The owner's question: when the budget is 12 GiB and the in-RAM plan needs 15, today's
planner may run the streamed regime with about 2 GiB and leave 10 unused. How should the
engine use what it is given, when it helps, without being forced to use all of it?

### 2.1 What the engine does today (measured and code)

- The planner chooses a regime from sizes: in RAM, mapped, streamed, refuse (#45,
  `planner/mod.rs`). The streamed regime sizes its windows from what is left of the budget
  (`planner/cost.rs` `streamed`: half of what is left after the state, shared among the
  readers, at most 8 MiB a window). Nothing else uses the rest of the budget.
- **The kernel page cache gives partial residency for free, but not on purpose.** At
  8 GiB the streamed run read 68.7 GB, at 2 GiB 123.4 GB, with the same windows (§ 1.1).
  Alternating scans (#46, Grafu's order) keep the tail of one pass in the cache for the
  next: 67.3 GB against 82.7 GB forward-only at 8 GiB (same file). So the curve between
  2 and 8 GiB is already smooth in bytes. It is not smooth in time (1.47× → 1.35×),
  because every byte that comes through the page cache costs CPU (§ 1).
- That residency is outside the ledger. The page cache counts against a cgroup's
  `memory.max` but not against our `Budget` (`MemoryKind::FileBacked` is recorded and not
  limited, `everygraph-core/src/memory.rs`). Under a budget below the machine's free
  memory, the cache can grow past the budget; under a cgroup equal to the budget, it
  fills the cgroup and makes reclaim run (§ 1.1, fact 3). The earlier review already named
  "page cache neither measured nor reserved" as defect 3.

### 2.2 What the best systems do (evidence)

| System | What it keeps in memory | How the amount is chosen | Evidence of a smooth curve | Card |
|---|---|---|---|---|
| DuckDB buffer pool | persistent pages and temporary buffers in one pool, under one `memory_limit` | persistent pages "kept in memory as much as possible"; evicted first because they need no write; temporary buffers spill only when the pool is full | Kuiper'24: aggregation "gracefully degrades" past the limit, where HyPer's switch to an external algorithm makes a "significant performance cliff" (ICDE'24, evaluation, Fig. 5 and Tables II–III) | `duckdb-2026`, `kuiper-2024-aggregation` |
| DuckDB `TemporaryMemoryManager` | each memory-hungry operator registers a state with its remaining size and a minimum reservation | a cost function over all active states (geometric mean of reservation ÷ size, plus a materialization penalty), solved greedily in 5n steps; at most 90% of the limit; each state keeps room for 8–32 minimum reservations of others | the reservation is updated at the operator's sync points, so memory moves to where it lowers cost | `duckdb-2026` (`src/storage/temporary_memory_manager.cpp`) |
| GraphMP | "compressed edge cache": as many edge shards as fit, admitted first come, never evicted | picks the compression of the cache by `S ÷ γ ≤ C` (graph size, ratio, cache size); if nothing fits, the densest mode and "caches as many shards as possible" | EU-2015 PageRank, 10 iterations: 48,650 s with the page cache only, 42,075 / 34,077 / 9,678 / 5,868 s with caches holding about 20%, more, 84.3% and 100% (HDD RAID at 310 MB/s; § 4.2, Fig. 8). Time follows (1 − f): 0.86 at f ≈ 0.2, 0.20 at f = 0.843 (arithmetic). The only published time-against-residency curve found so far, and it is I/O-bound (full read) | `sun-2019-graphmp` |
| FlashGraph | SAFS, a user-space page cache, beside the vertex state | a fixed cache size given by the user | 1 GB cache: every application ≥ 65% of its speed with 32 GB; WCC and BC about 90%; PageRank the most sensitive (FAST'15 § 5.6, Fig. 14; full read) | `zheng-2015-flashgraph` |
| GridGraph | only stream buffers; "other free memory can be used by page cache to hold edge data" | the kernel | "when the volume of active edges … is smaller than memory capacity, the page cache could buffer almost all of the edges" (ATC'15 § 3 and § 4.2) | `zhu-2015-gridgraph` |
| Basc (ATC'19) and IOE-Order (FAST'22) | a static cache of edge lists chosen before the run, taken from the page cache's share | Basc: vertex pre-selection (GVS) minimizing weighted I/O; IOE-Order: degree bins, "load the first bins" | Basc § 2.3: a 6× larger page cache raised hit ratios by only 5–10% for BFS-like kernels (Twitter, FlashGraph); with the total fixed, giving more of it to the static cache "consistently improves" performance (Fig. 7). IOE-Order: BFS 17–22% faster than Norder+GVS (SATA SSD, earlier review) | `lee-2019-basc`, `yang-2022-ioeorder` |
| CAVE | a concurrent block cache | fixed share of the dataset (3% in most runs) | the blocked layout, which reads each block once per iteration, "remains unaffected by the cache size" on Friendster; the non-blocked one gains up to 5.1× over GridGraph at large caches (SIGMOD'24 § 6, Fig. 7(A)) | `papon-2024-cave` |
| ACGraph | a 4 KiB-frame buffer pool | fixed by the user | "insensitive to cache pool size once it exceeds a modest threshold (e.g., 40 MB)" (§ 6.1): with asynchronous execution, the pool barely matters | `chen-2025-acgraph` |

Three lessons:

1. **Keep a fixed subset, do not cycle it.** For repeated whole scans larger than memory,
   LRU and CLOCK keep nothing useful (each page is evicted just before its reuse). A fixed
   resident subset is what GraphMP and the static caches do, and it is the optimal policy
   for a cyclic scan: with a fraction f resident, each pass reads (1 − f) of the data and
   no policy reads less. Alternating scans approach it with LRU; a pinned subset gets it
   exactly, without the page cache.
2. **Spill only the overflow.** DuckDB's lesson is that the in-memory and the external
   form must be one algorithm whose cost grows with the part that does not fit, not a
   switch between two algorithms (Kuiper'24 Fig. 1 and the evaluation). Our streamed regime is a
   switch: at a budget just below the in-RAM need, every byte of every pass is read.
3. **More memory is not always worth using.** FlashGraph's and ACGraph's curves flatten
   early when the I/O hides behind the compute. Use memory where the model says it lowers
   time, and say so in the plan.

### 2.3 A cost model for the resident fraction (arithmetic, to be tested)

For a kernel of P passes over a data part of S bytes, with a fraction f held resident
(anonymous, in the ledger, read once), the rest streamed by direct reads that overlap
the compute:

```
time per pass ≈ max(C, (1 − f)·S / B) + (1 − f)·S·k
```

- C is the compute time of a pass in RAM (from the in-RAM rate of the kernel and tier);
- B is the drive's sequential rate (a device probe, P4 of the earlier review; 7.07 GB/s
  here);
- k is the CPU cost per streamed byte, spread over the threads (≈ 0 for direct reads with
  overlap; ≈ 1.4 core-s/GB ÷ 16 for buffered reads under pressure, § 1.1).

The time stops falling at f* = max(0, 1 − C·B / S): beyond it, more residency only saves
device wear. The planner picks f = min(f*, what the budget allows). The extra budget then
goes to the next user by the model (a block cache for a random phase, larger windows, more
threads), or stays unused, and the plan says which.

Arithmetic for Friendster PageRank on this machine: C = 34.7 s ÷ 11 passes = 3.15 s,
S = 10.32 GB, B = 7.07 GB/s, so C·B = 22.3 GB > S and f* = 0. With direct reads and
overlap, residency should not matter for this kernel here: 2 GiB is enough, and 12 GiB
would buy nothing. The same kernel on a SATA SSD (B ≈ 0.5 GB/s) gives f* = 0.85: then the
curve from 2 to 12 GiB is steep, and residency is the main lever. For WCC (C ≤ 0.48 s in
RAM for the whole kernel, `wcc-ram`) f* ≥ 1 − 0.48 × 7.07 ÷ 10.32 = 0.67 even on this NVMe. So the answer to
"use the budget" depends on the kernel's compute per byte and on the drive, and the
planner can compute it.

**What is not known.** C for each kernel and tier on each machine (the planner's
constants are exploratory, #240), and whether pinned residency costs anything in the
decode path (a hit is a decode from the heap, the in-RAM path). P1 settles k for direct
reads on this machine: about 0.07 core-s of system time per GB and no extra user time
(§ 1.6), so k ≈ 0. It also shows that the overlap term is not yet free: the 8% of idle
cores is the `max(C, …)` assumption not holding without read-ahead (H2). And P3 gives k
for a page-cache hit: about 0.24 core-s per GB of system time plus extra user time, so a
resident part held by the page cache is not equivalent to one held in the heap.

### 2.4 How the residency could be built (a sketch for r11-architecture)

- **What is resident:** whole tasks of the stream, a contiguous prefix of the data part,
  or the tasks of the densest blocks. For a whole scan the choice of which blocks does not
  change the bytes. For a frontier or an active-set kernel it does: keep the blocks of the
  highest-degree nodes (IOE-Order's bins) or of the blocks that the active set visits most.
- **Where:** a `Source` that wraps `CompressedStream` and a pinned `SegVec<u8>` of the
  resident records, both behind the same `scan`. The oracle's cross-source check then
  covers it as one more source; determinism is untouched, because sources change bytes,
  not results (PR #254's 84,810 runs).
- **The planner** computes f* (§ 2.3), reserves the resident bytes in the ledger, and
  writes in the plan document what it kept and why.
- **Random phases** (Leiden level 0, layout, tiles) already have a budgeted block cache
  (#178, closed). The same model says how much of the leftover budget the cache gets.

### 2.5 The smallest experiments

- **E-R1 (no code):** the cgroup at 12 GiB with buffered streaming (page cache as the
  resident set) against `--direct 1` at 2 GiB, Friendster PageRank and WCC. If direct at
  2 GiB matches buffered at 12 GiB for PageRank, the model's f* = 0 holds for that kernel.
  About 6 minutes. P1 and P3 already answer the PageRank half: direct at 2 GiB (1.081×)
  beats buffered even with every read a hit (1.147×), so buffered at 12 GiB cannot win.
  Only the WCC half is still open.
- **E-R2 (lab code, about 100 lines in the bench):** a resident prefix of size f·S read
  once into the heap, the rest direct, for f in {0, 0.25, 0.5, 0.75}; WCC and PageRank.
  The curve of time against f checks the model of § 2.3. About 20 minutes of runs.

---

## 3. Memory arbitration: a design note

**The holders of memory**, today: the kernel's O(n) state; the stream's windows and decode
batches (`reader_memory`); the block cache's frames (#178); Leiden's aggregation buckets
(#60, up to 26.8 GB spilled at 4 GiB in the lab); the derived artifacts (in-lists, raw
copy); the page cache, outside the ledger. Each is sized separately today: the planner
sizes the stream's windows from what is left after the state, and the block cache takes
its size from its caller.

**What arbitration means in the best systems:**

- DuckDB: one pool; every operator states its remaining size and minimum; a central cost
  function splits the memory; eviction order by kind (persistent before temporary, and
  six priority queues among temporary buffers, `buffer_pool.cpp`
  `GetEvictionQueueForBlockMemory`). Re-balancing happens at operator sync points.
- Velox: hierarchical pools with reservations; an arbitrator that grows one pool by
  shrinking (spilling) another, or aborts (PVLDB'22; card in the earlier review).
- DataFusion: a `MemoryPool` trait with three pools (`datafusion/execution/src/memory_pool/pool.rs`
  @ a2648db7, Apache-2.0): unbounded; greedy (first come, first served, for one spillable
  operator); and `FairSpillPool`, which gives unspillable reservations memory first come,
  first served, and caps each spillable reservation at
  `(pool_size − unspillable) ÷ number of spillable reservations`. An equal split, with no
  cost model.

**What fits Everygraph.** Our phases are few and known before the run, unlike a query
mix. So most of the arbitration can be done by the planner, ahead of time, which keeps the
"refuse before work" promise:

1. **Plan time.** For each phase, list the holders and their curves: state (fixed), resident
   fraction (§ 2.3), windows (fixed by threads), cache (a miss curve, or a fixed size from
   #178's measurements), buckets (spill bytes fall as their memory grows). Split the budget
   by the cost model; record the split in the plan document.
2. **Order of eviction when a phase needs memory back:** read-ahead windows first; then,
   between cache frames and resident records (clean, re-readable from `.eg`) and spill
   buckets (dirty, must be written), the order the cost model gives for the phase.
   **Corrected by a full read:** checkpoint 1 said "clean before dirty, DuckDB's order".
   Kuiper'24 § VII measured the opposite result depending on the load: evicting persistent
   (clean) pages first was fastest with one query (66.8 s against 69.8 and 72.1 s) and
   slowest with four (293.5 s against 216.4 s mixed and 135.9 s temporary first),
   because the evicted clean pages were read again and the run thrashed. DuckDB 0.9.2
   used one mixed LRU queue; the priority queues in today's code (`duckdb-2026`) are a
   later choice whose evaluation we have not read. So no fixed order is safe: re-read
   bytes against written bytes is a per-phase cost, which our planner can compute.
3. **Between phases**, the reservation of the phase that ends returns to the pool, and the
   next phase takes its planned share. This is DuckDB's sync point, at a coarser grain.

**Smallest experiment:** out-of-core Leiden, level 0 then aggregation, at 8 GiB: a static
split (today) against moving the block cache's frames to the aggregation buckets when
level 0 ends. Count spill bytes, re-read bytes and time; run both eviction orders. It needs #60's production code; until then the
lab (`lab/m1-02-ooc-leiden`) can do it by hand.

---

## 4. Run-time adaptation without changing results

**Rule.** Anything that changes only bytes, residency, read mode, window size or the
thread count may change during a run, because results are bit-identical across sources,
regimes, budgets and thread counts (ADR 0014, D14; the oracle's cross-source check). What
must not change mid-run is anything result-bearing: visiting orders of Leiden (ADR 0015),
the sub-round schedule, or seeds.

**What can adapt, in order of value:**

1. **Between passes of a multi-pass kernel:** the resident fraction and the read mode. If
   the refaults of a pass exceed the plan's estimate (#296's monitor), the next pass can
   switch from mapped to streamed, or from buffered to direct, instead of refusing. #296
   today plans only a refusal.
2. **Within a pass:** the reader's queue depth and window size, from observed read times
   (CAVE fixes concurrency by a device probe; ACGraph by an online scheduler).
3. **Between phases:** the memory split (§ 3).

**Signals.** Refaults per pass (#296's plan), the cgroup's system time per byte read
(§ 1.1 shows it is a clean signal: 1.33–1.45 s/GB whenever the page cache works against
the limit), and PSI, the kernel's "lost work due to resource shortage" metric that Meta's
TMO uses to decide how much memory to offload (Weiner et al., ASPLOS'22, § 3.2; read in
part here, in full by the earlier review). PSI is Linux only; the refault count is the
portable fallback through `/proc/self/io` read bytes.

**Evidence for the mapped case.** Crotty et al. (CIDR'22, full read) measured `mmap` at
2–20× below `O_DIRECT` once the page cache must evict (single-threaded `kswapd`, TLB
shootdowns, page-table contention; 64 cores, fast NVMe, read-only). Their advice is to
use `mmap` only when the working set fits. So the mapped regime should stay the "fits in
what is left" regime, and the switch above (mapped → streamed direct) is the right
response to refaults, not more mapped memory.

**Limits.** A switch costs one pass or one phase of reads at most. Adaptation must not
hide a plan that is wrong by much: #296's refusal stays for the case where no regime
fits. The decision log goes into the result's provenance (m3-29).

**Smallest experiment:** Friendster PageRank mapped under 8 GiB (the thrashing case of
#296), with a hand-made switch to the streamed source after pass 1 when refaults exceed
one data part. Bytes and time against mapped-only and streamed-only. Bench-only code,
about 50 lines.

---

## 5. DuckDB techniques that avoid cliffs, and where each fits

From DuckDB's code (`duckdb@16b8f5f1`, MIT) and the two papers. Card `duckdb-2026`.

| Technique (DuckDB) | Where | Fits Everygraph as |
|---|---|---|
| One memory limit for persistent pages and intermediates; "kept in memory as much as possible" | buffer manager | resident fraction in the ledger (§ 2), instead of the page cache outside it |
| Spill only the overflow; same data layout in memory and on disk ("page layout that can be spilled", Kuiper'24 § III) | aggregation, join, sort | Leiden's buckets already do this in the lab (#60: "each held in RAM while the accountant allows and written to a file otherwise"); keep it in production |
| Reservations by state with minimums; cost-based split; 90% cap; room for other states | `temporary_memory_manager.cpp` | the planner's plan-time split (§ 3); minimums = our "refuse with the smallest budget" |
| Eviction order by kind; later partitions evicted first | `buffer_pool.cpp` eviction queues | clean before dirty (§ 3); the lab already demotes later buckets first (`sota-io-memory.md` row m1-02) |
| Adaptive radix bits: more partitions only when going external | `radix_partitioned_hashtable.cpp` `SetRadixBitsToExternal` | Leiden aggregation: bucket count from the budget, not fixed |
| Default limit at 80% of RAM, min with the cgroup | config | already in `sota-io-memory.md`; our headroom issue is #m3-25 |
| Temp-file compression, adaptive | temporary file manager | spill records compressed (the earlier review's C4) |

What DuckDB does **not** offer us: determinism across budgets (not a goal there), and
refusal before work (it fails mid-query when an operator cannot spill, per its OOM guide:
`string_agg`, ordered aggregates, many blocking operators).

---

## 6. Work avoidance, ranked

Rank by expected value for 0.1 and Graphalytics, with conditions.

| # | Technique | Kernels | Condition where it helps | Determinism | Evidence | State |
|---|---|---|---|---|---|---|
| 1 | Read nothing twice in a pass; drop passes that only recompute a constant (H5: the loop count) | PageRank and every kernel that takes strengths | always out of core; 1/11 of PageRank's bytes | safe | `degrees.rs`; § 1.3 | new |
| 2 | BFS direction by bytes; parents found during the push (S6) | BFS | out of core; BFS read 20.2 GB for a 10.32 GB store | safe | earlier review; #240 | planned (#240) |
| 3 | Read only active records (Seraph's on-demand reads) | WCC finish, bottom-up BFS, k-core, SSSP | active set sparser than about one node per 4 KiB of records | safe | Seraph FAST'24; PR #254 built it | built |
| 4 | Skip blocks with no active node (GridGraph's selective scheduling) | all frontier kernels | shrinking active sets | safe | GridGraph ATC'15 § 3 | built (task skip) |
| 5 | Resident fraction (§ 2) | every multi-pass kernel | slow drives, cheap kernels (f* > 0) | safe | GraphMP; FlashGraph Fig. 14 | new |
| 6 | Reuse a loaded block for monotone kernels (CLIP, ACGraph worklist, Seraph pre-computation) | BFS, SSSP, WCC by labels, k-core | many passes with small active sets (high diameter) | safe only for unique fixpoints | earlier review P5 | not planned |
| 7 | Bound-based pruning (Gem) | point-to-point and monotone queries | needs a bound: a sketch or landmarks | safe if the bound is exact | Gem's abstract only (full text missing) | not planned; blocked by missing text |
| 8 | Future values (LUMOS, Grafu): compute iteration i+1's contributions from data loaded in iteration i | PageRank-like BSP kernels | slow drives; LUMOS saw 1.8× on one HDD and about 1.4× on SSDs (earlier review) | changes the evaluation order of sums: safe only if the sum order stays fixed | LUMOS ATC'19 (earlier review, helper); Grafu abstract | reject for now: our I/O hides behind compute (§ 2.3) |
| 9 | Active-subgraph rewrite (dynamic shards, ATC'16) | long-tail kernels | many passes over a small active set | safe | earlier review P6 | defer |

Gem's and Grafu's full texts are missing (missing.md); items 7 and 8 rest on abstracts and
on the earlier review's reading of LUMOS.

---

## 7. Semi-external against fully external

- **Semi-external** (O(n) state in memory, edges streamed): every kernel of 0.1 that has a
  scan form. The planner refuses when the state does not fit. At about 20 B per node for
  PageRank (PR #254), 2 GiB covers about 100 M nodes and 16 GiB about 800 M (earlier
  review, arithmetic).
- **Fully external** (state on disk too): Seraph's vertex passing, GridGraph's 2-D grid,
  GraFBoost's sort-reduce. The deterministic form is the 2-D grid with ascending-source
  sums (earlier review P7, #114).
- **What blocks fully external for each kernel:** PageRank and WCC need a grid artifact
  and a destination-range schedule; BFS and SSSP need a frontier on disk; Leiden needs the
  community array out of core, which no system in this area does.
- Nothing new in this checkpoint changes the earlier conclusion: defer to #114. Seraph's
  TOS version (2025) may add to it; its text is missing.

## 8. Where out-of-core Leiden loses its I/O (shared with r3)

From ADR 0029 and #178/#60, not re-measured: the deterministic mode reads about 4.7× the
bytes of the fast mode, because sub-rounds visit groups of 16 nodes and refinement single
nodes, so a frame is read again in many sub-rounds (304.7–330.7 GB at 8 GiB against
262.6 GB through `MADV_RANDOM`). Read-ahead adds 8.5%. Two levers from this area apply:
the schedule is known in advance (prefetch by schedule, Belady eviction by next use), and
a resident fraction of the store sized by § 2.3 (for Leiden C is large, so f* is near 0 on
NVMe, but the random reads make B the random rate, not the sequential one). r3 owns the
algorithmic side (visiting order).

## 9. Claims of the handoff checked here

| Claim | Check | Result |
|---|---|---|
| Baseline table (34.669 / 46.823 / 50.041 / 50.999 s; 10.600 / 68.680 / 111.691 / 123.418 GB) | recomputed from the result file | correct (medians) |
| "`cache.mode` says warm although the command calls DONTNEED" | the spec evicts `adjacency.data` before every run | correct: the data part starts cold in every streamed row; the label is wrong. The in-RAM row is also cold-loaded; its timer starts after the load |
| "RSS is not the whole cgroup" | `memory.peak` 2 GiB at the 2 GiB limit; anonymous 1.58 GiB | correct; the rest is page cache |
| "Check the maxima" | maxima within 0.6% of the medians | ratios unchanged |
| "2.42 GB/s at 2 GiB would need about 4 GB/s to reach 31 s" | 123.4 GB ÷ 31 s = 3.98 GB/s | arithmetic correct, but the premise is wrong: the run is CPU-bound, not bandwidth-bound (§ 1.1). Higher bandwidth alone would not shorten it |
| ACGraph "about 20–25 s", "PPR/forward push, not global PageRank" | ACGraph § 6.1: PageRank is forward push from a uniform residual, r_max = 10⁻¹⁰; times only on log-scale bars | the workload claim is correct; the seconds are read from a log-scale figure and cannot be quoted |
| ACGraph's Friendster is the SNAP variant | ACGraph Table 1: 66 M nodes, 3.6 B edges, 15 GB, undirected | same variant as ours (65.6 M, 3,612 M adjacencies) |
| KedaGraph 107.74 s, LUMOS 352.83 s at 8 GB (Tab. 3) | the text is behind Springer's client challenge | not verified; missing.md |
| Lab 1.08× | § 1.2 | real, but a different experiment (direct, raw, 32 threads, loaded machine) |

## 10. Architecture notes (how the systems read structure their code)

- **DuckDB:** memory policy lives in two classes (`BufferPool` for eviction,
  `TemporaryMemoryManager` for the split); operators only state their sizes through a
  `TemporaryMemoryState` and react to the reservation they get
  (`radix_partitioned_hashtable.cpp`). The operator does not know the policy. This is the
  shape a planner-owned split would take here: kernels state their curves, the planner
  splits.
- **FlashGraph:** the I/O layer (SAFS) is a separate library with its own cache and
  asynchronous interface; vertex programs run "in the SAFS page cache" through a callback
  (FAST'15 § 3.1–3.3). The engine never calls the OS for reads.
- **Everygraph:** the same separation exists: `ByteSource` (core, no OS calls),
  `everygraph-io` (`FileSource`, `ReadPool`), the edge-map `Source` trait over both. The
  missing piece is a memory curve per holder that the planner can split (§ 3).

## 11. Coverage of this checkpoint

**Covered:** the cause analysis of the 1.47× from the result file and the code (no new
run); smooth use of the budget, with evidence from DuckDB (code), GraphMP, FlashGraph,
GridGraph, Graphene and ACGraph (texts read here, parts named in the cards); DuckDB's
memory code; the gaps of the earlier review searched again.

**Covered in checkpoint 2:** experiments P1 and P3 (§ 1.6); the citation graph's 400
candidates, triaged in queue.md; full reads of GraphMP, FlashGraph, Kuiper'24, Crotty'22
and Didona'22 (the first two and Kuiper'24 were partial before). Full reads in the area
went from 0 to 5 papers, plus our own experiment.

**Not covered yet (the frontier):**
- Full texts still missing: Gem, ChunkGraph TOS, the CSUR survey, KedaGraph's tables,
  Seraph TOS, Grafu, RealGraph+ (missing.md).
- Read only through the earlier review, without a new full read here: LUMOS, Blaze, CAVE,
  Mosaic, X-Stream, GraphChi, CLIP, LeanStore, vmcache, TriCache, io_uring (Jasny),
  Velox, Kuiper'25 (hash join). Their cards say so.
- Not read at all: Polars memory code (DataFusion's `pool.rs` was read for § 3); uCache, Calico, StreamCache,
  ScalaCache, AnyBlob, ExtMem, Lightswap, TMO, STXXL (the earlier review read several of
  these; no card here yet); GraphSD, HUS-Graph, LOSC (cost models for the read mode;
  local copies exist under `sota-2026-11-26/papers/ooc/recent/`).
- The citation graph ran (coordinator, 2026-11-30) and is triaged; about 35 accepted
  candidates are not read yet (queue.md, "Accepted: … to read").
- The two search passes that PROTOCOL.md needs for coverage, and the 50 full reads of a
  full survey: not reached. The queue lists the frontier.

## 12. Takeaways

"Depth" says what each takeaway rests on: *full* (our own measurement, code, or sources
read in full) or *partial* (at least one source read in part; named).

| # | Takeaway | Evidence | Depth | Where it goes | Decision proposed |
|---|---|---|---|---|---|
| T1 | **Corrected by P1/P3.** The semi-external PageRank's gap (1.40× on current code, 1.47× official on older code) comes entirely from buffered reads under a hard limit: about 2/3 system time (reclaim, insertion, refault) and 1/3 user time that buffered reads cause. The stream path itself (windows, batches, decode) costs no measurable user time. The drive is not the limit | result file (§ 1.1); P1/P3 exploratory (§ 1.6) | full (our measurement) | #46, #240 | record; an official run before any public number |
| T2 | **Direct reads alone reach 1.08×** at 2 GiB (exploratory), meeting #46's ≤ 1.35×. Overlap of reads and compute can give at most the remaining 8% for this kernel and drive (H2 untested: P2) | P1 (§ 1.6) | full (our measurement); FlashGraph and Graphene as context (FlashGraph full, Graphene partial) | #46 (planner rule: direct for the streamed regime) | adopt direct reads; experiment P2 before building read-ahead |
| T3 | No product caller opens the streamed data part for direct reads; #46's tick says the planner chooses the mode. P1 shows the cost: 1.40× against 1.08× | grep of `open_direct` at f95d5749; P1 | full (code) | audit (a0), #46 | fix the code (T2), then the text |
| T4 | PageRank still reads the lists once to build strengths (11.005 parts with 10 iterations); the twelfth pass of the official run (`loops()`) was removed by PR #339 | `degrees.rs`; P1 | full (code and measurement) | #47 or #240 | adopt after a check that the strength pass is only for loops |
| T5 | Residency should be explicit, in the ledger, sized by f* = 1 − C·B/S. The page cache gives it outside the ledger at a CPU cost even on hits (P3: 1.147× fully cached against 1.081× direct). On this NVMe, f* = 0 for PageRank (direct runs are flat from 2 to 8 GiB); on slow drives or cheap kernels f* > 0, as GraphMP's HDD curve shows | §§ 2.3, 1.6; GraphMP (full), FlashGraph (full), DuckDB (code) | full | #45, r11-architecture | experiment E-R2 (WCC, and PageRank on a slower device if one exists) |
| T6 | **Corrected by a full read.** Arbitration can be done by the planner per phase, but the eviction order between clean (re-readable) and dirty (spilled) data must come from the per-phase cost, not a fixed "clean first" rule: Kuiper'24 measured that rule as best with one query and worst with four | § 3; Kuiper'24 § VII (full); DuckDB code | full for the correction; DuckDB's current priority queues are code-read only | #45, #60 | design, then the Leiden split experiment (§ 3) with both orders |
| T7 | Adapt between passes instead of refusing, for anything that changes only bytes; the mapped regime should switch to streamed direct when it refaults, since `mmap` under eviction is 2–20× below direct reads (Crotty'22) | § 4; D14; Crotty'22 (full) | full for the mapped evidence; TMO (PSI) read in part | #296 | experiment (§ 4) |
| T8 | The handoff's bandwidth premise (4 GB/s needed) does not hold: the run is CPU-bound, and direct reads at 2.9 GB/s average already give 1.08× | § 1.1, § 1.6 | full (our measurement) | REPORT | record |
| T9 | The storage API matters only for the random phases (4 KiB requests), not for the large sequential windows: synchronous direct `pread` costs 0.07 core-s per GB in P1. io_uring with kernel submission polling needs spare cores and can collapse without them | P1; Didona'22 (full) | full | #240, block cache `ReadPool` | monitor |

## 13. Answers to QUESTIONS.md, where this area applies

- **Avoid useless work:** § 6, ranked. The cheapest new one is H5 (a pass that recomputes a
  constant).
- **Use the resources given well, no cliffs:** § 2. The cliff today is the switch from in
  RAM to streamed: the streamed regime reads every byte of every pass, whatever the
  budget, and only the page cache (outside the ledger) smooths it. The fix is an explicit
  resident fraction chosen by a cost model.
- **Memory arbitration, run-time adaptation, determinism:** §§ 3–4. Both are compatible
  with D14 as long as they change bytes, not orders.
- **Semi-external against fully external:** § 7.
- **One adaptive engine or several:** in this area, one engine with several sources behind
  one `Source` trait has held (PR #254's oracle); residency is one more source, not a new
  engine.
- **Questions this area cannot answer yet:** Gem's pruning (full text missing); the
  survey's taxonomy (missing); the machine-independent value of f* (needs the device
  probe on other drives: no SATA SSD or HDD on this host).
