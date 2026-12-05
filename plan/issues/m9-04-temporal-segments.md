---
title: Segments and appends: manifest, levelled merge, layered dictionary, multi-run source
milestone: 0.x · Dynamic
labels: type:feature, area:format, P1, risk:high, size:L, lab-evidence, later
---
**Goal.** A graph file can grow: an append writes a new run of edges, kernels read the base and the runs as one graph, and merges keep the file small, all without changing any result or the file's identity.

**Context**
- 0.1 graphs are immutable. Real datasets grow daily (blocks, messages).
- Already fixed by the 0.1 container: required feature bit 0 `segments`, set exactly when the file has segments; the manifest as kind 6, named `segments`; segment sections `seg/NNNNNNNN/…` (`docs/spec/eg-container.md` §§ 4, 6, 10, 13). Rules written for segments (ADR 0028): `.events` per run; the reserved `sparse` index flag (`docs/spec/eg-adjacency.md` § 3); byte-identical merges (§ 4); pair aggregates stored by the newest run that touches a pair; `duplicates="sum"` with float weights not appendable (`docs/spec/graph-semantics.md` § 4.3); statistics per run, updated exactly (§ 2.7); a layered dictionary that keeps every id on merge (§ 2.3, ADR 0008).
- The review split the old XL issue in three (r9 § 8a): (a) this issue; (b) result maintenance after an append, {{#x-dyn-01-result-maintenance}}; (c) incremental Leiden and stable map updates, research, {{#rs-05-incremental-leiden}}.
- Decided as text before 0.1 (r9 R1, R3, R4; written by the `.eg` freeze {{#m2-36-format-freeze}}):
  - **R1:** the identity of a segmented file is a chain over its batches, `id_k = BLAKE3(id_{k−1} ‖ digest_k)`, with `digest_k` recorded at append and never recomputed. A merge or compaction never changes the identity. Today's manifest-hash identity would lose every stored result on each merge.
  - **R3:** an event's edge id is the run's first edge id plus its position in the batch, kept across merges.
  - **R4:** node and edge ids are never reused.
- Storage design from the literature (r9; `docs/research/sota-dynamic.md` C4): a levelled log of compressed immutable runs; each level about 10× the one above (LSMGraph's T = 10, their machine); a merge is a pure function of its inputs; "as of T" takes whole runs with `t_max ≤ T` and filters only runs with `t_min ≤ T < t_max`.
- {{#m9-11-compaction-invariant}} fixes, before any code here, how results stay independent of merging.
- Retractions get only a reserved run flag in the manifest (r9 R6); they are not built.

**Design**
- Production practice: Iceberg and Delta Lake (snapshot identity that compaction does not change; `replace` / `dataChange = false`), LSMGraph and RocksDB's levelled compaction.
- The manifest's byte layout: runs with their batch number, digest, event-time range, edge-id base and level; the reserved retraction flag.
- Append: a new run in the D4 format with the sparse segment index; the dictionary grows by a layer (new keys get new dense ids after the existing ones).
- Merge policy: deterministic (the four primitives of r9 § 8a), levelled, triggered by counts only (runs per level), never by timers.
- A multi-run `Source` that merges each node's lists in canonical order into its reader's buffer; the drivers do not change (sealed Source, {{#f1-04-source-seal}}).
- `verify` checks a merged run byte for byte against the run an encoder writes for the same pairs.

**Acceptance criteria**
- [ ] The manifest layout is in `docs/spec/eg-container.md` and the reserved flags are documented.
- [ ] The tests of {{#m9-11-compaction-invariant}} pass on files built by appends: same hashes for every split and merge order, at 1 and 32 threads.
- [ ] The file identity after any sequence of merges equals `id_k` (test).
- [ ] Edge ids and node ids survive merges unchanged (test).
- [ ] An append's bytes written and an as-of query's bytes read, counted by the I/O layer, depend only on the new runs and on the runs the query covers (test with growing bases).
- [ ] An interleaved A/B on lj and orkut with a fixed random time per edge (base 90% plus ten 1% runs): PageRank iteration and BFS on 1, 2, 4 and 11 runs against the compacted file, recorded (r9 experiment; exploratory).

**Depends on** {{#m9-11-compaction-invariant}}, {{#m2-36-format-freeze}}, {{#m7-05-temporal}}, {{#m8-08-release}}
