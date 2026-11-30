---
id: dossantos-2025-landscape
title: The Current Landscape of Scalable Dynamic Graph Processing
authors: Gabriel G. dos Santos, César A. F. De Rose, Kartik Lakhotia
year: 2025
venue: IEEE Access 13:140364–140381, 2025
doi: 10.1109/ACCESS.2025.3596871
record: crossref:10.1109/access.2025.3596871
fulltext: owner download 2026-11-30 (open access, CC BY 4.0)
local: /home/tux/graphlab/papers/r9-dynamic/2025-dossantos-landscape.pdf sha256:f52680ef7ec713bfdce18a13d7cbcba49a6f9751626a786894fbba587d0e2045
read: full
read_parts: [§I–§VII, Tables 2, 4, 5 and 6 (4 and 5 read as images), Fig. 1; reference list scanned for coverage]
retrieved: 2026-11-30
area: r9-dynamic
cites: [macko-2015-llama, dhulipala-2019-aspen, vora-2017-kickstarter, mariappan-2019-graphbolt, mariappan-2021-dzig, feng-2021-risgraph, gong-2021-ingress, afarin-2023-commongraph, han-2014-chronos, iyer-2021-tegra, besta-2023-streamingsurvey, hanauer-2022-dynamicsurvey, fan-2017-doable]
cited_by: []
---
**Problem and contract.** A survey of dynamic graph processing (data structures,
frameworks, graph databases, single algorithms), with a small experiment comparing
open-source frameworks.

**How it works.** Papers found in IEEE Xplore, ACM DL and Springer with "dynamic graph"
and "dynamic network", filtered by title and abstract, plus frequently cited works (§III).
Categories: streaming (one version) against temporal (many versions); online against
offline analytics; dependency-based incremental processing; snapshot isolation.

**Results, with their conditions.** Two Xeon Gold 5118 (24 cores), 192 GB. Load 90% of a
static graph, then one batch of the remaining 10%, half insertions and half deletions
(§V). Tables 4–5 (Twitter-2010, BFS):
- Aspen, which recomputes BFS from scratch on its snapshot (no incremental algorithm):
  8.9 s total, 11.4 GB peak;
- KickStarter/GraphBolt/DZiG (dependency trees): 41.3 s, 17.3 GB; RisGraph: 34.5 s,
  25.3 GB; Ingress: 5,824 s total (its incremental step alone ≈ 0.6 s), 10.6 GB.
- Deletions dominate the update time of the dependency-tree systems (4.78 of 5.25 s on
  Twitter).
The authors: "Although we cannot generalize that Aspen is superior … since we only
compared it on a single algorithm."

**Limits.** One batch, one large and mixed (10% of edges, 50% deletions), which favours
recomputation; one algorithm for Aspen; no repetitions or variance reported. The survey
itself does not cover LSM-based stores (LSMGraph, BACH), compression or exactness.

**Takeaways for Everygraph.**
- Third-party evidence for the planner rule of synthesis § 5: on a large batch,
  recomputing on a good snapshot beat the incremental frameworks in time and memory,
  because their dependency structures cost memory and deletions are slow. It does not
  change a rule; it is the first measurement in the area not made by a system's own
  authors.
- Benchmarking warning (§VI-B1): no common procedure exists (base 50–90%, often 10%
  deletions, different metrics); systems are compared indirectly against KickStarter or
  STINGER. Any speed-up from one paper in § 5 is to be quoted with its batch size and
  update mix.
- Coverage check passed: every framework the survey groups as relevant to Everygraph
  (snapshots, temporal frameworks, incremental monotone algorithms) already has a card
  or a queue row, except VeilGraph, LLTGraph, IncGraph and GraphFly, all streaming
  frameworks for online queries, which are out of scope (queue.md).

**Safe claims and do-not-claim.** Safe: "In one 10% mixed batch on Twitter-2010, Aspen
recomputing BFS took 8.9 s and 11.4 GB, against 34.5–41.3 s and 17.3–25.3 GB for
dependency-based incremental systems (dos Santos et al. 2025, Tables 4–5)." Do not
generalize beyond BFS and this batch.

**Citation leads.** Kumar and Revillar (fair comparison of streaming frameworks);
GraphFly (dependency flow); LLTGraph (initial values for incremental PageRank); Ammar et
al. 2022 (memory-bounded differential computation).

**Decision proposed.** no change to rules; use as coverage check and as third-party
evidence for § 5.
