---
id: nguyen-2014-dig
title: Deterministic Galois: On-demand, Portable and Parameterless
authors: Donald Nguyen, Andrew Lenharth, Keshav Pingali
year: 2014
venue: ASPLOS '14, 499–512
doi: 10.1145/2541940.2541964
record: openalex:W2171322121
fulltext: local copy (kernels review)
local: /home/tux/graphlab/papers/kernels/2014-nguyen-deterministic-galois.pdf sha256:29e27d31fc59b359dfea8becd52881783bd0e5afa01dcdda7f182a8b8efe3d3a
read: full
read_parts: [§1–7, Fig. 1–3 (pseudocode), Fig. 4–5, Fig. 7–12 (numbers stated in text and Fig. 9–10 tables)]
retrieved: 2026-11-30
area: r7-trust
cites: [blelloch-2012-internal, bocchino-2009-default]
cited_by: []
---
**Problem and contract.** Run a non-deterministic Galois program (unordered task pool,
cautious tasks with neighbourhoods) deterministically on demand. Three requirements:
on-demand (switch by a flag), portable (output independent of thread count and machine),
parameterless (tuning knobs must not change the output).

**How it works.** DIG scheduling (§3, Fig. 2–3): rounds. Each round takes a window (a
prefix) of tasks sorted by a deterministic id; inspect phase: every task writes its id
as a max-mark on all locations of its neighbourhood; select phase: a task whose marks all
hold its id is in the independent set and executes; others go back to the next round.
New tasks get ids (parent id, k-th child) and are sorted. The window size adapts from
the commit ratio of the previous round (shrink below a target, double above it): a
function of counts only, so it is thread-independent (§3.2). Continuation optimization:
keep the inspect-phase state and resume instead of re-executing (§3.3).

**Results, with their conditions.** Machines: m4x10 (4× ten-core Xeon E7-4860, 40 thr),
m4x6, numa8x4. Apps: bfs, dmr, dt, mis, pfp; PBBS and Lonestar inputs (bfs/mis: random
graph 10^7 nodes, 5 neighbours each). At the maximum thread count (§5):
- non-deterministic Galois (g-n) median 4.2× faster than DIG-deterministic (g-d);
- g-n 2.4× faster than handwritten deterministic PBBS; g-d at 0.62× of PBBS (0.70×
  without mis) (Fig. 9);
- Fig. 9, m4x10 at max threads (time_PBBS / time_var): bfs g-n 1.64, g-d 0.37; mis g-n
  0.59, g-d 0.14; dmr g-n 2.90, g-d 0.70;
- continuation optimization: median 1.14× (Fig. 10);
- CoreDet (instruction-count determinism) median 3.7× slowdown, 1.3–55× (§5.2).
- Cause (§5.4): DRAM accesses explain the efficiency loss (β = 0.35, R² = 0.72, 110
  points); non-deterministic code exploits intra-task locality (no inspect/execute
  split) and input locality (Fig. 12: on a space-filling-curve-ordered mesh g-n far
  outperforms g-d and PBBS; on a randomized input PBBS is slightly faster than g-n).
- Abort ratio of g-n ≈ 0 even at 40 threads; deterministic variants abort more because a
  round inspects more tasks than there are threads (§5.1).

**Limits.** Fine-grain irregular apps only; no community detection or label
propagation; maximal matching excluded "because of its similarity to" MIS. The authors
note their conclusion differs from Blelloch et al. 2012 because of algorithm mismatch.

**Takeaways for Everygraph (question 2: why 2.4–3.0× and the plateau at 8 threads).**
1. Their diagnosis predicts ours: a deterministic round structure separates decide and
   commit in time and ignores input locality. Our sub-rounds draw nodes in random groups
   of 16 at level 0 (level.rs ROUND_SHIFT = 4), so consecutive ids, which the stored
   order makes neighbours, are spread over sub-rounds. Test: perf stat LLC/DRAM misses,
   det vs fast mode, lj at 8 and 16 threads; if misses explain the gap (as R² = 0.72
   here), try larger groups (ROUND_SHIFT 6–8) or sub-rounds as contiguous id ranges
   drawn per round, then check modularity across seeds 0–4.
2. Adaptive window from the commit ratio is a deterministic, parameterless way to size
   rounds. Our count is clamp(next_pow2(n_level/65,536), 4, 1,024): 64–128 sub-rounds per sweep
   on lj/orkut (arithmetic from node counts), each ending in a barrier. A rule driven by
   the previous sweep's move count is deterministic too (counts do not depend on threads).
3. Expect a floor: even hand-tuned deterministic code (PBBS) was 2.4× slower than
   non-deterministic Galois here. A target of ≤ 1.5× (issue #18) is ambitious; this
   paper is evidence for keeping `fast` as an explicit opt-in (ADR 0014).

**Safe claims and do-not-claim.** Safe: "on fine-grain irregular kernels, deterministic
scheduling cost a median 4.2× vs non-deterministic Galois, mostly through lost locality
(Nguyen et al. 2014)". Do not apply 4.2× to Leiden directly; different workload.

**Citation leads.** Kulkarni et al. (Galois, optimistic parallelism); Devietti et al.
DMP; Olszewski et al. Kendo; Bergan et al. CoreDet; Hassaan et al. on ordered algorithms
(Kinetic Dependence Graphs, 2015, title not verified).

**Decision proposed.** experiment: locality test of det Leiden (misses, ROUND_SHIFT,
round sizing by commit ratio).

**Round 2 (2026-11-30), qualification.** r3-communities (synthesis § 2.5) notes that
Mt-KaHyPar's deterministic clustering splits vertices into random sub-rounds, which
scatters memory access as much as ours, yet costs only 1.16–1.24× (krause-2025-detjet
§ 7.2). So lost locality alone does not explain our 2.4–3.0×. The DIG result stays valid
for generic deterministic scheduling; for Leiden, the per-sub-round fixed costs are the
first suspect, and the LLC/DRAM miss counts become a side measure in r3's E1.

