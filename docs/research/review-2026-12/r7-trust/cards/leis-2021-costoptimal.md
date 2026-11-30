---
id: leis-2021-costoptimal
title: Towards Cost-Optimal Query Processing in the Cloud
authors: Viktor Leis, Maximilian Kuschewski
year: 2021
venue: PVLDB 14(9), pp. 1606–1612 (CC BY-NC-ND 4.0)
doi: 10.14778/3461535.3461549
record: crossref:10.14778/3461535.3461549 (doi.org content negotiation)
fulltext: https://www.vldb.org/pvldb/vol14/p1606-leis.pdf
local: /home/tux/graphlab/papers/r7-trust/2021-leis-costoptimal.pdf sha256:9af76def744a2480ef13336d68cde8d575f90da17076c736a8e284c9ae6212f3
read: full
read_parts: [§1–§5, Table 1, Figs. 2–5]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** In the cloud the goal is the money cost of a workload under a time
limit, not run time on fixed hardware. A small model gives the cost of an ideal OLAP engine
on each EC2 instance; it is a lower bound, not a model of any real system (§1, §4.5).

**How it works.** Cost = execution time × instance price, with per-second billing (§1, §4.2).
Time is the sum of phases: CPU hours ÷ cores, plus bytes from S3 at 80 % of network speed,
plus DRAM/SSD/S3 levels for cached and materialized data (Zipf skew variables), plus a
network exchange and Amdahl scalability fraction when scaling out (M1–M3, §4). Prices are
on-demand us-east-1, June 2020 (Table 1). Code: github.com/maxi-k/costoptimal-model (not read).

**Results, with their conditions.**
- Worked example: 1 TB scan from S3 on c5n.18xlarge ≈ 100 s ≈ $0.11, against $5 on Athena
  (≈ 50×) (§1).
- Resource prices differ widely between instances: cores per dollar 4.9×, DRAM per dollar
  3.5×, network per dollar 28.5× (§1, Table 1).
- A wrong instance can cost over 4× the optimum for the same workload (Fig. 3).
- The optimum moved over 2015–2020: NVMe instances halved the balanced workload's cost; 100
  Gbit instances cut the network-bound one to a quarter; CPU-bound barely changed (Fig. 2).
- A prototype on 11 instances followed the predicted cost with a near-constant factor (Fig. 5).

**Limits.** Phases are added, not overlapped. One query type validated. Prices and instance
types age fast (their own Fig. 2). It prices whole instances, so memory you reserve but do
not use still costs; it does not use a memory-time metric.

**Takeaways for Everygraph.**
1. m9-17: money cost is a derived column, never the measurement. Store wall time, CPU-seconds,
   peak and integrated memory; compute "$ per run" afterwards from a dated price table
   (instance, region, date) so the table can be redone when prices change.
2. For a single machine, the billed quantity is wall time × whole machine price. So the
   honest cost of a run on a reserved box is machine-seconds; GiB·s matters only where
   memory is shared or billed per GB (serverless, co-scheduled jobs). Report both:
   reserved budget × wall ("reserved GiB·s") and the measured integral ("used GiB·s").
3. Their capacity-per-dollar view fits our capacity curve (m3-12 S9): for each memory
   budget, cost = time × price of the cheapest instance with that RAM. Test: compute this
   for one kernel from existing capacity-curve rows; check whether "small RAM, longer time"
   ever wins.

**Safe claims and do-not-claim.** Safe: "in the cloud the relevant cost is time × price of
the resources held (Leis and Kuschewski 2021)". Do not quote their $ figures as current.

**Citation leads.** Floratu et al. 2011 (TPCTC, "When free is not really free"); Lambada
(Müller et al. SIGMOD 2020); Vuppalapati et al. NSDI 2020 (Snowflake); Bilal et al. PVLDB
2020 (cloud configuration search); Kuschewski et al. follow-ups on cost-optimal engines.

**Decision proposed.** adopt (cost as derived column from a dated price table).
