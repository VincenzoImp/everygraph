---
id: beamer-2015-gap
title: The GAP Benchmark Suite
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: arXiv technical report (v4, 16 May 2017)
arxiv: 1508.03619
record: arxiv:1508.03619 (v4)
fulltext: https://arxiv.org/pdf/1508.03619v4
local: /home/tux/graphlab/papers/measurement/2015-beamer-gap.pdf sha256:7a84108f196fcfc570432ea1fb4e35ae3f713bf06026c5a839f5a48d60228c16 (txt: /home/tux/graphlab/papers/measurement/txt/2015-beamer-gap.txt)
code: https://github.com/sbeamer/gapbs (not read for this card)
read: full
read_parts: [§1, §2.1 kernels and correctness, §2.2 graphs, §2.3 measurement rules, Table 1, §3 reference code and verifiers, App. A]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** A written specification for shared-memory graph benchmarks: six
kernels (BFS, SSSP, PR, CC, BC, TC), five graphs (twitter, web sk-2005, road USA, kron and
urand at 2^27 vertices), and rules for what is timed. The spec is separate from the C++/OpenMP
reference code; any conforming implementation may be compared (§1).

**Run rules (what is timed).** §2.3:
- Load and build are not timed; each trial may assume the graph is loaded.
- Everything else is timed: data structures other than the graph, solution allocation,
  any graph conversion or relabelling for one kernel, and mapping outputs back to
  original labels.
- The graph is the only thing reused between trials: "the purpose of repeated trials is to
  measure variance, not to amortize optimizations."
- One layout for all kernels; a layout change that helps only one kernel is illegal. Removing
  duplicate edges and self-loops, and reordering neighbours, are legal.
- One implementation per kernel for all graphs. Topology-specific choices must be a hybrid
  with a runtime heuristic inside the timed region. No per-graph parameters except Δ for
  SSSP; per-platform parameters are allowed.
- Trials (Table 1): BFS and SSSP 64 trials from 64 sources; BC 16 trials of 4 sources; PR and
  CC 16; TC 3. Sources are random non-zero-degree vertices from a deterministic selector.
- SSSP weights for unweighted graphs: uniform integers 1–255 from deterministic code.
- 32-bit vertex ids and outputs allowed; > 2^32 edges must work.

**Verification.** Property checks where many answers are right: BFS parent tree (source is
its own parent, edge exists, depth[parent] = depth − 1, via a serial BFS); CC labels by one
traversal per label. Comparison with a different serial algorithm for SSSP (Dijkstra), BC
(another Brandes) and TC. PR is correct if one more classic iteration changes the scores by
an L1 sum < 1e-4 (§2.1, §3).

**Limits.** The spec does not say which statistic to report (mean, median, distribution) or
how to show variation; it fixes only trial counts. No machine-state rules (frequency, SMT,
NUMA, warm-up, page cache). Load and build time are out of scope, which hides the cost that
dominates single-use runs. §3 claims floating-point SSSP has "no concerns about numerical
reproducibility" because sums follow the path order; two equal-weight paths can still round
differently, so this holds for the integer weights it prescribes, not in general (my
reading). The graph set is from 2015; road is the only high-diameter graph.

**Takeaways for Everygraph.**
1. m8-03 already uses 64 seeded non-zero-degree sources and charges relabelling to the
   kernel. Add two GAP rules to the written protocol: "only the graph is reused between
   trials; solution buffers are allocated inside the timed region" and "one code path and
   parameter set for all graphs; any adaptive choice is timed". Cheap test: a run where the
   second trial is faster than the first by more than the A/A spread flags reuse.
2. Our result hash (bit-identical) is stronger than GAP's verifiers, but GAP's property
   checks still work when we compare against other tools that return a different valid BFS
   tree; keep both in m8-03 rows.
3. Report what GAP leaves out: load/build time (T_l) next to kernel time, and a CI, as
   m8-03 plans. Use GAP's PR tolerance definition when comparing to GAP numbers.

**Safe claims and do-not-claim.** Safe: "we follow GAP's timing rules (load excluded,
per-kernel conversion included, 64 sources)". Do not write "GAP-compliant" unless every rule
above holds, including no per-graph parameters.

**Citation leads.** Beamer's thesis (2016) and workload characterization (IISWC 2015); Graph
500 rules; Graphalytics (iosup-2016-graphalytics); GAIL metric.

**Decision proposed.** adopt (two rules into the m8-03 protocol).
