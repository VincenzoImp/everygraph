---
id: karczmarz-2025-detscc
title: A Deterministic Work-Depth Tradeoff for Strongly Connected Components
authors: Adam Karczmarz, Bartłomiej Lewandowski
year: 2025
venue: SPAA 2025, 34–45
doi: 10.1145/3694906.3743350
record: crossref:10.1145/3694906.3743350
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2025-karczmarz-detscc.pdf sha256:7499443dbfd9f67fba7ec704d21c84069d508cbe432d282ce81df60e49e0311a
read: full
read_parts: [§1–3 in full; §4–5 (algorithm, nearby-list structure, charging argument) read for structure, proofs not checked]
retrieved: 2026-11-30
area: r2-kernels
cites: [wang-2023-scc]
cited_by: []
---
**Problem and contract.** SCCs in the work-depth model **without randomness in the
algorithm**: Õ(n·t² + m) work and Õ(n/t) depth for any t ∈ [1, n] (Theorem 1.1),
answering an open question of Spencer (1997).

**How it works.** A divide-and-conquer on forward and backward searches over Spencer's
"nearby lists" structure, reused across searches, with early termination, reverted work
and a potential-based charge.

**Results, with their conditions.** Theory only; no implementation.

**Limits.** Õ(n·t²) work is far above O(m) for any useful depth; the structure has
costly preprocessing.

**Takeaways for Everygraph.** None. "Deterministic" here means an algorithm with no
random choices. Our contract asks for a deterministic **output**, which the SCC answer
gives for free (components are sets; labels are made canonical) and which seeded
random pivots keep.

**Safe claims and do-not-claim.** Do not cite as evidence that determinism costs work in
practice.

**Citation leads.** Schudy's reduction; Spencer 1997.

**Decision proposed.** reject (theory; no decision depends on it).
