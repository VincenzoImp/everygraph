---
id: leis-2015-optimizers
title: How Good Are Query Optimizers, Really?
authors: Viktor Leis, Andrey Gubichev, Atanas Mirchev, Peter Boncz, Alfons Kemper, Thomas Neumann
year: 2015
venue: PVLDB 9(3), pp. 204–215
doi: 10.14778/2850583.2850594
record: Semantic Scholar 888764f05a60d770cfc0b49944308fd92ed45ee5
fulltext: https://www.vldb.org/pvldb/vol9/p204-leis.pdf
local: /home/tux/graphlab/papers/r11-architecture/2015-leis-query-optimizers.pdf sha256:c7f5f654f506ca0f84249205f3c1702d2f5839a34c2aae95595c91331c5af32b
read: partial
read_parts: [§4.1–4.2, §5 with Fig. 8]
cites: []
cited_by: []
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area. JOB on IMDB, PostgreSQL 9.4, fully cached: with true cardinalities, the default cost
model's median error is 38%, 30% after tuning; a trivial tuple-count model gave plans 34%
faster than the default model; cardinality errors dwarf both. Advice (§4.1): "query
processing algorithms should, if possible, automatically determine their parameters at
runtime". **For Everygraph:** our sizes are exact (the index gives them), so a simple,
calibrated model is enough; effort belongs to the shape of the memory curve, not to more
constants. Avoid options with a small upside and a large downside (Mapped on a slow disk).
**Decision proposed.** adopt as a principle.
