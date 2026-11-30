---
title: Sealed Source with read modes: mapped, buffered stream, direct stream
milestone: F1 · Foundations
labels: type:feature, area:engine, P0, risk:medium, size:M
---
**Goal.** The `Source` trait is sealed, and every method except the core ones has a default. The compressed source has a read mode: mapped, streamed with buffered reads, or streamed with direct reads. The plan chooses the read mode; Python and the CLI never open a stream on their own.

**Context**
- The trait is public and not sealed (`crates/everygraph-kernels/src/edge_map/source.rs` l. 61). A new required method touched six implementations in #307 (REPORT § 6.6; r11 A5: sealing is free before 0.1 and costly after). {{#f0-01-sources}} leaves three implementations.
- The streamed gap is the read mode, not streaming. Friendster PageRank (f32, 16 threads, this host's NVMe): buffered 1.40× of in RAM at 2 GiB, direct 1.08× at 2, 4 and 8 GiB; buffered adds 145 s of system time (r1 P1/P3, exploratory, `docs/research/review-2026-12/r1-ooc/experiments/p1-p3.md`). Without a cgroup the leftover goes to the page cache, and direct stays best (r1 E4, `…/r1-ooc/experiments/e4.md`).
- Direct reads exist but no product path uses them: `open_direct` has no product caller, and Python opens the data part buffered (`crates/everygraph-py/src/kernels.rs` l. 114; audit D-07).
- On other machines (r11 runner probe, `…/r11-architecture/experiments/runner-probe.md`): on a throughput-capped runner disk direct reads change nothing; Windows direct reads drop cached pages; macOS `F_NOCACHE` still serves cached pages. Some file systems refuse `O_DIRECT` (tmpfs).
- Direct I/O into buffers of their own is the practice of the out-of-core graph systems the review read (REPORT § 4.1); mmap under eviction is 2–20× below direct reads (Crotty 2022).

**Design.** REPORT § 6.6 and § 6.8 step 2.
- Seal the trait (a private supertrait). Methods a source must provide stay required; every other method gets a default built on them. With the trait sealed its safety contract binds only this crate; whether it can become a safe trait, with `unsafe` kept at the unchecked index, is the author's call, written in the pull request.
- The compressed source of {{#f0-01-sources}} takes a read mode: `Mapped` (frontier and random access), `Buffered` and `Direct` (streams). Bits never depend on it (D14).
- This issue owns the read modes and their defaults. Default for streams: `Direct` where the platform supports it reliably (Linux); `Buffered` on macOS and Windows until a measured case says otherwise (the runner probe: macOS `F_NOCACHE` still serves cached pages, Windows direct reads drop cached pages), and wherever a direct open fails (for example `EINVAL` on tmpfs). The fallback is recorded in the plan and the run's facts, never silent. Direct paths on macOS and Windows are an optional later arm ({{#rs-07-direct-reads-macos-windows}}).
- The source counts the bytes it reads per pass in its own read path, on every platform (macOS reports no per-process bytes read; Windows counts logical bytes; runner probe). {{#f1-06-measured-rates}} uses the count.
- The resident share of a compressed source, decoded in place, is {{#f2-01-read-mode-residency}}'s; this issue leaves a place for it in the source, not the code.

**Acceptance criteria**
- [ ] The trait cannot be implemented outside its crate: a `compile_fail` doctest shows it
- [ ] The determinism grid runs every operation in every read mode and gets the same hashes
- [ ] A streamed run on Linux uses direct reads by default; on a tmpfs file it falls back to buffered and says so in the plan (a test)
- [ ] On the macOS and Windows GitHub runners a streamed run uses buffered reads by default and gives the hashes of Linux (a CI job)
- [ ] Bytes read per pass are counted and equal across read modes for a scan (a test on a small graph)
- [ ] Python and the CLI open sources only through the engine's plan (`rg 'FileSource::open' crates/everygraph-py crates/everygraph-cli` finds nothing)
- [ ] Interleaved A/B, Friendster PageRank under 2 GiB: direct, buffered and in RAM, 16 threads, exploratory, with intervals, in the pull request. It reproduces or refutes r1 P1 in the product
- [ ] Tier-2 review (`unsafe` trait, direct I/O)

**Design reference.** `docs/ux-contract.md` § 3.2 and § 3.6 (the plan's fields): the read mode is a new field of the plan (the `design/DECISIONS.md` row of 2026-11-30); the pull request writes its text and JSON form into the ux-contract.

**Depends on** {{#f0-01-sources}}, {{#f0-05-frontier-primitive}}, {{#f0-06-block-cache}}
