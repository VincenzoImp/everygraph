---
title: Resource efficiency beyond peak memory: memory over time, CPU time, energy, cost
milestone: M9 · After v0.1
labels: type:infra, area:bench, P2, risk:low, size:S
---
**Closed by the review of 2026-12.** Scope moved to {{#m3-33-harness-iteration-level}}: the harness records CPU-seconds from the cgroup and "used GiB·s" (the integral of sampled cgroup memory) beside wall time and peak, and reports cold and warm cost apart (r7 § 5.4; REPORT § 4.7).

Dropped: energy. RAPL on this host is root-only (`perf_event_paranoid = 2`), AMD Zen exposes no DRAM domain, and its bias depends on the workload, so it cannot support a claim across variants with different memory traffic (r7 § 5.4). REPORT § 10 item 8 recommends CPU-seconds and GiB·s instead; a published energy number would need a wall meter, which is the owner's hands.
