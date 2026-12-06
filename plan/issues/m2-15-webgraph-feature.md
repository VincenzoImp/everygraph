---
title: Optional webgraph feature: BVGraph import/export and archival tier
milestone: 0.x · Scale
labels: type:feature, area:interop, P2, risk:low, size:M, lab-evidence, later
---
**Why.** Importing the largest public graphs (Software Heritage, the Web Data Commons graphs; REPORT § 6.12, § 9.4) needs a BVGraph reader. The LAW collection (the standard large-graph corpus) ships in BVGraph, and on web graphs BV reaches 2.1 bits/edge where byte codecs stay ≥ 9.5. But webgraph-rs decodes at ~100 M arcs/s per core, had four breaking releases in a year and pulls native dependencies that block wasm32 — so it is a feature flag, not the core (DESIGN D5).

**Scope**
- The import slice moved to {{#f2-45-bvgraph-import}} (2026-12-06): reading `.graph/.properties` into the ingest, the pinned dependency and its adapter, the LAW graphs ingested from BVGraph, and the timed twitter-2010 conversion. This issue keeps export and the archival tier.
- [ ] `--features webgraph`: write BV

**Acceptance**
- Exported BV re-imports to an identical graph
- Default build has no webgraph code or dependencies
- gsh-2015 (tier 3, not fetched) is ingested from its BVGraph files and passes `verify --deep`; uk-2005, sk-2005 and twitter-2010 are {{#f2-45-bvgraph-import}}'s

**Depends on** {{#m2-08-csr-build}}, {{#f2-45-bvgraph-import}}, {{#m8-08-release}}
