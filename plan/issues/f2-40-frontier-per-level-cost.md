---
title: The frontier layer costs little per level on graphs of many small levels
milestone: F2 · Engine on every machine
labels: type:feature, area:algorithms, P1, risk:medium, size:M
---
**Goal.** BFS on a road graph is close to the best known implementation: the cost of one level does not dominate when levels are many and small.

**Context.** After {{#f2-04-bfs-parents}} (PR #649) BFS reads half the entries on road graphs, yet the gap to GAP stays: about 2.6× on roadNet-CA and 3.3× on europe-osm (exploratory, separate processes, the least loaded rounds; europe-osm has 20,116 levels with a median frontier of 1,214 nodes). The cost is per level: rayon scheduling about a third, contention in `NodeSet::insert` about 12 %, the parallel drain about 10 % (profiles in the pull request). Running small frontiers on the calling thread was tried and dropped: 1.65× slower on roadNet-CA.

**Design.** Production practice first: GAP's sliding queue with per-thread buffers merged at the end of a level; Ligra's sparse frontiers; Galois' worklists. Candidates: per-worker next buffers merged in node order (determinism kept); drains sized by the marked words, not by `n / 2^18`; one fork-join per level instead of one per phase. Each is measured by an interleaved A/B in the harness of `lab/f2-04-bfs-parents`, against GAP on europe-osm and roadNet-CA and without loss on orkut, with instructions and cycles beside time.

**Acceptance criteria**
- [ ] The per-level cost before and after on europe-osm and roadNet-CA (instructions per level), and the ratio to GAP, exploratory, with the commands
- [ ] No loss on a social graph (orkut) and on a path; the same parents and distances at every thread count
- [ ] The gap that remains has its cause recorded

**Depends on** {{#f2-04-bfs-parents}}
