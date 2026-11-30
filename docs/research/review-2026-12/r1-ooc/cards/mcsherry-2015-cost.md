---
id: mcsherry-2015-cost
title: "Scalability! But at what COST?"
authors: Frank McSherry, Michael Isard, Derek G. Murray
year: 2015
venue: HotOS 2015
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/hotos15/workshop-program/presentation/mcsherry
local: /home/tux/graphlab/papers/r8-scale/2015-mcsherry-cost.pdf sha256:8a818ed9f06ee1a735974d7772d57737e7839657d1b38c0030151f11fb3b8eda
code: the paper's Rust and C# listings (Figs. 2–4)
record: S2:d133ef683d10af9102dad8a2a974b388fa42526a
read: full
read_parts: [all 6 pages, Tables 1–5 (read with layout), Figs. 1–6]
retrieved: 2026-11-30
area: r1-ooc
cites: [roy-2013-xstream]
cited_by: []
---
**Problem and contract.** A metric for scalable systems: the hardware configuration needed
before a system beats a competent single-threaded program (COST).

**How it works.** Single-threaded PageRank (20 iterations), label propagation and
union-find, written as a scan over an edge iterator; the edges are read with **unbuffered
I/O from SSD** or from RAM, per-node state in 2 MB pages (§ 2).

**Results, with their conditions.** A 2014 laptop. twitter_rv (41.7 M nodes, 1.47 G edges,
5.76 GB) and uk-2007-05 (105.9 M nodes, 3.74 G edges, 14.72 GB).
- PageRank 20 iterations (Table 2): one thread from SSD 300 s (twitter) and 651 s (uk);
  from RAM 275 s (twitter). GraphChi (2 cores) 3,160 s; X-Stream (16 cores) 1,488 s; the
  best distributed systems 249 s (GraphLab, 128 cores) and 462 s (GraphX, uk).
- Hilbert-ordered edges (Table 4): SSD 242 s and 256 s; RAM 110 s (twitter).
- Label propagation from SSD 153 s and 417 s; union-find from SSD 15 s and 30 s (Tables 3
  and 5; union-find values read from Table 5 with layout).

**Limits.** Reported times of other systems are quoted, on other hardware; the authors say
"the comparisons are neither perfect nor always fair". One thread only.

**Takeaways for Everygraph.**
- An independent test of synthesis § 2.3 (f* = 1 − C·B/S): in vertex order a single
  thread streaming from SSD is 1.09× its RAM time (300 ÷ 275 s), because compute per byte
  is high; with Hilbert order the compute drops and the same SSD stream becomes 2.2× RAM
  (242 ÷ 110 s). **Faster compute makes the same drive the bottleneck.** This is the
  model's prediction: as C falls, f* rises. Arithmetic on their table; their machine.
- Out-of-core systems were slower than one thread reading the same SSD (GraphChi, X-Stream):
  our baseline for the streamed regime must be a strong in-RAM implementation (the #46
  ratio is against our own in-RAM kernel, which is right).
- Algorithm choice dominates: union-find is 10× label propagation from the same SSD. For
  WCC out of core, a one-pass union-find over the stream (state O(n)) beats iterated label
  propagation. Where: r2 (WCC kernel choice), #46.

**Safe claims and do-not-claim.**
- Safe: in their table, one thread reading edges from SSD ran 20 PageRank iterations on
  twitter_rv in 300 s, against 275 s from RAM.
- Do not claim: COST values for out-of-core systems on our hardware.

**Citation leads.** Naiad; Galois and Ligra as fair baselines; "Efficiency matters!"
(Anderson and Tucek); later COST studies of graph systems.

**Decision proposed.** evidence for T5's model; keep strong in-RAM baselines (#46 already
does).
