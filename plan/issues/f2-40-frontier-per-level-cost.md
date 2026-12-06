---
title: The frontier layer costs little per level on graphs of many small levels
milestone: F2 · Engine on every machine
labels: type:feature, area:algorithms, P1, risk:medium, size:M
---
**Goal.** BFS on a road graph is close to the best known implementation: the cost of one level does not dominate when levels are many and small.

**Context.** After {{#f2-04-bfs-parents}} (PR #649) BFS reads half the entries on road graphs, yet the gap to GAP stays: about 2.6× on roadNet-CA and 3.3× on europe-osm (exploratory, separate processes, the least loaded rounds; europe-osm has 20,116 levels with a median frontier of 1,214 nodes). The cost is per level: rayon scheduling about a third, contention in `NodeSet::insert` about 12 %, the parallel drain about 10 % (profiles in the pull request). Running small frontiers on the calling thread was tried and dropped: 1.65× slower on roadNet-CA.

**Design.** Production practice first: GAP's sliding queue with per-thread buffers merged at the end of a level; Ligra's sparse frontiers; Galois' worklists. Candidates: per-worker next buffers merged in node order (determinism kept); drains sized by the marked words, not by `n / 2^18`; one fork-join per level instead of one per phase. Each is measured by an interleaved A/B in the harness of `lab/f2-04-bfs-parents`, against GAP on europe-osm and roadNet-CA and without loss on orkut, with instructions and cycles beside time.

**Also here: the test gaps the review of PR #649 found** (review comment on pull request 649). The marks tree is never tested at depths 4 and 5 (above 2^24 nodes: europe-osm, a path of 2^26 nodes): a mutant that swaps the lengths of two levels passes every test. The test of "the smallest frontier node is the parent" kills its mutant by a race, 8 of 10 runs on one processor. ADR 0014 says parents cost 1.15× of BFS without them; the measured values are 1.18 (orkut) and 1.17 (roadNet-CA). `NodeSet::clear` and `drain_into` walk the tree more often than needed, and `Marks::sparse` cannot stop once more than 1,024 words are marked. The `NodeSet` documents do not say that `least` and `fold_words` can miss a concurrent insert.

**Also here: the task cut of node sets** (PR #662). Parallel passes over a node set cut one task per 2^18 nodes: 4 tasks on web-google, 12 on orkut. One task per 2^14 nodes gave SSSP on web-google at 16 threads 0.763 [0.596, 0.937] of the time of PR #662's branch, but on europe-osm, with about 3,000 mostly empty tasks per pass, the median was 1.18 of `main`'s (exploratory). Cutting tasks by marked words instead of node ranges serves both.

**Acceptance criteria** (the first six met in PRs #695 and #697; the node-set passes and `Frontier::rounds` in #706)
- [x] The per-level cost before and after on europe-osm and roadNet-CA (instructions per level), and the ratio to GAP, exploratory, with the commands
- [x] No loss on a social graph (orkut) and on a path; the same parents and distances at every thread count
- [x] The gap that remains has its cause recorded
- [x] A unit test of the marks alone at words 0, 1, 64, 65, 4096, 4097, 2^18, 2^18 + 1, 2^24, 2^24 + 1 and 2^26: the level lengths, the bytes `Counts::node_set` declares, the marked words listed, every level empty after `clear`
- [x] The claim rule of BFS is a small type tested without a race: a later smaller frontier node replaces the parent, and the node is closed at the next level; the race test stays as the end-to-end check
- [x] ADR 0014 states the measured cost of parents
- [x] Parallel passes over a node set cut their tasks by marked words: SSSP on web-google at 16 threads and europe-osm, interleaved A/B, no loss on either
- [ ] The frontier driver's per-list instructions come close to GAP's (about 280 a list on roadNet-CA against GAP's 73 after PRs #695 and #697), or the cause of the gap is recorded
- [ ] One locked update per claimed node in BFS: a per-task buffer of claimed nodes, or the next set written without `fetch_or` returning the old word; interleaved A/B on roadNet-CA and orkut
- [x] `Frontier::rounds` (SSSP, k-core, SCC) on two node sets as `Traversal` does: no serial listing, and 4 bytes a node less; interleaved A/B, the same results at every thread count
- [ ] No loss at 1 thread from the node-set tasks: after PR #706, SSSP on web-google is 1.078x and roadNet-CA 1.047x, k-core on web-google 1.061x at 1 thread (0.76x at 16 threads). The per-node work moved into the tasks (the long-list check, the group buffer, a driver call per group); candidates: a whole-word path, and no long-list check when the plan knows the longest list. Interleaved A/B at 1 and 16 threads, no loss on either

**Depends on** {{#f2-04-bfs-parents}}
