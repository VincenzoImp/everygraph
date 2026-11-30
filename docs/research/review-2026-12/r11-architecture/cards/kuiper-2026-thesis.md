---
id: kuiper-2026-thesis
title: Analytical Query Processing Beyond Main Memory (PhD thesis), Chapter 5 "Query Plan Memory Management"
authors: Laurens Kuiper
year: 2026
venue: PhD thesis, Radboud University (Radboud Dissertation Series); Chapter 5 is the thesis form of "Saving Private Hash Join" (PVLDB 18(8), 2025)
doi: 10.54195/9789465152929
record: Crossref 10.54195/9789465152929
fulltext: https://books.radbouduniversitypress.nl/index.php/rup/catalog/download/428/887/535 (open access)
local: /home/tux/graphlab/papers/r11-architecture/2026-kuiper-thesis.pdf sha256:a776a55429bf044e222e2081034992ea2f6c83fd4d1c66505ab85d6fd679e5fb
code: https://github.com/duckdb/duckdb (MIT), `src/storage/temporary_memory_manager.cpp` (card duckdb-2026-tempmem)
read: partial
read_parts: [Ch. 5 in full (§5.1–§5.11 with Fig. 5.3, Fig. 5.5, Table 5.1, Fig. 5.6); table of contents; Ch. 4 not read here (r1-ooc's card kuiper-2024-aggregation covers its paper)]
retrieved: 2026-11-30
area: r11-architecture
cites: [dageville-2002-oracle, leis-2015-optimizers]
cited_by: [duckdb-2026-tempmem]
---
Found via the coordinator's citation graph (r11-architecture-seeds.tsv, score 16). The
primary source of the DuckDB `TemporaryMemoryManager` (TMM) that design note 1 builds on.

**Problem and contract.** Several memory-hungry operators (hash joins probed in one
pipeline) are active at once under one memory limit. Divide the memory so that the query
degrades gradually past the limit instead of aborting or switching to a much slower
external algorithm (§5.1).

**How it works.**
- One join algorithm for in memory and out of core (hybrid hash join over a spillable page
  layout), so the optimizer never chooses between two algorithms with "vastly different
  performance characteristics" (§5.2).
- Cost model (§5.6). For join i with materialized size s_i and assignment a_i:
  materialization M = Σ w_i (1 − a_i/s_i); throughput T = (Π a_i/s_i)^(1/N), the
  geometric mean; cost C = M · (1 − T). w_i is the probe-side width. Worked cases with
  L = 1 GB: two 1 GB joins → 500/500; 200 MB and 1,800 MB → 200/800; 1 GB and 2 GB →
  666/333. The model favours small holders without starving large ones, because one zero
  assignment drives T to 0.
- The inputs are observed sizes, not estimates. The model "does not attempt to account
  for variables such as estimated selectivity or memory and storage bandwidths", because
  they may not stay constant (§5.6).
- When: hash-table construction of all joins of one pipeline is deferred until all their
  build sides are materialized (spillable); then each requests an assignment. So only
  joins of the same pipeline compete, and the problem stays left-deep (§5.6).
- Solver: start each a_i at its minimum, then a fixed number of steps that give a fraction
  of the free memory to the holder with the lowest gradient, never above s_i. Runs only
  when the sizes exceed the limit, so in-memory runs pay nothing (§5.6).
- The TMM returns a limit; the operator owns its memory and promises not to exceed it.
  One TMM is shared by all connections (§5.6).
- Eviction (§5.3): later hash partitions are spilled first, because partitions are
  processed in order; LRU within a partition; persistent pages always before temporary
  ones. (r1-ooc's full read of Kuiper'24 § VII shows the last rule is best with one query
  and worst with four; synthesis § 2.7.)

**Results, with their conditions.** AWS EC2, Ubuntu 24.04, median of 5, 1,000 s timeout
(§5.7). Nine left-deep pipelines whose inner sizes sum to about 2× memory (Table 5.1;
outer 500 M rows, α = 0.5 skew):
- equal sizes (s40, s20/20, s10/10/10/10): all four policies similar; WeightedCost slightly
  ahead (Fig. 5.5);
- one large and small joins (s30/10, s30/5/5, s30/5/2.5/2.5): the cost model keeps the
  small joins in RAM, near s40's time; Equality spills the 50 M join in the last case;
  Equity (memory proportional to size) gets worse with each join;
- s20/10/10: WeightedCost 267 s, UnweightedCost 357 s, Equality 390 s; s20/5/5/5/5:
  Equality times out; Equity times out in the last group.
- TPC-H SF 1,000 (Fig. 5.6): DuckDB's slowest query 241 s (Q9); HyPer, which switches to an
  external algorithm, takes 875 s on Q13 and times out on Q7, Q9, Q10, Q18. Only Q9, Q13
  and Q18 spill in DuckDB, "and despite spilling … their execution time is not much
  higher".

**Limits.** Relational joins only; the policies compared are DuckDB-internal (no Oracle or
Nag–DeWitt baseline run); one machine type; the TMM's eviction rules are not ablated.
The TPC-H comparison mixes the memory policy with other differences between DuckDB and
HyPer (e.g. a filter pushdown in Q7).

**Takeaways for Everygraph.**
- **The division rule of T4 has a primary source with measurements.** A cost over
  fractions held, solved greedily from minimums, beats equal shares by up to 1.46× (267
  against 390 s) and avoids the timeouts of both naive policies. Where: `planner/`,
  synthesis § 2.5. Conditions: several holders whose savings differ. Cost: small (few
  holders; the solver is a loop). Licence: MIT code, idea free.
- **Where our case differs.** DuckDB divides at run time because its sizes are unknown
  before the run. Ours are known from the index, so the same division can run at plan
  time and be printed; the reasons Kuiper gives against static division (cardinality
  errors) do not apply to sizes. They do apply to our *time* constants: Kuiper keeps
  bandwidths out of the model on purpose. So the division should use exact sizes, and
  treat any rate constant as uncertain (re-measured at the first pass boundary,
  `kohn-2018-adaptive`).
- **One algorithm across the memory range.** "Implementing a single algorithm for
  in-memory and larger-than-memory joins leads to more robustness." Our counterpart: one
  source whose resident fraction moves from 0 to all, not a switch between `Compressed`
  and `CompressedStream` (O1).
- Test: E1's sweep with two holders (resident adjacency and a random-access cache) whose
  savings differ; the division must give the cheaper saving nothing until the dearer one
  is full.

**Safe claims and do-not-claim.** Safe: "DuckDB's TMM divides memory among the joins of
a pipeline by a cost over the fractions held; on nine synthetic pipelines it beat equal
and proportional shares, which spilled more or timed out (Kuiper 2026, Fig. 5.5)." Do not
claim the gains transfer to graph kernels, or that the model is optimal: it is a
heuristic.

**Citation leads.** Aguilar-Saborit et al., "Exploiting pipeline interruptions for
efficient memory allocation", CIKM 2008 (static assignment before execution; missing.md);
Nag and DeWitt, CIKM 1998 (read: `nag-1998-memalloc`); Storm et al., DB2 self-tuning memory, VLDB 2006
(workload-level, not per plan); Kuschewski et al., spilling on NVMe arrays, 2024 (r1-ooc).

**Decision proposed.** adopt the cost-over-fractions division for T4, computed at plan
time from exact sizes.
