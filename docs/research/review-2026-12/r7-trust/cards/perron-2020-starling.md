---
id: perron-2020-starling
title: "Starling: A Scalable Query Engine on Cloud Functions"
authors: Matthew Perron, Raul Castro Fernandez, David DeWitt, Samuel Madden
year: 2020
venue: ACM SIGMOD 2020, pp. 131–141
doi: 10.1145/3318464.3380609
arxiv: 1911.11727
record: crossref:10.1145/3318464.3380609 (doi.org content negotiation)
fulltext: https://arxiv.org/pdf/1911.11727 (v1)
local: /home/tux/graphlab/papers/r7-trust/2020-perron-starling.pdf sha256:a0dd40436c85e4888fe326b318aa9edc5eb6ecd1aa4aeed4f472e4126b239b7b
read: partial
read_parts: [abstract, §3 storage pricing, §6.1 set-up, §6.2 cost of operation, cost-per-query paragraph]
retrieved: 2026-11-30
area: r7-trust
cites: [tan-2019-clouddbms]
cited_by: [leis-2021-costoptimal]
---
**Problem and contract.** A SQL engine on AWS Lambda over S3 data, paid per query, against
provisioned Redshift and Presto and the per-scan Athena. TPC-H SF 1000 in ORC (§6.1).

**How it works (cost).** Daily cost as a function of queries per hour, using the geometric
mean query time; provisioned clusters have a fixed daily cost, Starling pays Lambda time,
S3 requests and an $8/day coordinator (§6.2, Fig. 7). Cost per query against query
inter-arrival time (Fig. 10). Median of three executions per query (§6.1).

**Results, with their conditions.** Redshift with local data becomes cheaper than Starling
at about 60 queries per hour; Presto-16 at about 120; above 153 per hour only Starling keeps
up (§6.2). Provisioned systems' cost per query rises fast as queries become rarer.

**Limits.** I did not read the Lambda price model in detail; Lambda bills memory × time
(GB-s), but the paper does not name a GB-s metric in what I read. 2019 prices.

**Takeaways for Everygraph.** m9-17: plot cost per run against runs per map build (or per
day): the build is a fixed cost, the kernel a variable cost; the break-even point is the
number that helps a user choose between "keep a map" and "recompute". Cheap test: compute
it for one kernel from existing T_l and T_p rows.

**Safe claims and do-not-claim.** Safe: "per-query cost depends on query rate; fixed and
variable cost cross (Perron et al. 2020)". Do not claim it defines GB-s as a metric.

**Citation leads.** Lambada (Müller, Marroquín, Alonso, SIGMOD 2020, arXiv 1912.00937);
Cackle (Perron et al.) on elastic pools.

**Decision proposed.** experiment (break-even plot in m9-17).
