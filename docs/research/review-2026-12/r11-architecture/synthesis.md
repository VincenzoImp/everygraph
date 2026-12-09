# r11-architecture: synthesis

Area: the planner, the use of the memory budget, and the engine and repository
architecture. Status: checkpoint 2 (continuation round of 2026-11-30); not saturated
(§ 6 says what is missing).

This file holds the two design notes the area owes:
- **Design note 1** (§ 2): the planner and the use of the budget.
- **Design note 2** (§ 3): the engine and repository architecture.

§ 4 answers the questions of QUESTIONS.md that apply. § 5 is the takeaways table. A
finding here is not a decision: it becomes one only through the plan or an ADR.

Labels, as CLAUDE.md § 3 asks:
- *official*: a number from an official result file, named beside it;
- *exploratory*: a count that load does not change, or an A/B ratio, with its source;
- *arithmetic*: computed here from the numbers named;
- *estimate*: a guess with its basis;
- *extrapolation*: said each time.

## 1. What was read

**Our code**, at `2c861d69`:
- read in full: `crates/everygraph-kernels/src/planner/mod.rs`, `planner/cost.rs`,
  `run.rs`;
- read in part:
  - `planner/document.rs` (steps, reason, JSON, display: lines 380–705);
  - `edge_map/mod.rs` (lines 1–450 and 575–1000: drivers, settings, plan);
  - `edge_map/source.rs` (lines 1–200: the `Source` trait);
  - `edge_map/compressed_stream.rs` (lines 1–330);
  - `everygraph-core/src/memory.rs` (lines 1–120 and the API);
  - `block_cache.rs` (header);
  - `everygraph-io/src/file.rs` (header and open modes);
  - `everygraph-cli/src/run.rs` (lines 355–400);
  - `everygraph-py/src/kernels.rs` (lines 1–80).
- the audit of 2026-11-27 (`$EVERYGRAPH_LIBRARY/review-2026-12/engine.txt`,
  `q8-history.txt`), checked against the code where this note relies on it.

**Result files:**
- `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (official, all
  36 rows);
- the `planner-kernels` rows of
  `9f0476a5d069:bench/results/edge-map/20261127T000435Z-2510b9c16c0a.jsonl` (official).

**Sources:** 52 cards in `cards.md`.
- 15 from code or source documents: DuckDB (two), Velox, DataFusion (two), Polars (two),
  GBBS, Gunrock, NetworKit, LAGraph, Neo4j GDS, GDAL, Linux, Spark's documentation.
- 35 from papers and one thesis. Read in full: 9 (Dageville 2002, Haritsa 2020, Raman
  2004, Chou 1985, Kohn 2018, Xue 2024, Wolf 2018, GAIL 2015, and Chapter 5 of Kuiper
  2026). The others are partial, secondary or abstract, as each card says.
- Full reads in total (papers, the thesis chapter, two documents read whole, and 13 code
  reads): 24 after this round, against 17 before it (3 papers, 2 documents and 12 code
  reads). This is the coordinator's target of 15–25 per area, not the protocol's 50.

Some cards were read by helper agents of this area. Each such card says so, and names the
lines its key claim was checked on.

**Other areas' work folded in** (read on their branches, not repeated):
- r1-ooc: experiment P1/P3 (`r1-ooc/experiments/p1-p3.md`, exploratory), its synthesis
  §§ 2–4 (the resident-fraction model f*, arbitration, run-time adaptation) and its
  withdrawn "clean before dirty" eviction rule;
- r2-kernels: `primitives.md` and synthesis § 6 (extensibility of GBBS, Ligra, GraphIt,
  LAGraph, NetworKit, Icebug);
- r7-trust: synthesis § 3.2 and T3 (planner tests on estimates only, `ba-2024-cert`);
- r8-scale: synthesis L1–L3 and § 3 (the per-node array type);
- r12-interfaces: T9 and card `gdal-2026-cli`, checked here in GDAL's code
  (`gdal-2026-algorithm-registry`);
- r2-kernels' card `zhang-2018-graphit`: its §4, §6.4 and §7.3 were re-read here.

## 2. Design note 1: the planner and the use of the budget

### 2.1 What the planner does today

The planner decides once, before any work (`planner/mod.rs:392-451`). Every decision is a
threshold.

| Decision | Rule | Code |
|---|---|---|
| Regime | in memory if the compressed data fits beside the peak; else streamed if the stream's readers fit; else mapped | `mod.rs:507-515` |
| Threads | the most threads whose peak fits; then, if the plan is mapped, the most threads that are not mapped. No time comparison | `mod.rs:419-436` |
| Raw tier | BFS only, after `break_even` traversals, if copy and state take at most 9/10 of the budget | `mod.rs:465-480`, `cost.rs:97-99, 454-456` |
| Stream window | half of what is left, shared by the readers, clamped to 4 KiB … 8 MiB | `cost.rs:394-415`, `compressed_stream.rs:178-181` |
| Default budget | half of the memory free now | `cost.rs:466-468` |

The time model is continuous: in the mapped and streamed regimes it charges
`uncached = data − (budget − peak)` bytes per pass at a fixed read rate
(`cost.rs:565-569`). It assumes the page cache keeps the rest of the budget. That
assumption is wrong in two ways, shown next.

### 2.2 The measured curve

PageRank f32, 10 iterations, Friendster, 16 threads, compressed format. Official file
`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`, medians of 3. The data
part is 10.6 GB.

| cgroup limit | Source | Kernel s | Drive read GB | Page cache peak GiB | user s | sys s |
|---|---|---|---|---|---|---|
| 20 GiB | compressed, in the heap | 34.67 | 10.6 | 9.72 | 537–543 | 4.3–4.8 |
| 8 GiB | streamed | 46.82 | 67.5–69.0 | 7.15 | 633–637 | 93–95 |
| 4 GiB | streamed | 50.04 | 109.9–115.1 | 3.16 | 613–622 | 157–165 |
| 2 GiB | streamed | 51.00 | 123.3–123.5 | 1.16 | 616–623 | 178–182 |

Three readings, corrected by r1-ooc's experiment P1/P3 (`r1-ooc/experiments/p1-p3.md`,
exploratory, 18 interleaved runs, current code, 11 passes instead of 12 in the official
file):

1. **The process holds about 1.6 GiB in every streamed case.** The rest of the cgroup
   limit goes to the page cache (the page-cache peak column). The leftover is used: drive
   reads fall by 45% from 2 to 8 GiB. But time falls only 8% (51.0 → 46.8 s).
2. **The gap to RAM is CPU caused by buffered reads, not by streaming.** Per row,
   (Δuser + Δsys) ÷ 16 threads against the in-heap row (arithmetic, official file):
   - at 2 GiB: (79 + 174) ÷ 16 ≈ 15.8 s, against a measured gap of 16.3 s;
   - at 8 GiB: (93 + 89) ÷ 16 ≈ 11.4 s, against 12.1 s.

   P1 locates this CPU. With direct reads at 2 GiB the ratio to in RAM is 1.081
   [1.080, 1.110], against 1.403 [1.392, 1.444] buffered; system time falls from 152.9 s
   to 8.0 s; user time equals in RAM's (570.7 s against 568.9 s). So windows, batches and
   decode cost no measurable user time; the whole gap between 1.40× and 1.08× comes from
   buffered reads (page-cache insertion, reclaim, refault and the copy). Checkpoint 1
   said "the stream costs CPU per byte"; that is wrong in its attribution (T1).
   - Even with every read a page-cache hit (P3), the buffered stream costs 1.147×: the
     copy from the page cache alone is about 0.24 core-s per GB.
   - The drive is not the limit: the direct runs read at 2.9 GB/s on average, the drive
     reads 7 GB/s.
3. **With direct reads, the budget between 2 and 8 GiB does not matter**: the three
   direct cases are within 1% of each other, and their memory peak is 1.58–1.70 GiB
   whatever the limit (P1). The remaining 8% is idle cores (no overlap of reads and
   compute), not bytes read.

**The step at the in-memory threshold.** By `mod.rs:507-515`, this graph goes in memory
when the budget holds the data (10.6 GB) plus the peak (about 1.6 GB): about 12.2 GB
(11.4 GiB, arithmetic).
- With today's buffered stream: about 47 s up to 11.4 GiB, then about 35 s, a step of
  about 1.35× for 1 GiB (**extrapolation**: no run between 8 and 20 GiB exists).
- With direct reads: a step of about 1.08× (P1's ratio, exploratory), with a flat curve
  below it.

This is the 63/64 GiB cliff of QUESTIONS.md, on this graph. The owner's example ("12 GiB
given, 15 needed, streams with 2, 10 unused") holds for the ledger. Under a cgroup the
10 GiB go to the page cache, which saves drive reads but costs CPU. With direct reads the
10 GiB stay unused, and for this kernel on this drive that is the right choice: they
would buy at most the 8%.

**Without a cgroup** (`--memory 12GB` sets only the ledger), the page cache is outside the
budget. It may hold the whole file or nothing, depending on the machine. So the leftover
is neither counted nor controlled (card `linux-2026-workingset-mglru`).

### 2.3 The time model's accuracy

The constants come from one graph, orkut (`cost.rs:34-42`). That breaks CLAUDE.md § 3
("never generalize from one graph").

**In memory** (arithmetic from `cost.rs:48`, `cost.rs:544-551` and the result files):
- The model's PageRank estimate for Friendster in memory is
  3.61 × 10⁹ entries × 0.126 ns × 12 passes = 5.5 s.
- Measured in the heap: 34.7 s. That is 6.3× off.
- Per entry and iteration:
  - Friendster costs 0.96 ns (f32);
  - orkut costs 0.097 ns (f64, official
    `9f0476a5d069:bench/results/edge-map/20261127T000435Z-2510b9c16c0a.jsonl`,
    `planner-kernels/kernel=pr64/source=mmap/t16`).

  Friendster's per-node state does not fit the last-level cache. GAIL (card
  `beamer-2015-gail`, read in full) factors time into work × memory requests per edge ×
  time per request, and shows the middle term changing with locality (0.24 to 1.14
  requests per edge for three BFS versions on one graph). A constant per entry is
  therefore the wrong shape across graphs.

**Streamed:**
- The model estimates 36.4 s at 2 GiB and 16.6 s at 8 GiB (arithmetic, 3.9 GB/s read
  rate, `cost.rs:88`).
- Measured, buffered: 51.0 and 46.8 s (official). With direct reads the two budgets
  differ by under 1% (P1, exploratory).

So the model gets the level wrong (6× in memory), the shape wrong (it predicts a 2.2×
change from 2 to 8 GiB; buffered reality is 1.09×, direct reality 1.0×), and the cause
wrong. It charges drive time for bytes it assumes the page cache misses; the real cost
of buffered reads is CPU in the kernel, and with direct reads the drive hides behind
compute except for the 8% of idle cores. It also predicts **no** step at the in-memory
threshold: at that budget `uncached` reaches 0 smoothly.

r1-ooc's model has the right shape for a pass-based kernel (r1 synthesis § 2.3):
time per pass ≈ max(C, (1 − f)·S / B) + (1 − f)·S·k, with C the in-RAM compute time of a
pass, S the data bytes, B the drive's rate, k the CPU cost per streamed byte (≈ 0 for
direct reads, P1) and f the resident fraction. Time stops falling at
f* = max(0, 1 − C·B / S). Friendster PageRank on this NVMe: f* = 0 (arithmetic in r1).
WCC: f* ≥ 0.67. A SATA SSD: f* ≈ 0.85 for PageRank. The planner can compute this from the
index and three machine constants.

So a planner that picked plans by today's model's seconds would choose badly. Fixing
cliff C5 by "compare seconds" (engine.txt) needs a recalibrated model first (experiment
E3). Two full reads lower how exact it must be. Kohn et al. switch modes from measured
rates and note that "adaptive execution only requires rough extrapolations"
(`kohn-2018-adaptive`): the first pass can re-measure C. Wolf et al. pick, among plans
within 1.2× of the estimated best, the one least sensitive to the uncertain input
(`wolf-2018-robustness`); here the uncertain inputs are C, B and k, not sizes.

### 2.4 Options for using the budget smoothly

Ranked by evidence and cost, after P1. Each keeps results bit-identical (DESIGN D14).
Every source hands out the same lists, and blocks are cut by node count alone
(`edge_map/mod.rs:47-80`).

**O0. Direct reads in the product's streamed path** (r1-ooc's T2–T3; first).
- `open_direct` is used only by benchmark examples and tests today (r1, at f95d5749).
- P1: 1.403× → 1.081× at 2 GiB for Friendster PageRank (exploratory), flat from 2 to
  8 GiB. It removes most of the cliff C3 before any residency exists.
- It also makes the leftover budget idle instead of page cache. That is correct when
  f* = 0, and it makes the next options measurable, because nothing outside the ledger
  holds data any more.

**O1. A resident-prefix source** (after O0 and E2; value depends on f*).
- What it does:
  - It holds the records of the first R bytes of the data part, block-aligned, in a
    buffer reserved in the ledger.
  - It streams the rest through `CompressedStream` with direct reads.
  - Bytes read per pass: exactly D − R. This is deterministic and countable, in the shape
    of CoorDL's MinIO cache (`mohan-2021-coordl`) and GraphMP's never-evicted edge cache
    (r1's `sun-2019-graphmp`: time follows 1 − f on an HDD).
  - In a cyclic scan it hits as often as MRU, alternating LRU or the optimum MIN (cards
    `belady-1966-min`, `chou-1985-dbmin`). It is the only one of these that the ledger can
    count.
- **Form: O1a.** A `ByteSource` wrapper under `CompressedStream`: resident bytes are
  copied from memory instead of read. About 100 lines (estimate). Checkpoint 1 left O1a
  against O1b (decode straight from the buffer, 300–400 lines) to E2. P1 decides it: the
  copy into the window costs no measurable user time (H3 falsified), so O1b's extra code
  buys nothing measured. Choose O1a.
  **Reopened by E2 (coherence pass):** [experiments/e2.md](experiments/e2.md) § 5
  measured the copy of resident bytes at 0.66 core-s per GB of user time. P1 saw no
  such cost because there the device wrote into the window. O1a with every byte
  resident is 1.15× of in RAM. The form is open again: decode resident records in
  place (O1b), or make the in-memory regime the F = 1 end of the ramp.
- **Where it helps.** Only where f* > 0: kernels with little compute per byte (WCC,
  degrees, the strength pass) and slower drives. For Friendster PageRank on this NVMe it
  can give at most the 8% of idle cores, and overlap of reads and compute (r1's H2) is
  the cheaper lever for that 8%.
- It is still the shape the owner asked for: the same source covers R from 0 to D, so the
  in-memory/streamed switch becomes a ramp (a single algorithm across the memory range,
  as Kuiper 2026 §5.2 argues for hash joins and Smooth Scan for access paths; cards
  `kuiper-2026-thesis`, `borovica-2015-smoothscan`).

**O2. Resident blocks first, for passes whose result does not depend on order.**
- Run the resident tasks first and stream the others while they compute (cards
  `zukowski-2007-cscans`, `kumar-2020-quiver`). This is one form of the overlap that P1
  shows is missing.
- Allowed for PageRank, degrees and weak components, whose reduction blocks are fixed.
  Not for Leiden's sub-rounds.
- Needs an "order-free pass" flag per kernel (§ 3.3 capability sheet).
- Small change: the task order in `Plan::run` already reverses (`mod.rs:968-978`).

**O3. A partial raw tier.** The resident part decoded to raw arrays instead of compressed
bytes.
- PageRank on the raw CSR is the fastest path measured (#339). ADR 0004 forbids the full
  copy for PageRank, because the decode does not repay itself. A partial copy has the same
  break-even per byte.
- Defer until O1 is measured.

**O4. A cache sized to what is left, evicted on refusal** (`velox-2026-arbitration`'s
`AsyncDataCache` in the slack).
- For random access (BFS, k-core, Leiden level 0), where a prefix is the wrong set.
- `BlockCache` exists but has a fixed size, and has not beaten `MADV_RANDOM` on bytes
  (D11).
- Defer to r1-ooc's evidence on random access. A lead for frontier kernels: widen random
  reads to sequential runs as the frontier grows, as Smooth Scan's "flattening" does
  (`borovica-2015-smoothscan`; r1's question).

**O5. Keep the page cache as the leftover's user** (today). It works only under a cgroup,
it is not counted, and it costs CPU even on hits: fully cached buffered reads are slower
than direct reads from the drive (1.147× against 1.081×, P3). Do not build on it.

**O6. A budget-sized chunk count for a derived layout** (r2-kernels `primitives.md` § 4,
inference, not measured). If partition-centric PageRank lands (#22), its value bins can
be produced and consumed in chunks whose count is a free function of the budget, with the
order of addition fixed. A second holder with a smooth curve, for the division of § 2.5.

### 2.5 How the planner should divide the budget

The shape: every holder of memory declares three numbers, and one function divides the
budget. This is DuckDB's `TemporaryMemoryManager` (card `duckdb-2026-tempmem`: minimum,
remaining size, materialization penalty), DBMIN's locality sets with admission control
(`chou-1985-dbmin`), and Polars' grant `min(wanted, f × free)` (`polars-2026-ooc`).

**Evidence for a cost-based division** (Kuiper 2026, Ch. 5, read in full;
`kuiper-2026-thesis`). DuckDB's TMM minimizes M·(1 − T), with M the weighted fraction of
each holder not in memory and T the geometric mean of the fractions held. On nine
synthetic join pipelines it beats equal shares (267 s against 390 s on s20/10/10; equal
shares time out on s20/5/5/5/5) and shares proportional to size (which time out as joins
are added), Fig. 5.5. Equal and proportional shares are still far better than no policy.

Holders of one Everygraph run, all known from the index before any work:

| Holder | Minimum | Wanted | Saving per byte held |
|---|---|---|---|
| Per-node state, result columns | all | all | – (required) |
| Readers' windows and batches | 4 KiB window per reader | 8 MiB per reader | small, measured (C11) |
| Resident adjacency (O1) | 0 | f*·D (more saves nothing) | passes × 1/B per byte up to f*·D, then 0 (r1's model, § 2.3, with k ≈ 0); 0 for Friendster PageRank on this NVMe |
| Chunk buffer of a derived layout (O6) | one chunk | all chunks | fewer, longer passes (not measured) |
| Raw copy (BFS sessions) | 0 or all | all | traversals × decode saving (`break_even`) |
| Cache for random access (O4) | 0 | working set | measured per kernel (ADR 0029) |
| Undirected projection, views | all, when chosen | all | from their own break-even |

Rules:
1. **Required holders first.** If they do not fit, refuse with the smallest budget, as
   today (P-13, P-14).
2. **Divide the rest greedily by saving per byte.** DuckDB's greedy gradient
   (`temporary_memory_manager.cpp:250-294`; thesis §5.6: start every holder at its
   minimum, then give a fraction of the free memory to the steepest holder, never above
   its size) is enough **only when every holder lives for the whole run** (one capacity
   constraint: a fractional knapsack, where greedy by slope is optimal). When holders
   live in different phases and some keep their bytes from one phase into the next,
   there is one constraint per phase, and a phase-by-phase greedy can be the worst
   choice: in Nag and DeWitt's tests it lost even to equal shares, while one linear
   program over all operators and phases was best and a "smallest first" heuristic was
   close (`nag-1998-memalloc`, Figs. 7–9, read in full). Our holders are few and their
   savings piecewise linear, so solve the multi-phase case exactly: a small linear
   program over (holder, phase), or the grid search below over whole divisions. Our holders are few, and their savings are piecewise linear in
   the bytes they hold (O1: linear up to f*, flat after) or a step (raw copy). Oracle's rule 3
   generalizes: give no memory where a holder's curve is flat (a sort between its
   one-pass and cache sizes), and give it to a holder whose curve slopes
   (`dageville-2002-oracle` §4.2.1). Figs. 1–2 of that paper name the cause of cliffs:
   an operator with a flat middle (`pang-1993-sort` Table 6 shows the same in
   simulation). The cure is an operator whose curve slopes: hybrid hash join's
   partitions, or here a resident fraction.
3. **Do not force use.** Give a holder bytes only while its saving per GiB exceeds a
   threshold:
   - a fraction of the run's estimated time, such as 1%;
   - or an absolute floor.

   The rest stays free for the system. This answers the owner's "use the budget when it
   helps, without being forced to use all of it".
4. **Compute the division at plan time, from the budget and the index only.** Never use
   live free memory (Polars' and DuckDB's run-time grants depend on timing). Then the
   same command on the same file gives the same plan and the same reads.
   - DuckDB divides at run time because its sizes are unknown before the run; Kuiper's
     case against static division is cardinality error (thesis §5.6). Our sizes are
     exact, so that case does not apply. It applies to our *rates* (C, B, k): Kuiper
     keeps bandwidths out of the model because they "are not guaranteed to remain
     constant". So: sizes from the index at plan time; rates calibrated per machine,
     re-measured at the first pass boundary (§ 2.7), and a tie-break for robustness:
     among divisions within 1.2× of the best estimate, take the one least sensitive to
     the rates (`wolf-2018-robustness`).
   - Chou and DeWitt's full read adds the older argument: a predictive admission
     controller avoids the lag and the oscillation of a feedback one (`chou-1985-dbmin`
     §4.3).
   - The default budget, "half of the memory free now" (C13), is the one input that
     varies. The plan already prints it (P-11).

**Explainability.** The plan can print the marginal value of memory: "each further GiB
saves about X s, up to Y GiB". Oracle9i showed administrators the same kind of curve,
hit rate against memory target (`dageville-2002-oracle`, Fig. 9). Two more outputs are
cheap because the model has one parameter and is closed-form:
- a validity range: "this plan stays best between a and b GiB", from the crossings of the
  cost curves (`markl-2004-pop` §2.2, read in full; `raman-2004-pop`, `ioannidis-1992-pqo`).
  POP needs a numeric root-finder because its cost functions are not piecewise linear;
  ours are, so the crossings are exact;
- a plan diagram along the budget axis, which shows every step before the run.

Keep the time arms piecewise-linear in the budget on purpose: then crossings, ranges and
the cliff test E1 are exact (`hulgeri-2002-pqo`). Prefer one plan within a few percent of
the best over a wide budget interval to many fragile switches (`hulgeri-2003-anipqo`).
Our sizes are exact, so a simple calibrated model is enough; the effort belongs to the
shape of the memory curve (`leis-2015-optimizers`).

The search is a scan of a small grid: thread counts × resident bytes in steps of 1/64 of
D × tier. The cost is closed-form, so the search takes microseconds, and
the runner-up can be printed beside the choice.

The machine constants must be measured per machine and storage: B (a device probe), C
per kernel and tier (E3), and k per read mode (≈ 0 direct, P1). Today
`NVME_BYTES_PER_SECOND` stands for all three, and it is a drive rate only (§ 2.3).

### 2.6 The cliffs, and which change removes each

From engine.txt Q7, checked against the code read here.

| Cliff | What | Class | Removed by |
|---|---|---|---|
| C1 | > 2^27 nodes: nothing runs | architecture | the one per-node array type (§ 3.3 A4). r8-scale L1 proposes: on 64-bit native targets, one segment as large as the budget allows (an anonymous map from the m2-19 page backend), 1 GiB segments on wasm32 only; segmented indexing cost 1.71–1.84× at 2^16-element segments (#169 text) and is unmeasured at 1 GiB. A decision before 0.1 (§ 3.4) |
| C2 | weighted PageRank > 2^27 entries fails at run time, plan says it fits | planner gap | `unsupported` checks entries (`run.rs:372-388`) |
| C3 | in-memory ↔ streamed step | read mode, cost model and source | **O0** (direct reads) shrinks it from about 1.35–1.40× to about 1.08× on Friendster PageRank (P1, exploratory); **O1** turns the rest into a ramp where f* > 0; E1 tests that the model no longer hides it |
| C4 | directed graph with in-lists cannot stream | architecture | a stream of the in-lists with a shared brand (`with_pair`, `edge_map/mod.rs:770-785`) |
| C5 | thread count chosen by fit, not time | cost model | choose by estimated time, after E3 |
| C6 | hub-sized reader buffers per thread | architecture | read long lists in parts (`list_part`) |
| C7 | raw tier binary at 9/10 | cost model | the division of § 2.5 |
| C8 | projection must fit in the heap | architecture | the projection as a derived file, streamed (r5-storage) |
| C9 | k-core sampler threshold | intrinsic | small; keep |
| C10 | bottom-up needs in-lists | intrinsic | keep |
| C11 | window clamp, no time cost for small windows | cost model | the window as a holder in § 2.5 |
| C12 | streamed frontier kernels priced as sequential | cost model | a random-read cost per request (r1-ooc) |
| C13 | default budget follows free memory | environment | keep; it is printed (P-11) |
| C14 | SCC unbounded | intrinsic + architecture | m3-32's bound |
| C15 | state must fit | intrinsic to semi-external | fully external regime (r8-scale) |

**A test against cliffs (E1).** Two metrics from the robust-processing literature
(`haritsa-2020-rqp`): budget sub-optimality, T(plan(B), B) ÷ min over plans of T(p, B),
and the cliff ratio, T(B − 1 GiB) ÷ T(B). Sweep the budget in 1% steps on the oracle
corpus, on generated graph shapes and on Friendster's index facts. Assert the
metamorphic relations r7-trust proposes (r7 synthesis § 3.2, T3; CERT, `ba-2024-cert`,
tests optimizers through estimates only and found 13 issues in three DBMSs, immune to
timing noise):
- more budget never raises the estimated time or bytes read, and never turns "fits" into
  a refusal;
- a view never needs more than its parent;
- more threads raise the peak only by the per-thread terms;
- no step between neighbouring budgets exceeds a set ratio (r7 suggests 1.5×), unless
  the step is a named regime switch.

Today this test would pass on time, because the model hides the real step (§ 2.3). It
still guards the estimates from regressions, at no machine cost. It becomes a cliff test
only with E3's calibrated model, next to a measured sweep (E2). Wolf et al.'s three
consistency requirements (`wolf-2018-robustness` §3) give the measured comparison its
pass/fail form.

### 2.7 Run-time adaptation and determinism

**What may change during a run without changing a result.** Anything physical:
- threads between driver calls;
- resident bytes, the window, cache sizes and advice;
- the source itself between passes.

This holds because blocks are a function of n, lists are whole, and every source hands
out the same lists (engine.txt Q6, `edge_map/mod.rs:47-80`). Holders that keep bytes,
not results, may be reclaimed at any safe point. Reclaim changes time, never bits
(Velox's rule; card `velox-2026-arbitration`).

**What must not change.**
- The arithmetic order of a float kernel: push against pull (`edge_map/mod.rs:73-74`).
- Leiden's visiting order (ADR 0015).
- Any algorithm switch for a unique-answer kernel without its own oracle.

**Proposed split.**
1. **Plan time.** Choose everything (§ 2.5). The plan is a pure function of
   (request, index facts, machine facts), so it is reproducible and printable.
2. **Run time.** Only three things:
   - a monitor (M3-30, #296): refaults and bytes read per pass, against the plan's;
   - reclaim on refusal: a reservation that fails asks reclaimable holders to shrink
     before it fails. The order is **not** fixed. Checkpoint 1 followed DuckDB's rule,
     "persistent (clean) pages always before temporary ones" (stated in Kuiper 2026
     §5.3). r1-ooc withdrew that rule after a full read of Kuiper'24 § VII: clean-first
     was fastest with one query (66.8 s) and slowest with four (293.5 s against 135.9 s
     temporary-first), because the evicted clean pages were read again. So the order
     comes from the phase's cost: bytes to re-read against bytes to write, both of which
     the plan knows. Read-ahead windows go first in every case (r1 synthesis § 3);
   - re-planning at pass boundaries, for the physical choices only. Spark's adaptive
     execution re-plans at stage boundaries, with each rule named, documented and
     switchable (`xue-2024-aqe`, `spark-2026-aqe-docs`; read in full: re-planning needs
     "synchronous pipeline breakers", completed stages are never re-run, users see the
     plan's history, and the loop costs 0.1–1.0% of latency at the median). The
     decision rule is Kohn's: measure the pass time, extrapolate the remaining passes,
     and switch when "setup + remaining at the new rate" wins (`kohn-2018-adaptive`,
     read in full: it matched the best static mode at every TPC-H scale factor). Uses:
     build the raw copy mid-run; grow the resident fraction when the first pass shows
     the drive is the limit (f* > 0 measured, not assumed); switch a mapped run that
     refaults to streamed direct reads (r1 synthesis § 4, Crotty'22);
   - a "distress" event before failure (the ledger near its budget, or the read rate
     below plan) that falls back to a plan needing less memory (`xue-2024-aqe` §6.1).

   Memory is reserved at the start of a pass and allocated freely inside it, so no holder
   shrinks inside a pass (Photon's reserve-then-allocate, `behm-2022-photon` §5.3).
   Routing that reorders work during a pass (Eddies, `avnur-2000-eddies`, read in full)
   stays out: adaptations change where bytes come from, never the order of the
   arithmetic. Eddies' own term fits the rule: adapt only at a "moment of symmetry",
   where the state allows a change with no rework; for us, a pass or phase boundary.

   Re-planning has a measured regression risk even when each check is sound: in POP's
   real workload 22 of 39 queries got faster and 17 slower, the worst 5×, partly because
   better estimates picked a worse plan (`markl-2004-pop` §6, Figs. 15–16, read in full).
   POP's guards, to copy: check only where no work is lost (its lazy checks at
   materialization points cost about 2–3%, Fig. 12); switch only when the measured value
   leaves the plan's validity range, not on any difference; cap the switches per run
   (POP: 3). For us the risk is time only: a switch never changes bits.
3. **Provenance.** Every change made at run time is written into the result's provenance
   (#295, m3-29), beside the plan.

**Mechanism gaps** (engine.txt Q6, confirmed in the code read):
- `Settings` is copied into `Plan` at `Plan::new` (`edge_map/mod.rs:788-818`).
- The source is a type parameter of `Plan`.
- `BlockCache` has no resize.
- `Budget` has no reclaimable kind (`memory.rs:99-108`).

The smallest change is a "reclaimable" `MemoryKind`, plus a `shrink_to` hook on the
resident buffer and the cache.

### 2.8 Smallest experiments

| # | Question | Method | Cost | Needs approval |
|---|---|---|---|---|
| E1 | Does the plan's estimate rise or jump with the budget? | property test over a budget sweep in 256 MiB or 1% steps on corpus facts and generated shapes, with r7-trust's relations (§ 2.6); also the drive rate swept ±50% for choice flips | about 100 lines of test, no machine time | no |
| E2 | Does time follow r1's model in the resident fraction? (= r1-ooc's E-R2; one experiment, owned by r1, designed with this area) | lab prototype of O1a (about 100 lines) with direct reads for the rest; Friendster WCC and PageRank f32, 16 threads; f ∈ {0, 0.25, 0.5, 0.75}; kernel s, user and sys s, bytes read; interleaved, 3 repetitions | about 20 min of machine, plus the prototype | yes |
| E3 | Per-entry cost against state size ÷ L3 (GAIL's middle term) | the `planner-kernels` benchmark of `bench/specs/edge-map.toml` on twitter-sym and Friendster beside orkut | about 10–20 min of machine | yes |
| E4 | Where does the leftover go without a cgroup? | the 8 GiB streamed case with the ledger at 8 GiB and cgroup at 60 GiB; page-cache peak and bytes read. Lower priority after P1: with O0 the stream no longer uses the page cache | 3 runs × about 50 s | yes (short) |
| E5 | Resident-first task order (O2), i.e. overlap for the 8% of idle cores | one switch in the E2 prototype; compare with r1's P2 (threads above cores) | inside E2 | with E2 |
| E6 | Reclaim keeps bits | force reclaims of a resident buffer at random safe points in PageRank and BFS on the corpus; compare result hashes | a test, seconds | no |

**Done by r1-ooc since checkpoint 1:** P1/P3 answered the first half of checkpoint 1's E2
(which form of O1: O1a) and the PageRank half of r1's E-R1 (direct at 2 GiB beats
buffered even when every read hits). Not done: WCC, any resident fraction, an official
run.

E2 is still the decisive one, now for WCC: r1's model predicts f* ≥ 0.67 there, so time
should fall linearly with f up to about 0.67 and then stay flat. If it does, the division
of § 2.5 can use the model; if not, it must use a measured curve.

## 3. Design note 2: engine and repository architecture

### 3.1 Measured facts about our code

Line counts are `wc -l` at `2c861d69`. Git facts come from `q8-history.txt` and from
`git log` here.

1. **The kernels crate is mostly framework and wiring.** `everygraph-kernels/src` has
   12,532 lines:
   - the edge-map framework: 6,170 (with its 570-line `tests.rs`);
   - planner and `run.rs`: 3,112;
   - the kernels themselves: 2,915 (PageRank, BFS, SSSP, components, SCC, k-core,
     degrees, weights, proof).
2. **One operation is named in 8 files.** Counted as `Operation::<name>` sites in each
   file:

   | | run.rs | cost.rs | planner/mod.rs | document.rs | cli/run.rs | py/graph.rs | py/kernels.rs | tests |
   |---|---|---|---|---|---|---|---|---|
   | PageRank | 6 | 2 | 1 | 4 | 7 | 2 | 1 | yes |
   | Bfs | 9 | 4 | 2 | 2 | 6 | 1 | 0 | yes |

   `Operation::` appears 15× in `run.rs`, 16× in `cost.rs`, 11× in `document.rs`,
   15× in `cli/src/run.rs` and 23× in `tests/planner.rs`.
3. **The wiring tail is deferred and often never paid.**
   - Planner entries came in bulk, after the kernels (#249, #305).
   - SSSP, eigenvector, multi-source BFS, Leiden, khop and views have no `Operation`
     variant, no plan, no CLI and no Python (q8-history, observation 6).
   - The tail costs about 100–200 lines per operation (inferred in q8-history).
4. **The layering is inverted.** `everygraph-community` depends on `everygraph-kernels`
   (`Cargo.toml`). Dispatch and the planner live in kernels. So Leiden cannot be
   dispatched or planned without moving dispatch up (engine.txt Q9).
5. **The CLI bypasses the planner.** `cli/src/run.rs:370-383` always runs
   `Compressed::mapped` with default settings. It has its own 15 `Operation` sites. Only
   Python plans (`py/src/kernels.rs`).
6. **Churn sits in shared files.** Over their lives:
   - `edge_map/mod.rs`: 14 commits;
   - `source.rs`: 10;
   - `run.rs`: 6;
   - kernel files: 2–5 each.

   The one-owner rule of CLAUDE.md § 6 serializes work on exactly those files.
7. **Idioms are duplicated across kernels, not across regimes** (engine.txt Q2–Q3):
   - four ad hoc reserved atomic arrays;
   - five per-node container types;
   - two `Mutex<Option<Error>>` captures;
   - a frontier loop written four times.
8. **One engine with several sources pays off.** A new source costs about 200 lines
   (`RawCopy`) to 850 (`View`) once, for every kernel. No kernel holds code for one regime
   (engine.txt Q1). The other way round, every kernel would carry one variant per regime.
   The exception: a new required trait method touches all 6 implementations (#307).
9. **The result model is per-node columns.**
   - `Column` is U32, F64 or F32 (`run.rs:279-307`).
   - One stored column per result.
   - One `VERSION` constant for every operation (`run.rs:120-122`).
   - It cannot hold scalars, pair tables, hierarchies or top-k.

### 3.2 How the studied systems add one thing

From the cards. Lines of one representative addition, by commit.

| System | Unit | Registration | One addition: implementation / wiring / tests | Memory declared? |
|---|---|---|---|---|
| DuckDB (`duckdb-2026-extensions`) | function; table function with bind, init, execute | generated static table | 47 / 19 in 4 files / 73 (`06dccacac8f`) | no (`MaxThreads` only); a separate memory manager at run time (`duckdb-2026-tempmem`) |
| DataFusion (`datafusion-2026-extension-traits`) | `ScalarUDFImpl`, `ExecutionPlan`, rules | per-crate `functions()` lists, collected by the session crate above | 174 / 3 / 165 (`cf1c43a95`) | no; run-time reservations |
| Polars built-in (`polars-2026-plugins`) | enum variant | enum dispatch | 22 / 18 in 6 files + 67 bindings / 91 (`6ac1e79`: 18 files) | no |
| Polars plugin | one Rust function over columns | dynamic symbol | about 40 in 3 files | no; flags only |
| NetworKit (`networkit-2026-algorithm-base`) | class : `Algorithm` | a CMake line; hand-written Cython | 261 / 1 + 52 bindings / 55 (`1c4cfa1e`) | no |
| LAGraph (`lagraph-2026-graph-object`) | C function | a header prototype | 79 / 12 / 42 (`f8460325`) | no; required cached properties |
| GBBS (`gbbs-2026-layout`) | a directory per algorithm | a `main` macro; no registry | about 324 / 20 (BUILD) / 59 (k-core) | no |
| GDAL (`gdal-2026-algorithm-registry`) | class : `GDALAlgorithm`; arguments declared once with `AddArg` | `Register<MyAlgorithm>()`, one line per algorithm (45 in `gdalalg_raster.cpp`) | not counted; wiring is 1 line; CLI parsing, help and JSON usage derived; generic SWIG binding | no |
| Ligra (r2-kernels § 6) | one file per application, `Compute(...)` | `ligra.h` supplies `main` | one file | no |
| Neo4j GDS (`neo4j-gds-2026-memest`) | algorithm class with a `MemoryEstimateDefinition` | the procedure layer (not read) | not measured | **yes**: a range tree composed from the data structures' estimates; a guard refuses before the run, but skips algorithms without an estimate |
| **Everygraph** | kernel fn + `Operation` arm | enum dispatch in 8 files | SCC 563 / later about 100–200 / 357 + bench 316 (#277, q8) | yes, by hand in `cost.rs` |

**Four readings:**
1. The systems with a cheap tail (DataFusion 3 lines; DuckDB 19; GDAL 1) keep one
   declaration per function beside its code, and a list collected above. GDAL also
   derives every interface from that declaration: command-line parsing, help, a JSON
   usage description, and one generic binding for all algorithms (code read; r12-interfaces
   T9 reached the same reading from GDAL's documentation).
2. The systems with enum dispatch (Polars built-ins; Everygraph) spread one function over
   many files.
3. Of the general engines, none declares an operation's memory up front. Neo4j GDS does,
   per graph algorithm, composed from its containers' estimates, and guards runs with it.
   Everygraph also declares memory, but restates it by hand in a separate file
   (`cost.rs:201-293`). That is today its main wiring cost, and a source of drift.
4. The frameworks where an algorithm is shortest (GBBS's BFS in 40 lines, Ligra's one
   file) own the loop idioms: frontier, direction and parallel loop live in `edgeMap`
   (r2-kernels § 6, reading 1). Everygraph's kernels repeat them (fact 7). A registry
   shortens the wiring; only primitives shorten the kernel.

### 3.3 Proposals, each with its measured reason

**A1. An operation registry: one declaration per operation, beside its kernel.** Each
entry gives:
- name and version: a version per operation, replacing the single `VERSION`;
- the parameter schema, with defaults and which parameters enter the stored key;
- the result schema (§ A3);
- a capability sheet the planner reads:
  - required graph properties and derived representations (in-lists, symmetric,
    weights, raw copy, undirected projection, a partition-centric layout), in the way of
    LAGraph's cached properties: named, optional, computed on request, each listed by
    the operations that need it. The planner builds one under the budget (LAGraph's
    Basic methods); a library call without the planner refuses with "not cached"
    (LAGraph's Advanced methods) (r2-kernels `primitives.md` § 1);
  - regimes supported;
  - order-free passes (O2);
  - bounded memory;
  - exact or approximate;
  - deterministic;
  - stability (experimental or stable, with written promotion criteria; LAGraph shows
    that without criteria most work stays experimental, 57 files in `experimental/`).
    r2-kernels asks for a tier for product algorithms that do not yet meet the gates of
    CLAUDE.md § 6; this field is that tier;
- a bind step: parameters to the memory holders of § 2.5 and the time model's work terms.
  This is today's `cost.rs` arm, moved beside the kernel;
- run: execute on a plan's sources.

The CLI options, the Python methods, `--help`, completions and a machine-readable usage
description are derived from the schema: GDAL derives parsing, help and `--json-usage`
from arguments declared once, with one generic binding for every algorithm
(`gdal-2026-algorithm-registry`, code read); DuckDB's JSON and DataFusion's `#[user_doc]`
do the same for documentation. r12-interfaces T9 asks for the same table from the
interface side; this entry is that table, with the cost declaration added.

*Reason:* fact 2 (8 files per operation), fact 3 (unwired kernels), r12's count of 4
places where each operation's options are written, and the comparison table (1 line in
GDAL, 3 in DataFusion, against 18 files in Polars' enum).

*Test:* port PageRank and Leiden. The lines outside each kernel's own module must be 20
or fewer, and CLI and Python must list both without per-operation code.

**A2. A crate above kernels and community that owns the registry, the planner and
dispatch.** Working name: `everygraph-engine`.
- The `Operation` trait sits low.
- Kernels and community each export `operations()`.
- The engine collects them, in the way of DataFusion's `functions/src/lib.rs:153-163`.
- No link-time registration: it keeps wasm simple.

*Reason:* fact 4 (Leiden cannot be dispatched). *Cost:* mostly moving files; `planner/`
and `run.rs` move as they are.

**A3. A typed result model, decided before 0.1:**
- a result is a set of named, typed columns over a declared domain:
  - nodes;
  - pairs or edges;
  - levels, for hierarchies;
  - one row, for scalars;
- the run's facts (iterations, converged, the plan, adaptations) attached;
- ids in results always graph-order or external ids, never the ids of a derived artifact;
- one stored key per result, with the column names in the key;
- derived helpers (ranking, top-k, maximum) on the shared type, once
  (`networkit-2026-algorithm-base`).

*Reason:* fact 9. The `.eg` results section and the Python types bind it. The schema
comes from the parameters alone, before the run (Polars' field function, DuckDB's bind).

**A4. The primitives r2-kernels proposes** (`primitives.md` § 2), in its order, which
fact 7's duplication supports:
1. **One per-node array type**, plain and atomic, branded, reserved in the ledger. It
   replaces the five containers (SegVec, `Vec<Atomic>` + reservation in 4 copies,
   NodeCells, SCC `Pieces`, community `Column`). r8-scale adds three properties that
   must be in its first version, because they are hard to add later:
   - its segment size: on 64-bit native targets one segment as large as the budget
     allows, 1 GiB segments on wasm32 only (L1). This removes C1, C2 and C3 of r8 in
     one change. The cost of the alternative, segmented indexing in the hot loop, is
     1.71–1.84× at 2^16-element segments (#169) and unmeasured at 1 GiB: r8's E1 measures
     the two side by side;
   - a placement property (first touch, interleaved, replicated read-only) and huge
     pages from the m2-19 page backend (L11);
   - a u64-capable index (L9; ADR 0003 drift, L10).
2. A frontier layer above the drivers: a vertex subset with values, a "for each round"
   combinator, filter and pack, and a direction switch for unique-answer kernels only.
   This is what makes GBBS's BFS 40 lines.
3. Edge-balanced work and hub splitting made public (`push_with`).
4. A deterministic group-by with a data-defined order.
5. Sorted-list intersection.
6. Bodies that return a result (`ControlFlow<Error>`).

The primitive set is r2-kernels' deliverable. This note adds the measured duplication
that justifies it, and the ranking of item 1 first: it gates C1 and every new kernel
adds a copy.

**A5. Seal the `Source` trait, and give every method but the core ones a default.**
*Reason:* fact 8. A required method cost 6 implementations in #307. Sealing is free
before 0.1 and costly after.

**A6. The CLI through the planner** (#247). *Reason:* fact 5. Two behaviours for one
operation is a correctness risk, beyond the wiring cost.

**A7. Workspace lints instead of per-crate `clippy.toml` copies.** The 4 copies of 259
lines differ only in the crate name (q8-history), and a new crate pays 137–259 lines.

**A8. One contract, several strategies: only when the second strategy exists.**
- GBBS shows the form: a folder per algorithm with a shared check (9 connectivity
  algorithms).
- LAGraph's `#if` shows what to avoid.
- In Everygraph, a registry entry may list strategies, each with its capability sheet
  and its own cost arm, and the planner picks by cost.
- r2-kernels lists the first candidates with the same answer under the same contract
  (`primitives.md` § 3): partition-centric PageRank (bit-identical if each entry carries
  its lane), one-pass streamed WCC, h-index k-core, VGC BFS for high diameter, and
  Bellman-Ford rounds for streamed SSSP. Its recommendation, which this note shares: make
  the slot with the first real second strategy, partition-centric PageRank if the #22
  experiment passes.
- Its test is almost free: the determinism grid (`crates/everygraph-determinism`) runs
  every registered strategy and compares bits with the first, as it already does across
  sources.
- Not before: today only one operation has a second, lab-only form.

**What not to do:**
- a stable C ABI or third-party plugins before 0.1 (DuckDB's 548-entry struct; Polars'
  FFI history);
- stateful algorithm objects (NetworKit);
- a GraphBLAS semiring layer (engine.txt Q8);
- a DSL or autotuning (§ 3.5).

### 3.4 What to settle before 0.1

Ranked by the cost of changing it after 0.1.

| Decision | Why now | Cost now |
|---|---|---|
| Result model and per-operation version (A3) | the `.eg` results section and Python types bind it; every stored key carries the version | an ADR and a `Column` refactor |
| Plan document schema open for partial residency and read mode | `regime.name` is a closed enum, and `regime` has `additionalProperties: false` (ux-contract § 3.6). O0 needs a read mode (direct or buffered), O1 `resident_bytes`, the division of § 2.5 a list of holders; r12-interfaces asks that plans and refusals show the fraction used, not only "fits / refused" | a schema edit and tests (`tests/planner.rs:1222`) |
| Where dispatch lives (A2) and the registry (A1) | CLI and Python bind to `kernels::run` | moving files, then porting arms |
| `Source` sealed, body signature (A5, A4) | `pub unsafe trait` in a published crate | small |
| One per-node array type (A4 item 1), with r8's segment rule, placement property and u64-capable index | gates C1 (#169) and r8's L1–L3 (Graphalytics graph500-30, WDC); each new kernel adds a copy; placement and index width are hard to add later | 7 kernels + community; r8's E1 A/B first |
| Public ids in results (A3) | m9-07 u64 ids must not break the API | a written rule; a check of `Column::U32 { nodes: true }` |
| CLI through the planner (A6) | two behaviours for one command | small |

**Can wait until after 0.1:**
- O0 (direct reads in the product stream) is not an API decision and can land any time;
  it is r1-ooc's first recommendation;
- the strategy registry (A8);
- reclaimable reservations and run-time re-planning (§ 2.7);
- O1 itself, if E2 is late. The schema must still leave room for it;
- third-party extensions.

### 3.5 Schedules and autotuning (GraphIt)

GraphIt separates the algorithm from a schedule:
- direction;
- parallelization;
- frontier layout;
- segmenting;
- NUMA.

r2-kernels' card `zhang-2018-graphit` covers the kernel side. Read here, §4, §6.4 and
§7.3 of the paper (OOPSLA 2018, local copy under `papers/kernels/`):
- "GraphIt can have up to 10^5 valid schedules with each run taking more than 30 seconds".
- The autotuner (OpenTuner) searches one edgeset operation per run and ignores invalid
  schedules.
- It "found schedules that performed within 5% of the hand-tuned schedules … in under
  5000 seconds".
- Transformations are valid only when reductions are commutative and associative, which
  float sums are not bit for bit.

Two lessons:
- Separating the algorithm from its physical choices pays. Everygraph already does this
  at the `Source` boundary and in `Settings`.
- Search over schedules is an offline, per-input cost of over an hour. It does not fit a
  planner that must answer in microseconds and keep bits fixed.

So: a closed-form cost model over a small grid (§ 2.5), with the physical choices only.

## 4. The questions of QUESTIONS.md

- **"Does it use the resources it is given well … no avoidable performance cliffs?"**
  Not yet. On Friendster PageRank, a 1.35× step at the in-memory threshold with today's
  buffered stream (extrapolation, § 2.2), and a model that hides it (§ 2.3). Direct reads
  (O0) shrink the step to about 1.08× and make the curve below it flat (P1,
  exploratory); on this drive that flat curve is right, because extra memory would buy at
  most 8%. Where f* > 0 (WCC, slower drives), O1 with § 2.5's division turns the rest into
  a ramp, if E2 confirms r1's model.
- **"One adaptive engine, or several engines with separate code?"** One engine, several
  sources: measured cheaper (§ 3.1 fact 8). Several strategies per contract only when a
  second one exists (A8).
- **"Memory arbitration between the holders of memory, run-time adaptation, and their
  limits under the determinism contract."**
  - At plan time, a cost-based division over the fractions held, from exact sizes
    (§ 2.5; DuckDB's TMM measured against equal and proportional shares).
  - At run time, reclaim of byte holders in an order set by the phase's re-read and write
    costs, and re-planning at pass boundaries, physical choices only (§ 2.7).
- **"A capability sheet per algorithm … Can the planner read it, so the same facts are
  not written twice?"** Yes: A1, the registry entry is the sheet, and CLI, Python, help
  and a JSON usage are derived from it (GDAL's pattern).
- **"Extensibility: native algorithms, compositions, external libraries … No silent
  fallback that breaks the budget."** Native through A1, A2 and r2's primitives (A4).
  No third-party plugins before 0.1. Every entry declares memory, and no entry runs
  without a plan.
- **"Which decisions must come before 0.1 …: the planner, the result model …?"** § 3.4.
- **"Derived representations: … how the planner chooses them"** and **"Scan sharing"**:
  r5-storage and r1-ooc own these. A1 names them as cached properties; § 2.5 gives the
  slot where a derived representation becomes a holder with a saving per byte.

## 5. Takeaways

"Checked" says how the evidence was read: *full* (every source the takeaway rests on read
in full, or code read), *partial* (one or more sources read in part, said why), or *data*
(a result file or an experiment, not literature).

| # | Takeaway | Evidence | Checked | Where it would go | Decision proposed |
|---|---|---|---|---|---|
| T1 | **Corrected.** The streamed gap on Friendster PageRank comes from buffered reads (page-cache insertion, reclaim, refault, copy), not from streaming: direct reads cost 1.08× against 1.40× buffered, with in-RAM user time. A larger budget saves reads, not time, and with direct reads not even reads | § 2.2; official file; r1 P1/P3 (exploratory) | data | design input for O0 and O1 | adopt as a finding (r1 owns the cause; an official run is still needed before it is published) |
| T13 | **New.** Direct reads in the product's streamed path come first: they remove most of cliff C3 and take the page cache out of the budget question | r1 P1; r1 T2–T3 | data | r1-ooc's issue; `edge_map` streamed source | adopt (r1's recommendation) |
| T2 | The time model is off 6× in memory on Friendster and has the wrong shape out of core; the right shape is GAIL's (work × requests per edge × time per request) in memory and r1's max(C, (1−f)S/B) + (1−f)S·k out of core | § 2.3; `beamer-2015-gail`; r1 § 2.3 | full (GAIL); the thesis partial, not needed | `planner/cost.rs` | experiment E3 |
| T3 | A resident prefix, owned and counted, with the rest streamed direct, is the only cyclic-scan policy that is optimal, deterministic and countable. Its value is bounded by f*: 0 for PageRank on this NVMe, ≥ 0.67 for WCC (r1's arithmetic) | `belady-1966-min`, `chou-1985-dbmin`, `mohan-2021-coordl`, `linux-2026-workingset-mglru`; r1's `sun-2019-graphmp` | partial: CoorDL read in part (§6.1 and Fig. 12); Belady now read in full (owner download, late papers): MIN minimizes pulls (pp. 86–89); the cyclic-scan result stays our derivation. GraphMP (r1, full) shows the curve measured | a new source (form reopened by E2: O1a or O1b); a new issue | experiment E2 (WCC first), then adopt where f* > 0 |
| T4 | Divide the budget at plan time by a cost over the fractions each holder keeps, from exact sizes; no memory where a holder's curve is flat; stop when the saving per GiB is small. Cost-based division beat equal and proportional shares in DuckDB | `kuiper-2026-thesis` (Ch. 5), `duckdb-2026-tempmem`, `dageville-2002-oracle`, `chou-1985-dbmin`, `polars-2026-ooc`, `nag-1998-memalloc`, `davison-1995-brokering` | full | `planner/`; ADR amending D11 | adopt; **corrected**: greedy by slope only when all holders live for the whole run; with phases, an exact LP or a grid search (Nag–DeWitt: a per-phase greedy lost to equal shares); E2 calibrates the O1 holder. **Refined (late papers):** price memory by time saved per GiB·second of residence (return on consumption, `davison-1995-brokering` §4.2), so holders of different phases compare correctly; ROC curves are not concave near the minimum, so each holder gets a minimum effective allocation; I/O windows are sized after memory, by a floor, not by the optimization |
| T5 | Reclaim of byte holders never changes bits; make it a ledger kind | `velox-2026-arbitration`, engine.txt Q5–Q6 | full (code) | `everygraph-core` memory | experiment E6, after 0.1 |
| T16 | **Corrected.** The order of reclaim is not fixed ("clean first" was withdrawn): it follows the phase's cost of re-reading against writing; read-ahead windows go first | r1-ooc § 3 (Kuiper'24 § VII, full read by r1); `kuiper-2026-thesis` §5.3 states DuckDB's fixed rule | full (by r1) | `everygraph-core` memory; planner | adopt with T5 |
| T6 | Enum dispatch spreads an operation over 8 files; registries beside the code cost 1–19 lines, and GDAL derives CLI, help, JSON usage and a generic binding from one declaration (r12 T9) | § 3.1–3.2; `gdal-2026-algorithm-registry` | full (code) | A1, A2; m6-01, m8-12 | adopt before 0.1 |
| T7 | Declare memory per operation by composing the containers' own estimates (Neo4j GDS), required in every entry and never skipped; the general engines declare none | § 3.2, `neo4j-gds-2026-memest` | full (code) | A1 bind step; tests/planner.rs | adopt |
| T14 | **New.** One per-node array type before 0.1, with r8's segment rule (one large segment on 64-bit), a placement property and a u64-capable index; it removes C1 and gates every new kernel | r2 `primitives.md` § 2; r8 L1–L3, § 3; § 3.1 fact 7 | data (code counts); the segment cost at 1 GiB is unmeasured | A4; ADR 0002 and 0003 amendments | adopt, after r8's E1 A/B |
| T8 | The plan schema is closed; partial residency, the read mode and the list of holders need fields | ux-contract § 3.6; r12 synthesis § 2.7 | full (document) | schema | adopt before 0.1 |
| T9 | Result model and per-operation version before 0.1 | § 3.1 fact 9 | full (code) | ADR | adopt |
| T11 | `explain` shows the time-against-budget curve, the plan's validity range over the budget, and the next cliff; cost arms stay piecewise-linear so these are exact | `dageville-2002-oracle`, `markl-2004-pop`, `raman-2004-pop`, `haritsa-2020-rqp`, `ioannidis-1992-pqo`, `hulgeri-2002-pqo` | partial: the first four in full (POP's main paper added 2026-11-30); the PQO papers in part (their theorems on piecewise-linear costs were read; the algorithms' evaluation was not, and is not needed for a one-parameter grid) | planner/document.rs; ux-contract § 3 | adopt (needs T8's schema room) |
| T17 | **New.** Among plans within 1.2× of the estimated best, prefer the one least sensitive to the uncertain rates (drive, compute per entry); E1 asserts r7's monotone relations on estimates | `wolf-2018-robustness`; r7 T3 (`ba-2024-cert`); `babcock-2005-robust` | full (Wolf, Babcock); CERT by r7 | `planner/mod.rs`; `tests/planner.rs` | adopt E1 now; the tie-break after E3. **Refined (late papers):** since our costs are monotone in the rates, cost plans at a pessimistic percentile of the calibrated rate (Babcock–Chaudhuri §3.1.1: one costing pass, one changed input; 80% gave the lowest mean there); E3 records the spread |
| T12 | Run-time adaptation only at pass and phase boundaries, physical choices only, by Kohn's extrapolation from measured pass rates, with named, switchable, logged rules and a distress event before failure | `kohn-2018-adaptive`, `xue-2024-aqe`, `spark-2026-aqe-docs`, `behm-2022-photon`, `markl-2004-pop`, `avnur-2000-eddies` | full for Kohn, Xue, Spark's documentation, POP and Eddies; Photon partial (§5.3 on reserve-then-allocate read; the rest is not used) | run.rs; M3-30 (#296); provenance (#295) | experiment, after 0.1; **qualified**: switch only outside the validity range, at most a few times per run (POP: 17 of 39 real queries regressed) |
| T10 | No autotuning, no DSL, no plugin ABI before 0.1 | § 3.5, `duckdb-2026-extensions`, `polars-2026-plugins`; GraphIt §4, §6.4, §7.3 | partial (GraphIt read in the sections cited; the rest is r2's) | – | reject or defer |

**Late papers, second batch (2026-11-30, branch `research/late-papers-f`), all read in full:**
- T4, by `davison-1995-brokering`: the saving is per GiB·second (space-time), which also
  fits holders of different phases; non-concave curves near the minimum; memory first,
  I/O windows by a floor.
- T17, by `babcock-2005-robust`: the robustness tie-break becomes "cost at a pessimistic
  percentile of the rate", one costing pass.
- T12, by `dutt-2014-bouquets` (SIGMOD and TODS): if a switch ever discards work, double
  the budget at each step; that bounds the worst case at 4× the best plan for one monotone
  unknown, and no deterministic rule does better. Not the randomized variant (breaks D14's
  repeatable plan sequence). Our pass-boundary switch keeps finished passes, so it does
  better than the bound.
- T3: `belady-1966-min` now full; no change. `oneil-1993-lruk` full: rejection confirmed
  (its optimality holds under the independent reference model, which cyclic scans break).

**Takeaways changed by full reads in this round:**
- T1, by r1's experiment (data, not a read): the cause is buffered reads; checkpoint 1's
  "CPU per byte of streaming" is withdrawn.
- O1's form (O1a against O1b) is decided by P1: O1a. **Reopened by E2** (§ 2.4,
  coherence pass): the copy costs 0.66 core-s per GB.
- T16, by r1's full read of Kuiper'24: the fixed reclaim order is withdrawn.
- T4 now rests on a primary source with measurements (Kuiper's Ch. 5), and gains a
  limit: sizes at plan time, rates treated as uncertain.
- `xue-2024-aqe`'s card: overhead range corrected (P50 0.1–1.0%, P95 0.5–4.4%), and a
  "64 MB" target the helper attributed to the paper removed (it is in Spark's
  documentation).
- No other takeaway was contradicted by a full read.

**Late papers (owner downloads, 2026-11-30), all read in full:**
- T4, by `nag-1998-memalloc`: rule 2's greedy by saving per byte is correct only for
  holders that live for the whole run; across phases it needs an exact solution.
- T12, by `markl-2004-pop`: re-planning gains a regression guard (range test, cap).
- T11 now rests on POP's main paper, not only its demonstration; unchanged.
- `avnur-2000-eddies` (rejection confirmed) and `lang-2007-grouping` (defer confirmed;
  numbers now from the paper: −24% elapsed, −33% reads on five TPC-H streams) change no
  takeaway.

## 6. Open doubts and what is not covered

**Literature not obtained** (missing.md: 6 open rows; Belady, LRU-K, Davison–Graefe 1995, Babcock–Chaudhuri and the bouquet papers were closed by the owner's downloads). The ones that matter:
- Aguilar-Saborit et al. 2008 (static, before-execution memory assignment; medium; new);
- Sacco–Schkolnick 1986 (medium).
All are ACM papers; the owner can fetch them from the URLs in missing.md. Pang et al.
1993 was found as a scan with no text layer; it needs OCR.

**Citation graph.** The coordinator's 2-hop run (400 candidates) is triaged in queue.md.
It found three works that matter (Kuiper's thesis, Wolf 2018, Smooth Scan); the first
changed the evidence of T4.

**Saturation: not reached.** The stopping rule needs two passes in a row that find no new
technique that matters. This round's pass found one (Kuiper Ch. 5 as the primary source
of the division, and the robustness tie-break). The anti-echo-chamber checks:
- seeds span our code, seminal works (Belady 1966, Sacco 1982, Chou 1985) and recent ones
  (Xue 2024, Kuiper 2026): yes;
- adjacent communities: deep-learning data loaders (CoorDL, Quiver, NoPFS), the Linux page
  cache, compilers (GraphIt, Kohn), GIS tooling (GDAL): yes;
- failures and negative results: Leis 2015, Kuiper'24 § VII (clean-first loses under
  load), PBM's gains vanishing when CPU-bound, Smooth Scan's Q12 (1 minute to 11 hours
  after tuning), r1's P1 falsifying part of T1: yes;
- rejected near-misses looked at again: LRU-K, 2Q and ARC (still rejected: r1 shows LRU
  keeps nothing useful in cyclic scans); OpenTuner (still rejected); Umbra (rejected
  again: Kuiper §5.10 shows it cannot spill intermediates);
- one community dominates: relational databases (TUM, CWI/DuckDB, IISc). Stated reason:
  the literature on dividing one memory budget among holders lives there; graph systems
  (r1's table of GraphMP, FlashGraph, Basc, CAVE, ACGraph) fix cache sizes by hand.

**Frontier not expanded** (queue.md):
- the five ACM papers above;
- Micro adaptivity in Vectorwise (run-time choice among strategies; relevant with A8);
- Spark's partial caching (MEMORY_AND_DISK);
- learned or robust cost models for graph kernels (no source found that does not need
  training data);
- Mattson 1970 and Thorington 1972 (bounds we use are carried by read sources);
- a second forward pass from `kuiper-2026-thesis` and `wolf-2018-robustness` (needs a
  citegraph run, which the coordinator controls).

**Not measured.** E1–E6. E2, E3 and E4 load the machine and need the coordinator's
approval. E2 is r1-ooc's E-R2; run it once.

**Doubts.**
- The 1.35× step at about 11.4 GiB is an extrapolation; the 1.08× with direct reads is
  exploratory (P1), on code after #339 (11 passes, not 12).
- r1's f* model is arithmetic; only GraphMP's HDD curve backs the linear part, and nothing
  yet backs the flat part beyond f*.
- The remaining 8% of idle cores may need overlap (r1's P2), not memory; neither is
  measured.
- The cost-based division's evidence is relational joins (Kuiper); its transfer to graph
  holders is an inference.
