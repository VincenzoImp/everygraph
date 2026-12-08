# Audit: issues

Area `a0-audit`, review of 2026-12. Repository at `3ca779a7` (origin/main, 2026-11-27).
Every issue of the plan, open and closed: what it is, whether it is built, its state in the
code with evidence, the review area that covers it, and a verdict. The verdicts are
proposals for the plan rewrite (PROTOCOL.md: a finding becomes a decision only through the
plan or an ADR).

Marks: **[V]** read at its source (file and line, issue, PR, result file or CI log);
**[I]** inferred; **[M]** run here (commands in `cliffs.md`, appendix).

Sources and method:
- 206 issue files in `plan/issues/`; 206 issues on GitHub (`gh issue list --state all`):
  137 open, 69 closed. `plan/published.json`, `plan/closed.json` and GitHub agree on every
  number, title, milestone, label set and state (a script compared all four; no
  difference). [V]
- The M0–M2 and M3–M4 tables were drafted by two helper agents (Opus, high effort) from the
  issue files, the code, the PRs and the result files; the M5–M9 tables by the area
  itself. The coordinator of this area re-checked the findings that carry a defect or a
  "reopen", and corrected one (C17, see `cliffs.md`). Rows marked [V] by a helper were not
  all re-read; the re-checked ones are listed in section 4.
- Verdict words: keep, revise, merge, split, superseded, reopen, defer, close, move, raise
  (raise = raise the priority).

## 1. Areas: what no area covers

PROTOCOL.md: every open issue falls in one area, and the audit checks that none is left
without one. The `area` column of every table below gives the one area that should review
the issue.

**Open issues with no area** (none of the thirteen areas covers their subject):
- #332 m3-34-test-compile-weight (CI build time on GitHub runners);
- #122 m8-10-legal-opinions (trademark and freedom-to-operate opinions);
- #257 m8-14-brand-files (wordmark, icons, social card);
- #115 m9-08-sustainability (funding, governance, maintainers).

Closed issues with no area, for completeness: #3 m0-02-ci, #9 m0-08-licence-governance,
#10 m0-09-name-trademark, #11 m0-10-patent-check. Every other issue, open or closed, has
one area. Open issues per area: r4-maps 22, r12-interfaces 21, r7-trust 19, r5-storage 13,
r3-communities 12, r1-ooc 10, r2-kernels 9, r8-scale 8, a0-audit 7 (epics, the milestone
cleanup), r10-users 6, r11-architecture 3, r9-dynamic 3, r6-systems 1, none 4.

**Subjects that no area names, although issues and code exist** [V AREAS.md]:
- **Point queries, shortest paths, distance indexes and the query language.**
  `everygraph-query`, #90, #91, #92, #96, #110, #337, #341. No area's scope names queries.
  The tables assign them to r2-kernels (paths and point queries as kernels), r1-ooc (#92,
  #341), r6-systems (#110, a bridge to an embedded engine). The coordinator should name
  one owner.
- **Views.** `edge_map::View`, `everygraph-query::views`, #93, ADR 0010. Assigned to
  r11-architecture (the planner chooses mask or materialized), but no area names views.
- **CI, build time and repository tooling** (#332 and the M0 infrastructure issues). r7-trust
  covers testing, not CI cost.
- **Legal, licence, governance, funding, brand** (#122, #115, #257, and the closed M0
  legal issues). These need the owner's hands (CLAUDE.md § 8) rather than research.
- **Release engineering** (#105): r12-interfaces covers packaging and wheels, not the
  release process itself.

**Product components and the area that covers each** (`components.md`):
core memory accountant and `SegVec` → r1-ooc and r11-architecture (shared: name one);
io → r1-ooc; format and ingest → r5-storage; kernels → r2-kernels; planner and `run`
dispatch → r11-architecture; community → r3-communities; map and `.egmap` → r4-maps;
query → **none named** (see above); cli, py, wasm → r12-interfaces; determinism, oracle,
memtest, bench → r7-trust.

## 2. Defects found

Each defect has its evidence. None is fixed here. "Owner" is the open issue that would
fix it, or "none".

| Id | Defect | Evidence | Severity | Mark | Found by | Owner |
|---|---|---|---|---|---|---|
| D-01 | Python `pagerank()` with its default `weight=True` fails at run time on a multigraph with more than 2^27 entries, after a plan that says "fits"; the error blames node state, says "not a graph" and points to #169 | `run.rs:715`, `:797`, `:897-901`; `unsupported` checks nodes only (`run.rs:372-388`); run on 8.4 M nodes / 134.4 M entries (`cliffs.md` C2) | high | [M] | a0 (C2 of engine.txt, run here) | none |
| D-02 | The nightly no-OOM search fails with untracked heap above `SLOPE_LIMIT = 1.0` B/node (dictionary 38.7, hops/mapped 1.64, sssp/mapped 1.06, verify 1.13, leiden/cached 1.19), no issue records it, and the same commit passed the next night: the check is not repeatable | CI runs 46003959049 (11-27) and 46143975098 (11-28) fail at `crates/everygraph-memtest/tests/no_oom.rs:309`; 46262774964 (11-29) passes, all on 3ca779a7; dictionary 38.689 B/node seen in the 11-28 log | high | [V] | M3–M4 pass; log re-read | none (#53 closed) |
| D-03 | Every operation is refused above 2^27 nodes, and the message says "#169 lifts this limit"; #169 only measures and decides, and its text places the limit at "f32 state beyond 2^28 nodes" | `run.rs:356-358`, `:379-380`; `plan/issues/m3-15-segment-size-large-state.md`; [M] 134,217,730-node path refused | medium (the limit itself is C1) | [V, M] | a0 and M3–M4 pass | #169 (needs a code scope) |
| D-04 | `everygraph-cli` declares `xxhash-rust` "for the job's fingerprint" but no file of the crate uses it | `crates/everygraph-cli/Cargo.toml:30-32`; the fingerprint is in `everygraph-ingest/src/native.rs:126` | low | [V] | a0 | none |
| D-05 | Benchmark rows record `cache.mode = "warm"` for runs that evict the data part first; the spec says "the first pass is cold" | semi-external rows' `command`; `bench/specs/semi-external.toml:8`; default at `crates/everygraph-bench/src/harness/spec.rs:817` | low-medium (a published label) | [V] | a0 (handoff caveat) | none |
| D-06 | #59 (m4-03) closed on a false statement: it says the sequential bucket aggregation is built and the only one; the code aggregates in memory by member order and leaves buckets to #60; #57's "one aggregation in every regime" was dropped without an ADR or an A/B | `crates/everygraph-community/src/aggregate.rs:13-17`; #59 closing comment | medium | [V] | M3–M4 pass; line re-read | #60 |
| D-07 | #46 has a ticked box "buffered and direct modes chosen by the planner" with no code: no planner code chooses direct reads; Python opens the data part buffered | `crates/everygraph-py/src/kernels.rs:114` (`FileSource::open`); `open_direct` has no product caller | low-medium | [V] | M3–M4 pass | #46 |
| D-08 | The official semi-external run missed #46's three targets (1.47× vs 1.35× at 2 GiB; RSS 1.70 GB vs 1.6 GB; twitter raw ÷ compressed 1.87 vs 4) and nothing records it; `bench/results/README.md:76-77`, README.md:58-60 and DESIGN § 6 say no such official run exists or cite older numbers | `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl` | medium | [V] | M3–M4 pass and `claims.md` | #46 |
| D-09 | The no-OOM suite does not test the product's streamed regime: its "Streamed" is the raw `Stream`, which no product path uses; its "mapped" plans, while the CLI never plans | `crates/everygraph-memtest/src/ops.rs:471-473`, `:456-466`; `ops.rs:1-4` says "as the command line … call it" | medium | [V] | M3–M4 pass | none |
| D-10 | Leftover criteria routed to issues that closed without them: #48's one-pass WCC for streams → #45 (closed); #194's A/A delta calibration → #265 (not listed); #45's break-even acceptance → no owner | issue files and closing comments | low | [V] | M3–M4 pass | none |
| D-11 | #45 (m3-02) closed by a squash message ("part of #45" PR #249), against the STATE.md rule, and left closed; its "state on disk" regime has no code | closedAt 2026-11-26T15:38:49Z | low-medium | [V] | M3–M4 pass | none |
| D-12 | ADR 0014 is stale and self-contradictory: it says PageRank and components are compared across native and wasm "by sum and maximum, not by a hash" (CI compares hashes, `ci.yml:274-275`); its table cites `results_do_not_depend_on_the_budget` while line 90 says budgets are "not measured for any kernel" | `docs/adr/0014-deterministic-by-default.md:45-46, 90`; `tools/check_wasm_toy.py:4-12` | low | [V] | both helper passes | none |
| D-13 | The kernels crate doc names a "triangles" kernel that does not exist | `crates/everygraph-kernels/src/lib.rs:4` | low | [V] | 2026-11-27 notes; re-read | #51 |
| D-14 | CLI default threads are every hardware thread; the approved default and Python use physical cores | `crates/everygraph-cli/src/machine.rs:68-72`; `design/preview/choices.md:28`; Python `crates/everygraph-py/src/kernels.rs` (`physical_cores`) | low | [V] | M3–M4 pass; re-read | #247 |
| D-15 | Cost-model constants are still marked "not for publication … until the official run of `planner-*`", which exists | `planner/cost.rs:40-75`; `bench/results/edge-map/20261127T062155Z-3b3befb5cf63.jsonl` | low | [V] | M3–M4 pass | #240 |
| D-16 | The CLI refuses `run pagerank`/`kcore` on every directed file and `bfs --direction in|both` with false reasons ("which this file does not hold", "no graph file holds yet") although ingest writes the in-adjacency by default | `crates/everygraph-cli/src/run.rs:200-203`, `:370-383`; `run.rs:362`; `ingest/src/build/transpose.rs:21-22` | medium (default front end, common input) | [V] | a0 | #274 |
| D-17 | The CLI refuses PageRank and degrees on every graph that has a weight column, and offers no `--no-weight`: such a graph cannot run them from the command line | `crates/everygraph-cli/src/run.rs:245-251`; no `no-weight` in `crates/everygraph-cli/src` | low-medium | [V] | M0–M2 pass; re-read | none |
| D-18 | Leiden's fast-mode block order is allocated without a reservation | `crates/everygraph-community/src/level.rs:612-614` | low (about 0.25 B/node) | [V] | 2026-11-27 notes; re-read | none |
| D-19 | `Compressed::neighbors` grows a buffer to a file-declared degree with `Vec::resize`, which aborts instead of returning an error; a crafted file of about 5.4 GB can ask for 16 GiB | `crates/everygraph-format/src/adjacency/decode.rs:443-452`, `:185-189`; index bound `index.rs:233` | medium for untrusted files | [I] (code re-read; not run) | M0–M2 pass | m2-14 (open item) |
| D-20 | GOVERNANCE.md makes a second release-rights holder a condition of 0.1; the plan puts it after 0.1 (#115 in M9; m8-08 does not depend on it) | `GOVERNANCE.md:90-91, 113-114`; `plan/issues/m9-08-sustainability.md:3` | medium | [V] | M0–M2 pass | #115, #105 |
| D-21 | ADR 0029 is "accepted" although its measured premise failed on the product: the cache read more bytes than `MADV_RANDOM` at equal memory, no product path uses the cache, and the planner never issues the per-phase advice for the product's kernels | `docs/adr/0029-random-access-under-a-budget.md`; `planner/cost.rs:478-494`; `leiden.rs:160` (a comment) | medium | [V] | M0–M2 pass and `claims.md` | none |
| D-22 | `AdjacencyIndex::write` returns one `Vec<u8>`; the index passes D2's 1 GiB single-allocation limit at about 0.57 B nodes (m2-32 computes the 2 GiB threshold instead) | `crates/everygraph-format/src/adjacency/index.rs:91`; `seg_vec.rs:18` | low-medium | [V code, I size] | M0–M2 pass | m2-32 |
| D-23 | Closed issues whose criteria have no evidence and no owner: m2-08's three byte criteria; m1-14's out-of-core arm; the official det-leiden, mmap-hints and build runs; #90 and #121 closed with no box ticked and no "built by" line | issue files and PR bodies | medium (CLAUDE.md § 2) | [V] | M0–M2 pass and a0 | none |
| D-24 | False or stale statements in plan and docs: m1-17:23 "prefix decode is being built" (merged, #291); m2-30:6 "no workflow runs it" (fuzz.yml); m1-16:31 and m0-02:25 give MSRV 1.87 and 1.85 (it is 1.100); m8-10:12 and STATE.md:51 list domains already registered; docs/reports/M0.md:9 cites a missing workflow; README:17 "no package is published" while 0.0.0 placeholders are | each file at the line given | low each | [V] | M0–M2 pass and `claims.md` | the next sweep |
| D-25 | `Table.to_arrow()` raises a bare `ModuleNotFoundError` when `pyarrow` is missing; `pyarrow` is not a package dependency | `crates/everygraph-py/pyproject.toml` (`dependencies = []`); seen while running C2 | low (may be intended) | [M] | a0 | #83 |

## 3. Plan-level findings

These are the findings across milestones. Each cites the rows or defects below.

1. **What exists does not reach users.** 11 distinct algorithms exist in Rust; 5 reach the
   CLI and Python. Leiden, SSSP, eigenvector, multi-source BFS, point queries and views are
   library-only; no real weight column reaches a kernel from the user side. Story 1 of
   `docs/api-sketch.md` (file → table of communities) runs in no front end (#281, #247).
   The dispatch sits in `everygraph-kernels`, below `everygraph-community`, so wiring
   Leiden needs a structural decision first (`components.md` § 2). [V]
2. **"Closed" does not mean "done with evidence".** Issue files keep their boxes unticked
   after closing; the ticked list lives in the closing PR body. Against that convention:
   #45 closed by a squash message and left closed (D-11); #59 closed on a false statement
   (D-06); #146 (m1-14) closed without its out-of-core arm; #35 (m2-08) closed with three
   byte criteria that need no official run and have no evidence; leftovers sent to closed
   issues or to none (D-10, D-23). Reopen candidates: #35 (or move its byte criteria to an
   open issue), #146 (or move its arm to #60). [V]
3. **Official misses and fired triggers are not recorded.** #46's official run missed all
   three targets (D-08). The M3 exit bar of GAP parity is missed on every kernel measured
   (GAP faster on BFS with parents 5.4×, components 1.4×, SSSP 1.25×, PageRank 1.1×,
   `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`). ADR triggers met or
   half met with no ADR change: 0004 (point queries, exploratory), 0011 (1.47× at 2 GiB),
   0014 (determinism cost on two of three graphs), 0029 (cache read more bytes) (`claims.md`
   § 5; D-21). [V]
4. **The format freezes are under-specified.** The `.eg` freeze #273 depends only on #174,
   #28, #30, not on the open issues that change bytes (m2-32, m2-33, m2-24, m3-29). The
   `.egmap` freeze is assigned to closed #68 while #69, #70, #79, #196, #308 still change
   bytes. m8-08 (release) does not depend on either freeze. Add a `.egmap` freeze issue and
   the missing dependencies. [V]
5. **The largest cliff has no owner.** C1 (2^27 nodes) is cited to #169, which only
   measures; #261 (segmented community columns) is the same problem. Give #169 a code scope
   and merge #261 into it; restate #114 (u64 ids), whose limit is not the real one (D-03). [V]
6. **Clusters that need one owner each.**
   - Benchmarks: #55, #265, #240, #100, #209. Merge #265 into #55; move #55's regression
     gate and dashboard to #100; split #240 (15+ items across M2 and M3). [V]
   - The memory promise: #167, #53, #264, #290, #296, #298 (and #316). #167 owns the
     headroom rule, #296 the cgroup monitor; #296 depends on #167. The nightly no-OOM
     failures (D-02) and the untested product stream (D-09) belong here. [V]
   - The CLI: split #247 so that "run through the planner" (with #274's in-lists, D-16, and
     the thread default, D-14) comes first; `map` and `open` wait for #63, #69, #71. [V]
   - Python: split #81 (19 open boxes). [V]
7. **M9 mixes six threads and contradicts other documents.** #115 is "after v0.1" against
   ROADMAP and GOVERNANCE (D-20). WebGPU layout is in #108 and #112; NUMA in #114 and #309.
   Several M9 issues are "ready" by `plan/next.py` beside pre-0.1 work (#52, #198, #114,
   #115, #313, #314). The epic's ranking stops at item 10. [V]
8. **Hygiene.** Close #142 (last item done by PR #299) and #62 (its leftovers have owners;
   it blocks #63, #279, #280, #281, #302). The M1 epic can never close: seven closed
   experiments have no FINDINGS section (m1-04, -06, -07, -09, -12, -14, -15). Three
   official runs have no owner (det-leiden, mmap-hints, the build). Stale texts: D-24. [V]

## 4. Re-checked by the area coordinator

The coordinator of `a0-audit` re-read the sources of these helper findings: D-02 (CI log of
run 46143975098), D-06 (`aggregate.rs:10-18`), D-08 (`bench/results/README.md:74-75`),
D-14 (`cli/src/machine.rs:68-72`, `choices.md:28`), D-17 (no `no-weight` in the CLI),
D-19 (`decode.rs:185-189, 443-452`), D-21 (ADR 0029 table, lines 219-227), #146
(`9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md:257-258`), and the C17 correction (the
`wcc-stream` rows run 3 repetitions in one process). All held. One finding of the
2026-11-27 notes was corrected by the M3–M4 pass and accepted: streamed WCC does not read
the data twice (C17).

## 5. Corrections to the 2026-11-27 notes found by the issue passes

Corrections to the 2026-11-27 notes (engine.txt, community.txt) found on the way:
- engine.txt Q1.7 / Q5 "streamed WCC reads the data twice, about 2x, avoidable": the code
  part is right (run.rs:824-827 always passes `sample: true`) [V]. The cost part is not
  supported. The official `wcc-stream` rows read 20.0-20.8 GB for three in-process runs
  on Friendster, about 0.65 data parts (10.6 GB) per run, not two
  (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`) [V]. And the
  one-pass kernel costs 8.7x the sampled one in RAM on Friendster at 16 threads: 3.49 s
  against 0.40 s (`9f0476a5d069:bench/results/components-kcore/20261127T010952Z-2510b9c16c0a.jsonl`,
  `engine-wcc-large`) [V]. Which one is faster when streamed from a cold drive is not
  measured [I].
- engine.txt line numbers that I re-read match 3ca779a7: run.rs:356-358, 372-388,
  820-830; components.rs:49-51; seg_vec.rs:18; cli/src/run.rs:191, 370-383 [V].
- community.txt aggregation facts match aggregate.rs:13-17 and 278-332 [V].

## 6. Milestones M0–M2

### Dependencies (all 74 files)

- No cycle and no missing target in any "Depends on" line (script over all 206 files) [V].
- Milestone inversions: m1-11 (M1) depends on m2-08 (M2); m2-31 (M2) depends on m3-17 (M3).
  Both targets are closed, so harmless today [V].
- Missing dependencies [V Depends lines]:
  - m8-08-release does not depend on m2-36-format-freeze, though 0.1 promises that its
    files stay readable (m8-08:7). Release could be "ready" before the freeze.
  - m3-10-no-oom-ci waits on m2-19's cgroup monitor (m3-10:15) but does not depend on it.
  - m2-36 depends only on m1-17, m2-01, m2-03. Open issues that may change `.eg` bytes are
    not dependencies: m2-32 (index and `.events` layout), m2-33 (dictionary key type),
    m2-24 (dictionary permutation), m3-29 (provenance field) [I from their scopes].
- m2-00 epic exit list does not name the open P0 m2-19 (allocator policy), nor m2-13,
  m2-15, m2-17, m2-20, m2-32, m2-33, m2-37 (grep counts 0) [V].

### M0

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 1 | m0-00-epic | closed | project | a0-audit | built | exits listed with evidence in docs/reports/M0.md [V]; M0.md:9 cites `other-platforms.yml`, which no longer exists: platforms job is ci.yml:678-690 [V] | keep | Correctly closed; fix the stale workflow name in M0.md. |
| 2 | m0-01-workspace | closed | tooling/infra | r11-architecture | built (PR #123) | 15 crates under crates/ [V]; release profile Cargo.toml:101-106 [V]; `unsafe_code = "deny"` Cargo.toml:25-31 [V]; MSRV 1.100 Cargo.toml:16 [V] | keep | Scope met. Crate set grew (determinism, memtest, oracle) [V]. |
| 3 | m0-02-ci | closed | tooling/infra | none | built (PR #127) | wasm job ci.yml:231-278 with Node hash (tools/check_wasm_toy.py) [V]; canary ci.yml:331-350 [V]; i686 ci.yml:354 [V]; Miri+TSan ci.yml:497-569 [V]; deny ci.yml:145-146 [V] | keep (fix note) | Note l.25 says MSRV job `cargo +1.85`; MSRV is 1.100 (ci.yml msrv job) [V]. Threaded wasm moved to m9-01 (PR #127:47) [V]. |
| 4 | m0-03-bench-harness | closed | benchmark | r7-trust | built (PR #136) | crates/everygraph-bench/src/harness/; P-9 fields row.rs:201-213, C-4 measure.rs:50 [V]; 4 headline result files [V] | keep | 12/12 boxes ticked (PR #136) [V]. Note: `headline` spec runs the lab prototype (headline.toml:85 "glab-csr-v0") [V], not the product. |
| 5 | m0-04-datasets | closed | benchmark | r7-trust | built (PR #129) | datasets/datasets.toml: 17 tier-1, 7 tier-2, LDBC, gsh-2015 tier 3 [V] | keep | Every m1-10 family has a registered set [V]. But uk-2005, europe-osm, sx-stackoverflow were never fetched (absent from /home/tux/graphlab/data) [V]. SNAP rows carry `unverified = ["licence"]` (datasets.toml:53, 79, 105…) against the rule "terms allow use by anyone" [V]. |
| 6 | m0-05-oracle | closed | tooling/infra | r7-trust | built (PR #131) | crates/everygraph-oracle; oracle/README.md:12-13, run-ci.sh, seeded bugs, golden files [V] | keep | 8/8 ticked [V]. |
| 7 | m0-06-adrs | closed | decision | r11-architecture | built (PR #132) | docs/adr/0000–0029, 30 files [V]; ADR 0010 "open" names #93 (0010:48, 76) [V] | keep | Met. ADR 0014 now contradicts itself (§ 2). |
| 8 | m0-07-lab-repro | closed | benchmark | r7-trust | not built (dropped) | closing comment: dropped in PR #252 [V]; text says "closed without the boxes" (m0-07:9) [V] | keep | Honest drop. GitHub stateReason is COMPLETED, not "not planned" [V]. |
| 9 | m0-08-licence-governance | closed | project | none | built (PR #126) | LICENSE-*, deny.toml, GOVERNANCE.md, README.md:126-129 [V] | keep | Bus-factor box points to #115 (M9, After v0.1), while GOVERNANCE.md:90-91, 113-114 makes two release-rights holders a condition of 0.1 [V]. See § 2. |
| 10 | m0-09-name-trademark | closed | project | none | partly built; rest merged into #122 | 3 open boxes carried to m8-10:12-13 [V] | keep | Stale facts: m8-10:12 and STATE.md:51 still list the domains as to do; #10's comment (2026-11-25) says the owner registered both [V]. No re-check of US serial 50223142 recorded at M0 close (name-check.md dated 2026-11-25 only) [V]. |
| 11 | m0-10-patent-check | closed | project | none | built | docs/legal/patent-check.md; closing comment [V] | keep | Professional opinion is advisable, not a gate (STATE.md) [V]. |
| 12 | m0-11-api-sketch | closed | doc/spec | r12-interfaces | built (PR #125) | docs/api-sketch.md; docs/tools/check_api_sketch.py run by docs.yml:33 [V] | keep | Review box unticked in PR body (PR #125:25) but two review rounds are in PR comments [V]; outside review replaced by agent walkthrough (design/DECISIONS.md:67) [V]. |
| 13 | m0-12-ux-contract | closed | doc/spec | r10-users | built (PR #124) | docs/ux-contract.md; cited by m2-13, m3-02 [V] | keep | Met. |
| 119 | m0-13-design-previews | closed | doc/spec | r10-users | built (PR #120) | design/preview/; answers in design/DECISIONS.md [V] | keep | Met. Mockup outlives its "thrown away" clause until the viewer exists [I]. |

Notes (M0)
- M0 is sound. The only closed-issue problems are stale text: the workflow name in M0.md,
  the MSRV in m0-02, the domain status in m8-10 and STATE.md, and the bus-factor placement.

### M1

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 14 | m1-00-epic | open | project | a0-audit | partly built | Exit 1 unmet: no FINDINGS section for m1-04, -06, -07, -09, -12, -14, -15 (FINDINGS headings) [V]; no result file for det-leiden, hierarchy-order, mmap-hints (no such dir in bench/results) [V] | revise | Exit criterion keeps M1 open forever. Record the 7 results in FINDINGS (or relax the criterion openly), re-home m1-10/m1-11, defer m1-16/-19/-21, then close. |
| 15 | m1-01-e2e-tracer | closed | lab | r1-ooc | built (PR #140) | 9f0476a5d069:lab/m1-01-tracer; bench/results/tracer/20261125T122609Z-3e764d115d86.jsonl; FINDINGS:883 [V] | keep | 6/6 ticked [V]; follow-ups m1-02, m1-05, m1-15 exist [V]. |
| 16 | m1-02-ooc-aggregation | closed | lab | r3-communities | built in lab (PR #143, #148) | 9f0476a5d069:lab/m1-02-ooc-leiden; bench/results/ooc-leiden/ (2 runs) [V]; FINDINGS:1035 [V] | keep | "Q ≥ 0.60" unticked (one async rep 0.5981, PR #148:36) [V]; fallback clause used (8 GiB). Product version is #60, open [V]. Product det. Leiden cannot run at 4 GiB (ADR 0029:239-240) [V]. |
| 17 | m1-03-louvain-collapse | closed | lab | r3-communities | built in lab; guard adopted | heavy-vertex rule in crates/everygraph-community/src/leiden.rs:72, 220 [V]; 9f0476a5d069:lab/m1-03-louvain-collapse/README.md [V] | keep | 8/8 ticked (PR #235) [V]; reproduced at 16 threads on a shared machine, not idle or 32 threads (PR #235) [V]. |
| 18 | m1-04-det-leiden-scaling | closed | lab | r3-communities | built in lab; rule adopted | rule at crates/everygraph-community/src/level.rs:584 [V]; 9f0476a5d069:lab/m1-04-det-leiden-scaling/README.md [V] | keep | 3 method boxes not done (PR #208:49-52) [V]. Idle table promised for M4 window: no result file, no FINDINGS section, tracked by no open issue [V]. ADR 0014 cost text still from lab b2 [V]. |
| 19 | m1-05-hierarchy-shaping | closed | lab | r3-communities | built in lab (PR #225) | bench/results/hierarchy-shaping/ (2 files); FINDINGS:1206 [V] | keep | 4/4 ticked [V]. |
| 20 | m1-06-edge-rendering | closed | lab | r4-maps | built in lab + preview (PR #275) | design/preview/style/overview.html; 9f0476a5d069:lab/m1-06-edge-rendering/results/ [V] | keep (note) | Candidates not prototyped (adaptive aggregation, hub suppression, bundling, ego-edge bytes; PR #275:32) [V]; people study moved to m5-07:17 [V]. No FINDINGS section and no lab README: the result lives in a PR body [V]. |
| 21 | m1-07-layout-area | closed | lab | r4-maps | built in lab (PR #258) | 9f0476a5d069:lab/m1-07-layout-area/results/README.md [V] | keep | "Disc packing with compaction" not run (PR #258:14) and not carried to m5-01 [V]. No FINDINGS section [V]. |
| 22 | m1-08-memory-bandwidth | open | benchmark | r2-kernels | not yet built | no blocked/binned PageRank in crates/everygraph-kernels/src (grep) [V]; ADR 0013 waits on "#22's idle Friendster curve" (0013:54, 60) [V] | revise | Written for lab prototypes; product edge-map exists. Keep the zero-code steps (idle scaling, UMC counters) that ADR 0013 needs; move Rayon-vs-pool and orderings into m3-22. Coverage § 5.2 "fold" is half right: ADR 0013 still cites it. |
| 23 | m1-09-hierarchy-order | closed | lab | r5-storage | built in lab (PR #241) | 9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md [V] | keep | uk-2005 not measured; PR #241:36 says it is "not in the registry", which is false (datasets.toml tier 2 since PR #129) [V]. Layout case carried to m5-01:19 [V]. No result file, no FINDINGS section [V]. |
| 24 | m1-10-graph-families | open | benchmark | r7-trust | not yet built | non-social tier-2 sets registered but not on disk [V] | keep, revise | Gates m4-05 and m4-13 (their Depends) [V]. Rewrite as product runs (kernels, Leiden exist); fetch uk-2005, europe-osm, sx-stackoverflow first. Agrees with coverage § 5.2. |
| 25 | m1-11-real-inputs | open | benchmark | r5-storage | not yet built | no Parquet reader (no arrow/parquet in crates/everygraph-ingest/Cargo.toml) [V] | revise (move to M2) | Says "product code only" (m1-11:9) [V]: it is the measurement of m2-00's exit "hex-id input < 4 min at 16 GiB". Merge into m2-00's close or m3-22. Agrees with coverage. |
| 26 | m1-12-viewer-no-gpu | closed | lab | r4-maps | built in lab (PR #275) | 9f0476a5d069:lab/m1-12-viewer-no-gpu/results/; caps in 9f0476a5d069:lab/e-map/viewer [V] | keep | Hardware tables moved to m5-11:16 [V]. No FINDINGS section [V]. |
| 118 | m1-13-compressed-end-to-end | closed | lab | r5-storage | built in lab (PR #134) | 9f0476a5d069:lab/m1-13-compressed; FINDINGS:585; ADR 0004 amended [V] | keep, watch | STATE.md "Open decision trigger": point queries 2.1–2.5× compressed (PR #307) exceed ADR 0004's 1.5× [V]. m7-08's idle run decides. |
| 146 | m1-14-relabel-at-ingest | closed | lab | r5-storage | not built (key arm never run) | 9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md:257-258: "In RAM only: the out-of-core arm (16, 8, 4 GiB) is #146's to run" [V] | reopen (or move arm to m4-04) | Closed by PR #241 without its out-of-core arm, its motivating case. See Notes. |
| 172 | m1-15-mmap-hints-block-cache | closed | lab | r1-ooc | built in lab (PR #221); ADR 0029 | 9f0476a5d069:lab/m1-15-mmap-hints-block-cache/results/README.md [V] | keep; revise ADR 0029 | Later evidence undoes its decision: product cache read more bytes than MADV_RANDOM (ADR 0029:219-227) [V]. Promised official mmap-hints run: no result file, no owner [V]. See Notes. |
| 173 | m1-16-codec-0124 | open | lab | r5-storage | not yet built | no lab/m1-16* [V] | defer (after 0.1) | Feeds only m2-20 (P2); m2-36 excludes new codecs [V]. Stale: "Rust 1.87 (our MSRV)" (m1-16:31); MSRV is 1.100 [V]. |
| 174 | m1-17-chunked-hub-records | open | lab | r5-storage | partly built | counts done (m3-27, PR #278); prefix decode merged (PR #291, b6222f0e) [V] | keep, revise | l.23 "prefix decode is being built" is false since #291 [V]. Next step: re-run the m3-27 counters on main; timed A/B only if hub surplus remains. Gates m2-36 [V]. |
| 175 | m1-18-layout-baseline | closed | lab | r4-maps | built in lab (PR #234) | 9f0476a5d069:lab/m1-18-layout-baseline/results/; FINDINGS:1415; ADR 0017 amended [V] | keep | PR #234 has no checklist; evidence is in FINDINGS [V]. |
| 176 | m1-19-networkx-dispatch | open | lab | r12-interfaces | not yet built | — | defer | Decides only the M9 placement of #86; cheap. Agrees with coverage. |
| 177 | m1-20-ldbc-graphalytics | closed | lab | r7-trust | built in lab (PR #217) | 9f0476a5d069:lab/m1-20-ldbc-graphalytics/results/; FINDINGS:1114 [V] | keep | Profile carried to m3-11:34, reporting rule to m8-03:22 [V]. |
| 186 | m1-21-drive-state | open | benchmark | r7-trust | not yet built | harness records governor only (crates/everygraph-bench/src/harness/machine.rs:30-31, 50-64); no firmware, discards, fill [V] | revise or defer | Fixed dates (next fstrim "Mon 2026-11-30", m1-21:6, 12) are today and the product is paused [V]. Rewrite as "after a fstrim"; low user value. |

Notes (M1)
- **#146 m1-14, reopen candidate.** Its question came from M1-02: relabelled ids kept
  level-0 local moving at 95.4 s and 107.2 s against 175.3 s and 260.9 s at 8 and 4 GiB on
  Friendster (m1-14:6) [V]. The closing answer (PR #241) measured storage, in-RAM kernels and
  in-RAM Leiden quality only. The lab write-up says the out-of-core arm is #146's to run
  (README:257-258) and that its Leiden times "are not usable" (load 40–75) [V]. "Leiden's
  quality does not need it" rests on lj: on orkut BP order stays 0.5–1 point below block
  order (README:247-251) [V], which breaks CLAUDE.md § 3 "never generalize from one graph".
  The Leiden-only working copy (m1-14 method item 5) was never measured, and no ADR was
  written though the issue required one [V]. m4-04:17 now repeats the rejection as settled
  [V]. Either reopen with only the out-of-core arm, or move that arm into m4-04 explicitly.
- **#172 m1-15 and ADR 0029.** ADR 0029 was accepted on lab bytes (async Leiden). The
  product cache (#178), in the default deterministic mode at equal memory, read 304.7 GB
  (K = 0) and 330.7 GB (K = 64) against 262.6 GB for whole-run `MADV_RANDOM`
  (ADR 0029:219-227) [V]. The cache is used by no product path: `BlockCache` appears in
  community only in a doc comment (leiden.rs:160) [V], as engine.txt:44-50 says (line
  numbers match) [V]. The ADR keeps status "accepted" (0029:3) [V]. Its status should say
  what holds (the ledger, determinism) and what failed (bytes).
- **Orphaned official runs.** Closed issues promise official runs in a "milestone window":
  det-leiden (m1-04, M4 window), mmap-hints (m1-15, "M3 window", about 3.5 h), build
  (m2-08, "M3 window"). STATE.md:23-24 says the M3 window is done, yet none of these result
  directories exists [V]. No open issue owns them; only closed issue texts do.
- **FINDINGS gap.** 7 closed experiments have no FINDINGS section (headings at
  FINDINGS:39–1478) [V]. The M1 epic's exit criterion and CLAUDE.md § 1's "measurements in
  docs/FINDINGS.md" both expect one.
- Coverage § 5.2 checked: agree on m1-10 (keep, product), m1-11 (move), m1-16, m1-19,
  m1-21 (low value), and on the epic. Partly disagree on m1-08: it cannot simply fold into
  the performance passes, because ADR 0013 still waits on its idle Friendster curve. On
  m1-17: the counts are in, and prefix decode is now merged, so the remaining step is
  small.

### M2

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 27 | m2-00-epic | open | project | a0-audit | partly built | exit boxes match issue states [V]; no product Friendster ingest number exists (no bench/results/build; PR #215:38) [V] | revise | Add m2-19 (P0) to the exit list; say that the "fuzzed" part runs (fuzz.yml, ci.yml fuzz-replay) [V]. Last exit criterion has no measurement at all. |
| 28 | m2-01-container-spec | closed | product | r5-storage | built (PR #170) | docs/spec/eg-container.md; crates/everygraph-format/src/container/; tools/eg_container.py (186 lines) [V] | keep | `kill -9` of `map` left for #98 (PR #170:44) [V]; #98 merged into #247 and `map` is not built (README.md:89-90) [V]. m2-01 still names m8-01. |
| 29 | m2-02-io-layer | closed | product | r1-ooc | built (PR #151) | crates/everygraph-io/src/; F_NOCACHE and FILE_FLAG_NO_BUFFERING file.rs:43-44 [V]; bench/results/io/20261125T205022Z-21498df39590.jsonl [V] | keep | Official criterion met (#29 comment) [V]. |
| 30 | m2-03-adjacency-codec | closed | product | r5-storage | built (PR #157) | crates/everygraph-format/src/adjacency/; bench/results/codec/20261125T205810Z-21498df39590.jsonl [V] | keep, fix record | "Web graph ≤ 12 bits with the byte tier" moved to the archival issue (#30 comment) [V], but m2-20 does not carry it (grep) [V]: dropped quietly. |
| 31 | m2-04-arrays-accountant | closed | product | r1-ooc | built (PR #154) | crates/everygraph-core/src/seg_vec.rs; bench/results/segvec/ [V] | keep | Met officially (#31 comment) [V]; process-level part is m2-19. |
| 32 | m2-05-text-reader | closed | product | r5-storage | built (PR #152) | crates/everygraph-ingest/src/text/; bench/results/text-reader/ [V] | keep | Edge-type column box not built; it also sits in m2-06 (open) [V]; m2-05 not annotated. |
| 33 | m2-06-parquet-reader | open | product | r5-storage | not yet built | no arrow/parquet dependency in ingest [V] | keep | P0; needed by m6-03, m9-01 [V]. |
| 34 | m2-07-id-mapping | closed | product | r5-storage | built (PR #158, #203) | crates/everygraph-ingest/src/ids/; bench/results/id-dictionary/ (2 files, rows ok) [V] | keep | 4 cases met officially (#34 comment) [V]. |
| 35 | m2-08-csr-build | closed | product | r5-storage | built (PR #215) | crates/everygraph-ingest/src/build/; `everygraph ingest` [V] | reopen candidate (or revise) | Non-speed criteria closed without evidence and not carried. See Notes. |
| 36 | m2-09-graph-semantics | closed | doc/spec | r5-storage | built (PR #145) | docs/spec/graph-semantics.md [V] | keep | Oracle part to m2-16 (closed); report identity checked (oracle/README.md:190) [V]. |
| 37 | m2-10-property-columns | closed | product | r5-storage | built (PR #213) | crates/everygraph-format/src/columns/ [V] | keep | Moves carried: weighted PageRank → m3-04 → m3-22:21; round trip → m2-06; zone maps → m7-04 [V]. |
| 38 | m2-11-in-adjacency | closed | product | r5-storage | built (PR #239) | in-adjacency built at ingest (PR #239) [I] | keep | 15 s target carried to m3-22:25 [V]. Scope boxes unticked in file by convention. |
| 39 | m2-12-artifact-cache | closed | product | r11-architecture | built (PR #216) | results in the container, eg-container § 6 [V] | keep | Moved items point to m8-01, which is closed and merged into m8-12 (#247) [V]: stale pointer. |
| 40 | m2-13-preflight-resume | open | product | r8-scale | partly built | estimate: crates/everygraph-ingest/src/build/estimate.rs:115; `ingest --dry-run` cli/src/ingest.rs:63, 109 [V]; no manifest or resume (grep) [V] | keep, revise | Issue text does not say the preflight half exists. |
| 41 | m2-14-verify | open | product | r7-trust | partly built (PR #212, #237, #269) | `everygraph verify`, format verify, columns/check.rs [V] | split | The Friendster time is a short exploratory run: do it and close. The huge-list guard is a codec safety item: own issue (§ 2). |
| 42 | m2-15-webgraph-feature | open | product | r5-storage | not yet built | no webgraph in crates (grep) [V] | defer | P2, optional feature. |
| 147 | m2-16-oracle-semantics | closed | tooling/infra | r7-trust | built (PR #153) | oracle SEMANTICS.md, corpus [V] | keep | 2/2 ticked [V]. |
| 165 | m2-17-zstd-fast-path | open | product | r5-storage | not yet built | ruzstd only (ingest Cargo.toml:19-21) [V] | defer | P2; a summary hint would close it cheaply. |
| 166 | m2-18-portability-lint-shared | open | tooling/infra | r7-trust | partly built | numerics box done (PR #210) [V]; portability list in clippy.toml of format, kernels, community, map, query (31 `std::fs` entries each) [V]; none in ingest or io [V] | keep, narrow | everygraph-ingest builds for wasm32 in CI (ci.yml:252-253) with no portability lint [V]. |
| 167 | m2-19-allocator-policy | open | product | r1-ooc | partly built (PR #214, #219) | page backend crates/everygraph-io/src/pages.rs [V]; no `mallopt`, no cgroup monitor (grep) [V] | keep | P0, missing from the m2-00 exit list; m3-10 waits on it without a Depends line [V]. |
| 168 | m2-20-archival-codec | open | product | r5-storage | not yet built | — | defer | Follows m1-16; does not carry m2-03's web-graph bound [V]. |
| 178 | m2-23-block-cache | closed | product | r1-ooc | built, not wired | core/src/block_cache.rs:494; io/src/read_pool.rs [V]; no product caller [V] | keep; revise ADR 0029 | Bytes criterion missed (ADR 0029:219-227) and moved to the performance pass (m3-22:29), though bytes do not depend on load [V]. |
| 179 | m2-24-bp-ordering | open | product | r5-storage | not yet built | no `--order` in cli/src/compact.rs [V]; unused `Dictionary::renumber` (m2-31 list) [V] | defer | P2. m1-14 and m4-04:17 speak of `compact --order` as the answer; it does not exist [V]. |
| 180 | m2-25-id-mapping-staged | open | product | r5-storage | not yet built | — | close or defer | Its target "3.6 B mappings < 60 s" is already met: map-3600m 34–37 s official (#34 comment; id-dictionary/20261125T220117Z) [V]. Only a speed-up remains (m3-22). |
| 187 | m2-26-core-math | closed | product | r7-trust | built (PR #210) | crates/everygraph-core/src/lib.rs:79 `math` [V] | keep | Met. |
| 188 | m2-27-counter-rng | closed | product | r7-trust | built (PR #210) | lib.rs:82 `rng` [V]; seed test moved to m4-01 exists: community/tests/leiden.rs:555 [V] | keep | Met. |
| 189 | m2-28-par-scatter | closed | product | r2-kernels | built (PR #201) | core/src/par.rs:524 `scatter`, :663 `zip_pieces` [V] | keep | 8/8 ticked [V]. |
| 190 | m2-29-fault-injection-io | open | tooling/infra | r7-trust | partly built (PR #212) | io/src/faults.rs; format/tests/faults.rs; io/tests/enospc.rs [V] | keep | Sweeps of ingest spills, dictionary and `persist` left [V]. |
| 191 | m2-30-fuzz-ci | open | tooling/infra | r7-trust | partly built (PR #212) | fuzz.yml (replay, campaigns, cron 02:17); 6 targets under crates/*/fuzz/ [V] | revise | "Why" (m2-30:6) says no workflow runs the target: false since #212 [V]. Left: codec canaries, corpus PRs. |
| 200 | m2-31-cleanup-audit | open | tooling/infra | a0-audit | partly built (PR #236) | size targets table in issue [V] | keep | Depends on m3-17 (M3, closed) [V]. |
| 204 | m2-21-range-maps | closed | product | r1-ooc | built (PR #216) | container/read.rs:378 `stable_range` [V] | keep | Two tier-2 review rounds in PR #216 comments [V]. |
| 205 | m2-22-single-writer-lock | closed | product | r5-storage | built (PR #216) | io/src/claim.rs:28, 87 (`ResourceBusy`) [V] | keep | CLI/Python mapping to R-7 left to m8-01/m6-01 (PR #216:50) [V]. |
| 226 | m2-32-large-sections | open | product | r8-scale | not yet built | `AdjacencyIndex::write() -> Vec<u8>` (index.rs:91) [V] | revise | Uses a 2 GiB threshold; DESIGN D2's limit is 1 GiB (seg_vec.rs:18) [V]. See § 2. |
| 238 | m2-33-signed-integer-ids | open | product | r5-storage | not yet built | — | keep | Changes the dictionary key type: decide before m2-36 [I]. |
| 246 | m2-34-build-columns | closed | product | r5-storage | built (PR #269) | entry_offset doc fixed (index.rs:285-288) [V]; degree profile → m6-09:18 [V] | keep | Columns are stored, but `run pagerank`/`degrees` refuse any graph with a weight column (cli/src/run.rs:245-250) [V]. |
| 263 | m2-35-random-read-probe | closed | lab | r1-ooc | built in lab (PR #293) | lab/m2-35-random-read-probe; pread pool adopted (io/src/read_pool.rs:6-7) [V] | keep | Exploratory only (PR #293:15) [V]. |
| 273 | m2-36-format-freeze | open | doc/spec | r5-storage | not yet built | — | revise | "Done when no open issue changes the bytes" (m2-36) conflicts with open m2-32, m2-33, m2-24, m3-29; add them as dependencies; make m8-08 depend on it [I]. |
| 282 | m2-37-columns-by-position | open | product | r12-interfaces | not yet built | `text::Column::Index` is internal only [I] | keep | Small. |

Notes (M2)
- **#35 m2-08, reopen candidate.** Closed under "official runs only when a number is
  published" (#35 comment) [V]. That rule covers speed. Three criteria are byte counts or
  byte identity, which CLAUDE.md § 3 allows as exploratory on a loaded machine:
  (a) "Out-of-core NVMe traffic for Friendster at 8 GB ≤ 90 GB": not measured (PR #215:40);
  (b) "with a budget at which the targets fit, no temporary data": shown on lj and orkut only
  (PR #215:42); (c) "same bytes for budgets 0.25–32 GB and 1–32 threads": shown on test
  inputs only (PR #215:39) [V]. m2-08's "Left after" sends Step 0, the radix sort, the
  per-phase profile and the raw-pointer A/B to m3-22, but m3-22:9 lists only the lj/orkut
  times and "Friendster targets not yet measured" (grep for radix, Step 0, SyncPtr, NVMe:
  none) [V]. The product build has never run on Friendster, not even exploratorily (no
  build result; the headline ingest rows are the lab prototype, headline.toml:85) [V].
  Exploratory lj 1.30–1.84 s and orkut 5.7–6.2 s miss ≤ 0.5 s and ≤ 1.0 s by 3–6× (PR
  #215:38) [V]. Promise 1 (ingest at the drive's rate) has no product evidence.
- **#178 m2-23.** The criterion "bytes no worse than the prototype (62.5 GB at 8 GiB)" was
  set on async Leiden; the product ran deterministic Leiden and read 304.7–330.7 GB
  (ADR 0029:219-220) [V]. These are not like for like (mode differs) [I], but the record
  moves a byte comparison into a speed issue (m3-22:29) [V].
- **Moved obligations that point at closed issues.** m2-01 and m2-12 point at m8-01 (closed,
  merged into m8-12 #247) [V]; m2-05's edge-type box is not marked as moved [V]; m2-03's web
  graph bound points at m2-20, which dropped it [V]. CLAUDE.md § 2 asks that every leftover
  moves to a named open issue.
- **Partly built open issues whose text does not say so:** m2-13 (preflight built), m2-30
  ("Why" is false), m2-18 (5 crates have the list). m2-14, m2-29, m2-31 do say so [V].
- **m2-25** has met its own acceptance target through #34; keep only if a speed-up is wanted.

## 7. Milestones M3–M4

### M3 · Engine and kernels

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 43 | m3-00-epic | open | doc (epic) | a0-audit | n/a | GAP-parity exit bar fails on orkut in the official run: GAP faster on PR 1.1x, CC 1.4x, SSSP f64 1.25x, BFS 5.4x; triangles absent (`references/20261127T023349Z`, bench/results/README.md:31-45) [V]. Friendster PR 2G: 1.47x vs 1.35x (semi-external run) [V] | revise | Exit bar is missed on every measured kernel; restate it or record the miss (owner decision). List the issues not in the exit list (Note 1). |
| 44 | m3-01-edge-map | closed | product | r2-kernels | built (PR #202) | `edge_map/` 6 sources, drivers [V engine Q1]; native=wasm32 hash in CI for PageRank, proof WCC, BFS (ci.yml:274-275, tools/check_wasm_toy.py:1-20) [V]; WCC 1.04x lab at 16 T (edge-map/20261127T062155Z: 0.0126 vs 0.0121 s) [V]; PR raw 1.10x lab (same file) [V] | keep | Done; PageRank overhead gap is owned by m3-22. |
| 45 | m3-02-planner | closed | product | r11-architecture | built, partly wired (PR #249, #254, #305) | `planner/`, `run::execute` [V]; Python only: CLI never calls the planner (cli/src/run.rs:370-383, no `planner::` in cli/src) [V]; cost constants still "exploratory" (planner/cost.rs:40-75) after the official `planner-*` rows exist (edge-map/20261127T062155Z) [V] | revise (or reopen) | Closed by a squash message, not a decision (Note 2). Acceptance "state on disk" regime has no code and no owner. |
| 46 | m3-03-semi-external | open | product | r1-ooc | partly built (PR #254) | `CompressedStream` [V]; on-demand reads [V]; alternation (compressed_stream.rs:190-206) [V]; ticked "direct mode chosen by the planner": no code (Note 3) [V]; SemiCore*, bound pruning, in-lists stream, io_uring: absent [V grep] | split | Official run misses both acceptance criteria (Note 3). Close the built part; one issue for SemiCore* + in-lists stream; the open dep blocks #60, #65. |
| 47 | m3-04-pagerank | closed | product | r2-kernels | built (PR #220); eigenvector not wired | `pagerank.rs` [V]; eigenvector not in run.rs Operation (run.rs:82-118, NAMES = 5 ops) [V]; f64 orkut 16 T 0.419 s compressed <= 0.5 s (edge-map/20261127T062155Z) [V] | keep | Correct; eigenvector exposure belongs to m6-01/m8-12; speed items in m3-22. |
| 48 | m3-05-components | closed | product | r2-kernels | built (PR #218); one-pass not used by run path | `components.rs` [V]; run.rs:824-827 `sample: true` in every regime [V]; orkut `cc` compressed 16 T 13.7 ms <= 20 ms (components-kcore/20261127T064455Z) [V] | keep, fix routing | Leftover "one-pass kernel declared to the planner" was sent to #45, which closed without it (Note 4). |
| 49 | m3-06-traversal | closed | product | r2-kernels | built (PR #220); SSSP, multi-BFS not wired | `traversal.rs`, `sssp.rs` [V]; SSSP absent from run.rs Operation [V]; BFS compressed 16 T 28.0 ms <= 30 ms (edge-map/20261127T062155Z) [V]; BFS with parents 5.4x GAP official [V] | keep | Correct; wiring SSSP is m7-02/m6-01; speed in m3-22. |
| 50 | m3-07-kcore-degrees | closed | product | r2-kernels | built (PR #218) | `kcore.rs`, `degrees.rs`, `buckets.rs` [V]; official orkut 16 T 0.397 s vs <= 0.3 s; Friendster 9.6 s <= 10 s (components-kcore/20261127T010952Z) [V] | keep | Orkut target missed, owned by m3-22 ("1.4-1.9x the lab", should cite the official 0.397 s). |
| 51 | m3-08-triangles | open | product | r2-kernels | not built | no kernel; kernels lib.rs:3-4 names "triangles" anyway [V]; no intersection primitive [V engine Q3] | keep | P1, needed by M3 exit and Graphalytics LCC; needs an intersection primitive first. |
| 53 | m3-10-no-oom-ci | open | tooling | r1-ooc | mostly built (PR #251) | `everygraph-memtest`, job `no-oom` (ci.yml:640-670) [V]; nightly failed 2026-11-27 and 11-28, passed 11-29, all at 3ca779a7 (Note 5) [V]; "Streamed" = raw `Stream` (memtest ops.rs:471-473), not the product stream [V] | revise | Real untracked-heap findings sit in failed nightly runs with no issue; the suite does not test the product's streamed source (D-02, D-09). |
| 54 | m3-11-determinism-ci | open | tooling | r7-trust | partly built (determinism crate) | grid over Raw/Heap/Mapped/Streamed(raw Stream) (determinism/src/lib.rs:374-379) [V]; SCC not in the grid (only `strong: false`, lib.rs:455) [V]; "Left" list in the file is accurate [I] | keep | Clear leftovers; add SCC to the grid. |
| 55 | m3-12-perf-tracking | open | benchmark | r7-trust | partly built (PR #250) | `bench/specs/references.toml`; official orkut run done: `references/20261127T023349Z` + validation `20261127T022357Z`, tabled in bench/results/README.md:17-45 [V]; text still says "Left: the official run" [V] | revise, merge #265 in | Stale progress text; "weekly run" acceptance contradicts once-per-milestone official runs (STATE.md) and no self-hosted runner. |
| 130 | m3-13-dataset-gaps | open | benchmark | r7-trust | not built | registry has only `synth-bipartite-300x200`, note "No real bipartite graph" (datasets/datasets.toml:266-278) [V] | keep (P2) | Small, independent; overlaps #24 on data (coverage § 5.2). |
| 142 | m3-14-harness-warmup-timeout | open | tooling | r7-trust | built (PR #144, #299) | first four items PR #144, tests harness.rs:751, 806 [V]; last item (helper safe from OOM killer) done by PR #299: helper in its own child cgroup, command in `run` [V PR #299 body] | close | Its one open item is done. |
| 169 | m3-15-segment-size-large-state | open | decision | r8-scale | not built | run.rs:356-358, 379-380 refuses every operation above 2^27 nodes and says "#169 lifts this limit" [V]; #169's scope is a measurement + ADR [V] | revise (raise priority) | Premise is wrong and the code points users at it (Note 6, D-03). |
| 192 | m3-16-metamorphic-oracle | open | tooling | r7-trust | partly built | relations R1-R3 for components/cores/degrees in `kernels/tests/metamorphic.rs`; SCC relations in `kernels/tests/scc.rs:200`; no oracle-side `metamorphic.rs` (everygraph-oracle/src has none) [V] | keep | The oracle family is not started; the kernel tests are a first slice. |
| 193 | m3-17-cargo-mutants | closed | tooling | r7-trust | built (PR #245) | `.github/workflows/mutants.yml`, `tools/mutants.sh`, `.cargo/mutants.toml`, CONTRIBUTING.md:152-168 incl. "never a correctness argument" [V] | keep | Done; scope boxes in the file are unticked (cosmetic). |
| 194 | m3-18-harness-statistics | closed | tooling | r7-trust | built (PR #284) | stats tests `everygraph-bench/tests/stats.rs` [V]; headline n=6 official run exists (headline/20261126T223356Z, 408 rows, repetitions 6) [V]; no A/A delta file (find: none) [V] | keep, fix routing | A/A delta calibration was said to move to #265, which does not list it (Note 7). |
| 195 | m3-19-harness-interleave | closed | tooling | r7-trust | built (PR #284) | test `an_interleaved_ab_of_two_binaries_reports_a_ratio_interval` (harness.rs:952) [V] | keep | Leftover is in #265's scope [V]. |
| 223 | m3-20-scc | closed | product | r2-kernels | built (PR #277); not in CLI | `scc.rs`; run.rs Components{strong}; Python; CLI hard-codes `strong: false` (cli/src/run.rs:191) [V]; tests over Csr, Compressed, raw Stream, 1/3/8 T (kernels/tests/scc.rs:159-180) [V]; official road 16 T 0.066 s vs 1-T Tarjan 0.071 s (scc/20261127T005526Z) [V] | keep | Correct; CLI is m8-15's; SCC unbounded memory is m3-32's. |
| 230 | m3-21-flaky-heap-test | open | tooling | r7-trust | partly built (PR #299) | 3 other flaky tests fixed by #299 [V]; the 4 named tests not re-checked here | keep | Method still open; not verified. |
| 240 | m3-22-performance-pass | open | benchmark + product | r2-kernels | partly built (PR #291, #339) | items ticked match result files (WCC 1.04x lab) [V]; BFS gap quoted as 1.33x GAP (exploratory) while official is 5.4x [V] | split | 15+ items incl. M2 build (#35), planner, block cache; update to official numbers (Note 8). |
| 255 | m3-23-milestone-close | open | doc/tooling | a0-audit | not built | no `docs/reports/M3.md` [I]; duplicates list matches community.txt (unite, Pieces) [V] | keep | Depends on #46/#240, which are not near done. |
| 264 | m3-25-memory-headroom | open | product | r1-ooc | not built | CLI budget = `--memory` whole (cli machine.rs:58-65) [V]; fixed 8 GB unknown budget (machine.rs:21, cost.rs:96) [V]; "warmed ahead" text (planner/document.rs:124) [V] | merge with #167's headroom items | Headroom rule is in m2-19 lines 15, 18, 19 too (Note 9). |
| 265 | m3-26-benchmark-validity | open | benchmark | r7-trust | mostly built (PR #250 + official run) | validation run `references/20261127T022357Z` 0 invalid [V]; reference table in bench/results/README.md [V]; text still "Left: the official orkut window" [V] | merge into #55 | Almost done; leftovers (-march=native variant, uk-2005, europe-osm, interleaved-vs-consecutive) fit #55. |
| 266 | m3-27-frontier-counters | closed | lab | r2-kernels | done (PR #278) | `lab/m3-27-frontier-counters/README.md` answer section [V] | keep | Answered with counts; S3 built by #291. |
| 286 | m3-33-harness-iteration-level | open | tooling | r7-trust | not built | "best of" still in 10 specs; one `reduce = "median"` (headline.toml:319) [V] | keep | Small; bench/results/README.md itself prints best-of numbers. |
| 290 | m3-28-ingest-first-pass | open | product | r1-ooc | not built | `Op::Ingest` still in `KNOWN` (memtest ops.rs:330-344) [V] | keep | Concrete fix of a known untracked-heap finding. |
| 295 | m3-29-plan-in-provenance | open | product + spec | r11-architecture | not built | `add_result` refuses operation/parameters in provenance (format container/result.rs:565-567) [V] | keep | P-9 is a ux-contract promise with no code. |
| 296 | m3-30-thrashing-refusal | open | product | r1-ooc | not built | no product code reads refaults (grep outside everygraph-bench: none) [V] | keep, add dep #167 | Threshold comes from m2-19's monitor experiment, but Depends lists #45 only [V]. |
| 297 | m3-31-storage-probe | open | product | r1-ooc | partly built | `everygraph_io::storage` exists (PR #249) [I issue text]; no read probe [I] | keep (P2) | Small; feeds #264. |
| 298 | m3-32-kernel-memory-bounds | open | product | r11-architecture | not built | SCC `bounded = false` (cost.rs:226-229) [V engine]; issue text not contradicted by code read [I] | keep | Needed for the "refuse before work" promise on SCC. |
| 332 | m3-34-test-compile-weight | open | tooling | none | not built | no `tests/all`, no sccache in workflows; dev opt-level 1 (Cargo.toml:95) [V] | defer | Development is paused; CI time is not on the critical path now. |
| 333 | m3-35-harness-zero-reference | closed | tooling | r7-trust | built (PR #336) | `s.median == v` exact match first, absolute diff for 0 (harness/report.rs:365-368) [V] | keep | Done. |
| 334 | m3-36-harness-oom-retries | open | tooling | r7-trust | partly built (PR #336) | no `retries` in .config/nextest.toml [V]; "20 consecutive green runs" not checked here | close after count | Only a CI-history count is left; it can be read from `gh run list`. |
| 343 | m3-37-readme-first-pass | closed | doc | r10-users | built (PR #342) | README.md 131 lines, no performance number, limits section (README.md:55-63) [V] | keep | Done; one README sentence is now contradicted by a result file (D-08). |

(M3 has 37 files: 00-23 and 25-37; there is no m3-24.)

#### Notes (M3)

1. **m3-00 exit criteria vs evidence.** The bar "every GAP kernel at least as fast as GAP on
   orkut and Friendster" is missed in the only official comparison: orkut, 16 threads,
   medians of 6, Everygraph/GAP = PageRank 0.505/0.456, CC 0.0181/0.0127, SSSP f64
   0.232/0.185, BFS with parents 0.0836/0.0156 (`bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`) [V].
   Triangles do not exist [V]. Friendster: no reference run. The epic's exit list omits
   #130, #142, #169, #223, #230, #290, #295-#298, #343 [V]; of these, #296 (thrashing) and
   #298 (memory bounds) carry the memory promise, so M3 can close with the promise open [I].
2. **#45 closed by accident and never reopened.** It closed at 2026-11-26T15:38:49Z
   [V gh], when PR #249 ("part of #45") merged: an earlier commit of the branch said
   `Closes #45`. STATE.md's lesson says to reopen such issues [V], and the coordinator
   instead re-pointed the ADRs ("ADRs 0004, 0010: point to the open issues after #45
   closed", 0a6043ce) [V]. Its "Left" list sends each item to an open issue, except:
   acceptance 2 (switch to the raw tier after the break-even on orkut and twitter-sym) has
   no owner; acceptance 4 names a "state on disk" regime that does not exist; and #48's
   leftover (Note 4). Also: the CLI does not use the planner at all [V], so acceptance 3
   ("never selects a plan that is then OOM-killed") holds only for Python. Verdict: revise
   the file to say "closed; these criteria moved to …", or reopen.
3. **#46 official run.** `bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`
   (revision 2510b9c1, official) [V]:
   - Friendster PageRank f32, 16 T, 10 iterations: in RAM 34.67 s; streamed 2G 51.00 s
     (1.47x), 4G 50.04 s (1.44x), 8G 46.82 s (1.35x). Target at 2G <= 1.35x: missed.
   - `rss_peak` 1,699,303,424 B at every limit; target <= 1.6 GB (the spec says GB,
     bench/specs/semi-external.toml:25-26): missed by about 6% (1.58 GiB) [V].
   - twitter-sym under 8G, PageRank: raw stream 26.82 s / compressed stream 14.36 s = 1.87x;
     target >= 4x: missed.
   - Cross-run, not like for like: #118 measured plain mmap of the compressed store at 2 GB
     at 4.31 s/iteration (epic text); the stream here takes 5.10 s/iteration. Different
     revisions and harness, so this is only a hint that the stream may not beat plain mmap
     [I].
   - Nothing in plan/, docs/ or README records these misses (grep for the file name finds
     only STATE.md's generic list) [V]. The ticked scope box "Buffered and direct modes
     chosen by the planner" has no code: the planner never chooses direct reads (no hit in
     planner/), and Python opens the data part buffered (`FileSource::open`,
     py/src/kernels.rs:114) [V].
   - Split proposal: close #46 on the built source with the misses moved to #240; new issue
     for SemiCore* and streamed in-lists/projection; drop io_uring (read_pool.rs:6-7 says the
     pread pool matched io_uring) [V]. The open #46 blocks #60 (m4-04) and #65 (m4-09),
     which need only the built `CompressedStream` [I].
4. **WCC one-pass in the streamed regime.** #48's "Left" sends "the one-pass kernel declared
   to the planner" to #45 [V]; #45's own "Left" list does not name it [V]; run.rs:824-827
   passes `sample: true` in every regime [V]; `WccOptions::sample` says false "is what a
   streamed source wants" (components.rs:49-51) [V]. Not a measured loss (see the
   correction at the top). Owner needed: #240 with a cold streamed A/B.
5. **Nightly no-OOM.** The scheduled `ci.yml` runs on 3ca779a7: 2026-11-27 and 11-28 failed in
   `a_long_search_finds_no_graph_where_untracked_heap_grows` (no_oom.rs:309), 11-29
   passed [V gh run 46003959049, 46143975098, 46262774964]. Slopes above the 1.0 B/node
   limit (no_oom.rs:43): dictionary 38.7 B/node (sparse ids, stride 2^20), hops/mapped
   1.64, sssp/mapped 1.06, verify 1.13, leiden/cached 1.19 B/node [V logs]. Extrapolation
   only: 38.7 B/node on Friendster's 65.6 M nodes is about 2.5 GB untracked [I]. No issue
   records them (grep plan/, STATE.md; gh issue search) [V]. The search uses a fixed seed
   (`0x5eed`, no_oom.rs:296) yet its outcome changed between nights at one commit: the
   check is not repeatable [V/I]. #53's acceptance (two weeks with zero findings) is far.
6. **#169 m3-15.** Its text: "It matters only for state arrays above 1 GiB (f32 state beyond
   2^28 nodes)" [V]. The code: `unsupported()` refuses every operation when nodes x 8 >
   1 GiB, so above 134,217,728 nodes nothing runs at any budget (run.rs:379-380,
   seg_vec.rs:18) [V], and the refusal tells the user "#169 lifts this limit"
   (run.rs:356-358) [V]. The drivers take per-node state as one slice
   (edge_map/mod.rs:245, 254; node.rs:404, 529; kcore.rs:109; view.rs:149 all cite #169)
   [V]. Revise: P1, scope = per-node state across segments in the drivers (or lift the cap
   on 64-bit native targets), with the A/B as the decision input. Same class: Leiden's
   `Column` is one allocation (#261) [V community.txt, column.rs:24].
7. **A/A delta calibration orphaned.** #194's status: "the A/A calibration of delta waits for the
   M3 window (#265 uses them)" [V]. #265 does not list it [V]; no delta file exists [V].
   #55's regression gate depends on it [V]. Owner: #55.
8. **#240 is a grab-bag.** It holds M2's build gaps (#35), the planner's 10% criterion,
   the block-cache D11 gate, reference comparisons and kernel gaps [V]. Its BFS line cites
   1.33x GAP (PR #220, exploratory) while the official row is 5.4x with parents [V]. Split:
   M2 build gaps; kernel gaps (with official numbers); planner calibration (with the
   official `planner-*` rows, which exist but did not replace the "exploratory" constants,
   cost.rs:40-75) [V].
9. **The memory-promise cluster** (coverage § 5.2): #167 m2-19, #53, #264, #296, #298, #290,
   plus #169 and #316. Overlaps [V texts]: the headroom rule is in m2-19 (lines 15, 18, 19)
   and in #264; the monitor is in m2-19 (lines 14, 22), #53 ("once m2-19 builds it") and
   #296; neither #53 nor #296 depends on #167. Proposal [I]: #167 owns allocator + headroom
   (take #264's headroom and "MemoryMax = budget" items); #296 owns the monitor and the
   refusal (depends on #167's experiment); #264 keeps the non-Linux probe and true advice;
   #53 stays the test harness; #290 and #298 stay concrete fixes; #169 joins the cluster
   as the hardest limit.
10. **Benchmark cluster** (coverage § 5.2): #55, #265, #240, #100 m8-03, #209 m8-11. #265's
   scope is done except four small items [V]; merge it into #55. Move #55's regression gate
   and dashboard to #100 [I]. Production Leiden has no row in the references spec: the
   official run has `leiden-lab`, `leiden-lab-det`, `leiden-gve`, `leiden-networkit`,
   `louvain-networkit` and no Everygraph Leiden [V], so #61 and #259's "against the
   same-machine references" have no product number yet.
11. Observation, not judged: the official semi-external rows record `load_start` one-minute
   averages of 4.8-16.3 while the spec's `max_load` is 1.0; the gate's settle check
   (`settle_busy_cores` 0.0) passed them [V]. The 1-minute average carries the previous
   repetition's load [I]. CLAUDE.md § 3 says "check the load average first"; whether the
   gate's rule matches that sentence is for r7-trust.

### M4 · Communities and hierarchy

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 56 | m4-00-epic | open | doc (epic) | a0-audit | n/a | lists #57,58,316,60,61,62,63,181,182,279,280,64,65,267,259 [V]; omits #260, #261, #302 [V] | keep | Exit list is coherent; P2 items outside it are fine. |
| 57 | m4-01-leiden-production | closed | product | r3-communities | built (PR #232); not wired | `everygraph-community` [V]; no Operation, no planner entry, no Python, CLI only `hierarchy::check` (cli/src/verify.rs:15) [V]; TSan covers Leiden (tools/check_tsan.py:9-15) [V]; aggregation is member-order in RAM, not the planned bucket one (aggregate.rs:13-17) [V] | revise | "Keep from the lab: sequential aggregation as the only aggregation" was dropped without an ADR (Note 12). |
| 58 | m4-02-weights-resolution | closed | product | r3-communities | built (PR #294); not wired | `weights.rs`; deviations written in "As built" [V]; weighted result cannot be stored (hierarchy/write.rs:67-71) [V] | keep | Departures are stated openly; storage is #302's. |
| 59 | m4-03-parallel-aggregation | closed (merged) | product | r3-communities | n/a | closure says "the sequential bucket aggregation is built by m4-01" and #59's GitHub comment "sequential two-pass aggregation is the one aggregation" [V]; code is member-order two-pass in RAM, buckets only out of core (#60, unbuilt) (aggregate.rs:13-17) [V] | revise | Closed on a false statement (D-06). Its speed targets are in #259 [V]. |
| 60 | m4-04-ooc-leiden | open | product | r3-communities | not built (lab only) | levels >= 1 are an in-RAM `Csr` (aggregate.rs:146-167, leiden.rs:610) [V community.txt]; no bucket aggregation in crates [V] | keep, fix deps | Largest open risk (DESIGN § 5.1). Depends on #46 as a whole; it needs only the built stream (Note 3). |
| 61 | m4-05-quality-gates | open | tooling + benchmark | r3-communities | partly built | modularity gates vs NetworkX/igraph in `community/tests/leiden.rs` (`modularity_is_within_the_gates_…`) [V #299 body]; no nightly quality table, no LFR/SBM [I] | keep | Reference tools overlap #55's spec; reuse it, add an Everygraph Leiden row (Note 10). |
| 62 | m4-06-hierarchy-artifact | open | product | r3-communities | built (PR #268) | `hierarchy/` store, check, `verify --deep` [V community.txt]; every "Left" item has an owner (#279, #281, #280, #259) [V] | close | Open state blocks #63, #279, #280, #281, #302 in next.py for no work (Note 13). |
| 63 | m4-07-map-hierarchy | open | product | r3-communities | built (PR #285); not wired | `community/src/map/` with typed `Kind` (map/mod.rs:51-63) [V]; left: lj layout-quality gap 7.6% and Friendster (#280) [V] | keep | One real open item (lj layout quality), plus #280. |
| 64 | m4-08-community-tools | open | product | r3-communities | not built | no NMI/ARI/VI code (grep) [V] | defer | P2; no user path for communities exists yet. |
| 65 | m4-09-label-propagation | open | product | r3-communities | not built | only an oracle reference `cdlp` (oracle/src/ldbc/spec.rs:93-99) [V]; no product kernel | keep, fix text | "our out-of-core Leiden already runs Friendster under 4 GiB" is the lab, not the product [V]; dep on #46 not needed for the in-RAM kernel [I]. |
| 181 | m4-10-per-region-jobs | open | product | r3-communities | mostly built (PR #285) | regions solved alone, committed in order [V issue + split.rs:6-11 per community.txt]; no per-region seed (no `seed` in map/split.rs) [V] | keep | Small leftover (seed per region, measurements). |
| 182 | m4-11-labelled-binning | open | product | r4-maps | not built | unsplit leaves stay leaves and are counted (`unsplit`, map/mod.rs:149, 474-484; split.rs:154-166) [V] | keep | Needed for "no untyped derived regions". |
| 259 | m4-12-performance-pass | open | benchmark + product | r3-communities | not started | items quote exploratory PRs #232, #268, #294 [V] | keep | Coherent; add the missing product Leiden reference row. |
| 260 | m4-13-relative-tolerance | open | lab/product | r3-communities | not built | absolute `TOLERANCE` table (leiden.rs:36-38, 312, 419) [V]; fast-mode gate relaxed to 0.19 on one graph, recorded here [V] | keep (P2) | Depends on #24's families. |
| 261 | m4-14-segmented-quotient | open | product | r8-scale | not built | `Column` = one allocation (column.rs:24) [V community.txt] | merge with #169 | Same limit class as the 2^27-node cap (Note 6). |
| 267 | m4-15-determinism-contract | closed | doc + product | r7-trust | built (PR #287) | ADR 0014 table (adr/0014:36-54) with tests per row [V]; det vs fast modularity (adr/0014:64-75) [V]; hysteresis row (adr/0014:53) [V] | keep | Done. One row is stale (D-12). |
| 279 | m4-16-community-summary-stats | open | product | r4-maps | not built | no category code in community (grep "categor": none) [V] | keep | Map labels need it. |
| 280 | m4-17-friendster-hierarchy | open | benchmark | r3-communities | not run | no product hierarchy result file (bench/results/hierarchy-shaping is the lab's M1-05) [V] | keep | Coordinator-window run; blocked only by #62's open state. |
| 302 | m4-18-weighted-hierarchy | open | product + spec | r3-communities | not built | `store` refuses weighted results (hierarchy/write.rs:67-71) [V] | keep | Clear scope. |
| 316 | m4-19-leiden-thread-budget | open | product | r1-ooc | not built | per-worker tables only grow (table.rs:55-59) [V community.txt]; no fallback [V] | keep | A D14/no-refusal gap; part of the memory cluster (Note 9). |

#### Notes (M4)

12. **Aggregation: the plan said one, the code has two.** m4-01 "Keep from the lab":
    "Sequential aggregation as the only aggregation, in every regime … One implementation
    then serves in-RAM and out-of-core runs" [V]. The lab evidence it cites: bucket
    aggregation faster in RAM on Friendster (74.8 s against 100.1 s; level-0 aggregation
    16.2 s against 28.5 s) [V issue text]. PR #232 built member-order aggregation in RAM and
    left buckets to #60 [V PR #232 body, aggregate.rs:13-17]. Its evidence compares
    two-pass with one-pass member-order, not member-order with buckets [V]. So the lab's
    "buckets are faster in RAM" result was set aside without a production A/B and without
    an ADR [V/I]. m4-03 was then closed saying the bucket aggregation "is built by m4-01"
    [V]. Fix the two texts; put the member-order vs bucket A/B in #259 or #60.
13. **#62 open with no work left.** Its "Left after PR #268" moves every item to #279, #281,
    #280 and #259 [V]. #281 m6-10 depends on #62 (m6-10 file, "Depends on") [V]; so do
    #63, #279, #280, #302 [V]. Closing #62 makes them ready in `plan/next.py` [I].
14. **Leiden has no user path, by structure.** `run::Operation` and the planner live in
    `everygraph-kernels`; `everygraph-community` depends on kernels (Cargo.toml:17) [V], so
    run.rs cannot dispatch Leiden. The CLI already depends on community (cli
    Cargo.toml:22) [V], so it could call Leiden directly [I]. #81 (`communities()`) and
    #247 (`run communities`) assume a path that no issue designs. This is a decision (where
    dispatch lives) with no owner [I].

### Wrong dependencies

- #296 m3-30 uses m2-19's monitor experiment for its threshold, but depends on #45 only [V].
- #53 m3-10's monitor item waits on #167 but does not depend on it [V].
- #60 m4-04 and #65 m4-09 depend on #46 as a whole; they need only the built
  `CompressedStream` (#46 keeps SemiCore*, in-lists, io_uring) [I].
- #63, #279, #280, #281, #302 depend on #62, whose scope is done (Note 13) [V].
- #255 m3-23 depends on #45 (closed) [V]: harmless, but #45's leftovers are not in #255.

### Scope done twice or owned twice

- Headroom and cgroup monitor: m2-19, #264, #296, #53 (Note 9) [V].
- Same-machine references: #55 (`references.toml` already runs GVE-Leiden, NetworKit
  Leiden/PLM-style Louvain, lab Leiden), #61 ("References with pinned versions: NetworKit …,
  GVE") and #57's moved item [V].
- Reference-run validity: #265 vs #55 (Note 10) [V].
- Segmented state: #169 (kernels) and #261 (Leiden) [V].
- Interleaved-vs-consecutive check: moved from #195 to #265 [V]; also implied by #55's gate.

### Facts in issue texts that are now false or stale

- m3-00: "The 2 GB exit criterion has no margin without m3-03 (1.35x through plain mmap)":
  with m3-03 built the official ratio is 1.47x [V].
- m3-03 "[x] Buffered and direct modes chosen by the planner" [V, no code].
- m3-12 "Left: the official run of the spec and the tables from it"; m3-26 "Left: the
  official orkut window" — both done 2026-11-27 [V].
- m3-15 "It matters only for … f32 state beyond 2^28 nodes" — the cap is 2^27 nodes for
  every operation [V].
- m3-22 BFS "1.33x GAP" — official 5.4x (with parents) [V].
- m3-10 "It runs every operation as the command line calls it … each mapped and
  streamed" — streamed is the raw `Stream`, and the CLI runs neither SSSP, Leiden nor the
  planner [V].
- m3-14 "The issue was reopened for the last item" — done by PR #299 [V].
- m4-01 "Sequential aggregation as the only aggregation"; m4-03 "is built by m4-01" [V].
- m4-09 "our out-of-core Leiden already runs Friendster under 4 GiB" — lab only [V].

### Not covered by the M3–M4 pass

- I did not re-check the four flaky tests of #230 or count CI runs for #334.
- I did not verify every exploratory number quoted inside issue texts (PR bodies), only
  those tied to a result file.
- #297 and #298: code state taken from the issue text and engine.txt, not re-read line by
  line.

## 8. Milestones M5–M9

Kinds: **prod** product, **lab**, **bench** benchmark, **infra** tooling/CI/packaging,
**doc** documentation or spec, **dec** decision, **proj** project (legal, funding, brand),
**epic**. Built: **built**, **partly**, **not yet**, **—** (no code by nature).

#### M5 · The map

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 66 | m5-00-epic | open | epic | r4-maps | — | 0/7 boxes | keep | Exit "1B-edge graph from a static URL" depends on #67, #69, #71, none started. |
| 67 | m5-01-layout | open | prod | r4-maps | not yet | `crates/everygraph-map/src/lib.rs:2-3` "the layout is #67"; lab `9f0476a5d069:lab/e-map` only | keep | On the headline's critical path; the tracer killed the heap layout under 16 GiB (DESIGN § 5.1). |
| 68 | m5-02-tile-format | **closed** | prod/spec | r4-maps | built | `crates/everygraph-map/src/egmap/*`, `docs/spec/egmap.md` v1.0; 11/11 boxes | **revise** (re-check) | The box "legend/metadata (graph name, counts, provenance, colour assignments)" is "Done as: chunked arrays", but egmap § 2.2 has no provenance keys, which the approved "About this map" needs (visual.txt C). m8-08 says `.egmap` bytes are frozen "by" this closed issue while #69, #70, #79, #196, #308 still plan byte changes. Open a freeze issue; do not reopen #68. |
| 69 | m5-03-tile-builder | open | prod | r4-maps | not yet | lib.rs "the builder is #69" | keep | Tracer: tile builder 29.1 GiB anon with 56 GiB; cut by timeout under 16 GiB. Must emit tiles in Hilbert order per zoom (writer needs increasing tile ids). |
| 70 | m5-04-search-index | open | prod | r4-maps | not yet | spec reserves `search.*` | keep | Small; after #69. |
| 71 | m5-05-viewer-core | open | prod | r4-maps | not yet | no TypeScript package in the repository; lab viewer `9f0476a5d069:lab/e-map/viewer/viewer.js` | keep | — |
| 72 | m5-06-viewer-ux | open | prod | r4-maps | not yet | previews only (`design/preview/style/viewer.html`) | **revise** | Colour by "a node property, PageRank/degree" needs per-node metric arrays that `.egmap` v1.0 does not define (coverage.txt § 4.1 c). Settle before the format freeze. |
| 73 | m5-07-edge-strategy | open | prod | r4-maps | not yet | `adjacency.*` arrays exist in the spec | keep | risk:high correct; static adjacency has no direction, weight or time (egmap § 5.3). |
| 74 | m5-08-live-mode | open (M7) | prod | r4-maps | not yet | — | keep | Depends on #91 (open). File prefix m5 vs milestone M7 misleads. |
| 75 | m5-09-static-export | open | prod | r4-maps | not yet | — | keep | — |
| 76 | m5-10-jupyter-widget | open (M6) | prod | r12-interfaces | not yet | — | **revise** | Says Python "can highlight … a result column", while `docs/api-sketch.md` § 3.8 says "a table's other columns are not used in 0.1" (visual.txt D). One of the two must change. |
| 77 | m5-11-perf-accessibility | open | infra | r10-users | not yet | — | keep | — |
| 78 | m5-12-honest-map | open | doc | r4-maps | not yet | — | **revise** | "A level … marked weak in the map's metadata" has no metadata key in egmap § 2.2. |
| 79 | m5-13-attribute-overlays | open (M7) | prod | r4-maps | not yet | — | **revise** | Acceptance "colour-by-category with no extra requests beyond tiles" contradicts the spec, which puts attributes in arrays (each chunk a request) [I]; needs an optional tile block or a relaxed criterion. |
| 121 | m5-14-design-system | **closed** | prod (assets) | r4-maps | built | `design/system/` (tokens, fonts, mark) | keep closed | 0/6 boxes ticked in the file although closed; the file does not say which PR built it. Hygiene only. |
| 196 | m5-15-summary-export | open | prod | r4-maps | partly (spec) | 1/7: egmap § 7 written | keep | — |
| 197 | m5-16-nonvisual-navigation | open | prod | r10-users | not yet | — | keep | — |
| 308 | m5-17-coordinate-precision | open | lab | r4-maps | not yet | — | keep, **do before the freeze** | f32 single global frame is a format limit (coverage.txt § 4.1 c). Cheap. |

Notes:
- **No owner for the `.egmap` freeze.** m8-08 names closed #68. Add an open issue
  "`.egmap` freeze" that lists what must be decided: element types (f64, signed,
  string/dictionary), a node → region array, per-node metric arrays, directed/weighted link
  arrays, provenance metadata keys, what a reader does with a known name and an unknown
  element code, section-table room, and #308's result (coverage.txt § 4.3).

#### M6 · Python and interop

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 80 | m6-00-epic | open | epic | r12-interfaces | — | — | keep | — |
| 81 | m6-01-python-api | open | prod | r12-interfaces | partly | 5/24 boxes; PRs #229, #305; `crates/everygraph-py` | **split** | 19 open boxes span reading, views, communities, queries, map. Split into "Python 0.1 core" (what 0.1 needs) and the rest, or the issue never closes. Also: `pagerank()` default fails above 2^27 entries on a multigraph (defect D-01). |
| 82 | m6-02-wheels | open | infra | r12-interfaces | not yet | — | keep | — |
| 83 | m6-03-arrow-interop | open | prod | r12-interfaces | partly | results already lent as Arrow C streams (`crates/everygraph-py/src/table.rs`, D19) | keep | Depends on #33 (Parquet reader, open). `pyarrow` is not a package dependency; `Table.to_arrow()` raises a bare `ModuleNotFoundError` without it [M]. |
| 84 | m6-04-in-memory-constructors | open | prod | r12-interfaces | not yet | — | keep | — |
| 85 | m6-05-import-export | open | prod | r5-storage | partly | `everygraph export` writes edges as Parquet/Arrow/CSV/JSON (`crates/everygraph-cli/src/export.rs`); no GraphML/GEXF/MTX, no `to_networkx` | keep | Depends on #67 only for coordinates; could split the non-map part earlier. |
| 183 | m6-09-api-gaps | open | doc | r12-interfaces | not yet | m6-09 itself says "the graph profile has none today" | **revise** | The graph profile has no building issue (coverage.txt § 3, 6). Give it one or put it in #81. |
| 281 | m6-10-communities-python | open | prod | r12-interfaces | not yet | `everygraph-py` does not depend on `everygraph-community` (`Cargo.toml`) | keep, **raise** | Story 1 of api-sketch (file → communities table) is not runnable in any front end. Blocked by the dispatch-below-community structure (`components.md` § 2); depends on #62. |

#### M7 · Queries and views

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 89 | m7-00-epic | open | epic | r2-kernels (no area names queries) | — | — | keep | See "areas" note at the top of issues.md. |
| 90 | m7-01-point-queries | **closed** | prod | r2-kernels | built (library) | PR #307; `crates/everygraph-query` | keep closed, **revise the file** | 0/9 scope boxes ticked in a closed issue; no "built by PR #307" line. Speed targets moved to #337 (said). Not reachable from CLI or Python. |
| 91 | m7-02-shortest-paths | open | prod | r2-kernels | not yet | no bidirectional BFS or Dijkstra in `crates/` | keep | P0 for M7; story 3. |
| 92 | m7-03-ooc-queries | open | prod | r1-ooc | not yet | `BlockCache` exists but has no product caller | keep | Depends on #178 (closed) and #29. |
| 93 | m7-04-views | open | prod | r11-architecture | partly | 4/10 boxes; PR #315; `crates/everygraph-query/src/views.rs`, `edge_map/view.rs` | keep | Python/CLI views, `save()`, the measured crossover (ADR 0010 "open") left. |
| 94 | m7-05-temporal | open | prod | r9-dynamic | not yet | — | keep | — |
| 95 | m7-06-duckdb-arrow | open | prod | r5-storage | not yet | — | keep | — |
| 96 | m7-07-distance-index | open | lab | r2-kernels | not yet | — | **defer** to M9 | P2, risk:high experiment not needed by M7's exit (p50 < 2 ms in RAM) (coverage.txt § 5.2). |
| 337 | m7-08-query-performance | open | bench | r2-kernels | not yet | holds #90's missed targets | keep, **raise** | Its idle run decides ADR 0004's fired trigger (2.1–2.5×, exploratory). |
| 341 | m7-11-stream-list-part | open | prod | r1-ooc | not yet | `Stream` uses the trait's default `list_part` (`edge_map/source.rs:185`) | keep | Small. |
| 87 | m7-09-subgraph-bridge | open | prod | r12-interfaces | not yet | — | keep | — |
| 88 | m7-10-tutorials | open | doc | r10-users | not yet | — | keep | Depends on seven issues; last of M7. |

#### M8 · CLI, docs and v0.1 launch

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 97 | m8-00-epic | open | epic | r12-interfaces | — | — | keep | — |
| 98 | m8-01-cli | **closed** | prod | r12-interfaces | built (part) | PR #231; file says unticked boxes went to #247 | keep closed | Hand-over recorded in the file. |
| 99 | m8-02-docs-site | open | doc | r10-users | not yet | — | keep | — |
| 100 | m8-03-public-benchmarks | open | bench | r7-trust | not yet | harness exists (`crates/everygraph-bench`) | keep | Overlaps #55, #265, #240, #209 (coverage.txt § 5.2); the cluster needs one owner of the protocol. |
| 101 | m8-04-showcase-wikipedia | open | prod | r4-maps | not yet | — | keep | — |
| 102 | m8-05-showcase-openalex | open | prod | r4-maps | not yet | — | keep | — |
| 103 | m8-06-showcase-blockchain | open | prod | r4-maps | not yet | — | keep | — |
| 104 | m8-07-paper | open | doc | r7-trust | not yet | — | keep | — |
| 105 | m8-08-release | open | infra | r12-interfaces | partly | 1/8 (repository public) | **revise** | Says `.egmap` bytes are frozen "by" closed #68; point it to a freeze issue. |
| 106 | m8-09-feedback-loop | open | infra | r10-users | not yet | — | keep | — |
| 122 | m8-10-legal-opinions | open | proj | **none** | — | owner's hands (CLAUDE.md § 8) | keep | No review area covers legal work. |
| 209 | m8-11-graphalytics-eligibility | open | bench | r7-trust | not yet | needs #51 (LCC) and #65 (CDLP), both open; graph500-30 (2^30 nodes) hits C1 (`cliffs.md`) | **revise** | "Every dataset" cannot pass while C1 refuses above 2^27 nodes: add the dependency on lifting C1, or narrow the dataset list. STATE.md: a goal beside 0.1, not a gate. |
| 247 | m8-12-cli-rest | open | prod | r12-interfaces | not yet | `cli/src/run.rs:370-383` no planner | **split** | It bundles "run through the planner" (small, removes two behaviours now) with `map`/`open`, which wait for #63, #69, #71. Split the planner part out and do it first. |
| 248 | m8-13-result-meta | open | prod | r12-interfaces | not yet | — | keep | — |
| 257 | m8-14-brand-files | open | proj | **none** | not yet | — | keep | No area; small. |
| 274 | m8-15-cli-directed | open | prod | r12-interfaces | not yet | `cli/src/run.rs:200-203` false reason "no graph file holds yet" | keep, **raise** | Today the CLI refuses PageRank on every directed file with a false reason (C27). Fold into the split part of #247. |
| 292 | m8-16-previews-follow-contract | open | doc | r10-users | not yet | — | keep | — |

#### M9 · After v0.1

| # | file | GH | kind | area | built | state in code (evidence) | verdict | reason |
|---|---|---|---|---|---|---|---|---|
| 107 | m9-00-epic | open | epic | a0-audit | — | ranked list stops at item 10; m9-13..18 unranked | **revise** | Rank the appended issues or split M9 into threads (coverage.txt § 5.3). |
| 52 | m3-09-centrality | open (M9) | prod | r2-kernels | not yet | — | keep, **split** | HyperBall fits the primitives (one scan per hop, order-free max) and could come right after 0.1; KADABRA betweenness is a different, random-access problem (algorithms.txt § 5). |
| 86 | m6-06-networkx-backend | open (M9) | prod | r12-interfaces | not yet | lab prototype `9f0476a5d069:lab/f2-python/.../nx_backend` | keep | Timing gated by #176. |
| 108 | m9-01-browser-tier | open | prod | r12-interfaces | not yet | `everygraph-wasm` is 6 lines | **revise** | "Optional WebGPU compute for layout" duplicates #112. |
| 109 | m9-02-mcp-server | open | prod | r12-interfaces | not yet | — | keep | — |
| 110 | m9-03-gql-subset | open | prod | r6-systems | not yet | — | keep | ADR 0021 amended: bridge to an engine. |
| 111 | m9-04-temporal-segments | open | prod | r9-dynamic | not yet | — | keep | — |
| 112 | m9-05-gpu-layout | open | lab | r4-maps | not yet | — | merge the WebGPU line of #108 into it | — |
| 113 | m9-06-desktop-app | open | prod | r12-interfaces | not yet | — | keep | Only issue with annotations/project files. |
| 114 | m9-07-u64-ids-server-scale | open | prod | r8-scale | not yet | — | **revise** | The real node limit today is 2^27 (C1), not 2^32. u64 ids are moot until per-node state can exceed one segment (#169 decides, no issue builds). Also NUMA here and in #309. |
| 115 | m9-08-sustainability | open | proj | **none** | — | — | **move** before 0.1 | ROADMAP's "three risks" item 3 says it "starts before the release"; the epic says "start early". Placement contradicts intent (coverage.txt § 5.1). |
| 116 | m9-09-domain-integrations | open | prod | r12-interfaces | not yet | — | keep | — |
| 117 | m9-10-statistical-rigor | open | lab | r3-communities | not yet | — | keep | — |
| 198 | m9-11-compaction-invariant | open | prod | r9-dynamic | not yet | — | keep | Ready by next.py (dep #44 closed) beside pre-0.1 work. |
| 199 | m9-12-dp-map-export | open | lab | r4-maps | not yet | — | keep | — |
| 309 | m9-13-server-cartography | open | prod | r8-scale | not yet | — | keep | NUMA shared with #114: name one owner. |
| 310 | m9-14-web-hyperlink-map | open | lab | r8-scale | not yet | 3.5 G-node graph is far above C1 | keep | — |
| 311 | m9-15-cells-end-to-end | open | lab | r4-maps | not yet | — | keep | — |
| 312 | m9-16-local-topological-view | open | prod | r4-maps | not yet | — | keep | The only issue with brushing between views (visual.txt B). |
| 313 | m9-17-resource-efficiency | open | infra | r7-trust | not yet | — | keep | — |
| 314 | m9-18-map-pipeline-resume | open | prod | r8-scale | not yet | — | keep | — |
