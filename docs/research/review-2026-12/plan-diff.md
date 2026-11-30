# Review of 2026-12: plan diff

The proposed fate of every open issue (137 at `0561d39a`), the new issues, and the ADRs and documents to change. Starting map: `audit/issues.md`. Proposals only, until the owner approves REPORT.md.

**Milestones after approval:**
- F1 Foundations, F2 Engine on every machine, F3 Communities and hierarchy, F4 The map, F5 Packages and launch;
- G, the Graphalytics track;
- v0.2;
- the later threads L-Scale, L-Dynamic, L-Interfaces, L-Analytics, L-Project;
- Research.

M0 stays closed. M1 closes as history once its FINDINGS sections exist. Issue files keep their names; only the `milestone:` changes (CLAUDE.md § 2). Fates: keep, rewrite, merge into N, split, move, drop, close.

## 1. Open issues

### M1

| # | File | Fate | Change |
|---|---|---|---|
| 14 | m1-00-epic | rewrite, then close | write the 7 missing FINDINGS sections (m1-04, -06, -07, -09, -12, -14, -15); move its children; close |
| 22 | m1-08-memory-bandwidth | move to Research | r2 P0 (roofline) first, then P1 (partition-centric, lane bits, with r8 E2); keep ADR 0013's idle curve |
| 24 | m1-10-graph-families | rewrite, move to F1 | the dataset side of the validation matrix: fetch uk-2005, europe-osm, sx-stackoverflow, WDC host graph, an OSM extract; product runs |
| 25 | m1-11-real-inputs | merge into f2-06-ingest-product | product measurement of hex/string ids, Parquet and gz at scale |
| 173 | m1-16-codec-0124 | move to Research | after 0.1; fix the MSRV text |
| 174 | m1-17-chunked-hub-records | keep, F1 | re-run the m3-27 counters on main; compare with hub residency (r5 T5); gates the `.eg` freeze |
| 176 | m1-19-networkx-dispatch | rewrite, move to L-Interfaces | measure a script with one unimplemented call; prototype a lazy `nx.Graph` subclass (r12 T1) |
| 186 | m1-21-drive-state | merge into f1-06-machine-profile | the drive state goes in the profile's fingerprint; drop the fixed dates |

### M2

| # | File | Fate | Change |
|---|---|---|---|
| 27 | m2-00-epic | close | replaced by the F1 and F2 epics |
| 33 | m2-06-parquet-reader | keep, F2 | add bounded input and a validation pass (r7 T6) |
| 40 | m2-13-preflight-resume | rewrite, F2 | say the preflight is built; scope = resume of ingest (UX contract) |
| 41 | m2-14-verify | split | Friendster verify time → F2 (short); D-19 → f1-10-defects; add r7's damage rules |
| 42 | m2-15-webgraph-feature | move to L-Scale | needed for SWH/WDC import; drop the LLP box |
| 165 | m2-17-zstd-fast-path | move to L-Analytics (ingest) | P2 |
| 166 | m2-18-portability-lint | rewrite, F1 | workspace lints instead of per-crate copies (r11 A7); cover ingest and io |
| 167 | m2-19-allocator-policy | keep, F2 (P0) | owns the headroom rule and the monitor experiment (takes #264's headroom items) |
| 168 | m2-20-archival-codec | move to Research | carries m2-03's web-graph bound |
| 179 | m2-24-bp-ordering | rewrite, move to L-Analytics | correct the "3.7×" (r5 T13); add the packing factor and BFS order (r5 T9, T14) |
| 180 | m2-25-id-mapping-staged | close | target met (#34); a speed-up, if wanted, goes to f2-06 |
| 190 | m2-29-fault-injection-io | keep, F2 | add lost synced writes, pending-write pairs, a lost header write (r5 T17, r7 § 4.5) |
| 191 | m2-30-fuzz-ci | rewrite, F2 | hang bound by a work counter; release-build replay; corpora under Miri nightly; fix the false "Why" |
| 200 | m2-31-cleanup-audit | merge into f1-12-close | with D-04 and the dead-code list |
| 226 | m2-32-large-sections | rewrite, move to G | the 1 GiB rule (D-22); the index layout is decided in the `.eg` freeze text |
| 238 | m2-33-signed-integer-ids | keep, F1 | before the `.eg` freeze |
| 273 | m2-36-format-freeze | rewrite, F1 | add R1, R3, R4, R8, the stats section, u64 result columns, m2-32's layout decision; depends on m2-33, m3-29, f1-05; m8-08 depends on it |
| 282 | m2-37-columns-by-position | keep, F5 | small |

### M3

| # | File | Fate | Change |
|---|---|---|---|
| 43 | m3-00-epic | close | replaced; record the missed GAP bar (official 1.1–5.4×) |
| 46 | m3-03-semi-external | split, then close | close the built source with misses recorded (D-08) and the tick corrected (D-07); direct reads and residency → f2-01; in-lists and projection → f2-02; SemiCore* → f2-03; bound pruning → #92; drop io_uring |
| 51 | m3-08-triangles | keep, F2 | on the intersection primitive; permute ids in tests (r5 T10); serves LCC for G |
| 52 | m3-09-centrality | rewrite, move to L-Analytics | RRB as the in-RAM default (r2 T17); HyperBall streamed; correct the KADABRA facts (T16) |
| 53 | m3-10-no-oom-ci | rewrite, F2 | test the product sources (D-09); one issue per D-02 finding; repeatable search; planner monotone oracle |
| 54 | m3-11-determinism-ci | keep, F2 | SCC in the grid; streamed hub probe at two budgets; grid driven by the registry |
| 55 | m3-12-perf-tracking | rewrite, F2 | paired-round gate with three verdicts (r7 E5); takes #265; weekly runs → GitHub scheduled or the coordinator's window |
| 130 | m3-13-dataset-gaps | merge into #24 | matrix datasets |
| 142 | m3-14-harness-warmup-timeout | close | done by PR #299 |
| 169 | m3-15-segment-size | merge into f1-03-node-array | its measurement is r8 E1; close with that file |
| 192 | m3-16-metamorphic-oracle | rewrite, F2 | certificates (r7 E3); zero weights in the oracle; a PageRank sink test; measure by seeded bugs; correct the Gamera claim (r7 T8) |
| 230 | m3-21-flaky-heap-test | keep, F2 | add the two flaky tests in the coordinator log |
| 240 | m3-22-performance-pass | split | kernel gaps → f2-04, f2-05; build gaps → f2-06; planner calibration → superseded by f1-06/f1-07; the block-cache gate → ADR 0029 amendment |
| 255 | m3-23-milestone-close | merge into f1-12-close and f2-99-close | |
| 264 | m3-25-memory-headroom | merge into #167 and f1-06 | headroom → #167; non-Linux probe → f1-06; true advice → f1-07 |
| 265 | m3-26-benchmark-validity | merge into #55 | leftovers: `-march=native`, order sensitivity, a held-out graph |
| 286 | m3-33-harness-iteration-level | keep, F2 | |
| 290 | m3-28-ingest-first-pass | keep, F2 | |
| 295 | m3-29-plan-in-provenance | keep, F1 | with the result model (f1-02); adaptations recorded |
| 296 | m3-30-thrashing-refusal | rewrite, F2 | depends on #167; adds the switch to direct streams at a pass boundary |
| 297 | m3-31-storage-probe | merge into f1-06 | |
| 298 | m3-32-kernel-memory-bounds | keep, F2 | SCC's bound; bounds enter the registry's counted work |
| 332 | m3-34-test-compile-weight | keep, F1 | the CI is above its 15-minute budget |
| 334 | m3-36-harness-oom-retries | close | after the run-history count |

### M4

| # | File | Fate | Change |
|---|---|---|---|
| 56 | m4-00-epic | close | replaced by the F3 epic |
| 60 | m4-04-ooc-leiden | rewrite, F3 (risk high) | depend on the built stream and f3-02 (the schedule), not on #46 as a whole; option E as the escape hatch; take m1-14's out-of-core arm |
| 61 | m4-05-quality-gates | rewrite, F3 | well-connectedness, description length per level, element-centric similarity, seed intervals (r3 T9, T12, T17); a product Leiden row |
| 62 | m4-06-hierarchy-artifact | close | done; unblocks #63, #279, #280, #281, #302 |
| 63 | m4-07-map-hierarchy | keep, F3 | hard child bound and a hub-heavy test graph (Jonker 2017) |
| 64 | m4-08-community-tools | move to v0.2 | |
| 65 | m4-09-label-propagation | rewrite, move to G | CDLP for Graphalytics only; not a map preview (r3 T20); fix the false "already runs" text |
| 181 | m4-10-per-region-jobs | keep, F3 | |
| 182 | m4-11-labelled-binning | keep, F3 | |
| 259 | m4-12-performance-pass | rewrite, F3 | phase profile; member-order vs bucket A/B (D-06); takes m4-03's targets |
| 260 | m4-13-relative-tolerance | keep, F3 | on the matrix families; correct the old Q values |
| 261 | m4-14-segmented-quotient | merge into f1-03-node-array | |
| 279 | m4-16-community-summary-stats | move to F4 | map labels |
| 280 | m4-17-friendster-hierarchy | keep, F3 | |
| 302 | m4-18-weighted-hierarchy | keep, F3 | |
| 316 | m4-19-leiden-thread-budget | keep, F3 | two-phase tables (r3 T13) |

### M5

| # | File | Fate | Change |
|---|---|---|---|
| 66 | m5-00-epic | close | replaced by the F4 epic |
| 67 | m5-01-layout | keep, F4 | hot set resident by budget (r4 § 1.3) |
| 69 | m5-03-tile-builder | rewrite, F4 | no edge pass; one Hilbert sort, per-zoom streams; parallel writer; dense validator (F13, F14) |
| 70 | m5-04-search-index | keep, F4 | |
| 71 | m5-05-viewer-core | keep, F4 | `webglcontextlost`; GPU caches sized to the device |
| 72 | m5-06-viewer-ux | rewrite, F4 | colour by result via layers (F4); W1, W6, W7; the colour decision (§ 10) |
| 73 | m5-07-edge-strategy | keep, F4 | |
| 74 | m5-08-live-mode | move to v0.2 | |
| 75 | m5-09-static-export | keep, F4 | |
| 76 | m5-10-jupyter-widget | rewrite, move to v0.2 | the selection model; binary tile messages (r12 T16) |
| 77 | m5-11-perf-accessibility | rewrite, F4 | r10 A1–A5; no "AA conformant" claim |
| 78 | m5-12-honest-map | rewrite, F4 | the weak-level key in the `.egmap` levels array; captions M3–M5 |
| 79 | m5-13-attribute-overlays | rewrite, move to v0.2 | F4/F12 tile block |
| 196 | m5-15-summary-export | keep, F4 | add P1–P5 (r10) |
| 197 | m5-16-nonvisual-navigation | rewrite, F4 | N0–N7; correct the 211%/61% |
| 308 | m5-17-coordinate-precision | keep, F4 | before the `.egmap` freeze |

### M6

| # | File | Fate | Change |
|---|---|---|---|
| 80 | m6-00-epic | close | replaced by the F5 epic |
| 81 | m6-01-python-api | split | Python 0.1 core → f5-01 (derived from the registry; cancellation, D-25); the rest → v0.2 |
| 82 | m6-02-wheels | rewrite, F5 | `cp310-abi3` and `cp315-abi3.abi3t` per platform; a free-threaded test job |
| 83 | m6-03-arrow-interop | rewrite, F5 | `requested_schema`; a budgeted u64 export option |
| 84 | m6-04-in-memory-constructors | keep, F5 | |
| 85 | m6-05-import-export | split | non-map formats and `from_networkx` → F5; coordinates → after F4 |
| 86 | m6-06-networkx-backend | rewrite, L-Interfaces | lazy subclass; functions by recorded use (r12 T2) |
| 183 | m6-09-api-gaps | rewrite, F5 | the graph profile from the stats section |
| 281 | m6-10-communities-python | keep, F3 (raised) | through the registry |

### M7

| # | File | Fate | Change |
|---|---|---|---|
| 89 | m7-00-epic | rewrite | becomes the v0.2 epic |
| 91 | m7-02-shortest-paths | move to v0.2 | |
| 92 | m7-03-ooc-queries | move to v0.2 | takes Gem's point-to-point pruning from #46 |
| 93 | m7-04-views | split | Python/CLI exposure → F2; `save()` and the crossover → v0.2 |
| 94 | m7-05-temporal | rewrite, v0.2 | two clocks, end-time role, half-open buckets (r9 R5, R7) |
| 95 | m7-06-duckdb-arrow | move to v0.2 | bounded DuckPGQ functions |
| 96 | m7-07-distance-index | move to Research | landmarks (HL first) |
| 337 | m7-08-query-performance | rewrite, F2 | drop the 2.1–2.5×; state the measurement level; the flat-index tier; a lean single-list decode (r5 E1) |
| 87 | m7-09-subgraph-bridge | move to v0.2 | |
| 88 | m7-10-tutorials | split | 0.1 stories → F5; the rest → v0.2 |
| 341 | m7-11-stream-list-part | keep, F2 | also lifts C6's hub buffers |

### M8

| # | File | Fate | Change |
|---|---|---|---|
| 97 | m8-00-epic | close | replaced by the F5 epic |
| 99 | m8-02-docs-site | keep, F5 | name map (r12 T13) |
| 100 | m8-03-public-benchmarks | rewrite, F5 | owns the protocol; regret and matrix reporting; r7 § 5.3 |
| 101 | m8-04-showcase-wikipedia | keep, F5 | |
| 102 | m8-05-showcase-openalex | move to v0.2 | |
| 103 | m8-06-showcase-blockchain | move to v0.2 | |
| 104 | m8-07-paper | move to L-Project | |
| 105 | m8-08-release | rewrite, F5 | depends on both freezes and the matrix acceptance; API diff checks (r12 T11) |
| 106 | m8-09-feedback-loop | move to v0.2 | |
| 122 | m8-10-legal-opinions | keep, F5 | owner's hands; fix the stale domain facts |
| 209 | m8-11-graphalytics | rewrite, G | depends on f1-03, #226, f2-02, #51, #65 |
| 247 | m8-12-cli-rest | split | planner part → f1-08; `map`/`open` → F5; queries → v0.2; TSV escaping, `--events`, agent output (r12 T6–T8) |
| 248 | m8-13-result-meta | merge into f1-02-result-model | |
| 257 | m8-14-brand-files | keep, F5 (P2) | |
| 274 | m8-15-cli-directed | merge into f1-08-cli-planner | |
| 292 | m8-16-previews-follow-contract | keep, F5 | |

### M9

| # | File | Fate | Change |
|---|---|---|---|
| 107 | m9-00-epic | split | one epic per later thread |
| 108 | m9-01-browser-tier | rewrite, L-Interfaces | single-thread fallback; measure the memory limits before ADR 0022 fixes them; WebGPU line → #112 |
| 109 | m9-02-mcp-server | rewrite, L-Interfaces | r10 L1–L6 |
| 110 | m9-03-gql-subset | rewrite, L-Interfaces | count the u64 copy |
| 111 | m9-04-temporal-segments | split in three, L-Dynamic | (a) segments and the multi-run Source; (b) result maintenance and carry-forward; (c) research |
| 112 | m9-05-gpu-layout | keep, later | takes WebGPU from #108 |
| 113 | m9-06-desktop-app | keep, L-Interfaces | |
| 114 | m9-07-u64-ids-server-scale | rewrite, L-Scale | the limit is 2^27 until f1-03; the 2-D vs spill choice after r8 E3; explicit state batches, never mmap |
| 115 | m9-08-sustainability | owner decision | L-Project by default; earlier if the owner keeps GOVERNANCE's condition |
| 116 | m9-09-domain-integrations | keep, L-Project | |
| 117 | m9-10-statistical-rigor | keep, L-Analytics | with r3 T7, T12 |
| 198 | m9-11-compaction-invariant | keep, L-Dynamic | add R1 invariance under merge |
| 199 | m9-12-dp-map-export | keep, Research | |
| 309 | m9-13-server-cartography | keep, L-Scale | owns NUMA; rented machines |
| 310 | m9-14-web-hyperlink-map | keep, L-Scale | |
| 311 | m9-15-cells-end-to-end | keep, Research | |
| 312 | m9-16-local-topological-view | keep, L-Interfaces | W8 size cap |
| 313 | m9-17-resource-efficiency | split | CPU-s and GiB·s in the harness → F2; energy → later, with the owner's access |
| 314 | m9-18-map-pipeline-resume | keep, L-Scale | Young/Daly interval; seeds by position |

## 2. New issues

Proposed names; the coordinator assigns the final numbers (STATE.md rule).

| Name | Milestone | Depends on | Scope |
|---|---|---|---|
| f1-00-epic | F1 | — | Foundations epic; exit: the registry ports PageRank and Leiden with ≤ 20 outside lines each; >2^27 nodes runs; planner v2 passes the monotone and regret checks on the calibration subset |
| f1-01-engine-registry | F1 | — | The `everygraph-engine` crate above kernels and community; the registry entry (§ 6.3 of REPORT); CLI and Python options, help, completions and JSON usage derived; port every wired operation and Leiden. Risk high; tier-2 review |
| f1-02-result-model | F1 | f1-01 | Typed results over a domain; per-operation versions; run facts (takes #248); u64-capable public ids; the stored key with column names; ADR 0033 |
| f1-03-node-array | F1 | — | One per-node array type: segment lift on 64-bit (1 GiB on wasm32); placement; huge pages first; u64-capable index; replaces 5 containers; fixes D-01 and D-03; takes #169 and #261; ADR 0002 amendment |
| f1-04-source-seal | F1 | f1-03 | Seal `Source`; defaults for non-core methods; read mode and resident share as source properties |
| f1-05-graph-stats | F1 | — | The `graph.stats` section at build (REPORT § 6.2); spec, reader, `verify`; before m2-36 |
| f1-06-machine-profile | F1 | — | Probe, cache, fingerprint, invalidation, `doctor --probe`; takes #297, #186 and #264's probe; a probe-and-run script for other machines; ADR 0031 |
| f1-07-planner-v2 | F1 | f1-01, f1-05, f1-06 | Exact feasibility; choice by counted work × profile; robust pick; budget split; explain with bytes and passes (no seconds); pass counts fixed; the C17 rule; schema room in the ux-contract plan document. Risk high; tier-2 |
| f1-08-cli-planner | F1 | f1-01, f1-07 | The CLI through the planner and the registry; directed files (takes #274); D-14, D-16, D-17 |
| f1-09-validation-matrix | F1 | f1-06 | Matrix harness: datasets (#24, #130), generators, budget sweeps, regret and cliff metrics, GitHub scheduled workflows on Linux, macOS and Windows within the free quota; calibration and validation subsets named; ADR 0030 |
| f1-10-defects | F1 | — | D-01 stop-gap, D-04, D-05, D-18, D-19, D-25; TSV escaping; `.egmap` readers skip unknown element codes; oracle zero weights |
| f1-11-plan-hygiene | F1 | — | Record D-08 and the missed GAP bar; fix false ticks and closed-issue texts (D-06, D-07, D-10, D-11, D-23); own the orphaned official runs; stale texts (D-13, D-24) |
| f1-12-close | F1 | all F1 | Dogfood, cleanup (takes #200), mutants, report |
| f2-00-epic | F2 | — | Engine on every machine; exit: § 8.2 acceptance on the validation subset for every 0.1 kernel |
| f2-01-read-mode-residency | F2 | f1-04, f1-07 | Direct reads where f* = 0; a resident share decoded in place (O1b) where f* > 0; ledger accounting. Risk medium-high |
| f2-02-directed-streams | F2 | f1-04 | Streams of in-lists and of the undirected projection; `with_pair` (C4, C8, L6) |
| f2-03-streamed-kcore | F2 | f2-01 | SemiCore* with identical core numbers; r2 P8 pass counts first |
| f2-04-bfs-parents | F2 | f1-03 | Parents found during the traversal (r2 P2); bits unchanged; A/B against GAP |
| f2-05-kernel-gaps | F2 | f1-03 | Lab arms: FastCC-style WCC (P9), Toggle-Tree sets and exact hub counters for k-core (P6), SSSP Δ and natural weights (P7); kill rules as written in r2 |
| f2-06-ingest-product | F2 | — | Product build on Friendster: time, bytes, peak, determinism (takes m2-08's leftovers, #25, #240's build part); parallel gzip (rapidgzip-core) as an arm; sorted in-lists by stable scatter (r5 T22) |
| f2-07-expose-kernels | F2 | f1-01 | Registry entries for SSSP, eigenvector, multi-source BFS, SCC in the CLI, k-hop and point queries, views (with #93) |
| f2-08-supply-chain | F2 | — | `cargo machete` in CI; one effect scan of `Cargo.lock`; the double-build check planned for the first binary release (r7 § 4.4) |
| f2-09-unsafe-review | F2 | — | Panic-safety checklist; NEON and simd128 equivalence on arm64 and in Node (r7 E9) |
| f2-10-exactsum-cost | F2 | — | One `ExactSum` per block and the used-digit range; A/B (r7 E2) |
| f2-99-close | F2 | all F2 | Dogfood, cleanup, window, report |
| f3-00-epic | F3 | — | Communities epic; exit: Friendster communities under 16 GiB as in REPORT § 9.1 |
| f3-01-leiden-registry | F3 | f1-01 | Leiden and its quality functions as registry entries with counted work; CLI `run communities` |
| f3-02-leiden-schedule | F3 | Batch C (r3 E1) | Implement the schedule E1 chooses (option B, A or today's); ADR 0014 and 0015 amendments; swap prevention if it pays |
| f4-00-epic | F4 | — | The map epic |
| f4-01-egmap-freeze | F4 | #308, #69 | The freeze checklist F1–F14 (r4 § 2); F2 through `order.map`; F10 after the colour decision; m8-08 depends on it |
| f4-02-selection-model | F4 | — | Clauses and resolutions spec; desk test on the ten stories (r4 X7); resolves api-sketch § 3.8 against m5-10 |
| f5-00-epic | F5 | — | Packages and launch epic |
| f5-01-python-core | F5 | f1-01, f1-02 | The 0.1 Python surface derived from the registry; cancellation from another thread; `eg.Graph('x.eg')` guidance; "did you mean" |
| g-00-epic | G | f1-03 | Graphalytics track epic (REPORT § 9.2) |
| l-dyn-04b-result-maintenance | L-Dynamic | #111(a) | Z-set aggregates, continuation of monotone results, carry-forward checks R2, a capability field |
| l-dyn-04c-incremental-research | L-Dynamic | #111(b) | Incremental Leiden and anchored map updates; may close "not worth it" |
| l-int-pyodide-wheels | L-Interfaces | #82 | One wheel per Pyodide platform (PEP 783; r12 T5) |
| v02-00-epic | v0.2 | 0.1 | Queries and the live map |
| l-*-00-epic (5) | later threads | — | One epic per thread, ranked |

## 3. ADRs

**Amend:**
- **0002:** the segment rule (one large segment on 64-bit native, 1 GiB on wasm32; r8 E1); the trigger reading.
- **0003:** record the drift (the id is not a type parameter); "u32 inside, u64 outside"; R4 (no id reuse).
- **0004:** state the measurement level of the trigger; drop the 2.1–2.5×; the flat index as a budgeted tier; tie the speed claim to our conditions (r5 T16).
- **0011:** read mode and residency by f*; the page cache is not a holder; record the fired trigger (1.47×).
- **0012:** registry, primitives, sealed Source.
- **0013:** thread count from the profile and counted work.
- **0014:** kernel classes; fix the stale rows (D-12); cite our own cost numbers, not Blelloch 2012; the trigger is judged after E1.
- **0015:** the schedule after E1.
- **0016:** weak splits are kept and labelled.
- **0019:** two abi3 wheels.
- **0020:** lazy subclass.
- **0021:** the u64 copy of a bridge.
- **0022:** single-thread fallback; limits measured before they are fixed.
- **0025:** the colour rule, after the owner decides.
- **0026:** product measurement; status.
- **0028:** identity chain (R1), stable edge ids (R3).
- **0029:** status "partly failed": the ledger and determinism hold; the bytes premise failed; the cache has no product user.

**New:**
- **0030:** every graph, every machine: the validation matrix and the planner's acceptance.
- **0031:** the machine profile, and a planner that chooses by counted work × profile, with no seconds until validated.
- **0032:** the operation registry and the engine crate.
- **0033:** the result model.

## 4. Documents

- **README:**
  - narrow the claims: deterministic Leiden; partial residency; promise 2's wording, per the owner's decision;
  - "What works" names the library-only parts;
  - fix "no package is published" and "no official streamed run".
- **DESIGN:**
  - § 2: promise 2's text and numbers (official 1.35–1.47×; direct 1.07–1.11× exploratory); "what we can claim" narrowed;
  - § 3: the new diagram (REPORT § 6.1);
  - § 4: rows D2, D3, D4, D11, D12, D13, D14, D21, D22 follow the ADRs; new rows D26–D29 for ADRs 0030–0033;
  - § 5: add the planner model and generality as open problems;
  - § 6: the targets of REPORT § 9.1.
- **ROADMAP:** the milestones F1–F5, G, v0.2 and the later threads; the critical path (F1 → F3 Leiden → F4 map chain → F5); the risks (Leiden out of core, the planner model, the map); effort not re-estimated.
- **STATE:** the review is done; the new plan; the decisions pending with the owner; the lessons (the misses were not recorded; closed ≠ done).
- **api-sketch:**
  - names derived from the registry;
  - the result model;
  - § 3.8 against m5-10 (the selection model);
  - § 5.3 TSV escaping;
  - `explain` fields without seconds.
- **ux-contract:**
  - the plan schema gains a read mode, a resident share and holders;
  - seconds only as a range;
  - partial results are exact prefixes or carry a bound;
  - final phases keep reporting progress.
- **CONTRIBUTING:** workspace lints, `cargo machete`, the paired-round gate, the matrix rule.
- **CLAUDE.md § 3 (proposed to the coordinator):** "No default or constant from a few graphs or one host; validate on the matrix."
- **design/DECISIONS:** the colour row (after the owner decides); the V2 Cells reason corrected (r10 M2).
