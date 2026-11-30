---
id: duplyakin-2023-ordering
title: Avoiding the ordering trap in systems performance measurement
authors: Dmitry Duplyakin, Nikhil Ramesh, Carina Imburgia, Hamza Fathallah Al Sheikh, Semil Jain, Prikshit Tekta, Aleksander Maricq, Gary Wong, Robert Ricci
year: 2023
venue: USENIX ATC '23
doi: none (USENIX open access)
record: s2:dee0652584849bfa914cd1c009bea949ccec4d5b (DBLP conf/usenix/DuplyakinRISJTM23)
fulltext: https://www.usenix.org/system/files/atc23-duplyakin.pdf
local: /home/tux/graphlab/papers/measurement/2023-duplyakin-ordering-trap.pdf sha256:d6526d8e7c74f1d295b5f5afc805f9153aeb57a1f64ecd8bc22e88e209a7356c
read: partial
read_parts: [abstract, §1, §2 survey (Table 1), §3 method (Alg. 1-2), §4 dataset, §5 analysis (Table 2, Fig. 4-6); §6 OrderSage and §7 case studies skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [abedi-2017-rmit, maricq-2018-variability, mytkowicz-2009-wrongdata]
cited_by: []
---
**Problem and contract.** Does the order of trials inside a run change results enough to
change conclusions? A method to test it, a 9-month data set, and a tool (OrderSage).

**How it works.** Alg. 1: pick a fixed baseline order; define a reset (here: reboot) between
runs; run half of the runs in the fixed order and half in a fresh random permutation,
interleaving the two kinds over time; per test, Kruskal-Wallis between fixed and random
order with Bonferroni correction. Alg. 2: rank-based 95% CIs of the median for each
order. Case 1: CIs do not overlap ("could change conclusions"); case 2: a median lies in
the other's CI; case 3: inconclusive.

**Results, with their conditions.** ~2.3 M trials of 25 benchmarks (STREAM and other
memory and CPU microbenchmarks) on > 1,700 CloudLab servers of 13 hardware types, > 9,000
runs. Configuration = {test, hardware type}.
- Fig. 4: percent difference of means, fixed vs random order: average |delta| 8% (memory),
  7.3% (CPU); "the order can bias performance by 50% or more" for some configurations.
- Fig. 6: case 1 for 81% of memory and 56% of CPU configurations, "72% of all
  configurations".
- Table 1, 56 papers with all three AEC badges from OSDI '21, SOSP '21, EuroSys '22: 36-37
  artifacts (64-66%) use a fixed order; 17 (30%) leave it undefined; none randomise;
  "53-54 artifacts out of 56 (94-96%) used undefined or fixed orderings". Reset procedures
  in 16-27 artifacts (29-48%).

**Limits.** Microbenchmarks; with millions of points, CIs are tiny, so "non-overlapping"
can flag small differences (case 1 means "order changes the median", not that a published
conclusion flips). Random order converts order bias into variance; it does not say which
order is "right".

**Takeaways for Everygraph.**
1. Correction to sota-measurement.md § 2: "94% of artifacts use one fixed order" is wrong;
   64-66% use a fixed order and 94-96% use a fixed or undefined order (Table 1).
2. Our harness: `--interleave` gives random-order rounds; the default is fixed order.
   What is missing is Duplyakin's order-sensitivity test: m3-26 already plans "interleaving
   checked against run order" - use their design: alternate fixed-order and random-order
   runs (not one each), Kruskal-Wallis plus CI overlap per case, recorded in the result file.
3. Their reset is a reboot. Ours is a settle window and a cgroup; we cannot reboot in a
   coordinator window. State that limit in bench/README.md.

**Safe claims and do-not-claim.** Safe: "on 1,700 servers, fixed vs random trial order
gave non-overlapping median CIs for 72% of microbenchmark configurations (Duplyakin et al.
2023, Fig. 6)". Do not say 72% of conclusions were wrong, or that 94% use a fixed order.

**Citation leads.** OrderSage (artifact of the paper); NPBench case study (§ 7); Maricq
2018; Mytkowicz 2009.

**Decision proposed.** adopt: run the order-sensitivity test once per spec family (m3-26)
and make interleaving the default for official comparisons.
