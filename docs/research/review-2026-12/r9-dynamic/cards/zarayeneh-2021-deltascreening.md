---
id: zarayeneh-2021-deltascreening
title: "Delta-Screening: A Fast and Efficient Technique to Update Communities in Dynamic Graphs"
authors: Neda Zarayeneh, Ananth Kalyanaraman
year: 2021
venue: IEEE Transactions on Network Science and Engineering 8(2), 2021
doi: 10.1109/TNSE.2021.3067665
record: crossref:10.1109/tnse.2021.3067665
fulltext: https://par.nsf.gov/servlets/purl/10223359
local: /home/tux/graphlab/papers/dynamic/2021-zarayeneh-delta-screening.pdf sha256:99f71a123047eeb99b374e97bab88d67892344616b0753e68b32cd706e465e72
code: none checked
read: partial
read_parts: [abstract, method (screening of affected vertices for Louvain and SLM), results Table rows with Q values, order-of-processing paragraph]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [sahu-2024-dfleiden]
---
**Problem and contract.** Pick the vertices whose community may change after a batch,
then run Louvain or SLM seeded from the previous partition on those only.

**How it works.** A screening rule over the endpoints of inserted and deleted edges
selects vertices to re-evaluate; the static method runs restricted to them.

**Results, with their conditions.** Up to 38× over static (earlier report; not
re-checked here). On one batch, processing deletions first gives Q = 0.658227, additions
first 0.652412 (method paragraph and table rows, lines 604–605 and 843–855 of our text
copy).

**Limits.** Sequential; quality depends on the order of updates inside a batch.

**Takeaways for Everygraph.** Even a sequential, fully ordered incremental method
depends on the order inside a batch. Everygraph's history key for incremental results
must therefore include a canonical order of events within each batch (it has one: the
storage order of the run), not only the batch boundaries.

**Safe claims and do-not-claim.** Safe: "Delta-screening's result changed with the
order of updates within one batch (Q 0.658227 vs 0.652412)." Do not quote the 38×
without its table.

**Citation leads.** Kalyanaraman's Grappolo; dynamic Louvain (Aynaud & Guillaume).

**Decision proposed.** adopt as evidence (order inside a batch is part of the history).
