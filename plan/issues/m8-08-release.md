---
title: Release v0.1.0
milestone: F5 · Packages and v0.1 launch
labels: type:infra, area:launch, P0, risk:low, size:M, later
---
**Goal.** Publish v0.1.0 on PyPI, crates.io, npm and GitHub: the first release with frozen formats and a stable public API, with launch material in which every claim links to a reproducible result. Unfrozen pre-releases of the engine, the command line and Python come before it ({{#f2-98-pre-release}}).

**Context**
- 0.1 promises that its files stay readable. So the release waits for both format freezes: `.eg` ({{#m2-36-format-freeze}}) and `.egmap` ({{#f4-01-egmap-freeze}}). Before the review it depended on neither (audit `issues.md` § 2; it named the closed #68 for `.egmap`).
- The exit criteria of 0.1 are checked by {{#f5-04-v01-acceptance}} and the milestone close {{#f5-05-close}}.
- Agent sessions find a different, smaller set of problems than people and inflate success (r10 § 7). They are formative checks; a usability claim needs a study with people. "n ≥ 20 per task" had no source (r10 § 7): a claim states its n and its exact interval instead.
- A heuristic evaluation of the public API belongs in the pre-launch review; an automated usability metric does not (r12 T12).
- GOVERNANCE.md makes a second release-rights holder a condition of 0.1, while the plan puts it after (D-20). REPORT § 10 item 9 recommends amending GOVERNANCE to "after 0.1" and keeping up the search ({{#m9-08-sustainability}}). It is the owner's decision.
- The first release on a registry is the pre-release of {{#f2-98-pre-release}}, which also set up the registry credentials with the owner. The 0.1 announcement is still written into `docs/STATE.md` first and done in a later session (CLAUDE.md § 8). npm's first publish (the viewer) needs the owner's login.
- Files written by a pre-release are refused by 0.1 readers with a message ({{#f2-98-pre-release}}); the upgrade notes say how to rebuild them.

**Design**
- Production practice: Polars, DuckDB and Ruff release from CI by tag with trusted publishing, changelog and upgrade notes.
- Versioning: semver for the API; separate version numbers for `.eg` and `.egmap` with the compatibility promise that files written by 0.1 stay readable.
- Release automation: crates.io, PyPI (wheels from {{#m6-02-wheels}}), npm (the viewer), a GitHub release with CLI binaries and checksums. The release workflow first calls `.github/workflows/reproducible.yml` (two clean builds of the CLI and the wheel compared byte for byte, {{#f2-08-supply-chain}}) and stops if they differ.
- Changelog since the last pre-release (operations whose output changed are named, {{#f5-02-api-stability}}), upgrade notes from the pre-releases, the security contact.
- README: a 30-second demo (animated map), quickstart, an honest comparison table, links to the benchmark report. No telemetry, stated.
- Launch material: a post with the method behind each claim, a short demo video, posts for Hacker News, relevant subreddits and the network-science and graph-database communities.
- Pre-launch review: 3–5 agent sessions, each briefed as one of the target personas, with a cognitive-walkthrough script of the ten user stories, plus one heuristic evaluation of the public API (r12 T12). Failures are findings with the model and version; no success rate is claimed. The public names of `docs/api-sketch.md` § 2.10 are frozen after this review.

**Acceptance criteria**
- [ ] On release day, `pip install everygraph==0.1.0` and `cargo install everygraph-cli` work on every supported platform (CI job against the registries).
- [ ] Every claim in the launch post and the README links to a result in {{#m8-03-public-benchmarks}}; a usability claim, if any, comes from a study with people and states n and its exact interval; agent sessions are reported as formative checks only.
- [ ] The pre-launch review's findings are fixed or filed; `docs/api-sketch.md` § 2.10 says the names are frozen.
- [ ] The legal opinions are recorded or skipped with the reason ({{#m8-10-legal-opinions}}).
- [ ] The owner's decision on the second release-rights holder (REPORT § 10 item 9) is recorded, and GOVERNANCE.md says what it decided.
- [ ] `docs/STATE.md` announced the release in an earlier session.

**Depends on** {{#f5-05-close}}, {{#m6-02-wheels}}, {{#m8-12-cli-rest}}, {{#m8-02-docs-site}}, {{#m8-03-public-benchmarks}}, {{#m8-04-showcase-wikipedia}}, {{#m2-36-format-freeze}}, {{#f4-01-egmap-freeze}}, {{#f5-02-api-stability}}, {{#f5-04-v01-acceptance}}, {{#f0-11-close}}, {{#f1-12-close}}, {{#f2-99-close}}, {{#f3-99-close}}, {{#f4-99-close}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** `design/preview/choices.md` D1, D4, D7: 0.1 is announced with benchmarks and one showcase map; Apache-2.0 or MIT at the user's choice; no telemetry, stated in the README. The visual identity is `design/preview/style/`. The repository is public since 2026-11-25 ("When the repository becomes public").
