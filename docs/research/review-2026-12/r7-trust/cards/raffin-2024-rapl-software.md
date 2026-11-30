---
id: raffin-2024-rapl-software
title: "Dissecting the software-based measurement of CPU energy consumption: a comparative analysis"
authors: Guillaume Raffin, Denis Trystram
year: 2024
venue: IEEE TPDS (2025); preprint arXiv 2401.15985 v2
arxiv: 2401.15985
record: arxiv:2401.15985 (v2, 19 Jul 2024); journal version not checked
fulltext: https://arxiv.org/pdf/2401.15985
local: /home/tux/graphlab/papers/r7-trust/2024-raffin-energy-software.pdf sha256:edb91ab13323be7533e5dd9ecb2771698e6b130d156667f4be2081fd0b138c25
read: full
read_parts: [§I–VII all read (round 2, 2026-11-30: §III-A domain figure, §IV minimal tool and overflow correction, §VI-A–C protocol and results added)]
retrieved: 2026-11-30
area: r7-trust
cites: [lipp-2021-platypus]
cited_by: []
---
**Problem and contract.** Four ways to read RAPL on Linux (raw MSR, powercap sysfs,
perf-events in user space, perf-events through eBPF): how they work, what they cost, and
the mistakes tools make with them. Intel and AMD servers.

**How it works.** A minimal reference tool per mechanism; NAS parallel benchmarks with and
without measurement at 1–1000 Hz; overhead on time and energy; statistical comparison.

**Results, with their conditions.** **AMD Zen 1 to Zen 4 expose only the package and core
domains** — no DRAM domain (§ III-A). Energy counters overflow (Intel: about 60 s under heavy
load) with no signal; many tools mishandled it (§ III-B). All four mechanisms had a small
or negligible effect on running time of fully loaded parallel benchmarks, even at 1000 Hz;
simplified Scaphandre and CodeCarbon cost at least 3% and 0.5% at 10 Hz (§ VI-D). High
sampling rates raise idle energy by keeping the CPU out of low-power states.

**Limits.** Accuracy of RAPL itself not re-measured (they rely on earlier validations,
which for AMD say the values are modelled; see Schöne et al. 2021). Two processor models.

**Takeaways for Everygraph.**
1. On this host (Zen 4) energy can only be package and core, not DRAM, and AMD's values are
   modelled. For m9-17: report energy only as "RAPL package energy, modelled, AMD Zen 4",
   never as total machine energy. Read at start and end of a repetition and handle
   wrap-around; a repetition longer than the wrap time needs periodic reads.
2. Prefer CPU-seconds and memory integrated over time (GiB·s), which the harness can count
   exactly from the cgroup, as the default efficiency metrics; energy is an extra column
   where available.
Cost: one reader in `everygraph-bench` (perf-events `power/energy-pkg/` or powercap),
after the owner grants access (lipp-2021-platypus).

**Safe claims and do-not-claim.** Safe: "reading RAPL barely perturbs loaded parallel
programs; Zen 1–4 report only package and core energy." Do not present RAPL numbers on AMD
as measured wall-socket energy.

**Citation leads.** Schöne et al. 2021 (Zen 2); Khan et al. 2018; Hackenberg et al. 2013/2015
(RAPL accuracy on Intel); Desrochers et al. 2016 (DRAM RAPL).

**Decision proposed.** defer (needs owner access); adopt CPU-seconds and GiB·s now.

**Round 2 (2026-11-30), full read.** §III-A confirms "AMD’s microarchitectures Zen 1 to
Zen 4 only support the package and core domains" (no DRAM domain). §VI: on a 2× EPYC 7702
server only the package domain was available through every mechanism; at 10 Hz or less
the measurement costs nothing measurable on the NAS benchmarks; at 1000 Hz the idle AMD
server drew 2.7–3.3 W more. Their protocol spreads repetitions over a month in rounds of
3, the same interleaving idea as our harness. Nothing changes T7.
