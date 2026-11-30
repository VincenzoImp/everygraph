---
id: koohiesfahani-2021-localityanalysis
title: Locality Analysis of Graph Reordering Algorithms
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2021
venue: IISWC 2021 (IEEE International Symposium on Workload Characterization), pp. 101–112
doi: 10.1109/IISWC53511.2021.00020
record: crossref:10.1109/iiswc53511.2021.00020
fulltext: author copy (local PDF, "© 2021 IEEE. Personal use" preprint notice). The arXiv id 2111.12281 in the task brief resolves to another paper (Satav et al., arXiv API 2026-11-30); not used
local: /home/tux/graphlab/papers/storage/2021-esfahani-localityanalysis.pdf sha256:7c76eab048eb518b17690cb642b2adf233d606df87ac8f23155bd189c38fb874
code: none read (Gorder commit 7ccdfe9 and Rabbit Order commit f67a79e used, §IV)
read: full
read_parts: [§I–X, Algorithm 1, Tables I–VII, Figs. 1–6]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, arai-2016-rabbitorder, lim-2014-slashburn, faldu-2019-dbg, balaji-2018-reordering, barik-2020-vertexreordering, boldi-2011-llp]
cited_by: [drescher-2023-boba]
---
**Problem and contract.** Explain why SlashBurn (SB), Gorder (GO) and Rabbit Order (RO)
help some graphs and hurt others, for a pull SpMV traversal (PageRank-like). Tools: a
trace-driven L3 simulator (§V-B, 15% total-miss error, 1.4% relative error), the N2N AID
spatial metric (mean gap between consecutive sorted in-neighbours, Eq. 1), miss rate by
degree, "effective cache size" (ECS), asymmetry and degree-range decomposition.

**How it works.** Five locality types (§IV-D): I neighbours of one vertex close (spatial);
II consecutive vertices share neighbours (temporal); III consecutive vertices have nearby
neighbours; IV–V shared-cache reuse across threads. N2N AID is close to the delta-coding
gap of one adjacency list, so it relates directly to compressed size (our inference; the
paper does not measure size). Their SpMV: pthreads, NUMA interleave, work stealing on
edge-balanced partitions, 8-byte vertex data, 1.2–2.1× faster than GraphGrind, GraphIt,
Galois (§III-B).

**Results, with their conditions.** 2× Xeon Gold 6130 (32 cores, 22 MB L3 per socket), 768
GB, no hyper-threading. Nine graphs, 1.0–7.9 B edges, zero-degree vertices removed (Table
I). Baseline "Bl" = input order. One SpMV traversal (Table IV, ms):
- Social: Twitter-MPI Bl 354, SB 339, GO 299 (−16%), RO 366 (+3%); Friendster Bl 771, SB
  761, GO 578 (−25%), RO 667 (−13%).
- Web: WebBase Bl 90, SB 145 (+61%), GO 89, RO 79 (−12%); SK Bl 117, SB 168, GO 109, RO
  109; Web-CC12 Bl 438, GO 311, RO 297 (−32%); UK-Union Bl 282, SB 486 (+72%), RO 285;
  ClueWeb09 Bl 2,221, SB 2,811 (+27%); GO and RO did not run on the largest graphs.
- Reorder time (Table II, s) and memory (GB): GO 5,697 s (Twitter-MPI), 4,894 s
  (Friendster), 6,587 s (Web-CC12), 19–33 GB; RO 35–139 s, 62–407 GB; SB 46–1,040 s, 29–116
  GB. RO's output varies run to run, up to ±5% (§IV-B): not deterministic.
- Twitter-MPI pull traversal: 100 K out-hubs cover 44% of edges; SK-Domain pull: 4% (Fig.
  6). Web graphs traverse faster in CSR (push-read), social graphs in CSC (Table VI).
- Fixes (§VIII, Table VII): stopping SB after its first iterations cuts preprocessing about
  in half and traversal 3–19%; restricting RO to an effective degree range cut Friendster
  preprocessing 139 → 103 s and Twitter-MPI 66 → 12 s with the same traversal time.

Labelled arithmetic (their numbers, one SpMV = one PageRank iteration): break-even
iterations = reorder time / time saved. GO: Friendster 4,894 s / 0.193 s ≈ 25,000;
Twitter-MPI 5,697 / 0.055 ≈ 104,000. RO: Friendster 139 / 0.104 ≈ 1,300; Web-CC12 72 /
0.141 ≈ 510; WebBase 37 / 0.011 ≈ 3,400. SB on web graphs never breaks even (slower).

**Limits.** One kernel shape (pull SpMV); BFS-like kernels are argued, not measured. Single
runs of RO. No size measurement. Simulation is L3 only. Input orders of the datasets are
whatever the sources ship (LAW web graphs are already well ordered, which is why SB and GO
gain little or lose there).

**Takeaways for Everygraph.**
- Strong negative-result evidence for m1-09 and m2-24: on already-ordered inputs (LAW web
  graphs) community and hub orders gain ≤ 12% or lose up to 72% for one SpMV; hours of
  Gorder pay back only after 10^4–10^5 iterations. This matches m1-09's twitter-sym result
  (input ids already good; Leiden DFS +7.6% bits). The log-gap gate (apply only if the new
  order's log-gap cost is lower) is the right guard; a kernel-side gate needs a kernel A/B.
- RO is not deterministic (±5%, §IV-B) and needs 62–407 GB: it fails D14 and our budget as
  published (see arai-2016-rabbitorder).
- Push vs pull asymmetry (Table VI): the best order depends on the traversal direction;
  our planner picks direction per kernel, so a single stored order cannot be optimal for
  all. Record this in m1-09's "what the order is for".
- N2N AID ≈ our log-gap cost per list: one metric can serve the encoder's locality score
  (challenge 7) and the planner's explain().
- Cheapest falsifiable test: none new; m1-09's A/B table already covers PageRank, BFS, WCC.

**Safe claims and do-not-claim.** Safe: on a 32-core Xeon Gold 6130, Gorder cut one pull
SpMV by 16–25% on Twitter-MPI and Friendster but took 1.4–1.6 h to compute (Tables II, IV);
SlashBurn slowed LAW web graphs by 27–72% (Table IV); Rabbit Order output varied up to ±5%
between runs (§IV-B). Do not claim: any compression effect; results for BFS or CC; the
arXiv id 2111.12281 for this paper.

**Citation leads.** Ref [31]: the same authors' "How do graph relabeling algorithms improve
memory locality?" (ISPASS 2021, pp. 84–86), the short precursor. Their later hub-centred
locality work: search Crossref by author, not yet done. Mukkara et al. BDFS; Jaleel et al.
RRIP; space-filling curves for graphs (refs [63], [64]). Citers: parent chase (G).

**Decision proposed.** monitor. It is evidence for the m1-09 gate and against Gorder and
SlashBurn as stored orders; monitor the authors' later hub-tiling work for kernel-side
locality.
