---
title: Memory promise holds for what the user types: headroom, non-Linux probe, true advice
milestone: M3 · Engine and kernels
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Closed by the review of 2026-12.** Scope moved:
- the headroom inside the budget and the no-OOM suite at `MemoryMax = budget`: {{#m2-19-allocator-policy}};
- the default budget where no memory figure is known (a fixed 8 GB today) and advice that does what the plan says (`WillNeed` reads at most the device's read-ahead per call): {{#f1-07-planner-v2}}, whose default budget is a safe share of the memory available to the process;
- the non-Linux memory probe and the measured read rate as a constant: dropped. The planner keeps no machine constants and measures the read rate during the run (REPORT § 6.7).
