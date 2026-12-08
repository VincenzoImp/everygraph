# ADR 0019 — Python through PyO3 abi3 and the Arrow PyCapsule interface

- **Status:** accepted
- **Decision:** D19 in [DESIGN.md](../DESIGN.md#4-decisions)
- **Date:** 2026-11-25
- **Amended:** 2026-11-30, by the review of 2026-12 (r12 T3, PEP 803): two stable-ABI wheels
  per platform.

## Context

The first users are data scientists in Python (DESIGN § 2). Results must reach NumPy,
pandas, Polars and DuckDB without copies, one wheel should cover many Python versions, and
per-call overhead must not dominate.

## Decision

The Python package binds the core with PyO3 against the stable ABI (abi3) and exchanges
results through the Arrow PyCapsule interface. The API is bulk and columnar.

## Evidence

From the Python experiment (FINDINGS § F2; shared machine; lj):
- **Zero copy**: verified by buffer address for NumPy views into the mmap and for Arrow
  PyCapsule export into pyarrow, Polars and pandas; a 4 M-row result became a table in
  0.5–4.4 ms. The GIL is released during kernels.
- **Per-call cost**: an empty method call costs 28 ns (dev cores) and 40 ns (32 threads)
  (`9f0476a5d069:lab/f2-python/results/goalB_lj_dev.json`, `9f0476a5d069:lab/f2-python/results/goalB_lj_t32.json`).
  A neighbour list as a zero-copy NumPy view costs 238 ns per call, against 171 ns per node in a
  batch call (`goalB_lj_t32.json`).
- **Packaging**: one 525 KB abi3 wheel for CPython 3.10–3.14 (FINDINGS § F2; the wheel
  size is **not traced** to a result file and is labelled an estimate since on 2026-11-25). Free-threaded CPython needs separate wheels.

## Consequences

- Every per-node operation has a bulk form; per-call methods exist for convenience only.
- #81 builds the API, #82 the wheels, #83 the Arrow interop.
- Two stable-ABI wheels per platform: `cp310-abi3` for the GIL builds of CPython 3.10
  and later, and `cp315-abi3.abi3t` for the free-threaded builds (PEP 803). No wheel per
  CPython version. A free-threaded test job runs in CI (r12 T3, read in full).
- The Python methods, their options and their help are derived from the operation
  registry (ADR 0032), not written per operation.

## What would change our mind

- The abi3 restriction blocks a feature needed for v0.1, or free-threaded CPython becomes
  the default interpreter so that per-version wheels are needed anyway.
- A supported consumer (pyarrow, Polars, pandas, DuckDB) cannot import the PyCapsule
  without a copy (#83's tests).
