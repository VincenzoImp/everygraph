---
id: ding-2021-ossfuzz
title: An Empirical Study of OSS-Fuzz Bugs
authors: Zhen Yu Ding, Claire Le Goues
year: 2021
venue: MSR 2021
doi: 10.1109/MSR52588.2021.00026
arxiv: 2103.11518
record: arxiv:2103.11518
fulltext: https://arxiv.org/pdf/2103.11518
local: /home/tux/graphlab/papers/r7-trust/2021-ding-ossfuzz-bugs.pdf sha256:47af1e9401ec6263121adc678bf52f3e016de3076526e4b1906846cb8833d0b6
read: partial
read_parts: [abstract, §I–III (data), RQ on fault types (Fig. 3), flakiness, time-to-detect (Fig. 5), time-to-fix]
retrieved: 2026-11-30
area: r7-trust
cites: [klees-2018-evaluating-fuzz]
cited_by: []
---
**Problem and contract.** What does continuous fuzzing find in practice, how fast, and
what goes wrong? 23,907 OSS-Fuzz bug reports from 316 projects, May 2016 onward.

**How it works.** Mining ClusterFuzz/Monorail reports: fault type, flakiness
("unreliable reproduction"), regression range, time to detect and to fix.

**Results, with their conditions.** Six fault types — timeout, out of memory, null
dereference, stack overflow, memory leak, abort — make 52% (12,316/23,907) of bugs (Fig. 3).
13% of bugs are flaky; timeouts are 30% flaky (1,225/4,054) and OOMs 20% flaky, far above
other types. Median time to detect a regression is 5 days; flaky bugs 34 vs 4 days;
timeouts a median of 32 days to detect. Campaigns show "punctuated equilibria": long quiet
periods, then spikes after fuzzer or harness changes. Few CVEs are filed.

**Limits.** OSS-Fuzz runs with Google's compute (many cores, continuously); C/C++ heavy;
fault types as ClusterFuzz labels them.

**Takeaways for Everygraph.**
1. Our fuzzing is 5 minutes per target on pull requests and one hour per target nightly
   (`fuzz.yml`), a small fraction of OSS-Fuzz's budget, so a regression in a decoder may
   take many nights to surface; the PR replay of the corpus is what gives a fast signal.
   Consider applying to OSS-Fuzz (free for open-source projects with users; needs the
   owner's account and a maintainer contact) once 0.1 ships. Cost: integration files;
   risk: public bug reports after 90 days.
2. Timeouts and OOMs are the flakiest findings. Our memory search uses deterministic byte
   counts (memtest), not RSS or wall time — **level**; keep it so. For time, use a
   deterministic work counter (operations or bytes decoded) as the hang oracle in fuzz
   targets, not a wall-clock timeout.
3. A harness change (new target, new dictionary) is when spikes come: budget triage time
   after each such change.

**Safe claims and do-not-claim.** Safe: "in OSS-Fuzz, timeouts and OOMs are the flakiest
fuzzer findings, and regressions were detected in a median of 5 days." Do not transfer the
5-day figure to our much smaller budget.

**Citation leads.** Klees et al. CCS 2018; Klooster et al. (CI fuzzing); "fuzz blockers";
OSS-Fuzz Rust integration docs; Ding & Le Goues follow-ups on flaky fuzzer bugs.

**Decision proposed.** adopt (2) now; defer (1) to after the first release.
