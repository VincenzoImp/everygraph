---
title: Make the first lab reproducible with one command
milestone: M0 · Foundations and decisions
labels: type:infra, area:bench, P1, risk:low, size:M, lab-evidence
---
**Why.** The evidence behind the design lives in eight lab prototypes whose `bench.sh` scripts were written under time pressure: B2's takes the lab lock itself (it deadlocked a wrapped re-run), C's and F2's were never run end to end, B1's Friendster half was only run piecewise, and several agents could not write their `REPORT.md`.

**Not needed any more (2026-11-26).** The lab prototypes are frozen once their production counterpart lands (CLAUDE.md § 6), so they are not ported to benchmark specs. Numbers are published from product code by {{#m8-03-public-benchmarks}}, from official runs; every number already in DESIGN § 2 and § 6 names its result file. The first lab's shared-machine numbers stay in `docs/FINDINGS.md` with their label. This issue is closed without the boxes below.

**Scope**
- [x] Port each lab `bench.sh` to an `everygraph-bench` spec ({{#m0-03-bench-harness}}); remove all per-script locking — obsolete: the lab is frozen and deleted (docs/reports/M0.md; #414, #507) (audit of 2026-12-07)
- [x] Replace absolute `/home/tux/graphlab` paths with a configurable data root
- [x] Re-run everything on an idle machine and replace the "shared machine" numbers in `docs/FINDINGS.md` with idle numbers, keeping the old ones in an appendix — obsolete: published numbers come from product code (docs/reports/M0.md) (audit of 2026-12-07)
- [x] Record what could not be reproduced — obsolete: the lab is frozen (docs/reports/M0.md) (audit of 2026-12-07)

**Acceptance**
- `everygraph-bench run lab-v1` completes on the lab machine and regenerates the FINDINGS tables
- Every number in DESIGN.md § 2 and § 6 is traceable to a result file

**Depends on** {{#m0-03-bench-harness}}, {{#m0-04-datasets}}
