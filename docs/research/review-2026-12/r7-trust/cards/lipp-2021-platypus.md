---
id: lipp-2021-platypus
title: "PLATYPUS: Software-based Power Side-Channel Attacks on x86"
authors: Moritz Lipp, Andreas Kogler, David Oswald, Michael Schwarz, Catherine Easdon, Claudio Canella, Daniel Gruss
year: 2021
venue: IEEE S&P 2021
doi: 10.1109/SP40001.2021.00063
record: crossref:10.1109/SP40001.2021.00063
fulltext: https://platypusattack.com/platypus.pdf
local: /home/tux/graphlab/papers/r7-trust/2021-lipp-platypus.pdf sha256:c2e066a02f51447938542e6d2170f1b296b01aed5d08908dcbc4ffcac65dfb78
read: partial
read_parts: [abstract, §I, §II-A (RAPL, Table I update intervals), §III threat model, §VI countermeasures]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** RAPL energy counters, readable without privileges through Linux
powercap, leak data-dependent power: an unprivileged process can distinguish instructions
and operand Hamming weights and recover keys. Disclosed to Intel (CVE-2020-8694/8695) and
AMD (CVE-2020-12912).

**How it works.** Repeated reads of package/core energy at the counters' update rate
(Table I: 50 µs for PP0 energy read directly; 1 ms documented), averaged over many runs.

**Results, with their conditions.** Attacks on Intel desktops, laptops and servers, and
SGX enclaves; AMD has per-core counters (§ VII-B, not read in detail). Countermeasures (§ VI):
restrict unprivileged access to the powercap files (what Linux did), limit resolution.

**Limits.** Security paper; says nothing about counter accuracy.

**Takeaways for Everygraph.** This is why `energy_uj` is root-only on this host
(checked 2026-11-30: `Permission denied` on `/sys/class/powercap/intel-rapl:0/energy_uj`,
`perf_event_paranoid = 2`). So m9-17's energy item cannot run without the owner's hands:
either a udev rule that gives a group read access to `energy_uj`, or `CAP_PERFMON` for the
harness so it can open `power/energy-pkg/`. Either change re-opens the side channel for that
group on a multi-user host with a public IP; the safer form is a small root helper that
reads the counter only at the start and end of a harness repetition. Cost: an owner action
and one harness reader; risk: the side channel, contained by the group.

**Safe claims and do-not-claim.** Safe: "Linux restricts RAPL reads to root since
PLATYPUS." Do not cite this paper for RAPL accuracy.

**Citation leads.** Schöne et al. (Zen 2 RAPL, Cluster 2021); Raffin & Trystram 2024;
Khan et al. TOMPECS 2018; Hertzbleed (USENIX Security 2022).

**Decision proposed.** defer energy until the owner decides on access; record CPU-seconds
and GiB·s meanwhile.
