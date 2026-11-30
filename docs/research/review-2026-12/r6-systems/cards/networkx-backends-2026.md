---
id: networkx-backends-2026
title: NetworkX 3.7 backend dispatch and its backends (nx-parallel, graphblas-algorithms, nx-cugraph, nx-arangodb, nx-neptune)
authors: NetworkX developers; backend projects
year: 2026
venue: software documentation
fulltext: https://networkx.org/documentation/stable/reference/backends.html (fetched 2026-11-30 by a subagent)
code: nx-parallel @ cbddbd0fcdaacf35d94a8afd82a2afc38f994847 (BSD-3); graphblas-algorithms @ cde92b4b9a86a28fcc131905ed2911e9cf27afee (Apache-2.0)
record: none (software)
read: secondary
read_parts: [subagent: backends.html, nx-cugraph PR #305, nx-parallel _nx_parallel/__init__.py function table, graphblas-algorithms interface.py and pyproject.toml:64-67]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent.

**Contract.** Dispatch by `backend=`, by input graph type, or by
`backend_priority.algos/generators/classes` (environment variables read at import).
Conversion is opt-in and cached; `fallback_to_nx` defaults to False (an error). Backends
register through entry points.

**State.** nx-parallel covers 40 functions (joblib); graphblas-algorithms about 90 names
with no community detection, last PyPI release 2023.10; nx-cugraph is deprecated with
RAPIDS 26.12 as its final release (PR #305, merged 2026-11-18); nx-arangodb and
nx-neptune offload to databases.

**Takeaways.** The GPU backend leaving opens the "fast NetworkX" slot. ADR 0020's premise
already moved (sota-ingest-query § 2.5): a backend helps only when the graph is built by
the backend (`generators` or `classes` priority). r12-interfaces owns the decision.

**Safe claims and do-not-claim.** Safe: "nx-cugraph's last release is RAPIDS 26.12".
Do not claim function counts beyond the subagent's own count.

**Citation leads.** NetworkX dispatch design docs; Infomap's new backend (search only).

**Decision proposed.** defer to r12-interfaces.
