---
id: sarkar-2021-lsmcompaction
title: "Constructing and Analyzing the LSM Compaction Design Space"
authors: Subhadeep Sarkar, Dimitris Staratzis, Zichen Zhu, Manos Athanassoulis
year: 2021
venue: PVLDB 14(11) 2021
doi: 10.14778/3476249.3476274
arxiv: 2202.04522
record: crossref:10.14778/3476249.3476274 (via Crossref search, pass 2); unpaywall → arXiv 2202.04522
fulltext: https://arxiv.org/pdf/2202.04522
local: /home/tux/graphlab/papers/r9-dynamic/2021-sarkar-lsm-compaction.pdf sha256:c50a19f5f4b45bc1fb6a4118d5c31c4e13f67a9d343c412b6cf1a0cd844bd4e6
code: none checked
read: partial
read_parts: [abstract, §1 incl. key takeaways A–C, §2 background (leveling, tiering, hybrid; full vs partial compaction, Fig. 2)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [huang-2025-bach]
---
**Problem and contract.** Define the design space of LSM compaction and evaluate
strategies on write amplification, throughput, lookups, space amplification and deletes.

**How it works.** Four primitives define any compaction strategy: the trigger, the data
layout (leveling, tiering, 1-leveling, L-leveling, hybrid), the granularity (full level
or partial files), and the data-movement policy (which file to compact) (abstract, §2).

**Results, with their conditions.** Takeaways (§1): no compaction strategy is best for
every workload; treat compaction as primitives, not a black box; switching strategy as
the workload changes can help significantly.

**Limits.** Key-value LSMs (RocksDB); graph runs differ (per-vertex merge).

**Takeaways for Everygraph.** m9-04's merge policy should be specified by these four
primitives, each a written rule, so that merges are a pure function of the manifest and
the policy (a determinism requirement: ADR 0028 A3 requires byte-identical merged runs,
and the *choice* of runs to merge must also be deterministic, or two users with the same
batches get different physical files — harmless for results under S4, but it changes
the manifest and, today, the graph identity). For a read-mostly engine: leveling,
partial compaction by node range, trigger by size ratio T.

**Safe claims and do-not-claim.** Safe: "Any LSM compaction strategy is defined by
trigger, layout, granularity and movement policy (Sarkar et al. 2021)." Do not transfer
key-value performance numbers to graph runs.

**Citation leads.** Dostoevsky (Dayan & Idreos 2018); Monkey; Bentley–Saxe.

**Decision proposed.** adopt the four-primitive specification for m9-04's merge policy.
