---
title: Prefix decode reads what the kernel examines, not a piece more
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P2, risk:low, size:S
---
**Goal.** A traversal that stops early in a long list decodes close to the entries it examines.

**Context.** {{#m1-17-chunked-hub-records}} (PR #528) counted the decode surplus by cause on eight graphs: whole-block decode is gone, and list tails from prefix decode's piece sizes (16 entries, then 4×, `Plan::scan_until`) are now the whole surplus. BFS from the hub decodes 1.47× (orkut), 1.86× (twitter-sym), 1.87× (Friendster) and 3.5–4.9× (Kronecker) of the entries it examines; road graphs 1.00×.

**Design.** Choose piece growth from counts (list length, the kernel's stop rate), as production decoders size their read-ahead from observed use; keep the decoded bits identical.

**Acceptance criteria**
- Merged into {{#f2-05-kernel-gaps}}'s compressed arm on 2026-12-08: decoded ÷ examined falls
- Merged into {{#f2-05-kernel-gaps}}: no slower whole-graph kernel

**Depends on** {{#m1-17-chunked-hub-records}}
