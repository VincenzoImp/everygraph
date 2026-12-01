---
title: Delete the unwired block cache, its read pool and Leiden's read-ahead option
milestone: F0 · Rework to the new design
labels: type:feature, area:engine, P0, risk:low, size:S
---
**Goal.** Code that no product path uses and whose measured premise failed is deleted: `BlockCache`, `ReadPool` and Leiden's `Options::read_ahead`. `Source::prefetch`, which the frontier driver also uses, stays.

**Context**
- `crates/everygraph-core/src/block_cache.rs` (799 lines, plus `block_cache/tests.rs`) and `crates/everygraph-io/src/read_pool.rs` (227 lines, plus `tests/read_pool.rs`) have no product caller. `BlockCache` appears in community only in a doc comment (`crates/everygraph-community/src/leiden.rs`, the doc of the prefetch option) (audit `issues.md` § 6, #178 and #172 notes).
- Its premise failed on the product. Deterministic Leiden level 0 on Friendster at equal memory (7.05–7.10 GiB resident): the cache read 304.7 GB (K = 0) and 330.7 GB (K = 64), the map with whole-run `MADV_RANDOM` 262.6 GB (ADR 0029; bytes do not depend on load). ADR 0029 is amended to "partly failed" with the review.
- r11 E2 measured a gain from residency for scans (components 3.40× → 1.44× of in RAM, `docs/research/review-2026-12/r11-architecture/experiments/e2.md`). That is a resident share decoded in place ({{#f2-01-read-mode-residency}}), not a frame cache.
- REPORT § 6.13: "wire it where E2 shows a gain, else delete". E2 shows no gain for it.

**Design.** Delete, and say where the code lives.
- Delete `BlockCache`, `CacheSettings`, `CacheStats`, `Fetch`, `ReadAhead`, `ReadPool`, `PoolSettings` and their tests.
- Delete Leiden's `read_ahead` option (its call of `Source::prefetch` is in `crates/everygraph-community/src/level.rs`). `Source::prefetch` stays: the frontier driver calls it in mapped regimes (`edge_map/mod.rs`, when `Settings::prefetch` is set). Delete also the cached regime of the oracle's cross-source check and of the no-OOM suite (`Op::Kernel(PageRank | Leiden, Regime::Cached)`).
- Keep `lab/m1-15-mmap-hints-block-cache` and its results as the record. The pull request names the last commit that holds the deleted code, and ADR 0029 cites it.
- A later random-access user (out-of-core Leiden, {{#m4-04-ooc-leiden}}; out-of-core queries) restores a cache only with an interleaved comparison at equal memory that shows fewer bytes read than per-phase `MADV_RANDOM`.

**Acceptance criteria**
- [ ] `rg 'BlockCache|ReadPool|ReadAhead|read_ahead' crates` finds nothing
- [ ] The determinism grid and the oracle corpus give the same hashes on the remaining sources
- [ ] ADR 0029 names the commit with the deleted code (a one-line amendment in the same pull request)
- [ ] Lines removed per crate in the pull request

**Design reference.** `read_ahead` is a public field of `everygraph_community::Options` only. `docs/api-sketch.md`, Python and the CLI do not show it, so nothing a user of the approved interfaces sees changes.

**Depends on** {{#f0-01-sources}}, {{#f0-05-frontier-primitive}}
