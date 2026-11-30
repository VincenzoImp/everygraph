---
id: harris-2020-numpy
title: "Array programming with NumPy"
authors: Charles R. Harris, K. Jarrod Millman, Stéfan J. van der Walt, Ralf Gommers, Pauli Virtanen, David Cournapeau, et al.
year: 2020
venue: Nature 585, 357-362
doi: 10.1038/s41586-020-2649-2
arxiv: 2006.10256
fulltext: https://arxiv.org/pdf/2006.10256
local: /home/tux/graphlab/papers/r12-interfaces/2020-harris-numpy.pdf sha256:c6705a2bad0a8b56e992009d1588dd6c7c2c4d657e253a11811dcee0315be791
read: partial
read_parts: [main text on interoperability and Fig. 3; Methods: community, NEPs, wheels build system, array function protocol, random number API]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2006.10256; doi:10.1038/s41586-020-2649-2
cites: []
cited_by: [meurer-2023-arrayapi]
---
**Problem and contract.** NumPy's design and governance, written for a general
audience, with methods on process and interoperability.

**How it works.** NumPy acts as an interoperability layer: the `__array_ufunc__` (1.13)
and `__array_function__` (1.17) protocols let a call such as `np.mean(dask_array)`
dispatch to the library that owns the argument (Fig. 3, Methods). Large changes go
through NEPs; NEP 29 sets a time-window support policy for Python and NumPy versions
shared across the ecosystem. Wheels are built by an automated CI pipeline so users need
no compiler. The legacy `RandomState` keeps a compatibility guarantee (same seed, same
values), which "has slowed progress"; the 1.17 `Generator` API separates bit generators
(PCG64 default, Philox, SFC64, MT19937) from distributions and drops that guarantee.

**Results, with their conditions.** Contributor and PR counts only.

**Limits.** Overview article.

**Takeaways for Everygraph.**
- Dispatch by the type of the argument (NumPy protocols, NetworkX's
  `__networkx_backend__`) is the established Python pattern for a library that wants to
  run its functions on another library's objects. It is what an `nx-everygraph` graph
  object would use (`networkx-dispatch-2026`).
- NumPy's lesson on random streams supports api-sketch § 2.10: Everygraph does not
  promise identical results across versions (the algorithm version is in the cache key).
  Keep that line; a cross-version promise would freeze kernels as `RandomState` froze
  NumPy.
- A published version-support window (NEP 29, now SPEC 0) tells users which Python
  versions a release supports; m6-02 should state Everygraph's policy (abi3 floor 3.10
  today) against SPEC 0. Cost: one paragraph.

**Safe claims and do-not-claim.** Safe: "NumPy found that a strict cross-version stream
guarantee slowed improvement of its random module". Do not claim NumPy promises
bit-identical results across versions in general.

**Citation leads.** NEP 18, NEP 47, SPEC 0; Meurer et al. 2023.

**Decision proposed.** adopt (state a version-support policy in m6-02; keep § 2.10).
