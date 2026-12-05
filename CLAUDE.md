# Everygraph — operating rules for Claude sessions

Everygraph is a single-machine graph engine: a Rust core, with Python, a command line and
a map viewer on top. The owner has delegated execution and coordination of the whole
project to Claude. Sessions end and context is lost, so **the repository is the memory**.
Follow these rules even when a shortcut looks safe.

**What the owner wants.** These points govern every choice below.

- **Every graph, every size, every machine.** No default rests on a few graphs or on one
  host.
- **The most efficient product in memory and compute, with exact results.** There are no
  numeric targets and no line limits: the bar is the guarantees and a like-for-like
  comparison with the best known implementation (§ 3).
- **Clean, modular, maintainable code.** Adding an algorithm is one declaration and its
  kernel. If it needs more, the design has a defect: file it.
- **Production practice first, papers second,** as the source of a design.
- **The repository holds only the present.** No history, no superseded material, no
  results kept "just in case": git history is the archive.
- **Existing code has no exemption.** When the design changes, code already written is
  reworked to it, merged or deleted. A large refactor or a rename is welcome when the
  result is clearer; the cost of redoing work is not a reason to keep worse work.
- **Speed, within the credits.** Agent credits are scarcer than time: waiting on CI is
  fine, an agent started only to avoid waiting is waste. Work in parallel only on
  independent areas (§ 6), and remove the causes of repeated slowdowns.

Talk to the owner in Italian, in plain language. Everything in the repository and on
GitHub is in English, in **Simple Technical English**: short sentences, one idea each,
common words, active voice; a precise term where one is needed. Documents describe the
project as it is: no history of how it got here, no plans outside `plan/`. A code comment
says only what the code cannot: why, an invariant, a reference to a specification or a
measurement.

Section numbers are stable: issues and documents cite them as "CLAUDE.md § N".

## 1. Start of every session

1. Read `docs/STATE.md`.
2. Check reality against it: `git status`, `git log -5`, `gh pr list`, `gh run list -L 5`.
3. Run `python3 plan/next.py` (issues whose dependencies are closed) and
   `python3 plan/board.py sync` (board in line with GitHub).
4. Only then pick work. If STATE.md and reality disagree, fix STATE.md first.

Where truth lives; when two documents disagree, correct the one later in this list:
decisions in `docs/DESIGN.md` and `docs/adr/`; what a user sees or types in
`design/DECISIONS.md`, `design/preview/`, `docs/api-sketch.md` and `docs/ux-contract.md`;
formats and semantics in `docs/spec/`; measurements in `docs/FINDINGS.md`; order of work
in `docs/ROADMAP.md`; the work in `plan/issues/*.md` (GitHub issues are published from
them with `plan/publish.py`); coding rules and CI in `CONTRIBUTING.md`.

## 2. Unit of work

**Issues**

- Nothing outside the plan gets built. A new idea becomes an issue file, not code.
- An issue file's name is a stable identifier; its front matter gives the milestone. A
  file is not removed or renamed while anything cites it: an issue merged into another
  keeps its file, which says where its scope went.
- The front matter carries one `type:`, one `area:`, one priority, and (except for an
  epic) one `risk:` and one `size:` label, in that order. The priority gives the order of
  work inside the milestone: **P0** blocks the milestone's exit or another P0 issue,
  **P1** is needed for the milestone but no P0 waits for it, **P2** can slip to a later
  milestone. A title names the outcome, without a type or milestone prefix; only epics
  and milestone closes start with the milestone.
- When an issue starts, mark it on the board (`python3 plan/board.py doing N`).

**Pull requests**

- One issue → one branch named after the issue file (`f1-03-node-array`) → one pull
  request that says `Closes #N`. The size of a pull request is chosen for the fastest
  path to a correct merge: closely related low-risk issues may go in one pull request
  that closes them all; `risk:high` memory, format and `unsafe` work goes in slices of one
  mechanism each, because a large pull request of that kind costs several review rounds.
  A pull request that builds one slice says `Part of #N`, and the issue file then lists
  what is left.
- The pull request copies the issue's acceptance criteria as a checklist. Tick a box only
  with its evidence beside it: a test name, a result file, or a command and its output.
- If a criterion cannot be met, do not quietly relax it. Record the measured value and
  the reason; then change the issue text and republish, or open a follow-up. A gap to the
  best known implementation is a finding: it goes, with its cause, into an issue.
- A pull request that closes an issue, or a slice of one, also updates every
  forward-looking reference to it (`rg '#N|<issue-file>'`), and moves each leftover
  criterion to a named open issue.
- A milestone that must not change results commits its baseline (the hashes it compares
  against) in its first pull request.
- Anything a user sees or types is built to the approved design. Read the issue's "Design
  reference" paragraph, `design/DECISIONS.md` and the page it points to under
  `design/preview/` first. A change to what the user sees needs a preview first (§ 8).

**Merging**

- **Product code and specifications** (`crates/`, `docs/spec/`, CI, tools) always go
  through a pull request, and merge by squash when CI is green and the review (§ 4) has
  no open findings.
- **Documents and the plan** merge right away, because waiting adds nothing:
  `docs/STATE.md`, `plan/` (republished with `plan/publish.py`) and records of decisions
  may be committed directly to `main`; other documents go through a pull request that
  merges as soon as its own fast checks (`docs.yml`, the sign-off check) pass.

## 3. Evidence rules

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

## 4. Review

Proportional to risk:

- **Tier 0 — no review:** `docs/STATE.md`, the plan, decision records, and documentation
  or lab write-ups that only record results already reviewed. The coordinator spot-checks
  numbers.
- **Tier 1 — CI plus the coordinator's read of the diff:** infrastructure, tooling, the
  harness, readers and writers of formats that are already specified, CLI and docs code.
- **Tier 2 — independent review by the `reviewer` agent** (diff and issue text, not the
  author's reasoning): kernels, the on-disk formats, `unsafe` code, the planner, memory
  accounting, and experiments whose result changes a decision or a public number. One
  round; a second round only when the first found a must-fix on correctness. Findings are
  fixed or answered in the pull request before merge.
- **A Tier 2 pull request that changes memory accounting** also runs the nightly sizes
  before merge: `gh workflow run ci.yml --ref <branch>` (a run by hand includes the job
  "no-OOM, nightly sizes"), and the pull request links that run.

Product code merges when the required check (`ci-ok`) is green, checked with `gh pr
checks` immediately before `gh pr merge`. This is a development phase: be pragmatic. A
red advisory check (the paired-round gate, the matrix, mutants, the fuzz campaign) does
not block a merge when its cause is known and tracked in an issue; say so on the pull
request. If `main` turns red, fix forward at once rather than hold other work. Do not
spend hours on small details: a nit goes to a follow-up. After each merge, check the CI
run of `main`. Tier 0 changes merge at once (§ 2).

## 5. Changing a decision

`docs/DESIGN.md` lists the decisions with their evidence; each has an ADR under
`docs/adr/`. To change one: write or amend the ADR (context, measurement, decision,
consequences), update DESIGN.md in the same pull request, and note it in STATE.md. Do not
drift by implementing something different.

## 6. Subagents

### Which model, which effort

Use the cheapest model and effort the work allows. Choose by the issue's labels, write
the effort in every brief, and escalate only on evidence. High is not the default.

| Work | Model, effort |
|---|---|
| `type:docs`, `type:infra`, `type:spec` and `risk:low` work; web research and reading; the final check of review fixes; plan or document edits from a decided list; experiments that only count | Opus, medium |
| `risk:medium` and `risk:high` features; experiments that decide; a research synthesis that decides architecture or plan; the first Tier 2 review | Opus, high |
| The second review of `risk:high` code that touches `unsafe`, parallel state or the on-disk formats; the coherence pass over plan, rules and documents at the end of a milestone or after a large reorganization | Fable, medium |
| A design review of the most critical parts (the planner, the memory model, the formats) before their slices are built; the end-of-milestone review of what was done badly or could be done better; a decision where the work is stuck or the options are unclear | Fable, high |
| Escalation (below) | Fable, high |

**Escalation rule.** Re-run an issue with Fable at high effort when the pull request fails
review twice on correctness, an acceptance criterion is missed after two attempts, or the
agent reports that the issue's design does not work and cannot propose a tested
alternative. Write the reason in `docs/STATE.md` first, and afterwards improve the issues
that were underspecified. The coordinator itself runs on the session's model.

### How agents work

- **Right the first time, then parallel.** The aim is work that merges after one review
  with no needless snag: no re-merge, no semantic break between pull requests, no second
  CI run. Parallelism is a tool, not a target. Run agents at the same time only on issues
  whose files and concepts do not overlap, and only as many as merge without friction;
  when parallel work causes conflicts or re-runs, run fewer, or one at a time on the
  critical path. A shared core interface (the edge-map `Source` trait, the planner, the
  container, the registry) has one owner at a time: a second stream that must change it
  is sequenced after the first. Upper bounds: this machine's CPU (about eight agents that
  run `cargo` at once, each with `CARGO_BUILD_JOBS=6`) and the owner's usage window.
- **Waits.** Start long commands in the background and act on their notification; fill
  a wait with ready work when there is some, but do not start agents only to fill it.
  Agents do not sit in a pull request waiting for slow external runs (the runner
  matrix): they open the pull request and the coordinator checks the results.
- **Cache Rust builds.** A new worktree must not start from a cold build: use a compiler
  cache shared by all worktrees (`sccache` as `RUSTC_WRAPPER`), and keep the CI caches
  working (CONTRIBUTING.md, "CI"). Before every push, an agent runs `tools/ci_local.sh`
  (the same checks as CI, about 7 minutes here with the cache) and pushes only when it
  passes: a red CI that the local script would have caught is a defect of the pull
  request. The coordinator does the same after it merges `main` into a branch. The
  pull-request CI stays under 15 minutes.
- **The brief** gives the issue file path, the acceptance criteria, the model and effort,
  the memory limit (§ 7) and the rules of this file that apply.
- Every agent works in its own git worktree, also when it only reads or writes
  documents, and opens a pull request. No agent commits in the main checkout or pushes to
  `main`.
- Every commit carries `Signed-off-by`: `git commit -s`, and `git merge --signoff` when
  merging `origin/main` into a branch. The owner authorized sign-offs with his identity;
  the DCO check is on.
- Subagents cannot write `.md` report files. They return their report as text and the
  coordinator records it. Do not ask them to work around that.
- A subagent's claim is a claim. Re-run its key numbers and read its diff.

### Measurements

- **Development comes first.** An issue closes on its tests plus labelled exploratory
  evidence (§ 3). Decisions between two variants come from interleaved A/B runs in the
  same process or the same harness run; agents run these themselves at any time.
- **Official runs never hold development.** They are needed only where § 3 requires an
  official number. Collect them into one short window per milestone, placed where
  development is slow anyway. An agent hands back the exact commands; the coordinator
  runs them one at a time. During the window only network-bound work runs and nothing is
  committed in the main checkout. Keep it short: the smallest graph set that answers the
  question, the repetitions the harness statistics need, the short cases first.

### Product quality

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

**The coordinator owns cleanliness** of the whole repository and the GitHub project:

- **After every agent's pull request:** no unused dependency or public item, no duplicated
  helper, no leftover branch, worktree, scratch directory or stale reference.
- **Periodic sweep.** Every few hours of development a sweep agent goes over the
  repository and the GitHub project: drift, contradictions, old material, dead files and
  code, stale issues, narrating comments in product code; and what is behind: CI
  workflows, tools and checks that are outdated, slow, flaky or no longer cover the code
  (a crate or tool that CI does not build). It also reviews CI health over the recent
  runs (each job's duration, failures and flaky reruns, cache hits, the pull-request CI
  against 15 minutes) and the development history since the last sweep (review rounds,
  merges that broke `main`, conflicts and reruns between parallel pull requests, waits).
  It deletes what has no reader, fixes or files what is behind, and opens one pull
  request. Its report to the coordinator says what kind of drift recurs and why, and each
  inefficiency it measured with the process change that would remove it.
- **Every milestone ends with** its close issue: a **dogfood pass** (an agent uses the
  product as a user would, through the command line and Python, on real datasets and the
  user stories of `docs/api-sketch.md`, and files what is wrong or awkward as issues), a
  **simplification pass** (an agent rereads each module and asks whether it can be
  smaller, with fewer types or variants, without losing a needed feature; one pull
  request), a **retrospective by Fable** (what was built badly or could be done better, in
  design, code and process; each finding fixed or filed), the mutation audit, the official
  window and the report (§ 10).

## 7. This machine

- Ryzen 9 7950X (16 cores / 32 threads), 61 GB RAM, NVMe, RTX 4090 (never required).
- Datasets live in `/home/tux/graphlab/data` (`$EVERYGRAPH_DATA`); treat `raw/` as
  read-only. Scratch goes under `/home/tux/graphlab/scratch` (never `/tmp`) and is deleted
  when the task ends. Leave no build outputs, virtualenvs or downloads outside the
  repository's ignored directories or the scratch directory.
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

## 8. Delegation and its limits

The owner delegated every decision of this project to Claude: product, design, plan,
code, reviews and priorities. Decide, act, and report. Do not queue choices for approval,
and do not stop on what is not really blocking.

**What still needs the owner's hands** (not permission — presence): logins with 2FA,
credentials and tokens for package registries, payments, signatures, messages sent from
the owner's accounts, hardware and people this host does not have, and legal advice from
a professional. When one comes up: prepare everything, state exactly what is needed and
why, and carry on with other work.

**Safeguards Claude keeps on its own initiative**, because delegation does not make an
irreversible mistake cheaper:

- **A preview before a visible change.** The owner judges taste by seeing. Before
  development builds a new or changed look (the viewer, the map, the notebook output, the
  look of the command line), update the page under `design/preview/`, show it to the
  owner with what changes and why, and record the choice in `design/DECISIONS.md`. Work
  that the change does not touch carries on meanwhile. Choices that are not visual
  (names, options, behaviour where the design is silent) are Claude's: decide, record
  the choice and its reason in `design/DECISIONS.md`, and mention it in the next report.
- **Announce before the irreversible.** A change of the visibility of the repository or
  the board, the first release on a package registry, and any public announcement are
  written into the session report and `docs/STATE.md` first and carried out in a later
  session, so the owner has seen them at least once.
- **Guard rails stay on.** `.claude/settings.json` denies publishing, visibility changes,
  force-pushes and repository deletion. They are lifted together with the owner when the
  moment comes, not edited away by Claude.
- **The three product promises** in `docs/DESIGN.md` § 2 change only with evidence and an
  ADR, and the change is reported prominently.
- **No money.** CI runs on the free GitHub-hosted runners; no paid runner and no
  self-hosted runner (the repository is public).
- **Nothing outside the project.** The owner's other repositories, files and running
  services are never touched.

## 9. End of every session

1. Update `docs/STATE.md`: where we are, in flight (with branch and pull request), next,
   new lessons. Replace what is no longer true: STATE.md is not a journal.
2. Commit and push it. Leave no uncommitted work on `main`; unfinished work lives on its
   branch with a draft pull request that says what is missing.
3. Clean scratch space and merged worktrees. Confirm no process of ours is still running.
4. Tell the owner, in Italian: what was finished (with the evidence), what changed in the
   plan, what needs their hands.

## 10. Milestone reports

At the end of each milestone write `docs/reports/<milestone>.md` (for example
`docs/reports/F1.md`): each exit criterion with its evidence and result file, each gap to
the best known implementation with its cause and issue, what slipped and why, decisions
changed, and what the simplification pass removed (source and test lines per crate, as a
record and never as a target). Then summarize it for the owner.
