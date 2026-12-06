# Review of 2026-12: report to the owner

This report closes the review that the owner asked for on 2026-11-30. The review had five parts: an audit, the state of the art for the whole product, like-for-like experiments, an architecture review where nothing is fixed, and a rewritten plan with 0.1 and the releases after it. It describes the plan the owner approved on 2026-11-30, with the principles below. The issues, ADRs, documents, README and board follow it.

Companion files: [matrix.md](matrix.md) (competitors × algorithms × resources); [register.md](register.md) (one row per card, made by [tools/register.py](tools/register.py)); [coherence.md](coherence.md) (the second reading); `audit/`; per area `synthesis.md`, `experiments/` and `cards.md` (one section per source, headed by the id the syntheses cite); [missing.md](missing.md) (the sources not obtained, all areas). The protocol, the areas, the questions and the plan diff, which the syntheses cite, are in git history: `git show 02ef002c:docs/research/review-2026-12/PROTOCOL.md` (also `AREAS.md`, `QUESTIONS.md`, `plan-diff.md`).

**Labels.** Every number names its source. *Official* means an idle run through the harness, with a file under `bench/results/`. *Exploratory* means an interleaved A/B ratio, a load-independent count or a memory peak, from the named write-up. *Arithmetic*, *estimate* and *extrapolation* are said each time. "This host" is the Ryzen 9 7950X: 16 cores, one socket, 64 MB L3, 61 GB, one NVMe, Linux.

**The owner's principles, applied throughout.**
- Every graph and every machine: no default rests on a few graphs or on this host.
- The planner uses only three inputs: counts that depend on the graph and the operation, rates measured during the run, and the user's budget.
- The budget is used smoothly.
- Modular and simple; many algorithms on one infrastructure.
- Names, viewer and dashboard may change.
- Dated sources count only when a modern one confirms them.
- The user gives only the budget. Expert overrides are off by default and shown by `explain`.

---

## 1. Summary: what changed in our understanding

1. **The planner chooses on a model that is wrong in level, shape and cause.**
   - Its time constants come from one graph.
   - Out of sample it is off by up to 7.8× (PageRank, Friendster; r11 E3).
   - It counts passes wrongly for two kernels.
   - It hides a measured 1.20× step at the streamed → in-memory switch (r11 E4b).
   - Fix, as production systems do it: exact memory in bytes (Neo4j GDS), a safe default budget (DuckDB), and adaptation from rates measured during the run (Spark AQE). No machine constants, no probe, no seconds (§ 6.8).
2. **The streamed gap is the read mode, not streaming.**
   - Direct reads bring Friendster PageRank under 2 GiB from 1.40× to 1.07–1.11× of in RAM (r1 P1, P2, E4; exploratory).
   - A drive-bound kernel re-reads every byte each run: components stay at 3.40× with direct reads and fall to 1.44× fully resident (r11 E2).
   - Neither read mode wins everywhere (r11 G1, a web and a road graph, five machine shapes). Direct wins when the page cache cannot hold the data and the drive is fast; buffered wins when the page cache can hold a data part that the run reads more than once (0.34–0.70× of direct).
   - So the read mode is chosen per run: direct when the memory the page cache could use, outside the budget, is smaller than the store, or the data is read once; buffered otherwise. The resident share follows f* = max(0, 1 − C·B/S), which G1 confirms on both graph families; its value changes with graph, drive and cores, so the executor computes it from the rates measured in the first pass.
   - Streamed BFS and k-core read the data once per level (BFS more than 708 times on a road graph). They run streamed only within a pass bound.
3. **Scale stops at 2^27 nodes, and a default call fails far below that.**
   - Every operation is refused above 134,217,728 nodes (audit C1).
   - Default `pagerank()` fails at 8.4 M nodes on a multigraph after a plan said "fits" (D-01).
   - One segment as large as needed on 64-bit removes both. Segmented indexing would cost 1.47–1.56× on union–find (r8 E1).
4. **Most of what exists does not reach users.**
   - 11 algorithms exist; 5 reach the CLI and Python.
   - Leiden cannot be dispatched: dispatch lives below the communities crate.
   - The CLI does not use the planner.
   - One operation is written in 8 files (r11 § 3.1).
   - Fix: a registry in a crate above all kernels; every interface is derived from it.
5. **"Closed" did not mean "done", and misses went unrecorded.**
   - #46 missed all three targets in its official run.
   - The M3 bar of GAP parity is missed on every kernel (1.1–5.4×).
   - Four ADR triggers fired or half fired, with no ADR change.
   - Issues closed on false statements (audit `issues.md` § 2–3).
6. **Close on scans, behind on traversals.**
   - On orkut at 16 threads (official): PageRank 1.11× GAP, components 1.43×, SSSP 1.25×, k-core 1.26× of Parallel-KCore, BFS with parents 5.4× GAP.
   - The BFS gap is our third pass, not the price of determinism (r2 T5).
   - Two claims must narrow: deterministic parallel Leiden exists elsewhere (in RAM). Research systems size a resident set from the budget, but without a cost model.
7. **Deterministic Leiden out of core loses its bytes to refinement.**
   - About 70% of level-0 bytes come from per-node refinement draws (r3 T1).
   - The remedy (option B) has no source and no run; r3 E1 decides (Batch C).
8. **Both formats need decisions before their freeze.**
   - `.eg`: the identity of a segmented file changes on every merge and loses stored results. It must become a chain over batches (r9 R1).
   - `.egmap`: 14 freeze items. One is a real bug: readers refuse unknown element codes, against the spec (r4 F1).
9. **Our tests can accept wrong answers.**
   - The oracle's checkers accepted 10 of 10 wrong outputs (r7 E3).
   - The regression gate alarms on 47% of unchanged cases (r7 E5).
   - Fuzzing has no hang bound.
   - Each has a small, known fix.
10. **Generality is the weakest side of all the above.**
    - Batches A and B measured four symmetric social graphs on one host. G1 (§ 5.2) repeated the key out-of-core experiments on web, road, Kronecker and forest graphs and on emulated slow drives and fewer cores: the mechanisms hold, and the defaults that rested on one graph flip (read mode, components form, flat index).
    - Nothing was measured on a real slow drive, NUMA, macOS or Windows drives, or above 2^27 nodes in the product.
    - A validation matrix (§ 8) gates every default.

---

## 2. Coverage

### 2.1 Per area

Cards and read depths come from the cards' `read:` fields (register.md). Saturation is as each area and `coherence.md` § 7 report it. "Missing" is the open rows of each `missing.md` after the owner's downloads of 2026-11-30 and 2026-12-01. The counts are approximate because the file formats differ.

| Area | Cards | Full | Other | Saturation | Missing, open (main) | Covered for decisions? |
|---|---|---|---|---|---|---|
| a0-audit | — | — | — | — | — | yes: 206 issue files, 15 crates, every claim of README and DESIGN § 2, § 6 |
| r1-ooc | 40 | 30 | 10 | declared for decisions | TurboGraph KDD'13, Aquila, RealGraph+ | yes; slow drives not testable here |
| r2-kernels | 111 | 75 | 36 | not declared | about 35 rows (ACM-only) | yes for 0.1; no for speed targets |
| r3-communities | 51 | 29 | 22 | not declared | Niu et al. 2026 | diagnosis yes; remedy waits on E1 |
| r4-maps | 58 | 34 | 24 | not declared | a few medium rows | yes for the freeze list |
| r5-storage | 110 | 77 | 33 | its § 11 | Cologni–Vigna (embargo to 2027-06) | yes |
| r6-systems | 52 | 13 | 39 (17 code) | declared for decisions | GraphBLAS TOMS papers | yes for the plan; no for public claims |
| r7-trust | 114 | 46 | 68 | declared | 9 rows, none decisive | yes |
| r8-scale | 44 | 21 | 23 | frontier listed | — | yes for what 0.1 needs |
| r9-dynamic | 82 | 20 | 62 | declared for decisions | a few rows | yes (R1–R8 on full or spec-full reads) |
| r10-users | 166 | 115 | 51 | not saturated | 16 of 19 rows | as caption and wording rules only |
| r11-architecture | 54 | 19 | 35 (13 code) | not reached | Aguilar-Saborit 2008 | yes for the order of work; no for a seconds-based choice |
| r12-interfaces | 52 | 22 | 30 (12 code) | declared | 14 rows, none decisive | yes |
| **All** | **934** | **501** | **433** | 5 of 12 not saturated | | |

The second reading checked 47 decisive takeaways: 34 confirmed, 4 corrected (scope, not numbers), 8 not re-read, 1 with no source (option B). None was false at its source.

### 2.2 The method's limits, openly

- **Depth.** The target was 15–25 decision reads per area, not the protocol's 50.
  - Five areas did not declare saturation.
  - Four partial reads block a decision: Toggle Tree's speed, option B, ADR 0022's WASM limits, Software Heritage's sizes (`coherence.md` § 6).
- **One host.** 16 cores, one socket, one NVMe, Linux. No slow drive, no NUMA, no macOS (16 KiB pages), no Windows.
- **Four social graphs.** lj, orkut, twitter-sym, Friendster: symmetric, one giant component each.
  - twitter-2010 directed appears once (C17); roadNet-CA and web-google once, in a count.
  - Never used: a web graph in crawl order, a road graph as a kernel input, a graph without a giant component, a bipartite, temporal or Kronecker graph, or a tiny graph.
- **Exploratory only.** No experiment of this review is official.
- **Not re-read.** 8 takeaways; only r11 T4 (the cost-based budget split) carries a 0.1 design.
- **No area.** #332, #122, #257, #115 and release engineering (#105).

---

## 3. Audit results

From `audit/` at `3ca779a7`, re-checked where a row carries a defect or a reopen.

### 3.1 Defects, with their fix

| Id | Defect | Severity | Fix |
|---|---|---|---|
| D-01 | Default Python `pagerank()` on a multigraph above 2^27 entries fails after a "fits" plan; wrong cause, wrong issue (`run.rs:715, 797, 897-901`; run at 8.4 M nodes) | high | stop-gap: `unsupported` checks entries; fix: one large segment (r8 E1: the default runs with it) |
| D-02 | Nightly no-OOM search fails then passes at one commit; untracked heap up to 38.7 B/node (dictionary) | high | an issue per finding; a repeatable search on counted bytes |
| D-03 | Refusal above 2^27 nodes points to #169, which only measures | medium | give the per-node array issue the code scope |
| D-04 | Unused `xxhash-rust` in the CLI (also r7 E8) | low | remove; `cargo machete` in CI |
| D-05 | Rows say `cache.mode = "warm"` for cold runs | low-medium | record what the command did |
| D-06 | #59 closed on a false statement; bucket aggregation dropped without an A/B or an ADR | medium | correct the texts; A/B in the Leiden performance pass |
| D-07 | #46 ticks "buffered and direct modes chosen by the planner"; no code | low-medium | build it (§ 6.6); fix the tick |
| D-08 | #46's official misses not recorded: 1.47× vs 1.35×; peak 1.70 vs 1.6 GB; 1.87× vs 4× | medium | record them |
| D-09 | No-OOM suite tests the raw `Stream`, not the product stream | medium | test the product sources |
| D-10, D-11, D-23 | Leftovers sent to closed issues; #45 closed by a squash message; closed issues whose criteria have no evidence (m2-08 bytes, m1-14 out-of-core arm, three orphaned official runs) | medium | move each to a named open issue |
| D-12, D-21 | ADR 0014 stale and self-contradictory; ADR 0029 "accepted" against its failed premise | low / medium | amend both |
| D-13, D-24 | Stale text in crate docs, issues, M0 report, README | low | first sweep after approval |
| D-14 | CLI threads = hardware threads; the approved default is physical cores | low | CLI through the planner |
| D-15 | Cost constants marked "not for publication" | low | deleted with the time model (§ 6.8) |
| D-16, D-17 | CLI refuses `pagerank`/`kcore` on directed files and on graphs with a weight column, with false reasons | medium | CLI through the planner and the registry |
| D-18 | Leiden fast-mode block order not reserved (0.25 B/node) | low | reserve it |
| D-19 | A crafted file makes `neighbors` abort on a 16 GiB `resize` | medium (untrusted files) | bound it by the record length |
| D-20 | GOVERNANCE.md needs a second release-rights holder before 0.1; the plan puts it after | medium | owner (§ 10) |
| D-22 | The index is one `Vec<u8>`; it passes 1 GiB at about 0.57 B nodes | low-medium | #226 with the 1 GiB rule |
| D-25 | `to_arrow()` raises a bare `ModuleNotFoundError` | low | wrap the error with the way forward |

The review found four more:
- The oracle refuses zero weights that the semantics allow (`oracle/src/graph.rs:111`; r7 E3).
- Piped TSV escapes neither tabs nor newlines (`cli/src/table.rs:387-400`; r12 T6).
- `.egmap` readers refuse unknown element codes (r4 F1).
- Sampled components on directed out-lists read the data twice (`run.rs:824-827`; C17).
- The memory query exists only on Linux, and the storage kind is guessed from the device name; on macOS and Windows the plan writes `"free_bytes": 0` for "not known" (runner probe).

### 3.2 Cliffs and hard limits

| Cliff | What happens | Fix and evidence |
|---|---|---|
| C1, C2, C21, C22, raw-tier cap | per-node state, weights, sibling graph and raw copy each limited to one 1 GiB segment | one segment as large as needed on 64-bit; 1 GiB only on wasm32. r8 E1: PageRank 1.00×, union–find 1.47–1.56× with segments; peaks within 0.3% of the plan |
| C3, C16 | streamed ↔ in-memory step: 1.35–1.47× official; 1.20× within ¼ GiB (E4b) | direct reads where f* = 0; residency where f* > 0; model the step |
| C4 / L6 | a directed file with in-lists streams only components | a second stream for in-lists (`Plan::with_pair` exists) |
| C5–C7, C11–C13 | threads, window, raw tier and default budget set by thresholds | planner v2 (§ 6.8) |
| C8 | undirected projection must fit in the heap | a derived, streamed projection |
| C14 | SCC pair set unbounded | #298 |
| C17 | streamed components always sample | sample on symmetric lists, one pass on directed out-lists |
| C18 | thrashing never refused | #296; switch to direct streams at a pass boundary |
| C19, C20 | Leiden peak grows with threads; coarse levels in RAM | two-phase tables (r3 T13); #60 |
| C23 | point queries 2.1–2.5× slower compressed | not reproduced at the query level (r5 E1, § 5) |
| C24, C25 | `.egmap` 16 KiB head; u32 ids | the `.egmap` freeze (F5, F7); u64 outside, u32 inside |

### 3.3 False ticks and claims that do not hold

- #46 "direct mode chosen by the planner" (D-07); #59's closing statement (D-06); #45 closed by a squash (D-11).
- **DESIGN § 2, promise 2** ("close to in-RAM cost" out of core):
  - lab: true;
  - product: 1.35–1.47× (official);
  - with direct reads: 1.07–1.11×, for one compute-bound kernel (exploratory);
  - not true for drive-bound kernels without residency.
- **README:** "no package is published" (0.0.0 placeholders are) and "no official run of the streamed regime" (one exists).
- **"Plans first … says exactly why"** fails twice: the CLI does not plan, and D-01.
- **ADR triggers fired with no change:** 0004 (see § 5), 0011 (1.47×), 0014 (half), 0029 (the cache read more bytes).
- "No deterministic parallel Leiden exists" and "no competitor offers partial residency" are too wide (§ 4.3, § 4.1).

---

## 4. State of the art by area

### 4.1 Out of core and the budget (r1, r11)

- **Where we stand.**
  - Semi-external PageRank on Friendster: 1.35–1.47× of in RAM, official (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`).
  - With direct reads: 1.07–1.11×, exploratory. The lab's raw stream reached 1.08×.
  - Published Friendster runs under a few GB are not comparable as reported. Example: KedaGraph's 107.74 s at 8 GB uses a 6.86 GB compressed graph; ACGraph's PageRank is forward push (r1 § 9).
- **The frontier.**
  - Plan-time residency sized from the budget: GraphMP, NXgraph, G-Store, ChunkGraph, TurboGraph++ (r1 T14).
  - Direct I/O; active-block scheduling (GridGraph); on-demand active reads (Seraph).
  - Cost-based division of one budget among holders: DuckDB TMM; Kuiper 2026 Ch. 5, read in full (r11 T4).
- **New in ours.** A resident fraction chosen by a cost model, in an exact ledger, with results that do not depend on it. **Not new:** residency sized from the budget, direct I/O, on-demand reads.
- **Rejected.**
  - Future values (LUMOS, Grafu): they change the order of additions and gain little on NVMe (r1 T12).
  - Gem's pruning: point-to-point only (r1 T10).
  - mmap under eviction: 2–20× below direct reads (Crotty 2022).

### 4.2 Kernels (r2)

| Kernel | Ours vs best on this host (orkut, 16 threads, official) | Cause | Frontier moved? |
|---|---|---|---|
| PageRank, state in L3 | 1.11× GAP | per-node work | no |
| PageRank, state ≫ L3 | no same-host reference | about one cache line per entry in pull | partition-centric layouts; expected nearer 1.75× than 4× on Friendster (r2 T3, counts) |
| BFS with parents | 5.4× GAP | a third pass for the deterministic parent | parent found during traversal (GAP's bottom-up already yields ours; r2 T5) |
| SSSP | 1.25× GAP (f64) | passes per step; fragile Δ | no on social graphs; benchmarks need natural weights (r2 T9) |
| Components | 1.43× GAP Afforest | finish phase | FastCC 1.3–3.5× over Afforest at 64–96 cores, not 10–55× (r2 T18) |
| k-core | 1.26× Parallel-KCore | set and bucket structures | Toggle Tree 1.18× (Friendster), 1.33× (Twitter) over Liu (preprint, 4 sockets; corrected) |
| Triangles, LCC | not built | — | forward + merge (r2 T15) |

- Source: `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`.
- **New in ours:** the same bits on every source, thread count and budget.
- **Not new:**
  - write-min and min-root determinism (Blelloch 2012, Shun 2013; GAP and Toggle Tree use them today);
  - the edge-map framework (Ligra, GBBS).
- **Catalog gaps users meet first:** triangles/LCC, label propagation, betweenness and closeness, generators, MST, biconnectivity (r2 T13).
- RRB gives unbiased, deterministic closeness and harmonic centrality with a proven bound (r2 T17).

### 4.3 Communities (r3)

- **Where we stand, orkut, 16 threads** (official references file). The settings differ per tool, so these are positions, not ratios:

  | Run | Time | Modularity Q |
  |---|---|---|
  | lab async Leiden | 2.52 s | 0.689–0.697 |
  | lab deterministic | 5.23 s | 0.688 |
  | GVE-Leiden (f32) | 1.62 s | 0.645–0.650 |
  | NetworKit Leiden | 5.55 s | 0.662–0.680 |

- **Out of core.**
  - Lab: one async iteration on Friendster at 1.17× under 16 GiB.
  - No published Leiden reaches in-RAM quality out of core.
  - The product's deterministic Leiden read 305–331 GB at 8 GiB, against 263 GB for `MADV_RANDOM` (ADR 0029).
- **The cost of determinism.**
  - Like for like, deterministic clustering costs 1.16–1.24× elsewhere (DetJet, Mt-KaHyPar; r3 T14).
  - Ours: 2.4–3.0× at 16 threads, 0.95–1.24× at 1. So the price is in the parallel execution.
  - Fewer sub-rounds raise the work (m1-04). A phase profile comes first.
- **New in ours:** identity across budgets and storage tiers, out of core, at 10^9 edges. **Not new:** thread- and platform-identical Leiden in RAM (clust-libreville-rs; r3 T11).
- **Honesty.**
  - Significance tests are blind on spatial graphs.
  - Description length per level comes free from the stored quotients (T7, T12).
  - Label weak splits (T8).
  - Plain LPA puts 65% of LiveJournal in one cluster (T20).

### 4.4 Maps (r4, r10)

- **Where we stand.**
  - The `.egmap` format exists; layout, tile builder and viewer do not.
  - The lab chain failed under 16 GiB.
  - Its two failures are not needed by spec 1.0: tiles hold no edges, and one Hilbert sort orders every zoom (checked on 20,000 cases).
  - Builder on Friendster: about 3–5 GB (arithmetic).
- **The frontier.**
  - Bounded tile builders (planetiler, tippecanoe): content → sort → stream → archive.
  - Selections as clauses plus a resolution (Mosaic 2024–25, Vega-Lite).
  - Exact progressive prefixes are a stronger contract than the literature asks for.
- **New in ours:** a hierarchical map of a 10^9-edge graph with exact numbers per level, under a budget, byte-identical. **Not new:** data tiles (Aperture Tiles), fan-out caps, nested discs.
- **Readers.**
  - Reused colours read as "related" (one 2006 study, 48 people; dated).
  - Distance is read as similarity; crisp outlines read as strong structure.
  - Agent sessions find a different, smaller set of problems than people and inflate success (r10 § 7).
  - No study exists at our scale.

### 4.5 Storage, ids, ingest, dynamic graphs (r5, r9)

- **Codec.** No change. Computational compression is negative on social graphs (r5 T2).
- **Compressed speed.** BYO: 1.23× slower at 64 cores; ours: 0.73–0.97× for PageRank. Both can hold; tie the claim to our conditions (r5 T16).
- **Point queries.** A flat index removes 76–83% of the locate cost; the rest is decode (r5 E1).
- **Zero copy.** Only from u32 targets. LadybugDB and Icebug need u64 Arrow CSR (r6 T1), so a bridge copies about 29 GB for Friendster (arithmetic).
- **Ingest.**
  - A pure-Rust parallel gzip decoder matches rapidgzip (r5 T7).
  - Published loader numbers do not measure our output contract (r5 T20).
  - Promise 1 has no product measurement on Friendster.
- **Dynamic graphs.**
  - Exact incremental results exist only for Z-set aggregates and monotone kernels (r9 § 2).
  - Carry-forward of a stored result after an exact check comes first (R2).

### 4.6 Systems (r6) — details in matrix.md

- No system found combines all four: a hard budget with refusal, out-of-core main kernels, thread-independent results, and a map.
- Ahead of us: catalog breadth (Neo4j GDS, NetworKit/Icebug, igraph), query languages, incremental views (ArcadeDB, DuckGQL), published Graphalytics tables (ArcadeDB, NeuG).
- Our PageRank lead over NetworKit (0.505 vs 2.74 s, orkut, f64, 20 iterations) covers one graph and one host, and NetworKit was called from Python. Icebug is not measured yet (Batch C).

### 4.7 Trust (r7)

- Our determinism mechanisms are the cheapest known per kernel class. Synchronous rounds are where determinism costs time (§ 2).
- Invariants are not certificates: add witnesses (T2, E3).
- A planner oracle needs no timing: estimates are monotone in the budget (T3; E4a passed).
- Use a paired-round gate (T1, E5).
- Add a hang bound by a work counter (T5).
- Report CPU-seconds and GiB·seconds, not energy (T7).

### 4.8 Scale (r8)

- GBBS ran Hyperlink2012 (3.56 B nodes) in 1 TB.
- A 69 B-edge graph ran semi-externally in 72 GiB. That is our design; our code stops at 2^27 nodes.
- NUMA: interleave by default; replicate read-only arrays only on weak links. Not testable here.
- The fully external form is open; r8 E3's pair counts decide.

### 4.9 Interfaces (r12)

- A NetworkX backend that falls back still converts: use a lazy subclass (T1).
- Two abi3 wheels per platform (T3).
- One operation table drives CLI, Python, help and JSON usage (T9).
- API diff checks from 0.1 (T11).

---

## 5. Experiment results

All exploratory, on this host. Generality: **M** = a mechanism or count that holds on any graph and machine; **S** = a ratio from the named graphs and this host only.

### 5.1 Batches A, B and the audit's runs

| # | Question | Result | Decision | Generality |
|---|---|---|---|---|
| r1 P1/P3 | Where does the streamed PageRank gap come from? | buffered 1.403× at 2 GiB; direct 1.081×; fully cached buffered 1.147×; direct user time = in RAM; buffered adds 145 s of system time | the gap is buffered reads under a tight page cache; direct reads when the page cache cannot hold the data (G1, § 5.2) | M (mechanism); S (Friendster, PR f32, 16 t, this NVMe) |
| r1 P2 | Do more threads or more reads in flight close the last 8%? | 32 threads 2–4% faster than 16; 256 MiB in flight: no change | no read-ahead pool; carry 1.07–1.11× | S |
| r1 E4 | Without a cgroup, where does the leftover go? | to the page cache, all of it; buffered 60 GiB 1.19×, 8 GiB 1.35×; direct 1.09× | the page cache is outside the ledger and still costs CPU | M / S |
| r11 E2 | Does time follow f* in the resident fraction? | PR: f* = 0 confirmed (+3.5% from F = 0 to 1); components 3.40× → 1.44×, smooth knee; a copied resident byte costs 0.66 core-s/GB | residency only where f* > 0; decode in place (O1b) or make in-memory the F = 1 end; one-pass kernels gain only across runs | M (shape); S (constants) |
| r11 E3 | How wrong is the time model out of sample? | 0.36–7.8× off; two pass counts wrong; per-entry cost of random-state kernels grows 11× from orkut to Friendster; the fitted shapes fail out of sample | fix the pass counts now; no choice by seconds until a fit on ≥ 5 graphs holds out of sample | M (passes); S |
| r11 E4b | Is there a measured cliff where the estimate is smooth? | PR 1.20× from 10.75 to 11 GiB; streamed side flat; components no cliff | model the streamed regime as in-memory × factor + uncached bytes; direct reads should cut the step to about 1.08× (extrapolation) | S |
| r2 C17 | Sampled or one-pass components when streamed? | directed out-lists: sampled 2.001 parts, one-pass 1.000 and 22% faster; symmetric: both 1.000, sampled 2.15× faster | sample on symmetric lists, one pass on directed out-lists | M (bytes); S (speed: twitter-2010) |
| r5 E1 | Locating or decoding? ADR 0004's 1.5× test? | flat index (16 B/node, 0.23 s build) locates 4–6× faster; locate is 3% of the gap on orkut, 41% on twitter-sym; decode 1,583–1,805 instr/list vs 167–210 raw; query-level throughput passes with EF on orkut; p50 at 16 concurrent passes on twitter-sym only with the flat index; #307's 2.1–2.5× not reproduced | state the measurement level in the trigger; flat index as a budgeted tier above L3; next lever a lean single-list decode | M (counts); S (orkut, twitter-sym) |
| r8 E1 | One large segment or 1 GiB segments? | PR 1.00× segmented; union–find 1.47–1.56×; the lift runs 2^29-node WCC and PR in memory, peaks within 0.3% of plan; D-01 gone | one segment on 64-bit native, 1 GiB on wasm32; amend ADR 0002 | M; S (uniform and path, 2^29) |
| r7 E3 | Do the checkers accept wrong outputs? | 10 of 10 accepted; the oracle refuses zero weights | certificates; allow zero weights | M |
| r7 E4a | Are estimates monotone in the budget? | yes, 48,384 steps; twitter-sym thread steps up to 2.17×, switch 1.23–1.32× | keep as a test; it is not a cliff test | M |
| r7 E5 | Is the regression gate sound? | 47% false alarms; paired rounds 0–2% per case | replace with paired rounds | M (cause); S (rate) |
| r7 E8 | Unused dependencies? | one in product code (`xxhash-rust`, CLI) | remove; `cargo machete` in CI | M |
| r7 E10 | Do release builds differ on the fuzz corpora? | no: 4,253 inputs × 3 builds | keep the written fix | M (these corpora) |
| r11 runner probe | Do bits, peaks, estimates and read modes hold on other machines? | free GitHub runners: ubuntu x86-64 (AMD, Intel), arm64 Linux, macOS arm64 (16 KiB pages), Windows, plus this host; PageRank and WCC on web-google and roadNet-CA. One hash per case on all five machines, every regime, 1 and default threads. Peaks under the estimate everywhere and equal across platforms to 0.1 MB. Time estimates fail on every runner: the storage kind is guessed from the device name (same runner label: NVMe in one run, HDD in the next, 0.41 GB/s measured in both), so one estimate moved 23×; in-memory estimates 4–22× low (no fixed cost per call). Direct reads change nothing on a throughput-capped disk; Windows direct reads drop cached pages; macOS `F_NOCACHE` still serves cached pages | measure the read rate during the run, never guess a storage kind; add a fixed cost per call; the memory query on macOS and Windows; "unknown" never written as 0 | M (bits, peaks); S (two small graphs; no run waited on the drive) |
| audit C1, C2 | Do the hard limits fire? | yes: 134,217,730-node path refused; D-01 at 8.4 M nodes | D-01, D-03 | M |

Not run, and still proposals: r1 P4–P6; r2 P0–P9 except C17; r3 E1–E6; r4 X1–X8; r5 E2–E8; r6 E-r6-2 to E-r6-8; r7 E1, E2, E6, E7, E9; r8 E2–E7; r9 E1–E3; r10 people studies; r11 E1, E5, E6; all of r12.

### 5.2 Batch C (generality, Leiden E1, Icebug)

G1 (`r11-architecture/experiments/g1-generality.md`): the sk-2005 web graph (symmetric and directed), the europe-osm road graph, roadNet-CA, web-google, graph500-22, a Kronecker graph and a generated forest with no giant component; 4 and 16 threads; this NVMe and emulated drives of 500 and 150 MB/s (rate only, no latency).

| # | Question | Result | Decision | Generality |
|---|---|---|---|---|
| G1 Q1 | Do direct reads still beat buffered reads? | page cache too small, fast drive: direct 1.34–1.47× faster on sk-2005, 1.04–1.10× on europe-osm (buffered spends 21–31 s of system time in reclaim); slow drive: buffered 0.94–0.99× of direct; page cache able to hold the data, data read more than once: buffered 0.34–0.70× of direct, a repeated components run 0.009–0.34× | read mode chosen per run: direct when the memory the page cache could use, outside the budget, is smaller than the store, or the data is read once; buffered otherwise; no fixed mode per platform (ADR 0011, 0031) | M (mechanism, two families, five shapes); S (ratios) |
| G1 Q2 | Does f* = max(0, 1 − C·B/S) hold off Friendster? | model and measured f* within 0.03 where the drive dominates, 0.14 at the knee; f* changes with graph (PageRank on this NVMe: sk-2005 0.53, europe-osm 0.09, Friendster 0), drive (0.89–0.99 at 150 MB/s) and cores (0.53 → 0.24 from 16 to 4 threads); fully resident still costs 1.22–1.65× of in RAM | f* from rates measured in the run (f1-06, f1-07); in RAM stays the choice when it fits (f2-01) | M |
| G1 Q3 | Pass counts and the time model on seven graphs | PageRank iterations + 1 everywhere; sampled components 1.00–2.00 parts by the windows outside the largest component; streamed k-core 12–195 parts, BFS 3 to more than 708 (europe-osm, unfinished); the time model off 0.22–112× | counted passes fixed in the registry (f2-11); streamed BFS and k-core only within a pass bound, else in memory or refuse (f1-07, f2-03, g-02); no seconds in plan choices | M (counts); S (time factors) |
| G1 Q4 | One-pass components without a giant and on directed web lists? | directed sk-2005: one pass 0.51× of sampled (direct), 0.62× in RAM; symmetric forest without a giant: 0.50–0.57×; symmetric sk-2005 with a giant: 0.94×, a near tie (C17's twitter-sym: sampled 2.1× faster) | one pass by default; sampled only on symmetric lists with a known giant component (f2-11) | M (bytes); S (speed) |
| G1 Q5 | Does the flat index help on web and road graphs? | sk-2005 (71 entries per node): neighbour p50 1.39× of raw with Elias–Fano, 1.14× flat, +16% memory; europe-osm (2.1 per node): 2.41× and 1.64×, the flat index 4× the store | flat-index tier only for graphs with many entries per node whose index exceeds the cache (ADR 0004, m7-08) | M (memory per node); S (ratios) |

| # | Question | Result | Decision | Generality |
|---|---|---|---|---|
| r3 E1 | Do block-granular sub-rounds keep deterministic Leiden's quality in RAM? | Option A in both phases breaks refinement on graphs with locality (roadNet-CA Q 0.40 against 0.99). A in local moving only, plus swap prevention, is within or above today's seed spread on all 5 graphs at 1 and 3 iterations, 0.95–1.08× of today's time; swap prevention alone takes roadNet-CA to 0.78×. Same hashes at 1, 4 and 16 threads. Option B was not built | blocks in local moving with swap prevention, per-node draws in refinement (`f3-02-leiden-schedule`, PR #526); refinement out of core is measured in `f3-05-refinement-out-of-core` | S (lj, orkut, roadNet-CA, web-google, twitter-sym; this host) |
| r6 E-r6-1 | Is our lead over NetworKit true against Icebug 13.6? | PageRank f64, 20 iterations, Icebug ÷ ours: orkut 4.86× (16 t) and 2.66× (1 t); sk-2005 1.97× and 2.90×. k-core: orkut 1.02×, sk-2005 2.43×. Icebug's peak about 2.9× ours (43.6 against 15.4 GiB on sk-2005). Components and Leiden use different algorithms, so no like-for-like ratio | the claim holds for PageRank and k-core on these two graphs; no public number until an official run | S (orkut, sk-2005; this host) |

---

## 6. Target architecture

### 6.1 The parts and how they work together

```
            CLI        Python        Rust API        (later: WASM, MCP, GQL bridge)
             └─────────────┬─────────────┘
                 derived from the OPERATION REGISTRY (one entry per operation:
                 params, result schema, capability sheet, counted work, run)
                           │
   request + budget ──► PLANNER ◄── GRAPH STATISTICS (written in the .eg at build)
   (default budget:      1. feasibility: declared bytes per holder
    min(share of the        (exact | upper bound | spillable)
    process limit,       2. in memory if it fits (mapped data the
    available now) −        page cache can keep counts); else
    reserve)                streamed: read mode from what the OS
                            states; frontiers read active lists
                         3. later passes: resident share from
                            rates MEASURED in the first pass
                           │  plan (printable; explain)
                           ▼
                        EXECUTOR ── reserves in ──► MEMORY LEDGER (one per process;
                        runs passes; measures            per holder; reclaimable kind)
                        rates; guarded adaptation
                        at pass boundaries ──► provenance, measured rates
                           │
              PRIMITIVES: per-node array · frontier · bucketing · edge-balanced
                          splits · deterministic group-by · intersection
                           │
              SEALED SOURCE: compressed (mapped | streamed buffered | direct)
                             · resident share · raw tier · flat index · view
                           │
              FORMATS: .eg (identity chain, sections, stats, results with lineage)
                       .egmap (frozen after its checklist)
```

**The rule that holds it together:** every physical choice changes time and bytes, never bits (D14). This holds because blocks are cut by node count, lists are whole, and every source hands out the same lists (`edge_map/mod.rs:47-80`).

### 6.2 Graph statistics in the file

- **Today.** The planner reads n, entries, data bytes, max degree, directedness and in-lists. Column statistics exist (eg-columns § 5). The degree profile is "never stored" (m6-09).
- **Change.** A `graph.stats` section, written at build in the index pass. Counts only:
  - degree histogram in log2 buckets (out, in, union);
  - number and entries of lists above each power of two;
  - self-loops and multiplicity;
  - bytes per section and per block;
  - id locality: log-gap bits and packing factor (r5 T9);
  - entries per node range, for partition-centric layouts (r2 counts).
- **Why.** Rule (a). E3: a random-state kernel's cost depends on state against cache, which needs n and the degree shape. Hub residency needs the entries above each degree (r5 T5).
- **Open.** Keep only the counts the planner reads. The section goes in the `.eg` freeze.

### 6.3 The operation registry

- **Today.** `run::Operation` lives in kernels, and one operation spans 8 files. Costs are restated by hand (`cost.rs:200-300`). One `VERSION` covers every result. Leiden cannot be named.
- **Change.** One declaration per operation, beside its kernel, collected by `everygraph-engine` above kernels and community. An entry has:
  - name, version, parameters with defaults, and the parameters that enter the key;
  - result schema;
  - capability sheet: required properties and derived representations, regimes, order-free passes, bounded memory, exact or approximate, deterministic, kernel class, stability tier;
  - **counted work**: state bytes per node and per entry per holder; passes or a bound; access pattern per pass; bytes touched per entry. These are formulas over the statistics, never machine constants;
  - run.
- **Why.**
  - DataFusion, DuckDB and GDAL wire an operation in 1–19 lines (r11 T6, r12 T9).
  - Neo4j GDS requires a memory estimate per algorithm (T7).
  - The planner and the docs read the same facts.
- **Open.** Convergence kernels: the entry gives a maximum; the executor reports the real count.

### 6.4 Primitives

- **Today.** 5 per-node container types; the frontier loop written 4 times; `push_with` crate-private; `unite` copied.
- **Change**, in r2's order:
  1. one per-node array type;
  2. a frontier layer, with a direction switch only for unique-answer kernels, and active-list reads out of core;
  3. bucketing (GBBS's Julienne), for k-core and SSSP;
  4. public edge-balanced hub splitting;
  5. a deterministic group-by;
  6. sorted-list intersection;
  7. bodies that return a result.
- **Why.** GBBS's BFS is 40 lines because `edgeMap` owns these idioms. A registry shortens the wiring; only primitives shorten the kernels.
- **Open.** Each primitive lands with its second user.

### 6.5 One per-node array type with placement

- **Today.** `SegVec`, `Vec<Atomic>` + reservation ×4, `NodeCells`, `Pieces`, `Column`.
- **Change.** One type, plain and atomic, reserved in the ledger, with:
  - **segment rule:** one segment as large as needed on 64-bit native (page backend); 1 GiB on wasm32 (r8 E1);
  - **placement:** first touch; interleaved or replicated read-only placement and huge pages later, on machines where they can be measured (m9-13); the ledger counts the rounding;
  - **u64-capable index;** u32 node ids in kernels until m9-07.
- **Why.** It removes C1, C2 and the raw-tier cap in one change. Placement and index width are hard to add later.
- **Open.** Eager commit on Windows; wasm32 (G17).

### 6.6 A sealed Source and the read modes

- **Today.** `pub unsafe trait Source`, not sealed; a new required method touched 6 impls. The stream is buffered only.
- **Change.** Seal the trait; give non-core methods defaults. The compressed source gains:
  - a **read mode**: mapped, streamed buffered or streamed direct; the planner chooses it per run (§ 6.8);
  - a **resident share**, decoded in place (O1b).

  The flat index (16 B/node) and the raw tier become derived representations built under the budget.
- **Why.** P1, P2, E4, E2, r5 E1, G1.
- **Open.**
  - Which records stay resident for frontier kernels (r1 T11).
  - Direct I/O on macOS, on Windows, and on file systems that refuse it (rs-07).

### 6.7 Measuring the machine: during the run, not before

- **Today.** `planner::Machine` holds cores, threads, memory and a storage kind. The rates are constants from orkut on this host (`cost.rs:44-107`). The storage kind is guessed from the device name: on one GitHub runner label it was NVMe in one run and HDD in the next, with 0.41 GB/s measured in both, and one estimate moved 23× (runner probe). macOS and Windows have no storage probe.
- **Change.** No probe before the run, no stored profile, no machine constants.
  - The executor measures what it needs while it works: the read rate and the compute per byte of the first streamed pass, and the fixed cost of a call.
  - Only decisions that a later pass can use depend on these rates (§ 6.8, step 3). A one-pass operation needs none.
  - `explain` reports the measured rates after a run.
- **Why.**
  - Production systems do not profile the hardware. DuckDB sets a memory limit and lets operators spill; Spark's adaptive execution re-plans at stage boundaries from runtime statistics. PostgreSQL's hand-set cost constants (`random_page_cost`) are the known anti-example.
  - Our own evidence: E3 (constants off 4–7.8× out of sample), the runner probe (a guessed storage kind).
  - A measured rate is right on any machine by construction: an old laptop, a slow disk, a cloud VM, a server.
- **Later, only with a measured need:** a cached profile, if the matrix shows that a first-pass decision loses too much on short runs.

### 6.8 The planner

- **Today.** Thresholds decide once. Estimates never compare two plans (`planner/mod.rs:392-451`). About 2,100 lines, much of it a time model that the review found wrong.
- **Change: three steps, in the order production systems use.**
  1. **Feasibility from declared bounds, machine-independent** (as Neo4j GDS estimates memory per algorithm, as a range). Holders declare bytes from the registry formulas and the statistics, each exact, an upper bound or spillable. If none fits, refuse with the smallest budget that fits.
  2. **The obvious choice.** In memory if it fits the budget; mapped data counts as in memory when the page cache can keep it (the memory the operating system could give it outside the budget is at least the store, or it already holds the store). Else streamed. The read mode is chosen per run (P1, E4, G1): direct only when the page cache can neither keep nor already holds the store (`cachestat`/`mincore`); buffered otherwise, because the page cache then serves repeated passes and repeated calls. The number of passes does not decide it: cold one-pass direct gains 1.05–1.08× at most on this NVMe (G1). macOS, Windows and refusing file systems stream buffered (runner probe). The free memory is a query of the operating system, not a probe. Frontier kernels read active lists, sparse or dense per level by bytes (FlashGraph, Graphene, GridGraph); a pass bound stays as a safety net.
  3. **Adaptation at pass boundaries** (as Spark AQE). With direct reads, later passes keep resident data up to the leftover budget, unless the measured rates show with margin that residency gains nothing (f* = max(0, 1 − C·B/S) = 0) (E2, G1). "Always fill" and "never" are forced baselines in the matrix; the f* rule stays only if it beats always-fill. A switch happens only at a pass boundary, never changes bits (D14), and goes into provenance (#295).
- **Default budget:** the smaller of a share of the memory the process may use (the cgroup or job limit if set, else physical memory) and the memory available at run start, minus a reserve; on Windows also at most the commit charge available. One ledger per process. Linux, macOS and Windows report these figures. The user may set it; nothing else is required.
- **What the budget guarantees** (ADR 0031): the engine's memory, not a host's; enforced on Linux under `MemoryMax`; measured on macOS and Windows.
- **Explain:** holders and bytes, the regime, the read mode, the resident share, counted bytes and passes, and after a run the measured rates. No predicted seconds.
- **Expert overrides:** off by default, shown by `explain`, added only for a measured case where the default is wrong.
- **Deleted:** the time model and its constants, the storage-kind guess.
- **Kept as research, only with measured benefit:** a cost model across many plans, a budget split by LP across holders (r11 T4), a robust pick among near-best plans (Wolf 2018). They enter only if the matrix shows that the three steps above lose time against the best measured plan.

### 6.9 The memory ledger and the executor

- **Today.** A lock-free ledger with 64 slots. No reclaimable kind. Settings are copied at `Plan::new`. `BlockCache` cannot resize.
- **Change.**
  - A reclaimable `MemoryKind` and a `shrink_to` hook.
  - Reserve at the start of a pass; allocate freely inside it.
  - On refusal, reclaimable holders shrink first, in an order set by the phase's re-read and write costs. Never evict clean data the phase re-reads.
  - The executor measures every pass and records the rates in the provenance and in `explain`.
  - Allocator policy and cgroup monitor (#167, #296).
- **Why.** Velox: reclaim changes time, not bits. The promise covers the engine's memory, with one ledger per process (ADR 0031).
- **Open.** The eviction rule rests on one relational paper.

### 6.10 Results, tiers and formats

- **Result model.**
  - Typed columns over a declared domain: nodes, pairs, levels, node-keyed rows and groups, or one row.
  - The run's facts attached; a per-operation version.
  - Graph or external ids only. Public ids are u64-capable; inside they stay u32 until m9-07.
  - The `.eg` freeze says whether 1.x readers meet u64 result ids.
- **Tiers.**
  - raw arrays, where they fit and repay;
  - the flat index, when the index exceeds the L3;
  - a resident share where f* > 0.

  All are chosen by counts, never timers.
- **`.eg`.**
  - Identity chain over batches (R1); stable edge ids (R3); no id reuse (R4); results name their inputs (R8). Text now, code with segments.
  - The statistics section.
- **`.egmap` freeze** (r4 § 2):
  - F1: skip unknown element codes; add u16, i32, i64 and f64.
  - F2: map order through `order.map`, `order.inverse` and `regions.first`, never by renumbering.
  - F3: source identity, omitted in summary maps.
  - F4: layers with sufficient statistics. F5: a second-level table.
  - F6: reserved `adjacency.dir` and `adjacency.weight`. F7: u32 for 1.x, stated. F8: two leaf levels.
  - F9–F14 as listed. F10 waits on the colour decision (§ 10).

### 6.11 Still open

- O1b in code.
- Leiden's schedule (Batch C).
- The lane rule (r8 E2) against r2's lane bits: freeze neither layout first.
- Build the flat index on the new array type (it meets 1 GiB at 67 M nodes at 16 B/node).

### 6.12 Scale: the path to 10^11 edges on a workstation

The owner's target: graphs of billions of nodes and hundreds of billions of edges on one workstation with 64–128 GB of RAM and 1–2 TB of disk. Today the product stops at 2^27 nodes; the largest real graph run is Friendster (65.6 M nodes, 1.8 G edges). The path, each step an issue:

| Step | Limit it removes | Status |
|---|---|---|
| segment lift (§ 6.5) | 2^27 nodes | measured (r8 E1, 2^29 nodes) |
| ingest with an external sort, bounded memory, scratch within about 1–2× the output (compressed sorted runs, as webgraph-rs), parallel decompression | building a `.eg` of 10^11 edges | not measured above Friendster |
| u32 node ids inside | 2^32 nodes (4.29 G) | today's design |
| u64 ids (m9-07) | beyond 2^32 nodes | planned |
| node state on disk (spill or 2-D blocks, r8 E3 decides) | node state larger than RAM: about 8 G nodes at 16 B/node in 128 GB (arithmetic) | open |

- **Disk** (arithmetic): our codec takes about 16 bits per arc on twitter-2010 (3.0 GB for 1.47 G arcs). 10^11 edges then need about 200 GB; 6·10^11 about 1.2 TB. Web graphs in crawl order compress much better; Batch C measures sk-2005.
- **RAM** (arithmetic): semi-external PageRank keeps about 12–16 B per node. Hyperlink 2012 (3.56 G nodes, 128 G arcs) then needs about 43–57 GB: it fits 64–128 GB. GBBS ran it in 1 TB of RAM.
- **Time** (extrapolation): a pass reads the whole file. 200 GB at 3–7 GB/s is 30–70 s per pass; PageRank with 20 passes takes 10–25 minutes.
- **Scratch disk binds first** (arithmetic): today's build writes 25–31 B per edge, about 2.5–3 TB at 10^11 edges, above a 1–2 TB disk; in-lists double the store. Hence ingest right after the segment lift, with a scratch requirement of about 1–2× the output.
- **What the path covers:** PageRank and WCC first. Frontier kernels, Leiden, triangles and the map have no route at 10^10 edges and more yet.
- **Hardest at this scale:** random-access kernels (BFS, Leiden) out of core; ingest; the map builder.

### 6.13 Simplification: existing code against the new design

Source lines per crate today (with in-file tests): ingest 17.7 k, format 11.0 k, kernels 12.5 k (edge map 6.2 k, planner 2.1 k, `run.rs` 1.0 k), core 7.6 k, community 6.9 k, CLI 5.1 k, io 3.9 k, map 3.1 k, py 2.6 k, query 2.5 k. Tools (bench 13.2 k, oracle 7.6 k) may stay rough. No line limits: each item below is judged by whether the code serves a needed feature in the simplest form.

| Item | Today | Target |
|---|---|---|
| Sources | six `Source` implementations | compressed (with read modes), raw, view; sealed |
| Per-node arrays | five types | one (§ 6.5) |
| Frontier loop | written four times | one primitive |
| Operation wiring | 8 files per operation | one registry entry (§ 6.3) |
| Planner | time model and constants | deleted (§ 6.8) |
| `BlockCache` | 800 lines, not wired | wire it where E2 shows a gain, else delete |
| Ingest ids | dictionary, minimal perfect hash, scratch files (about 5 k lines) | compare with a sort-based mapping, as production loaders use; keep the simpler one that meets the scale path |
| Leiden variants | async, deterministic, fast, out-of-core options | one schedule per use, after r3 E1 |
| `lab/` | prototypes beside production | frozen or deleted once production has the feature |
| Tests | many hand-written cases | oracle, metamorphic and property tests; mutation audit removes tests that check nothing |

**How cleanliness is kept.** The coordinator owns it. After every agent's pull request: no unused dependency (`cargo machete`), no unused public item, no duplicated helper, no leftover branch or scratch. The drift sweep runs every few hours; a simplification pass runs at the end of every milestone and asks of each module whether it can be smaller, with fewer types or variants, without losing a needed feature.

---

## 7. How a new algorithm is added

**Today** (example: triangles or label propagation):
1. Write the kernel (300–600 lines), repeating the frontier loop, the atomics and the error capture.
2. Add an `Operation` variant and arms in `run.rs`, `planner/cost.rs` (memory and time by hand), `planner/mod.rs` and `planner/document.rs`.
3. Add arms in `cli/src/run.rs`, `py/src/{graph,kernels}.rs` and the Python package. Write the docs by hand.
4. Tests: the kernel, the oracle, `tests/planner.rs`, the determinism grid, the bench specs.
5. In the community crate, steps 2–3 are impossible.

The 100–200-line tail was often never paid: SSSP, eigenvector, multi-BFS, Leiden, k-hop and views are not wired.

**After:**
1. Write the kernel on the primitives, at about GBBS length.
2. Write one registry entry: parameters, result schema, capability sheet, counted work, run.
3. Nothing else to wire. CLI options, the Python method, help, completions and JSON usage are derived. The planner reads the counted work.
4. The determinism grid, the monotone-estimate test and the matrix pick up the entry. The author adds the oracle relation and a certificate.
5. The operation lands as `experimental`; written criteria (CLAUDE.md § 6 gates) promote it to `stable`.

**Test of the design:** port PageRank and Leiden. CLI and Python list both with no per-operation code; the lines outside each kernel module are counted, as a record, not a limit.

---

## 8. Validation: what a default must pass

### 8.1 The matrix

| Axis | Values |
|---|---|
| Graph families | social/skewed (lj, orkut, twitter-sym, Friendster); web in crawl order (web-google, uk-2005, WDC 2012 host graph); road (roadNet-CA, europe-osm); bipartite (a real one, #130); citation/DAG (cit-Patents, an OpenAlex extract); natural weights (an OSM extract); Kronecker/R-MAT with swept skew; uniform random; lattice and path; many components, none giant |
| Sizes | tiny 10^3–10^5 edges; 10^6–10^7; 10^8; 10^9; above 2^27 nodes (path and uniform 2^29, graph500-30); above 2^32 after m9-07 |
| Budgets | from the smallest feasible budget to 2× the in-memory need: 1% steps for estimates; about 8 measured points that include both sides of every switch; plus 2, 4, 8, 16 GiB |
| Machine shapes | § 8.3 |

- Name the calibration subset before the run; validate on the rest (E3's lesson).
- A fixed constant (segment, block, window, grain) is accepted only where the result is flat across the matrix. Otherwise it comes from counts or from rates measured during the run.

### 8.2 What the matrix checks

There are no numeric targets. The matrix checks two guarantees and records comparisons.

- **Guarantees, in every cell:**
  - no OOM: every refusal names a smallest budget, and that budget then runs;
  - the same bits for deterministic operations, on every machine, budget and thread count;
  - estimates of memory monotone in the budget; a view never needs more than its parent.
- **Recorded, in every cell:** the chosen plan's time against the best measured alternative (regret), steps across budgets, and the gap to the best known implementation like for like. A large regret or a step is a finding with an issue, not a failed bar.

### 8.3 Where each machine shape comes from

| Shape | Source | Who |
|---|---|---|
| Laptop-like, 2–8 threads, 4–16 GiB | this host restricted: thread count, `CPUQuota`, `MemoryMax` | coordinator, any time |
| Slow drive | a lab rate limiter in the read path (the io controller is not delegated here), | coordinator; a real SATA SSD or HDD needs the owner (§ 10) |
| Second x86-64 machine | free GitHub-hosted Linux runners (about 4 vCPU, 16 GB, network disk; check the specs at use) | CI, scheduled, within the free quota |
| arm64 and macOS (16 KiB pages) | free macOS arm64 runners (about 3 vCPU, 7 GB); Linux arm64 runners where free for public repositories | CI |
| Windows | free Windows runners (about 4 vCPU, 16 GB) | CI |
| The owner's laptop | a run script | owner |
| Many cores, NUMA, several drives | rented servers | only with the owner's payment |

On runners, use counts, peaks, bits, refusals, in-job regret ratios and the rates each run measured. Do not use absolute times.

---

## 9. Releases

The owner's 0.1 stands: a file becomes a graph; kernels and community detection run inside a budget; the map opens in a browser; the CLI and Python install. New milestones replace M2–M8 for open work. M0 and M1 close as history. Issue files keep their names.

### 9.1 v0.1

Every piece of work is an issue in `plan/issues/`, ordered by milestone, priority and dependencies, and published to the board. Agents work on issues in parallel where their files do not overlap. Each milestone ends with the dogfood pass, a cleanup and simplification pass (§ 6.13), the official window and the report.

0. **F0 · Rework to the new design.** Existing code gets no exemption: it meets the target architecture before new features are built on it. One issue per item of § 6.13, each reworking, merging or deleting code, with the tests moved to the oracle and property style. F0 and F1 overlap where files do not.
1. **F1 · Foundations.**
   - engine crate and registry; result model; per-node array type with the segment lift;
   - sealed Source with read modes; stats section;
   - planner v2 (§ 6.8: declared memory, obvious choice, default budget); one ledger per process; CLI through the planner;
   - defects D-01 to D-25;
   - `.eg` text decisions (R1, R3, R4, R8, u64 outside; a logical identity; how results are stored); the freeze act is in F5;
   - the matrix harness.
2. **F2 · Engine on every machine.**
   - adaptation at pass boundaries; direct reads and residency (fill the leftover budget unless f* says otherwise); pass-count fixes; the C17 rule; BFS parents found in the traversal;
   - frontier kernels out of core by active-list reads; in-list and projection streams; streamed k-core;
   - allocator policy, monitor, thrash refusal;
   - no-OOM and determinism on the product sources; oracle certificates;
   - triangles and LCC;
   - every existing kernel exposed (SSSP, SCC in the CLI, eigenvector, multi-BFS), plus point queries and views in Python and the CLI;
   - the product ingest measured on Friendster;
   - an unfrozen pre-release of the engine, the CLI and Python (no map, no out-of-core Leiden; formats and names not frozen).
3. **F3 · Communities and hierarchy.** Leiden exposed; schedule chosen by E1; out-of-core Leiden; hierarchy and map hierarchy; quality gates on six families; m4-19.
4. **F4 · The map.** The `.egmap` freeze, selection-model spec, layout, tile builder (Hilbert sort, no edge passes), viewer core and experience, edges, honest-map captions, static and summary export, accessibility.
5. **F5 · Packages and launch.** Python 0.1 core, Arrow interop, CLI `map`/`open`, the `.eg` freeze, docs, benchmark report, showcase 1, release: the first frozen release. The wheels are built in F2 for the pre-release.

**Exit criteria of 0.1.** No numeric targets. 0.1 ships when:
- the guarantees of § 8.2 hold in every cell of the validation subset, on this host restricted and on the GitHub runners (Linux, macOS, Windows);
- the owner's 0.1 works end to end: a file becomes a graph; every 0.1 operation runs inside a budget, also on a graph of more than 2^27 nodes; communities run on Friendster under a budget smaller than in RAM; the map of a 10^9-edge graph is built under a budget and opens from a static URL;
- `pip install` works on Linux, macOS and Windows; CLI and Python list the same operations from one registry;
- the certificates catch r7 E3's wrong outputs; the paired-round gate runs on benchmark changes;
- every kernel has an official like-for-like comparison with the best known implementation, and every gap is recorded with its cause and an issue;
- F0 is closed and the last simplification pass found no unused or duplicated code.

**Cut from 0.1:**
- moved to 0.2: shortest paths, live mode, overlays and time slider, the widget (0.1 opens the map in the browser from Python), temporal windows, DuckDB/SQL, the subgraph bridge, showcases 2–3;
- later: the distance index, the paper, the NetworkX backend, centrality, the archival codec, BP ordering, the zstd fast path, GPU, the browser tier, MCP, the GQL bridge.

**Risks.**
1. Out-of-core deterministic Leiden. Escape hatch: option E, a seeded relabelled working copy (lab 1.28–1.43× under 8 and 4 GiB, FINDINGS § M1-02).
2. The three steps of planner v2 may show regret on the matrix. Then a cost model across plans is tried as a research track, and enters only with a measured gain.
3. The map remains the longest chain.

### 9.2 Graphalytics: track G beside 0.1

- **Where.** Starts when F1 closes; runs beside F3–F5; does not gate 0.1.
- **Why.** It is a breadth campaign: six algorithms × every dataset up to graph500-30. Its code is mostly F1–F2 work: the segment lift (2^30 nodes), #226 (the index passes 1 GiB at about 0.57 B nodes), in-list streams, LCC, CDLP, BFS/SSSP past RAM. Vendors use it as marketing and no audited results exist (r6 § 7). Its value to users is credibility.
- **Exit.** Every algorithm validated on every dataset by the official rules; SLA failures reported; published with #100's protocol.
- **Risks.** graph500-30 ingest (17 B edges) and scratch disk; CDLP's per-iteration pass; like-for-like comparison rows.

### 9.3 v0.2

- **Scope:**
  - shortest paths; the out-of-core query path; live mode, overlays and time slider;
  - the widget with the selection model; temporal windows with two clocks (r9 R5, R7);
  - DuckDB/SQL; the subgraph bridge;
  - tutorials for all ten stories; showcases 2–3;
  - community tools; annotate and session history (r10 W1–W3).
- **Exit:** each story runs from a notebook; ADR 0004's query-level test passes on the matrix; live mode meets the latency classes of r4 § 3.
- **Depends on** 0.1.
- **Risk:** the selection model must pass the desk test (r4 X7) first.

### 9.4 Later 0.x (the split of M9)

- **Scale:** u64 ids and the fully external regime (after r8 E3); server cartography and NUMA (rented); the WDC map.
- **Dynamic:** m9-11, then m9-04 in three parts (segments; result maintenance with carry-forward; research).
- **Interfaces:** browser tier with a single-thread fallback; Pyodide wheels; MCP; GQL bridge (u64 copy counted); NetworkX backend as a lazy subclass; desktop.
- **Analytics:** centrality (RRB in RAM, HyperBall streamed), statistical rigor, generators, MST, biconnectivity; partition-centric PageRank if P1 passes.
- **Project:** sustainability (unless moved earlier, § 10), domain integrations, the paper.

### 9.5 Research tracks (each may end "not worth it")

- I/O-aware deterministic Leiden (B or D)
- residency for frontier kernels
- a cost model across plans, only if the matrix shows regret of planner v2
- partition-centric PageRank with lane bits (with r8 E2)
- fully external PR/WCC
- differentially private map export
- cells end to end
- incremental Leiden and stable community ids

### 9.6 The algorithm catalog by release

The registry (§ 6.3) and the primitives (§ 6.4) exist to make this list cheap. Each entry
lands as `experimental` and becomes `stable` by the CLAUDE.md § 6 gates. Order within a
release follows how often users meet the gap (r2 T13, `r2-kernels/catalogs.md`).

| Release | Algorithms |
|---|---|
| Today (code) | PageRank and personalized PageRank, weak and strong components, k-core, degrees, BFS with hops and parents, k-hop, multi-source BFS, SSSP, eigenvector centrality, Leiden; 5 of these reach the CLI and Python |
| 0.1 | all of the above exposed through the registry; triangles and local clustering coefficient; label propagation (CDLP, also for Graphalytics); BFS parents found in the traversal; streamed k-core |
| 0.2 | point-to-point and k shortest paths; point queries and views at the query level |
| Later 0.x (Analytics) | closeness and harmonic (RRB in RAM, HyperBall streamed), betweenness by sampling (with a checked sampler, r2 T7), neighbourhood function, generators, MST, biconnectivity, colouring, matching, topological sort, cliques, diameter, link-prediction scores, max-flow |

Every row is a proposal for the plan rewrite. A family enters a release only with its
counted-work formulas, an oracle relation and a certificate.

---

## 10. Decisions that need the owner

| # | Decision | Why the owner | Recommendation |
|---|---|---|---|
| 1 | Rent 2- and 4-socket, many-core, multi-drive servers for about a day | payment | yes, once, after F2: the only way to validate NUMA, many cores and striping (r8 E5) |
| 2 | Run the matrix's run script on the owner's laptop | hardware | yes; script prepared in F1 |
| 3 | Attach a SATA SSD or USB HDD to this host for a session | hardware | yes if at hand: f* on a slow drive is predicted, never measured |
| 4 | Studies with people | people | after 0.1, as decided; one paired human-and-agent study (r10 E6) |
| 5 | Colour rule: five reused colours, or a hue per top-level region | taste; changes an approved rule | a hue family per top-level region, drawn from `regions.parent` (no format change); evidence labelled dated; preview first |
| 6 | Narrow two public claims and the wording of promise 2 | promises change only with evidence, an ADR and a prominent report | approve: "identical results across threads, platforms, memory budgets and storage tiers, in memory and out of core" |
| 7 | Branch protection on `main` | settings | on, requiring `ci-ok` and DCO |
| 8 | RAPL and `perf_event_paranoid` | sudo | only if energy numbers are wanted; otherwise CPU-s and GiB·s |
| 9 | Second release-rights holder before 0.1 (D-20) | governance, people | amend GOVERNANCE to "after 0.1" and keep searching |
| 10 | Legal opinions | professional advice | advisable before release, not a gate |
| 11 | Delete stale branches `lab-m1-04-det-leiden-scaling`, `lab-m1-05-hierarchy-shaping` | permission denied to the agent | delete |
| 12 | Remaining missing papers | access | only those marked as blocking; none blocks 0.1 |
| 13 | Graphalytics placement | goal | confirm "beside 0.1" |

---

## 11. What stays uncertain

1. Read mode: the per-run rule rests on two graph families, one NVMe and drives emulated by rate only. Real slow drives (latency, seeks), macOS and Windows drives, refusing file systems and a page cache shared with other programs are unmeasured.
2. Residency: f* holds on three graphs and five machine shapes, for PageRank and components; O1b is open; which records a frontier kernel should keep resident is unmeasured.
3. Planner v2: its three steps have no measured regret yet; the matrix of F1 measures it.
4. Deterministic Leiden: where the 2.4–3.0× goes is unknown; option B has no source; road and web quality is unmeasured (48% of roadNet-CA's edges already decide together).
5. Eviction order: one relational paper.
6. Fully external: open between two forms; the spill's only measurement is from 2002; the lane rule may change D14's bits once.
7. Scale: the lift is measured on two synthetic graphs; Windows and wasm32 untested; Software Heritage's sizes are secondary.
8. NUMA and many cores: papers only.
9. Frontier numbers (Toggle Tree, FastCC, the partition-centric gain, RRB) are leads for lab arms, not targets.
10. Competitors: code facts hold at the commits read. Speed comparisons beyond orkut, and Icebug, NeuG and Kùzu, are not publishable.
11. Maps and users: no study at our scale; the colour evidence is dated; agent sessions are not usability evidence.
12. Generality: G1 covered web, road, Kronecker and forest graphs and emulated drives and core counts on one host; another machine, NUMA, arm64 at scale and the time model's three graph statistics (entries per node, id locality, levels) are not validated.
13. Effort: the ROADMAP's 16–21 months for one engineer is not re-estimated here.
