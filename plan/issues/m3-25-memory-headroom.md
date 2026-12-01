---
title: Memory promise holds for what the user types: headroom, non-Linux probe, true advice
milestone: M3 · Engine and kernels
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Closed by the review of 2026-12.** Scope moved:
- the headroom inside the budget and the no-OOM suite at `MemoryMax = budget`: {{#m2-19-allocator-policy}};
- the non-Linux memory query (`sysctl hw.memsize` on macOS, `GlobalMemoryStatusEx` and the job-object limit on Windows), so the default budget is a share of the memory the process may use on every 0.1 platform instead of a fixed 8 GB: {{#f1-07-planner-v2}};
- advice that does what the plan says (`WillNeed` reads at most the device's read-ahead per call): {{#f2-31-read-advice}};
- the measured read rate as a constant: dropped. The planner keeps no machine constants and measures the read rate during the run ({{#f1-06-measured-rates}}; REPORT § 6.7).
