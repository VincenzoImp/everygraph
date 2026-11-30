---
title: Records: FINDINGS for seven M1 experiments, recorded misses, stale statements
milestone: F1 · Foundations
labels: type:docs, area:docs, P1, risk:low, size:S
---
**Goal.** What was measured is recorded where CLAUDE.md § 1 says measurements live, and what was missed is recorded as plainly as what worked (CLAUDE.md § 3).

**Context**
- Seven closed M1 experiments have no section in `docs/FINDINGS.md`: m1-04, m1-06, m1-07, m1-09, m1-12, m1-14, m1-15. Their results live in lab READMEs and PR bodies (audit `issues.md` § 3 item 8, § 6 M1 notes). The M1 epic could never close on its own criterion.
- #46's official semi-external run missed its three targets and nothing records it: 1.47× against 1.35× of in RAM at 2 GiB; RSS peak 1.70 GB against 1.6 GB; twitter raw ÷ compressed 1.87 against 4 (`bench/results/semi-external/20261127T002845Z-2510b9c16c0a.jsonl`; D-08). `bench/results/README.md` l. 74–75 still says no such run exists. `README.md` no longer prints numbers and links the result file.
- The M3 exit bar of parity with GAP was missed on every kernel measured: BFS with parents 5.4×, components 1.43×, SSSP 1.25×, PageRank 1.11×, orkut, 16 threads (official, `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`; REPORT § 4.2).
- Three official runs were promised by closed issues and have no owner (D-23). They are assigned with the review: det-leiden (m1-04) to {{#m4-12-performance-pass}}; the product build on Friendster (m2-08) to {{#f2-06-ingest-product}}; mmap-hints (m1-15) is dropped, because the block cache it compared is deleted ({{#f0-06-block-cache}}) and ADR 0029 is amended.
- Stale statement (D-24): `docs/reports/M0.md` l. 9 cites a workflow that no longer exists (`other-platforms.yml`; the job is in `ci.yml`). README's "no package is published" was corrected with the review; D-13 (the kernels crate doc) is {{#f1-10-defects}}'s.

**Design.** Write records, change no number. Each FINDINGS section takes its numbers from the lab README or PR that holds the command and output, keeps their labels (official, exploratory, extrapolation), and states the case measured. Misses are written as "target, measured, source".

**Acceptance criteria**
- [ ] `docs/FINDINGS.md` has a section for each of m1-04, m1-06, m1-07, m1-09, m1-12, m1-14, m1-15, each number with its source and label
- [ ] D-08's three misses and the GAP comparison per kernel are recorded in `docs/FINDINGS.md`, and `bench/results/README.md` no longer contradicts the result files
- [ ] The stale statement above is corrected
- [ ] `rg` over `docs/` and `README.md` for the numbers #307's 2.1–2.5× and "no official run of the streamed regime" finds no claim left standing
