---
id: dave-2016-graphframes
title: "GraphFrames: An Integrated API for Mixing Graph and Relational Queries"
authors: Ankur Dave, Alekh Jindal, Li Erran Li, Reynold Xin, Joseph Gonzalez, Matei Zaharia
year: 2016
venue: GRADES 2016 (SIGMOD workshop), article 2
doi: 10.1145/2960414.2960416
fulltext: https://people.eecs.berkeley.edu/~matei/papers/2016/grades_graphframes.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2016-dave-graphframes.pdf sha256:7ca77fd2e961d6b37558eea079044ea5f770dd8971d54cabd0eb5346e0ab079d
read: partial
read_parts: [abstract, §1, §2.1-2.3 (API, tabular views, pattern view, view creation), Listing 1]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/2960414.2960416 (DOI also in r6's seed list; confirm in references.bib)
cites: []
cited_by: []
---
**Problem and contract.** A graph API on dataframes: a `GraphFrame(vertices, edges)` of
two Spark DataFrames, with graph algorithms, pattern matching and relational queries in
one optimized plan.

**How it works.** Four tabular views of a graph: `vertices`, `edges`, `triplets` and a
pattern view (`gf.pattern("(x:User)->(p:Product)<-(y:User)")`) (§2.2). Every view is a
DataFrame, so filters, joins and aggregations compose with graph operations; the
optimizer pushes filters into pattern search. Users can register materialized views
(`createView`) that the join planner reuses (§2.3, Fig. 1).

**Results, with their conditions.** Reported speed-ups from view reuse in interactive
queries (not re-read in detail here).

**Limits.** Distributed Spark context; graph algorithms as joins are slow for iterative
kernels compared with CSR engines.

**Takeaways for Everygraph.**
- The dataframe-native graph API is the alternative to Everygraph's object model: the
  graph *is* two tables. Everygraph is half-way: results and `g.nodes()`/`g.edges()` are
  Arrow tables, while filters are short text (Choice 9) and views are definitions. The
  GraphFrames design argues for letting a view be defined by a table the user filtered in
  Polars or DuckDB (`g.subgraph(table)`, already allowed for node sets) and, later, edge
  filters by a table of pairs. Monitor for 0.2.
- Registered materialized views are the user-visible form of the planner's "mask or
  materialize" choice (D10). Everygraph keeps that choice internal; no change.
- graphframes-rs (r6 card `sinchenko-2026-graphframes-rs`) carries the idea to
  DataFusion in Rust.

**Safe claims and do-not-claim.** Safe: "GraphFrames exposes a graph as vertex, edge,
triplet and pattern DataFrames and optimizes across graph and relational operators". Do
not cite its performance against single-machine engines.

**Citation leads.** GraphX (OSDI 2014); Vertexica; graphframes-rs.

**Decision proposed.** monitor.
