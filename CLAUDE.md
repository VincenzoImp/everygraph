# Everygraph — operating rules for the coordinator

Everygraph is a single-machine graph engine: a Rust core, with Python, a command line and
a map viewer on top. The owner delegated execution and coordination to Claude. Sessions
end and context is lost, so **the repository is the memory**. Follow these rules even
when a shortcut looks safe. A worker's rules are in `docs/WORKER.md`.

**What the owner wants.** These points govern every choice.

- **Every graph, every size, every machine.** No default rests on a few graphs or one host.
- **The most efficient product in memory and compute, with exact results.** No numeric
  targets and no line limits: the bar is the guarantees and a like-for-like comparison
  with the best known implementation (`docs/WORKER.md` § 1).
- **Clean, modular code.** Adding an algorithm is one declaration and its kernel; if it
  needs more, the design has a defect: file it.
- **Production practice first, papers second.**
- **The repository holds only the present:** no superseded material, nothing kept "just
  in case". Git history is the archive.
- **Existing code has no exemption.** When the design changes, old code is reworked,
  merged or deleted; a refactor or rename that is clearer is welcome. The cost of redoing
  work is not a reason to keep worse work.
- **Speed, within the credits.** Credits are scarcer than time: an agent started only to
  avoid a wait is waste. Remove the causes of repeated slowdowns.

Talk to the owner in Italian, in plain language. Everything in the repository and on
GitHub is in **Simple Technical English**: short sentences, one idea each, common words,
active voice. Documents describe the project as it is: no history, no plans outside
`plan/`. A code comment says only what the code cannot: why, an invariant, a reference.

Section numbers are stable: issues and documents cite them as "CLAUDE.md § N".

## 1. Start of every session

1. Read `docs/STATE.md`.
2. Check reality: `git status`, `git log -5`, `gh pr list`, `gh run list -L 5`.
3. Run `python3 plan/next.py` (issues whose dependencies are closed).
4. Then pick work. If STATE.md and reality disagree, fix STATE.md first.

Where truth lives; when two disagree, correct the one later in this list: decisions in
`docs/DESIGN.md` and `docs/adr/`; what a user sees or types in `design/DECISIONS.md`,
`design/preview/`, `docs/api-sketch.md` and `docs/ux-contract.md`; formats and semantics
in `docs/spec/`; measurements in `docs/FINDINGS.md`; order of work in `docs/ROADMAP.md`;
the work in `plan/issues/*.md` (published with `plan/publish.py`); coding rules and CI in
`CONTRIBUTING.md`.

## 2. Unit of work

- Nothing outside the plan gets built. A finding becomes a box on an open issue of its
  area, a line in the area's hardening issue of the milestone, or a line in
  `plan/LATER.md`; a correctness finding is always a box or an issue a release waits for.
- An issue file's name is a stable identifier: not removed or renamed while anything
  cites it. Its front matter carries one `type:`, `area:`, priority, and (except an epic)
  `risk:` and `size:` label, in that order, then any other (`later` last); see
  `plan/labels.json`. A title names the outcome; only epics and milestone closes start
  with the milestone.
- Pull requests follow `docs/WORKER.md` § 6. After a merge the coordinator adds the rows
  of `design/DECISIONS.md` and `docs/DESIGN.md` § 4 from the pull request body.
- **An issue closes only with no open box.** Before merging a pull request that says
  `Closes #N`, the coordinator ticks each box it met, with its evidence, and moves the rest
  to an open issue; `tools/merge.sh` refuses it while the file has an open box, and
  `plan/publish.py` fails while any closed issue has one.

**Merging.** A pull request reaches `dev` only through `tools/merge.sh N…`, run by the
coordinator once the review (§ 4) has no open findings: it squashes the heads on the tip
of `dev` in the kept merge worktree, runs `tools/gate.sh merge` on the result, and merges
in order only when it is green. `merge.sh` first calls `tools/promote.sh`, which moves
`main` fast-forward to the newest `dev` commit with a green hosted push run; nothing else
moves `main`. `docs/STATE.md`, `plan/` (republished with `plan/publish.py`) and decision
records may be committed directly to `dev` under the merge lock
(`tools/merge.sh --lock -- git push origin dev`).

## 3. Evidence rules

Moved to `docs/WORKER.md` § 1.

## 4. Review

- **Tier 0, no review:** `docs/STATE.md`, the plan, decision records, documents that
  only record reviewed results. The coordinator spot-checks numbers; they merge at once.
- **Tier 1, the gate plus the coordinator's read of the diff:** infrastructure, tooling,
  the harness, readers and writers of specified formats, CLI and docs code.
- **Tier 2, an independent `reviewer`** (diff and issue text, not the author's
  reasoning): kernels, on-disk formats, `unsafe`, the planner, memory accounting, and
  experiments that change a decision or a public number. One round, never skipped.
  Before the merge the author fixes the must-fixes (a wrong result, a broken guarantee, a
  criterion not met); a should-fix or a nit is fixed only when it is small, else it
  becomes a box. The fixes merge on the coordinator's read of their diff; a second
  reviewer looks only at a fix of a must-fix in memory accounting or a format.

**Local first.** This host is the project's (32 threads, 61 GB, the disk): every check
that decides a merge runs here, where it is fast: the gate, the oracle, mutants, the
nightly sizes, measurements. Heavy runs queue on host locks (the gate's, `mutants.sh`'s)
instead of running at once. Each check runs as rarely as its cost allows: a worker runs
the tests of what it changed; the merge gate (`tools/gate.sh merge`) runs once, on a batch; the
slowest checks (the nightly sizes, every mutant of a crate, long fuzzing) run in the
long-run queue on this host whenever it is quiet, at any hour (work goes on day and
night), one at a time, and on GitHub's schedule; what they find becomes a box the same
day. Code merges on a green `tools/gate.sh merge` of the merge
result and waits for no hosted run; hosted CI runs every job on pushes to `dev` only and
on schedule. A branch is dispatched to GitHub (`gh workflow run ci.yml --ref <branch>`)
only for what this host cannot run (macOS, Windows, arm64), and nothing waits on it.

**Development speed.** The project is in development: a defect that reaches
`dev` and is found by a later check is normal, as long as it is seen, gets a box and is
fixed soon. So no check repeats one that already ran on the same code, nothing waits for
a check that decides nothing, and development and fixes go on side by side. A red
advisory check with a known cause tracked in an issue does not block a merge. After each
merge, check the run on `dev`; if it is red, `main..dev` is the suspect list and the fix
goes to the author of that lane at once, while other lanes keep merging. The speed is
regulated, not fixed: each tick counts the defects found after a merge and still open
(reporter issues, boxes marked as found by a later check). While they stay few and
recent, go on; when they grow, when one stays open more than a day, or when the same
kind comes back, new work waits and the fixes come first, and the check that would have
caught it earlier moves forward in the pipeline.

## 5. Changing a decision

Each decision in `docs/DESIGN.md` has an ADR under `docs/adr/`. To change one, write or
amend the ADR (context, measurement, decision, consequences) in the pull request; after
the merge the coordinator updates DESIGN.md § 4 and STATE.md. Never drift by
implementing something different.

## 6. Subagents

- **Model:** Opus **medium** for `type:docs`, `type:infra`, `type:spec`, `risk:low`,
  reading, the check of review fixes, edits from a decided list, experiments that only
  count; Opus **high** for `risk:medium` and `risk:high` features, experiments and
  syntheses that decide, and the first review; **Fable**, sparingly, for a review or a
  design of the most critical parts (planner, memory model, formats), the retrospective
  of a milestone, and escalation: a re-run after two correctness failures in review, a
  criterion missed twice, or a design the agent shows does not work (reason in
  `docs/STATE.md` first, then improve the issues). Use the cheapest model and effort the
  work allows and write them in every brief.
- **Disjoint pieces.** One open code PR per crate, one owner at a time for each lock of
  `tools/locks.txt`: start every worker with `tools/start.sh N --crates … --locks …`,
  which refuses a held piece. When parallel work causes conflicts or re-runs, run fewer.
  At most about 6 agents compile at once (`CARGO_BUILD_JOBS=6`, `sccache` shared; keep
  the CI caches working). Start long commands in the background; do not start agents
  only to fill a wait.
- **The brief** is the agent file plus the issue path, its criteria, the model, effort and
  memory limit, and the `docs/WORKER.md` sections that apply.
- A worker ends when its pull request is open. A red gate or a must-fix goes back to its
  author (resumed with its context, the findings and the log); the reviewer stays an
  independent agent. A fresh fixer only when the author's context is gone or it failed
  the same finding twice. The check of the fixes reads only the fixes' diff.
- **Pull request size:** one pull request carries the compatible work of one lane (the
  open boxes of one issue, or of several issues on the same crates), not one mechanism
  each, when the pieces do not wait on each other's review. Each extra pull request costs
  a full round of implementation, review, fixes and gate.
- A subagent's claim is a claim: re-run its key numbers and read its diff. It cannot
  write `.md` report files and is not asked to work around that: its report comes back as
  text and the coordinator records it.
- **Measurements** moved to `docs/WORKER.md` § 2; **Product quality** and cleanliness
  (sweeps, milestone close) moved to `docs/WORKER.md` § 3.

## 7. This machine

Moved to `docs/WORKER.md` § 4.

## 8. Delegation and its limits

The owner delegated every decision to Claude: product, design, plan, code, reviews,
priorities. Decide, act, report. Do not queue choices for approval.

**What needs the owner's hands** (presence, not permission): 2FA logins, registry
credentials and tokens, payments, signatures, messages from the owner's accounts,
hardware and people this host lacks, professional legal advice. Prepare everything, say
exactly what is needed and why, and carry on with other work.

**Safeguards Claude keeps**, because delegation does not make an irreversible mistake
cheaper:

- **A preview before a visible change** (viewer, map, notebook output, command-line look):
  update the page under `design/preview/`, show it to the owner with what changes and
  why, record the choice in `design/DECISIONS.md`; other work goes on. Non-visual choices
  are Claude's: record them and their reason there and mention them in the next report.
- **Announce before the irreversible.** A visibility change of the repository or board,
  the first registry release and any public announcement go into the session report and
  `docs/STATE.md` first and are done in a later session.
- **Guard rails stay on.** `.claude/settings.json` denies publishing, visibility changes,
  force-pushes and repository deletion; only the owner lifts them.
- **The three product promises** (`docs/DESIGN.md` § 2) change only with evidence and an
  ADR, reported prominently.
- **No money:** free GitHub-hosted runners only, no self-hosted runner (public repository).
- **Nothing outside the project** is touched.

## 9. End of every session

1. Update `docs/STATE.md` (where we are, in flight with branch and PR, next, lessons),
   replacing what is no longer true. It is not a journal.
2. Commit and push it. Unfinished work lives on its branch as a draft PR that says what
   is missing.
3. Clean scratch space and merged worktrees; confirm no process of ours still runs.
4. Tell the owner, in Italian: what was finished (with evidence), what changed in the
   plan, what needs their hands.

## 10. Milestone reports

At the end of each milestone write `docs/reports/<milestone>.md`: each exit criterion with
its evidence and result file, each gap to the best known implementation with its cause
and issue, what slipped and why, decisions changed, and what the simplification pass
removed (source and test lines per crate, as a record, never a target). Summarize it for
the owner.
