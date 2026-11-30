---
id: jamet-2024-sdc
title: Practically Tackling Memory Bottlenecks of Graph-Processing Workloads
authors: Alexandre Valentin Jamet, Georgios Vavouliotis, Daniel A. Jiménez, Lluc Alvarez, Marc Casas
year: 2024
venue: IPDPS 2024, 1034–1045
doi: 10.1109/IPDPS57955.2024.00096
record: crossref:10.1109/IPDPS57955.2024.00096
fulltext: slides only: Zenodo 10.5281/zenodo.11398317 (CC-BY); the accepted version at UPCommons hdl 2117/411973 is behind an anti-bot check, not bypassed
local: /home/tux/graphlab/papers/r2-kernels/2024-jamet-sdc-slides.pdf sha256:57b31dcd795723d0bee6694741dc3867159c39308e4f5af0273e9c83eec5090b
read: abstract
read_parts: [abstract (Semantic Scholar), slides in full] (delegated)
retrieved: 2026-11-30
area: r2-kernels
cites: []
cited_by: []
---
**Problem and contract.** Hardware: a predictor sends irregular loads to a small side cache next to L1D.

**How it works.** Not covered at this read depth.

**Results, with their conditions.** ChampSim, Cascade Lake model, the GAP workloads single-threaded: 20.3% geomean speed-up; 78.6% of L1D misses also miss L2 and LLC.

**Limits.** Not covered at this read depth.

**Takeaways for Everygraph.** No software lever on Zen 4.

**Safe claims and do-not-claim.** Not covered at this read depth.

**Citation leads.** Not covered at this read depth.

**Decision proposed.** reject (hardware).
