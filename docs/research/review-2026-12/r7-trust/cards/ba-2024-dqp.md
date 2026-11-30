---
id: ba-2024-dqp
title: "Keep It Simple: Testing Databases via Differential Query Plans"
authors: Jinsheng Ba, Manuel Rigger
year: 2024
venue: SIGMOD 2024 (PACMMOD 2(3), art. 188, pp. 1-26)
doi: 10.1145/3654991
record: crossref:10.1145/3654991
fulltext: https://bajinsheng.github.io/assets/pdf/dqp_sigmod24.pdf (author's page, linked from manuelrigger.at/publications; CC BY-NC 4.0)
local: /home/tux/graphlab/papers/r7-trust/2024-ba-dqp.pdf sha256:019cc44834c54a603ff9abfdd26722f30f6846d7e9e89e20a2692e1b63864313
read: partial
read_parts: [abstract, §1, §2-3 (study of TQS bug reports, Table 1)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-norec, rigger-2020-tlp, rigger-2020-pqs, mckeeman-1998-differential, klees-2018-fuzzing]
cited_by: []
---
**Why here.** Lead (a) from the area lead: differential testing across *plans of the same
system*. Our analogue is the planner's forced regimes and the mask-vs-materialized view rule.

**Problem and contract.** Logic bugs in join optimisations. A sophisticated prior method (TQS)
splits tables and checks joins; the authors found that 14 of TQS's 15 unique bugs were reported
by showing different results for the same query under different plans (abstract, §3).

**How it works.** Run the same query with different plans forced through the system's own
query hints and system variables, and compare results. Less than 100 lines per system
(abstract, §1).

**Results, with their conditions.** MySQL, MariaDB, TiDB. Reproduced 14 of 15 unique TQS bugs
and all 10 join-related ones; found 26 new unique bugs, 21 logic bugs. Complementary: 81% of
DQP's logic bugs are not found by NoREC and TLP, and DQP misses 86% of theirs (abstract, §1).

**Limits.** Only bugs that some *other* plan avoids; a bug present in every plan is
invisible - the same blind spot as our cross-configuration identity. Depends on hints that
the system exposes. I did not read the evaluation sections in detail.

**Takeaways for Everygraph.**
1. *Our cross-configuration identity is DQP.* The determinism grid (threads, chunks, sources,
   regimes, budgets) and m7-04's rule "mask and materialized view give the same bits" are
   differential testing across plans. DQP's result says such a simple oracle finds bugs that
   partitioning and NoREC miss, and vice versa: keep *both* identity and m3-16 relations; neither
   subsumes the other.
2. *Force every plan the planner can choose.* Expose test-only switches for each planner
   decision (mask/materialize, in-memory/out-of-core, edge-map source, spill on/off), and let
   the oracle force each one on small graphs - the planner would never pick out-of-core on a
   100-node graph, so without forcing those paths only run on big graphs. Where: m3-02
   planner, oracle plug-in harness. Cost: one enum per decision. Falsifiable: count planner
   branches reached by the CI corpus with and without forcing (`TEST()` counters,
   zhou-2021-foundationdb).
3. *Claim wording.* Identity across plans is evidence of consistency, not of correctness
   (the oracle README already says this).

**Safe claims and do-not-claim.** Safe: "forcing different plans of the same query found 26
new bugs in three SQL systems with < 100 lines per system (Ba & Rigger 2024)". Do not claim
plan-differential tests show correctness.

**Citation leads.** TQS (Tang et al., SIGMOD 2023, verify); Query Plan Guidance (Ba & Rigger,
ICSE 2023); CERT (ba-2024-cert) by the same authors for performance.

**Decision proposed.** adopt (forced-plan switches for every planner decision, run by the
oracle on small graphs).
