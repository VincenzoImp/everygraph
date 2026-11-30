---
id: petersohn-2020-dataframes
title: "Towards Scalable Dataframe Systems"
authors: Devin Petersohn, Stephen Macke, Doris Xin, William Ma, Doris Lee, Xiangxi Mo, Joseph E. Gonzalez, Joseph M. Hellerstein, Anthony D. Joseph, Aditya Parameswaran
year: 2020
venue: PVLDB 13(11), 2033-2046
doi: 10.14778/3407790.3407807
arxiv: 2001.00888
fulltext: https://arxiv.org/pdf/2001.00888
local: /home/tux/graphlab/papers/r12-interfaces/2020-petersohn-dataframes.pdf sha256:d73d3f96dad8724fdab0a4a6dc0774f31b9a830ed9eb96b2f931a01fcb351ff5
read: partial
read_parts: [§1, §2 (example session, Fig. 1), §4 data model and algebra (Table 1), §5.1 usage study of pandas functions, §6.1 interactive feedback, think time, opportunistic evaluation]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2001.00888
cites: []
cited_by: [lee-2021-lux]
---
**Problem and contract.** A formal data model and algebra for dataframes (ordered,
symmetric rows and columns, lazily induced schema) and the research agenda for making
them scale, based on Modin.

**How it works.** Dataframe sessions are incremental trial-and-error: a few operators, a
display of a prefix or suffix, think time, next step (§2, Fig. 1). §6.1 compares eager
evaluation (pandas: results inspectable at once, the user waits for discarded
intermediates) with lazy evaluation (control returns, optimizations possible, but bugs
appear only when computation is triggered) and proposes "opportunistic" evaluation:
start computing in the background at once, return a future, prioritize what the user
asks to see, use think time.

**Results, with their conditions.** Agenda paper. Cites a 500 ms latency threshold beyond
which users explore fewer hypotheses (§6.1, ref. 51). Usage counts of pandas functions in
notebooks (§5.1).

**Limits.** Proposals, not measured; Modin details omitted from this read.

**Takeaways for Everygraph.**
- The api-sketch mixes the two modes deliberately: views are lazy (a definition, nothing
  read, api-sketch § 3.3) while algorithms are eager and planned. That avoids the
  lazy-mode debugging cost the authors name, because a filter is parsed and checked when
  `filter()` is called (`InvalidExpression` raised at once, § 3.3). Keep that check eager.
- Opportunistic evaluation is the idea behind a "start counting the view in the
  background" option; it would conflict with "nothing printed starts work" and with
  determinism of the budget. Monitor only.
- The display of a prefix is the dominant inspection act; `t.head()` and the footer of
  § 2.6 match it.

**Safe claims and do-not-claim.** Safe: "lazy evaluation delays error discovery until
computation is triggered (Petersohn et al. 2020, §6.1)". Do not cite opportunistic
evaluation as a measured technique.

**Citation leads.** Modin; Xin et al. on think time (ref. 22); Liu and Heer 2014 on
latency (ref. 51); Lux.

**Decision proposed.** adopt (rationale for eager filter checking); monitor the rest.
