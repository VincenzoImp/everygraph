---
title: Every phase reports progress and checks for a stop, on the command line and in Python
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** A long operation shows a running line for each phase and stops cleanly within the bound of C-4, on the command line and in Python, for every kernel and every map phase. The plan block before a long run (P-3) is printed by the rule of `B_PLAN`, never by a time.

**Context**
- `docs/ux-contract.md` § 4.2–4.4 (the running line, its states, what it may claim), G-5 to G-10 and G-21, C-4 (a check for a stop at chunk boundaries, at least every 64 MiB of input or 10^6 items of work) and P-3 (the plan block and the progress lines exactly when the operation is long, `B_PLAN` = 1 GB of counted work). The test hooks are in § 8: G-5 to G-9, G-10, G-21, C-4 to C-7.
- Today the engine reports only the start of a phase: `begin` in `crates/everygraph-engine/src/planner/build/mod.rs` (ingest phases). The kernels and the community crate emit no event inside a phase and do not check for a stop, so a long PageRank or Leiden run shows no running line and cannot stop before its end. No open issue held this: {{#f1-08-cli-planner}} pointed P-3 at {{#f1-34-explain}}, which closed without it; {{#m8-12-cli-rest}} and {{#f5-01-python-core}} assume the checks exist.
- A retired rule is still in the code: the command line prints a phase when it took 5 s (`LONG_SECONDS`, `crates/everygraph-cli/src/progress.rs`), and Python uses `T_PLAN` (`crates/everygraph-py/python/everygraph/_graph.py`). P-19 replaced `T_PLAN` = 5 s with `B_PLAN` (ux § 9).
- Production practice: DuckDB's progress bar from operator counts and `interrupt()` checked between vectors; Polars checks for interrupts between morsels.

**Design.** The executor owns progress and stops, so a kernel adds nothing but its unit of work.
- The frontier and scan drivers (`Plan::frontier_set`, the edge-map framework) and the community driver report `done` and `total` in the phase's own unit at chunk boundaries, and check the run's cancel flag there (C-4). A kernel that runs passes to convergence reports `pass N` (G-8).
- The same events reach the command line's renderer and Python's (one renderer, {{#f1-25-cli-python-shared-pieces}}); the running line is redrawn at most 4 times a second and at least once a second (G-10).
- In Python the chunk boundaries are where the engine asks Python whether a signal arrived (C-6).

**Acceptance criteria**
- [ ] A refusal names the machine's memory as the contract does ("61 GB", `rough_size`, as P-16 already prints with `message/memory.rs`), not "61.0 GB" (`size`): three places of `host/src/message/engine.rs`: `words`, the `above_machine` why and the Python headline (PR #828 and its review)
- [ ] `docs/ux-contract.md` § 3.5's example says "0.5 GB for buffers" where § 2.6 and the code say "500 MB": one form (PR #828)
- [ ] A test stops `run` while its result is kept and sees the stop block (PR #811 handles it, checked by hand; a signal sent on the phase line can arrive after printing starts, so no reliable test yet: a test-only pause or a slow keep)
- [ ] Every registry entry's phases emit `running` events with `done` in their own unit between the phase's start and its end; writing and checking phases too (G-21; a sequence check over recorded streams of every entry).
- [ ] A stop is checked at chunk boundaries in every kernel, Leiden and the map phases: an instrumented run counts the work between two checks and it never exceeds C-4's bounds (the C-4 test of § 8).
- [ ] The properties of G-5 to G-9 hold on recorded streams (percentages never fall, never 100 before the final event, no time left before G-7's thresholds or with no total), and the renderer's redraws follow G-10 under a fake clock.
- [ ] P-3 by counted work: with a fake registry entry just under and just over `B_PLAN`, no plan block and no progress, respectively both (the P-3 test of § 8); `LONG_SECONDS` and `T_PLAN` are gone.
- [ ] SIGINT during a long `run` and a `KeyboardInterrupt` during a long Python call give the stop block and exit status 130 (C-6, C-7); the graph object still answers a query afterwards.
- [ ] The harness measures the 2 s stop bound of C-4 on the tier-1 datasets on an idle machine: a bench spec records `stop_seconds` for a long `run` and a long ingest stopped at a random point, and `docs/FINDINGS.md` cites the result file (from m0-03-bench-harness, #4)
- [ ] The friction the dogfood of the F1 close found, each fixed or decided: a refusal while opening that names a loose rounded-up budget (web-Google kcore: 100 MB offered, 36 MB works; friendster components: three tries); `explain` with no `--top`/`--out`, so its budget can be wrong for the real command; `--top N` ranking by the last column (smallest groups, farthest nodes); no progress on long runs (friendster pagerank 4 min 22 s); the ingest plan's "needs peak" repeating the budget; RSS far above the budget with no word on file-backed pages; `info` not listing weight and time columns; SNAP's `# Directed graph` comment ignored; unread columns of a headerless file not reported; `run bfs NODE FILE` order; Python `progress="plain"`, `Table.write`, `explain` printing on stderr, resume notice, docstrings citing design sections; the communities summary without modularity; `--dry-run --json` also writing text to stderr

**Design reference.** `docs/ux-contract.md` § 4, § 5, P-3, C-4 to C-7; `design/preview/style/terminal.html` and `notebook.html` (the running line and the stop block).

**Depends on** {{#f1-01-engine-registry}}, {{#f1-14-python-from-registry}}, {{#f1-25-cli-python-shared-pieces}}
