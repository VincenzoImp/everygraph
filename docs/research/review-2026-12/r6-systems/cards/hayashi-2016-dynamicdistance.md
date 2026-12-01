---
id: hayashi-2016-dynamicdistance
title: Fully Dynamic Shortest-Path Distance Query Acceleration on Massive Networks
authors: Takanori Hayashi, Takuya Akiba, Ken-ichi Kawarabayashi
year: 2016
venue: CIKM 2016, pp. 1533–1542
doi: 10.1145/2983323.2983731
record: Crossref 10.1145/2983323.2983731
local: /home/tux/graphlab/papers/r6-systems/2016-hayashi-dynamicdistance.pdf sha256:4c859b494ce23c0d21e46f6c9da38fc67a9393b2f4a3c3c86138e47caed38a48
read: full
read_parts: [§1–§6, Algorithms 1–5, Tables 1–4, Figs. 1–4; table rows checked with pdftotext -layout]
retrieved: 2026-11-30
area: r6-systems
cites: [akiba-2013-pll]
cited_by: [farhan-2019-highway]
---
**Problem and contract.** Exact point-to-point distance on unweighted billion-edge graphs,
in memory, with edge insertions and deletions. 2-hop labelings (PLL) do not build at this
scale.

**How it works.**
- *Optimized bidirectional BFS* (§4.1, Alg. 1): expand whole levels, always the smaller
  side; stop as soon as the two sides meet, since a level-synchronous search has already
  ruled out shorter paths.
- *Landmarks* (§4.2): K top-degree vertices R with a distance array each (8 bits per
  vertex). Query: upper bound min over r of δr[s] + δr[t], then the bidirectional BFS on
  G \ R, pruned when ds + dt + 1 reaches the bound. High-degree vertices are never scanned.
- *Bit-parallel SPTs* (§4.3, Alg. 2): each landmark also covers up to 64 of its neighbours
  with two 64-bit masks per vertex: 17n bytes for 65 trees (0.27n per tree).
- Index reduction (§4.4): drop the masks on an independent set of vertices and rebuild
  them during a query; about half the size at N = 2.
- Updates (§4.5, Algs. 4–5): partial re-BFS of the affected vertices.

**Results, with their conditions.** One thread, Xeon E5-2670, 512 GB; K = 20, N = 2;
100,000 random pairs; graphs treated as undirected (Tables 2–3).
- Friendster (66 M, 1.8 B): build 3,067 s, index 9.8 GB (graph itself 13 GB), query
  0.821 ms; insertion 0.55 ms, deletion 67 ms.
- Twitter: 1,865 s, 4.2 GB, 0.166 ms; Orkut: 100 s, 740 MB, 0.121 ms; uk2007: 881 s,
  7.571 ms (web graphs have longer distances).
- PLL and HDB did not finish (10 h or 128 GB) above enwiki2013 (Table 2).
- The optimized BFS alone was up to 6× faster than plain bidirectional BFS; with the
  landmarks up to 70× on Twitter (Fig. 2). K beyond 20 helps little (Fig. 3).

**Limits.** In memory only; queries still walk adjacency (G \ R). Unweighted. Effective
mainly on graphs with very high-degree hubs and small diameter (Fig. 4).

**Takeaways for Everygraph** (m7-07).
- Our lab bidirectional BFS (`79446ebc88b2:lab/m1-13-compressed/src/pq.rs`, `bibfs`) is already
  level-synchronous and expands the side with the smaller degree sum, so the "optimized
  BFS" gain is in; it finishes the level before stopping, which is still exact.
- The remaining gain is the landmark bound and the search on G \ R: the same query shape
  as Highway Labelling (farhan-2019-highway). On Friendster in RAM the two are close:
  0.82 ms with a 9.8 GB index (Hayashi, one thread build 51 min) against 1.09 ms with
  2.5–5.2 GB (HL, 64-thread build 135 s). Different machines; not a like-for-like A/B.
- Under a 16 GiB budget HL's smaller index fits beside the working set; Hayashi's 9.8 GB
  barely does. Out of core, both read adjacency blocks for the G \ R search, so the block
  count is what m7-07 must measure.
- Its dynamic updates are the only exact fully dynamic method at this scale: relevant to
  r9-dynamic, not to 0.1.

**Safe claims and do-not-claim.** Safe: "Hayashi et al. answered Friendster distance
queries in 0.82 ms in memory with a 9.8 GB index built in 3,067 s on one thread (Tables
2–3)". Do not compare its times directly with HL's (different machines and thread counts),
and do not claim out-of-core behaviour.

**Citation leads.** Akiba et al. WWW 2014 (dynamic PLL); Delling et al. 2014 (RXL, CRXL).

**Decision proposed.** keep HL as m7-07's first arm (smaller index); add Hayashi's
bit-parallel trees as an option only if 20 plain landmarks prune too little.
