# The plan of F1's close

The F1 retrospective (Fable, 2026-12-08, on `dev` at 84e0ed94) judged F1 anew, as
`plan/issues/f1-12-close.md` (#429) asks. This file is its plan; the boxes of #429 track it.
Numbers are exploratory (loaded host).

## Measurements

- Product source lines: ingest 28,703; kernels 15,154; format 14,077; community 8,014;
  engine 7,382; cli 6,311; core 6,218; io 6,216; host 3,941; py 3,633; map 3,125;
  query 2,528. Test directories 67,060 lines; in-source tests 9,829.
- Largest files: `ingest/src/ids/build.rs` 2,836; `ids/tests.rs` 2,256;
  `kernels/src/edge_map/mod.rs` 2,176; `engine/src/planner/mod.rs` 1,880;
  `kernels/src/operation.rs` 1,872; `ingest/src/native/job.rs` 1,635;
  `host/src/message.rs` 1,543. Eleven functions of 150 lines or more (`planner::choose`
  318, `edge_map` `drive` 302).
- Tests: 1,327 in 67 binaries; 108 s wall, 836 CPU-s; 14 tests over 10 s hold 49 %.
- Line coverage: engine 96.3, format 95.8, core 95.7, community 95.3, io 94.5, query 93.4,
  kernels 93.0, ingest 92.9, host 92.5, map 92.5, cli 90.2 (py not counted from Rust).
- Mutants: ingest 6,903 (2,703 in `ids/`); format 3,571; kernels 2,932; community 1,725;
  map 1,352; engine 1,340; core 1,028; io 963; host 858; cli 688; query 664.
- Hosted CI: about 250 runner-minutes and 35 min a push run; failures only in platforms
  (22) and hand-started branch runs; none in lint, build, doc tests, wasm, readers,
  canary, nested, i686, release, oracle, MSRV, read modes, Miri, TSan.
- Merge gate: 16.4 min median before PR #784, 4.9–5.6 min after.
- Tokens since 12-05: 32 agents of 300 turns or more hold 53 % of cache reads; an agent's
  cost grows with its length. Reviews: 5.5 % of tokens.

## A. Design and code

- **A1 Names.** One name for several concepts: `Plan` 6 definitions, `Graph` 6, `Table` 7,
  `Column` 6, `Lists` 3, `Work` 2, `Holder` 2, `Counted` 3; names that say nothing alone
  (`Cannot`, `Then`, `When`, `Note`, `Named`, `Sheet`, `Rep`, `Use`, `Other`, `Made`…). One
  cross-crate rename pull request, alone, first; the table of names becomes a decision row.
- **A2 Large files and long functions.** Pure-move splits per crate (`operation.rs`,
  `edge_map/mod.rs`, `planner/mod.rs`, `ids/build.rs`, `native/job.rs`, `build/mod.rs`,
  `text/mod.rs`, `parquet/mod.rs`, `level.rs`, `message.rs`, `result.rs`, `identity.rs`,
  `sys.rs`); then `choose` in stages, separately.
- **A3 The build driver twice, the budget rule four times.** `cli/src/ingest.rs` and
  `py/src/read.rs` make the same calls; the default budget is resolved in four places.
  One `everygraph_host::build` and one `host::budget`.
- **A4 Visibility.** About 70 `pub` items used only in their crate, about 190 used outside
  only by tests; `unreachable_pub = "warn"`; `unused_pub.py` stricter; six `KEPT` items of
  F0 deleted or given a caller.
- **A5 `ids/` grew 47 % with no audit.** In F1 only moves; the audit, a spec page and a
  fuzz target of the dictionary in F2 (`f1-30-ids-mutation-audit`, #621).
- **A6 Small helpers written several times** into `everygraph-core`: `u64 → usize` index
  (7 functions, 27 inline), casts, SplitMix64 (5), hex (6), LEB128 (5 and 4; keep the
  checked reader), `pad8`, the page constant; `core::le` where reads are by hand; `SLACK`
  and `WIDTH = 80` once.
- **A7 Comments.** Pull request and lab citations, closed issue numbers, "provisional",
  measurement history in module docs: measurements to `docs/FINDINGS.md` or the ADR; one
  `# Errors` form.
- **A8 Code nothing links.** Delete `everygraph-wasm` until #108 and three unused
  examples; move `#[cfg(test)]` items out of product files.

## B. Tests

- **B1** Two tests set the wall time (80 s and 73 s); no slow test takes its size from
  `EVERYGRAPH_TIER` at `pr`. Size them first: it also sets the cost of the mutant audits.
- **B2** The engine's `planner` binary runs twice in every merge gate: keep one.
- **B3** The same-bits property is checked nine times: keep the drivers, the registry-wide
  kernels test, community weights, engine bits and determinism; delete the rest with
  mutant evidence. This closes #332's box.
- **B4** `memtest/tests/builds.rs` repeats `engine/tests/planner/builds.rs`: home the engine.
- **B5** The CLI asserts text the host asserts; host `map`, `keep`, `GraphFile` lack host
  tests.
- **B6** Hand cases into tables or properties (core `par`, `ids`; io allocation and memory
  probe; format damage cases and one fault mechanism; ingest time; engine choice and
  refusal cases; kernels and community groups).
- **B7** 42 in-source test modules over 60 lines move to `tests/all/`.
- **B8** Test helpers written several times go to `tests/support`, the oracle or fixtures.
- **B9** The heap tests count the test's own pool; a `coverage` nextest profile; seven
  ignored tests go to the long-run queue or are deleted; property failures saved
  everywhere.
- **B10** Gaps: `kernels/operation.rs` 71.5 %, `ingest/graph.rs` 78 %, parquet 82–84 %,
  `cli/graph.rs` 71 %; io `CallClock`, `TableWriter` output, "a query reads only its lists".

## C. Checks, CI and process

- **C1 One set of checks.** Every push: `gate.sh fast`. Before a pull request: the tests
  of the changed crates and their dependents at `pr` (`gate.sh changed`), the oracle when
  kernels, engine or memory accounting change. Every merge batch: `gate.sh merge` (5 min).
  Long-run queue, any hour: no-OOM sizes, fuzzing in rotation, mutants (changed lines and
  a crate in rotation), `gate.sh full --miri`, tier `release`. GitHub on every push: the
  three platforms with read modes, one clean Linux run of the gate lanes, the performance
  gate; Miri and TSan only when `unsafe` modules change. GitHub nightly and weekly: Miri
  and TSan, the oracle with Python references, no-OOM on a 16 GB runner, determinism,
  fuzzing, the matrix. Milestone close: everything, matrix, full mutants, coverage,
  dogfood. Release: everything on the tag, reproducible builds, wheels.
- **C2 Tools and workflows.** `ci.yml` calls `gate.sh full --only LANE` instead of 14
  hand-written jobs; read modes join platforms; a dispatch input `only=platforms`; the
  hand mode of `mutants.yml` for a whole crate goes; `tools/longrun.sh` replaces the
  scratch scripts; one host lock with two classes (gates and long runs, each on half the
  cores); a `coverage` profile; a per-test limit under Miri; the LDBC test graphs
  committed; a failed property prints its seed.
- **C3 Process.** An implementer hands over at about 250 turns or 250 k tokens of context;
  no agent waits on a run over 10 minutes. Lanes stay, sized by this cap. Merges in
  batches at each tick; one record commit per batch; small tool fixes together as one
  tools pull request per tick. Reviews one round, never skipped; fixes to the author.
  Models in one place (`CLAUDE.md` § 6), Fable allowed as implementer where a mistake is
  costly. Each review's verdict names its model and its must-fixes. Every brief names its
  gate runs and its time. The sweep gets an agent file and a trigger.
- **C4 Where rules live.** `CONTRIBUTING.md`: product principles, coding and test rules.
  `docs/checks.md`: every check, its cadence and place, the queue and the lock.
  `CLAUDE.md`: the coordinator's rules only. `docs/WORKER.md`: evidence, measurements,
  quality, pull requests; host facts to the local file. `.claude/agents/`: roles, no
  commands or paths. The directive goes once its open items are boxes. The coordinator's
  session runs in `/home/tux`: restart it inside the repository so the project's agent
  files and `.claude/settings.json` load. Memory keeps three notes; rules go to the
  repository. A permission proposal for the owner.

## D. F1 leftovers and the work area

- F1's exit needs the matrix run, the audit defects and #429; no open box of #711, #669,
  #700, #607 or #666 is needed for it.
- #711 → F2 (mutants to `f1-30-ids-mutation-audit`; budget accuracy to
  `f2-47-identifier-sketch-per-bin`; one-thread speed and the compressed sample to
  `f2-06-ingest-product`; late refusals and reservations to `f2-41-dictionary-leftovers`,
  P0, first ingest work of F2).
- #669: boxes 3 and 9 (engine mutants) stay in F1 as lane C5 b; previews (1, 4) with #700;
  the host fuzz path to `f2-42`; the reserve twice, the wrap and `info` to `f2-44`; the run
  without its kept copy to `f1-13-ledger-reclaim`.
- #700: redraw the previews with three digits in F1 (lane W); the rest needs the owner's
  eyes: F2.
- #607: two drives with #700; NaN in `top` and `degrees([])` to `f2-05`; `Values::array`
  to `f2-13-small-untracked-slopes`.
- #666 → `f2-21-cgroup-monitor`. #332: closed by the test lanes.
- Matrix: the validation and scale subsets now on `dev` and again on the closing commit;
  equal result hashes are evidence that the reorganization changed nothing.
- Work area: 28 tracked files name host paths outside records; a gate step fails on
  `/home/` outside `lab/`, `docs/research/`, `bench/results/`. One ignored `.env.local`
  with a committed example. On the host: 74 GB of unreferenced lab data (`data/csr`,
  `store-m113`, `store-m105`, `kron25`, `forest26`) to delete; `merge-wt/target` pruned
  weekly; the library kept outside git with an index `docs/research/library.tsv`; three
  uncited `lab/` directories deleted; the work area renamed.

## E. Lanes

Each code lane is two pull requests: **a** moves, visibility, shared helpers (no
behaviour, no test change); **b** tests and comments. Evidence for moves:
`tools/baseline.sh` hashes equal, the move check clean, the test list equal, the mutant
count equal. Evidence for tests: coverage not lower, the caught mutants hold the
baseline's set, each deleted test names the kept test that kills its mutants.

1. **Step 0, the coordinator:** leftovers moved (D); #429's met boxes ticked; session
   permissions checked and restart in the repository; the first matrix pass and the
   baseline mutant runs queued; stale data deleted.
2. **B0 baseline** (`tools/baseline.sh`, `bench/results/close/`): hashes of built `.eg`
   files, registry results, plan, `explain` and error documents, goldens. Opus medium;
   coordinator's read. Merges first.
3. **N names and crate set** (A1, A8, A4's `KEPT`), alone on `crates/`. Opus medium;
   coordinator's read.
4. Beside everything from B0 on: **T1 local checks** (`tools/`, nextest and mutants
   config, oracle LDBC graphs; C2 local, B2, host-path check, `gate.sh changed`; Opus
   high, review Opus high); **T2 hosted checks** (`.github/`, after N and T1; Opus high,
   review Opus high); **W work area and library** (Opus medium); **D1 development
   crates** (heap count by pool, saved property failures, shared helpers; Opus high,
   review Fable; before any **b**); **G dogfood** (Opus high, no files).
5. Crate lanes after N, six at once: **C1 core, io**; **C2 format**; **C3 ingest**;
   **C4 kernels, community, query, map**; **C5 engine** (a2: `choose` in stages, review
   Fable, may slip to `f2-26`); **C6 host, cli, py** (A3, goldens with a simulated 16 KiB
   page, B5). **a** by Opus medium or high with the coordinator's read; **b** by Opus high
   with an Opus high review.
6. Last: **R rules** (`CLAUDE.md`, `docs/WORKER.md`, `CONTRIBUTING.md`, `docs/checks.md`,
   `.claude/agents/` with a sweeper, `README.md`, `docs/STATE.md`; the directive deleted;
   the permission proposal), after T1 and T2; Opus high, check by Opus medium. Then the
   **close**: the second matrix pass and the baseline on the closing commit, mutant and
   coverage tables, `docs/reports/F1.md`, #332, #429 and #417 closed.

Days: 1 step 0, B0, N, then T1, W, D1, G; 2 the six **a** lanes, T2; 3 the **b** lanes, R;
4 the closing run and the report. Risks: a guarantee broken in the first matrix pass (its
fix first); slow ingest and community mutant baselines (use a shard); C6 a if the two build
drivers differ more than their calls show; every lane holds the 250-turn cap.
