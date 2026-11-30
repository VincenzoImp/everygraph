---
id: rustworkx-2026
title: "rustworkx and rustworkx-core: a Rust graph library with a PyO3 Python layer (code)"
authors: Qiskit / rustworkx developers
year: 2026
venue: software (rustworkx 0.18.1; rustworkx-core 0.18)
code: https://github.com/Qiskit/rustworkx @ 0175620ebb9579eb1766c398754334f18f37bede (Apache-2.0)
read: code
read_parts: [JOSS paper (Treinish et al. 2022, doi:10.21105/joss.03968; local /home/tux/graphlab/papers/r12-interfaces/2022-treinish-rustworkx.pdf sha256:fc1a51c7b4736c20c3f5cfca70321cc669445e2ccbd60aa1f2f0f3c115ee7fbd) in full; Cargo.toml:6-80; src/lib.rs:195-210; src/link_analysis.rs:96-110; src/iterators.rs (count of return-type macros); rustworkx/__init__.py:951-960; rustworkx-core/src/lib.rs:1-90; rustworkx-core/src/centrality.rs:70-85; grep for GIL release]
retrieved: 2026-11-30
area: r12-interfaces
record: none (software)
cites: []
cited_by: []
---
**Problem and contract.** The closest analogue to Everygraph's binding layer: graph
algorithms in Rust on petgraph, exposed to Python with PyO3, and also offered to Rust
users as a separate crate.

**How it works.**
- Two crates: `rustworkx-core`, generic algorithms over petgraph's visit traits
  (`betweenness_centrality<G: NodeIndexable + IntoNodeIdentifiers + …>`,
  centrality.rs:70-85), plus extension traits that add methods to petgraph types
  (lib.rs:58-90); and the PyO3 crate, whose graph is
  `StableGraph<Py<PyAny>, Py<PyAny>>`: node and edge payloads are Python objects
  (src/lib.rs:201).
- One abi3 wheel per platform: `pyo3` with `abi3-py310` (Cargo.toml:73-74); wheels of
  2.1-2.4 MB (PyPI, `pypi-wheels-2026`).
- Results are custom Rust-backed mapping and sequence types (`CentralityMapping`,
  `NodeIndices`, …; 27 macro-generated return types in iterators.rs), not Arrow tables.
- Weights are given as Python callables called per edge (`weight_fn`,
  link_analysis.rs:96-106).
- No `allow_threads` or `detach` anywhere in src/ (grep): long calls hold the GIL.
- `networkx_converter(G)` converts from NetworkX (`__init__.py:951`); no NetworkX
  backend.

**Results, with their conditions.** None measured here.

**Limits.** In memory only; Python payloads per node cost memory and block parallel
access from Python.

**Takeaways for Everygraph.**
- A separate "core" crate for Rust users is how rustworkx serves both audiences; it pays
  with petgraph's trait-heavy signatures. Everygraph's § 4 instead names one concrete
  `GraphRef` trait and parameter structs; simpler for users, fewer generic instantiations
  (see `rust-api-guidelines-2026` and `petgraph-2026`).
- Per-edge Python callables for weights and Python-object payloads are exactly what
  api-sketch constraint 1 forbids; rustworkx shows the cost is accepted by its users
  (quantum-circuit graphs are small). For Everygraph's scale, keep weights as columns.
- Releasing the GIL is a real difference from rustworkx and igraph and is worth stating
  in the comparison page.
- Custom mapping types vs Arrow tables: Everygraph's tables flow into Polars and DuckDB
  without code; rustworkx results need conversion. Keep Choice 4.

**Safe claims and do-not-claim.** Safe: "rustworkx ships one abi3 wheel per platform and
does not release the GIL in its algorithms (code, 2026-11)". Do not claim rustworkx is
slow; not measured here.

**Paper (JOSS 2022).** The authors' statement: rustworkx keeps "the ease of use of
NetworkX without sacrificing performance"; it is "not a drop-in replacement for
NetworkX" and offers a conversion guide instead; payloads are any Python objects,
reached through callbacks; node and edge indices are stable across removals.

**Citation leads.** petgraph; the rustworkx NetworkX conversion guide.

**Decision proposed.** monitor.
