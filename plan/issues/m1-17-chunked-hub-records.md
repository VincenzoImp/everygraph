---
title: Chunked records for hub lists: decide before the .eg freeze
milestone: F1 · Foundations
labels: type:experiment, area:format, P0, risk:medium, size:M, lab-evidence
---
**Goal.** A go or no-go on restart points inside long adjacency lists, recorded before the `.eg` format freezes ({{#m2-36-format-freeze}}). Today a list is never split (`docs/spec/eg-adjacency.md` § 4), so one hub's list decodes whole, by one task.

**Context**
- Ligra+ and GBBS store lists above about 1,000 entries as chunks whose offsets live in the record; chunks decode in parallel and intersections can skip by chunk (Ligra+, DCC 2015; GBBS). Cost by arithmetic: about 0.03 bits/entry at 1,024 entries per chunk.
- On twitter-sym, 41.6% of entries are in lists of more than 1,024 entries and 11.2% in lists of more than 65,536 (`docs/research/sota-review-2026-11.md` S10, a count).
- The counts of #266 (`lab/m3-27-frontier-counters/README.md`, PR #278; compressed source, 16 threads; counts of work, not times): BFS decodes 8.47× (orkut), 16.25× (twitter-sym) and 20.60× (Friendster) the entries it examines; WCC 1.95×, 1.98× and 2.75×. Both whole-block decode for one node and the tail of each list after the last entry needed contribute.
- Prefix decode is merged (PR #291) and removes the list-tail part without a format change. The counts have not been taken again since.
- The alternative for hubs: keep hub lists resident under the budget (r5 T5: on twitter-sym the lists of degree ≥ 4,096 hold 21.8% of entries in 1.96 GiB; `docs/research/review-2026-12/r5-storage/synthesis.md`). A resident hub list can be split without a format change.
- The flat index (r5 E1, `…/r5-storage/experiments/e1.md`) removed 76–83% of locate cost; what remains of point-query cost is decode.

**Design.**
1. Re-run the #266 counters on `main`, with prefix decode, on orkut, twitter-sym and Friendster. Separate the surplus by cause: whole-block decode, list tails, and long lists decoded serially by one task.
2. If what remains is not mostly long lists decoded serially: no-go. `eg-adjacency.md` § 4 keeps "no list is ever split", with the counts that decided it.
3. Otherwise compare, in one lab binary, interleaved: chunked records (chunk sizes 256, 1,024 and 4,096; cut points from a degree prefix sum only, so results are the same at any thread count) against unchunked with hub lists resident. Kernels: BFS, 3-hop, common neighbours, triangle forward lists, PageRank as a control. Twitter-sym and Friendster, 16 threads and 1 thread, under `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0`. Bits per entry with the chunk offsets.
4. On go: the record layout specified as a codec value or as version 2 of the adjacency section, implemented and fuzzed before the freeze.

**Acceptance criteria**
- [x] The counts on `main`, by cause, in a lab README with the commands
- [x] The go/no-go with its evidence in `docs/FINDINGS.md` and in `docs/spec/eg-adjacency.md` § 4
- [x] On go: the specification, reader, writer and fuzz target in the same or a follow-up pull request that {{#m2-36-format-freeze}} depends on — obsolete: no-go (PR #528) (audit of 2026-12-07)
- [x] On go: a graph with chunked records has the graph identity of the same graph without them (`crates/everygraph-format/tests/identity.rs`; the identity is a digest of the lists, `docs/spec/eg-container.md` § 6, moved here from {{#f1-15-eg-identity-and-results}}) — obsolete: no-go (PR #528) (audit of 2026-12-07)
