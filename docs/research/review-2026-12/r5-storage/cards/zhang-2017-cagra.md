---
id: zhang-2017-cagra
title: "Making Caches Work for Graph Analytics (Cagra); arXiv v2 title: Optimizing Cache Performance for Graph Analytics"
authors: Yunming Zhang, Vladimir Kiriansky, Charith Mendis, Matei Zaharia, Saman Amarasinghe
year: 2017
venue: IEEE BigData 2017, pp. 293–302
doi: 10.1109/BigData.2017.8257937
arxiv: 1608.01362
record: crossref:10.1109/bigdata.2017.8257937; arxiv:1608.01362v4
fulltext: https://arxiv.org/abs/1608.01362v2 (the local copy is v2, 5 Aug 2016; the published version is v4)
local: /home/tux/graphlab/papers/storage/2017-zhang-cagra.pdf sha256:d845137a5491684c2cf1b48f660fb20098697e347b4a68a9050e865947c5719f
code: not read
read: full
read_parts: [§1–8 of arXiv v2, Algorithm 1, Propositions 1–2, Tables 1–9, Figs. 1–11 captions]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus]
cited_by: [balaji-2018-reordering, faldu-2019-dbg, drescher-2023-boba, mehrotra-2024-graphbenchsok]
---
**Problem and contract.** Cut DRAM stalls of pull-style kernels (PageRank, collaborative
filtering, betweenness, BFS) on one multicore machine, with almost no extra instructions.
Two techniques: a degree-based vertex reordering and "CSR segmenting" (a cache-sized 1-D
partition of the source vertices). Exact results (associative, commutative aggregation).

**How it works.** Reordering (§3): parallel sort of vertices by out-degree, relabel, rebuild
CSR; Proposition 2 proves degree order optimal within a cache set under an independent
access model. For Twitter they use a *stable* sort on ⌊outdegree/10⌋ so that cold
vertices keep the input order and its community locality (§3, "Interactions with other
graph orderings"). This is in effect a coarse degree grouping (the DBG family). Needs
work-estimating load balance afterwards because hubs cluster. Segmenting (§4): split
sources into LLC-sized segments (30 MB → 4 M doubles); one CSR per segment; process
segments in turn with all threads; merge per-segment sparse partial vectors in L1-sized
blocks. Expansion factor q (merges per vertex) < 5 on their graphs; random ids make q much
worse (Fig. 7).

**Results, with their conditions.** 2× 12-core Xeon (48 SMT threads), 30 MB LLC per socket,
Cilk Plus (§6). Graphs: LiveJournal, Twitter, RMAT27, Netflix variants (Table 1). Gains
are given against GraphMat and Ligra, i.e. framework plus order together; up to 4.3× for
PageRank over GraphMat (Table 2, Fig. 1). Reordering alone: "less effective for
LiveJournal and Twitter because they are already in BFS based order" (§6.3); gains are
larger on RMAT (synthetic, no locality) and on a randomised Twitter. Preprocessing (Table
9): degree reorder 0.1 s (LiveJournal), 0.5 s (Twitter), 1.4 s (RMAT27); segment build 0.2,
0.48, 3.8 s; plain CSR build 12.7, 6.3, 39.3 s. Break-even given by the authors (§6.6):
RMAT27, 1.41 s reorder saves 0.68 s per PageRank iteration (1.63 → 0.95 s), so ≈ 2.1
iterations (our division); Twitter BC: 0.50 s saves 0.29 s per iteration ≈ 1.7
iterations. Hilbert-order PageRank variants are 3× slower than segmenting at 12 cores
(Fig. 10). No compression results.

**Limits.** Authors: reordering needs load balancing; gains shrink on graphs that already
have a good order. Ours: (a) the per-graph split of "reorder" and "segment" gains is only
in Fig. 8 (plot); the strong numbers mix framework, segmenting and order. (b) Degree sort
breaks gap locality: it scatters neighbours by degree (DBG and Balaji–Lucia make the same
point); the coarse stable variant keeps cold vertices in order. (c) Deterministic only with
a stable sort (they use one for Twitter); a plain parallel sort is not.

**Takeaways for Everygraph.**
- Segmenting, not reordering, is the transferable idea: it is a kernel-side tiling that
  works with any stored order and needs no permutation of the `.eg` ids. It belongs in the
  edge-map / PageRank kernel design (`m3`-era kernel issues; production PageRank #218),
  not in r5-storage. Cheapest test: in the m1-09 proof PageRank, add a segmented pull with
  4 M-vertex segments on Friendster (raw CSR) and compare with the input order and with
  `dbg`; interleaved A/B, 16 threads, MemoryMax=24G.
- For ordering: Cagra's stable coarse degree sort equals m1-09's `dbg` arm in spirit.
  m1-09 found `dbg` helps PageRank on Friendster (0.54) but not size on lj (+2.5%). No new
  arm needed.

**Safe claims and do-not-claim.** Safe: a stable coarse out-degree sort took 0.1–1.4 s on
LiveJournal, Twitter and RMAT27 and paid back in about two PageRank iterations on RMAT27
(Table 9, §6.6); the authors say reordering gives less on LiveJournal and Twitter because
their input order is already BFS-like (§6.3). Do not claim: "degree sorting makes PageRank
4× faster" (that figure is the whole system against GraphMat); any compression effect.

**Citation leads.** GraphMat (Sundaram et al. PVLDB 2015); GridGraph (ATC 2015); Hilbert
order for graphs (McSherry et al. "COST", HotOS 2015, ref. [19]); GraphIt (Zhang et al.
OOPSLA 2018), the same group's follow-up that ships segmenting as a schedule.

**Decision proposed.** defer: segmenting goes to the kernel work as a candidate
schedule; nothing for storage order.
