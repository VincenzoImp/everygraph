---
id: dutt-2014-bouquets
title: Plan Bouquets: Query Processing without Selectivity Estimation
authors: Anshuman Dutt, Jayant R. Haritsa
year: 2014
venue: SIGMOD 2014, pp. 1039–1050 (TODS 41(2), 2016, doi 10.1145/2901738)
doi: 10.1145/2588555.2588566
record: Crossref 10.1145/2588555.2588566
fulltext: https://dsl.cds.iisc.ac.in/publications/conference/bouquet.pdf (TLS chain error from this host)
local: none
read: secondary
read_parts: [haritsa-2020-rqp §2.3]
cites: []
cited_by: [haritsa-2020-rqp]
retrieved: 2026-11-30
area: r11-architecture
---
Through Haritsa 2020: selectivities are discovered at run time by a sequence of
cost-limited executions, giving a worst-case sub-optimality bound independent of the
estimation error. For us the uncertain quantities are the iteration count and the
effective read rate, not selectivity; "run under a budget, then escalate" maps to the
kohn-2018-adaptive switch. **Decision proposed.** defer until the primary text is read.
