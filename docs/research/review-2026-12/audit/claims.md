# Audit: claims and their evidence

Area `a0-audit`, review of 2026-12. Repository at `3ca779a7` (origin/main, 2026-11-27).
This file takes the claims of `README.md`, `docs/DESIGN.md` and the ADRs and sets each
against its evidence: a result file under `bench/results/`, a section of
`docs/FINDINGS.md`, a test, the code, or a run made here.

Marks: **[V]** checked at its source in this pass (the row of the result file was
recomputed, or the line was read); **[M]** run here (commands in `cliffs.md`, appendix);
**[S]** the source is named but its number was not recomputed in this pass;
**no evidence** — nothing names a source.

Status words: **supported**; **partly** (say which part); **contradicted** (by what);
**stale** (true once, not now); **lab only** (measured on a lab prototype, not on the
product); **no evidence**; **not checked** (left for a later pass).

Coverage of this pass. Every claim of README and of DESIGN § 2 and § 6 is checked. For the
decision table (DESIGN § 4) and the ADRs, the headline number of each decision and every
"what would change our mind" trigger are checked; the other evidence lines of the ADRs are
marked "not checked" in section 6. FINDINGS.md is used as a source, not audited line by line.

## 1. The findings that matter most

1. **Promise 2's out-of-core claim is a lab claim; the product is 1.35–1.47×.** DESIGN § 2
   says an iterative kernel out of core is "close to its in-RAM cost", with lab numbers
   (3.6 s/iteration under 2 GB, raw-format streaming reader, 32 threads). The product's
   official run of 2026-11-27 (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`,
   PageRank f32, 10 iterations, 16 threads) gives kernel ratios to the heap of 1.351× at
   8 GiB, 1.443× at 4 GiB and 1.471× at 2 GiB, and reads 123.4 GB at 2 GiB against 10.6 GB in
   the heap. DESIGN § 6 "Where each target stands" still cites only #118's mapped 1.35× and
   the lab's 1.08×, and says "the gap is a streaming reader … #46": the streaming reader now
   exists and is the 1.47×. **Stale.** [V]
2. **ADR 0011's trigger is met by an official number and not acted on.** ADR 0011 changes
   its mind if "#46 shows Friendster PageRank under 2 GB beyond 1.35× of in-RAM". The
   official product run above is 1.471× at 2 GiB. #46 is open, so one can argue the trigger
   waits for #46's own run; but no document records the 1.47× as a reading of the trigger. [V]
3. **"Never run out of memory … plans first and stays inside it, or says exactly why it
   cannot" (README, DESIGN § 2) has two counterexamples.** (a) The CLI does not plan: it
   runs every operation on the mapped compressed lists with no refusal before work
   (`crates/everygraph-cli/src/run.rs:370-383`). (b) In Python, the default
   `pagerank()` on a multigraph with more than 2^27 entries gets a plan that says "fits",
   then fails, and the error names the wrong cause (C2 in `cliffs.md`, defect D-01). Neither
   is an out-of-memory kill: the promise of no OOM holds in both; the "plans first … says
   exactly why" part does not. [V, M]
4. **ADR 0029's decision is not reachable in the product.** ADR 0029 decides per-phase
   `MADV_RANDOM` for random-access phases and keeps the `BlockCache` for where it reads
   fewer bytes. In the product, the planner's `advice` gives `Random` only for a random
   phase, and "every kernel of this crate scans, so only the first, the second and the last
   case occur" (`crates/everygraph-kernels/src/planner/cost.rs:478-494`); Leiden and the
   layout, the random-access users, are not wired to the planner; the `BlockCache` has no
   product caller. The ADR's status "accepted" does not say the decision is unexercised. [V]
5. **Capabilities listed as working that users cannot reach.** README "What works today"
   lists SSSP, Leiden, point queries and filtered views under "Crates". That is accurate
   for the crates, and README says Leiden is "a library". SSSP, eigenvector, multi-source
   BFS, point queries and views are library-only too, and README does not say so. [V]
6. **The benchmark rows label a cold run "warm".** The semi-external rows say
   `cache.mode = "warm"` while the command evicts the data part first and the spec says
   "the first pass is cold" (`bench/specs/semi-external.toml:8`). Defect D-05. [V]
7. **Reference comparisons mix measurement levels.** In
   `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl` (orkut, PageRank f64, 16
   threads, medians of 6): Everygraph 0.505 s (heap), GAP 0.456 s (heap; `kDamp` and `1/n` in
   f32), GBBS 0.502 s (memory-mapped binary graph), NetworKit 2.736 s ("in-process call from
   Python"). The handoff's numbers match. The rows' conditions do not state the iteration
   count or the stopping rule; the handoff says "20 iterations", which this pass did not find
   in the rows. [V]

8. **Documents that contradict the plan or themselves** (details in `issues.md` § 2):
   GOVERNANCE.md makes a second release-rights holder a condition of 0.1 while #115 is
   after 0.1 (D-20); ADR 0014 says budgets are "not measured for any kernel" and cites a
   budget test, and describes a wasm comparison "not by a hash" that CI does by hash
   (D-12); ADR 0029 is "accepted" against its own table (D-21); `bench/results/README.md`
   says no official budgeted product run exists (D-08).

## 2. README.md

| # | Claim (short) | Where | Evidence | Status | Note |
|---|---|---|---|---|---|
| R1 | "Nothing is released, and no package is published yet." | :17 | STATE.md: names reserved as 0.0.0 placeholders | partly | A 0.0.0 placeholder **is** published on PyPI, crates.io and npm (STATE.md "Measurement queue"). "No package is published" is literally false; "no release" is true. [V] |
| R2 | "One engine to ingest, analyze, query and map … from thousands of edges to billions" | :9-10, :22-23 | — | aim | Query and map are not built for users (no Python/CLI queries; no layout, tiles, viewer). README says so in "What is not solved yet". [V] |
| R3 | Promise 1: "Before anything long runs, the engine says what it read, what it will do and what that costs." | :28-29 | Python `dry_run`/`explain`; CLI `ingest` preflight | partly | Python plans and shows the plan [M]; CLI `run` has no plan (#247). [V] |
| R4 | Promise 2: "plans first and stays inside it, or says exactly why it cannot" | :30-31 | planner; no-OOM suite #53 | partly | See § 1 item 3: CLI does not plan; C2 fails after a "fits" plan. No OOM observed in either case. [V, M] |
| R5 | Promise 3: map with exact numbers; "same input gives the same result at any number of threads"; map is one static file | :32-34 | determinism suite (#54); `.egmap` format | partly | Determinism: supported for the whole-graph kernels and Leiden by the grid (`crates/everygraph-determinism`). Map: not built. [V] |
| R6 | "What works today — Crates: … PageRank, BFS, SSSP, weak and strong components, core numbers and degrees, and the planner …; Leiden … as a library; point queries and filtered views; the .egmap map file format." | :40-45 | code | supported for the crates | SSSP, point queries, views are also library-only; not said. [V] |
| R7 | "Command line: ingest, run (pagerank, components, kcore, degrees, bfs), info, export, verify and compact." | :46-47 | `crates/everygraph-cli` | partly | `run pagerank`/`kcore` on a directed graph and `bfs --direction in|both` are refused with a false reason (C27). `components --strong` is not offered. [V] |
| R8 | "Python: eg.read, eg.open, and PageRank, components, core numbers, degrees and BFS … results as Arrow tables." | :48-49 | `python/everygraph/_graph.py` | supported | `Table.to_arrow()` needs `pyarrow`, which is not a dependency (`pyproject.toml`). [V, M] |
| R9 | Quickstart Python line prints the top 5 PageRank of ego-Facebook | :95-97 | run here | supported | Ran under `MemoryMax=8G`: 4,039 nodes, 88,234 edges, top node 3437 (0.00757). [M] |
| R10 | "Beyond RAM: … The streaming source for kernels on a graph larger than the budget is not finished (#46), and no official run of the product covers that case." | :58-60 | `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` | **stale** | An official product run of the streamed regime on Friendster at 8, 4 and 2 GiB exists (official, idle gate, 2026-11-27). [V] |
| R11 | "the product's graph build and several kernels are slower than the lab prototypes and the best tools" | :61-62 | edge-map and references result files | supported | PageRank raw 1.09–1.10× the lab; f64 PageRank 0.505 s vs GAP 0.456 s on orkut at 16 threads. [V] |
| R12 | "The headline, 1.8 B edges to a map on a 16 GB laptop, has not been run end to end." | :63 | tracer result file | supported | The tracer's `fit16` viewer chain row is `failed`. [V] |
| R13 | "MSRV: Rust 1.100" | :14, :75 | `Cargo.toml:16` `rust-version = "1.100"` | supported | CI's MSRV job not checked here. [V] |
| R14 | "No telemetry." | :131 | code | supported by search | No network client in product crates; `ureq` is in `everygraph-bench` only (dataset fetch). [V grep] |
| R15 | "no feature will be held back for a paid edition" | :129 | — | a commitment, not a fact | — |

## 3. DESIGN.md § 2 (the promises) and § 6 (success criteria)

| # | Claim | Evidence | Status | Note |
|---|---|---|---|---|
| P1 | "about 100 M edges/s while what the ingest writes fits"; lj 0.386 s, orkut 0.781 s (median of 6) | `bench/results/headline/20261125T101402Z-79634d76b95b.jsonl` (medians of 3: lj 0.375 s, orkut 0.763 s, 32 threads, official) and `…104322Z…` | lab only, supported for the lab | Measured on the **lab prototype** writing raw arrays without `fsync` (DESIGN says so). The product's build pipeline has no official Friendster time (#240). [V for the 3-run medians; the 6-run pooled medians not re-derived] |
| P1b | Friendster 29.06 s at 32 GB, 36.97 s at 8 GB, back to back | `bench/results/headline/20261125T114658Z-0ffe756ac9ac.jsonl`: medians 29.059 s and 36.974 s | supported (lab) | The earlier file `…101402Z…` has 38.56 s at 8 GB; the claim uses the later run, which DESIGN names. [V] |
| P2 | "Out of core, a kernel costs about one sequential read of the graph per pass … close to their in-RAM cost" | lab numbers (FINDINGS § B1, § M1-13) | **lab only; contradicted for the product** | Product, official: 1.35–1.47× and 6.5–11.6× the bytes of the heap run (§ 1 item 1). [V] |
| P2b | components "3.6 s out of core, measured on raw arrays only" | FINDINGS (lab) | lab only [S] | Product `wcc-stream` at 8 GiB: kernel 1.01 s vs 0.48 s in the heap (2.1×, best of 3 in one process); about 6.9 GB read per run (C17). [V] |
| P3 | "bit-identical across runs and thread counts" (map) | — | not built | Kernels and Leiden: supported by the determinism grid. [V] |
| S1 | "1 M-edge CSV → first map, laptop < 10 s" | — | no evidence | No map pipeline. |
| S2 | "Friendster ingest, 8 GB budget < 60 s" | lab 36.97 s + encode 3.41 s + write 4.77 s = 45.2 s "by addition" (DESIGN § 6) | lab only; product not measured | The addition is labelled as such. The product build's time is #240's. [V] |
| S3 | "Friendster PageRank under a 2 GB limit within 1.35× of in-RAM" | product official 1.471× | **contradicted (missed)** | The target is unchanged in DESIGN; the miss is not recorded there (§ 1 item 1). [V] |
| S4 | "Friendster communities under 16 GiB: no OOM; quality mode within 1% of the better of NetworKit PLM and GVE-Leiden" | lab one iteration, 1.17× (`bench/results/ooc-leiden/…`) | lab only; quality mode not measured | DESIGN says so. [S] |
| S5 | "Same graph at 4 and 32 threads: identical partition, layout and map file" | determinism grid (Leiden at 1, 2, 3, 8, 32 threads) | partly | Partition: supported on the grid's graphs; layout and map: not built. [V] |
| S6 | "Leiden quality within 1% of the best reference on 6 graph families" | 2 social graphs (lj −0.6%) | partly | Four families missing (#24, #61). [S] |
| S7 | "Map of a 1 B-edge graph from a static URL: first view < 250 KB; 60 fps" | tracer row: first view 163,184 B, 18 requests | lab only | Lab viewer on the RTX 4090; fps capped by vsync; integrated GPUs not measured (DESIGN says so). [V] |
| S8 | "Any budgeted run: never OOM-killed" | no-OOM suite #53 (`crates/everygraph-memtest`) | partly | The suite exists; C2 shows a planned run that fails (not an OOM). The CLI is not budget-planned. [V, M] |

## 4. DESIGN.md § 2 "What we can claim"

| # | Claim | Status | Note |
|---|---|---|---|
| W1 | identical results across thread count, memory budget, execution regime and view representation | partly | Threads, chunking, four sources, view mask vs materialized: tested (`crates/everygraph-determinism`; `tests/planner.rs`). "Memory budget": tested on small graphs (`community/tests/leiden.rs:816`), not across threads under a tight budget (m4-19, #316). "Any platform" (D14): native vs wasm32 and aarch64 by full hash is "left" (ADR 0014 "Tests that hold it"). [V] |
| W2 | a deterministic, budgeted text → CSR build | supported | `crates/everygraph-ingest/src/build/mod.rs:31-35` sorts after every budget-dependent boundary; tested. [V code; tests by name] |
| W3 | a map of a 1.8 B-edge graph on one machine, under a budget | aim | DESIGN marks it "not yet demonstrated". [V] |
| W4 | one seeded permutation for storage, layout and visiting order | not built | No permutation of storage by the hierarchy exists in the product (`compact --order` is #179, open). [V] |
| W5 | "a planned, typed refusal before work starts" | partly | Python: yes. CLI: no. C2, C14 (SCC) and C19 (Leiden) refuse or fail mid-run. [V] |

## 5. DESIGN.md § 4, the decision table: headline evidence and triggers

| D | Headline evidence (short) | Checked against | Status | Trigger ("what would change our mind") |
|---|---|---|---|---|
| D1 | lab kernels 4.4–19× faster than NetworKit on orkut | FINDINGS [S]; product: 0.505 vs 2.736 s f64 PageRank (5.4×), different levels | lab only [S]; product ratio [V] | — |
| D2 | arrays segmentable, "≤ 2 GiB chunks" | `MAX_ALLOCATION_BYTES = 1 GiB` (`seg_vec.rs:18`) | partly | Text says 2 GiB, code uses 1 GiB (the code comment explains the margin). Not segmented in practice: kernels take one segment (C1, C2), community `Column` is one allocation (#261), the projection is one `Vec<u8>` (C8). Trigger (>5% overhead from segmentation on orkut) not measured with 1 GiB segments. [V] |
| D3 | u64 targets +71–87% on PageRank | FINDINGS [S] | not checked | The ids are u32; the practical limit is 2^27 nodes (C1), not 2^32. [V, M] |
| D4 | compressed ÷ raw PageRank 0.73–0.97 at 16 threads (#118) | edge-map official 2026-11-27: pr32 compressed 0.369 s vs raw 0.405 s (0.91) on orkut, 16 threads | supported for PageRank | **Trigger fired, exploratory only**: point queries 2.1–2.5× slower compressed (PR #307, loaded machine) vs the 1.5× threshold. The idle run (#337) is not done. Also k-core: planner-kernels rows give mapped compressed 0.722 s vs raw copy 0.459 s at 16 threads (1.57×) on orkut, and the planner never builds the raw tier for k-core: k-core is not in the ADR's list (PageRank, Leiden, point queries), so this does not trigger it, but it is the same question. [V] |
| D5 | BV 5.0–21.9× slower decode | FINDINGS [S] | not checked | — |
| D6 | transpose 12.3 s on twitter-2010 (lab, shared machine) | FINDINGS [S] | lab only | Product transpose time: `bench/results/transpose/` exists; not checked here. Trigger: ≤ 15 s at 16 threads (#240). |
| D7 | crash safety at every write step (argued) and `kill -9` | tests named in ADR 0007 [S] | supported by tests, "argued, not measured on hardware" (DESIGN says so) | — |
| D8 | dictionary official run (`bench/results/id-dictionary/`) | [S] | not checked | — |
| D9 | edge-id indirection 1.7–2.1× slower weighted PageRank | shared machine [S] | exploratory | Product: no real weight column reaches a kernel from the CLI or Python. [V] |
| D10 | mask vs materialize | ADR status "open — needs experiment" | open | Consistent. |
| D11 | "Friendster PageRank f32 within ~10% under 8 GB and 2 GB limits (idle, 32 threads)" | lab; product 1.35–1.47× | **lab only; contradicted for the product** | See § 1 items 1–2. The `BlockCache` text ("is built") is true for the crate, not for the product path (§ 1 item 4). |
| D12 | PageRank 1.09–1.10× the lab, WCC 1.05×, BFS 0.93× (orkut, raw, 16 threads) | `bench/results/edge-map/20261127T062155Z-3b3befb5cf63.jsonl`: pr32 0.4048/0.3672 = 1.10; pr64 0.4619/0.4248 = 1.09; wcc 0.0126/0.0121 = 1.04; bfs 0.0182/0.0196 = 0.93 | supported | Trigger: >5% overhead not removable. 9–10% on PageRank is above 5%; #240 owns it. Not stated as a trigger reading anywhere. [V] |
| D13 | no gain 16 → 32 threads for PageRank, components, BFS, k-core on orkut | headline `kernels-orkut` rows: pr32 0.371 → 0.385 s, wcc 0.0134 → 0.0145, bfs 0.0214 → 0.0222 (lab CSR) | supported (lab) | The planner caps threads at physical cores (`machine.cores`) for every kernel; there is no per-kernel thread choice in the product. [V] |
| D14 | deterministic by default; price none measured against `fast` on lj and orkut | determinism suite; ADR 0014 | partly | **Trigger 2 is half met**: deterministic Leiden 3.02× (lj) and 2.43× (orkut) of async at 16 threads (lab, `lab/b2-leiden/results/summary.txt`); the trigger needs lj, orkut **and Friendster** above 2×, and Friendster was not run. The sub-round rule of #18 is 0.59–0.73× the first rule (exploratory), so the current ratio is not measured. #18 is closed. [V text; S numbers] |
| D15 | id order costs 2.0–2.1 modularity points; block order 1.38–1.63× time | FINDINGS [S] | not checked | "2 social graphs" stated. |
| D16 | Friendster shaping under 16G in 499–506 s, anonymous peak 10.0 GiB | `bench/results/hierarchy-shaping/20261126T035728Z-157b423f2463.jsonl`: median 502.7 s, anon 9.99 GiB, 2 reps, **one marked disturbed** | supported, with a caveat | The disturbed repetition is not mentioned. [V] |
| D17 | layout 3.3 s for 4 M nodes (shared machine) | FINDINGS [S] | exploratory, lab | Layout not built (#67). |
| D18 | Friendster tracer first view 163,184 B / 18 requests | tracer row `viewer/chain=unl` | supported (lab) | The `fit16` chain failed (the 16 GiB headline). [V] |
| D19 | wheel size 525 KB "estimate"; per-call 28–40 ns | — / shared machine | estimate (stated) | — |
| D20 | NetworkX backend timing | shared machine [S] | exploratory | #176 decides. |
| D21 | bidirectional BFS 0.13–0.16 ms p50 (#118) | FINDINGS § M1-13 [S] | lab only | Product has no bidirectional BFS (#91). Trigger (>5× slower on the default format) "not triggered" with 2.5–4.2× for neighbours, single thread. [V text] |
| D22 | lj in ~3 s in Chromium | shared machine [S] | lab only | `everygraph-wasm` is empty. [V] |
| D23–D25 | licence, visual system, user-facing choices | — | decisions | — |

ADR 0026 (promise 1): status "partly validated", and says so for the product pipeline. Its
trigger on the product ("lj or orkut below about 80 M edges/s on the product's pipeline
including its encoding") has no official product measurement. The C1 run here ingested
134,217,729 edges in 5.4 s in Python (about 25 M edges/s on a path graph, loaded machine,
exploratory, not comparable with lj/orkut). [M]

ADR 0028 (pairs and events): the product reads events only as pair multiplicity for
PageRank (`run::edge_weights`), and that path has the C2 defect. [V, M]

ADR 0029 (random access): see § 1 item 4. Its first trigger refers to "the official
`mmap-hints` run of the milestone window"; no such file is under `bench/results/` (the
directories are listed in section 7). [V `ls`]

## 6. Not checked in this pass

The evidence lines of ADRs 0000, 0001, 0003, 0005, 0007, 0008, 0013, 0015, 0017, 0019,
0020, 0022 beyond their headline numbers; FINDINGS.md section by section; the result files
`block-cache`, `codec`, `components-kcore`, `id-dictionary`, `io`, `ooc-leiden`, `scc`,
`segvec`, `text-reader`, `transpose` beyond what is cited above. A second pass should
recompute each of those against its claim, with the script of section 7.

## 7. Method

- Result files were summarized by one script (per case: number of rows, `status`, the
  `disturbance.disturbed` flag, the median of the primary metric, wall time and anonymous
  peak; the semi-external file also by maxima, cgroup peak, bytes read and refaults). The
  script is in the area's scratch directory; it reads only the JSONL rows.
- `bench/results/` holds: block-cache, codec, components-kcore, edge-map, headline,
  hierarchy-shaping, id-dictionary, io, ooc-leiden, references, scc, segvec,
  semi-external, text-reader, tracer, transpose. [V `ls`]
- The handoff's baseline table (`$EVERYGRAPH_LIBRARY/review-2026-12/handoff-2026-11-30.md`)
  matches the semi-external file to the last digit: kernel medians 34.669, 46.823,
  50.041, 50.999 s; wall 43.270, 48.575, 51.361, 52.310 s; RSS 11.619, 1.582, 1.581,
  1.582 GiB; read 10.600, 68.680, 111.691, 123.418 GB. The maxima are within 1% of the
  medians. Its caveats are confirmed: `cache.mode` is wrong (D-05); RSS is not the cgroup
  (the cgroup peak equals the limit in every row, page cache included). [V]
