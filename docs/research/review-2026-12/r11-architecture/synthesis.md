# r11-architecture: synthesis

Area: the planner, the use of the memory budget, and the engine and repository
architecture. Status: checkpoint 1, not covered yet (§ 6 says what is missing).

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
- the audit of 2026-11-27 (`/home/tux/graphlab/review-2026-12/engine.txt`,
  `q8-history.txt`), checked against the code where this note relies on it.

**Result files:**
- `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` (official, all
  36 rows);
- the `planner-kernels` rows of
  `bench/results/edge-map/20261127T000435Z-2510b9c16c0a.jsonl` (official).

**Sources:** 44 cards in `cards/`.
- 14 from code or source documents: DuckDB (two), Velox, DataFusion (two), Polars (two),
  GBBS, Gunrock, NetworKit, LAGraph, Neo4j GDS, Linux, Spark's documentation.
- 30 from papers; of these, 17 read in full or in the parts that matter, the others
  partial, secondary or abstract, as each card says.

Some cards were read by helper agents of this area. Each such card says so, and names the
lines its key claim was checked on.

**Other areas' cards cited, not repeated:** r2-kernels `zhang-2018-graphit`. Its read of
§4, §6.4 and §7.3 of the GraphIt paper (scheduling language and autotuner) was redone
here from `/home/tux/graphlab/papers/kernels/2018-zhang-graphit.pdf`. r1-ooc has no card
on its branch yet. Where r1 owns a question (the cause of the streamed gap, DuckDB's
spilling papers, Grafu), this note cites r1's scope, not a card.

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

Three readings:

1. **The process holds about 1.6 GiB in every streamed case.** The rest of the cgroup
   limit goes to the page cache (the page-cache peak column). The leftover is used: drive
   reads fall by 45% from 2 to 8 GiB. But time falls only 8% (51.0 → 46.8 s).
2. **The gap to RAM is CPU, mostly kernel time.** Per row, (Δuser + Δsys) ÷ 16 threads
   against the in-heap row (arithmetic):
   - at 2 GiB: (79 + 174) ÷ 16 ≈ 15.8 s, against a measured gap of 16.3 s;
   - at 8 GiB: (93 + 89) ÷ 16 ≈ 11.4 s, against 12.1 s.

   So the stream costs CPU per byte through the page cache and the copy into the window.
   The drive's bandwidth is not the limit. The streamed rate at 2 GiB is
   123 GB ÷ 51 s = 2.4 GB/s; the drive reads 7 GB/s.
   - This is consistent with the cards `switakowski-2012-pbm` (policy gains vanish once
     the system is CPU-bound) and `mohan-2021-coordl` (the page cache is a poor cache for
     pass-based reads).
   - The cause analysis of the gap is r1-ooc's deliverable. This note only uses its
     shape.
3. **There is a step at the in-memory threshold.** By `mod.rs:507-515`, this graph goes in
   memory when the budget holds the data (10.6 GB) plus the peak (about 1.6 GB): about
   12.2 GB (11.4 GiB, arithmetic).
   - Between 8 GiB and about 11.4 GiB the run stays at about 47 s. Then it drops to about
     35 s: a step of about 1.35× for a budget change of 1 GiB.
   - This is an **extrapolation**: no run between 8 and 20 GiB exists.

   This is the 63/64 GiB cliff of QUESTIONS.md, on this graph. The owner's example
   ("12 GiB given, 15 needed, streams with 2, 10 unused") holds for the ledger. Under a
   cgroup, the 10 GiB go to the page cache and save drive reads. They do not save the CPU
   cost of streaming.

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
    `bench/results/edge-map/20261127T000435Z-2510b9c16c0a.jsonl`,
    `planner-kernels/kernel=pr64/source=mmap/t16`).

  Friendster's per-node state does not fit the last-level cache (card `beamer-2016-thesis`:
  GAIL's middle term).

**Streamed:**
- The model estimates 36.4 s at 2 GiB and 16.6 s at 8 GiB (arithmetic, 3.9 GB/s read
  rate, `cost.rs:88`).
- Measured: 51.0 and 46.8 s.

So the model gets the level wrong (6× in memory), the shape wrong (it predicts a 2.2×
change from 2 to 8 GiB; reality is 1.09×), and the cause wrong (drive time instead of CPU
per byte). It also predicts **no** step at the in-memory threshold: at that budget
`uncached` reaches 0 smoothly.

So a planner that picked plans by this model's seconds would choose badly. Fixing cliff
C5 by "compare seconds" (engine.txt) needs a recalibrated model first (experiment E3).

### 2.4 Options for using the budget smoothly

Ranked by evidence and cost. Each keeps results bit-identical (DESIGN D14). Every source
hands out the same lists, and blocks are cut by node count alone (`edge_map/mod.rs:47-80`).

**O1. A resident-prefix source** (recommended, after E2).
- What it does:
  - It holds the records of the first R bytes of the data part, block-aligned, in a
    buffer reserved in the ledger.
  - It streams the rest through `CompressedStream`, with direct I/O so that the rest does
    not compete in the page cache.
  - Bytes read per pass: exactly D − R. This is deterministic and countable, in the shape
    of CoorDL's MinIO cache (`mohan-2021-coordl`).
  - In a cyclic scan it hits as often as MRU, alternating LRU or the optimum MIN (cards
    `belady-1966-min`, `chou-1985-dbmin`). It is the only one of these that the ledger can
    count.
- Two forms:
  - **O1a.** A `ByteSource` wrapper under `CompressedStream`: resident bytes are copied
    from memory instead of read. About 100 lines (estimate). It removes the system time
    but keeps the copy into the window.
  - **O1b.** A `Source` whose resident lists decode straight from the buffer, as
    `Compressed` does, and whose other lists come from the stream. About 300–400 lines
    (estimate, from `RawCopy` 215 and `CompressedStream` 605; q8-history). It removes the
    copy too.

  E2 decides between them.
- Expected curve: from the streamed time at R = 0 to near the in-memory time at R = D.
  It is close to linear only if the stream's cost is per byte (§ 2.2).
- Not proven: the helper's guess of "> 1.5× at 75%" (card `polars-2026-ooc`) is above the
  whole RAM-to-stream gap of 1.35–1.47×.

**O2. Resident blocks first, for passes whose result does not depend on order.**
- Run the resident tasks first and stream the others while they compute (cards
  `zukowski-2007-cscans`, `kumar-2020-quiver`).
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
- Defer to r1-ooc's evidence on random access.

**O5. Keep the page cache as the leftover's user** (today). It works only under a cgroup,
it is not counted, and it does not remove the CPU cost (§ 2.2). Keep it as the fallback.
Do not build on it.

### 2.5 How the planner should divide the budget

The shape: every holder of memory declares three numbers, and one function divides the
budget. This is DuckDB's `TemporaryMemoryManager` (card `duckdb-2026-tempmem`: minimum,
remaining size, materialization penalty), DBMIN's locality sets with admission control
(`chou-1985-dbmin`), and Polars' grant `min(wanted, f × free)` (`polars-2026-ooc`).

Holders of one Everygraph run, all known from the index before any work:

| Holder | Minimum | Wanted | Saving per byte held |
|---|---|---|---|
| Per-node state, result columns | all | all | – (required) |
| Readers' windows and batches | 4 KiB window per reader | 8 MiB per reader | small, measured (C11) |
| Resident adjacency (O1) | 0 | data bytes D | passes × c_s (stream cost per byte) |
| Raw copy (BFS sessions) | 0 or all | all | traversals × decode saving (`break_even`) |
| Cache for random access (O4) | 0 | working set | measured per kernel (ADR 0029) |
| Undirected projection, views | all, when chosen | all | from their own break-even |

Rules:
1. **Required holders first.** If they do not fit, refuse with the smallest budget, as
   today (P-13, P-14).
2. **Divide the rest greedily by saving per byte.** DuckDB's greedy gradient
   (`temporary_memory_manager.cpp:250-294`) is enough. Our holders are few, and their
   savings are linear in the bytes they hold (O1) or a step (raw copy).
Oracle's rule 3 generalizes here: give no memory where a holder's curve is flat (a sort
between its one-pass and cache sizes), and give it to a holder whose curve slopes
(`dageville-2002-oracle` §4.2.1). Figs. 1–2 of that paper name the cause of cliffs: an
operator with a flat middle (a sort; `pang-1993-sort` Table 6 shows the same in
simulation). The cure is an operator whose curve slopes: hybrid hash join's partitions,
or here a resident fraction.

3. **Do not force use.** Give a holder bytes only while its saving per GiB exceeds a
   threshold:
   - a fraction of the run's estimated time, such as 1%;
   - or an absolute floor.

   The rest stays free for the system. This answers the owner's "use the budget when it
   helps, without being forced to use all of it".
4. **Compute the division at plan time, from the budget and the index only.** Never use
   live free memory (Polars' and DuckDB's run-time grants depend on timing). Then the
   same command on the same file gives the same plan and the same reads.
   - The default budget, "half of the memory free now" (C13), is the one input that
     varies. The plan already prints it (P-11).

**Explainability.** The plan can print the marginal value of memory: "each further GiB
saves about X s, up to Y GiB". Oracle9i showed administrators the same kind of curve,
hit rate against memory target (`dageville-2002-oracle`, Fig. 9). Two more outputs are
cheap because the model has one parameter and is closed-form:
- a validity range: "this plan stays best between a and b GiB", from the crossings of the
  cost curves (`raman-2004-pop`, `ioannidis-1992-pqo`);
- a plan diagram along the budget axis, which shows every step before the run.

Keep the time arms piecewise-linear in the budget on purpose: then crossings, ranges and
the cliff test E1 are exact (`hulgeri-2002-pqo`). Prefer one plan within a few percent of
the best over a wide budget interval to many fragile switches (`hulgeri-2003-anipqo`).
Our sizes are exact, so a simple calibrated model is enough; the effort belongs to the
shape of the memory curve (`leis-2015-optimizers`). It also gives the user a reason for
the chosen fraction. The search is a scan of a small grid: thread counts × resident bytes in
steps of 1/64 of D × tier. The cost is closed-form, so the search takes microseconds, and
the runner-up can be printed beside the choice.

The cost per byte c_s must be measured per machine and storage. Today
`NVME_BYTES_PER_SECOND` stands for it, and it is a drive rate, not a CPU cost (§ 2.3).

### 2.6 The cliffs, and which change removes each

From engine.txt Q7, checked against the code read here.

| Cliff | What | Class | Removed by |
|---|---|---|---|
| C1 | > 2^27 nodes: nothing runs | architecture | segmented per-node state (#169); a decision before 0.1 (§ 3.4) |
| C2 | weighted PageRank > 2^27 entries fails at run time, plan says it fits | planner gap | `unsupported` checks entries (`run.rs:372-388`) |
| C3 | in-memory ↔ streamed step | cost model and source | **O1** turns the step into a ramp; E1 tests that the model no longer hides it |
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
corpus and on Friendster's index facts. Assert that:
- the estimated time does not rise when the budget rises;
- no step between neighbouring budgets exceeds a set ratio, unless the step is listed as
  intrinsic.

Today this test would pass, because the model hides the real step (§ 2.3). So E1 is
useful only with E3's calibrated model, and next to a measured sweep (E2).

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
   - reclaim on refusal: a reservation that fails asks reclaimable holders, in a fixed
     order, to shrink before it fails;
   - re-planning at pass boundaries, for the physical choices only. Spark's adaptive
     execution re-plans at stage boundaries, with each rule named, documented and
     switchable (`xue-2024-aqe`, `spark-2026-aqe-docs`). The decision rule is Kohn's:
     measure the pass time, extrapolate the remaining passes, and switch when "setup +
     remaining at the new rate" wins (`kohn-2018-adaptive`). Uses: build the raw copy
     mid-run, or grow the resident fraction when PageRank needs more iterations than
     expected;
   - a "distress" event before failure (the ledger near its budget, or the read rate
     below plan) that falls back to a plan needing less memory (`xue-2024-aqe` §6.1).

   Memory is reserved at the start of a pass and allocated freely inside it, so no holder
   shrinks inside a pass (Photon's reserve-then-allocate, `behm-2022-photon` §5.3).
   Routing that reorders work during a pass (Eddies, `avnur-2000-eddies`) stays out:
   adaptations change where bytes come from, never the order of the arithmetic.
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
| E1 | Does the plan's estimate rise or jump with the budget? | property test over a budget sweep on corpus facts | about 100 lines of test, no machine time | no |
| E2 | Is time linear in the resident fraction, and which form (O1a or O1b)? | lab prototype of O1a (about 100 lines); Friendster PageRank f32, 10 iterations, 16 threads, cgroup 12 GiB; R/D ∈ {0, 0.25, 0.5, 0.75, max}; kernel s, user and sys s, bytes read; interleaved, 3 repetitions | about 15 runs × about 50 s ≈ 15 min of machine, plus the prototype | yes (more than a few minutes, loads the machine) |
| E3 | Per-entry cost against state size ÷ L3 | the `planner-kernels` benchmark of `bench/specs/edge-map.toml` on twitter-sym and Friendster beside orkut | about 10–20 min of machine | yes |
| E4 | Where does the leftover go without a cgroup? | the 8 GiB streamed case with the ledger at 8 GiB and cgroup at 60 GiB; page-cache peak and bytes read | 3 runs × about 50 s | yes (short) |
| E5 | Resident-first task order (O2) | one switch in the E2 prototype | inside E2 | with E2 |
| E6 | Reclaim keeps bits | force reclaims of a resident buffer at random safe points in PageRank and BFS on the corpus; compare result hashes | a test, seconds | no |

E2 is the decisive one. If time is not close to linear in R/D, the linear cost of § 2.5
is wrong for us, and the division must use a measured curve instead.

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
| Neo4j GDS (`neo4j-gds-2026-memest`) | algorithm class with a `MemoryEstimateDefinition` | the procedure layer (not read) | not measured | **yes**: a range tree composed from the data structures' estimates; a guard refuses before the run, but skips algorithms without an estimate |
| **Everygraph** | kernel fn + `Operation` arm | enum dispatch in 8 files | SCC 563 / later about 100–200 / 357 + bench 316 (#277, q8) | yes, by hand in `cost.rs` |

**Three readings:**
1. The systems with a cheap tail (DataFusion 3 lines; DuckDB 19) keep one declaration per
   function beside its code, and a list collected above.
2. The systems with enum dispatch (Polars built-ins; Everygraph) spread one function over
   many files.
3. Of the general engines, none declares an operation's memory up front. Neo4j GDS does,
   per graph algorithm, composed from its containers' estimates, and guards runs with it.
   Everygraph also declares memory, but restates it by hand in a separate file
   (`cost.rs:201-293`). That is today its main wiring cost, and a source of drift.

### 3.3 Proposals, each with its measured reason

**A1. An operation registry: one declaration per operation, beside its kernel.** Each
entry gives:
- name and version: a version per operation, replacing the single `VERSION`;
- the parameter schema, with defaults and which parameters enter the stored key;
- the result schema (§ A3);
- a capability sheet the planner reads:
  - required graph properties (in-lists, symmetric, weights), in the way of LAGraph's
    cached properties;
  - regimes supported;
  - order-free passes (O2);
  - bounded memory;
  - exact or approximate;
  - deterministic;
  - stability (experimental or stable, with written promotion criteria; LAGraph shows
    that without criteria most work stays experimental);
- a bind step: parameters to the memory holders of § 2.5 and the time model's work terms.
  This is today's `cost.rs` arm, moved beside the kernel;
- run: execute on a plan's sources.

The CLI options, the Python methods and the documentation are generated from the schema
(DuckDB's JSON, DataFusion's `#[user_doc]`).

*Reason:* fact 2 (8 files per operation), fact 3 (unwired kernels), and the comparison
table (3 lines in DataFusion against 18 files in Polars' enum).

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

**A4. The primitives r2-kernels proposes, prioritized by fact 7:**
- one segmented per-node array type, plain and atomic, which also gates C1;
- bodies that return a `Result` or `ControlFlow`;
- a frontier combinator;
- `push_with` made public;
- a deterministic group-by (histogram).

The primitive set itself is r2-kernels' deliverable. This note only adds the measured
duplication that justifies it.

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
- In Everygraph, a registry entry may list strategies, each with its capability sheet,
  and the planner picks by cost. Build it when WCC's two forms (Afforest and ConnectIt
  sampling) or k-core's h-index form arrive. Not before: today only one operation has a
  second, lab-only form.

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
| Plan document schema open for partial residency | `regime.name` is a closed enum, and `regime` has `additionalProperties: false` (ux-contract § 3.6). O1 needs `resident_bytes`, or a schema 2 | a schema edit and tests (`tests/planner.rs:1222`) |
| Where dispatch lives (A2) and the registry (A1) | CLI and Python bind to `kernels::run` | moving files, then porting arms |
| `Source` sealed, body signature (A5, A4) | `pub unsafe trait` in a published crate | small |
| One per-node state type (A4) | gates C1 (#169); each new kernel adds a copy | 7 kernels + community |
| Public ids in results (A3) | m9-07 u64 ids must not break the API | a written rule; a check of `Column::U32 { nodes: true }` |
| CLI through the planner (A6) | two behaviours for one command | small |

**Can wait until after 0.1:**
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
  Not yet. On Friendster PageRank, a 1.35× step at the in-memory threshold
  (extrapolation, § 2.2), and a model that hides it (§ 2.3). O1 with § 2.5's division
  turns it into a ramp, if E2 confirms that time is near linear in the resident fraction.
- **"One adaptive engine, or several engines with separate code?"** One engine, several
  sources: measured cheaper (§ 3.1 fact 8). Several strategies per contract only when a
  second one exists (A8).
- **"Memory arbitration between the holders of memory, run-time adaptation, and their
  limits under the determinism contract."**
  - At plan time, a division by saving per byte (§ 2.5).
  - At run time, reclaim of byte holders and re-planning at pass boundaries, physical
    choices only (§ 2.7).
- **"A capability sheet per algorithm … Can the planner read it, so the same facts are
  not written twice?"** Yes: A1, the registry entry is the sheet.
- **"Extensibility: native algorithms, compositions, external libraries … No silent
  fallback that breaks the budget."** Native through A1 and A2. No third-party plugins
  before 0.1. Every entry declares memory, and no entry runs without a plan.
- **"Which decisions must come before 0.1 …: the planner, the result model …?"** § 3.4.
- **"Derived representations: … how the planner chooses them"** and **"Scan sharing"**:
  r5-storage and r1-ooc own these. § 2.5 gives the slot where a derived representation
  becomes a holder with a saving per byte.

## 5. Takeaways

| # | Takeaway | Evidence | Where it would go | Decision proposed |
|---|---|---|---|---|
| T1 | The streamed gap on Friendster is CPU per byte, not drive bandwidth; a larger budget saves reads, not time | § 2.2, official file | design input for r1-ooc and O1 | adopt as a finding; r1 confirms the cause |
| T2 | The time model is off 6× in memory on Friendster and has the wrong shape out of core | § 2.3, `beamer-2016-thesis` | `planner/cost.rs`; a GAIL-shaped model | experiment E3 |
| T3 | A resident prefix, owned and counted, with the rest streamed direct, is the only cyclic-scan policy that is optimal, deterministic and countable | `belady-1966-min`, `chou-1985-dbmin`, `mohan-2021-coordl`, `linux-2026-workingset-mglru` | a new source (O1); a new issue | experiment E2, then adopt |
| T4 | Divide the budget at plan time by declared minimum, wanted and saving per byte; no memory where a holder's curve is flat; stop when the saving per GiB is small | `duckdb-2026-tempmem`, `dageville-2002-oracle`, `polars-2026-ooc`, `chou-1985-dbmin` | `planner/`; ADR amending D11 | adopt after E2 |
| T5 | Reclaim of byte holders never changes bits; make it a ledger kind | `velox-2026-arbitration`, engine.txt Q5–Q6 | `everygraph-core` memory | experiment E6, after 0.1 |
| T6 | Enum dispatch spreads an operation over 8 files; registries beside the code cost 3–19 lines | § 3.1–3.2 | A1, A2 | adopt before 0.1 |
| T7 | Declare memory per operation by composing the containers' own estimates (Neo4j GDS), required in every entry and never skipped; the general engines declare none | § 3.2, `neo4j-gds-2026-memest` | A1 bind step; tests/planner.rs | adopt |
| T8 | The plan schema is closed, and partial residency needs a field | ux-contract § 3.6 | schema | adopt before 0.1 |
| T9 | Result model and per-operation version before 0.1 | § 3.1 fact 9 | ADR | adopt |
| T11 | `explain` shows the time-against-budget curve, the plan's validity range over the budget, and the next cliff; cost arms stay piecewise-linear so these are exact | `dageville-2002-oracle`, `raman-2004-pop`, `ioannidis-1992-pqo`, `hulgeri-2002-pqo`, `haritsa-2020-rqp` | planner/document.rs; ux-contract § 3 | adopt (needs T8's schema room) |
| T12 | Run-time adaptation only at pass and phase boundaries, physical choices only, by Kohn's extrapolation, with named, switchable, logged rules | `kohn-2018-adaptive`, `xue-2024-aqe`, `spark-2026-aqe-docs`, `behm-2022-photon` | run.rs; M3-30 (#296); provenance (#295) | experiment, after 0.1 |
| T10 | No autotuning, no DSL, no plugin ABI before 0.1 | § 3.5, `duckdb-2026-extensions`, `polars-2026-plugins` | – | reject or defer |

## 6. Open doubts and what is not covered

**Literature not obtained** (missing.md): Davison–Graefe 1995 (the resource broker),
Nag–DeWitt 1998 (memory split among the operators of one plan: the closest to our
intra-run division), Markl et al. 2004 (POP, main paper), Babcock–Chaudhuri 2005, plan
bouquets, Pang et al. 1993 (hash joins), and the Yin survey. All are ACM papers or behind
bot walls; the owner can fetch them.

**Citation graph.** The run of `citegraph.py` failed: OpenAlex's shared daily budget was
spent, and Semantic Scholar answered 429 (search-log row 8). It must run again after
00:00 UTC. The two search passes of PROTOCOL.md's coverage rule have not been done.

**Scale.** 44 cards, against the protocol's 50 or more for a full survey.

**Frontier not expanded** (queue.md):
- Gunrock and Galois interfaces;
- Umbra's buffer manager (local copy exists);
- learned or robust cost models for graph kernels;
- Spark's partial caching (MEMORY_AND_DISK);
- Mattson 1970;
- Thorington 1972.

**Not measured.** E1–E6. E2, E3 and E4 load the machine and need the coordinator's
approval.

**Doubts.**
- The 1.35× step at about 11.4 GiB is an extrapolation.
- O1's gain may be smaller than the step if the in-heap path's advantage is not per byte.
- The "CPU per byte" reading rests on user and sys time from three runs per row. It is not
  a profile.
