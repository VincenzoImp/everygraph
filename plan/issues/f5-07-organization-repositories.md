---
title: The project's repositories live in the organization, each with one job
milestone: F5 · Packages and v0.1 launch
labels: type:infra, area:launch, P2, risk:low, size:S, later
---
**Goal.** The engine repository moves to the GitHub organization `everygraph-org`, and the
work that is not the product goes to repositories of its own, each started when it has a
user: the website, the benchmark, and a gallery of graphs if the site needs one.

**Context**
- The owner made the organization `everygraph-org` and holds the domains `everygraph.org`
  (the site) and `everygraph.dev` (2026-12-08). Nothing is urgent: the move is done when it
  helps, at the latest before the first release ({{#m8-08-release}}), whose packages and
  links name the repository.
- What goes where:
  - **everygraph** (this repository): the engine, the command line, the Python package,
    the map viewer of the product, the specifications, the tests and the checks of the
    guarantees (the validation matrix at the planner's thresholds), the performance gate
    against its own history, and the small like-for-like comparisons a design decision
    needs (`docs/WORKER.md` § 1).
  - **everygraph-bench**: the comparisons with other engines on every graph, machine and
    budget, the timing grids, their plots and published results; it runs released
    versions of Everygraph, as a user does. `bench/references/` and the comparison part of
    the harness move there when it starts (after a first release that it can install).
  - **the website** (`everygraph.org`): documentation and published results; from 0.1.
  - **a gallery of graphs** for visitors, only if the site needs it as an application of
    its own.
- Production practice: Polars keeps its comparisons in `pola-rs/tpch`, ClickBench and
  db-benchmark are repositories of their own; DuckDB keeps only its regression benchmarks
  in the engine repository.

**Acceptance criteria**
- [ ] The move is announced in `docs/STATE.md` one session before it is made; the coordinator
  runs it with the owner's token (scopes `repo`, `workflow`, `read:org`; admin of
  `everygraph-org`), then the checks after it (Actions permissions and secrets, the ruleset on `main`, the
  hosted runs green, the redirect of the old URL, every link and package metadata in the
  repository updated, `tools/` and the workflows free of the old owner's name)
- [ ] The repository is in `everygraph-org`, its runs green, `main` protected as before
- [ ] Each other repository starts with its job written in its README, a link from this
  repository, and its own session of work; none starts before it has a user

**Depends on** nothing.
