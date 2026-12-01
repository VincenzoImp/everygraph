---
title: The resident share of a streamed source, decoded in place, and residency decisions at pass boundaries
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P0, risk:medium, size:M, lab-evidence
---
**Goal.** A streamed kernel that reads its data part more than once with direct reads can keep part of it resident, decoded in place from its buffer. The executor decides at a pass boundary how much to keep ({{#f2-14-planner-adaptation}}); this issue builds the mechanism that keeps it. The choice changes time and bytes, never bits. With buffered reads there is no resident share: the page cache already holds those bytes.

**Context**
- A drive-bound kernel re-reads every byte in every run with direct reads: components stay at 3.40× of in RAM at a resident share of 0 and fall to 1.44× fully resident, with a smooth knee; PageRank gains nothing (f* = 0) (exploratory, `docs/research/review-2026-12/r11-architecture/experiments/e2.md`). A resident byte copied into a window costs 0.66 core-s per GB, so the resident share must be decoded in place (O1b), not copied (O1a). For a one-pass kernel a resident share pays only across runs.
- The model: time per pass ≈ max(C, (1 − f)·S/B), with f* = max(0, 1 − C·B/S); C is the compute time of a pass, B the read rate, S the bytes of the data part (`r1-ooc/synthesis.md` § 2.3; E2 § 4). The formula holds on the sk-2005 web graph and the europe-osm road graph at five machine shapes (4 and 16 threads, three drive rates): model and measured f* agree within 0.03 where the drive dominates, within 0.14 at the knee (r11 G1, `docs/research/review-2026-12/r11-architecture/experiments/g1-generality.md` § 2, exploratory). f* changes with graph, drive and cores (PageRank on this NVMe: sk-2005 0.53, europe-osm 0.09; at 150 MB/s 0.89–0.99), so it is computed from rates measured in the run, never from constants.
- Full residency is not in RAM: with the whole data part resident, the stream still costs 1.22–1.65× of in RAM on those two graphs (Friendster 1.15–1.44×), a per-node cost of the stream path that is largest at few entries per node (G1 § 2). So in RAM stays the choice whenever it fits; the resident share is for runs that do not fit.
- Owners of the parts around this issue: read modes and what each platform allows, {{#f1-04-source-seal}}; the read mode of each run, {{#f1-07-planner-v2}}; measuring B and C during the run, {{#f1-06-measured-rates}}; the decision of how much to keep, {{#f2-14-planner-adaptation}}; the reclaimable memory kind, {{#f1-13-ledger-reclaim}}; the run facts, {{#f1-02-result-model}}. Direct reads on macOS and Windows are an optional later arm ({{#rs-07-direct-reads-macos-windows}}).
- Code today: `Compressed` in `crates/everygraph-kernels/src/edge_map/compressed.rs` is one source with two backings, in memory and streamed in windows ({{#f0-01-sources}}). A stream whose `ByteSource` holds all its bytes in memory is decoded in place; no resident share of a stream read from storage exists.
- Not yet validated: a real slow drive (G1 emulates its rate only, not its latency), a refusing file system, macOS, Windows (coherence § 4, G1 § 6).

**Design.** Production practice: DuckDB and Umbra keep hot pages in their own buffer manager, not the page cache; Spark's adaptive execution re-plans at stage boundaries from statistics measured at run time. The simplest form that meets the need:
1. At a pass boundary the executor gives a resident share in bytes ({{#f2-14-planner-adaptation}}: the leftover budget unless the measured rates show with margin that residency gains nothing), only with direct reads and only if the kernel has passes left (its counted work, {{#f2-11-pass-counts}}). Until that decision lands, the share is set by a forced value in tests.
2. The compressed source keeps those records resident in buffers of its own and decodes them in place; later passes read them from memory and stream the rest. Whole scans keep a prefix (any fixed subset is equivalent for whole scans; review r1 T11, coherence § 3.4).
3. The resident share is one holder of the reclaimable kind ({{#f1-13-ledger-reclaim}}): when a later reservation needs memory, it shrinks at the next safe point.
4. A residency change happens only at a pass boundary and is a run fact.
5. No resident share across runs in this issue. A session cache is a later issue, opened only if the matrix shows repeated one-pass runs lose time.

**Acceptance criteria**
- [ ] The residency choice counts the measured benefit of holding hub lists raw (PR #528: k-core 0.84× on sk-2005, a whole hub list read 0.28–0.29×), not only whole-scan bytes.
- [ ] For every streamed kernel, result hashes are identical with the resident share at 0, at the chosen share and at the whole data part, at two budgets and 1 and 16 threads (determinism grid, {{#m3-11-determinism-ci}})
- [ ] The resident share is reserved in the ledger as reclaimable; a forced shrink in the middle of a run leaves the hashes unchanged (a test)
- [ ] Bytes read per pass fall by the resident bytes after the first pass (a counting test on a small graph)
- [ ] `explain` after a run and the run facts show the resident share per pass
- [ ] A buffered stream never gets a resident share (a test)
- [ ] A recorded interleaved comparison on Linux, Friendster under 8 GiB and one web and one road graph of the matrix: direct with no resident share, with the leftover budget filled, and in RAM, for PageRank and components; time, bytes read, user and system CPU. Each loss on some cell is recorded with its cause and an issue

**Depends on** {{#f1-04-source-seal}}, {{#f1-07-planner-v2}}, {{#f1-13-ledger-reclaim}}, {{#f2-11-pass-counts}}
