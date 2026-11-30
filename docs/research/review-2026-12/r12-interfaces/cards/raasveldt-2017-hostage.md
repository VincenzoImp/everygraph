---
id: raasveldt-2017-hostage
title: "Don't Hold My Data Hostage: A Case For Client Protocol Redesign"
authors: Mark Raasveldt, Hannes Mühleisen
year: 2017
venue: PVLDB 10(10), 1022-1033
doi: 10.14778/3115404.3115408
fulltext: https://www.vldb.org/pvldb/vol10/p1022-muehleisen.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2017-raasveldt-hostage.pdf sha256:ece46e5c95a9b24667043ede938803f473c912fa3b5c9f06477a2801b7197a19
read: partial
read_parts: [abstract, §1, §2 intro, §3 row/column-wise and chunk size, §5 and 5.1, Fig. 1]
retrieved: 2026-11-30
area: r12-interfaces
record: doi:10.14778/3115404.3115408
cites: []
cited_by: [kohn-2022-duckdbwasm]
---
**Problem and contract.** Moving a large result from a database to a client program is
slow; the paper measures why and proposes a protocol.

**How it works.** Measures `SELECT * FROM lineitem` over ODBC across systems (Fig. 1)
and splits the cost into serialization, transfer and deserialization (§2). Proposes
chunks of rows encoded column-major, so a client caches one chunk, with light
compression chosen by heuristics (§3, §4).

**Results, with their conditions.** Fig. 1 (same machine, one table): netcat moves the
data in 10.25 s; MySQL 101.3 s, DB2 170.9 s, "DBMS X" 189.6 s. The proposed protocol is
about an order of magnitude faster than the state of the art on their data sets (§4,
§5). Per-row overhead and (de)serialization dominate (§5).

**Limits.** About client-server protocols; an in-process library has no socket. Old
systems and versions.

**Takeaways for Everygraph.**
- The motivating fact behind DuckDB's in-process design, and behind ADR 0019's zero-copy
  Arrow exchange: the result hand-over can cost more than the query. Everygraph's tables
  are lazily materialized handles streamed in batches (api-sketch § 3.4): column-major
  chunks, exactly the paper's recommended shape. Keep it.
- The identifier column is the one column that cannot be zero-copy (it is decoded from
  the dictionary). For a 212 M-node result the `node` column dominates the hand-over.
  Cheapest test: time `pa.table(g.pagerank())` with and without the `node` column on lj
  and twitter, exploratory.

**Safe claims and do-not-claim.** Safe: "result transfer can dominate query time for
large results (Raasveldt and Mühleisen 2017)". Do not quote their absolute times for
in-process exchange.

**Citation leads.** ConnectorX (VLDB 2022); Arrow Flight; ADBC.

**Decision proposed.** adopt (rationale only); experiment on the identifier column.
