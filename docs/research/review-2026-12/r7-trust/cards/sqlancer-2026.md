---
id: sqlancer-2026
title: SQLancer (automated testing of database systems), source tree
authors: SQLancer contributors (Rigger et al.)
year: 2026
venue: software
record: github:sqlancer/sqlancer
code: https://github.com/sqlancer/sqlancer @ a513c87781ed879e5aae6bc78f8b6c6056bd7a99 (MIT)
read: code
read_parts: [src/sqlancer/common/oracle/ (TestOracle.java, NoRECOracle.java, TLPWhereOracle.java, CERTOracle.java), src/sqlancer/ top-level (providers, reducers, OracleFactory)]
retrieved: 2026-11-30
area: r7-trust
cites: [rigger-2020-tlp, rigger-2020-norec, rigger-2020-pqs, ba-2024-cert]
cited_by: []
---
**Problem and contract.** The tool behind PQS, TLP, NoREC, CERT and later oracles, tested
on 20+ database systems. Read for its architecture: how a test-oracle collection stays
cheap to extend.

**How it is structured.** One interface, `TestOracle` (`check()`, plus an optional
reproducer for reduction). Generic oracles live once in `common/oracle/`: `NoRECOracle`
227 lines, `TLPWhereOracle` 206, `CERTOracle` 133 (wc, this commit). Each database is a
provider directory (`duckdb/`, `cockroachdb/`, …) that supplies generators and the few
system-specific hooks; `OracleFactory` per provider lists which oracles apply. Reducers are
shared (`StatementReducer`, `ASTBasedReducer`, `TransformationReducer`).

**Takeaways for Everygraph (architecture quality).** The shape fits m3-16: one relation
interface generic over the oracle's existing kernel plug-in (`crates/everygraph-oracle/
src/plugin.rs`), relations written once (≈ 100–250 lines each, as here), kernels opting in
per relation, and one shared reducer (a byte-driven generator gives it for free,
maciver-2020-hypothesis). Adding a kernel then costs a plug-in entry, not new oracle code;
adding a relation tests every kernel that opts in. Licence: MIT; ideas only, no code copied.

**Safe claims and do-not-claim.** Safe: "SQLancer keeps each oracle generic over a small
per-system interface." Do not quote line counts as effort estimates for Rust.

**Citation leads.** SQLancer's oracle list (EET, DQE, CODDTest) — later oracles, not read.

**Decision proposed.** adopt the structure for m3-16.
