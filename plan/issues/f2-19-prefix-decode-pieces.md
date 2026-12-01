---
title: Prefix decode reads what the kernel examines, not a piece more
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P2, risk:low, size:S
---
**Goal.** A traversal that stops early in a long list decodes close to the entries it examines.

**Context.** {{#m1-17-chunked-hub-records}} (PR #528) counted the decode surplus by cause on eight graphs: whole-block decode is gone, and list tails from prefix decode's piece sizes (16 entries, then 4×, `Plan::scan_until`) are now the whole surplus. BFS from the hub decodes 1.47× (orkut), 1.86× (twitter-sym), 1.87× (Friendster) and 3.5–4.9× (Kronecker) of the entries it examines; road graphs 1.00×.

**Design.** Choose piece growth from counts (list length, the kernel's stop rate), as production decoders size their read-ahead from observed use; keep the decoded bits identical.

**Acceptance criteria**
- [ ] Decoded ÷ examined for BFS from the hub on social, web and Kronecker graphs falls, with the same result hashes.
- [ ] An interleaved A/B on the same graphs shows no slower whole-graph kernel.

**Depends on** {{#m1-17-chunked-hub-records}}
