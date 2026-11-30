---
id: jamet-2024-sdc
title: Practically Tackling Memory Bottlenecks of Graph-Processing Workloads
authors: Alexandre Valentin Jamet, Georgios Vavouliotis, Daniel A. Jiménez, Lluc Alvarez, Marc Casas
year: 2024
venue: IPDPS 2024, 1034–1045
doi: 10.1109/IPDPS57955.2024.00096
record: crossref:10.1109/IPDPS57955.2024.00096
fulltext: owner download (IEEE Xplore), 2026-11-30; slides from Zenodo 10.5281/zenodo.11398317 (CC-BY)
local: /home/tux/graphlab/papers/r2-kernels/2024-jamet-sdc.pdf sha256:45b14c14aae29d4e94c7e77871448e86a4b4f8cfd59f7eacf2cb8912beca97da; slides /home/tux/graphlab/papers/r2-kernels/2024-jamet-sdc-slides.pdf sha256:57b31dcd795723d0bee6694741dc3867159c39308e4f5af0273e9c83eec5090b
read: full
read_parts: [§I–V, Algorithm 1, Tables I–IV, Figs. 1–14; §VI related work skimmed]
retrieved: 2026-11-30
area: r2-kernels
cites: [beamer-2015-gap, balaji-2021-popt]
cited_by: []
---
**Problem and contract.** A hardware change: a PC-indexed stride predictor (LP, 32
entries) sends loads with large strides to a small Side Data Cache (SDC, 8 KB, 1 cycle)
next to L1D, bypassing L2 and LLC, with a directory extension for coherence. About
10 KB per core.

**How it works.** LP keeps per PC the last block address and a shifted sum of strides;
above a global threshold (τ = 8 blocks) the load goes to the SDC; a miss there fills
from DRAM into the SDC only, so irregular data does not pollute L1D, L2 and LLC.

**Results, with their conditions.** ChampSim simulation of a Cascade Lake-like core
(Table I); the six GAP kernels on six graphs (36 workloads), SimPoints of 200 M
instructions, single thread; 50 random 4-thread mixes of independent single-thread
workloads. Baseline: 78.6% of L1D misses also miss L2 and LLC (Fig. 2). SDC+LP: 20.3%
geomean speed-up single-core, 20.2% on the mixes; T-OPT 9.4%, doubling the LLC 11.2%; an
"expert programmer" who routes data structures by hand gets 19.1% (Fig. 13).

**Limits.** Simulation only; no multi-threaded single workload (the 4-core mixes are
independent programs); needs new hardware.

**Takeaways for Everygraph.** No software lever. One fact supports P0's prior: in the
GAP kernels on large graphs, L2 and LLC serve almost none of the irregular loads, so the
cost per random access is a DRAM latency. A software analogue (non-temporal or
streaming hints on the random-access array) is not proposed and is not supported by
this paper.

**Safe claims and do-not-claim.** Safe: "In simulation, 78.6% of L1D misses of the GAP
kernels also missed L2 and LLC (Jamet et al. 2024, Fig. 2)." Do not cite it as a
measurement on real hardware.

**Citation leads.** T-OPT/P-OPT (balaji-2021-popt); DROPLET; IMP prefetcher.

**Decision proposed.** reject (hardware).
