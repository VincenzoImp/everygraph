---
id: tan-2019-clouddbms
title: "Choosing A Cloud DBMS: Architectures and Tradeoffs"
authors: Junjay Tan, Thanaa Ghanem, Matthew Perron, Xiangyao Yu, Michael Stonebraker, David DeWitt, Marco Serafini, Ashraf Aboulnaga, Tim Kraska
year: 2019
venue: PVLDB 12(12), pp. 2170–2182
doi: 10.14778/3352063.3352133
record: crossref:10.14778/3352063.3352133 (doi.org content negotiation)
fulltext: https://www.vldb.org/pvldb/vol12/p2170-tan.pdf
local: /home/tux/graphlab/papers/r7-trust/2019-tan-clouddbms.pdf sha256:428ea4202c6ce6a71575985f6a997267b2c1e309e7fcd2d13576ff5c812f9c4a
read: partial
read_parts: [abstract, §1 findings, §3.5–3.6 instances and cost calculation, §4.2 initialization, §4.4 cost (Figs. 4–5)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [leis-2021-costoptimal]
---
**Problem and contract.** TPC-H SF 1000 on AWS across Redshift, Redshift Spectrum, Athena,
Presto, Hive and Vertica, with S3, EBS or instance storage. Compares run time and dollars;
the authors say the comparison is not apples-to-apples (abstract, §3).

**How it works.** Cost = compute (runtime × on-demand node price, us-east-1, January 2019) +
storage ($/GB/month for S3 and EBS) + scan fees (Athena/Spectrum $5 per TB; S3 GETs) +
licence (Vertica, two extremes) (§3.6). Each query is run three times (§4). Query cost is
reported per query-suite run, cold start (including node initialization, which is billed)
and subsequent runs (§4.4, Fig. 4). Storage is reported per day (Fig. 5).

**Results, with their conditions.**
- Query cost tracks query time, except where pricing adds scan fees: Spectrum costs about 3×
  the others at similar speed (§4.4.1).
- Cost is the only way to compare Athena, whose resources are hidden (§4.4.1).
- EBS storage is an order of magnitude dearer than S3 (5× price, plus over-provisioning for
  IOPS) (§4.4.2).
- Initialization time differs widely and is paid for (§4.2).

**Limits.** Three runs, no variation reported in what I read. 2019 prices and versions.
Systems differ in hardware, so cost absorbs both engine and configuration.

**Takeaways for Everygraph.**
1. m9-17: charge the one-time work (map build, first load) to cost, and report "cold" and
   "warm" cost separately, as Tan's cold-start cost includes initialization. Cost: a second
   column. Test: for one kernel, is cold cost / warm cost > 2 at the m8-03 sizes?
2. When a competitor hides its resources (a service), only cost or wall time compares; when
   both are visible, report resources first.

**Safe claims and do-not-claim.** Safe: "cloud OLAP studies report dollars per query suite
from runtime × list price, cold and warm (Tan et al. 2019)". Do not use their dollar
numbers today.

**Citation leads.** Perron et al. SIGMOD 2020 (perron-2020-starling); Floratu et al. 2011.

**Decision proposed.** adopt (cold vs warm cost split).
