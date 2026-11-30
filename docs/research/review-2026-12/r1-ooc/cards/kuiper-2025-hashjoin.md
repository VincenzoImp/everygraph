---
id: kuiper-2025-hashjoin
title: Saving Private Hash Join
authors: Laurens Kuiper, Paul Groß, Peter Boncz, Hannes Mühleisen
year: 2025
venue: PVLDB 18(8), 2748–2760
doi: 10.14778/3742728.3742762
fulltext: https://www.vldb.org/pvldb/vol18/p2748-kuiper.pdf
local: /home/tux/graphlab/papers/io-memory/2025-kuiper-private-hash-join.pdf sha256:5df6abe28d57703a8792c4e91aaef321d46f8a2de4531c629d75a8273318eb5e
code: https://github.com/duckdb/duckdb (MIT; v1.2.0 and later)
record: S2:0c94162609b17f383b9155fb6936f93b47985c8d
read: partial
read_parts: [abstract, § 1 contributions, § 2 background on GRACE and hybrid hash join, the memory-assignment model (throughput as the geometric mean of memory ÷ size; cost = materialization × (1 − throughput)); the earlier review read it in full (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [kuiper-2024-aggregation]
cited_by: [duckdb-2026]
---
**Problem and contract.** Joins whose build side exceeds memory, several joins in one
pipeline sharing memory, without a cliff.

**How it works.** (1) An adaptive external hash join whose temporary data live in the unified
buffer pool. (2) Run-time compression of materialized columns. (3) A strategy that moves
memory among concurrent operators during execution. The model: a pipeline's throughput is
the geometric mean of each join's memory ÷ size; the cost multiplies the materialization
cost by (1 − throughput). This is the function `ComputeDerivatives` minimizes in DuckDB's
code (`duckdb-2026`). Hybrid hash join keeps a first partition in memory (§ 2).

**Results, with their conditions.** "Gracefully degrades performance as the space
requirement exceeds the memory limit" (abstract). Numbers not re-read here.

**Limits.** Relational joins; the cost model is a heuristic that needs only relative sizes.

**Takeaways for Everygraph.**
- The cost model for splitting memory among holders, with each holder's size as input,
  is directly the shape of synthesis § 3. Our holders are fewer and known at plan time.
- Hybrid hash join's "keep a first partition in memory" is partial residency in another
  domain.

**Safe claims and do-not-claim.**
- Safe: DuckDB assigns memory among concurrent joins with a cost model over each join's
  memory-to-size fraction, and its external join degrades gracefully in their evaluation.
- Do not claim: that the model is optimal or that it applies to graph kernels unchanged.

**Citation leads.** GRACE; hybrid hash join (DeWitt et al.); memory-adaptive joins (Zhang and
Larson; Pang et al.); Kuiper'24.

**Decision proposed.** adopt the model's shape for the planner's split (synthesis § 3),
experiment first.
