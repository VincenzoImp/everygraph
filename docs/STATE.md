# State of the project

Read this first. It says where the project is now; it is not a journal: what was merged
is in `git log`. Replace what is no longer true, in at most one commit per tick.

## Where we are (2026-12-08)

- **Repository** `VincenzoImp/everygraph` (public). `dev` is the fast default branch;
  `main` is the verified branch (`CLAUDE.md` § 2).
- **Plan** in waves: `python3 plan/next.py` lists the ready issues of F1, F2 and the chain
  heads; issues labelled `later` are frozen until their milestone's close; ideas go to
  `plan/LATER.md`.
- **Rules:** `CLAUDE.md` (coordinator, and § 1 says where every other rule lives),
  `docs/WORKER.md` (workers), `CONTRIBUTING.md` (product and code), `docs/checks.md`
  (which check runs when), `.claude/agents/` (roles: implementer, reviewer, experimenter,
  sweeper).

## In flight

- F1 is in its close (#429). Every lane of `plan/f1-close-plan.md` § E is merged, and
  after it:
  - the friendster OOM fix (#846, the reserve counts the page cache's index);
  - ADR 0035 with the memory work of F2 reshaped (#849);
  - the method (#830, `plan/status.py` and the cadence);
  - the lean checks (#854);
  - the validation matrix at the planner's thresholds, cold and in parallel (#829, #847,
    #856);
  - the plan audit (#831);
  - the mutant audits of core (#848), io (#850) and format (#859);
  - two panics found by them (#860 wide fixed-size binary columns, #861 wide identifier
    keys).
- Running for the close:
  - the cold `validation` matrix on every shape, outside the queue, rows under the scratch
    area, to be committed under `bench/results/matrix/`;
  - the queue's whole-crate mutants of engine and ingest, then their audits;
  - the cleanup lane is merged (#862): 24 lab directories and old results removed, their
    citations pinned to `9f0476a5d069`.

  Then a Fable review of the whole method, the report `docs/reports/F1.md` (draft #826), and
  the closes of #332, #429 and #417.
- Reporter issues open: #853 (the fuzz corpus job; fixed by #855, closed after the next
  green nightly run).

## Waiting on the owner's hands

- Accounts with 2FA on PyPI, crates.io and npm, and trusted publishers, at the first
  release (the names are reserved as 0.0.0 placeholders).
- The npm scope `@everygraph`, a trademark professional (#122).
- Announced: the move of this repository to the organization `everygraph-org` (made by the
  owner; domains `everygraph.org` and `everygraph.dev` held). The coordinator runs it with
  the owner's token after F1 closes, in a quiet moment with no open pull request, by
  `plan/issues/f5-07-organization-repositories.md`.
- REPORT § 10: multi-socket servers for a day, a run script on the owner's laptop, a slow
  drive, the colour rule of the map (preview first), RAPL access, a second release-rights
  holder (D-20).
