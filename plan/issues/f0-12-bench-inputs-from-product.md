---
title: Benchmark inputs come from the product, and lab/b1-core goes
milestone: F0 · Rework to the new design
labels: type:infra, area:bench, P2, risk:low, size:M
---
**Goal.** The benchmark harness reads its inputs from files the product writes, so the last lab ingest (`lab/b1-core`, `glab ingest`, `glab verify`, `glab evict`) can be deleted.

**Context.** After {{#f0-09-lab}}, `lab/b1-core` is the only code that writes the `glab-csr-v0` inputs under `$EVERYGRAPH_DATA/csr/<graph>` that most specs and `bench/runners` read (`lab/README.md`). A lab tool on the measurement path is code nobody owns.

**Design.** A spec input is a `.eg` file, or a raw CSR exported by `everygraph-bench` from a `.eg` with the product reader. Reference tools that need their own format get it from that export, as production benchmark suites prepare inputs from one canonical store (LDBC Graphalytics datagen, GAP's converter).

**Acceptance criteria**
- [x] Every spec under `bench/specs/` names a `.eg` input or the bench export; none reads `glab-csr-v0`.
- [x] `everygraph-bench check` passes on every spec.
- [x] `lab/b1-core` is deleted; `lab/README.md` and every citation are updated (`docs/tools/check_adrs.py` passes).
- [x] The reference runs of `m3-12-perf-tracking` give the same result hashes as before on lj and orkut.

**Depends on** {{#f0-09-lab}}
