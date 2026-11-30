---
id: mackenzie-2019-bpreproducibility
title: "Compressing Inverted Indexes with Recursive Graph Bisection: A Reproducibility Study"
authors: Joel Mackenzie, Antonio Mallia, Matthias Petri, J. Shane Culpepper, Torsten Suel
year: 2019
venue: ECIR 2019 (Advances in Information Retrieval, LNCS 11437), pp. 339–352
doi: 10.1007/978-3-030-15712-8_22
record: crossref:10.1007/978-3-030-15712-8_22
fulltext: author copy (local PDF; origin as recorded in /home/tux/graphlab/papers/storage/)
local: /home/tux/graphlab/papers/storage/2019-mackenzie-bpreproducibility.pdf sha256:51de944b33acf800bfe6bcf00d6ed77de3e2072cb5e3e2028ce45576e49133bd (txt: .../storage/txt/2019-mackenzie-bpreproducibility.txt)
code: https://github.com/pisa-engine/ecir19-bisection @ e56decba24ababcc9ade8d50a7b66b51e8393a0f (licence file not found on raw.githubusercontent main/master; not cloned); BP also in https://github.com/pisa-engine/pisa @ 775ad8a889b8205df4b82f69283ec2a4f06610dd (licence not checked)
read: full
read_parts: [§1–5, Algorithm 1, Tables 1–3, Figs. 1–2]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2016-bp, ottaviano-2014-pef, lemire-2018-streamvbyte]
cited_by: [mackenzie-2021-fasterbp, mackenzie-2022-bptradeoffs]
---
**Problem and contract.** A clean-room reimplementation of BP (dhulipala-2016-bp) for
inverted indexes, to check that the original gains hold and to publish code. Same contract:
a document (vertex) permutation; query results unchanged (checked on test queries, §4).

**How it works.** Algorithm 1 (p. 5) restates BP with an explicit move-gain formula. The
engineering that the original omitted (§3.1): a VarintGB-compressed forward index as input;
pointer swaps instead of moving documents; TBB fork-join over subtrees; per-partition term
degrees in a thread-local array cleared in O(1) by a generation counter (V[i] valid iff
G[i] = C); a per-term gain cache with two branch-hinted variants; SIMD log terms; parallel
sort (Intel PSTL). Leaves are sorted by document id. Only posting lists of ≥ 4,096 entries
drive the reordering; all are compressed (Table 1). 20 iterations, depth log n − 5. The
initial split is "sort by id, cut in half": the input order is the initialization (§4.3).

**Results, with their conditions.** 2× Xeon Gold 6144, 512 GiB, 32 threads, idle machine
(§4).
- Size (Table 2, bits per posting, docIDs): BP beats the best baseline by 2–15% and Random
  by up to ~50% (PEF). Against the natural (URL or crawl) order, PEF: Gov2 4.37 → 3.67
  (−16%), ClueWeb09 6.12 → 5.49 (−10%), CC-News 3.38 → 3.31 (−2%), Wikipedia 7.83 → 6.17
  (−21%). Stream VByte gains little: Gov2 11.44 → 11.30 (−1.2%), CC-News 10.92 → 10.92.
- Time (Table 3): NYT 2 min, Wikipedia 5, Gov2 28, ClueWeb09 90, CC-News 97 min. Original
  paper: Gov2 29, ClueWeb09 129 min; not comparable (Indri vs Tika postings, other servers).
- Memory (§4.2): CC-News peak 110 GiB including the graph, for a 25 GiB compressed forward
  index (4.4×); the gain cache trades memory for time.
- Iterations (Fig. 1): a better input order needs fewer iterations and less time per
  iteration; ClueWeb09 from Natural or Minhash is competitive at 10 iterations (~50 min).
  Random input is slower and ends worse.
- Initialization changes final LogGap by at most ±5%, no consistent winner (§4.3, Fig. 2).
  Depth log n − 5 confirmed; even on CC-News, BP only starts to beat the input order at
  depth ~14 and converges at 19–20 (Fig. 2).
- Left out: graph data (indexes only), kernel or query speed, determinism, thread scaling.

**Limits.** Indexes, not graphs. The Stream VByte column matters for us: a byte-aligned
codec turns most of BP's LogGap gain into nothing on indexes (Table 2: Gov2 LogGap −19%,
SVByte −1.2%). On graphs our codec 0 still gained 8–16% from BP (m1-09), because graph gaps
are larger than 1 byte far more often; the paper does not test graphs. No determinism
claim; parallel sort with equal gains can depend on the schedule (our inference).

**Takeaways for Everygraph.**
- Our codec is Stream VByte. Table 2 is a warning: byte codecs capture less of a reorder
  than bit codecs. m1-09 already saw it on graphs (codec 0 −16% against BV −29% on orkut).
  The 0124 variant (m1-16) is the cheap way to recover part of it.
- Input order as initialization (§4.3) is cheaper than random when the input is already
  ordered (Fig. 1). For m2-24: start from the input ids (m1-09 measured 11.87 against 11.91
  BV bits on lj, no quality loss) and allow fewer iterations when the input log-gap is
  already low. Cheapest test: run lab `bp.rs` on twitter-sym from input ids with 10
  iterations and compare time and bits with the 9,714 s run.
- The O(1)-clear degree array (§3.1) answers the lab's objection to rgbisect (two n-sized
  arrays per subproblem): one thread-local array plus a generation counter. Pure Rust,
  wasm-safe, bounded memory: thread count × n counters.
- Memory: plan for ~4× the compressed input in a BP rewrite (their 110/25 GiB); our budget
  accountant must refuse below a measured minimum (m2-24 scope).

**Safe claims and do-not-claim.** Safe: an independent reimplementation reproduced BP's
index gains on six collections (Table 2); BP times on a 32-thread Xeon Gold 6144 (Table 3);
initialization changes LogGap by ≤ 5% (§4.3); Stream VByte gained ≤ 2.6% from BP on these
indexes (Table 2). Do not claim: any graph result from this paper; that the O(1)-clear
array is their invention (they cite Fredriksson–Kilpeläinen for the related idea); any
determinism.

**Citation leads.** Wang and Suel PVLDB 2019 (reordering for faster intersection, swap
cycles); Ding–Attenberg–Suel WWW 2010; Silvestri ECIR 2007 (URL order); Hawking–Jones ADCS
2012; Fredriksson–Kilpeläinen SPE 2016 (array initialization).

**Decision proposed.** adopt (as engineering reference for m2-24: input-order start,
generation-counter degree arrays, memory planning); its numbers are index-only.
