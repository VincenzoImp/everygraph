---
id: dauner-2026-sampling
title: Evaluating the Influence of Measurement Frequency on Energy Readings Using Intel RAPL and NVIDIA NVML
authors: Maximilian Dauner, Manuel Steinberg, Andreas Brunnert, Benedikt Schicker, Benedikt Zönnchen
year: 2026
venue: HotCarbon 2026; ACM SIGENERGY Energy Informatics Review 6(2), July 2026 (page footer)
doi: none found (Crossref title query returned no match on 2026-11-30)
record: s2:13f556733c4c9e32afcc6299e890d0b0b2c7620a (title and first author only)
fulltext: https://hotcarbon.org/assets/2026/paper-46.pdf
local: /home/tux/graphlab/papers/r7-trust/2026-dauner-rapl-sampling.pdf sha256:c3afd5f25f17b7d9e92b681c390a197b26f39a5d2753aebad267735a87e3fb9a
read: partial
read_parts: [abstract, §1–§6 text, Figs. 1–2 (set-ups), captions of Figs. 3–4; the plotted values of Figs. 3–4 were not read]
retrieved: 2026-11-30
area: r7-trust
cites: [raffin-2024-rapl-software, khan-2018-rapl]
cited_by: []
---
**Why this card.** It is the closest peer-reviewed work found (2022–2026) that reads RAPL on a
recent AMD desktop CPU (Ryzen 9 5950X, Zen 3) next to an external wall meter. It is NOT an
accuracy study of AMD RAPL. No such study for Zen 3 or Zen 4 was found (see Citation leads).

**Problem and contract.** How the sampling interval (0.5 ms to 1 s) changes energy read from
RAPL (CPU) and NVML (GPU). The external meter is a "system-level reference", not a CPU ground
truth (§3).

**How it works.** Two platforms: dual Xeon Gold 6326 server with PDU meters; desktop Ryzen 9
5950X with a Shelly plug meter between socket and PSU (§3, Fig. 2). NAS Parallel Benchmarks
EP, CG, LU (C++ port). RAPL read through powercap, wrap-around corrected. 14 intervals × 3
repetitions; 10 s ramp-up and ramp-down; 3 min idle between runs (§3). Each interval is
compared with the 1 s interval of the same platform and benchmark.

**Results, with their conditions.**
- RAPL aggregate energy is stable at intervals ≥ 10 ms: mean absolute deviation from the
  1 s baseline 0.57 % (full window), 0.69 % (workload window) (§4). The deviation pools
  both CPUs; a per-platform value is not in the text.
- At 0.5 ms about half the RAPL reads are stale, energy shifts by 6.1 % on average and
  runtime overhead is 2.4 %; at 1 ms 4.6 % stale, 0.9 % overhead; at 10 ms 3.7 %, 0.4 % (§4).
- RAPL power relative to wall power is "stable across intervals" (§4, Fig. 4). The ratio
  for the Ryzen is only in the figure; I did not read its value.

**Limits.** Three repetitions per cell. No calibration of the Shelly meter is reported.
The paper says it reads "package-plus-DRAM" on both CPUs; AMD Zen exposes no DRAM domain
(raffin-2024-rapl-software), so on the Ryzen this is package only — the paper does not
say so. Stability across sampling intervals is precision, not accuracy: a model with a
constant bias would pass the same test. Zen 3, not Zen 4.

**Takeaways for Everygraph.**
1. m9-17: read package energy at start and end of each repetition (plus wrap-around
   handling), or sample at ≥ 10 ms. Do not sample at ≤ 1 ms. Cost: tiny. Test: A/A pairs
   on one kernel; the energy ratio CI should sit within about ±1 %.
2. The run-to-run repeatability of about 0.6 % suggests RAPL is precise enough to rank two
   variants of our code on one machine. It says nothing about bias between variants
   (schone-2021-zen2: memory energy not fully captured on Zen 2).
3. A Shelly-class plug meter is the cheap external check this paper used. It needs the
   owner's hands.

**Safe claims and do-not-claim.** Safe: "on a Zen 3 desktop, RAPL package energy sampled at
10 ms or coarser repeated within about 0.6 % across sampling intervals (Dauner et al. 2026)."
Do not claim: "AMD RAPL is accurate" or any error bound against true CPU energy.

**Citation leads.** Searched for Zen 3/Zen 4 RAPL accuracy (web search, Semantic Scholar
429, arXiv API 429, dblp anti-bot page): none found. A 2026 arXiv paper (2604.07345,
generative-AI power profiles, EPYC Genoa) says no AMD validation sources were found —
seen in a search snippet only, not read. arXiv 2611.22160 (Genoa RAPL plus BMC/IPMI
dataset) might allow a comparison — not read. Jay et al. CCGrid 2023 (software power meters):
Intel Broadwell only, checked.

**Decision proposed.** adopt the sampling rule (≥ 10 ms or start/end reads); monitor for a
real Zen 4 accuracy study.
