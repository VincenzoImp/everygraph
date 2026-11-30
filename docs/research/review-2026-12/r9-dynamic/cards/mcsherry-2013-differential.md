---
id: mcsherry-2013-differential
title: "Differential dataflow"
authors: Frank McSherry, Derek G. Murray, Rebecca Isaacs, Michael Isard
year: 2013
venue: CIDR 2013
record: cidrdb:cidr2013/Papers/CIDR13_Paper111 (no DOI; S2 citegraph row "Differential Dataflow", 2013)
fulltext: https://www.cidrdb.org/cidr2013/Papers/CIDR13_Paper111.pdf
local: /home/tux/graphlab/papers/r9-dynamic/2013-mcsherry-differential.pdf sha256:611ac8e9cf0eb8a1c83a28e7e9c0d4b26de2a50f10446da205cb8b49ada92055
code: https://github.com/TimelyDataflow/differential-dataflow (Rust, MIT; not cloned)
read: partial
read_parts: [abstract, §1, §2 differential computation (versions as a partial order, difference traces), Fig. 1 discussion (connected components on Twitter)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [mariappan-2019-graphbolt, budiu-2023-dbsp, sahu-2021-graphsurge]
---
**Problem and contract.** Incrementally maintain the output of iterative dataflow
programs (with nested loops) as the input changes, so that the output for each input
version equals the output of running the program on that version.

**How it works.** State is indexed by multi-dimensional logical timestamps ("versions"),
for example (input epoch, loop iteration), under a partial order; each operator keeps
the differences for every version instead of consolidating into one current state, so
work from earlier epochs and earlier iterations can be reused in any combination (§1–§2).

**Results, with their conditions.** For connected components on a 24-hour window of
tweets, the differences per iteration decay after about the eighth iteration, and the
differential approach does little work in later iterations and epochs (Fig. 1 text).

**Limits.** Stores differences for many versions (memory); exact semantics need an
abelian group for the data (integer multiplicities), as `budiu-2023-dbsp` formalises.

**Takeaways for Everygraph.**
- *Semantics, not mechanism*: "the output at version t equals the computation on the
  input at version t" is the promise Everygraph makes for files built by appends (ADR
  0028 S4) — with versions = batch prefixes. Differential dataflow shows the promise is
  achievable for exact data and iterative programs, and that the price is per-version
  differences. Everygraph keeps the promise more cheaply by recomputing, and by reusing
  only results that are provably unchanged (carry-forward tests).
- Rust, MIT: the reference implementation could serve a later experiment; reuse is a
  separate licence decision.

**Safe claims and do-not-claim.** Safe: "Differential dataflow maintains iterative
computations over a partial order of versions (CIDR 2013)." Do not claim it is cheap in
memory.

**Citation leads.** Naiad (SOSP 2013); Graphsurge (uses DD); DBSP; "Shared arrangements"
(McSherry et al., PVLDB 2020).

**Decision proposed.** adopt as the semantic reference; no code.
