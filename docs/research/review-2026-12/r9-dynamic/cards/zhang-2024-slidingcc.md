---
id: zhang-2024-slidingcc
title: "Incremental Sliding Window Connectivity over Streaming Graphs"
authors: Chao Zhang, Angela Bonifati, M. Tamer Özsu
year: 2024
venue: PVLDB 17(10) 2024 (extended version on arXiv)
arxiv: 2406.06754
record: arxiv:2406.06754 (PVLDB DOI not confirmed)
fulltext: https://arxiv.org/pdf/2406.06754
local: /home/tux/graphlab/papers/r9-dynamic/2024-sliding-window-connectivity.pdf sha256:198866d9a34f67b65ad535374aa1c1d72a342aa8f625f27906cea01feda105be
code: artifact named in the paper (not checked)
read: partial
read_parts: [abstract, §1, §2 BIC model (chunks, forward and backward buffers, Fig. 2), §3 challenges C1–C2]
retrieved: 2026-11-30
area: r9-dynamic
cites: [acar-2019-batchconnectivity]
cited_by: []
---
**Problem and contract.** Connectivity queries (same component or not) over a sliding
window of a stream (window size, slide interval), with high throughput and low latency.

**How it works.** The "bidirectional incremental computation" (BIC) model splits the
stream into chunks aligned with the slide. Per chunk it keeps a *forward* buffer
(union-find over the chunk's edges in time order) and a *backward* buffer (union-find
over the chunk's edges in reverse time order, one state per suffix). A window is the
suffix of one chunk plus the prefix of the next; a query merges one backward and one
forward buffer. No edge is ever deleted: expiry is handled by choosing which buffers to
merge (§1–§2). It avoids fully dynamic connectivity structures (HDT, HK).

**Results, with their conditions.** 14× higher throughput and up to 3,900× lower P95
latency than the best earlier indexes (abstract).

**Limits.** Connectivity only (any monotone, mergeable summary would work the same way);
backward buffers cost memory (§3, challenge C1).

**Takeaways for Everygraph.** *Rolling windows over append-only data need no deletions.*
For m7-05's rolling windows (after 0.1), monotone results (WCC, reachability, event
counts) can be computed per time chunk forward and backward and merged — the classic
two-stack sliding-window aggregation, specialised to union-find. With chunks aligned to
segments or to time buckets, this gives every window of a rolling sweep for about two
passes over the events. It needs the time-sorted event order already noted
(`wu-2014-temporalpaths`). Deterministic if union-find uses min-id labels.

**Safe claims and do-not-claim.** Safe: "Sliding-window connectivity can be answered
from forward and backward union-find buffers per chunk without deleting edges (BIC)."
Do not quote the 3,900× outside its latency setting.

**Citation leads.** Sliding-window aggregation (Tangwongsan et al., "two stacks",
FiBA); "Low-Latency Sliding Window Connectivity" (2024, same group); HDT.

**Decision proposed.** adopt as the design for rolling windows of monotone results
(m7-05 design note); implementation after 0.1.
