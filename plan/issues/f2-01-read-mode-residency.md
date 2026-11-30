---
title: Direct reads in the streamed regime, and a resident share chosen from rates measured in the first pass
milestone: F2 · Engine on every machine
labels: area:engine, type:feature, P0, risk:medium, size:L, lab-evidence
---
**Goal.** The streamed regime reads the data part with direct I/O where the platform supports it. After the first streamed pass, the executor uses the rates it measured to decide whether later passes keep part of the data resident, decoded in place. The choice changes time and bytes, never bits.

**Context**
- The streamed gap is the read mode, not streaming. Friendster PageRank (f32, 16 threads, 2 GiB): buffered 1.403× of in RAM, direct 1.081×; with direct reads the user time equals in RAM, buffered reads add 145 s of system time (exploratory; `docs/research/review-2026-12/r1-ooc/experiments/p1-p3.md`). With more threads or reads in flight nothing more was gained (`r1-ooc/experiments/p2.md`). Without a cgroup the leftover memory goes to the page cache, outside the ledger: buffered 1.19× at 60 GiB, 1.35× at 8 GiB; direct 1.09× (`r1-ooc/experiments/e4.md`).
- A drive-bound kernel re-reads every byte in every run with direct reads: components stay at 3.40× of in RAM at F = 0 and fall to 1.44× fully resident, with a smooth knee (`r11-architecture/experiments/e2.md`). A resident byte copied into a window costs 0.66 core-s per GB, so the resident share must be decoded in place (O1b), not copied (O1a). For a one-pass kernel a resident share pays only across runs.
- The model: time per pass ≈ max(C, (1 − f)·S/B), with f* = max(0, 1 − C·B/S); C is the compute time of a pass, B the read rate, S the bytes of the data part. PageRank on this NVMe has f* = 0; components f* ≈ 0.67 (E2 § 4). The formula is general; its constants are this host's.
- Platforms (`r11-architecture/experiments/runner-probe.md`): on a throughput-capped runner disk direct reads change nothing; Windows `FILE_FLAG_NO_BUFFERING` works and drops cached pages; macOS `F_NOCACHE` still serves pages already cached.
- Code today: `open_direct` exists in `crates/everygraph-io/src/file.rs` with no product caller; Python opens the data part buffered (`crates/everygraph-py/src/kernels.rs`, `FileSource::open`); `CompressedStream` is in `crates/everygraph-kernels/src/edge_map/compressed_stream.rs`. Audit D-07.
- Generality: G1 and G2 of `docs/research/review-2026-12/coherence.md` § 4 list what is not yet validated (a slow drive, a refusing file system, macOS, Windows, a warm page cache).

**Design.** Production practice: DuckDB and Umbra read through their own buffer manager, not the page cache; Spark's adaptive execution re-plans at stage boundaries from statistics measured at run time; Neo4j GDS sizes memory per algorithm before it runs. The simplest form that meets the need:
1. The read mode is a property of the sealed source ({{#f1-04-source-seal}}): mapped, streamed buffered, streamed direct. Planner v2 step 2 ({{#f1-07-planner-v2}}) takes direct where the open succeeds and falls back to buffered when the platform or file system refuses it; the plan says which and why.
2. During the first streamed pass the executor measures the read rate B and the compute time C per pass (worker busy time outside reads). It records both in the run's provenance and in `explain`.
3. At the pass boundary, if the kernel has more passes left (from its counted work, {{#f2-11-pass-counts}}), f* > 0 and the ledger has budget left, the executor keeps the records most re-read resident, up to min(f*, what fits). Whole scans keep a prefix (any fixed subset is equivalent for whole scans; review r1 T11, coherence § 3.4). Resident records are decoded in place from their buffer. The reservation goes through the ledger as one holder of a reclaimable kind ({{#f1-07-planner-v2}} owns the kind).
4. A switch happens only at a pass boundary and goes into provenance ({{#m3-29-plan-in-provenance}}).
5. No resident share across runs in this issue. A session cache is a later issue, opened only if the matrix shows repeated one-pass runs lose time.

**Acceptance criteria**
- [ ] The streamed regime uses direct reads on Linux by default and falls back to buffered reads where the open fails (a test on a file system that refuses `O_DIRECT`, for example tmpfs); the plan document and `explain` name the read mode and its reason.
- [ ] macOS (`F_NOCACHE`) and Windows (`FILE_FLAG_NO_BUFFERING`) paths run on the GitHub-hosted runners in CI with result hashes equal to Linux.
- [ ] The executor records B and C of the first pass in provenance and `explain`; no seconds are predicted before the run.
- [ ] For every streamed kernel, result hashes are identical with the resident share at 0, at the chosen share and at the whole data part, at two budgets and 1 and 16 threads (determinism grid, {{#m3-11-determinism-ci}}).
- [ ] The resident share is reserved in the ledger; the no-OOM suite ({{#m3-10-no-oom-ci}}) covers it at `MemoryMax = budget`.
- [ ] A recorded interleaved comparison, Friendster under 8 GiB and one graph of another family from the matrix: buffered, direct and direct with the resident share, for PageRank and components; time, bytes read, user and system CPU. Each loss against buffered on some cell is recorded with its cause and an issue.

**Depends on** {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}, {{#f2-11-pass-counts}}
