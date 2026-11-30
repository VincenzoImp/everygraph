---
id: faldu-2019-dbg
title: A Closer Look at Lightweight Graph Reordering
authors: Priyank Faldu, Jeff Diamond, Boris Grot
year: 2019
venue: IISWC 2019 (IEEE International Symposium on Workload Characterization), pp. 1–13
doi: 10.1109/IISWC47752.2019.9041948
arxiv: 2001.08448
record: crossref:10.1109/iiswc47752.2019.9041948; arxiv:2001.08448
fulltext: https://arxiv.org/abs/2001.08448 (v2)
local: /home/tux/graphlab/papers/storage/2020-faldu-dbg.pdf sha256:477bec16895d8297fff7d36e6ed1b957e24025580105fe360a2ac673fc66f709
code: https://github.com/faldupriyank/dbg @ 3737683c0a0bcff6469a4691c16f51425a6bbfd3 (Apache-2.0, LICENSE on raw.githubusercontent; repo also carries Ligra, GAP and Balaji et al. code under their own licences); read ligra/dbg.h only (fetched, not cloned)
read: full
read_parts: [§I–VII, Listing 1, Tables I–XII, Figs. 3–11; code ligra/dbg.h:313–375 (generateDBGMapping)]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, balaji-2018-reordering, shun-2015-ligraplus]
cited_by: [koohiesfahani-2021-localityanalysis, drescher-2023-boba, zhang-2025-frontorder, chen-2026-rebo]
---
**Problem and contract.** A lightweight, skew-aware vertex order for in-memory graph
analytics (Ligra, 40 threads). Goal: pack hot (high-degree) vertices' properties into few
cache lines while keeping the input order's community structure. Results unchanged (roots
mapped, §V-A).

**How it works.** Listing 1: K groups with geometric degree ranges; each vertex goes to
the group of its degree; within a group the input relative order is kept; groups are laid
out hottest first. Default 8 groups: [32A, ∞), [16A, 32A), …, [A, 2A), [A/2, A), [0, A/2),
A = average degree (§V-C). Sort, HubSort and HubCluster are special cases (Table V). Code
(`ligra/dbg.h:313–375`): integer A = m / n; thresholds with `<=`; one OpenMP
`schedule(static)` pass into per-thread bucket lists, joined in thread order. That is a
stable partition: the result does not depend on the thread count. Memory: the bucket lists
and the new-id array, about 8 bytes per vertex. Degree used: out-degree for pull-push
kernels, in-degree for push kernels (Table VIII), a per-kernel choice.

**Results, with their conditions.** 2× Xeon E5-2630 v4 (Broadwell, 25 MB LLC each), 40
threads, 128 GB, THP on; 10 timed runs after one warm-up, CoV ≤ 2.3% (§V-B). Baseline =
"no reordering" = the dataset's input order. Graph loading excluded.
- Speed-up excluding reorder time, mean of 40 points (Fig. 6, §VI-A): DBG 16.8%, Gorder
  18.6%, HubCluster 11.6%, Sort 8.4%. Unstructured inputs (kr, pl, tw, sd): DBG 28.1%,
  Gorder 31.5%. Structured inputs (lj, wl, fr, mp): DBG 6.5%, Gorder 6.9%, Sort −3.7%,
  slow-downs up to 38.4% for Sort/HubSort; DBG worst −4.9% on 4 points.
- PRD (push) slows with most orders (coherence traffic, Fig. 9).
- Random relabelling costs 9.6–28.5% (Radii, cache-block granularity, Fig. 3).
- No-skew graphs (uniform, road): skew-aware orders change time by ≤ 1.2% (Fig. 7).
- With reorder time (Fig. 10, tw, sd, fr, mp): DBG net +6.2% mean, net gain on 14 of 20
  points, up to 31.4%; Gorder down to −96.5%.
- Break-even in PageRank iterations (Table XII): DBG 1.9 (tw), 2.4 (sd), 3.2 (fr), 4.4
  (mp); Sort 3.3–18.2; Gorder 112–1,359, and that is after dividing Gorder's single-thread
  time by 40 (§V-C), an optimistic assumption.
- SSSP: DBG needs about 8 traversals to net +11.5% (Fig. 11).
- Not measured: compressed size, BFS alone, memory, cold cache.

**Limits.** The authors': gains depend on skew and on whether the input order is
"structured"; small graphs (lj, wl) fit their hot set in L3 and gain little. Ours: their
"structured" label is defined by Random's slow-down (> 25%, Table IX), a property of the
input order, not of the graph. Sizes not measured. The degree choice per kernel means one
stored order cannot be "the DBG order" for all kernels.

**Takeaways for Everygraph.**
- m1-09 already has a `dbg` arm (8 groups). Its numbers agree in shape: Friendster
  (structured here, fr) PageRank 0.54, BFS 0.75, WCC 0.82; twitter-sym BFS 0.78, WCC 0.66;
  bits −8.6% Friendster, −3.1% twitter-sym, +2.5% lj (m1-09 `results/README.md`). DBG's
  paper reports fr PR gains only in a bar chart, so no like-for-like ratio.
- DBG is the cheapest locality win: one stable pass, deterministic at any thread count
  (verified in the code), O(n) memory, pure Rust in ~30 lines, wasm-safe. It costs 0.1–1.7 s
  in m1-09. Break-even of 2–5 PageRank iterations (Table XII) makes it a candidate for a
  planner-time working copy (not the stored order), when a kernel is run many times.
- For storage, DBG is not a size order (+2.5% on lj). The log-gap gate of m1-09 would reject
  it where it hurts.
- Cheapest falsifiable test: in m1-09, compare `dbg` built from in-degree against
  out-degree on Friendster PageRank (pull) and on bits.

**Safe claims and do-not-claim.** Safe: on a 40-thread Broadwell with Ligra, DBG gave 16.8%
mean speed-up over the input order across 40 kernel × graph points, against 18.6% for Gorder
(§VI-A); DBG amortizes in 2–5 PageRank iterations on four billion-edge graphs (Table XII).
Do not claim: that DBG reduces storage size; Gorder's break-even as measured (it is divided
by 40); per-kernel numbers beyond the text (bars only).

**Citation leads.** Faldu et al. GRASP (HPCA 2020, domain-specialized cache management,
ref [44]); Mukkara et al. BDFS (MICRO 2018, ref [37]); Zhang et al. Cagra (ref [5]); Beamer
GAP; Jaleel et al. RRIP.

**Decision proposed.** experiment: already an m1-09 arm; consider it as an opt-in in-memory
working-copy order for repeated kernels, never as the stored default.
