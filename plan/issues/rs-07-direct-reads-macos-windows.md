---
title: Research: direct reads on macOS and Windows, only with a measured gain
milestone: Research
labels: type:experiment, area:engine, P2, risk:medium, size:M
---
**Goal.** Decide, by measurement, whether streamed runs on macOS and Windows should read with direct I/O instead of the buffered default. This track may end with "not worth it".

**Context**
- On Linux the planner chooses direct or buffered reads per run, from the memory the page cache could use against the store's bytes ({{#f1-07-planner-v2}}); macOS and Windows stream buffered ({{#f1-04-source-seal}}). On Linux, direct reads gain only when the page cache cannot hold the data and the drive is fast (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 2).
- The runner probe (`docs/research/review-2026-12/r11-architecture/experiments/runner-probe.md`): macOS `F_NOCACHE` still serves pages already cached; Windows `FILE_FLAG_NO_BUFFERING` works and drops cached pages; on a throughput-capped runner disk direct reads change nothing. On this host, direct reads cut Friendster PageRank under 2 GiB from 1.40× to 1.08× of in RAM (r1 P1, Linux, exploratory).
- GitHub runners give no idle, uncapped drive, so a gain on macOS or Windows can only be shown on a machine with a fast local drive (the owner's laptop, REPORT § 10).

**Design.** A lab arm behind a test-only switch: `F_NOCACHE` on macOS, `FILE_FLAG_NO_BUFFERING` with aligned buffers on Windows, both through the read path of the sealed source. Interleaved A/B, buffered against direct, a streamed PageRank and components under a budget below the data part, on each platform where a fast local drive is available; time, bytes read, user and system CPU. A go makes direct available to the planner's per-run choice on that platform in a product issue; a no-go deletes the arm.

**Acceptance criteria**
- [ ] The A/B per platform with its commands and labels, or a written reason why no machine could run it
- [ ] A written go or no-go per platform; a go opens a product issue
- [ ] Result hashes equal to the buffered runs in every A/B

**Depends on** {{#f1-04-source-seal}}, {{#f1-09-validation-matrix}}
