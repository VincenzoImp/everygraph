---
id: uta-2020-reproducible
title: Is Big Data Performance Reproducible in Modern Cloud Networks?
authors: Alexandru Uta, Alexandru Custura, Dmitry Duplyakin, Ivo Jimenez, Jan Rellermeyer, Carlos Maltzahn, Robert Ricci, Alexandru Iosup
year: 2020
venue: USENIX NSDI 2020, pp. 513–527
arxiv: 1912.09256
record: s2:bb6df03d12603f5a679b37085da7d4b8fa1ec50c (DBLP conf/nsdi/UtaCDJRMRI20)
fulltext: https://www.usenix.org/system/files/nsdi20-paper-uta.pdf
local: /home/tux/graphlab/papers/r7-trust/2020-uta-cloud-reproducible.pdf sha256:bcf35c16ee89e6374bc556cd89627793d39f1c779a25146e179f2da719d5dcd3
read: partial
read_parts: [abstract, §1, §2 survey and Fig. 1–3, §3 findings F3.1–F3.3 and EC2 token bucket, §4 findings F4.1–F4.4 and CONFIRM (Fig. 13), §5 F5.1–F5.5, §7]
retrieved: 2026-11-30
area: r7-trust
cites: [maricq-2018-variability]
cited_by: []
---
**Problem and contract.** Do cloud network variability and provider QoS policies make
big-data (Spark) results irreproducible, and how many repetitions are needed?

**How it works.** Survey of 44 cloud-based papers (NSDI, OSDI, SOSP, SC 2008–2018). One week
of bandwidth and latency traces on EC2, GCE and a private cloud; over 9 PB moved. Emulation of
eight published bandwidth distributions and of the EC2 token bucket on a 16-node private
Spark cluster; HiBench and TPC-DS; CONFIRM to estimate repetitions.

**Results, with their conditions.**
- Over 60 % of surveyed papers do not say how many repetitions or which statistic; of those
  that report a mean or median, 37 % report variation; 76 % of well-specified ones use ≤ 15
  repetitions (§2).
- 3- and 10-run medians often fall outside the 95 % CI of 50 runs (Fig. 3).
- EC2 c5.xlarge: full-speed transfer is throttled to about 1 Gbps after about ten minutes
  (token bucket, §3); from August 2019 some "10 Gbps" instances got 5 Gbps NICs (F5.2).
- HiBench K-Means and TPC-DS: 70 or more repetitions for a 95 % CI within 1 % of the median
  (§4, Fig. 13).
- Token-bucket state left by earlier runs changes later runs; such variation breaks iid and
  stationarity (F4.4, F5.4).

**Limits.** Network only; CPU, memory and disk variation were held out by emulation. Spark
on 2019 clouds; provider policies change. CONFIRM counts depend on the chosen error bound.

**Takeaways for Everygraph.**
1. m8-03 cloud runs: publish instance type, region, date; run a baseline micro-benchmark
   (CPU, disk read bandwidth) before each session and compare it to the previous one; fresh
   VM per session or rest between runs; randomized order (we have --interleave). Cost: small.
2. By analogy (my inference, not tested in the paper): cloud block volumes and burstable
   instances also use credit buckets. A single-node graph run that reads a map from a
   network volume can hit the same state-dependent slowdown. Test: read the map 20 times in
   a row on the chosen volume and look for a step down.
3. Report the repetition count and a CI with every cloud number (our harness does).

**Safe claims and do-not-claim.** Safe: "cloud QoS mechanisms (token buckets) make run order
and history matter (Uta et al. 2020)". Do not generalise their 70-repetition figure to our
single-node kernels.

**Citation leads.** CONFIRM (Maricq et al. OSDI 2018, maricq-2018-variability); Ballani et
al. 2011 bandwidth distributions; Leitner and Cito 2016 (cloud benchmark variability).

**Decision proposed.** adopt for the m8-03 cloud protocol.
