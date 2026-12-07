---
title: lab/: delete prototype code whose production counterpart exists, keep the cited records
milestone: F0 · Rework to the new design
labels: type:infra, area:bench, P1, risk:low, size:S
---
**Goal.** `lab/` holds only code that still answers an open question or serves as a reference in a benchmark spec. Prototype code whose production counterpart exists is deleted; its README and the results something cites stay as the record.

**Context**
- `lab/` has 29 directories (`lab/README.md`). The first lab's prototypes (`b1-core`, `b2-leiden`, `c-compression`, `f1-query`) each have a production counterpart, and the README marks most of them frozen.
- Some prototypes are still the measured thing in a benchmark spec, not a reference: `bench/specs/headline.toml` l. 85 runs the lab's `glab-csr-v0`, not the product (audit `issues.md` § 6, #4).
- REPORT § 6.13: "frozen or deleted once production has the feature". Git keeps every deleted file, so a README that names the last commit with the code keeps every result reproducible.

**Design.** For each directory, one of three outcomes, in a table in `lab/README.md`:
- **kept**: it answers an open question (an open issue names it) or a spec uses it as a reference implementation that is not ours (`a-baselines`, `m3-12-perf-tracking`);
- **code deleted**: production has the feature and no spec needs the binary. `README.md` and the cited part of `results/` stay; the README names the last commit with the code;
- **spec moved**: a spec that measures a prototype where the product now exists measures the product, or is retired with a line in `bench/README.md`.

Code goes, and so do results that nothing cites. A result file or directory stays when `docs/FINDINGS.md`, an ADR, `docs/DESIGN.md`, an issue, a benchmark spec or the directory's own README cites it (the file or its directory); development runs, logs and screenshots that nothing cites are deleted (the repository holds only the present context; git history keeps the rest).

**Acceptance criteria**
- [x] `lab/README.md` lists every directory with its outcome and, for deleted code, the commit
- [x] No `bench/specs/*.toml` runs a lab binary as the measured product; `everygraph-bench check` passes on every spec
- [x] Every FINDINGS citation of a `lab/…/results` path still resolves (a one-off script in the pull request)
- [x] Lines and bytes removed under `lab/`; every result file left is cited (a one-off script in the pull request)
