---
title: The CLI through the planner and the registry: directed files, weights, threads
milestone: F1 · Foundations
labels: type:feature, area:cli, P0, risk:low, size:M
---
**Goal.** `everygraph run` plans every operation through the engine, as Python does, and runs what the registry offers. The refusals with false reasons go.

**Context**
- The CLI bypasses the planner: `crates/everygraph-cli/src/run.rs` l. 370–383 always runs `Compressed::mapped` with default settings, with 15 `Operation` sites of its own (r11 synthesis § 3.1 fact 5; REPORT § 3.3 "Plans first … says exactly why" fails).
- D-14: CLI threads are every hardware thread (`cli/src/machine.rs` l. 68–72); the approved default and Python use physical cores (`design/preview/choices.md` l. 28).
- D-16: the CLI refuses `run pagerank`/`kcore` on every directed file and `bfs --direction in|both`, saying the file lacks the in-adjacency (`cli/src/run.rs` l. 200–203, 362, 370–383), although ingest writes it by default (`ingest/src/build/transpose.rs` l. 21–22). #274 (directed files in the CLI) is merged here.
- D-17: the CLI refuses PageRank and degrees on every graph with a weight column and has no `--no-weight` (`cli/src/run.rs` l. 245–251); `docs/api-sketch.md` § 2.4 defines `--weight NAME` / `--no-weight`, default weighted.
- The CLI part of #247 that needs the planner is here. `map`, `open` and `doctor` stay in {{#m8-12-cli-rest}}; the query commands are exposed by {{#f2-07-expose-kernels}}; the out-of-core query path comes with {{#m7-02-shortest-paths}} in 0.2; `--events` is {{#v02-01-cli-events}}'s.

**Design.** The CLI is a thin front end over the engine: parse (options derived from the registry, {{#f1-01-engine-registry}}), plan ({{#f1-07-planner-v2}}), show the plan or refusal (`docs/ux-contract.md` § 3), run, print the result ({{#f1-02-result-model}}). No per-operation code in the CLI. Threads default to physical cores. Weights follow `docs/api-sketch.md` § 2.4.

**Acceptance criteria**
- [ ] `rg 'Compressed::mapped|Operation::' crates/everygraph-cli/src` finds nothing
- [ ] For each operation, CLI and Python give the same result bits and the same plan on the same file and budget (a test over the registry)
- [ ] D-16: `run pagerank`, `run kcore` and `run bfs --direction in` and `both` work on a directed file with in-lists (CLI tests)
- [ ] D-17: on a graph with a weight column, `run pagerank` uses it, `--no-weight` ignores it, and `run degrees` reports the `weighted` column (CLI tests)
- [ ] D-14: the default thread count is the physical core count (a test with the probe stubbed)
- [ ] `--dry-run` and `explain` print the plan of {{#f1-07-planner-v2}}

**Design reference.** `docs/api-sketch.md` § 2.4, § 5.1–5.4; `docs/ux-contract.md` § 3 and § 6; `design/preview/cli.md`; `design/preview/choices.md` (threads).

**Depends on** {{#f1-01-engine-registry}}, {{#f1-07-planner-v2}}
