---
title: The paired-round gate reads its graphs from a cache, not from SNAP on every pull request
milestone: F1 · Foundations
labels: type:infra, area:bench, P1, risk:low, size:S
---
**Goal.** A pull request's gate never turns red because a dataset server is slow or down.

**Context.** The gate downloads its graphs from SNAP on every pull request, and SNAP connect timeouts make the job red (found while measuring {{#f2-27-pr-ci-under-15-minutes}}, PR #622). The validation matrix already keeps its graphs in an Actions cache keyed by `datasets/datasets.toml` and the format and ingest sources (`.github/workflows/matrix.yml`).

**Design.** The same cache for the gate's graphs: keyed by the dataset list and the format/ingest sources, restored before the download, saved on `main` only. A download that still fails after the restore retries the mirror list of `datasets/datasets.toml`, then marks the gate as not run (with its reason in the summary), never as a regression.

**Acceptance criteria**
- [ ] A pull request's gate with a warm cache makes no request to SNAP (the run log shows the cache hit and no download)
- [ ] A gate whose download fails reports "not run" with the reason, and `ci-ok` is not affected

**Depends on** {{#f2-27-pr-ci-under-15-minutes}}
