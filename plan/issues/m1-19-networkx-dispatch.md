---
title: NetworkX without conversion: a lazy nx.Graph subclass, measured on real scripts
milestone: 0.x · Interfaces
labels: type:experiment, area:python, P2, risk:low, size:S, lab-evidence, later
---
**Goal.** Know whether a NetworkX user can run an existing script on an Everygraph graph without paying the conversion to and from `nx.Graph`, and in which form. The answer decides the shape of the NetworkX backend ({{#m6-06-networkx-backend}}).

**Context**
- ADR 0020 put the backend after 0.1 because the conversion dominates: on lj (3 threads, shared machine, exploratory) 23.4 s to convert; PageRank 2.0× and components 0.92× including conversion (FINDINGS § F2).
- A backend that falls back for an unimplemented function converts back to dicts: the conversion moves, it does not vanish. nx-cugraph answers with a lazy `nx.Graph` subclass that builds the dict view only when a fallback needs it (r12 T1, `docs/research/review-2026-12/r12-interfaces/synthesis.md`). nx-cugraph is deprecated; RAPIDS 26.12 is its last release (its README).
- NetworkX 3.5–3.6 dispatch readers and constructors (`returns_graph=True`; `backend_priority.generators`), so loading can return a backend graph directly (`docs/research/sota-ingest-query.md` § 2.5; read, not run).

**Design.** Lab only (`9f0476a5d069:lab/f2-python`), about two days; anything that loads lj under `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`.
- A lazy subclass of `nx.Graph` backed by an Everygraph graph: the adjacency dicts are built on first access only.
- Measure three scripts from file to result, with time and peak memory: (a) every call implemented by the backend; (b) one unimplemented call in the middle; (c) a script that mutates the graph after loading. Each with the lazy subclass, with plain dispatch, and with plain NetworkX.
- List the call sites that still convert.

**Acceptance criteria**
- [ ] The table script × form × {time file → result, conversion time, peak memory} in FINDINGS (exploratory)
- [ ] A statement in ADR 0020 of whether its "what would change our mind" has fired, and the form the backend takes

It runs on the 0.1 Python package ({{#f5-01-python-core}}).

**Depends on** {{#m8-08-release}}
