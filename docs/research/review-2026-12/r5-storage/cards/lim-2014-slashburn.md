---
id: lim-2014-slashburn
title: "SlashBurn: Graph Compression and Mining beyond Caveman Communities"
authors: Yongsub Lim, U Kang, Christos Faloutsos
year: 2014
venue: IEEE TKDE 26(12):3077–3089
doi: 10.1109/TKDE.2014.2320716
record: crossref:10.1109/tkde.2014.2320716
fulltext: author copy (journal layout), local file below
local: /home/tux/graphlab/papers/storage/2014-lim-slashburn.pdf sha256:51d1194b5391f832e54a3c3122b071af1c3998a8fb5b1882484a6677debbb2be
code: none read
read: full
read_parts: [§1–5, Algorithms 1–3, Lemmas 1–2, Tables 3–7 captions and text, Figs. 4–13 captions; per-graph numbers in Figs. 9 and 11 are plots, not read as values]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [arai-2016-rabbitorder, faldu-2019-dbg, koohiesfahani-2021-localityanalysis]
---
**Problem and contract.** Reorder nodes so that the adjacency matrix has few, dense b×b
blocks, for block-compressed storage and block matrix-vector products on MapReduce (§2.1).
Lossless. The cost model is blocks, not gaps: cost_nz = non-empty blocks; cost_it = an
information-theoretic bits-per-edge bound per block (§2, Eqs. 1–2).

**How it works.** Algorithm 1: remove the k highest-degree nodes (the "k-hubset") and give
them the lowest free ids; find connected components of the rest; give the non-giant
components ("spokes") the highest free ids, by decreasing component size; recurse on the
giant component until it has ≤ k nodes. Variants (§2.5): greedy hub selection (update
degrees after each removal) and "hub-ordering" of spokes (sort by the last hub they touch,
then size). k = 0.5% of n is the suggested setting (§2.4). Time O(|E| + |V| log |V|) per
iteration, i = n·w(G)/k iterations, w(G) the "wing width ratio"; space O(|V|) beyond the
graph (Lemmas 1–2). Sequential.

**Results, with their conditions.** Seven to eight graphs, the largest LiveJournal (4.8 M
nodes, 69 M edges; Table 3). Against random and natural order and DegSort, cross
association, spectral and shingle orders (§4). Non-empty blocks up to 20× fewer than
random and 6.1× fewer than the second best; information-theoretic bits per edge up to 2.1×
lower than random and 1.2× lower than the second best (Fig. 9 caption). The gain against
the natural order per graph is only in plots. One Hadoop PageRank iteration on gzip-coded
blocks of LiveJournal: SlashBurn gives the smallest file and the shortest time (Fig. 11,
plot only). Real graphs shatter fast: w(G) 0.037–0.099; Erdős–Rényi 0.358–0.611; Chung–Lu
graphs match the real ones (Table 4). Larger k cuts run time sharply with a small bits
increase (Fig. 13). No reorder wall times in the text; Rabbit Order ran SlashBurn
sequentially with k = 0.02n and found it trailing Rabbit, LLP and RCM on PageRank
(arai-2016-rabbitorder §IV-B).

**Limits.** Authors: ties between equal giant components are broken at random; no order
inside a component (§2.4, §2.5.2). Ours: (a) the cost model (blocks, entropy bound, gzip)
is far from a gap codec; no gap or BV result. (b) Hubs first, spokes last, giant
component in the middle: neighbours of low-degree nodes can be far apart in id space,
which a per-node gap codec pays for. (c) Sequential, many CC passes on hub-heavy graphs.
(d) Not deterministic as written (random ties, unordered components); fixable by
tie-breaking on id.

**Takeaways for Everygraph.**
- No product use. The hub-first idea overlaps DBG (degree grouping, already an m1-09 arm:
  −3.1% bits on twitter-sym, +2.5% on lj). SlashBurn's spoke ordering is not a gap
  objective.
- The shattering fact (removing ~4–10% top-degree nodes splits power-law graphs; Table 4)
  is useful elsewhere: it bounds how many "hub" rows a hub-aware layout (a separate hub
  block, as GraphCSR or Rebo do) must hold. Cheapest test: count the giant component after
  removing the top 1%, 5% of nodes by degree on lj and twitter-sym (one BFS each).

**Safe claims and do-not-claim.** Safe: SlashBurn recursively removes top-degree hubs and
places the small components after them; real power-law graphs shatter after removing
3.7–9.9% of nodes (Table 4). Do not claim: any gap-codec or BV size gain; any kernel
speed-up beyond one Hadoop PageRank iteration on one graph; per-graph gains against the
natural order (plots only).

**Citation leads.** Kang and Faloutsos ICDM 2011 (the conference version,
10.1109/ICDM.2011.26); Chierichetti et al. KDD 2009 (shingle order); cross-association
(Chakrabarti et al. KDD 2004).

**Decision proposed.** reject for Everygraph's codec and kernels; its cost model does
not match ours, and its one kernel test is MapReduce.
