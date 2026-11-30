---
id: lakhotia-2018-pcpm
title: "Accelerating PageRank using Partition-Centric Processing"
authors: Kartik Lakhotia, Rajgopal Kannan, Viktor Prasanna
year: 2018
venue: USENIX ATC 2018 (arXiv 1709.07122 is the longer version)
doi: none (USENIX open access)
arxiv: 1709.07122
fulltext: https://www.usenix.org/conference/atc18/presentation/lakhotia
local: /home/tux/graphlab/papers/kernels/2018-lakhotia-pcpm-atc.pdf sha256:c6dd1af538c300bb5bad0c9baeb12b50beaa3bc3801b4b7000a4afa6a2786614; /home/tux/graphlab/papers/kernels/2017-lakhotia-pcpm.pdf sha256:6b322b3559890c5b629da422c925bb9d9daae73fee609a198b9fcc4f021f8005
code: https://github.com/kartiklakhotia/pcpm @ bef886ca10eb2a9f6d7efef761a4820b8749f412 (NO LICENCE FILE: read only, copy nothing)
read: full
read_parts: [ATC §1–7, Alg. 1–5, Tables 1–8, Figs. 1–11 (read in full by the area author on 2026-11-30, continuation round); code src/pcpm/pr.cpp allocation sites lines 69–255]
retrieved: 2026-11-30
record: openalex:pending (USENIX ATC 2018; arXiv 1709.07122)
cites: [beamer-2017-propagation]
cited_by: [lakhotia-2020-gpop]
area: r2-kernels
---
**Problem and contract.** PageRank (f32 values, u32 ids, damping 0.15 as teleport) with
fewer DRAM bytes and no random DRAM access. It is the PageRank-only predecessor of GPOP
(lakhotia-2020-gpop).

**How it works.** The same partition-centric scatter/gather as GPOP's PC mode: index-cut
partitions of 256 KB of values; the PNG (one entry per source and neighbouring
partition); one value per PNG entry into bin (p, q); gather reads values with a
precomputed destination-id stream flagged at each new source. The code sizes the value
bins by the PNG count and the destination bins by the edge count
(src/pcpm/pr.cpp:198–230): 4 B per PNG entry + 4 B per edge, plus the PNG (4 B per
entry), plus the CSR.

**Results, with their conditions.** 2 × 8-core Xeon E5-2650 v2 (Ivy Bridge), 16 threads,
25 MB L3 per socket, 256 KB L2, read 59.6 GB/s (Table 3). All counts are 4-byte types.
- Table 5, s per iteration, own pull baseline (PDPR) / propagation blocking (BVGAS) /
  PCPM: twitter (61.58 M, 1,468 M) 1.83 / 1.11 / 0.45; sd1 (94.95 M, 1,937 M)
  1.97 / 1.49 / 0.59; gplus 0.44 / 0.38 / 0.16.
- Table 7, GB moved per iteration, original order: twitter 68.2 / 28.8 / 19.4 (46.4,
  19.6, 13.2 B per edge, arithmetic); with GOrder 31.6 / 28.2 / 13.4.
- Table 6: twitter has 722.4 M PNG entries for 1,468.4 M edges (r = 2.03).
- Fig. 8: sustained bandwidth 42.4 GB/s on average for PCPM, 33.1 for pull, 26 for PB.
- Table 8: preprocessing 0.7 s on twitter, about 1.5 iterations of PCPM.
- Fig. 10–11: partitions above L2 (256 KB) cut DRAM bytes but raise time, because the
  values then come from L3.
- The pull baseline is their own code, not GAP's; Friendster is not in the set.
- Checked in the full read: 20 iterations, mean of 5 runs, 16 cores; BVGAS is their own
  re-implementation of propagation blocking with destination ids written once (DPB in
  Beamer's terms), 256 KB bins; times exclude preprocessing (Table 8 lists it). PCPM's
  gather walks the destination stream and advances the update pointer by the MSB of
  each id (Alg. 4, branch-free), so ids are limited to 2^31.
- Cross-paper scale check (not a ratio): GAP's pull on the same twitter took 1.02 s per
  iteration and Beamer's DPB 0.69 s on a 3.3 GHz E5-2667 v2 (beamer-2017-propagation
  Table III), against PDPR 1.83 s and BVGAS 1.11 s here on a 2.6 GHz E5-2650 v2. Against
  a GAP-class pull, PCPM's gain on twitter is nearer 2× than 4.1× (inference across two
  machines of the same generation).

**Limits.** Extra memory of about 8–12 B per edge beyond the CSR. All in RAM. Gains are
smaller on graphs with good order (web: PCPM 0.21 s = pull 0.21 s). Ivy Bridge, a
2-socket machine; no NUMA handling described.

**Takeaways for Everygraph.** The same as lakhotia-2020-gpop, item 1: a deterministic
partition-centric PageRank strategy. Two specific points:
- The leaner allocation (values sized by PNG, not by edges) is the form to prototype.
- The L2-versus-L3 trade (Fig. 11) must be re-measured on Zen 4: 1 MB L2 per core,
  32 MB L3 per 8-core CCD. With our 4 lanes per node in cache, a 1 MB L2 holds 65,536
  nodes for f32.

**Safe claims and do-not-claim.**
- Safe: "On a 2 × 8-core Ivy Bridge, PCPM ran a twitter PageRank iteration in 0.45 s
  against 1.11 s for propagation blocking and 1.83 s for the authors' pull (Table 5)."
- Do not claim: a speed-up over GAP: the pull baseline is the authors' own code, and
  it is about 1.8× slower than GAP's pull on the same graph (cross-paper).

**Citation leads.** G-Store (smallest-bit representation, ref. [18]); GOrder (ref.
[39]); edge-partitioning models (refs. [21, 8]); citers in HBM and disk-based PageRank.

**Decision proposed.** experiment, together with GPOP (one prototype). The repository has
no licence: no code may be reused, and no build should be shipped from it.
