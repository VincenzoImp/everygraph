---
title: Optional webgraph feature: BVGraph import/export and archival tier
milestone: 0.x · Scale
labels: type:feature, area:interop, P2, risk:low, size:M, lab-evidence
---
**Why.** Importing the largest public graphs (Software Heritage, the Web Data Commons graphs; REPORT § 6.12, § 9.4) needs a BVGraph reader. The LAW collection (the standard large-graph corpus) ships in BVGraph, and on web graphs BV reaches 2.1 bits/edge where byte codecs stay ≥ 9.5. But webgraph-rs decodes at ~100 M arcs/s per core, had four breaking releases in a year and pulls native dependencies that block wasm32 — so it is a feature flag, not the core (DESIGN D5).

**Scope**
- [ ] `--features webgraph`: read `.graph/.properties` (building offsets when missing: 8.3 s for twitter-2010), write BV
- [ ] Pin the dependency version; isolate its generics behind a small adapter (the lab needed a zero-copy `BitFieldVec` workaround to avoid a 19 GB copy)

**Acceptance**
- twitter-2010 BV → `.eg`, timed against webgraph-rs's own conversion to its offsets and arcs on the same machine (exploratory, like for like); exported BV re-imports to an identical graph
- Default build has no webgraph code or dependencies

**Depends on** {{#m2-08-csr-build}}, {{#m8-08-release}}
