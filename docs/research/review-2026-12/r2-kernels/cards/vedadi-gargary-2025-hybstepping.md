---
id: vedadi-gargary-2025-hybstepping
title: "Hyb-Stepping: Hybrid Stepping for Parallel Shortest Paths"
authors: Ashkan Vedadi Gargary, Sakib Fuad
year: 2025
venue: FCPC 2025 (FastCode Programming Challenge), 48–54
doi: 10.1145/3711708.3723447
record: crossref:10.1145/3711708.3723447
fulltext: owner download (ACM DL, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r2-kernels/2025-vedadi-gargary-hybstepping.pdf sha256:56ed47d36ee95a40dc6e98f3483ec148d47336da620c20eb3c537b76c64c5f3f
read: full
read_parts: [§1–6, Tables 1–4, Figs. 1–3]
retrieved: 2026-11-30
area: r2-kernels
cites: [dong-2021-rho-stepping, dong-2024-pasgal, meyer-1998-delta-stepping]
cited_by: []
---
**Problem and contract.** SSSP with positive weights; pick Δ*-stepping or ρ-stepping and
its parameter from graph statistics instead of by hand.

**How it works.** Four ratios of n and the average degree σ = m/n (σ, r = n/σ, n/σ²,
σ/n²) sort a graph into one of eight classes; each class maps to one method and one
parameter (Table 2: Δ = 2^10 or 2^20, ρ = 2^10 or 2^13). Built on Dong et al.'s and
PASGAL's code with small changes (sorted lists, symmetric relaxation, sample of 100 for
ρ's threshold).

**Results, with their conditions.** 24 cores (AWS c5d.12xlarge class); the 8 contest
graphs, which are also the graphs the table was tuned on. 440 M edges/s against 250 M for
the best fixed Δ and 303 M for the best fixed ρ (Fig. 1).

**Limits.** The class boundaries are fitted to the eight evaluation graphs; no held-out
graph; weights are the contest's; no comparison with GAP or Wasp.

**Takeaways for Everygraph.** Confirms T9 (no fixed Δ is good for every graph:
1.5–1.8× here between the best fixed and the best per-graph choice) and adds nothing to
P7's data-only rule Δ = median(sampled w)/average degree, which is derived from the
data and not fitted to a benchmark set.

**Safe claims and do-not-claim.** Safe: "on eight graphs the best per-graph stepping
choice was about 1.5× faster than the best fixed one (Vedadi Gargary and Fuad 2025)".
Do not cite its classifier as general.

**Citation leads.** hu-2025-fcpc-sssp; dantonio-2025-adamw (same contest).

**Decision proposed.** reject (supports T9 only).
