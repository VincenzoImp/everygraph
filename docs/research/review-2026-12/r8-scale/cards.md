# r8-scale: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## achermann-2020-mitosis

```yaml
title: "Mitosis: Transparently self-replicating page-tables for large-memory machines"
authors: Reto Achermann, Ashish Panwar, Abhishek Bhattacharjee, Timothy Roscoe, Jayneel Gandhi
year: 2020
venue: ASPLOS 2020 (read as arXiv 1910.05398)
doi: 10.1145/3373376.3378468
arxiv: 1910.05398
record: arXiv:1910.05398
fulltext: https://arxiv.org/abs/1910.05398
local: /home/tux/graphlab/papers/r8-scale/2020-achermann-mitosis.pdf sha256:e82e5c5931f79b1a63824d693b389bdcefff0bde6cc397fb30598a064fde834f
code: https://zenodo.org/records/3558908 (Linux patch artifact)
read: partial
read_parts: [abstract, §1–2 (page-table placement analysis, Table 1 workloads incl. Graph500 and PageRank), §6 results summary (1.34×, 3.24×), 2 MB page remarks]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** On multi-socket machines with large memory, page tables live on
one socket, so TLB misses pay remote page-table walks.

**How it works.** A Linux kernel extension that replicates and migrates page tables per
socket, transparently to applications.

**Results.** Up to 1.34× on multi-socket workloads (Graph500, PageRank among them) and up
to 3.24× when a process is migrated across sockets (abstract, §6). With 2 MB pages the
walk overhead is smaller but remains.

**Limits.** Needs a patched kernel; not available to a user-space engine.

**Takeaways for Everygraph.** Nothing to build. Two consequences: huge pages for state
reduce page-table walks and so also reduce this remote-walk cost; and on a server, pinning
threads to sockets and not letting the OS migrate the process matters (gill-2020-optane
found the same for page migration).

**Safe claims and do-not-claim.** Safe: the speedups as the authors' claims on their
machines.

**Decision proposed.** monitor.

## ansel-2009-dmtcp

```yaml
title: "DMTCP: Transparent checkpointing for cluster computations and the desktop"
authors: Jason Ansel, Kapil Arya, Gene Cooperman
year: 2009
venue: IPDPS 2009 (read as arXiv cs/0701037)
doi: 10.1109/IPDPS.2009.5161063
arxiv: cs/0701037
record: arXiv:cs/0701037
fulltext: https://arxiv.org/abs/cs/0701037
local: /home/tux/graphlab/papers/r8-scale/2009-ansel-dmtcp.pdf sha256:f8f1e62f3b738ca265d23d0ffbeb29d603e584372cc62aa5b4630cc6bebe0c67
read: abstract
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Checkpoint and restart unmodified processes (and groups of
processes) from user space.

**Takeaways for Everygraph.** The alternative to application checkpoints: image the
process. For us it costs the whole resident memory per checkpoint (tens of GB), does not
survive a binary upgrade, and cannot be verified against the input as m9-18 asks
("invalidated by any change of input, options or version"). Application-level snapshots
of per-node state are smaller and verifiable. Reject for the product; a user may still
use DMTCP or CRIU on their own.

**Decision proposed.** reject (application-level checkpoints instead).

## backstrom-2012-fourdegrees

```yaml
title: "Four degrees of separation"
authors: Lars Backstrom, Paolo Boldi, Marco Rosa, Johan Ugander, Sebastiano Vigna
year: 2012
venue: ACM WebSci 2012 (read as arXiv 1111.4570)
doi: 10.1145/2380718.2380723
arxiv: 1111.4570
record: crossref:10.1145/2380718.2380723
fulltext: https://arxiv.org/abs/1111.4570
local: /home/tux/graphlab/papers/r8-scale/2012-backstrom-fourdegrees.pdf sha256:d6580859cf0a6130b247337e52e6c66f596149674d5cbfbb6758aab258b7187d
read: partial
read_parts: [abstract, §1, §4 (HyperANF, machine, compression, running), §5 results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** The distance distribution of the whole 2011 Facebook graph
(about 721 M users, 69 B friendship links) with HyperANF (HyperLogLog counters).

**Results, with their conditions.** One 24-core machine with 72 GiB of RAM and 1 TiB of
disk (§4). The graph was compressed with WebGraph to 345 GB at 20 bits per arc (before
LLP reordering), accessed by memory mapping; counters stayed in RAM (about 27 GiB with 32
registers). One HyperANF run on the LLP-compressed graph took about 13.5 hours.

**Limits.** Approximate (HyperLogLog); 2011 hardware; one graph.

**Takeaways for Everygraph.** A 69 B-edge graph was analysed in the semi-external regime
on a machine close to ours (72 GiB, 24 cores), by mapping a compressed graph and keeping
O(n) counters in RAM. That is our design. It supports the claim that m9-14's host graph
and even page-graph analyses are a semi-external problem first, and that compression plus
locality-preserving order (LLP) carry the load. Where: m9-14 feasibility.

**Safe claims and do-not-claim.** Safe: "a 69 B-edge graph's distance distribution was
computed on one 24-core, 72 GiB machine with the graph memory-mapped (Backstrom et al.
2012, §4)". Do not claim exact distances.

**Citation leads.** HyperANF/HyperBall (r2-kernels); LLP (r5-storage).

**Decision proposed.** adopt (as evidence that semi-external scales to 10^10–10^11 edges
on one workstation-class machine).

## beamer-2015-locality

```yaml
title: "Locality exists in graph processing: Workload characterization on an Ivy Bridge server"
authors: Scott Beamer, Krste Asanović, David Patterson
year: 2015
venue: IISWC 2015, pp. 56–65
doi: 10.1109/IISWC.2015.12
record: crossref:10.1109/iiswc.2015.12
fulltext: https://people.eecs.berkeley.edu/~krste/papers/beamer-iiswc2015.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2015-beamer-locality.pdf sha256:73bae3a345ae81f1ecb230fc336174b3943f04b0fe5e44f1ff4ba1865bf8c6c3
read: full
read_parts: [abstract, §I–VIII, Figs. 1–15; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** What bounds optimized graph codes (GAP, Galois, Ligra) on a
2-socket Ivy Bridge server, measured with hardware counters.

**Results, with their conditions.** Insights (§1): memory bandwidth is **not** fully used;
graph codes have a moderately high LLC hit rate; the reorder buffer fills before the next
LLC-missing loads issue, which limits memory-level parallelism; two threads per core
capture most of the multithreading gain. Remote and interleaved placements lower the
achievable bandwidth (NUMA paragraph, pointer-chase benchmark).
- Machine: 2 × E5-2667 v2 (8 cores, 2-way SMT each); local latency 86 ns, remote
  ≈ 184 ns (§IV).
- *NUMA penalty is moderate.* One socket's 8 cores running from interleaved memory: median
  1.16× slower than local memory, one third of the all-remote loss (Fig. 12). The authors
  conclude that explicit NUMA work has limited room on low-diameter graphs that are hard
  to partition (§V).
- *Page size and TLB.* In the random pointer chase, 2 MB pages with a 16 GB array lost
  much of the bandwidth to TLB refills (32 2 MB entries); 1 GB pages restored it (Fig. 3).
  TLB misses hurt only when a moderate memory bandwidth is in use (§VIII).
- SMT: a second thread per core usually helps, mostly < 1.5× (Fig. 13).

**Limits.** One 2015 Intel machine; no compression.

**Takeaways for Everygraph.** (a) On a 2-socket server, interleave costs a median 1.16×
against an ideal local placement: the upper bound on what NUMA placement can win for
these kernels on that machine. (b) For state arrays of many GB, 2 MB pages may not be
enough for random access; 1 GB pages are the next step (Trident, frontier).
*Memory bandwidth is not the roofline of a random-access
kernel; memory-level parallelism is.* For m9-13's report ("memory bandwidth reported"),
measure achieved bandwidth and compare with a pointer-chase MLP ceiling, not only with
STREAM. Our compressed lists add instructions per miss, which this card predicts lowers
MLP; propagation blocking (r2-kernels) raises it. Test: perf counters (LLC misses,
bandwidth) on orkut PageRank, 1–32 threads, on this machine (cheap, needs perf access).

**Safe claims and do-not-claim.** Safe: the four insights as the authors' findings on that
machine. Do not generalize to AMD or to compressed formats.

**Citation leads.** GAP benchmark (r2-kernels), propagation blocking (r2-kernels card
beamer-2017-propagation), Ainsworth–Jones graph prefetching.

**Decision proposed.** adopt (as the measurement method for m9-13).

## boldi-2020-swhgraph

```yaml
title: "Ultra-large-scale repository analysis via graph compression"
authors: Paolo Boldi, Antoine Pietri, Sebastiano Vigna, Stefano Zacchiroli
year: 2020
venue: SANER 2020, pp. 184–194
doi: 10.1109/SANER48275.2020.9054827
record: crossref:10.1109/saner48275.2020.9054827
fulltext: https://upsilon.cc/~zack/research/publications/saner-2020-swh-graph.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2020-boldi-swhgraph.pdf sha256:9142fd2f43ea09481f47de9a4eab690dec513b8f3d085d7c22789f72d530e83d
code: https://gitlab.softwareheritage.org/swh/devel/swh-graph (not cloned; docs behind an anti-bot wall)
read: full
read_parts: [§I–VII, Table I (corpus as a graph), compression pipeline (MPH, BFS order, permute, transpose), timing and lookup results]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Load the whole Software Heritage archive graph (a Merkle DAG of
origins, snapshots, releases, revisions, directories and contents) on one commodity
machine, for traversals and analyses.

**How it works.** WebGraph BV compression. Pipeline: minimal perfect hash of the node
labels (SWHIDs) to 0..N−1; a first BV graph; a BFS order from origins; permutation;
transposed graph. Node types kept in a 3-bit-per-node array. Metadata stays on disk.

**Results, with their conditions.** 2018 snapshot: about 12 B nodes (Table I: 5.5 B
contents, 4.9 B directories, 1.1 B revisions, 88 M origins …). The compressed forward
graph loads in about 94 GiB of RAM at 4.9 bits per arc (§I). A full single-thread visit
takes less than 2 hours (almost 2 M nodes/s); successor lookup costs about 80 ns per arc.

**Limits.** A 2018 snapshot; the archive has grown about 3× in nodes since (see
swh-2024-graph). BV decode is slow sequentially (our D5 measured 5–22× slower than our
codec on decode).

**Takeaways for Everygraph.**
1. *Software Heritage is the real graph above 2^32 nodes for m9-07.* It is a DAG with 6
   node kinds and a very skewed structure; WCC and PageRank on it are meaningful
   workloads. Getting it means downloading BV files and converting through the optional
   webgraph-rs feature (D5). Disk: hundreds of GiB compressed (2024 export, below).
   Where: m9-07 acceptance graph choice. Cost: download time and conversion; no licence
   cost (check the dataset terms before use).
2. *Their RAM target is our semi-external target.* ~100 GiB for 25 B nodes and 350 B arcs
   both directions (Di Cosmo and Zacchiroli 2023) means the O(n) state, not the arcs,
   dominates: 39 B nodes × 4 B = 156 GB for one u32 array (arithmetic). Above 2^32 nodes
   with u64 state, PageRank f64 needs about 39 B × 32 B ≈ 1.25 TB (arithmetic): fully
   external or a 2 TB server.

**Safe claims and do-not-claim.** Safe: "the 2018 Software Heritage graph, about 12 B
nodes, loaded in about 94 GiB at 4.9 bits/arc (Boldi et al. 2020, §I)". Do not claim
current sizes from this paper.

**Citation leads.** Pietri et al. MSR 2019/2020 (dataset); Di Cosmo and Zacchiroli 2023
(ecosystem chapter); swh-graph documentation; webgraph-rs (Fontana et al. 2024, r5-storage
card webgraph-rs-2026).

**Decision proposed.** adopt (Software Heritage as the m9-07 real graph candidate, beside a
seeded synthetic graph).

## chakrabarti-2004-rmat

```yaml
title: "R-MAT: A recursive model for graph mining"
authors: Deepayan Chakrabarti, Yiping Zhan, Christos Faloutsos
year: 2004
venue: SIAM SDM 2004, pp. 442–446
doi: 10.1137/1.9781611972740.43
record: crossref:10.1137/1.9781611972740.43
fulltext: https://www.cs.cmu.edu/~christos/PUBLICATIONS/siam04.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2004-chakrabarti-rmat.pdf sha256:498fd9adecb394655716bf122181fdafaccc60006966de07c686c2840722da39
read: partial
read_parts: [§1–3 (model and parameters), §4 results skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [graph500-2026-spec, funke-2019-kagen]
```

**Problem and contract.** A small-parameter generator for graphs with power-law-like
degrees and community-like structure.

**How it works.** Each edge picks a cell of the adjacency matrix by recursive descent into
quadrants with probabilities (a, b, c, d), with optional noise per level. Edges are
independent, so generation is trivially parallel and streamable.

**Results.** Fits degree distributions and some spectral properties of the tested real
graphs (§4, not re-checked).

**Limits.** Many isolated vertices and duplicate edges at large scales; tiny diameter;
no locality. gill-2020-optane shows such graphs mislead on algorithms that depend on
diameter.

**Takeaways for Everygraph.** RMAT/Kronecker (Graph500 parameters) is the right generator
for an id-width test above 2^32 (cheap, seeded, streamable), not for performance claims
on web graphs. Duplicates and isolated vertices exercise our ingest's collapse and dense
renumbering at scale.

**Safe claims and do-not-claim.** Safe: the model's definition. Do not claim RMAT results
generalize to web crawls.

**Citation leads.** Leskovec et al. 2010 (Kronecker); Graph500; Seshadhri et al. "An
in-depth analysis of stochastic Kronecker graphs" (JACM 2013) on their flaws.

**Decision proposed.** adopt (for the id-width test only).

## chen-2002-iopagerank

```yaml
title: "I/O-efficient techniques for computing PageRank"
authors: Yen-Yu Chen, Qingqing Gan, Torsten Suel
year: 2002
venue: CIKM 2002, pp. 549–557
doi: 10.1145/584792.584882
record: crossref:10.1145/584792.584882
fulltext: https://research.engineering.nyu.edu/~suel/papers/pagerank.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2002-chen-iopagerank.pdf sha256:ec6ce2a3506fffb45fb8c165ee8c7829d17549c3f2492b8ed17596faf1418920
code: none
read: full
read_parts: [§1–7, Figs. 1–6, Tables 6.1–6.2, cost formulas of §5.1–5.4]
retrieved: 2026-11-30
area: r8-scale
cites: [haveliwala-1999-pagerank, Chiang et al. 1995 (no card)]
cited_by: []
```

**Problem and contract.** PageRank when the rank vector does not fit in RAM: the fully
external regime. f32 ranks, a fixed number of power iterations, single disk, one thread.
The paper compares four schemes by bytes moved per iteration and by time.

**How it works.** Notation: |V| = bytes of one rank vector, |L| = bytes of the link file,
M = memory, d = number of blocks.
- *Naive* (semi-external): destination vector in RAM, scan source vector and links.
  Cost per iteration `2|V| + |L|` (§5.1).
- *Haveliwala's algorithm* (block nested loop): the destination vector is cut into
  d = |V|/M blocks. The links are pre-split into d files `L_i` (links into block i, sorted
  by source). For each block, scan the whole source vector and `L_i`. Cost
  `(d+1)|V| + (1+ε)|L|`, ε ≈ 0.1 for moderate d (§5.2). **This is the 2-D scheme of the
  m9-07 design note.** The source vector is read d times, so the cost grows with
  |V|²/M.
- *Sort-Merge* (Chiang et al. time-forward routing): each link emits an 8-byte packet
  (destination, value); packets are sorted by destination, combined, merged. Cost
  `2|V| + |L| + 2|P|` (§5.3). Packets are combined in RAM before they are written.
- *Split-Accumulate*: the source vector is cut into d blocks that fit in RAM. `L_i` holds
  the links out of block i, sorted by destination; one record per (destination, group of
  sources in block i). Phase i reads packet file `P_i`, adds it into block i, divides by
  out-degree, then reads `L_i` and writes one combined packet per destination into the
  output bucket of that destination's block (§5.4). Cost `≈ (1+ε')|L| + 2|P|`.
  Combining is free: packets from one `L_i` are written in destination order.

**Results, with their conditions.** Sun Blade 100, 500 MHz UltraSparc IIe, one 7200 rpm
disk, C++, all I/O ≥ 512 KB (§6.1). Real graph: 44.8 M nodes, 652.9 M links (a pruned
2001 crawl); scaled copies of 2× and 4×. Memory 32 MB to 1 GB.
- Table 6.2 (MB): |V| = 180, |L| = 2,878. Haveliwala's `L_i` total 2,966–3,241 and
  Split-Accumulate's `L_i` 2,816–2,902 for d = 1–6. Split-Accumulate's packet files
  `P_i` total 340–423, that is **|P| ≈ 1.9–2.4 |V| and 12–15% of its link files**, because
  combining works on a crawl with link locality. Sort-Merge's packets: 433–510.
- Fig. 4: Naive is best when the vector fits. Split-Accumulate beats Haveliwala's when
  memory is much smaller than the data, and is comparable otherwise. Sort-Merge is the
  slowest: its internal sort of uncombined packets is the bottleneck (16 MB/s radix sort).
- Fig. 5: at 256 MB, the advantage of Split-Accumulate grows with the data size (2× and
  4× scaled graphs).
- §7 (authors): "techniques designed for massive amounts of data are not always a good
  choice for the more common case where the data size is only slightly larger than
  memory".

**Limits.** 2002 hardware (disk, one core); a single crawl and synthetic copies of it;
times read from figures; no thread scaling; f32 only; no determinism discussion. The
scaled graphs keep locality by construction, which favours combining.

**Takeaways for Everygraph.**
1. *The m9-07 design note picks Haveliwala's scheme and compares it with an uncombined
   spill.* The fair alternative is Split-Accumulate with combining. Per iteration the 2-D
   scheme re-reads `d·n·w` bytes of state (w = state bytes per node); Split-Accumulate
   writes and reads `2·|P|` with |P| ≤ min(m, d·n) packets. On a crawl with locality |P|
   was about 2|V|. Where: the m9-07 design note (rewrite the comparison). Cost: none now.
   Test: count, on Friendster and on a web graph (uk-2007 or the WDC host graph), the
   number of distinct (source block, destination) pairs for d = 2, 4, 8, 16. That is a
   one-pass count over the in-lists, minutes of one core.
2. *Split-Accumulate can be deterministic.* Within an iteration, packets for a destination
   arrive in ascending source-block order, and inside a block in ascending source order.
   So the order of terms equals the in-RAM pull order. Bit-identity with our 4-lane pull
   needs each packet to carry the 4 lane partials of its range of list positions (4× the
   value bytes). The 2-D scheme needs the same 4 lane accumulators per destination in
   RAM, which makes its d four times larger. Neither cost is in the design note.
3. *The regime is rarely needed.* The authors' own conclusion matches ours: with large
   RAM, the semi-external form wins.

**Safe claims and do-not-claim.** Safe: "on a 2001 crawl, combined update packets were
about 2× the rank vector and 12–15% of the link files (Chen et al. 2002, Table 6.2)";
"block nested-loop PageRank re-reads the source vector once per destination block".
Do not claim: any time ratio for modern NVMe or many cores; that Split-Accumulate always
wins (it did not when memory was close to the data size).

**Citation leads.** Haveliwala 1999 (Stanford TR 1999-31); Chiang et al. SODA 1995;
the authors' TR-CIS-2002-03; citers on out-of-core PageRank (e.g. GraFBoost 2018 uses the
same sort-reduce idea in hardware).

**Decision proposed.** adopt (as the cost model of the fully external regime in the m9-07
design note); the regime itself stays deferred.

## chi-2016-nxgraph

```yaml
title: "NXgraph: An efficient graph processing system on a single machine"
authors: Yuze Chi, Guohao Dai, Yu Wang, Guangyu Sun, Guoliang Li, Huazhong Yang
year: 2016
venue: ICDE 2016, pp. 409–420
doi: 10.1109/ICDE.2016.7498258
arxiv: 1510.06916
record: arXiv:1510.06916
fulltext: https://arxiv.org/abs/1510.06916
local: /home/tux/graphlab/papers/r8-scale/2016-chi-nxgraph.pdf sha256:a44e202c1e7c24c64d2b884bf1ae5a74b491634491449c3ce8bd15604d3e532a
code: none checked
read: full
read_parts: [abstract, §I–VI, Tables I–VI, Figs. 1–12, Alg. 1–7; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Synchronous vertex programs (PageRank, BFS, WCC, SCC) on one
machine when the graph, and possibly the vertex attributes, exceed memory.

**How it works.** *Destination-Sorted Sub-Shards (DSSS)*: vertices are cut into P
intervals; edges into P² sub-shards by (source interval, destination interval); inside a
sub-shard edges are sorted by destination (§II). Three update strategies, chosen by the
memory budget B_M (§III-B):
- *SPU* (all attributes fit, two copies "ping-pong"): read per iteration
  `m·B_e + 2n·B_a − B_M`, zero when everything fits.
- *DPU* (nothing fits): a per-sub-shard *hub* holds, for each destination of the
  sub-shard, the combined increment from its source interval. ToHub phase by rows, then
  FromHub phase by columns. Read `m·(B_e + (B_a+B_v)/d) + n·B_a`, write
  `m·(B_a+B_v)/d + n·B_a`, where d is the average in-degree of destinations inside a
  sub-shard (10–20 on Yahoo-web). The cost does not depend on P or on B_M.
- *MPU*: Q of the P intervals stay in memory. Sub-shards with both ends resident use SPU;
  only the (P−Q)² sub-shards whose both ends are on disk go through hubs (Alg. 7).

*TurboGraph-like 2-D update* (§III-C; this is the block nested-loop form of m9-07):
load as many source and destination intervals as fit, then replace them. With Q = 0 and
the best P = 2nB_a/B_M, I/O per iteration is `m·B_e + 2(n·B_a)²/B_M + n·B_a`: the state
term grows as 1/B_M. MPU with Q = B_M·P/(2nB_a) moves
`m·B_e + 2m(1 − B_M/2nB_a)²(B_a+B_v)/d + 2(1 − B_M/2nB_a)·n·B_a` (§III-C, Table II).

**Results, with their conditions.**
- *MPU against the 2-D form is an I/O model, not a measurement.* Fig. 6 plots the ratio
  of the two formulas on Yahoo-web (n = 7.2·10^8, m = 6.63·10^9) with d = 15, B_v = 4,
  B_a = 8, B_e ≈ 4, for B_M from 0 to 2nB_a: MPU moves fewer bytes at every budget
  (§III-C). d = 10–20 is "from experimental results" on Yahoo-web, with no table.
- *No run had state larger than memory.* All runs: i7 6-core, 12 threads, 16 GB unless
  stated, two SATA SSDs in RAID-0, PageRank 10 iterations (§IV-A). Yahoo-web state
  (2 × 720 M × 8 B ≈ 11.5 GB) fits the 16 GB budget, so SPU ran. The only DPU numbers are
  the forced SPU-vs-DPU runs of Fig. 8: DPU 2–3× slower. MPU itself is never measured.
- Destination-sorted sub-shards with fine-grained parallelism beat source-sorted and
  unsorted layouts on all three graphs (Table IV, up to 3.5×). P = 12–48 intervals were
  good (Fig. 7).
- Twitter PageRank 2.05 s per iteration (8 threads, 16 GB, SSD, Table VI) against numbers
  cited from other papers on other machines (Tables V–VI): not like for like.
- TurboGraph beat NXgraph on WCC of Yahoo-web: NXgraph cannot open the millions of
  sub-shard files that small intervals need (§IV-D, Fig. 12).
- The OS page cache was not disabled; the authors say budgets below physical memory are
  not controlled (§IV-A).

**Limits.** Hub size depends on in-sub-shard degree, which falls as P grows. The fully
external claims (DPU, MPU, Fig. 6) rest on the I/O model and an assumed d; no run had state
larger than memory. One file per sub-shard limits P. Determinism is not discussed; the
FromHub phase reads hubs by column in source-interval order (Alg. 6–7), so a sequential
accumulation per destination has a fixed order.

**Takeaways for Everygraph.**
0. *The m9-07 comparison must use combined spill, not raw spill.* Against the 2-D form,
   the hub spill costs about `2m(B_a+B_v)/d` per iteration, not `2m(B_a+B_v)`. With
   d = 10–20 this model favours MPU at every budget below the state size. This
   contradicts our checkpoint-1 reading of the m9-07 note (synthesis § 2) and makes the
   pair count of experiment E3 the deciding number. Test: E3 on Friendster and
   twitter-2010 gives d per block count directly.
1. *MPU is the partial-residency form the owner asks for.* Keep as many state intervals
   resident as the budget allows; only the cross pairs of non-resident intervals pay the
   spill. Bytes moved fall smoothly as the budget grows, with no step at "state fits".
   Where: the m9-07 design note and r11-architecture's planner note (smooth use of the
   budget). Conditions: only when the O(n) state exceeds the budget. Cost: a derived
   grid artifact (P² sub-shards) plus hubs. Test: arithmetic of DPU and MPU bytes on
   Friendster and the WDC host graph from the pair counts.
2. *The hub is the combined packet of Split-Accumulate* (chen-2002-iopagerank), and the
   FromHub phase visits source intervals in order, so the term order per destination can
   be the in-RAM order (with lane partials, see that card).

**Safe claims and do-not-claim.** Safe: "NXgraph's I/O model favours combined hub spill with partial residency over the 2-D replacement form at every budget below the state size, for d = 15 (§III-C, Fig. 6)". Do not claim that this was measured. Also safe: "NXgraph's MPU spills only the sub-shards whose
source and destination intervals are both on disk (Chi et al. 2016, §III-B3)". Do not
claim its speed figures for our hardware or codec.

**Citation leads.** GraphChi, VENUS, GridGraph (r1-ooc); later grid systems (Lumos,
Seraph); FPGA follow-ups by the same group (ForeGraph, FPGP).

**Decision proposed.** adopt (the MPU idea as the shape of any fully external regime);
build nothing now.

## daly-2006-checkpoint

```yaml
title: "A higher order estimate of the optimum checkpoint interval for restart dumps"
authors: John T. Daly
year: 2006
venue: Future Generation Computer Systems 22(3):303–312, 2006
doi: 10.1016/j.future.2004.11.016
record: crossref:10.1016/j.future.2004.11.016
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r8-scale/2006-daly-checkpoint.pdf sha256:cf899464c64bd8c0d556b0e1c654860ada91650d10d154931f16fbbc82369320
read: full
read_parts: [§1–§6, Eqs. 1–38, Tables 1–2, Figs. 1–5]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** The compute time τ between checkpoints that minimizes the
expected wall-clock time of a long run, with checkpoint time δ, restart time R and mean
time to interrupt M. Interrupts are Poisson (exponential). With no failures during
checkpoints and restarts, equal intervals are optimal (Ling et al., cited in §2.3), so
one τ is sought.

**How it works.**
- First-order model (§2): wall time = solve + dump + rework + restart, with rework half
  a segment and τ + δ ≪ M. Minimizing gives τ = √(2δ(M + R)); Young's 1974 rule is the
  case R = 0.
- Full model (§3–4): the expected point of failure inside a segment (not one half),
  failures during restart, and several failures per segment. It reduces to
  T_w(τ) = M·e^{R/M}·(e^{(τ+δ)/M} − 1)·T_s/τ (Eq. 20). The optimum has an exact solution
  through the Lambert W function (Eq. 25), and **R drops out**: restart time does not
  change the best interval.
- A perturbation series gives an easy formula (Eq. 37):
  τ = √(2δM)·[1 + ⅓·√(δ/(2M)) + (1/9)·(δ/(2M))] − δ for δ < 2M, else τ = M.

**Results, with their conditions.**
- Eq. 37 keeps the error in total wall time under 0.2% of the exact optimum (Table 2:
  0.16% for three terms).
- The plain rule τ = √(2δM) − δ (for δ < M/2, else M; Eq. 38) has under 5% error in
  wall time even in the worst case δ = M/2 (§6, Table 2: 4.4%).
- Against a simulation of 10,000 runs per case (T_s = 500 h, R = 10 min, δ = 5 min): the
  first-order model is good at M = 24 h (τ = 117 min), starts to fail at M = 6 h
  (τ = 57 min), and fails at M = 15 min, where Eq. 37 still matches (τ = 9.1 min;
  Figs. 3–5).

**Limits.** Poisson interrupts with a known mean; δ and R constant; a single failure
kind. A laptop's interrupts are not Poisson: sleep loses no work; a kill or a budget
change does.

**Takeaways for Everygraph.**
- The interval rule stands, now from the primary source: τ ≈ √(2δM) − δ, and the
  higher-order terms are not needed while δ ≪ M (error under 5% even at δ = M/2). For
  δ = 5 s (one state vector on NVMe) and M = 24 h: √(2·5·86,400) − 5 ≈ 925 s, about
  15 minutes (arithmetic; δ and M are assumed values).
- Restart time does not belong in the formula (the full model removes it). So the time
  to reopen the `.eg` file and remap does not change how often to snapshot.
- Because M is a guess on a desktop, a fixed default (about 15 minutes of compute) plus
  "always at the end of a phase" is enough; there is no case for measuring M.
- Where: m9-18 (interval rule), m2-13. Cost: none. Test: the resume test already
  planned.

**Safe claims and do-not-claim.** Safe: "Under Poisson interrupts, √(2δM) − δ is within
5% of the optimal wall time for δ ≤ M/2, and restart time does not change the optimum
(Daly 2006, §6)." Do not claim the formula models a desktop's interrupts.

**Citation leads.** Young 1974 (missing, ACM); Daly 2003 (ICCS, the first-order model);
Ling et al. 2001 (equal intervals optimal); Vaidya 1997 (checkpoint latency).

**Decision proposed.** adopt (as the interval rule).

## dhulipala-2018-gbbs

```yaml
title: "Theoretically efficient parallel graph algorithms can be fast and scalable"
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2018
venue: SPAA 2018; journal version ACM TOPC 8(1), 2021 (read as arXiv 1805.05208v4)
doi: 10.1145/3210377.3210414
arxiv: 1805.05208
record: arXiv:1805.05208
fulltext: https://arxiv.org/abs/1805.05208v4
local: /home/tux/graphlab/papers/kernels/2018-dhulipala-gbbs.pdf sha256:5c3d105f85bf8ce9d1b574455aa7034b7636aa8cfe542610a3fc35e7fe7cb8ea
code: https://github.com/ParAlg/gbbs (clone at /home/tux/graphlab/scratch/competitors/gbbs)
read: partial
read_parts: [abstract, §1 (Table 1, Hyperlink2012 results), §5 experimental setup, compression paragraph of §1, graph table; kernels themselves are r2-kernels' scope]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [gill-2020-optane, dhulipala-2020-sage]
```

**Problem and contract.** Whether work-efficient, low-depth parallel algorithms process
the largest public graph (Hyperlink2012, 3.56 B nodes, 225.8 B symmetrized edges) on one
shared-memory machine. This card covers only the scale evidence; r2-kernels covers the
algorithms.

**How it works (scale parts).** Ligra+ parallel-byte compression extended so that map,
filter, pack and intersection work on compressed lists. The symmetrized Hyperlink2012
graph takes 330 GB compressed, "less than 1.5 bytes per edge", against over 900 GB
uncompressed edges (§1). Cilk Plus work stealing. `numactl -i all` interleaves every
allocation across the 4 sockets (§5).

**Results, with their conditions.** 72-core Dell R930, 4 × 18-core Xeon E7-8867 v4, 144
hyper-threads, 1 TB RAM (§5). Table 1, symmetrized Hyperlink2012, seconds on 72 cores
with hyper-threading: BFS 8.44, connectivity 25.0, spanning forest 35.8, SCC (directed)
185, PageRank iteration 13.1, triangle counting 1,168; self-relative speedups 43–74.
Connectivity in 25 s against 341 s on a 1,000-node cluster (Stergiou et al.).

**Limits.** One machine, warm graph in RAM; the 1 TB machine is far from our 61 GB host.
Not deterministic in general (randomized algorithms). Compression ratio is for one graph.

**Takeaways for Everygraph.**
1. *The in-RAM regime at web scale needs ~1.5 B/edge and interleaved memory on 4 sockets.*
   Our codec's bits per edge on web graphs is not measured (DESIGN D4 says "not validated:
   web graphs"). At 1.5 B/edge WDC page graph's 128.7 B directed arcs plus 128.7 B in-arcs
   would be ~386 GB (arithmetic, assumes our codec matches Ligra+ bytes). Where: m9-13,
   m9-14 feasibility. Test: encode the WDC host graph (2.0 B arcs) and uk-2007 with our
   codec and report bits per edge.
2. *Interleave-all is the simple baseline that GBBS used to scale to 72 cores.* Any
   NUMA-aware scheme must beat it in an A/B.
3. The sota-review "never compare" list stays: our times are not comparable with these.

**Safe claims and do-not-claim.** Safe: "GBBS ran one PageRank iteration on the
symmetrized Hyperlink2012 graph in 13.1 s on a 72-core, 1 TB machine (Table 1)". Do not
claim we would match this on any machine.

**Citation leads.** Ligra+ (r5-storage), Julienne, Sage (dhulipala-2020-sage),
ParlayLib, Stergiou et al. (Hyperlink connectivity), Slota et al. (supercomputer
k-core).

**Decision proposed.** adopt (as the reference for single-machine scale; nothing to build).

## dhulipala-2020-sage

```yaml
title: "Sage: Parallel semi-asymmetric graph algorithms for NVRAMs"
authors: Laxman Dhulipala, Charles McGuffey, Hongbo Kang, Yan Gu, Guy E. Blelloch, Phillip B. Gibbons, Julian Shun
year: 2020
venue: PVLDB 13(9):1598–1613, 2020 (read as arXiv 1910.12310)
doi: 10.14778/3397230.3397251
arxiv: 1910.12310
record: arXiv:1910.12310
fulltext: https://arxiv.org/abs/1910.12310
local: /home/tux/graphlab/papers/r8-scale/2020-dhulipala-sage.pdf sha256:8b25a76c16bcb8551bd2ce6b7c360900094787a55e3064af6de9df9c7a3a394b
code: https://github.com/ParAlg/gbbs/tree/master/sage
read: partial
read_parts: [abstract, §1, §3 PSAM model summary, §5.1–5.2 (graph layout in NVRAM, per-socket copies), §5 results text (1.17×, 1.87×, comparisons with Galois)]
retrieved: 2026-11-30
area: r8-scale
cites: [dhulipala-2018-gbbs]
cited_by: []
```

**Problem and contract.** Graph algorithms where the graph sits read-only in a large,
slower memory (Optane NVRAM, writes ~4× costlier than reads) and mutable memory is O(n)
words in DRAM: the Parallel Semi-Asymmetric Model (PSAM). The same contract as
Everygraph's semi-external regime, with a byte-addressable slow tier instead of an SSD.

**How it works.** Algorithms rewritten so all mutable state is per vertex (graph filters
instead of edge deletion, for example). The graph is never written. Because the graph is
read-only, **one copy is stored on each socket** and threads read the local copy (§5.2).

**Results, with their conditions.** 48-core 2-socket Cascade Lake with Optane (§5).
- §5.2 micro-benchmark (degree count over ClueWeb in CSR on NVRAM): one socket 7.1 s;
  both sockets reading one socket's copy with `numactl -i all` 26.7 s (3.7× worse);
  per-socket copies 4.3 s, 6.2× faster than cross-socket reads.
- Sage in DRAM is 1.17× faster than GBBS (§1); on NVRAM 1.87× faster on average than
  GBBS in Memory Mode across 18 problems; 1.04–3.08× faster than Galois's reported times.
- Hyperlink2012 (3.56 B nodes, 225.8 B edges) runs although it does not fit in DRAM.

**Limits.** The 6.2× replication gain is on Optane, whose 256-byte internal granularity
the authors suspect; on DRAM the gain of replication is not measured here. Optane is
discontinued.

**Takeaways for Everygraph.**
1. *A read-only graph can be replicated per NUMA node.* Our `.eg` file is read-only and
   memory-mapped; the page cache holds one copy, placed where pages are first faulted. On
   a 2–8 socket server, per-socket copies (anonymous, or a per-node mapping with `mbind`)
   trade memory for local reads. Where: m9-13 NUMA scope, as an option the planner
   chooses only when the budget holds k copies. Test: PageRank pull with one mapped copy
   vs one copy per socket on a 2-socket DRAM server.
2. *The semi-asymmetric model is our semi-external contract under another name*, and it
   scaled to 3.56 B nodes. The O(n) state is the limit: at 3.56 B nodes and 32 B/node
   (PageRank f64) it is ~114 GB (arithmetic).

**Safe claims and do-not-claim.** Safe: "with the graph on NVRAM, per-socket copies were
6.2× faster than cross-socket reads in Sage's micro-benchmark (Dhulipala et al. 2020,
§5.2)". Do not claim a DRAM gain of that size.

**Citation leads.** Gill et al. 2020; Izraelevitz et al. (Optane characterization);
semi-external and semi-streaming models (Abello et al., Feigenbaum et al.).

**Decision proposed.** experiment (per-socket replication of the mapped graph, on a rented
server, inside m9-13).

## dhulipala-2024-terahac

```yaml
title: "TeraHAC: Hierarchical agglomerative clustering of trillion-edge graphs"
authors: Laxman Dhulipala, Jason Lee, Jakub Łącki, Vahab Mirrokni
year: 2024
venue: SIGMOD 2024 (PACMMOD 1(3), 2023) (read as arXiv 2308.03578)
doi: 10.1145/3617341
arxiv: 2308.03578
record: arXiv:2308.03578
fulltext: https://arxiv.org/abs/2308.03578
local: /home/tux/graphlab/papers/r8-scale/2024-dhulipala-terahac.pdf sha256:8e664e92f1167085640a8fbd9371365ed26199af8d086740add6b42a9600d326
read: partial
read_parts: [abstract, §1 (contributions, related single-machine ParHAC scale), §1.1 results summary, dataset list (ClueWeb, Hyperlink from WDC)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** (1+ε)-approximate hierarchical agglomerative clustering (average
linkage) of graphs up to trillions of edges, in few distributed rounds, with a quality
guarantee.

**How it works.** A new notion of (1+ε)-good merges that can be applied inside partitions
independently; each round partitions the graph, merges good edges locally, and contracts.

**Results (§1).** At most 17 rounds over all datasets for ε = 0.1; the residual graph
shrinks geometrically; over 100× fewer rounds than prior distributed approaches; 8.3×
faster than SCC at its best quality and 1.16× better quality; an 8-trillion-edge graph of
31 B web queries. Single-machine ParHAC [their ref. 25] scaled to "several billion
vertices and about 100 billion edges". Datasets include ClueWeb12 and the WDC hyperlink
graph.

**Limits.** Distributed (Google); average-linkage HAC, not modularity; approximate.

**Takeaways for Everygraph.** For m9-13/m9-14, the hierarchy phase at 10^10–10^11 edges
has precedents on one machine (ParHAC) and shows the shape we want: few rounds, geometric
shrinkage, so the serial tail is small. Our Leiden hierarchy's coarse levels are in-RAM
quotients (audit C20); geometric shrinkage means level ≥ 1 fits in RAM when level 0 is
streamed, if the first contraction ratio is large. Test: record the quotient size after
level 0 on Friendster and on the WDC host graph.

**Safe claims and do-not-claim.** Safe: the round counts and shrinkage as reported. Do not
claim HAC quality equals Leiden's.

**Citation leads.** ParHAC (NeurIPS 2022), SCC (Monath et al. KDD 2021), r3-communities'
hierarchy cards.

**Decision proposed.** monitor (cross-reference r3; measure our first contraction ratio).

## elyasi-2019-vpart

```yaml
title: "Large-scale graph processing on emerging storage devices"
authors: Nima Elyasi, Changho Choi, Anand Sivasubramaniam
year: 2019
venue: USENIX FAST 2019, pp. 309–316
doi: none (USENIX open access)
record: OpenAlex record "Large-scale graph processing on emerging storage devices" in /home/tux/graphlab/review-2026-12/citegraph/r8-scale-seeds.tsv (row 71); publisher page https://www.usenix.org/conference/fast19/presentation/elyasi
fulltext: https://www.usenix.org/system/files/fast19-elyasi.pdf
local: /home/tux/graphlab/papers/r8-scale/2019-elyasi-largescale.pdf sha256:71790865c3d12024ac44d1ed5731bec2a27af9a6bd857d361a88706b7bb5d9e8
code: none found
read: full
read_parts: [§1–5, Table 1 (text), Figs. 1–9]
retrieved: 2026-11-30
area: r8-scale
cites: [jun-2018-grafboost]
cited_by: []
```

**Problem and contract.** Fully external push-style vertex programs (PageRank, BFS) with
vertex and edge data on NVMe SSDs and only one partition of vertex state in RAM. Seraph
calls this system V-Part.

**How it works.**
- Destination vertices are cut into partitions that fit the RAM given to them (2 GB in the
  runs). Each partition has a *source vertex table*: a mirror of every source with an
  edge into the partition, with its value and the offset of its out-edges. A greedy pass
  assigns each destination to one partition and keeps the mirror count low (§3.1).
- Per partition: load its destination state; stream its source table in 32 MB chunks;
  read the active sources' edges on demand; push updates through per-range buffers
  (§3.2). Then write the new values to the mirrors of the other partitions, in id order,
  sequentially (Fig. 6; O(|V|) per iteration).
- No sort: the point against GraFBoost's sort-reduce, whose sort phase took about 61% of
  PageRank time on the web graph and grows with the edge factor (Figs. 1–2).

**Results, with their conditions.** 32 of 48 Xeon cores, 128 GB RAM, two Samsung NVMe SSDs
(6.4 GB/s read), the same setting as GraFBoost; graphs: WDC 2012 page graph, Twitter,
Kronecker 30–32 (§4).
- *Replication factor (mirrors per vertex) at 8 partitions:* about 4.5 on Twitter, 12%
  space overhead; 3.07 on average for the other graphs (§3.1, Fig. 4, Table 1). It grows
  sub-linearly with the partition count.
- Against GraFBoost in software: 1.8× (PageRank) and 1.6× (BFS) on average, up to 2.2×
  (PageRank, kron32); near the hardware GraFBoost for PageRank on web (Figs. 7–8).
- Mirror updates are < 15% of the time; memory work, not I/O, is often the largest part
  (Fig. 9).
- Seraph's reimplementation found V-Part 37% faster than GridGraph but 5.7% slower than
  CLIP on average (`yang-2024-seraph`, r1-ooc, §4.1).

**Limits.** A short paper: one comparison (GraFBoost), one machine, no table of absolute
times in the text. Partitioning is offline and its time is not counted. Mirrors carry the
source value, not combined destination partials.

**Takeaways for Everygraph.**
1. *A measured pair count for the m9-07 comparison.* The mirror count per vertex is the
   source-side pair count p/n of synthesis § 2: about 4.5 on Twitter and 3.07 on the
   other graphs at 8 partitions. With 4-byte values and ids, the 2-D form reads
   `8·n·4 = 32n` bytes of source state per iteration (one lane), the mirror form writes
   and reads `2·4.5·n·8 = 72n` bytes. On Twitter at d = 8 the 2-D form moves fewer bytes;
   on more local graphs (r ≈ 3) the gap narrows (48n). Arithmetic from the paper's
   factors, not a measurement of either form on our codec.
2. *A third shape between 2-D and spill:* replicate the source values per destination
   partition, written once per iteration. Its cost depends on the replication factor, which
   a derived artifact can measure at build time and the planner can use.

**Safe claims and do-not-claim.** Safe: "with 8 partitions, the source-mirror replication
factor was about 4.5 on Twitter and 3.07 on average on the other graphs (Elyasi et al.
2019, §3.1)". Do not claim its speedups for our engine.

**Citation leads.** GraFBoost (jun-2018-grafboost); Seraph (r1-ooc), which reimplemented
it; Addisie et al. IISWC 2018 (heterogeneous memory).

**Decision proposed.** experiment: compute the replication factor of our graphs in E3; it
decides between the 2-D and the replicated-source forms.

## funke-2019-kagen

```yaml
title: "Communication-free massively distributed graph generation"
authors: Daniel Funke, Sebastian Lamm, Ulrich Meyer, Manuel Penschuck, Peter Sanders, Christian Schulz, Darren Strash, Moritz von Looz
year: 2019
venue: JPDC 131 (2019); conference version IPDPS 2018 (read as arXiv 1710.07565v3)
doi: 10.1109/IPDPS.2018.00043
arxiv: 1710.07565
record: arXiv:1710.07565
fulltext: https://arxiv.org/abs/1710.07565v3
local: /home/tux/graphlab/papers/r8-scale/2018-kagen-funke.pdf sha256:ca789dfb75ce15f858bef1b472dd28712f0fcb08e8c78e8a8ef59036b5f901a3
code: https://github.com/KarlsruheGraphGeneration/KaGen (not cloned)
read: partial
read_parts: [abstract, §1, §2 preliminaries, §3 (communication-free paradigm, pseudorandomization via hashed seeds per recursion subtree and per chunk), §4 ER and R-MAT discussion]
retrieved: 2026-11-30
area: r8-scale
cites: [chakrabarti-2004-rmat]
cited_by: []
```

**Problem and contract.** Generate huge random graphs (Erdős–Rényi, geometric, Delaunay,
hyperbolic, Barabási–Albert) in parallel with no communication, so that the instance
depends only on the seed and the parameters.

**How it works.** Divide and conquer over the id space. Each recursion subtree, or each
chunk, gets its own seed computed from the global seed and the subtree or chunk id, then
hashed to initialize a PRNG (§3). Processing elements that need the same random variates
recompute them consistently. The output is independent of the processor count.

**Results.** Near-linear scaling to thousands of cores (abstract); numbers not re-checked.

**Limits.** The 2018 paper's models do not include Kronecker/R-MAT as its main subject;
the R-MAT reference is the Graph500 code. The KaGen repository adds more models (not
checked).

**Takeaways for Everygraph.** *The seeding rule we need for a > 2^32 test graph:* seed per
chunk of the id space, from (global seed, chunk id), with our counter-based RNG
(m2-27-counter-rng). Then a SCALE-33 graph can be produced in parallel, streamed straight
into ingest, and regenerated bit-identically for any thread count — no 2 TB edge list on
disk. Where: m9-07 (graph generation task) and the oracle's generators. Cost: a Kronecker
edge sampler per chunk (small). Test: generate SCALE 20 with 1 and 16 threads and compare
digests.

**Safe claims and do-not-claim.** Safe: "KaGen derives a seed per recursion subtree so the
instance does not depend on the processor count (Funke et al., §3)". Do not claim KaGen
implements Graph500 Kronecker exactly.

**Citation leads.** Sanders et al. on communication-free generation; TrillionG; the Graph500
reference generator; Penschuck et al. "Recent advances in scalable network generation"
(2020 survey).

**Decision proposed.** adopt (seed-per-chunk generation for m9-07's synthetic graph).

## gapbs-2026

```yaml
title: "GAP Benchmark Suite source: NodeID type"
authors: Scott Beamer and contributors
year: 2026
venue: software, https://github.com/sbeamer/gapbs
doi: none
record: git commit 941462c
code: https://github.com/sbeamer/gapbs @ 941462c (BSD-3-Clause)
read: code
read_parts: [src/benchmark.h l. 28–40]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**What the code does.** `typedef int32_t NodeID;` (benchmark.h l. 31), and every graph type
is a template over it. So the suite is generic in principle, but the shipped build is
signed 32-bit, with a limit of 2^31 − 1 nodes. gill-2020-optane could not run wdc12
(3.56 B nodes) with GAP for this reason (§6.1).

**Takeaways for Everygraph.** Templates over the id type keep one source and two builds.
The limit that bit GAP is the signed type; our u32 reaches 4.29 B, which covers wdc12 but
not Software Heritage or Graph500 SCALE 33.

**Decision proposed.** monitor.

## gbbs-2026

```yaml
title: "GBBS source: vertex and offset width macros"
authors: Laxman Dhulipala, Guy Blelloch, Julian Shun and contributors
year: 2026
venue: software, https://github.com/ParAlg/gbbs
doi: none
record: git commit dbd1dca
code: https://github.com/ParAlg/gbbs @ dbd1dca (MIT)
read: code
read_parts: [gbbs/macros.h l. 25–70]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [dhulipala-2018-gbbs]
```

**What the code does.** Two compile-time switches: `GBBSLONG` makes offsets (`uintT`) 64-bit
and is defined by default in this file (l. 30); `GBBSEDGELONG` makes vertex ids (`uintE`)
64-bit "if the number of vertices is more than sizeof(MAX_UINT)" (l. 54–67). Default:
u32 vertices, u64 offsets — the same choice as our ADR 0003. Ligra has the same pair
(`LONG`, `EDGELONG`, `ligra/parallel.h` l. 102–122, MIT, commit 8763202).

**Takeaways for Everygraph.** The reference parallel frameworks select id width at compile
time, by a global macro: one binary per width. Our ADR 0003 promised "a type parameter of
the core from the start" (Consequences); the code has `NodeId(u32)` (core `ids.rs:27`) and
`Source::nodes() -> u32`, `&[u32]` lists (kernels `edge_map/source.rs:66, 127, 175`). So
we are where GBBS is: u32 hard-wired, a second width means a second build or a generic
rewrite. Where: m9-07, ADR 0003 (its consequence is not met; the audit should record
it). Test: none needed; it is a code fact.

**Safe claims and do-not-claim.** Safe: the macro names and defaults at this commit. Do not
claim GBBS measured the u64 cost.

**Decision proposed.** adopt (record the ADR 0003 drift; decide in m9-07 between a generic
`NodeId` and partition-local u32 ids).

## gill-2020-optane

```yaml
title: "Single machine graph analytics on massive datasets using Intel Optane DC persistent memory"
authors: Gurbinder Gill, Roshan Dathathri, Loc Hoang, Ramesh Peri, Keshav Pingali
year: 2020
venue: PVLDB 13(8):1304–1318, 2020
doi: 10.14778/3389133.3389145
record: crossref:10.14778/3389133.3389145
fulltext: https://www.vldb.org/pvldb/vol13/p1304-gill.pdf
local: /home/tux/graphlab/papers/kernels/2020-gill-optane-galois.pdf sha256:d79b72798bdb3ded5230729ff24f5e4ebc7320d22cbc1a543299e831c28c3e5f
code: https://github.com/IntelligentSoftwareSystems/Galois (not cloned here)
read: full
read_parts: [§1–8, Tables 1–4, Figs. 3–11; the guidelines list of §8]
retrieved: 2026-11-30
area: r8-scale
cites: [dhulipala-2018-gbbs]
cited_by: [dhulipala-2020-sage]
```

**Problem and contract.** Can one large-memory machine (6 TB of Optane PMM in Memory Mode
behind 384 GB DRAM) replace a cluster for graph analytics on the largest public graphs?
Which runtime choices matter at that scale?

**How it works.** A measurement study with Galois, GAP, GraphIt and GBBS, against
D-Galois on a cluster and GridGraph on Optane in App Direct mode. Main machine: 2 × 24-core
Cascade Lake (96 threads), 384 GB DDR4, 6 TB Optane (§3). Inputs (Table 3): kron30
(1,073 M / 10.8 B), clueweb12 (978 M / 42.6 B), uk14 (788 M / 47.6 B), iso_m100, rmat32
(4,295 M / 68.7 B), wdc12 (3,563 M / 128.7 B; 1 TB in CSR binary).

**Results, with their conditions.**
- *NUMA allocation* (§4.1, Fig. 4): "local" allocation fails for allocations larger than
  one socket's memory. At t ≤ 24 threads, first-touch "blocked" puts all 320 GB on one
  socket and is 39× slower than at 48 threads on Optane; interleaved is 9× better than
  blocked there. At 48 threads blocked beats interleaved (fewer remote accesses). On DRAM
  both policies are similar.
- *NUMA page migration* (§4.2, Figs. 5–6): turning automatic migration off helps in most
  cases (up to 53% on one Optane case); it adds kernel time (TLB shootdowns) and moves
  local near-memory hits by less than 1%.
- *Page size* (§4.3): 2 MB pages always helped on large graphs; TLB misses fell 3.2×
  (clueweb12), 11.2× (uk14), 1.9× (wdc12); page-walk cycles fell 7.3×, 12.5×, 8.8×. The
  gain is larger on Optane than on DRAM. 1 GB pages were not tried (4 TLB entries).
- *Id width* (§6.1): GAP and GraphIt could not run wdc12 because they use signed 32-bit
  ids (limit 2^31 − 1). Galois was on average 3.8×, 1.9×, 1.6× faster than GraphIt, GAP
  and GBBS; Galois alone uses explicit 2 MB pages and NUMA-blocked allocation.
- *Against a cluster* (§6.3, Table 4): one Optane machine has a geomean 1.7× speedup over
  D-Galois on the minimum hosts that hold the graph (5 hosts, 20 for wdc12); PageRank is
  the exception, where the cluster's bandwidth wins.
- *Synthetic graphs mislead* (§5, §8): kron/rmat have tiny diameters; web crawls do not.

**Limits.** Optane PMM is discontinued (2022), so the absolute times have no successor
hardware; the lessons on NUMA, migration and page size carry to large DRAM machines (the
authors say so, §8, and repeat some on the 4-socket "Entropy" DRAM machine). Galois's
asynchronous algorithms are not deterministic.

**Takeaways for Everygraph.**
1. *The engine must own placement on a NUMA server* (§8 guideline). Concretely: allocate
   per-node state with explicit huge pages (our `SegVec` segments come from one page
   backend, m2-19, which already plans 2 MiB-aligned anonymous maps); choose interleave
   for random-access state and blocked (owner-socket) for partitioned scans; tell users to
   disable automatic NUMA balancing for long runs, or set `MPOL` explicitly so it does not
   migrate. Where: m9-13 and m2-19. Cost: tens of lines in the page backend, `unsafe`
   (mbind/madvise). Licence: n/a. Test: PageRank on a ≥ 1 B-node synthetic graph with
   interleave vs blocked vs default, 2 MB vs 4 KB, on a rented 2-socket machine.
2. *Ids: a signed 32-bit id limit already excludes wdc12 for two reference codes.* Our u32
   allows 4.29 B, which covers wdc12 (3.56 B), but our 2^27-node state limit (#169) does
   not. Where: #169 first, then m9-07.
3. *Use real web crawls, not only RMAT, for m9-07 and m9-13 acceptance*; RMAT is fine for
   the > 2^32 id test only.

**Safe claims and do-not-claim.** Safe: "on a 2-socket Optane machine, 2 MB pages cut TLB
misses of BFS by 1.9–11.2× on three web crawls (Gill et al. 2020, §4.3)"; "GAP and GraphIt
could not load wdc12 because of signed 32-bit ids (§6.1)". Do not claim: these gains for
DRAM-only machines without measuring; any time of ours against theirs.

**Citation leads.** D-Galois/Gluon; Peng et al. (Optane graph analytics, synthetic only);
Malicevic et al. (NVM emulation); Sage (dhulipala-2020-sage); Izraelevitz et al. Optane
characterization.

**Decision proposed.** adopt (the three runtime guidelines as m9-13 design inputs, to be
re-measured on DRAM servers).

## graph500-2026-spec

```yaml
title: "Graph 500 benchmark specification (BFS and SSSP kernels)"
authors: Graph 500 Steering Committee
year: 2026
venue: specification page https://graph500.org/?page_id=12 (read 2026-11-30); background Murphy et al., "Introducing the Graph 500", Cray User Group 2010
doi: none
record: web page
fulltext: https://graph500.org/?page_id=12
local: none
read: full
read_parts: [§ generator (Kronecker parameters, edgefactor, SCALE), problem classes table, vertex permutation, randomness, validation rules for BFS and SSSP, data widths]
retrieved: 2026-11-30
area: r8-scale
cites: [leskovec-2010-kronecker, chakrabarti-2004-rmat]
cited_by: []
```

**What it specifies.** A Kronecker generator with initiator A = 0.57, B = 0.19, C = 0.19,
D = 0.05; N = 2^SCALE vertices; M = 16·N edges. Classes: toy SCALE 26 (17 GB), mini 29
(140 GB), small 32 (1 TB), medium 36 (17 TB), large 39 (140 TB), huge 42 (1.1 PB).
Vertex labels must be randomly permuted and edges shuffled before kernel 1. Pseudorandom
generation is allowed; no fixed seed is required (the reference driver uses seed 103), so
exact results do not match across implementations. Validation: the BFS/SSSP tree has no
cycle, tree edges differ by one level (or by at most the weight), every input edge
respects the level/distance bound, the tree spans the component, parents are joined by
real edges. **At least 48 bits per vertex number.**

**Takeaways for Everygraph.**
1. *SCALE 32 is the first class whose vertex range is 2^32*; with our dense renumbering only
   non-isolated vertices get ids, so n may fall below 2^32 − 1, but the ingest refuses
   2^32 or more keys (ingest `ids/mod.rs:348`, MAX_NODES = 2^32 − 1). SCALE 33 (8.6 B
   vertices, 137 B edges, about 2.2 TB as a 16-byte edge list; arithmetic) is the clean
   synthetic test above 2^32 for m9-07. It must be generated deterministically and
   streamed, not stored as text.
2. *Validation by certificate, not by digest*, is the Graph500 way; our D14 contract gives
   identical digests instead, which is stronger, but a certificate check scales to graphs
   we cannot run twice. Where: r7-trust (certifying checkers).
3. Graph500 RMAT has tiny diameter (gill-2020-optane): not a proxy for web crawls.

**Safe claims and do-not-claim.** Safe: the parameters and classes as quoted. Do not
claim our results are Graph500-conformant (timing rules, 64 roots, and validation are not
implemented).

**Citation leads.** Murphy et al. 2010 (CUG); Graph500 reference code; KaGen
(funke-2019-kagen); TrillionG (missing).

**Decision proposed.** adopt (SCALE 33 Graph500 Kronecker, seeded, as m9-07's synthetic
acceptance graph).

## haveliwala-1999-pagerank

```yaml
title: "Efficient computation of PageRank"
authors: Taher H. Haveliwala
year: 1999
venue: Stanford University technical report 1999-31
doi: none
record: Stanford InfoLab record http://ilpubs.stanford.edu:8090/386/ (Semantic Scholar paper a4e7409748fa0c869dc876a67625c99cf111eb73, from its search page)
fulltext: http://ilpubs.stanford.edu:8090/386/1/1999-31.pdf (server error 500 on 2026-11-30)
local: none
read: secondary
read_parts: [described in chen-2002-iopagerank §5.2 with its cost formula]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [chen-2002-iopagerank]
```

**Problem and contract.** PageRank of the 24 M-page Stanford WebBase when the rank vector
does not fit in RAM.

**How it works (from Chen et al. 2002, §5.2).** The destination vector is cut into d
blocks that fit in RAM; the link file is pre-split into d files, each holding the links
into one block, sorted by source. Each iteration scans the whole source vector once per
block: cost `(d+1)|V| + (1+ε)|L|`. Block nested-loop join in database terms.

**Results.** Not read at the source (server error). Chen et al. report it is efficient
when memory is not much smaller than the data, and loses to Split-Accumulate when it is.

**Limits.** The d-fold re-read of the source vector.

**Takeaways for Everygraph.** This is the scheme the m9-07 design note proposes, under
another name. The note should cite it, and inherit its known cost (quadratic in |V|/M).

**Safe claims and do-not-claim.** Safe: the cost formula as quoted by Chen et al. Do not
quote its timings until read.

**Citation leads.** Haveliwala's thesis § 5.3 (recommended by the author's page);
Kamvar et al. BlockRank (r2-kernels has the PDF).

**Decision proposed.** monitor (read when the server answers; listed in missing.md).

## jun-2018-grafboost

```yaml
title: "GraFBoost: Using accelerated flash storage for external graph analytics"
authors: Sang-Woo Jun, Andy Wright, Sizhuo Zhang, Shuotao Xu, Arvind
year: 2018
venue: ISCA 2018, pp. 411–424
doi: 10.1109/ISCA.2018.00042
record: crossref:10.1109/ISCA.2018.00042
fulltext: https://ics.uci.edu/~swjun/papers/isca2018-camera.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2018-jun-grafboost.pdf sha256:d0c192f9f7c0522fe6b52f852febd35c8bcba4cf46654459f6e04d301343ea67
code: none found
read: full
read_parts: [§I–III, §IV (sort-reduce for vertex programs, Alg. 2–3), §V-A–C (Table I, Figs. 12–14, Table II), §VI conclusion; hardware details §IV-E skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: [chen-2002-iopagerank]
cited_by: []
```

**Problem and contract.** Vertex programs (PageRank, BFS, betweenness) when even the
vertex data does not fit in RAM. Memory use is constant, independent of the graph. Two
forms: an FPGA accelerator in front of flash (GraFBoost) and the same method in
software (GraFSoft).

**How it works.** *Sort-reduce* (§III): every edge emits an update (destination key,
value) into a log; the log is sorted by key in RAM-sized runs and reduced with the
program's associative function while it is sorted and while runs are merged. Reduction
interleaved with sorting shrinks the data before it reaches flash. The result is a
sorted (key, value) stream that is merged with the dense vertex file in one sequential
pass (Alg. 2–3). Active vertices for the next superstep come out of the same merge. It is
the Sort-Merge scheme of Chen et al. 2002 with reduction applied at every merge level.

**Results, with their conditions.**
- Software runs: 32-core 2-socket Xeon E5-2690, 128 GB DRAM, 5 PCIe SSDs with 6 GB/s
  sequential read in total (§V-C). Hardware: FPGA board with 1 GB DRAM and 1 TB flash.
- Graphs (Table I, GraFBoost's compressed binary size): twitter 41 M/1.47 B; kron28;
  kron30 1 B/17 B; kron32 4 B/32 B (128 GB); WDC 3 B/128 B (502 GB).
- Kron32 at 128 GB: FlashGraph (semi-external) does not finish because the vertex data
  does not fit; X-Stream finishes but is slower than GraFBoost (Fig. 12a).
- WDC at 128 GB: FlashGraph is often faster than GraFBoost (Fig. 12b). When vertex data
  fits, FlashGraph is 2–4× faster than GraFSoft (§I-B).
- Fig. 13b: as memory falls below the vertex data size (32 GB = 2^32 × 8 B), FlashGraph
  degrades sharply and thrashes; GraFSoft (≤ 16 GB) and GraFBoost stay flat.
- Fig. 14 / §V-C5: on twitter and WDC, reduction removed over 80% and 90% of the update
  list **before the first write to flash**; total flash writes fell by over 90%.
- Table II (PageRank on WDC): GraFSoft uses 8 GB and 1800% CPU, 0.5–4 GB/s flash.

**Limits.** Figures give normalized speeds, not absolute times, for the key comparisons.
The hardware form is a research FPGA. No code found. Kronecker graphs have no locality;
real graphs gain more from early reduction. No thread-scaling or determinism discussion.

**Takeaways for Everygraph.**
1. *The spill cost in the m9-07 design note is an upper bound that real graphs do not
   reach.* Reduction before writing removed > 90% of updates on WDC (Fig. 14). The note's
   "8 B per entry per iteration, about 29 GB on Friendster" assumes no combining. Where:
   m9-07 design note. Test: the pair count of chen-2002-iopagerank's takeaway 1.
2. *Graceful degradation.* The sort-reduce form has the flattest time-versus-memory curve
   of the systems measured (Fig. 13b), and the semi-external form is the fastest while
   the vertex data fits. This supports a planner that keeps the semi-external regime as
   the default and switches to a reducing spill only below the state size.
3. *Determinism.* Sort-reduce with a merge tree reduces in an order that depends on run
   boundaries, that is on the budget. Under D14 it needs either exact or binned
   reproducible accumulation, or lane-carrying records as in chen-2002-iopagerank.

**Safe claims and do-not-claim.** Safe: "sort-reduce kept the time of PageRank on the WDC
graph nearly flat as memory fell below the vertex data, where a semi-external system
thrashed (Jun et al. 2018, Fig. 13b)". Do not claim absolute speedups on NVMe or that a
software sort-reduce beats a semi-external engine when the state fits (it lost by 2–4×).

**Citation leads.** BlueDBM; FlashGraph; X-Stream; GraphChi (r1-ooc cards); later
sort-reduce or log-structured update works (PartitionedVC 2019, MultiLogVC).

**Decision proposed.** experiment (only as part of a fully external design; measure the
combining ratio first).

## kaestle-2015-shoal

```yaml
title: "Shoal: Smart allocation and replication of memory for parallel programs"
authors: Stefan Kaestle, Reto Achermann, Timothy Roscoe, Tim Harris
year: 2015
venue: USENIX ATC 2015, pp. 263–276
doi: none
record: publisher page https://www.usenix.org/system/files/conference/atc15/atc15-paper-kaestle.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/atc15/atc15-paper-kaestle.pdf
local: /home/tux/graphlab/papers/r8-scale/2015-kaestle-shoal.pdf sha256:698e6be668235cac43f8b95eec116d1116c8c44bc01b1f3e998ec34fda068dc1
read: full
read_parts: [abstract, §1–7, Tables 1–3, Figs. 1–10; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [psaroudakis-2018-smartarrays]
```

**Problem and contract.** Choose the NUMA placement of each array from its declared access
pattern, instead of from OS heuristics.

**How it works.** Arrays are allocated through an API that takes an access annotation
(read-only, indexed only, partitioned by thread). The runtime picks replication (only for
read-only arrays: keeping replicas consistent cost more than it saved, §3), distribution,
or partitioning, plus large pages. A Green-Marl compiler emits the annotations.

**Results, with their conditions.** 8 × 8-core AMD Opteron (64 cores): Green-Marl PageRank
and other workloads almost 2× faster than the original, and better than Carrefour's
online page migration, which can harm by moving pages back and forth (§5, Fig. 4).
Streamcluster: 4× by replacing one array (large pages and replication).

- Placement policy (Fig. 2): partition if the array is accessed only by index; replicate
  if it is read-only; otherwise distribute over all memory controllers; large pages if
  available. Partitioning needs a static OpenMP schedule so that work runs next to its
  partition.
- Costs: replication raises initialization time (each replica touched on its node, then
  a copy from the master; Fig. 8); the total time still fell. Writeable replicas lost to
  distribution once consistency had to be kept (§5.4, Table 3). Large pages "not always
  optimal", but better on average; they also cut allocation time (fewer first touches).
- DMA engines for copies gave about 10% with all threads free (§5.5); rank-array copies
  were only 1–5% of PageRank time.

**Limits.** Old 8-socket AMD machines with a high NUMA factor; small set of workloads.

**Takeaways for Everygraph.** Same lesson as psaroudakis-2018-smartarrays, with two
details: replicate only read-only arrays, and prefer a static choice from the known access
pattern over online migration. Our kernels know each array's pattern at plan time, so the
planner can choose the placement and print it in the plan document.

**Safe claims and do-not-claim.** Safe: "static, annotation-driven placement beat online
page migration (Carrefour) on a 64-core 8-socket machine (Kaestle et al. 2015, §5)".

**Citation leads.** Carrefour (Dashti et al., ASPLOS 2013), Green-Marl, smart arrays.

**Decision proposed.** adopt (static placement chosen by the planner).

## kumar-2016-gstore

```yaml
title: "G-Store: High-performance graph store for trillion-edge processing"
authors: Pradeep Kumar, H. Howie Huang
year: 2016
venue: SC 2016, pp. 830–841
doi: 10.1109/SC.2016.70
record: crossref:10.1109/sc.2016.70
fulltext: http://www2.seas.gwu.edu/~howie/publications/GStore-SC16.pdf (author copy; the https form has a broken certificate)
local: /home/tux/graphlab/papers/r8-scale/2016-kumar-gstore.pdf sha256:721ce9a31ff685c939866df713e49ad69095f9a548a187581892bcc75b39601d
code: https://github.com/the-data-lab/gstore (not cloned)
read: full
read_parts: [abstract, §I–IX, Tables I–III, Figs. 1–15, Alg. 1–2; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Semi-external graph processing (vertex state in RAM, edges on an
SSD array) of graphs up to 2^33 vertices and 2^40 edges on one machine. BFS, PageRank,
WCC.

**How it works.**
- 2-D tiles of 2^16 × 2^16 vertices. Inside tile[i, j] an edge is two 16-bit local ids
  (4 bytes), whatever the global id width ("smallest number of bits", §III-B). A
  start-edge array gives each tile's first edge. Undirected graphs store half the matrix.
- The algorithm's per-vertex metadata is indexed per tile with the compact ids, after one
  offset computation per tile.
- Slide-cache-rewind: a fixed streaming memory (8 GB, 256 MB segments) pipelines I/O and
  compute, and keeps tiles needed in the next iteration (§VI).
- 8 SATA SSDs (Samsung 850 EVO) in Linux software RAID-0, 64 KB stripe.

**Results, with their conditions.** 2 × 14-core Xeon E5-2683 (56 threads), 8 SSDs RAID-0,
CentOS 7.1 (§VII).
- Table III (s): Kron-31-256 (2^31 vertices, 2^40 edges): BFS 2,548.5, PageRank (one
  iteration, per the text) 4,214.5, WCC 1,925.1; Kron-33-16 (8.6 B vertices, 2^37
  edges): BFS 1,509.1, PageRank 1,882.9, WCC 849.0. The text says "14 minutes" per
  PageRank iteration on Kron-31-256, which does not match 4,214.5 s; Table III probably
  holds several iterations. Not resolved.
- Memory on Kron-31-256, including 8 GB of streaming buffer: 14 GB BFS, 36 GB PageRank,
  20 GB WCC (§VII-A).
- Kron-33-16 needs 8-byte ids in other systems; G-Store "needs no extra tuning" because
  the tiles hold 16-bit local ids.
- Fig. 15: near 4× on 4 SSDs and about 6× on 8 SSDs (Kron-30-16); PageRank becomes
  CPU-bound before the 8 SSDs saturate.

- *The tile index is the hidden cost of local ids.* Kron-33 needs 512 GB of graph data
  plus a 65 GB start-edge file (§III-C): one entry per tile of the upper half, about
  2^33 tiles at 2^16-vertex partitions. The index grows as (n / 2^16)²; on Twitter 40%
  of tiles are empty and 82% hold fewer than 1,000 edges (§III-B, Fig. 5).
- Symmetry plus 16-bit ids gave 4.9× (BFS) and 4.8× (PageRank) on Kron-28-16 against the
  plain 2-D edge list, more than the 4× byte saving, because more tiles stay cached
  (Fig. 10). Tiles grouped 256 × 256 so that one group's metadata fits the LLC were 57%
  faster in RAM than 32 × 32 groups on Kron-30-16 (Fig. 11).
- Slide-cache-rewind: 7.5 GB of cache with two 256 MB segments, against two 4 GB
  segments: over 60% faster BFS and over 35% faster PageRank and WCC on Kron-28-16
  (Fig. 13). Cache from 1 to 8 GB: up to 30% (Kron-28-16), up to 46% (Twitter BFS)
  (Fig. 14). Directed graphs store out-edges only; on directed Twitter BFS G-Store is 20%
  slower than FlashGraph (Fig. 9).

**Limits.** Kronecker graphs only for the trillion-edge results; tiles of 2^16 make most
tiles tiny or empty on real graphs (Twitter: 40% of tiles empty, §III-B). The format is
not compressed beyond the 16-bit trick. Semi-external, so it does not cover the regime
where state exceeds RAM.

**Takeaways for Everygraph.**
1. *Ids above 2^32 need not widen the stored edges.* Local ids relative to a partition
   base keep entries at their small width; only per-node state indexes need 64 bits.
   Our gap codec is already width-agnostic on disk (ADR 0003). The open question is the
   in-RAM decoded list: kernels receive `&[u32]`. A partition-local u32 list plus a u64
   base keeps kernels at u32 speed. Where: m9-07 ("hybrid u32 local ids within
   partitions"). Test: decode a list into u32 local ids plus a base, against u64 ids, in
   the PageRank pull on a synthetic graph (in-RAM A/B, minutes).
1b. *Local ids need a sparse cell index.* With fixed-width tiles, the cell index grows
   quadratically in n (65 GB at 2^33 vertices). Our option 2 for ids above 2^32 (synthesis
   § 4) must use node ranges of about 2^32, or a doubly compressed cell index (DCSR, as in
   `yu-2021-dfograph`), not G-Store's 2^16 tiles.
1c. *Cache what the next iteration needs, sized to the budget.* Slide-cache-rewind keeps
   the streaming buffer small and gives the rest of the budget to a cache of whole tiles,
   chosen from the algorithm's frontier, and processes the cached tiles first in the next
   iteration. This is a smooth use of the budget (owner's concern 1): every extra byte
   caches more tiles, with no step. It is r1-ooc's question for the block cache.
2. *Several drives scale nearly linearly with RAID-0 for streaming* (Fig. 15) until the
   CPU limits. For m9-13 the drive count is a parameter of the cost model, not a
   design change.

**Safe claims and do-not-claim.** Safe: "G-Store ran BFS, PageRank and WCC on an 8.6 B-vertex
Kronecker graph with 16-bit in-tile ids on one 28-core machine with 8 SATA SSDs (Kumar and
Huang 2016, Table III)". Do not claim its per-iteration time (the text and table
disagree), or that its format suits real web graphs.

**Citation leads.** Ching et al. (Facebook Giraph trillion edges, VLDB 2015); FlashGraph,
X-Stream, GridGraph (r1-ooc); Mosaic (r1-ooc) for trillion-edge single machine; the
group's later Graphene and Graphyti.

**Decision proposed.** adopt (the local-id principle for m9-07); monitor the rest.

## kwon-2016-ingens

```yaml
title: "Coordinated and efficient huge page management with Ingens"
authors: Youngjin Kwon, Hangchen Yu, Simon Peter, Christopher J. Rossbach, Emmett Witchel
year: 2016
venue: OSDI 2016, pp. 705–721
doi: none
record: publisher page https://www.usenix.org/system/files/conference/osdi16/osdi16-kwon.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/osdi16/osdi16-kwon.pdf
local: /home/tux/graphlab/papers/r8-scale/2016-kwon-ingens.pdf sha256:e93f57e502892545416911de5d996922d1edb2dd29bf459a4662ee324c829c44
read: abstract
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Linux THP's best-effort promotion causes latency, bloat and
unfairness.

**Results (abstract).** Ingens manages contiguity as a resource: up to 18% performance,
41% lower tail latency, memory bloat from 69% to under 1%.

**Takeaways for Everygraph.** OS-level; it explains why THP alone is unreliable under
pressure (manocha-2022-pagesize) and why an engine with a hard budget must count the
rounding of huge-page-backed arrays (up to 2 MiB per segment) in its ledger.

**Decision proposed.** monitor.

## leis-2014-morsel

```yaml
title: "Morsel-driven parallelism: A NUMA-aware query evaluation framework for the many-core age"
authors: Viktor Leis, Peter Boncz, Alfons Kemper, Thomas Neumann
year: 2014
venue: SIGMOD 2014, pp. 743–754
doi: 10.1145/2588555.2610507
record: crossref:10.1145/2588555.2610507
fulltext: https://db.in.tum.de/~leis/papers/morsels.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2014-leis-morsel.pdf sha256:4da8cc834cfa37165feaf8e1b68971790fd5389ecd8bb80f140062e96c8bbf52
read: partial
read_parts: [abstract, §1–3 (morsels, dispatcher, NUMA-local storage areas), §5 results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Parallel query execution on many cores and NUMA: load balance and
data locality without a fixed degree of parallelism in the plan.

**How it works.** Input is cut into morsels (about 100,000 tuples); worker threads pull
morsels, preferring NUMA-local ones, and run whole pipelines on them; outputs go to
NUMA-local storage areas; the degree of parallelism can change during the query.

**Results.** TPC-H and SSB: average speedup over 30 on 32 cores (abstract).

**Takeaways for Everygraph.** Our edge-map drivers already cut work into node blocks; the
morsel lesson for m9-13 is to make block ownership NUMA-aware (prefer blocks whose state
lives on the worker's socket, steal remote ones last) and to let the thread count change
between driver calls (engine.txt Q-adaptation item 1 says this is easy under D14). Because
our results do not depend on the schedule, NUMA-aware scheduling is free of correctness
risk.

**Safe claims and do-not-claim.** Safe: the morsel design and its reported speedup on
TPC-H/SSB. Do not claim a graph-kernel gain.

**Citation leads.** Umbra, DuckDB's morsel scheduler (r11-architecture).

**Decision proposed.** adopt (as the scheduling model for NUMA in m9-13).

## leskovec-2010-kronecker

```yaml
title: "Kronecker graphs: An approach to modeling networks"
authors: Jure Leskovec, Deepayan Chakrabarti, Jon Kleinberg, Christos Faloutsos, Zoubin Ghahramani
year: 2010
venue: Journal of Machine Learning Research 11:985–1042, 2010
doi: none
record: publisher page https://jmlr.org/papers/volume11/leskovec10a/leskovec10a.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://jmlr.org/papers/volume11/leskovec10a/leskovec10a.pdf
local: /home/tux/graphlab/papers/r8-scale/2010-leskovec-kronecker.pdf sha256:9c2e4dfec4f5cb4196ac3ba775d0d1911f1c8b933e7611f0be624962b74b4f2b
read: abstract
read_parts: [abstract, §1, §2 patterns list]
retrieved: 2026-11-30
area: r8-scale
cites: [chakrabarti-2004-rmat]
cited_by: [graph500-2026-spec]
```

**Problem and contract.** A generative model (Kronecker powers of an initiator matrix) and
a fitting method (KronFit) for real networks.

**Takeaways for Everygraph.** Background for the Graph500 generator only. The model
reproduces heavy tails, small diameter and densification; it does not reproduce the
locality of web crawls, which matters for compression and for any combining-based
fully external scheme (chen-2002-iopagerank). Synthetic scale tests therefore
underestimate how well combining works and overestimate compressed size.

**Safe claims and do-not-claim.** Safe: the model reproduces the listed patterns per the
authors. Do not use it as a stand-in for web graphs in codec or I/O claims.

**Citation leads.** Seshadhri, Pinar, Kolda (JACM 2013) on stochastic Kronecker flaws;
Graph500.

**Decision proposed.** monitor.

## malewicz-2010-pregel

```yaml
title: "Pregel: a system for large-scale graph processing"
authors: Grzegorz Malewicz, Matthew H. Austern, Aart J. C. Bik, James C. Dehnert, Ilan Horn, Naty Leiser, Grzegorz Czajkowski
year: 2010
venue: SIGMOD 2010, pp. 135–146
doi: 10.1145/1807167.1807184
record: crossref:10.1145/1807167.1807184
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r8-scale/2010-malewicz-pregel.pdf sha256:fecb9886958d217ef5130026014aa7a58050415dead62572e0aab7940a779f0e
read: full
read_parts: [§1–§8, Figs. 1–9]
retrieved: 2026-11-30
area: r8-scale
cites: [daly-2006-checkpoint]
cited_by: [schelter-2013-optimistic, shen-2014-recovery]
```

**Problem and contract.** A vertex-centric BSP model for graphs on thousands of
machines: in superstep S each active vertex reads messages from S−1, changes its value,
its out-edges or the topology, and sends messages for S+1; the job ends when all vertices
have voted to halt and no message is in flight (§2–§3).

**How it works.** Hash partitions of vertices with their out-edges; one master, many
workers; two copies of the message queues and active flags (current and next superstep);
combiners and aggregators (commutative and associative only); topology mutations applied
at the next superstep in a fixed order (removals, then additions; edges before vertices
for removal) with user handlers for remaining conflicts (§3.4, §4).
*Fault tolerance (§4.2):* at the start of a superstep the master tells workers to save
vertex values, edge values and incoming messages; the master saves aggregators. On a
failure, all workers reload the latest checkpoint and repeat the lost supersteps. The
interval comes from a mean-time-to-failure model — the paper cites Daly 2006.
*Confined recovery* (then under development): workers also log outgoing messages, so only
lost partitions recompute; it requires a deterministic algorithm, and randomized ones are
made deterministic by seeding the generator from the superstep and the partition.

**Results, with their conditions.** 300 multicore PCs, 800 worker tasks, SSSP with unit
weights; checkpointing *disabled* in all experiments (§6). 1 B-vertex binary tree: 174 s
at 50 workers, 17.3 s at 800 (Fig. 7); log-normal graphs up to 1 B vertices and 127 B
edges in a little over 10 minutes (Fig. 9). No checkpoint cost is reported.

**Limits.** No measurement of checkpoint or recovery cost; whole state in RAM (§8).

**Takeaways for Everygraph.**
- *The checkpoint unit is the superstep boundary, with the state and the in-flight
  messages.* For a single process this is "per-node state at an iteration boundary",
  which synthesis § 6 already proposes; Pregel adds that buffered messages (or, for us,
  partial accumulators) belong to the snapshot if a boundary is not clean.
- *Replay of a partition is safe only for deterministic algorithms*, and randomness is
  made deterministic by seeding from (superstep, partition). This is D14's rule (seeded,
  deterministic kernels) arrived at for recovery. Where: m9-18 note ("a resumed phase
  reproduces the same bits because seeds are functions of the iteration and the
  partition, not of time or thread"). Cost: text. Test: kill and resume a seeded
  kernel; compare bits.
- No cost number to import: their experiments switched checkpoints off.

**Safe claims and do-not-claim.** Safe: "Pregel checkpoints at superstep boundaries and
chooses the interval from a mean-time-to-failure model (§4.2)." Do not quote a Pregel
checkpoint overhead: none was measured.

**Citation leads.** Daly 2006 (carded); Schelter et al. 2013 and Shen et al. 2014
(carded, both build on this scheme); Zorro (frontier).

**Decision proposed.** adopt the seeding rule as text in m9-18; nothing else.

## malicevic-2017-multicore

```yaml
title: "Everything you always wanted to know about multicore graph processing but were afraid to ask"
authors: Jasmina Malicevic, Baptiste Lepers, Willy Zwaenepoel
year: 2017
venue: USENIX ATC 2017, pp. 631–643
doi: none
record: publisher page https://www.usenix.org/system/files/conference/atc17/atc17-malicevic.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/atc17/atc17-malicevic.pdf
local: /home/tux/graphlab/papers/r8-scale/2017-malicevic-multicore.pdf sha256:1ea0c9b337ab634f20b5ed7c0c8396cd42b8937cef84a269864d31e15f182f35
code: https://github.com/epfl-labos/EverythingGraph (not cloned)
read: full
read_parts: [§1–9, Figs. 1–10, Tables 1–4; NUMA section §6 read closely]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Which single-machine graph-processing choices pay off once
pre-processing (building adjacency lists, grids, partitions) is counted, on two NUMA
machines: A (2 × 8-core Xeon E5-2630, 128 GB, 2 NUMA nodes) and B (4 × 8-core Opteron
6272, 256 GB, 4 NUMA nodes) (§2).

**How it works.** One code base (EverythingGraph) with the layouts (edge array, adjacency
lists, grid), push and pull, locks or not, and NUMA-aware partitioning, timed end to end:
pre-processing + partitioning + algorithm.

**Results, with their conditions.**
- *NUMA-aware partitioning* (§6, Fig. 9, RMAT26): PageRank algorithm time improves 1.3× on
  A and 2× on B against random interleaving; end to end it pays only on B (4 nodes).
- BFS: the NUMA-aware version is 3.5× (A) and 1.8× (B) slower end to end, and slower
  **even in algorithm time alone**: a BFS level's vertices sit in one partition, so all
  cores hit one NUMA node (memory contention). On US-Road (high diameter) it is **12×
  slower** than interleaving (Fig. 10).
- Summary (§6): NUMA-aware partitioning has a high pre-processing cost, pays for long
  dense algorithms, and may worsen contention for frontier algorithms.
- Other findings: radix sort to build adjacency is 4.9× faster than the dynamic build;
  push-pull never beat the best single mode once pre-processing is counted (§5).

**Limits.** 2017 hardware, up to 32 cores; RMAT plus a few real graphs; no compression.

**Takeaways for Everygraph.**
1. *Default to interleaved placement for per-node state on NUMA servers.* NUMA-aware
   partitioning is an option only for long dense kernels (PageRank), on ≥ 4 NUMA nodes,
   and must beat interleave in an A/B including its preparation time. Never for BFS or
   other frontier kernels. Where: m9-13 ("NUMA-aware allocation where the scaling runs
   show it pays" — this card says what to test and what to expect). Cost: nothing for
   interleave (one `mbind`/`set_mempolicy` call in the page backend of m2-19).
   Test: PageRank and BFS, interleave vs first-touch vs partitioned, 2- and 4-socket
   rented machines.
2. Pre-processing counts. Any derived layout for NUMA (partitioned copies, grids) is a
   derived representation with a break-even (r5-storage's break-even model).

**Safe claims and do-not-claim.** Safe: "NUMA-aware partitioning made BFS 12× slower than
interleaving on US-Road on a 4-node machine (Malicevic et al. 2017, Fig. 10)". Do not
claim NUMA-awareness never pays: it paid 2× for PageRank algorithm time on 4 nodes.

**Citation leads.** Polymer (missing), Gemini and GraphGrind (r2-kernels), Carrefour,
X-Stream; Zhang et al. (Polymer) for the opposite view.

**Decision proposed.** adopt (interleave by default; partitioning only behind an A/B).

## manocha-2022-pagesize

```yaml
title: "The implications of page size management on graph analytics"
authors: Aninda Manocha, Zi Yan, Esin Tureci, Juan Luis Aragón, David Nellans, Margaret Martonosi
year: 2022
venue: IISWC 2022, pp. 199–214
doi: 10.1109/IISWC55918.2022.00026
record: crossref:10.1109/IISWC55918.2022.00026
fulltext: https://webs.um.es/jlaragon/papers/manocha_IISWC22.pdf (co-author copy)
local: /home/tux/graphlab/papers/r8-scale/2022-manocha-pagesize.pdf sha256:2bff1bf79ae5560ea516da839776be055a52a1c0915b399699800126572539a5
read: full
read_parts: [abstract, §1–7, Tables 1–2, Figs. 1–11; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [manocha-2023-hubs]
```

**Problem and contract.** How page size (4 KB vs 2 MB) and Linux's THP policy affect graph
kernels (GAP-style BFS, PageRank, SSSP and others) when memory is under pressure or
fragmented, as on a shared machine.

**How it works.** Characterization on a 2-socket Haswell (E5-2667 v3, 8 cores per socket,
64 GB per socket), with Kronecker-25, Twitter and other graphs. Memory pressure is
emulated by leaving free memory only 3 GB above the working set and fragmenting 50% of
the free memory (§1).

**Results, with their conditions.**
- Fig. 1: with huge pages abundant, 1.63× mean speedup over 4 KB pages; under pressure and
  fragmentation, THP gives 1.02×.
- THP "cannot achieve peak performance when free system memory is near the size of the
  graph workload memory footprint or is just 20% fragmented" (§1).
- The irregularly accessed *property array* (per-vertex state) causes almost all TLB
  misses; access frequency follows degree.
- Selective huge pages for the hot part of the property array (after degree-based
  grouping, DBG), 0.58–2.92% of the footprint, give 1.26–1.57× over 4 KB pages and
  1.18–1.49× over Linux THP, under +3 GB and 50% fragmentation; 77.3–96.3% of the ideal
  (§5, Fig. 10). Huge pages on only 20% of the property array beat system-wide THP by
  1.15× (Fig. 11).
- *Allocation order alone recovers most of it.* Allocating the property array first, so
  that THP backs it before the 2 MB regions run out, reached 92.1% of the ideal at
  +0.5 GB and 80% at 50% fragmentation (§4.3–4.4, Figs. 7–8).
- Pressure sweep (§4.3.1): ≥ 2.5 GB above the working set gave the full THP gain; 0–2 GB
  above lost about 30% of it; at 0 GB or −0.5 GB both 4 KB and THP ran 24.6× and 23.6×
  slower (swapping).
- The page cache filled while loading the graph takes the free 2 MB regions; the authors
  remove it (direct I/O or tmpfs on the other node) before measuring (§4.2).
- Only the property array matters: huge pages on it alone gave 82.9% of the whole-program
  THP gain with 2.92% of the huge pages (§4.1, Fig. 5). DBG costs ≤ 2.36% end to end for
  SSSP and PR, up to 16.5% for BFS (§5.1.2).
- Pressure here is physical: free host memory near the working set, made with `memhog`
  and `mlock`, and fragmentation by non-movable kernel pages. A cgroup limit on a host
  with free memory is not this case.

**Limits.** One 2-socket machine; emulated pressure; GAP-like kernels, uncompressed CSR.

**Takeaways for Everygraph.**
1. *Our budgeted runs are the "memory pressure" case only when the budget is close to
   the host's free memory.* A `MemoryMax` well below free RAM does not limit 2 MB regions;
   a user who gives most of the machine's RAM, or a busy shared host, does. In that case
   THP alone gives almost nothing, and allocating the per-node state first plus
   `MADV_HUGEPAGE` on it recovers most of the gain. The page backend of m2-19 should
   request huge pages explicitly for per-node state (`madvise(MADV_HUGEPAGE)` on 2 MiB
   aligned maps; `MAP_HUGETLB` only if the user configured hugetlbfs), and the planner
   should count huge-page rounding in the budget. Where: m2-19, #169 (the state array
   change is the moment to do it). Cost: small; Linux-only; no effect on results.
   Test: PageRank on orkut and Friendster, state with and without `MADV_HUGEPAGE`, under
   `MemoryMax` = budget + 1 GiB, interleaved A/B. The lab's "≤ 10%" was on an idle box.
2. *Hot state first.* Degree-descending ordering puts hot vertices together, so a few huge
   pages cover most misses. Our graph order is the input order; a derived order (r5)
   would help TLB reach too.

**Safe claims and do-not-claim.** Safe: "with free host memory 3 GB above the working set and 50% fragmentation, THP
gave 1.02× over 4 KB pages for graph kernels on a 2-socket Haswell (Manocha et al. 2022,
Fig. 1)". Do not claim a gain for compressed adjacency, which is read sequentially.

**Citation leads.** manocha-2023-hubs (MICRO 2023); Ingens (kwon-2016-ingens); HawkEye
(ASPLOS 2019); Gill 2020 (page size on Optane).

**Decision proposed.** experiment (explicit huge pages for state arrays under budget).

## manocha-2023-hubs

```yaml
title: "Architectural support for optimizing huge page selection within the OS"
authors: Aninda Manocha, Juan Luis Aragón, Margaret Martonosi and others
year: 2023
venue: MICRO 2023
doi: 10.1145/3613424.3614296
record: crossref:10.1145/3613424.3614296
fulltext: https://par.nsf.gov/servlets/purl/10578891 (NSF public-access copy)
local: /home/tux/graphlab/papers/r8-scale/2023-manocha-hugepagesel.pdf sha256:4a3e88000801b831b164e0f9b4d92c9e7a51ca7006d8ef9e3be3f6c353b30ed3
read: abstract
read_parts: [abstract]
retrieved: 2026-11-30
area: r8-scale
cites: [manocha-2022-pagesize]
cited_by: []
```

**Problem and contract.** Which regions to promote to huge pages when few are available.

**How it works (abstract).** A hardware "promotion candidate cache" ranks 2 MB-aligned
regions by page-table-walk frequency; the OS promotes only those ("HUBs").

**Results (abstract).** Promoting about 4% of the footprint achieves more than 75% of the
ideal huge-page benefit.

**Takeaways for Everygraph.** Hardware proposal; nothing to build. It confirms the 2022
finding that a small hot region gets most of the benefit, which an engine can approximate
in software for per-node state.

**Safe claims and do-not-claim.** Safe: the abstract's 4% / 75% as the authors' claim.

**Decision proposed.** monitor.

## maruf-2023-tpp

```yaml
title: "TPP: Transparent page placement for CXL-enabled tiered-memory"
authors: Hasan Al Maruf, Hao Wang, Abhishek Dhanotia, Johannes Weiner, Niket Agarwal, Pallab Bhattacharya, Chris Petersen, Mosharaf Chowdhury, Shobhit Kanaujia, Prakash Chauhan
year: 2023
venue: ASPLOS 2023 (read as arXiv 2206.02878)
doi: 10.1145/3582016.3582063
arxiv: 2206.02878
record: arXiv:2206.02878
fulltext: https://arxiv.org/abs/2206.02878
local: /home/tux/graphlab/papers/r8-scale/2023-maruf-tpp.pdf sha256:514ecc2039e842f0d4638846e46b4ce10b9bc2e108d3004a7da4d38689a5899d
read: abstract
read_parts: [abstract, §1, results summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Page placement between local DRAM and CXL-attached memory
(a CPU-less NUMA node) in the Linux kernel.

**Results (abstract, §1).** Meta fleet characterization; TPP keeps hot pages local and
demotes cold ones, with throughput within a few percent of all-local for their datacenter
workloads (it was merged into Linux).

**Takeaways for Everygraph.** On servers with CXL memory, the slow tier looks like a far
NUMA node. For us that is a placement choice like any other: per-node state with random
access belongs in local DRAM; the sequentially streamed adjacency tolerates the far tier.
No graph workload is measured here; nothing to build.

**Decision proposed.** monitor.

## matam-2019-partitionedvc

```yaml
title: "PartitionedVC: Partitioned external memory graph analytics framework for SSDs"
authors: Kiran Kumar Matam, Hanieh Hashemi, Murali Annavaram
year: 2019
venue: arXiv 1905.04264 (v2, 2020)
doi: none
arxiv: 1905.04264
record: arXiv:1905.04264
fulltext: https://arxiv.org/abs/1905.04264
local: /home/tux/graphlab/papers/r8-scale/2019-matam-partitionedvc.pdf sha256:e1b50224235f964f5723fbca3e25bba6d96dfeedd3efccca4967c83b478512cf
code: none checked
read: abstract
read_parts: [abstract, §I first page]
retrieved: 2026-11-30
area: r8-scale
cites: [jun-2018-grafboost]
cited_by: []
```

**Problem and contract.** Vertex-centric external-memory analytics on SSDs where only a few
vertices are active per iteration.

**How it works (abstract).** CSR storage for selective loading of active vertices; updates
go to a separate log per vertex interval (multi-log), so each interval is processed by
loading its own log. Active vertex data is logged too, to avoid page-granular read
amplification.

**Results.** Abstract: up to 17.84× over GraphChi-class systems for BFS, 1.19× for
PageRank.

**Limits.** Abstract only. The small PageRank gain fits the expectation that dense
iterations gain nothing from selectivity.

**Takeaways for Everygraph.** One more instance of per-interval update logs (the
Split-Accumulate bucket). Gains concentrate in sparse-frontier kernels (BFS), not
PageRank.

**Safe claims and do-not-claim.** Safe: the abstract's speedups as the authors' claim. No
mechanism claim beyond the abstract.

**Citation leads.** MultiLogVC (the journal follow-up), GraphChi.

**Decision proposed.** reject for now (no new technique beyond Split-Accumulate logs for
our dense kernels).

## mcsherry-2015-cost

```yaml
title: "Scalability! But at what COST?"
authors: Frank McSherry, Michael Isard, Derek G. Murray
year: 2015
venue: HotOS XV, 2015
doi: none
record: publisher page https://www.usenix.org/system/files/conference/hotos15/hotos15-paper-mcsherry.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://www.usenix.org/system/files/conference/hotos15/hotos15-paper-mcsherry.pdf
local: /home/tux/graphlab/papers/r8-scale/2015-mcsherry-cost.pdf sha256:8a818ed9f06ee1a735974d7772d57737e7839657d1b38c0030151f11fb3b8eda
code: https://github.com/frankmcsherry/COST
read: full
read_parts: [§1–6, Tables 1–5]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** COST: the configuration that outperforms a single thread. A
metric that charges a scalable system for its overheads.

**Results, with their conditions.** Table 2: 20 PageRank iterations on twitter_rv and
uk-2007-05: published systems on 16–128 cores took 249–3,160 s (twitter) and 462–6,972 s
(uk-2007-05); a single thread on a 2014 laptop took 300 s from SSD and 275 s from RAM
(twitter) and 651 s from SSD (uk-2007-05). Hilbert-ordered edges and union-find made the
single thread faster still in later tables.

**Limits.** Old systems; laptop vs cluster times on different hardware (the authors state
it as an upper bound on the systems' advantage).

**Takeaways for Everygraph.** *Every server-scale claim (m9-13) must report the
single-thread time of the same code and the self-relative speedup, and compare with the
best single-thread baseline.* Parallel efficiency at 64–128 cores only counts beside the
1-thread time. Where: m9-13 acceptance, m8-03 public benchmarks.

**Safe claims and do-not-claim.** Safe: the COST definition and Table 2 as reported. Do
not reuse their times.

**Citation leads.** The COST repository; Gill 2020 and GBBS 2018 (single machine beats
clusters).

**Decision proposed.** adopt (as a reporting rule for m9-13).

## meusel-2015-webstructure

```yaml
title: "The graph structure in the web — analyzed on different aggregation levels"
authors: Robert Meusel, Sebastiano Vigna, Oliver Lehmberg, Christian Bizer
year: 2015
venue: Journal of Web Science 1(1):33–47, 2015 (extends WWW 2014 companion, DOI 10.1145/2567948.2576928)
doi: 10.1561/106.00000003
record: crossref:10.1561/106.00000003
fulltext: https://vigna.di.unimi.it/ftp/papers/GraphStructure.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2015-meusel-webstructure.pdf sha256:4bfc0939a192036a88d1d016460fce54d1aba1773a5f2df62b964d278fbddb04
code: https://webdatacommons.org/hyperlinkgraph/ (data)
read: partial
read_parts: [abstract, §1–4.4 (data set, extraction, Table with node and arc counts, compression, power-law fitting attempt), §4.4.4 distances skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** The structure (degree distributions, bow tie, components,
distances) of the 2012 Common Crawl hyperlink graph at page, host and pay-level-domain
level.

**How it works.** WebGraph "big" version (more than 2^31 nodes). BV compression in crawl
order.

**Results, with their conditions.**
- Sizes (Table in §3): page graph 3,563 M nodes, 128,736 M arcs; host graph 101 M nodes,
  2,043 M arcs; PLD graph 43 M nodes, 623 M arcs.
- BV in crawl order: 3.52 bits per link, 12.6% of the information-theoretic bound;
  57.5 GB for the page graph (§4).
- A power-law against log-normal comparison on a 1 TB, 40-core machine did not finish in
  seven days (§4.4.1 footnote).
- 20% of pages have in-degree zero because of the crawl seeds (§3).

**Limits.** One crawl; frontier pages included.

**Takeaways for Everygraph.**
1. *WDC page graph is a near-limit u32 test* (3.56 B = 83% of 2^32), as m9-07 already
   says. Today it is blocked first by #169 (2^27 nodes).
2. *Disk and RAM arithmetic for m9-14:* BV 57.5 GB; at our codec's measured 16–23 bits
   per entry on social graphs (DESIGN D4) the page graph would be 257–370 GB per
   direction (arithmetic; web graphs usually compress better, not measured here). The
   host graph (101 M nodes, 2.0 B arcs) fits this machine and is the right first step,
   as m9-14 says.
3. Some analyses at this scale do not terminate even on 1 TB machines; m9-14 must state
   which map questions are tractable.

**Safe claims and do-not-claim.** Safe: the counts and the 3.52 bits/link. Do not claim
our compression of it.

**Citation leads.** Lehmberg et al. WebSci 2014 (PLD graph); Broder et al. 2000 (bow tie);
Common Crawl host graphs (later releases).

**Decision proposed.** adopt (as the data reference for m9-14).

## mokhov-2018-buildsystems

```yaml
title: "Build systems à la carte"
authors: Andrey Mokhov, Neil Mitchell, Simon Peyton Jones
year: 2018
venue: Proc. ACM Program. Lang. 2 (ICFP), article 79, 2018
doi: 10.1145/3236774
record: crossref:10.1145/3236774
fulltext: https://www.microsoft.com/en-us/research/wp-content/uploads/2018/03/build-systems-final.pdf
local: /home/tux/graphlab/papers/r8-scale/2018-mokhov-buildsystems.pdf sha256:d6c175a48cc908ca3f185e1fb4620e3278c5655218ac687d83dfa7f405624ede
read: partial
read_parts: [§1–2 (Make, Excel, Shake, Bazel; minimality; early cutoff; cloud builds), §4 traces (verifying, constructive, deep constructive) skimmed, §6 engineering aspects skimmed]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** A model of build systems as a scheduler plus a rebuilder, and the
correctness properties that let a build resume and reuse results: minimality (each task at
most once) and correctness (the result equals a from-scratch build).

**How it works.** Rebuilders keep traces: *verifying traces* (hashes of a task's inputs and
output, to decide whether to rerun), *constructive traces* (also store the output, so a
result can be fetched instead of rebuilt — cloud builds), *deep constructive traces* (key
on the final inputs only). *Early cutoff*: when a rebuilt task's output hash is unchanged,
its dependants are not rebuilt (§2.3). Determinism of tasks is the precondition for
sharing outputs.

**Limits.** A model of build tools, not of long numeric computations.

**Takeaways for Everygraph.** Our phases are build tasks: inputs (graph identity, options,
version), output (a section in the `.eg` file). Today the file already keys results by
graph identity and a cache key (m2-12, closed) — a constructive trace. m9-18 extends that
inside a phase: each subtree of the hierarchy and each tile range is a task with a
verifying trace (hash of its inputs and the code version) and a stored output. Early
cutoff gives a free optimization: if a re-run level of the hierarchy hashes equal, the
tiles below it are reused. Because D14 makes every task deterministic, constructive traces
are safe. Where: m9-18 and m2-13 design. Test: interrupt a tile build at random points,
resume, compare file hashes (m9-18's acceptance).

**Safe claims and do-not-claim.** Safe: the definitions of minimality, early cutoff and
trace kinds. Do not claim the paper studies resumable computations.

**Citation leads.** Shake (Mitchell 2012), Bazel remote cache, Nix; Salsa/Adapton
(incremental computation).

**Decision proposed.** adopt (vocabulary and design for m9-18 and m2-13).

## psaroudakis-2018-smartarrays

```yaml
title: "Analytics with smart arrays: adaptive and efficient language-independent data"
authors: Iraklis Psaroudakis, Stefan Kaestle, Matthias Grimmer, Daniel Goodman, Jean-Pierre Lozi, Tim Harris
year: 2018
venue: EuroSys 2018, article 17
doi: 10.1145/3190508.3190514
record: crossref:10.1145/3190508.3190514
fulltext: https://timharris.uk/papers/2018-eurosys.pdf (co-author copy)
local: /home/tux/graphlab/papers/r8-scale/2018-psaroudakis-smartarrays.pdf sha256:4da5ed607117ebbb13c5e32657658285652e7529e349355c665791ee47b3a93c
read: full
read_parts: [abstract, §1–8, Tables 1–2, Figs. 1–13, Functions 1–3; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: [kaestle-2015-shoal]
cited_by: []
```

**Problem and contract.** One array abstraction whose physical form (NUMA placement, bit
compression) adapts to the workload and machine, used from C++ and Java (PGX graph
analytics).

**How it works.** A smart array has a placement — single socket, interleaved, or
**replicated** (one copy per socket, reads go to the local copy) — and an optional bit
compression of its elements. Accessors hide the form, so algorithm code does not change
(§2–3).

**Results, with their conditions.** Fig. 1: replicating PGX's PageRank arrays on a
2-socket, 8-cores-per-socket Xeon improved performance and memory-bandwidth use by more
than 2×; the original was limited by the interconnect. Up to 4× overall on the
workloads tested (abstract).
- *The gain depends on the interconnect* (§5, Table 1, Figs. 10–12). Two Oracle X5-2
  machines: 2 × 8-core Xeon with one QPI link, and 2 × 18-core Xeon with three. PageRank
  on Twitter (42 M vertices, 1.5 B edges, 15 iterations): replication up to 2× on the
  one-link machine, "marginally better" on the three-link machine. On the three-link
  machine interleave beats single-socket placement; on the one-link machine it loses.
- Bit compression of the edge arrays raised CPU load and usually slowed PageRank; it
  helps scans that are bandwidth bound with spare cores (aggregation: up to 4× against
  the OS default, about 2× against other placements).
- Times exclude initialization; Linux AutoNUMA was disabled (§5).
- *Choosing the form from a model.* From one profiled run (interleaved, uncompressed)
  plus a machine description, a bandwidth/compute model picked the right placement in
  62 of 64 cases and the right compression choice in 86 of 96; on average within 0.2% of
  the best and 11.7% (abstract) better than the best static choice (§6).

**Limits.** Replication multiplies memory by the socket count and suits read-mostly
arrays. The 2× is for a weak interconnect (one QPI link); with three links the gain was
marginal. Current 2-socket servers have several links per socket, so expect the smaller
gain until E5 measures it. Initialization cost not counted. Two machines only.

**Takeaways for Everygraph.**
1. *This is the per-node array abstraction the audit asks us to decide before 0.1*
   (engine.txt: "one per-node array type for kernels … segmented under the hood"). Add
   placement as a property of that type: default, interleaved, replicated-read-only.
   Kernels keep one code path. Where: #169 (the type change), m9-13 (placements). Cost: the
   abstraction now; the placements later. Licence: idea only.
2. *Replicate the pull source vector.* In pull PageRank the contribution vector is read
   randomly and rewritten once per iteration; one copy per socket costs n·w per socket per
   iteration of writes and makes all random reads local. Test on a 2-socket server: PageRank
   with the source vector interleaved vs replicated.

**Safe claims and do-not-claim.** Safe: "replicated arrays doubled PGX PageRank speed on a
2-socket Xeon with one QPI link, and were only marginally better with three links
(Psaroudakis et al. 2018, §5.2, Fig. 12)". Do not claim a 2× gain for current servers, or
any gain on a single-socket desktop.

**Citation leads.** Shoal (kaestle-2015-shoal); Carrefour; PGX papers; Smart data
structures (Eastep et al.).

**Decision proposed.** adopt (placement as a property of the per-node array type);
experiment (replication) inside m9-13, expected small on servers with strong interconnects. The model-based choice of §6 is the shape for the planner's placement choice: profile one run, then choose.

## sahu-2017-ubiquity

```yaml
title: "The ubiquity of large graphs and surprising challenges of graph processing"
authors: Siddhartha Sahu, Amine Mhedhbi, Semih Salihoglu, Jimmy Lin, M. Tamer Özsu
year: 2017
venue: PVLDB 11(4):420–431, 2017
doi: 10.14778/3164135.3164139 (Crossref lists it as 10.1145/3186728.3164139)
record: crossref:10.1145/3186728.3164139
fulltext: https://www.vldb.org/pvldb/vol11/p420-sahu.pdf
local: /home/tux/graphlab/papers/r8-scale/2017-sahu-ubiquity.pdf sha256:7c083a16a9ca486e9bd0850654d2f8fdfba207bfa418a0352c1d15651e5b98cf
read: partial
read_parts: [abstract, §1, §4 graph sizes (Tables 5–6, text on > 1 B edges and the e-mail review), §5 architecture choices (Table 14 text), §6 challenges summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** An online survey of 89 graph users plus a review of mailing-list
and issue messages: what graphs, sizes, computations and software they use, and their
main challenges.

**Results, with their conditions.** 20 participants (8 researchers, 12 practitioners)
reported graphs with more than 1 B edges, from organizations of every size (Table 6). The
survey's top size option was 1 B edges; in reviewed e-mails the authors found 42 users
with 1–10 B-edge graphs, 17 with 10–100 B, and 7 over 100 B. Scalability is the most
pressing challenge, then visualization. Of 45 who chose distributed architectures, 29 had
graphs over 100 M edges.

**Limits.** Self-selected, 2017; sizes beyond 1 B edges come from e-mails, not a sample.

**Takeaways for Everygraph.** The 10–100 B-edge band is real but rare among users; above
100 B is a handful. This supports the plan's order: semi-external on workstations first,
server scale (m9-13) after 0.1, and the fully external regime as research. It also
supports "visualization at scale" (m9-14) as a real user need.

**Safe claims and do-not-claim.** Safe: the counts as reported, with the 2017 and
self-selection caveats. Do not claim a size distribution of all users.

**Citation leads.** Its follow-up (VLDBJ 2020); Lin's "scale up vs scale out" essays;
McSherry COST.

**Decision proposed.** adopt (as evidence for scope and order of m9).

## schelter-2013-optimistic

```yaml
title: "\"All roads lead to Rome\": Optimistic recovery for distributed iterative data processing"
authors: Sebastian Schelter, Stephan Ewen, Kostas Tzoumas, Volker Markl
year: 2013
venue: CIKM 2013, pp. 1919–1928
doi: 10.1145/2505515.2505753
record: crossref:10.1145/2505515.2505753
fulltext: https://deem.berlin/pdf/db0247-schelterPS.pdf (author group copy)
local: /home/tux/graphlab/papers/r8-scale/2013-schelter-optimistic.pdf sha256:95bdf6c12f9309d7258c983d8a26e2e52725942457755edf198ba8832824763f
read: full
read_parts: [abstract, §1–8, Algs. 1–2, Figs. 1–14; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Recover iterative fixpoint computations (PageRank, connected
components, others) after a failure without checkpoints.

**How it works.** A user-defined *compensation function* resets the lost part of the state
to a consistent state from which the algorithm still converges: PageRank re-spreads the
lost rank mass uniformly and rescales the rest (Alg. 1); connected components resets lost
vertices to their own id (Alg. 2). The iteration then continues. No state is written
during failure-free runs.

**Results, with their conditions.** 26-machine Stratosphere cluster; checkpoints written
to HDFS with replication factor 3 (§6).
- Failure-free: PageRank on Webbase (39 iterations) took 79 minutes with a checkpoint every
  iteration, against ~20 s per iteration without; a checkpointing iteration took > 5×
  longer; every fifth iteration still cost 82% (Fig. 8). Connected components on Twitter:
  < 5 minutes without, 19 minutes with a checkpoint per iteration (Fig. 9).
- With failures, connected components: one failed machine (8 partitions lost, half its
  messages dropped) added no iterations and about 15% time; two failures about 35%; five
  machines at once < 30% (Fig. 10).
- PageRank: failures in iterations 3–15 cost at most 3 extra iterations; a failure in
  iteration 25 cost 12, in iteration 35 cost 22 (about 8 minutes), still less than restart
  from a checkpoint every five iterations (Figs. 12–13). The authors propose a hybrid:
  optimistic early, checkpoints once convergence flattens.

**Limits.** The checkpoint cost is that of a replicated distributed file system over a
network; a local sequential write of n·w bytes on one machine is far cheaper (Friendster
f64 state ≈ 0.5 GB, under a second on NVMe; arithmetic). The result after a failure is a different point on the path to the fixpoint:
the same fixpoint for monotone problems, an approximation within tolerance for PageRank.

**Takeaways for Everygraph.**
1. *Under D14, optimistic recovery is exact only for kernels with a unique fixpoint reached
   monotonically*: min-label WCC, BFS levels, SSSP distances, k-core. For them a resume
   may restart from any saved or partial state and still give identical bits. For
   PageRank (fixed iterations or tolerance), Leiden and LPA, a resume needs the exact state
   at an iteration boundary.
2. *Do not import the 5× checkpoint overhead.* It is a cluster number. *Cost of exact checkpoints is small for us*: the per-node state (n·w bytes) at an
   iteration boundary, written sequentially, versus a pass over the edges per iteration.
   Where: m9-18, and a general "resume" contract per operation in the capability sheet
   (r2 / r11). Test: kill PageRank on Friendster after iteration k, resume from the saved
   vector, compare the digest with an uninterrupted run.

**Safe claims and do-not-claim.** Safe: "compensation resumes connected components and
PageRank without checkpoints (Schelter et al. 2013, §4)". Do not claim bit-identical
results for PageRank after compensation.

**Citation leads.** Dudoladov et al. SIGMOD 2015 demo; Zorro (SoCC 2015); Shen et al.
VLDB 2014; Pregel checkpointing.

**Decision proposed.** adopt (the per-kernel split: free resume for monotone fixpoints,
exact snapshot for the rest).

## shen-2014-recovery

```yaml
title: "Fast failure recovery in distributed graph processing systems"
authors: Yanyan Shen, Gang Chen, H. V. Jagadish, Wei Lu, Beng Chin Ooi, Bogdan Marius Tudor
year: 2014
venue: PVLDB 8(4):437–448, 2014
doi: 10.14778/2735496.2735506
record: crossref:10.14778/2735496.2735506
fulltext: https://www.vldb.org/pvldb/vol8/p437-shen.pdf
local: /home/tux/graphlab/papers/r8-scale/2014-shen-recovery.pdf sha256:df6eae4139d46564eb1da0ac27e24a981f6276cc34f25a11451c5855f15b6826
read: abstract
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
```

**Problem and contract.** Recover a failed worker in a Pregel-like cluster without rolling
back all workers.

**How it works (abstract, §1).** Checkpoints plus logged messages; only the failed
partitions are recomputed, and their work is spread over healthy nodes in parallel.

**Takeaways for Everygraph.** Cluster-specific (partial rollback across machines). On one
machine a failure is a crash of the whole process, so the relevant part is only "replay
from the last checkpoint with logged inputs", which m9-18's sub-phase checkpoints already
cover.

**Decision proposed.** reject (no transferable technique beyond checkpoints and logs for a
single process).

## swh-2024-graph

```yaml
title: "Software Heritage graph dataset: compressed graph exports (2024)"
authors: Software Heritage
year: 2024
venue: dataset documentation (docs.softwareheritage.org/devel/swh-dataset/graph/dataset.html; datasets.softwareheritage.org/graphs/compressed/)
doi: none
record: web page (behind an Anubis anti-bot wall on 2026-11-30; numbers from a web-search excerpt of that page)
fulltext: https://docs.softwareheritage.org/devel/swh-dataset/graph/dataset.html
local: none
read: secondary
read_parts: [search excerpt of the dataset page: 2024-05-16 export counts and sizes; Di Cosmo and Zacchiroli 2023 arXiv 2310.10295 §1.2 for sizes and costs]
retrieved: 2026-11-30
area: r8-scale
cites: [boldi-2020-swhgraph]
cited_by: []
```

**Problem and contract.** The public graph exports of the Software Heritage archive.

**Results, with their conditions (secondary).** 2024-05-16 export: 38,977,225,252 nodes and
604,179,689,399 edges; ORC tables 18 TiB; compressed export 11 TiB (this includes more
than the bare BV graph). Later exports 2024-08-23 and 2024-12-06 exist; the 2024-12-06
export switched its MPH to PTHash and dropped Java support. Di Cosmo and Zacchiroli
(arXiv 2310.10295, §1.2): the ORC dataset is 11 TiB (2022-12 export, 13 B files, 2.7 B
commits); "the full compressed graph dataset can be exploited using medium range server
grade machines" under 10 k USD.

**Limits.** Not read at the primary page (anti-bot wall). The BV graph's own size per
export is not confirmed here.

**Takeaways for Everygraph.** The node count (39 B) needs u64 ids; the edge count
(604 B) is about 5× the WDC page graph. It is the largest public real graph we know of,
and the only real one above 2^32 nodes found in this review. The owner, or a coordinator
with a browser, should read the dataset page and record: BV graph size, licence, and
download method (S3, no account needed per the excerpt).

**Safe claims and do-not-claim.** Safe, with the "secondary" label: the 2024-05-16 counts.
Do not claim sizes of the BV files.

**Citation leads.** swh-graph documentation; Pietri et al. EMSE 2020 (arXiv 2011.07824).

**Decision proposed.** monitor (verify at the primary source; listed in missing.md).

## vitter-2008-emalgorithms

```yaml
title: "Algorithms and Data Structures for External Memory"
authors: Jeffrey Scott Vitter
year: 2008
venue: Foundations and Trends in Theoretical Computer Science 2(4), 2006 issue, printed 2008
doi: 10.1561/0400000014
record: crossref:10.1561/9781601981073 (book form)
fulltext: https://www.ittc.ku.edu/~jsv/Papers/Vit.IO_survey.pdf (author copy)
local: /home/tux/graphlab/papers/r8-scale/2008-vitter-emalgorithms.pdf sha256:8666d51c698ada953fb6f94b0b280f91bec46b5021a3f3f26a2f4d25d823d508
code: none
read: partial
read_parts: [Ch. 1 overview, Ch. 3 definition of Sort(N) and disk striping (skimmed), Ch. 9 Batched problems on graphs with Tables 9.1–9.2]
retrieved: 2026-11-30
area: r8-scale
cites: [Chiang et al. 1995 (no card)]
cited_by: []
```

**Problem and contract.** The parallel disk model: N items, internal memory M, block B,
D disks. Bounds in I/Os: Scan(N) = N/(DB), Sort(N) = (N/DB)·log_{M/B}(N/B).

**How it works / results.** Table 9.1: list ranking Θ(Sort(V)); connected components and
spanning forests near Sort(E) (deterministic bounds with log factors); maximal
independent set and matching Θ(Sort(E)) or O(Sort(E)). Table 9.2: undirected BFS and
SSSP need `O(√(V·e) + Sort(E) + SF(V,E))` and worse — substantially harder than sorting.
Ch. 9 also notes the functional, scan-based style of Abello et al., which "permits
checkpointing to increase reliability".

**Limits.** Asymptotic bounds; constants and modern NVMe random access (where a 4 KiB
random read is cheap) change the practical picture.

**Takeaways for Everygraph.**
1. *Kernels differ in what the fully external regime costs.* PageRank and min-label WCC
   cost a scan plus a sort-like routing per iteration; BFS and SSSP with external node
   state have no sort-like bound. A fully external BFS or SSSP should not be promised.
   Where: the m9-07 design note (state which kernels the regime covers).
2. *Several drives:* disk striping is optimal for sorting up to constant factors (Ch. 3),
   which supports treating D NVMe drives as one striped device in the cost model.
3. Scan-based phases with no side effects are the natural checkpoint units (Ch. 9) —
   relevant to m9-18.

**Safe claims and do-not-claim.** Safe: the bounds in Tables 9.1–9.2. Do not claim they
predict times on NVMe.

**Citation leads.** Chiang et al. SODA 1995 (time-forward processing); Munagala–Ranade
and Mehlhorn–Meyer BFS; Abello, Buchsbaum, Westbrook (functional EM graph algorithms).

**Decision proposed.** adopt (as the reference for which kernels the fully external
regime may cover).

## webdatacommons-2012-hyperlinkgraph

```yaml
title: "Web Data Commons — Hyperlink Graphs, 2012-08 release: download page"
authors: Web Data Commons (University of Mannheim)
year: 2012
venue: dataset page https://webdatacommons.org/hyperlinkgraph/2012-08/download.html
doi: none
record: web page, read 2026-11-30
fulltext: https://webdatacommons.org/hyperlinkgraph/2012-08/download.html
local: none
read: full
read_parts: [download page: graphs, formats, sizes, terms]
retrieved: 2026-11-30
area: r8-scale
cites: [meusel-2015-webstructure]
cited_by: []
```

**What it offers.** Page graph (3.5 B pages, 128 B links), subdomain/host, first
subdomain, and PLD graphs, as gzip index + arc files. Sizes: page graph index 45 GB,
arcs 331 GB; host 832 MB + 9.2 GB; first subdomain 757 MB + 8.7 GB; PLD 297 MB + 2.8 GB.
The page graph also comes in WebGraph BV form: `network.graph` 52 GB, `.offsets` 4 GB.
Ranking files (harmonic centrality, in-degree, Katz, PageRank) for hosts.

**Terms.** The data is under the Common Crawl terms of use; the extraction framework is
Apache-licensed.

**Takeaways for Everygraph.** For m9-14: the BV form (56 GB) is the cheapest download and
needs the webgraph-rs feature to convert; the arc files (376 GB gz) need our text ingest
at 128.7 B rows. The host-graph ranking files give an external check for our host-graph
PageRank and harmonic centrality (different semantics must be checked first).

**Safe claims and do-not-claim.** Safe: the sizes as listed. Do not claim the ranking
files use our PageRank definition.

**Citation leads.** Common Crawl host and domain graphs of later years (data pages).

**Decision proposed.** adopt (as the m9-14 data source; host graph first).

## young-1974-checkpoint

```yaml
title: "A first order approximation to the optimum checkpoint interval"
authors: John W. Young
year: 1974
venue: Communications of the ACM 17(9):530–531
doi: 10.1145/361147.361115
record: crossref:10.1145/361147.361115
fulltext: owner download 2026-11-30 (ACM DL)
local: /home/tux/graphlab/papers/r8-scale/1974-young-checkpoint.pdf sha256:341e601e1b92413c0dab06a6cd34263f5d24fbc5498085caee9ada886b36581b
read: full
read_parts: [whole note (2 pages), Fig. 1, the derivation and the worked example]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [daly-2006-checkpoint]
```

**Problem and contract.** The interval T_c between checkpoints that minimises the
expected time lost to failures, when each checkpoint costs T_s, failures are Poisson with
mean time T_f = 1/λ, a failure is seen at once, and the job restarts from the last
checkpoint. No restart overhead is modelled.

**How it works.** The time lost per failure is the checkpoints taken before it plus the
rerun since the last one. Summing over the exponential density gives
T_l = 1/λ + T_s / [1 − e^{λ(T_c+T_s)}]. Setting dT_l/dT_c = 0 and expanding the
exponentials to second order gives T_c² = 2·T_s·T_f − T_s²; dropping T_s² as second order
gives **T_c = √(2·T_s·T_f)**.

**Results, with their conditions.** Worked example: an IBM 360/50 with T_f = 14.72 h and
T_s = 15 s gives T_c ≈ 21 min. Young notes the optimum is a design goal: when
checkpoints can only fall at job-step ends, the interval is met approximately.

**Limits.** First order only; assumes T_s ≪ T_f; restart time is zero; failures are
independent of the checkpoint itself.

**Takeaways for Everygraph.**
- *Attribution.* The rule √(2δM) is Young's; the "− δ" correction and the higher-order
  terms are Daly's (`daly-2006-checkpoint`). The r8 synthesis § 6 text now says so.
- *"Approximate is fine" is in the primary source.* Young already accepts checkpoints
  only at natural boundaries (job steps). This supports Everygraph's rule "snapshot at
  a phase or iteration boundary near the interval", never mid-iteration. Where: m9-18,
  m2-13. Cost: none. Test: the planned resume test.

**Safe claims and do-not-claim.** Safe: "Young (1974) derived T_c ≈ √(2·T_s·T_f) by
dropping second-order terms." Do not attribute the − δ term or the restart-time result
to Young.

**Citation leads.** Daly 2006 (carded); Jasper 1969 (Young's only reference).

**Decision proposed.** adopt (attribution and boundary rule; the formula was already
adopted through Daly).

## yu-2021-dfograph

```yaml
title: "DFOGraph: An I/O- and communication-efficient system for distributed fully-out-of-core graph processing"
authors: Jiping Yu, Wei Qin, Xiaowei Zhu, Zhenbo Sun, Jianqiang Huang, Xiaohan Li, Wenguang Chen
year: 2021
venue: PPoPP 2021 (read as arXiv v1)
doi: 10.1145/3437801.3441622
arxiv: 2101.06911
record: arXiv:2101.06911
fulltext: https://arxiv.org/abs/2101.06911
local: /home/tux/graphlab/papers/r8-scale/2021-yu-dfograph.pdf sha256:312ae50383b22ab333ba2dbe2462e5526bc01c7005f9e9d7431122558d740156
code: none checked
read: full
read_parts: [abstract, §1–7, Tables 1–7 (captions and text; cell values not extracted), Figs. 1–6; full read 2026-11-30 (continuation round)]
retrieved: 2026-11-30
area: r8-scale
cites: [kumar-2016-gstore]
cited_by: []
```

**Problem and contract.** Distributed and single-machine graph processing where neither
edges nor vertex data fit in memory (fully out of core), with NVMe SSDs.

**How it works.** Push-mode vertex programs. Vertices are cut into column batches per
node; an active source pushes messages that are filtered and buffered per destination
batch, then applied batch by batch. Sparse edge chunks use DCSR (doubly-compressed rows)
to avoid per-vertex offsets in near-empty chunks. Each batch applies its messages on one
thread, in a fixed order of source nodes (§4, "Data contention").

**How messages are sized.** A message is one per active source and destination
partition, filtered so that a node receives only sources with an edge into it, then
dispatched to the destination batches that need it (push or pull dispatching, chosen by
cost, §4.3). So the spill is per distinct (source, destination batch) pair, not per edge;
the apply step reads the batch's edges. Pull mode is rejected out of core: it doubles the
working set and its random external reads cost more than push synchronisation (§2.1).
Batch size: vertex data of one batch × T threads < half the memory (§2.2); the best was
2T–4T batches per node (Fig. 6).

**Checkpointing.** With checkpoints on, vertex-array blocks are never overwritten: each
`Process` call writes new blocks and keeps the latest location per batch, with reference
counts for 1–2 old versions. A failure loses at most one call. The authors state that this
adds no I/O, because an out-of-core system writes the batch anyway (§3.2, Fig. 4).

**Results, with their conditions.** AWS i3en.3xlarge: 12 threads, 93.2 GB RAM, one NVMe
at 2 GB/s, 25 Gbps (§5).
- *mmap thrashes even at a small overshoot.* KRON-34 (17.2 B vertices, 68.7 B edges), four
  nodes, vertex data 128 GB against 96 GB of memory: without batching (vertex arrays
  memory-mapped, atomics) one PageRank iteration did not finish in 6 hours; with batching
  it took 23 minutes (> 15.48×). With enough memory, batching cost 8% (§5.4, Table 6).
- One machine: > 2.52× GridGraph and 1.06× FlashGraph (geometric means, Table 4);
  uk-2014 PageRank 1.95× GridGraph and 1.54× FlashGraph; uk-2014 BFS 0.64× FlashGraph
  (full active-bitmap scans). GridGraph finished only PageRank on uk-2014 (~2,500
  iterations needed for the others). FlashGraph failed to preprocess uk-2014 in 93 GB and
  hung on some runs.
- Eight nodes: 21% of Gemini's speed where Gemini fits; KRON-38 (2 TB vertex data, 746 GB
  aggregate memory) one PageRank iteration in 7.36 h after 6.51 h of preprocessing; Chaos
  did not finish in 24 h (§5.2).

**Limits.** Push only; full bitmap scans hurt sparse frontiers; slower than in-memory
systems when the data fits; ~3,000 lines of C++, no code released that we checked.
Single-machine numbers come from one instance with one NVMe.

**Takeaways for Everygraph.**
1. *Explicit batching, not mmap, is the fully external mechanism.* A 1.33× overshoot of
   memory turned one iteration from 23 minutes into more than 6 hours. This is the same
   failure as our L6 (Mapped regime without a thrash guard). Where: M3-30 thrash guard
   (#296), the m9-07 note. Test: our Mapped PageRank on a directed graph whose state is
   1.3× the `MemoryMax`, against the streamed regime.
2. *Spill sized per (source, destination batch) pair.* The fair spill cost for m9-07 is
   the pair count p, not m (synthesis § 2; E3 measures p).
3. *Copy-on-write state blocks give resume for free in an external regime.* Where: m9-18
   and the resume classes of synthesis § 6. Conditions: only when the state is written
   per batch anyway; in RAM a snapshot still costs n·w bytes.
4. *Sparse chunks need doubly compressed offsets* (DCSR when |V_src|/|E| > 32, §4.1).
5. A single thread per destination batch with a fixed source order gives a deterministic
   apply order for free (§4, "Data contention").

**Safe claims and do-not-claim.** Safe: "with vertex data 1.33× the memory, memory-mapped vertex arrays did not finish one PageRank iteration in 6 hours, while batching took 23 minutes (Yu et al. 2021, Table 6)". Do not claim the ratios as single-machine results on our hardware; most are four- or eight-node runs.

**Citation leads.** Chaos (SOSP 2015), HybridGraph, GraM; TurboGraph++ (SIGMOD 2018,
missing).

**Decision proposed.** adopt (batching over mmap as the fully external mechanism; copy-on-write state blocks for resume in that regime); monitor the rest.

## zhang-2015-polymer

```yaml
title: "NUMA-aware graph-structured analytics"
authors: Kaiyuan Zhang, Rong Chen, Haibo Chen
year: 2015
venue: PPoPP 2015, pp. 183–193
doi: 10.1145/2688500.2688507
record: crossref:10.1145/2688500.2688507
fulltext: https://ipads.sjtu.edu.cn/_media/publications/polymer-ppopp15.pdf (author copy, fetched by the coordinator into papers/found)
local: /home/tux/graphlab/papers/r8-scale/2015-zhang-polymer.pdf sha256:278ff9d952286361f0b7c5a85b6bf4720821aa6d605b3656a7713137e885fc96
code: https://github.com/realstolz/polymer (not cloned)
read: full
read_parts: [§1–8, Tables 1–6 (captions and text), Figs. 1–10]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [malicevic-2017-multicore]
```

**Problem and contract.** In-memory, synchronous vertex-centric analytics (Ligra's
EdgeMap/VertexMap, push and pull) on multi-socket servers. Same results as Ligra; PageRank
pushes with atomic adds, so the sum order is not fixed.

**How it works.**
- *Microbenchmarks first* (§2.2, Figs. 3–4, 80-core Intel, 8 sockets, twisted hypercube):
  one hop costs about 2× local latency, two hops about 3×. Sequential remote reads have
  2.92–6.85× the bandwidth of random reads, local or remote (random local 720 MB/s,
  sequential two-hop 2,101 MB/s). Interleaved access is slower than one-hop remote access.
- *Placement by access pattern* (§4.2, Table 1): vertices are cut into one range per NUMA
  node, edges are balanced per node (vertex-cut style, §5). Topology is allocated by the
  threads of the owning node. Application data (ranks) is one contiguous virtual array
  whose physical pages lie on the owning nodes. Per-iteration runtime state (frontiers)
  is allocated per node behind a lock-free lookup tree.
- *Agents* (§4.3): each node holds immutable replicas of remote vertices' topology (edge
  start, degree), so a node runs the computation of its own edges for every source. Push
  mode turns global random writes into global sequential reads plus local random writes.
  Mutable vertex data is never replicated.
- Hierarchical user-level barrier (§5); adaptive bitmap/queue frontiers per node.

**Results, with their conditions.** 80-core Intel (8 × E7-8850, 128 GB per socket, no
hyper-threading); a 64-core AMD machine (8 memory nodes) for scaling. Algorithm time; the
first five iterations for PageRank, SpMV, BP (§6).
- PageRank on Twitter scales 12.1× from one to eight sockets (Intel) and 6.01× (AMD). At
  eight sockets it beats Ligra 2.84×, X-Stream 5.45× and Galois 2.19× (Fig. 7). On one
  socket it is equal to or slower than the others.
- Largest gains over Ligra on the synthetic powerlaw graph (18.9× PR, 17.3× SpMV, 3.80×
  BP), from load balance rather than placement (Table 3).
- Traversals (BFS, CC, SSSP) gain little: few active vertices per iteration (Table 3,
  Fig. 9).
- Memory: peak +< 30% over Ligra, 38.3% on roadUS; about 80% of the extra is agents
  (Table 5).
- Barrier: 6,182 µs pthread, 612 µs hierarchical, 8 µs user-level hierarchical at eight
  sockets (Fig. 10a).

**Limits.** Construction and partitioning time are not in the reported times;
`malicevic-2017-multicore` shows that end to end, NUMA-aware partitioning pays only for
long dense kernels on ≥ 4 nodes and hurts BFS. One real graph (Twitter) for the scaling
figures. 8-socket machines with two-hop topologies are rarer today than 2-socket servers;
the measured gains grow with socket count, so the 2-socket gain is the relevant number,
and Fig. 7 does not isolate it in the text. Atomic push sums are not deterministic.

**Takeaways for Everygraph.**
1. *The NUMA gain is real for dense iterative kernels on many sockets, and small for
   traversals.* This agrees with `malicevic-2017-multicore`; the two differ on whether
   the construction cost is paid back. Where: synthesis § 3. Conditions: ≥ 4 NUMA nodes,
   many iterations. Cost: a node-partitioned layout and a balanced edge cut. Alternative:
   interleave (the default proposed). Test: E5 (rented 2- and 4-socket servers).
2. *Contiguous virtual array, physical pages placed per owner* is the mechanism for
   state: no indirection in the kernel, placement by `mbind` per range. This fits the
   per-node array type with a placement property (synthesis § 3) and needs no change to
   kernel code.
3. *Per-node work split by source edges keeps our pull order.* Our pull sums each
   destination's list in a fixed lane order (D14). Polymer's push with atomics would
   break that; its placement does not need push. Use placement, not the push form.
4. *User-level hierarchical barriers* matter at many sockets (6 ms per pthread barrier
   at 8 sockets). Our pool's barrier cost on a multi-socket machine is unmeasured; E5
   should record it.

**Safe claims and do-not-claim.** Safe: "on an 8-socket Intel server, NUMA-aware placement
with topology replicas scaled PageRank on Twitter 12.1× from one to eight sockets and beat
Ligra by 2.84× (Zhang et al. 2015, Fig. 7), algorithm time only". Do not claim an
end-to-end gain, a gain on 2-socket machines, or a gain for BFS.

**Citation leads.** Gemini (OSDI 2016) and GraphGrind (ICS 2017), both NUMA-aware
successors (r2-kernels); Carrefour (ASPLOS 2013); Imitator (replication for fault
tolerance); Malicevic 2017 (the end-to-end critique).

**Decision proposed.** experiment (E5): placement by owner range for state as one
placement option of the per-node array type; no node-partitioned graph layout before E5.
