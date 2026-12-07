---
title: Rates measured during the run: read rate, compute per byte, fixed cost, reported by explain
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** The executor measures, while it works, the rates that a later pass can use: bytes read and the read rate of each streamed pass, the compute time per byte, the fixed cost of a call, and for ingest the write rate. They go into the run's facts and `explain`. Nothing is probed before a run and nothing is stored between runs.

**Context**
- REPORT § 6.7 (the owner's decision): no probe before the run, no stored profile, no machine constants. A measured rate is right on any machine by construction. Spark AQE re-plans from runtime statistics at stage boundaries; DuckDB profiles no hardware.
- What failed: the storage kind guessed from the device name (one runner label was NVMe in one run and HDD in the next, 0.41 GB/s measured in both; one estimate moved 23×), and in-memory estimates 4–22× low for lack of a fixed cost per call (`docs/research/review-2026-12/r11-architecture/experiments/runner-probe.md`). macOS reports no per-process bytes read; Windows counts logical `ReadFile` bytes (same source).
- f* = max(0, 1 − C·B/S) needs per pass the compute time C, the drive rate B and the bytes S (`docs/research/review-2026-12/r1-ooc/synthesis.md` § 2.3). The adaptation at pass boundaries reads them after the first pass ({{#f2-14-planner-adaptation}}).
- The formula holds beyond Friendster, and its inputs must be measured on the machine at hand (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 2, exploratory). On the sk-2005 web graph and the europe-osm road graph, at 4 and 16 threads and three drive rates, model and measured f* agree within 0.03 where the drive dominates and within 0.14 at the knee. f* changes with the graph on the same drive (PageRank on this NVMe: sk-2005 0.53, europe-osm 0.09, Friendster 0), with the drive (to 0.89–0.99 at 150 MB/s) and with the cores (sk-2005 0.53 at 16 threads, 0.24 at 4). So no constant of one host can stand for B or C.
- Ingest: ADR 0026 states the drive's sustained write rate as a constant of this host; whether it is the drive's or the host's state was never settled (#186, merged here). The rule "ingest time ≈ bytes written ÷ write rate" held within 4% on both measured budgets (arithmetic on ADR 0026's numbers, #186).
- #297 (storage probe), #186 (drive state) and the probe part of #264 are merged here: the probe they asked for is replaced by measurement during the run.

**Design.**
- Per pass, the executor records: bytes read (counted by the source, {{#f1-04-source-seal}}), the time readers wait for the drive, the workers' compute time, and the wall time. From them: read rate B, compute C, bytes S.
- Per call: the fixed cost (open, plan, setup) as wall time before the first pass.
- Ingest records bytes written per edge and the measured write rate per phase, in the ingest report.
- All of these are run facts, stored by {{#f1-02-result-model}}, and appear in `explain` after a run. A rate not measured is absent, never 0. This issue owns the measurement of B and C; the decision taken from them (f*, the raw copy) is {{#f2-14-planner-adaptation}}'s.
- Measurement costs little: counters per worker, read at pass boundaries; no timer inside a list loop.

**Acceptance criteria**
- [x] A streamed PageRank and a streamed components run report bytes read, read rate, compute per byte and the fixed cost in `explain` and in the stored result's facts (a test checks presence and that bytes read equal the source's count)
- [x] The same run on Linux, macOS and Windows runners reports the same bytes read (a CI job on the free runners; times not compared) — moved to {{#m3-11-determinism-ci}} (audit of 2026-12-07)
- [x] The ingest report shows bytes written per edge and the measured write rate
- [x] An interleaved A/B with and without the counters, PageRank in memory, orkut, 16 threads: the ratio with its interval in the pull request (exploratory)
- [x] `rg 'StorageKind' crates` finds nothing; no file stores machine rates between runs

**Design reference.** `docs/ux-contract.md` § 3.6 (machine-readable plan) and § 4.6–4.7 (events and the file document), `docs/api-sketch.md` § 3.9 (`Plan`). New fields (measured rates) are recorded in `design/DECISIONS.md` with their text and JSON form; no predicted seconds anywhere.

**Depends on** {{#f1-04-source-seal}}, {{#f1-02-result-model}}, {{#f0-04-engine-crate}}
