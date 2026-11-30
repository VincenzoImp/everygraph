---
id: fedorov-2023-detunionfind
title: Provably-Efficient and Internally-Deterministic Parallel Union-Find
authors: Alexander Fedorov, Diba Hashemi, Giorgi Nadiradze, Dan Alistarh
year: 2023
venue: SPAA 2023
doi: 10.1145/3558481.3591082
arxiv: 2304.09331
record: s2:6747408cbd247daf30fcf3df86e17cf16f3e8cb3
local: /home/tux/graphlab/papers/kernels/2023-fedorov-det-union-find.pdf sha256:d9edf9fc22c8d104957479887d61c681576a89a213443cc69d2eb6456cb45c68
read: partial
read_parts: [§1–2, §4, Listing 2, Thm 4.3, §6, App. B, Figs. 4–7; proofs skimmed] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: [blelloch-2012-internaldet]
cited_by: []
---
**Problem and contract.** Not covered at this read depth.

**How it works.** Prefix windows with deterministic reservations (write_min of the edge index on the smaller root); commit up to the first failure; adaptive window size.

**Results, with their conditions.** Java on 4 × Xeon Gold 6150; figure-only (Figs. 4, 7); all methods drop beyond 64 threads.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** Not needed for WCC labels (min-root suffices). Relevant only for a deterministic spanning forest or a Kruskal MST equal to the sequential one. Needs a random edge order: poor out-of-core fit.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** defer (spanning-forest feature only).
