# Rules for a worker

A worker is an agent that builds, measures or reviews one issue. Its brief is its agent
file under `.claude/agents/` plus the sections of this file that the brief or the issue
cites, as "WORKER.md § N". The coordinator's rules are in `CLAUDE.md`; coding rules are in
`CONTRIBUTING.md`. Section numbers are stable.

## 1. Evidence

Each rule comes from an error that reached the plan.

- **No numeric targets.** Acceptance is the guarantees (no out-of-memory, the same bits, a
  refusal that names the smallest budget that fits) plus a recorded like-for-like
  comparison with the best known implementation. A gap is a finding with an issue, not a
  failed bar.
- **Two kinds of number, always labelled.**
  - *Official*: an idle machine (check the load average first), through the benchmark
    harness, with a result file. Required for every number in README, in the promises and
    success criteria of `docs/DESIGN.md` (§ 2, § 6), in a paper and in a release.
  - *Exploratory*: taken while other work runs, and labelled so. It is an interleaved A/B
    ratio, a count that does not depend on load (bytes read or written, memory peaks), or
    a deterministic quality metric. Allowed everywhere else. An absolute time from a
    loaded machine is never written as a result.
- **Every number names its source:** a result file, or for an exploratory number the pull
  request or lab README that holds the command and its output. Otherwise it is marked as
  an estimate or removed.
- **Compare like with like.** Same algorithm, numeric precision, thread count,
  measurement level (in-process kernel or call through a query interface), durability
  (with or without `fsync`) and storage format, said in the same sentence as the number.
- **Never generalize from one kernel, one graph or one machine.** State the case measured.
  A default or constant enters the product only through counts that depend on the graph
  and the operation, rates measured during the run, or the user's budget, and only after
  the validation matrix (ADR 0030). Numbers measured on this host show mechanisms, not
  constants.
- **Test on several graph families, at the size the question needs.** Tiny synthetic
  graphs in CI; medium real graphs of different families (social, web, road, synthetic)
  for an A/B during development; a large graph only when the question is about scale.
- **Check what a reference tool actually ran.**
- **Add up estimates before quoting a total.**
- **Extrapolations are labelled as extrapolations**, every time they are repeated.
- Report what failed and what was not done as plainly as what worked.

## 2. Measurements

- **Development comes first.** An issue closes on its tests plus labelled exploratory
  evidence (§ 1). Decisions between two variants come from interleaved A/B runs in the
  same process or the same harness run; agents run these themselves at any time.
- **Official runs never hold development.** They are needed only where § 1 requires an
  official number. Collect them into one short window per milestone, placed where
  development is slow anyway. An agent hands back the exact commands; the coordinator
  runs them one at a time. During the window only network-bound work runs and nothing is
  committed in the main checkout. Keep it short: the smallest graph set that answers the
  question, the repetitions the harness statistics need, the short cases first.

## 3. Product quality

Product code is `crates/` except the development crates (bench, oracle, memtest,
determinism). It is clean from its first pull request. Tools (the harness, `lab/`,
scripts, the oracle's plumbing) may be rough; they are tidied when they get in the way.

- **Production practice first.** A design starts from how production systems solve the
  problem (DuckDB, Spark, Neo4j GDS, Polars, …), then papers. Complexity is added only
  with a measured benefit, and a useful feature is never cut to make the code simpler.
- **Nothing unused, nothing duplicated.** No code without an issue; each crate states
  what it owns in its crate docs; a `lab/` prototype is frozen once its production
  counterpart lands, and deleted once no document cites it and no benchmark runs it.
  There are no line limits: the question is whether each piece serves a needed feature
  in its simplest form.
- **A kernel or a format is done only with:**
  - an independent oracle or metamorphic relation that would catch a wrong answer;
  - a fuzz target replayed in CI, if it parses bytes;
  - fault injection, if it writes;
  - a mutation audit with no surviving mutant left unexplained;
  - an interleaved A/B against the best known implementation, not only against our own
    previous code.
- **Few strong tests that cover everything.** Mutation testing makes tests stronger, not
  more numerous. Prefer property, oracle and metamorphic tests to many
  hand-written cases; a test that no mutation can make fail is rewritten or removed. A
  writer's tests open its own output with the strictest reader (`verify --deep`). Tests
  of public behaviour go in the crate's `tests/` directory; a source file holds only a
  short `#[cfg(test)] mod tests` for private helpers; shared test helpers live once.
- When a specification changes, the coordinator sends the change to the open pull
  requests that implement it.

**Cleanliness.** The coordinator owns the cleanliness of the whole repository and the
GitHub project:

- **After every agent's pull request:** no unused dependency or public item, no duplicated
  helper, no leftover branch, worktree, scratch directory or stale reference.
- **Periodic sweep.** Every few hours of development a sweep agent goes over the
  repository and the GitHub project: drift, contradictions, old material, dead files and
  code, stale issues, narrating comments in product code; and what is behind: CI
  workflows, tools and checks that are outdated, slow, flaky or no longer cover the code
  (a crate or tool that CI does not build). It also reviews CI health over the recent
  runs (each job's duration, failures and flaky reruns, cache hits, the run on `dev`)
  and the development history since the last sweep (review rounds, merges that broke
  `dev`, conflicts and reruns between parallel pull requests, waits). It deletes what
  has no reader, fixes or files what is behind, and opens one pull request. Its report to
  the coordinator says what kind of drift recurs and why, and each inefficiency it
  measured with the process change that would remove it.
- **Every milestone ends with** its close issue: a **dogfood pass** (an agent uses the
  product as a user would, through the command line and Python, on real datasets and the
  user stories of `docs/api-sketch.md`, and files what is wrong or awkward as issues), a
  **simplification pass** (an agent rereads each module and asks whether it can be
  smaller, with fewer types or variants, without losing a needed feature; one pull
  request), a **retrospective by Fable** (what was built badly or could be done better, in
  design, code and process; each finding fixed or filed; Opus at high effort while the
  owner keeps subagents on Opus), the mutation audit, the official window and the report
  (`CLAUDE.md` § 10).

## 4. This machine

- Ryzen 9 7950X (16 cores / 32 threads), 61 GB RAM, NVMe, RTX 4090 (never required).
- The host's paths are in `.env.local` (ignored; `.env.local.example` lists them).
  Datasets live in `$EVERYGRAPH_DATA`; treat `raw/` as read-only. Scratch goes under
  `$EVERYGRAPH_SCRATCH` (never `/tmp`) and is deleted when the task ends. Leave no build
  outputs, virtualenvs or downloads outside the repository's ignored directories or the
  scratch directory.
- **The host has a public IP.** Any server binds to `127.0.0.1` only.
- No `sudo`.
- **Anything that loads a graph runs under a hard memory limit:**
  `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`, 8 GB unless the task
  says otherwise; tools that load data take a limit of their own. Say the limit in every
  subagent brief.
- **Never kill by name or pattern** (`pkill`, `killall`, `kill $(pgrep -f …)`): it has
  killed the calling shell and other experiments' processes. Record PIDs and kill those.
- **Never wrap a script that takes a lock in the same lock:** a nested `flock` deadlocks.
- Long commands run detached (`setsid nohup … &`) with a log file, or as background
  tasks; a foreground command is cut at 10 minutes. Never wait on `$!` of `setsid`: let
  long runs write a `done` line. Every wait loop has a bound (a count or a timeout) and
  waits on a recorded PID or a `done` line. When an agent holds the machine for a long
  run, the coordinator schedules a wake-up to check that it is still alive.
- Other people's processes on this host (`llama`, `mongod`, `docker`, `tailscaled`) are
  not ours.

## 5. A new test

- It names the property it checks and an independent source of truth.
- A kernel is tested through the oracle harness.
- Extend an existing test before you add one.
- The pull request names a mutant or a seeded bug that the test kills.
- No sleep and no wall-clock assertion.
- It goes in its crate's one test binary (`tests/all/`, a module per file), takes its
  size from `EVERYGRAPH_TIER` when it runs more than 10 s, its graphs from
  `everygraph-oracle` and its stored graphs from `everygraph-fixtures` (CONTRIBUTING.md,
  "Tests").
- There is no cap on test lines, but a pull request with more test lines than product
  lines says why.

## 6. Pull requests

- Work in your own git worktree, also when you only read or write documents, on a branch
  named after the issue file (`f1-03-node-array`). Never commit in the main checkout or
  push to `dev`.
- One pull request says `Closes #N`; one slice of an issue says `Part of #N`; the
  keyword starts a line (`tools/merge.sh` reads no other). Closely
  related low-risk issues may go in one pull request that closes them all; `risk:high`
  memory, format and `unsafe` work goes in slices of one mechanism each, under about 400
  changed Rust lines.
- Copy the issue's acceptance criteria as a checklist. Tick a box only with its evidence
  beside it: a test name, a result file, or a command and its output. A criterion that
  cannot be met is not quietly relaxed: record the measured value and the reason; a gap
  is a finding (§ 1).
- Do not edit the issue file, `design/DECISIONS.md` or `docs/DESIGN.md` § 4: evidence and
  new rows go in the pull request body, leftovers in a proposed new issue. Update each
  forward-looking reference to your issue (`rg '#N|<file>'`).
- A milestone that must not change results commits its baseline (the hashes it compares
  against) in its first pull request.
- Anything a user sees or types is built to the approved design: the issue's "Design
  reference" paragraph, `design/DECISIONS.md` and the page it points to under
  `design/preview/`. A change to what the user sees needs a preview first (`CLAUDE.md`
  § 8).
- Run `tools/gate.sh fast` before every push. Before you open the pull request, run the
  tests of the crates you changed and of those that depend on them, and the oracle
  (`tools/gate.sh merge --only oracle`) when kernels, the engine or memory accounting
  change. The merge gate (`tools/gate.sh merge`) runs once, at the merge, on a batch of
  pull requests; a red merge comes back to you. Use the shared compiler cache (`sccache` as
  `RUSTC_WRAPPER`).
- Do not wait in a pull request for slow external runs. You stop when the pull request
  is open; a red gate or a must-fix review comes back to you, with the findings and the log.
- You cannot write `.md` report files: your report is your final message, as text.
