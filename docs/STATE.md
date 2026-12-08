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

- F1 is in its close (#429), by `plan/f1-close-plan.md`. Every lane of its § E is merged
  (B0, N, W, T1, T2, D1, G, C1–C6 a and b, R), with f1-40 (#806), the last fixes (#820),
  the long-run scopes' OOM policy (#821) and a sweep (#823).
- The product is unchanged by the close apart from its own fixes: the baseline is
  `bench/results/close/6959b4f99023.txt` (equal to the baseline of `1743d89a82cb`, in git at
  `9f0476a5d069:bench/results/close/1743d89a82cb.txt`, but the two golden
  hashes that PR #814 changed on purpose).
- Running for the close: the validation matrix, shape `host`, on every graph of the subset
  (`tools/matrix.py run validation`, rows under the scratch area, to be committed under
  `bench/results/matrix/`); the long-run queue's whole-crate mutant runs on
  `close-b-base` (before the test lanes) and `close-b-after` / `close-c-after` (after), to
  compare the caught sets. Then the report `docs/reports/F1.md` and the closes of #332,
  #429, #417.
- Reporter issues open: #710, #762 (missed mutants; the engine's part is closed by #816,
  the rest goes with the crate runs above).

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

## Lessons that still change behaviour

- A planner bound that drops is checked against the run's reservation, stage by stage, on
  a graph larger than the block slack.
- A golden transcript or a test text written on Linux can hold figures of the platform
  (read mode, page size, thread count, the system's error texts): write it from inputs
  that do not depend on the platform.
- Cite items in issues by name, not by line number.
- `cmd | grep -q` under `pipefail` can be false on a large output (SIGPIPE): read the
  whole output, or test the status of `grep` alone.
- A process killed for memory inside a `systemd-run --scope` stops the whole scope unless
  it runs with `-p OOMPolicy=continue`.
- Resume after a usage limit in two waves: the critical path and reviews first.
- A window script of official suites waits for the load to fall between suites.
- Screen trademark registers before proposing a name; measure palettes and contrast and
  the configuration that ships; use the owner's OpenAlex key from
  `~/.config/openalex/key`.
