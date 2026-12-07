---
title: Comparisons with the best known implementations, and a paired-round regression gate
milestone: F2 · Engine on every machine
labels: type:infra, area:bench, P0, risk:medium, size:M, lab-evidence
---
**Goal.** Every 0.1 kernel has an official like-for-like comparison with the best known implementation on the matrix graphs, and benchmark changes pass through a regression gate that does not raise false alarms on unchanged code.

**Context**
- **Built** (PR #250, with m3-26): `bench/specs/references.toml` with GAP, GBBS, ConnectIt, Parallel-KCore, PASGAL, the COST line, NetworKit, python-igraph, GVE-Leiden and the lab Leiden, built from pinned sources under `bench/`; every output validated against ours before the timed cases; equal measurement (repetitions, precision, flags, thread binding recorded). Official orkut window: `bench/results/references/20261127T023349Z-2510b9c16c0a.jsonl`, validation `20261127T022357Z`.
- The regression gate's δ from one A/A run alarms on 47% of unchanged cases; paired rounds inside one run give 0–2% per case (review r7 T1, `docs/research/review-2026-12/r7-trust/experiments/e5.md`). The rate is from three runs on this host; the cause is general (coherence G18).
- Only one graph has official cross-tool ratios. REPORT § 8.1 asks for the matrix families: web in crawl order, road, a graph without a giant component.
- From m3-26, left: a `-march=native` variant and an unbound variant (`bench/references/build.sh native` builds the first; no case runs it); interleaved against consecutive order in one idle window; a large web graph (uk-2005) and a large road graph (europe-osm).
- There is no self-hosted runner and no paid CI (`design/DECISIONS.md`): weekly runs are GitHub-scheduled jobs on free runners for counts and in-job ratios, and official times come from the coordinator's window.

**Design.** Production benchmark practice (Kalibera and Jones; Laaber et al.): compare A and B in paired, interleaved rounds inside one run, and give three verdicts: faster, slower, or no detectable change. Never compare against a stored number from another day.

**Acceptance criteria**
- [x] The gate runs A and B in paired rounds in one harness run and reports one of three verdicts with an interval; an A/A run on unchanged code gives "no detectable change" on every case (a test, and one recorded run).
- [x] The gate runs on every pull request that changes a benchmarked crate, on the free runners, with in-job ratios only.
- [x] Reference specs run on at least one graph of each matrix family (social, web in crawl order, road, many components) in the official window; every reference output is validated before its time counts. — moved to {{#f2-99-close}} (audit of 2026-12-07)
- [x] The `-march=native` variant and interleaved-against-consecutive check are run once and recorded with their result file. — moved to {{#f2-99-close}} (audit of 2026-12-07)
- [x] Per 0.1 kernel, a table row: ours against the best known, with algorithm, precision, threads, measurement level and storage in the same row; each gap names its cause and issue.
- [x] Every input of `bench/specs/references.toml` is prepared from a `.eg` (`everygraph-bench export`, PR #558): `uk-2005.eg` is made (BVGraph through the webgraph reader of {{#m2-15-webgraph-feature}} or an edge TSV, as for sk-2005). (`bench/references/eg-driver` is built by CI's nested-crates job since PR #571.) — moved to {{#f2-45-bvgraph-import}} (audit of 2026-12-07)
- [x] Triangles on twitter-sym at 16 threads, `tc-eg`, `tc-gap` and `tc-gbbs`, in the F2 official window: #51 has only an exploratory orkut comparison (PR #638). — moved to {{#f2-99-close}} (audit of 2026-12-07)
- [x] The S9 capacity curve under `MemoryMax` (time or OOM per budget, for us and the references, data residence proven by `memory.stat` counters) for PageRank and components on Friendster. — moved to {{#f2-99-close}} (audit of 2026-12-07)

**Status (2026-12-01, PR #529).** Built: the paired-round gate (`crates/everygraph-bench/src/harness/compare.rs`, `bench/specs/gate.toml`, `.github/workflows/gate.yml`); the reference spec on every family with validation, the `-march=native` and capacity groups (`bench/specs/references.toml`); the per-kernel table (`lab/m3-12-reference-runs/tables.py --best`). Their official runs (every family, native, the order check, the capacity curve) are in the window of {{#f2-99-close}}.

**Depends on** {{#m3-33-harness-iteration-level}}
