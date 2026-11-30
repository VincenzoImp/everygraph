---
id: beyer-2019-reliable
title: "Reliable benchmarking: requirements and solutions"
authors: Dirk Beyer, Stefan Löwe, Philipp Wendler
year: 2019
venue: International Journal on Software Tools for Technology Transfer 21(1), 1–29 (online 2017)
doi: 10.1007/s10009-017-0469-y
record: crossref:10.1007/s10009-017-0469-y
fulltext: https://www.sosy-lab.org/research/pub/2019-STTT.Reliable_Benchmarking_Requirements_and_Solutions.pdf (authors' copy; the Springer PDF answered with an anti-bot page)
local: /home/tux/graphlab/papers/r7-trust/2019-beyer-reliable.pdf sha256:80ead7af01e53fac377e6d7035f7a9c452be6877151796bc1deec3857a68df0d
code: https://github.com/sosy-lab/benchexec (not read)
read: partial
read_parts: [abstract, §1, §2 (six requirements: measure and limit resources, terminate, assign cores, NUMA, swapping, isolation), §4.3–4.5 (hyper-threading, shared caches and bandwidth, Turbo Boost); not read: §3, §4.6–4.8, §5–6 (cgroups, namespaces, BenchExec), §7–8]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Why this work.** Found by the citation graph (r7-trust-seeds-measurement). The
requirements list of the tool used by SV-COMP; a check of our harness's resource rules.

**Problem and contract.** Measure CPU time, wall time and peak memory of tool runs
reliably on Linux, with limits, isolation and core assignment.

**Results, with their conditions.** (§2, §4; one Intel machine of 2015)
- Peak memory is "the peak size of all memory pages that occupy some system resources":
  not the address space, not the heap, not RSS (which misses swapped pages); with
  children, counted once. On Linux only cgroups give this reliably (abstract, §2.1.2).
- Two runs on the two hyper-threads of one core needed 53% more CPU time than on two
  physical cores (§4.3). Eight parallel runs on one CPU raised CPU time 22% from shared
  caches and memory bandwidth, and 39% with Turbo Boost on (§4.4–4.5).

**Limits.** Verification tools, mostly single-threaded runs; old hardware; we did not read
the cgroups and BenchExec sections.

**Takeaways for Everygraph.**
1. Level with our rules: memtest counts requested bytes, and data-loading runs go under
   `systemd-run` with `MemoryMax` (cgroups, CLAUDE.md § 7); no change.
2. For the fingerprint (m1-21, m3-26): record SMT state and the turbo/boost setting with
   every result, since both move CPU time by tens of per cent when threads share a core or
   a socket.

**Safe claims and do-not-claim.** Safe: "hyper-thread sharing cost 53% more CPU time in
their test (Beyer et al., §4.3)". Do not transfer the percentages to our machine.

**Citation leads.** BenchExec; the SPIN 2015 preliminary version.

**Decision proposed.** keep (confirms our cgroup rule); add SMT and boost state to the
fingerprint.
