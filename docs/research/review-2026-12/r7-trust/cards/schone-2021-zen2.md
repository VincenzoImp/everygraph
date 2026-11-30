---
id: schone-2021-zen2
title: Energy Efficiency Aspects of the AMD Zen 2 Architecture
authors: Robert Schöne, Thomas Ilsche, Mario Bielert, Markus Velten, Markus Schmidl, Daniel Hackenberg
year: 2021
venue: IEEE Cluster 2021
doi: 10.1109/Cluster48925.2021.00087
arxiv: 2108.00808
record: arxiv:2108.00808
fulltext: https://arxiv.org/pdf/2108.00808
local: /home/tux/graphlab/papers/measurement/2021-schone-zen2-energy.pdf sha256:84beaf434a131b95f3e55d2317eeb5f4bb3029f7442a1e2e600a44d6aee8261b
read: partial
read_parts: [abstract, §I–II, §VII RAPL (re-read for this card, incl. Fig. 9); the rest was read in full by the 2026-11 review (sota-measurement.md row 16)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [raffin-2024-rapl-software]
---
**Problem and contract.** How AMD Zen 2 (EPYC 7502) manages frequency, idle states and
power, and how good its RAPL energy counters are, against external AC measurement.

**Results, with their conditions.** RAPL on Zen 2 is **modelled, not measured**: compute-
only workloads show inconsistent power, memory-access energy is not fully captured, there
is **no DRAM domain**, and the package domain reports much lower power than the external
meter; RAPL "cannot be used to accurately estimate and therefore optimize for total system
power", unlike Intel since Haswell (§ VII, Fig. 9). Frequency changes wait for a 1 ms
window; an idle sibling thread at a higher P-state lifts the active core's frequency.

**Limits.** One server CPU generation (Zen 2); our host is Zen 4 desktop (Ryzen 9 7950X).
That Zen 4 behaves the same is an inference; Raffin & Trystram confirm only that Zen 1–4
expose package and core domains, not their accuracy.

**Takeaways for Everygraph.** For m9-17: energy from RAPL on this host may compare two
runs of ours on the same machine (same model, same bias) as an exploratory ratio, but it
is not machine energy and not comparable across vendors; it needs root access
(lipp-2021-platypus). An external meter (a smart plug with logging) is the honest
alternative; it needs hardware the host does not have (the owner's hands).

**Safe claims and do-not-claim.** Safe: "on Zen 2, RAPL energy is modelled and misses
memory energy." Do not write energy numbers from RAPL on AMD as measured joules.

**Citation leads.** Hackenberg et al. 2013/2015 (Intel RAPL validation); Raffin & Trystram
2024; Zen 3/Zen 4 RAPL validation (not found yet).

**Decision proposed.** adopt as the rule for m9-17's energy column; defer energy itself.
