# r1-ooc: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## chen-2025-acgraph

```yaml
title: "ACGraph: An Efficient Asynchronous Out-of-Core Graph Processing Framework"
authors: Dechuang Chen, Sibo Wang, Qintian Guo
year: 2025
venue: PACMMOD 3(6), art. 290 (SIGMOD 2026)
doi: 10.1145/3769755
arxiv: 2511.07886
fulltext: https://arxiv.org/abs/2511.07886
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/acgraph-2511.07886.pdf sha256:ca3f97983b29b92e3628741eaed91dd0329da84742910905f977b219117d62ea
code: https://github.com/CUHK-DBGroup/ACGraph (no licence file, per the earlier review)
record: S2:e600c867fdc7896485e391b00e2da1c84a916727
read: full
read_parts: [all 27 pages of arXiv v1: §§ 1–8, Algorithms 1–3, Tables 1–2, Figs. 1–17 (bar values on log scales not quoted)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, kim-2022-blaze, papon-2024-cave, liu-2017-graphene, wang-2026-chunkgraph, yang-2024-seraph, yang-2024-grafu]
cited_by: [liao-2026-kedagraph]
```

**Problem and contract.** Semi-external processing on one SSD with little memory, with
asynchronous execution for algorithms that converge under any order (BFS, WCC by label
propagation, 10-core, SSPPR and PageRank by forward push), and a synchronous mode (MIS).

**How it works.** 4 KiB blocks are the scheduling unit; a worklist with a queue of cached
blocks served before a priority queue of uncached ones; a block whose vertices are
reactivated while in memory is processed again at once (§ 4.1–4.2). io_uring, the executor
threads also issue I/O ("adaptive thread distribution", § 4.5). Hybrid storage: lists of
degree ≤ 2 stored in memory with no extra metadata, by reordering and "virtual vertices"
(§ 5.2).

**Results, with their conditions.** 2 × Xeon Gold 5218 (64 threads), 377 GB, one 1 TB PCIe
SSD (6 GB/s), kernel 5.8, `O_DIRECT`, 3 runs, end-to-end time including loading; 256 MB pool
for all systems. **§ 3.1, Fig. 2:** with synchronous WCC, Belady's OPT, a near-OPT policy and
LRU differ by under 0.7% in bytes read, and a pool of 20% of the graph cuts reads by only
about 10% ("disk read reduction scales near-linearly with cache pool size"); for synchronous
BFS, OPT at 20% cuts reads by 25–29%. § 3.2: synchronization stalls: Blaze averages 2.4 GB/s
against a 4.1 GB/s peak, CAVE 0.27 against 2.3 GB/s. Speed-ups over Blaze up to 15.21×
(k-core), over CAVE up to 12.34× (Fig. 8); Galois in memory 1.13–3.51× faster than ACGraph
(BFS, WCC, k-core, PR), with Galois's load time excluded. Read inflation 4.8 bytes per edge on
Friendster BFS against a 4-byte minimum (Fig. 10). MIS (synchronous): 2.0–2.3× over Blaze
with equal I/O volume, from the pipeline alone (§ 6.4). Pool 1–16% of the graph: flat
(Fig. 14); "insensitive to cache pool size once it exceeds a modest threshold (e.g., 40 MB)".

**Limits.** Asynchronous results are order-dependent for sums (PageRank by push) and the
paper's "PageRank" is forward push to r_max = 10⁻¹⁰, not power iteration. No licence file.

**Takeaways for Everygraph.**
- **Fig. 2 is direct evidence for synthesis § 2.2 lesson 1 and T5:** for whole-graph passes
  the replacement policy does not matter, and bytes fall about linearly with the resident
  share, as `(1 − f)` predicts.
- The pipeline (I/O issued by the compute threads, no barrier stall) gave 2.0–2.3× at equal
  bytes in synchronous MIS: an upper reference for what overlap (H2) can give on a
  frontier kernel, on their machine.
- Tiny lists resident with the index: same idea as ChunkGraph (§ 2.4 candidate).
- The handoff's "about 20–25 s on Friendster PageRank" is a forward-push run read off a
  log-scale chart: not comparable and not quotable (synthesis § 9).

**Safe claims and do-not-claim.**
- Safe: in ACGraph's trace study of synchronous WCC, OPT, LRU and a near-OPT policy differed
  by under 0.7% in bytes read, and a 20% pool cut reads by about 10%.
- Do not claim: a time in seconds for ACGraph on Friendster; that it computes PageRank by
  power iteration.

**Citation leads.** Blaze, CAVE, Galois; forward-push PPR; KLA; io_uring studies (Jasny'26).

**Decision proposed.** evidence for T5 and H2; tiny-list residency to the § 2.4 experiment;
asynchronous mode rejected for order-sensitive kernels (D14).

## chi-2016-nxgraph

```yaml
title: "NXgraph: An Efficient Graph Processing System on a Single Machine"
authors: Yuze Chi, Guohao Dai, Yu Wang, Guangyu Sun, Guoliang Li, Huazhong Yang
year: 2016
venue: ICDE 2016 (read as arXiv 1510.06916v1)
doi: 10.1109/ICDE.2016.7498258
arxiv: 1510.06916
fulltext: https://arxiv.org/abs/1510.06916
local: /home/tux/graphlab/papers/r8-scale/2016-chi-nxgraph.pdf sha256:a44e202c1e7c24c64d2b884bf1ae5a74b491634491449c3ce8bd15604d3e532a
code: not checked
record: S2:354e6fb778152ad9db706354a1d1d02284a62587
read: full
read_parts: [the whole arXiv v1 text: §§ I–VI, Tables I–VI, Figs. 1–12 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: []
```

**Problem and contract.** Synchronous vertex programs on one machine with a memory budget,
graph larger than memory; vertex intervals and destination-sorted sub-shards (DSSS) on disk.

**How it works.** P intervals, P² sub-shards; edges in a sub-shard sorted by destination,
then source, so each thread owns a range of destinations and needs no lock (§ III-D).
Three update strategies chosen **from the memory budget B_M** (§ III-B):
- SPU: two copies of all intervals in memory; "if there are still memory budget left,
  sub-shards will also be actively loaded from disk to memory". Reads per iteration
  `m·B_e + 2n·B_a − B_M` when `2n·B_a < B_M < 2n·B_a + m·B_e`, and 0 above.
- DPU: intervals on disk; per sub-shard "hubs" of partial sums written in a ToHub phase
  (by rows) and folded in a FromHub phase (by columns).
- MPU: Q = B_M ÷ (2n·B_a) × P intervals resident and handled as in SPU; only the
  (P − Q)² sub-shards between non-resident intervals go through hubs. MPU becomes SPU or
  DPU at the two ends. Table II gives the read and write bytes of each strategy.
§ III-C compares MPU with the TurboGraph/GridGraph strategy of reloading interval pairs:
for Yahoo-web (n = 720 M, m = 6.63 G) MPU moves less data at every budget up to 2n·B_a
(Fig. 6, model only).

**Results, with their conditions.** Hexa-core i7, 8 × 8 GB DDR4, two 128 GB SSDs in RAID 0;
PageRank 10 iterations unless said. Twitter PageRank time saturates at about 10 GB of
memory, "approximately the point when all intervals and sub-shards are loaded"; Yahoo-web
at about 40 GB (§ IV-C, Fig. 9). SPU always beats DPU, by about 2–3× (§ III-B, Fig. 8).
Destination-sorted fine-grained parallelism beats source-sorted coarse-grained (Table IV).
The comparison tables against VENUS, GridGraph, X-Stream, MMAP and PowerGraph (Tables V–VI)
use numbers **quoted from other papers on other machines**.

**Limits.** The authors could not stop the page cache from using free memory, so the
budget runs are not clean ("we will always specify the maximum memory budget possible",
§ IV). TurboGraph ran on Windows with a different memory setup. Fig. 9 values are read off
plots.

**Takeaways for Everygraph.**
- A 2016 system already chose its strategy **and its resident fraction** from the budget:
  SPU's read volume `m·B_e − (B_M − 2n·B_a)` is our `(1 − f)·S` with f the budget left
  after the state (synthesis § 2.3). Independent support for T5's design, from a group
  outside the LOSC/GraphSD lineage.
- MPU is the fully external analogue for #114: keep as many vertex intervals resident as
  the budget allows and send only the rest through partial-sum hubs. Hubs fold partial sums
  in a fixed column order, which can keep sums deterministic.
- Its time curve confirms only "more memory helps until everything fits"; it gives no
  shape between the ends on a clean budget.

**Safe claims and do-not-claim.**
- Safe: NXgraph picks SPU, DPU or a mix by the memory budget and loads extra sub-shards
  into leftover memory; its read model is linear in the leftover budget.
- Do not claim: its speed-ups over VENUS, GridGraph or PowerGraph as measured comparisons;
  they are quoted numbers from other machines.

**Citation leads.** VENUS (ICDE'15); TurboGraph (KDD'13); GridGraph; FPGP/ForeGraph (same
group, FPGA).

**Decision proposed.** evidence for T5 (resident fraction sized by the budget) and for
#114 (MPU as a model of partial residency in fully external runs).

## crotty-2022-mmap

```yaml
title: "Are You Sure You Want to Use MMAP in Your Database Management System?"
authors: Andrew Crotty, Viktor Leis, Andrew Pavlo
year: 2022
venue: CIDR 2022 (CC BY 4.0)
doi: none (CIDR)
fulltext: https://www.cidrdb.org/cidr2022/papers/p13-crotty.pdf
local: /home/tux/graphlab/papers/io-memory/2022-crotty-mmap-dbms.pdf sha256:5987a4221959b0319a45a54bada972f260f23c7be846cf5537b1c261d8e7ce80
code: https://github.com/viktorleis/mmapbench (named by the authors; not read)
record: pending (Semantic Scholar and OpenAlex rate-limited on 2026-11-30; DBLP behind a bot check); bibliographic data from the paper's own first page
read: full
read_parts: [§§ 1–6, Table 1, Figs. 1–4; reference list skimmed]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [kuiper-2024-aggregation, leis-2023-vmcache]
```

**Problem and contract.** Whether a data system that must work beyond memory should let
the OS page cache manage its file I/O through `mmap`, instead of its own buffer pool.
Read-only workloads in the experiments, the best case for `mmap`.

**How it works.** A position paper with one experiment. It lists four problems: no
transactional safety (the OS may write dirty pages at any time, § 3.1); I/O stalls (no
asynchronous reads; any access may fault, § 3.2); error handling (checksums on every
access, `SIGBUS`, § 3.3); and performance (§ 3.4): page-table contention, one `kswapd`
thread for eviction, and TLB shootdowns on eviction. `MADV_NORMAL` reads 16 pages ahead
and 15 behind on a fault (§ 2.2).

**Results, with their conditions.** AMD EPYC 7713 (64 cores), 512 GB with 100 GB for the
page cache, 10 × Samsung PM1733 (7 GB/s each), Linux 5.11, block devices, fio `O_DIRECT`
as the baseline (§ 4). Random 4 KiB reads over 2 TB, 100 threads (Fig. 2): fio near
900 K reads/s; `mmap` similar until the page cache fills (about 27 s), then near zero for
about 5 s, then about half of fio with `MADV_RANDOM`; TLB shootdowns grow with eviction.
Sequential scan (Figs. 3–4): on one SSD `mmap` drops once the cache fills (about 17 s);
on 10 SSDs fio is about 20× faster, and `mmap` does no better than with one SSD. Summary:
"mmap is 2–20× worse than fio" once eviction starts (§ 4.2).

**Limits.** Read-only microbenchmarks; one machine; no graph workload; no comparison
with buffered `pread` (the page cache without `mmap`), which is our product's mode.

**Takeaways for Everygraph.**
- The mapped regime (#45) is safe only while the mapped data fits the memory left (the
  authors' own "maybe use mmap" case: the working set fits and the workload is read-only,
  § 6). Beyond that, eviction is single-threaded and costs TLB shootdowns. This supports
  #296 (refuse or switch when the mapped regime thrashes) and synthesis § 4 (switch to
  the streamed regime between passes). Where: #45, #296.
- It is consistent with P1/P3 (synthesis § 1.6): the cost of going through the page
  cache under a memory limit is CPU in the kernel, not the drive. Our measurement is of
  buffered `pread`, not `mmap`; the paper measures `mmap`; neither measures the other.
- Cheapest test: synthesis § 4's experiment (mapped Friendster PageRank at 8 GiB, with
  and without a switch after pass 1).

**Safe claims and do-not-claim.**
- Safe: on the authors' 64-core machine with fast NVMe, `mmap` reads fell to 2–20× below
  `O_DIRECT` once the page cache had to evict, for random reads and for scans.
- Do not claim: that buffered `pread` has the same limits (not measured there); any
  number for one consumer NVMe drive; anything about writes.

**Citation leads.** vmcache (Leis et al., SIGMOD'23, card `leis-2023-vmcache`); FastMap
(Papagiannis et al., ATC'20, "Optimizing memory-mapped I/O for fast storage devices",
found in the citation graph); Aquila ("Memory-mapped I/O on steroids", EuroSys'21); TileDB
and SingleStore reports in § 2.3.

**Decision proposed.** adopt as evidence for #296 and for keeping the mapped regime to
the "fits in what is left" case.

## didona-2022-storageapis

```yaml
title: "Understanding Modern Storage APIs: A systematic study of libaio, SPDK, and io_uring"
authors: Diego Didona, Jonas Pfefferle, Nikolas Ioannou, Bernard Metzler, Animesh Trivedi
year: 2022
venue: SYSTOR 2022
doi: 10.1145/3534056.3534945
fulltext: https://doi.org/10.1145/3534056.3534945 (copy from the earlier review)
local: /home/tux/graphlab/papers/io-memory/2022-didona-storage-apis.pdf sha256:e2ef172b4127e5ef24a5ce9c1e5aec021edaeb501bd4c26fb05c212ce1065ad0
code: none
record: S2:db27308e5b19f75c32a22a07283aa136fcbf1179 (DBLP conf/systor/DidonaPIMT22)
read: full
read_parts: [§§ 1–5, Table 1, Figs. 1–5; reference list skimmed]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [jasny-2026-iouring]
```

**Problem and contract.** Which Linux storage API reaches the device's rate with the least
CPU: libaio, io_uring in three modes (interrupts; completion polling `iou+p`; kernel
submission polling `iou+k`) and SPDK. 4 KiB random reads, `O_DIRECT`, raw block devices,
fio.

**How it works.** Microbenchmarks: one drive with one or two cores and queue depths 1–128
(Fig. 2); system calls per I/O (Fig. 3); five drives with a varying number of cores
(Fig. 4); 1–20 drives with two cores per drive (Fig. 5).

**Results, with their conditions.** 2 × Xeon E5-2630 (20 cores, no HT), 128 GiB, 20 ×
Intel DC P3600 (320 K random-read IOPS each), Linux 5.13 (Table 1). One drive, one core:
SPDK 305 K IOPS, best io_uring 171 K, libaio 145 K; `iou+k` only 13 K because its kernel
poller shares the one core (median latency 8 ms). Two cores: SPDK 313 K, `iou+k` 260 K,
libaio 150 K (§ 3.1). Only SPDK saturates the drive with one core; the others are
CPU-bound. `iou+k` needs about two cores per drive; without them it falls below libaio
(§ 3.2–3.3). At 20 drives SPDK leads the second best by up to 50%.

**Limits.** Small random reads only; no file system; no application; an older drive
(320 K IOPS) than ours.

**Takeaways for Everygraph.**
- Our streamed regime reads large sequential windows (up to 8 MiB), where the per-I/O
  system-call cost is small: P1 measured 0.07 core-s of system time per GB with
  synchronous direct `pread` (synthesis § 1.6). So the API choice does not matter for
  the scans; it matters for the random phases (Leiden level 0, on-demand reads, the
  block cache's `ReadPool`), where requests are 4 KiB to a few pages. Where: #240, m2-02
  follow-ups.
- Kernel submission polling is a trap on a machine whose cores all compute: it needs
  spare cores. Completion polling or plain io_uring is the safe default.
- Cheapest test: the random-read probe of #263 (closed) with io_uring against `pread`
  workers at the block cache's request size, before any change.

**Safe claims and do-not-claim.**
- Safe: for 4 KiB random reads, the per-I/O CPU cost of the API decides throughput on
  fast NVMe; libaio and interrupt-driven io_uring were CPU-bound on one core.
- Do not claim: anything about large sequential reads; the numbers on our drive.

**Citation leads.** Jasny et al. (io_uring in DBMSs, card `jasny-2026-iouring`); Haas
and Leis, "What modern NVMe storage can do" (2023, local copy); Ren and Trivedi, storage
stacks (2023, local copy).

**Decision proposed.** monitor: relevant only when a random-read phase becomes
I/O-API-bound.

## duckdb-2026

```yaml
title: DuckDB memory management (buffer pool, temporary memory manager, external aggregation)
authors: DuckDB Foundation and contributors
year: 2026
venue: software
doi: none
fulltext: https://github.com/duckdb/duckdb ; https://duckdb.org/2024/07/09/memory-management ; https://duckdb.org/docs/2.0/guides/troubleshooting/oom_errors.html
local: /home/tux/graphlab/scratch/competitors/duckdb
code: https://github.com/duckdb/duckdb @ 16b8f5f14f8b29c274f8f79a7970d17c27d85c67 (MIT)
record: software, no scholarly record; the papers are kuiper-2024-aggregation and kuiper-2025-hashjoin
read: code
read_parts: [src/include/duckdb/storage/temporary_memory_manager.hpp, src/storage/temporary_memory_manager.cpp l. 100–354, src/include/duckdb/storage/buffer/buffer_pool.hpp, src/storage/buffer/buffer_pool.cpp l. 300–371, src/execution/radix_partitioned_hashtable.cpp l. 125–335 (by grep), blog post 2024-07-09, OOM guide]
retrieved: 2026-11-30
area: r1-ooc
cites: [kuiper-2024-aggregation, kuiper-2025-hashjoin]
cited_by: []
```

**Problem and contract.** Run analytical queries whose intermediates may exceed memory,
under one `memory_limit` (default 80% of RAM, per the blog post), without a performance
cliff at the limit. No determinism across budgets is promised. Operators that cannot spill
still fail with an out-of-memory error mid-query (OOM guide: `string_agg`, aggregates with
`ORDER BY`, queries with many blocking operators).

**How it works.**
- *One pool for everything.* `BufferPool` holds persistent pages and temporary buffers
  under one limit. Persistent pages "are kept in memory as much as possible" and are
  evicted without a write (blog). Eviction queues are ordered by kind: block and external
  file buffers in 1 queue, managed (temporary) buffers in 6, tiny buffers in 1
  (`buffer_pool.hpp`, `MANAGED_BUFFER_QUEUE_SIZE = 6`). A buffer's
  `eviction_queue_idx` picks its queue, so an operator can mark some buffers to leave
  first (`buffer_pool.cpp` `GetEvictionQueueForBlockMemory`, l. 352–371).
- *A central split among memory-hungry operators.* Each operator registers a
  `TemporaryMemoryState` with a remaining size (what it would need to stay in memory), a
  minimum reservation and a materialization penalty. The default minimum is the smaller
  of 512 blocks per thread and 1/16 of memory (`temporary_memory_manager.hpp`).
  `UpdateState` (l. 117–158) gives a state its whole remaining size when the sum of all
  states fits; otherwise `ComputeReservation` (l. 214–323) distributes free memory
  greedily in 5n steps to the state with the lowest derivative of a cost function. The
  cost is (Σ penalty·(1 − res/size)) × (1 − geometric mean of res/size)
  (`ComputeDerivatives`, l. 186–212). Caps: at most 90% of the limit, at most 90% of the
  free memory per state, and room left for 8–32 minimum reservations of other states.
- *Operators react at their sync points.* The hash aggregate sets a reservation floor
  from its partition count; when it must go external it raises its radix bits (more,
  smaller partitions) and multiplies its minimum reservation
  (`radix_partitioned_hashtable.cpp` `SetRadixBitsToExternal`, `SetRadixBitsInternal`,
  l. 257–301). Unpinned buffers stay in memory until the pool needs the space; only
  then are they written.

**Results, with their conditions.** The code has no numbers. The papers (cards
`kuiper-2024-aggregation`, `kuiper-2025-hashjoin`) carry the evaluation.

**Limits.** Mid-query failure for non-spilling operators. The cost function is a
heuristic with no published evaluation of its own (none found in the code comments or
the blog). Re-balancing happens only when an operator calls `UpdateReservation`.

**Takeaways for Everygraph.**
- *Residency in the ledger, kept as much as possible* (synthesis § 2): replaces the page
  cache's implicit residency for the streamed regime. Where: #45, #46. Helps when the
  model's f* > 0 (slow drives, cheap kernels). Cost: a resident `Source` wrapper, about
  100–200 lines (estimate). Risk: low for results. Test: synthesis E-R2.
- *Eviction order clean before dirty* (synthesis § 3): cache frames and resident records
  before spill buckets. Where: #60, #178's cache, the planner. Test: the Leiden split
  experiment of § 3.
- *Operators state curves, a central policy splits*: the architecture shape for a
  planner-owned split (r11-architecture). Our phases are known in advance, so the split
  can be done at plan time and recorded, keeping "refuse before work".
- Licence: MIT; ideas only, no code copied.

**Safe claims and do-not-claim.**
- Safe: DuckDB keeps persistent pages and temporary buffers under one limit, evicts by
  kind, and splits memory among operators with a cost function (files and lines above).
- Do not claim: that DuckDB never fails out of memory (its own guide lists cases); that
  its split is optimal; that its behaviour is deterministic across budgets.

**Citation leads.** Kuiper'24 and Kuiper'25 (cards); DuckDB sorting (Kuiper'23, earlier
review); Umbra's variable-size pages (Neumann'20); Velox arbitration (Pedreira'22);
DataFusion `MemoryPool` and `FairSpillPool` (not read); Polars streaming engine (not read).

**Decision proposed.** adopt the principles (one limit, residency in the ledger, eviction
by kind, central split); experiment for the residency (E-R1, E-R2).

## fan-2015-caseagainst

```yaml
title: "The case against specialized graph analytics engines"
authors: Jing Fan, Adalbert Gerald Soosai Raj, Jignesh M. Patel
year: 2015
venue: CIDR 2015
doi: none (CIDR)
fulltext: https://www.cidrdb.org/cidr2015/Papers/CIDR15_Paper20.pdf
local: /home/tux/graphlab/papers/r1-ooc/2015-fan-caseagainst.pdf sha256:b93099f6d9014138dc80db0d84661f2f1a4797bdc6903762e98a64ccda8a5451
code: none
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 10 pages: §§ 1–7, Tables 1–5, Figs. 1–4 (bar values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
```

**Problem and contract.** Whether an RDBMS can run vertex-centric graph analytics as well
as GraphLab and Giraph on one node. Grail translates a vertex program into SQL (tables
`edge`, `vertex`, `next`, `cur`, `message`; a join for "send", a group-by for "combine").

**How it works.** T-SQL generated per iteration; indexes on `edge(src, dest)` or
`edge(dest, src)` by message direction; the message table is not materialized (join and
aggregate fused) (§ 4.7). The RDBMS's buffer pool handles data larger than memory.

**Results, with their conditions.** One node per system, 16 cores, 96 GB; SQL Server 2014
on Windows, GraphLab 2.2 and Giraph 1.1 on Linux. PageRank (10 iterations), SSSP, WCC on
web-Google, Orkut, Twitter (24 GB) and uk-2007-05 (56 GB) (§ 5). Specialized engines win
on the small graph (GraphLab 2.5× on GO SSSP); Grail catches up as the graph grows;
"neither Giraph or GraphLab can run the UK dataset which is only 56GB", and GraphLab
needs "about 90GB of working memory" for the 24 GB Twitter file (§ 5.2, 5.4). The SQL load
times are warm buffer pool times; cold adds "about 10%".

**Limits.** A position paper: bar charts without tables, different operating systems for
the two sides, baselines that are distributed engines run on one node, no out-of-core
graph engine in the comparison, a commercial RDBMS.

**Takeaways for Everygraph.**
- The argument for a buffer-managed design is **graceful behaviour past memory**, not peak
  speed: the engines that need everything in memory fail outright. This supports the
  plan's "refuse before work, never crash" promise and the no-cliff goal (synthesis § 2,
  Kuiper'24), from a different community (relational).
- No technique here is better than what the area already has (scan forms, explicit
  residency). It is an anti-echo-chamber check: the relational view agrees with the
  out-of-core view on what matters.

**Safe claims and do-not-claim.**
- Safe: on their node, GraphLab and Giraph could not run uk-2007-05 (56 GB on disk) with
  96 GB of memory, while SQL Server finished.
- Do not claim: that an RDBMS is faster than a native out-of-core engine; none was tested.

**Citation leads.** Vertexica (Jindal et al.); "Of hammers and nails" (Najork et al.);
Han et al. on Pregel-like systems (PVLDB 2014); later GRFusion and DuckPGQ (r12).

**Decision proposed.** context only (anti-echo-chamber check); no change.

## huan-2025-gem

```yaml
title: "Gem: Scalable Monotonic Graph Processing Beyond Billion-Scale on a Single Machine"
authors: Chengying Huan, Zhengyi Yang, Haoshen Yang, Shaonan Ma, Rong Gu, Fang Xi, Yongchao Liu, Guihai Chen, Chen Tian
year: 2025
venue: PACMMOD 3(6), art. 330 (SIGMOD 2026)
doi: 10.1145/3769795
fulltext: https://dl.acm.org/doi/pdf/10.1145/3769795 (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/huan-2025-gem.pdf sha256:59539728b265803ebf80e28af4c0607f4f611399ceac653eeb62abc1a3aa4c0a
code: none found (GitHub search "Gem monotonic graph out-of-core", 2026-11-30)
record: S2:3ea5ace731716afa31702f40cdd87865c3caa7ca (DBLP journals/pacmmod/HuanYYMGXLCT25)
read: full
read_parts: [all 30 pages: §§ 1–9, Tables 1–5 (Table 5 values are not in the text layer; speed-ups quoted from the text only), Figs. 1–27]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [vora-2019-lumos, zhu-2015-gridgraph, kim-2022-blaze]
cited_by: []
```

**Problem and contract.** **Point-to-point** monotonic queries `src → dest` (shortest path,
widest path, reachability, BFS with unit weights, kNN, MCST) on graphs larger than memory.
Every pruning rule needs both a source and a destination (§ 3, Table 3): `LB(src → v) +
LB(v → dest) ≥ UB(src → dest)`.

**How it works.** Offline: 10 iterations of PageRank (out of core, with LUMOS), then an edge
score `min(R(u), R(v)) ⊕ w` and a top-k selection of edges into an in-memory **graph
sketch** (§ 5.1). A **graph abstraction** (GA) adds one abstract vertex per partition and
"bound-aware virtual edges" weighted by each partition's minimum edge weight; Dijkstra on
the small GA gives lower bounds F[v] and B[v] (§§ 5.2–5.3). Online: partitions are loaded by
priority `F + B`; vertex-level and partition-level pruning skip edges that cannot lie on a
shorter path (§ 5.4). I/O through `mmap` (`MAP_PRIVATE`, `MADV_WILLNEED`) (§ 6). 3 k lines of
C++.

**Results, with their conditions.** 2 × Xeon E5-2640 v2 (16 threads), 256 GB, one SATA SSD
(650 MB/s), memory limited by cgroups to 1/2, 1/4, 1/8 of the graph; 20 random query pairs;
"Gem produces the same outputs as all baselines" (§ 7.1). Up to 12.58× over Wonderland,
135.40× over GridGraph, 14.90× over Blaze, 44.21× over LUMOS (Twitter shortest path,
Fig. 13). Bound estimation is 0.58–12.51% of query time. Friendster: about 400 s of
preprocessing against about 10 s per query, so it pays off after 2–3 queries against
GridGraph (§ 7.14). Sketch size best at 10–40% of the graph (Fig. 19): **the memory budget
is spent on a resident sketch**, and a larger budget gives tighter bounds (§ 7.2). NVMe
(2.88 GB/s): 1.68–10.90× over Wonderland only.

**Limits.** Point-to-point only: no bound exists for single-source-to-all BFS or SSSP, or for
whole-graph WCC labels. Baselines are whole-graph engines run for one pair. SATA SSD; NVMe
only against Wonderland. No code.

**Takeaways for Everygraph.**
- **Changes a decision:** #46's open item "bound-based pruning" does not apply to the 0.1 or
  Graphalytics kernels (BFS, SSSP, WCC to all nodes). Gem's technique belongs to m7-03
  (out-of-core point queries) only. Pruning is exact there (valid lower bounds; identical
  outputs reported), so it would be D14-safe.
- A second form of partial residency: spend the budget on a **query-guiding sketch** (a
  chosen subset of edges kept in RAM) rather than on a cache of whole blocks. Worth noting
  for m7-03, not for whole-graph kernels.

**Safe claims and do-not-claim.**
- Safe: Gem prunes point-to-point monotonic queries out of core with lower bounds from an
  in-memory sketch, and reports outputs identical to its baselines.
- Do not claim: that Gem speeds up whole-graph BFS, SSSP or WCC; any number on NVMe against
  Blaze or GridGraph.

**Citation leads.** Wonderland (sketch); SGraph, Tripoline, RisGraph (in-memory pruning);
KickStarter; GraphQ (abstraction-guided point queries).

**Decision proposed.** reject for #46; route to m7-03 (point queries), with Wonderland and
GraphQ.

## jasny-2026-iouring

```yaml
title: "High-Performance DBMSs with io_uring: When and How to use it"
authors: Matthias Jasny, Muhammad El-Hindi, Tobias Ziegler, Viktor Leis, Carsten Binnig
year: 2026
venue: PVLDB 19
arxiv: 2512.04859
fulltext: https://arxiv.org/abs/2512.04859
local: /home/tux/graphlab/papers/io-memory/2026-jasny-iouring-dbms.pdf sha256:24cfdc25e8bb736cfd16287076468089b5d8be1cc311fffdd660b7cce531aa8f
code: not read
record: S2:6ec3cae1802220a06b1cad7562e4f1e5cb3c740c (arXiv 2512.04859)
read: secondary
read_parts: [the earlier review read it (helper; network part skimmed)]
retrieved: 2026-11-30
area: r1-ooc
cites: [leis-2023-vmcache]
cited_by: []
```

**Problem and contract.** When and how io_uring pays in a DBMS.

**How it works (secondary).** Fibers or batching; registered buffers, passthrough, IOPOLL,
SQPOLL.

**Results, with their conditions.** Earlier review: fibers +10× over synchronous;
registered buffers +11%, passthrough +20%, IOPOLL +21%, SQPOLL +32% with an extra core
(EPYC 9654P, 8× CM7-R); "io_uring is not a panacea".

**Limits.** Many-drive server; our host has one NVMe.

**Takeaways for Everygraph.** Confirms #263's decision (no io_uring; a `pread` pool within
1–6% of io_uring here). For the streamed regime (synthesis H1–H2), direct reads and
overlap matter, not the system call interface.

**Safe claims and do-not-claim.** Safe: io_uring needs batching or fibers to pay. Do not
claim its gains on one drive.

**Citation leads.** Didona'22; Haas and Leis'23; vmcache.

**Decision proposed.** reject io_uring for now (as #263); monitor.

## kim-2022-blaze

```yaml
title: "Blaze: Fast Graph Processing on Fast SSDs"
authors: Juno Kim, Steven Swanson
year: 2022
venue: SC 2022
doi: 10.1109/SC41404.2022.00049
fulltext: Juno Kim's dissertation (UCSD), Blaze chapter (earlier review)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/kim-dissertation-blaze.pdf sha256:8ac3ecff30a4b4c05fe0126235a32487a41936969931ee1847383d166672f118
code: https://github.com/NVSL/blaze (no licence file, per the earlier review)
record: S2:5260729df0136607caf81dff33bd94ee7654bebb
read: secondary
read_parts: [table of contents of the dissertation spot-read here (§ 5.3.1 online binning); the earlier review read the chapter and `AsyncIo.h`]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: [chen-2025-acgraph]
```

**Problem and contract.** Semi-external graph processing that keeps fast NVMe SSDs busy.

**How it works.** CSR striped over SSDs in 4 KiB pages; one I/O thread per SSD with kernel
asynchronous I/O and direct reads (`AsyncIo.h`); scatter threads fill concurrent bins by
destination ("online binning", § 5.3.1), gather threads drain full bins.

**Results, with their conditions.** Earlier review: 2.4 GB/s average on BFS (as measured
in ACGraph's Fig. 3). Not re-read.

**Limits.** The order in which a destination's values are added depends on the schedule, so
float sums are not reproducible (earlier review correction of memory-bounded I.5). No licence.

**Takeaways for Everygraph.** Dedicated I/O threads with direct reads, decoupled from the
compute threads: the overlap of synthesis H2. Binning is a different matter (#22).

**Safe claims and do-not-claim.**
- Safe: Blaze reads with direct asynchronous I/O from dedicated I/O threads and bins updates
  online.
- Do not claim: deterministic push reductions from Blaze.

**Citation leads.** FlashGraph; Graphene; propagation blocking (Beamer'17); ACGraph.

**Decision proposed.** monitor; its I/O pattern is evidence for H2.

## ko-2018-turbographpp

```yaml
title: "TurboGraph++: A Scalable and Fast Graph Analytics System"
authors: Seongyun Ko, Wook-Shin Han
year: 2018
venue: SIGMOD 2018
doi: 10.1145/3183713.3196915
fulltext: https://dl.acm.org/doi/pdf/10.1145/3183713.3196915 (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/ko-2018-turbographpp.pdf sha256:f4b10293947bc3e27d6323ce375d60e2c6fc06b0e7b800fb23d791b1a0bf26a4
code: not checked
record: S2:56241bcabdcc8094ec7f6cc5a919fafd98e2c900 (DBLP conf/sigmod/KoH18)
read: full
read_parts: [all 16 pages: §§ 1–7 and the appendix text, Algorithms 1–4, Tables 1–2, Figs. 1–14 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: [papon-2024-cave, chen-2025-acgraph]
```

**Problem and contract.** Distributed external-memory graph analytics (25 machines) that never
runs out of memory, including **k-hop neighbourhood queries** (triangle counting, local
clustering coefficient) under a fixed memory budget.

**How it works.** Nested windowed streaming: for k-hop queries, k nested pairs of vertex
and adjacency streams, each cut into windows that fit the budget; "mark-and-backward-
traversal" loads each next level by two sequential scans (§ 2). Balanced buffer-aware
partitioning (BBP): degree-sorted round robin across machines, then q × pq edge chunks,
**q computed from the memory budget** (§ 3). Before each query it computes the minimum q
for the query's memory need (a theorem in § 4.2 with the total budget, vertex attribute
bytes, the "vertices of interest" ratio and the page size) and **repartitions if the
current q is too small** (Algorithm 1). Memory policy: fixed budgets for vertex windows,
gather buffers and vertices of interest; **all remaining memory to the adjacency-list
windows** (§ 5). Updates that do not fit the gather buffer spill to disk by partition.
Three-level overlap of CPU, disk and network.

**Results, with their conditions.** 25 machines with 32 GB each, PCIe SSD (1.5 GB/s) or HDD
(300 MB/s). Against Chaos and HybridGraph 163.9× and 44.6× faster on average; against
Pregel+ and GraphX 20.1× and 102.7×; in-memory systems fail by out-of-memory on the large
graphs (§ 6). The OS page cache's policy "is not useful for graph access patterns" for the
external baselines.

**Limits.** A cluster system; the single-machine case is not evaluated separately.
Comparisons include weak baselines (GraphX, Chaos).

**Takeaways for Everygraph.**
- The same planner contract as ours (DESIGN § 2, #45): compute the query's minimum memory
  from the budget before work, change the layout parameter instead of failing, give the
  rest of the budget to the largest reusable buffer. Independent support for "refuse or
  adapt before work" and for a plan-time split (synthesis § 3).
- Nested windowed streaming is the known way to run triangle counting and LCC under a fixed
  memory budget: relevant to Graphalytics LCC out of core (#114, r2).

**Safe claims and do-not-claim.**
- Safe: TurboGraph++ derives the minimum partition count from the memory budget before each
  query and gives the remaining memory to adjacency windows.
- Do not claim: single-machine numbers; it reports cluster runs.

**Citation leads.** TurboGraph (KDD'13; not obtained, missing.md); Chaos; HybridGraph; PTE
(triangle counting); TurboFlux.

**Decision proposed.** evidence for § 3 (plan-time split, refuse-or-adapt); route nested
windowed streaming to #114 and r2 (LCC).

## kuiper-2024-aggregation

```yaml
title: Robust External Hash Aggregation in the Solid State Age
authors: Laurens Kuiper, Peter Boncz, Hannes Mühleisen
year: 2024
venue: ICDE 2024
doi: 10.1109/ICDE60146.2024.00288
fulltext: https://hannes.muehleisen.org/publications/icde2024-out-of-core-kuiper-boncz-muehleisen.pdf
local: /home/tux/graphlab/papers/io-memory/2024-kuiper-external-aggregation.pdf sha256:f161e39bea978d31ac44f990e3d59d59b748acd14ea9cc115cb59c574af51dc3
code: https://github.com/duckdb/duckdb (MIT)
record: S2:3cc2947f8d853efa7b47b8f3827d6b22988846f1
read: full
read_parts: [the whole paper: §§ I–IX, Tables I–III, Figs. 1–6 (plot values only where the text states them); reference list skimmed]
retrieved: 2026-11-30 (full read in checkpoint 2)
area: r1-ooc
cites: []
cited_by: [duckdb-2026]
```

**Problem and contract.** Hash aggregation whose intermediates may exceed memory. Goal:
"robust performance that avoids a 'performance cliff' when memory runs out" (abstract).

**How it works.** Two techniques (abstract and § I): (1) one memory manager for
temporary and persistent data, so intermediates use all memory available and spill only
what does not fit; (2) a page layout "optimized for main memory performance" that can
still be spilled to disk without (de)serialization. Integrated into DuckDB's parallel
hash aggregation (thread-local tables, radix partitions; code in `duckdb-2026`).

**Results, with their conditions.** TPC-H-derived groupings at scale factors 1–128,
32 GB memory, 600 s timeout (their machine). For SF 2–32 all four systems are close; at
SF 128 HyPer switches to its external aggregation, which uses "less than 2 GB out of the
available 32 GB", and "can barely finish some queries"; Umbra aborts (no external
aggregation then); DuckDB and ClickHouse finish all. Fig. 5: HyPer's switch for grouping 3
at SF 64 "results in a significant performance cliff"; DuckDB's curve is smooth (log–log
axes, read from the figure). The text quantifies it: at HyPer's switch, time grows "more
than 10x, despite the data size growing by only 2x"; DuckDB and ClickHouse show a "bump"
of about 3× (§ VIII). Machine: AWS c6id.4xlarge, 8 cores (16 threads), 32 GB, 1 TB local
NVMe, DuckDB 0.9.2 (§ VI, § VIII).

**Eviction order is workload-dependent (§ VII, Fig. 4).** Thin grouping 4 at SF 128,
repeated 10 times. One connection, 4 threads, 3.5 GB: Mixed (one LRU queue for every page,
DuckDB's default then) 69.8 s, TemporaryFirst 72.1 s, PersistentFirst 66.8 s. Four
connections, 16 threads, 14 GB: Mixed 216.4 s, TemporaryFirst **135.9 s**, PersistentFirst
293.5 s, "the opposite order". With PersistentFirst, the scan's persistent pages are evicted,
every read goes to storage, temporary data clogs memory, and the run thrashes. The authors
keep Mixed as "a decent compromise" and say more research on eviction policies is needed.

Other details: 256 KiB pages for persistent and temporary data, so one can reuse the other;
the operator never writes partitions itself, the buffer manager evicts pages (§ V,
"RAM-oblivious" phase 1); over-partitioning keeps phase 2 within memory; the page layout
recomputes pointers lazily after a reload instead of serializing (§ IV). Allocating 256 MiB
when memory is full costs 0.9 ms because 1,024 pages must be evicted (§ VII).

**Limits.** Aggregation only; one machine class; no determinism concern. The authors name
the open problem that matters to us: several memory-hungry operators at once need
coordination, which this paper does not do (§ IX).

**Takeaways for Everygraph.**
- The cliff comes from switching to an external algorithm that ignores the memory it was
  given. Our streamed regime has the same shape: at a budget just below the in-RAM need it
  reads every byte of every pass (synthesis § 2). Where: #45, #46. Test: E-R2.
- Leiden's sequential aggregation (#60) already holds buckets in RAM while the
  accountant allows and spills the rest: keep that property in production.
- **No fixed eviction order between clean and dirty data is safe.** Evicting clean
  (re-readable) pages first was best with one query and worst with four (§ VII). For our
  plan-time split (synthesis § 3), the eviction order should come from the cost model
  (bytes to re-read against bytes to write, per phase), not from a fixed rule. Test: the
  Leiden split experiment of synthesis § 3.

**Safe claims and do-not-claim.**
- Safe: in this evaluation, DuckDB's unified memory management degraded gradually where
  HyPer's switch to an external algorithm made a cliff.
- Safe: in § VII, evicting persistent pages first was fastest with one connection and
  slowest with four.
- Do not claim: that DuckDB is faster than HyPer or Umbra in memory (it is not, in their
  tables); that the result transfers to graph kernels; that DuckDB evicts persistent
  pages before temporary ones in this paper (its policy here is one mixed LRU queue).

**Citation leads.** HyPer's external aggregation; Umbra (Neumann'20); Graefe's sort and
hash duality; Kuiper'25 (hash join); ELSAR (earlier review).

**Decision proposed.** adopt the principle (spill only the overflow), as part of § 2.

## kuiper-2025-hashjoin

```yaml
title: Saving Private Hash Join
authors: Laurens Kuiper, Paul Groß, Peter Boncz, Hannes Mühleisen
year: 2025
venue: PVLDB 18(8), 2748–2760
doi: 10.14778/3742728.3742762
fulltext: https://www.vldb.org/pvldb/vol18/p2748-kuiper.pdf
local: /home/tux/graphlab/papers/io-memory/2025-kuiper-private-hash-join.pdf sha256:5df6abe28d57703a8792c4e91aaef321d46f8a2de4531c629d75a8273318eb5e
code: https://github.com/duckdb/duckdb (MIT; v1.2.0 and later)
record: S2:0c94162609b17f383b9155fb6936f93b47985c8d
read: partial
read_parts: [abstract, § 1 contributions, § 2 background on GRACE and hybrid hash join, the memory-assignment model (throughput as the geometric mean of memory ÷ size; cost = materialization × (1 − throughput)); the earlier review read it in full (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [kuiper-2024-aggregation]
cited_by: [duckdb-2026]
```

**Problem and contract.** Joins whose build side exceeds memory, several joins in one
pipeline sharing memory, without a cliff.

**How it works.** (1) An adaptive external hash join whose temporary data live in the unified
buffer pool. (2) Run-time compression of materialized columns. (3) A strategy that moves
memory among concurrent operators during execution. The model: a pipeline's throughput is
the geometric mean of each join's memory ÷ size; the cost multiplies the materialization
cost by (1 − throughput). This is the function `ComputeDerivatives` minimizes in DuckDB's
code (`duckdb-2026`). Hybrid hash join keeps a first partition in memory (§ 2).

**Results, with their conditions.** "Gracefully degrades performance as the space
requirement exceeds the memory limit" (abstract). Numbers not re-read here.

**Limits.** Relational joins; the cost model is a heuristic that needs only relative sizes.

**Takeaways for Everygraph.**
- The cost model for splitting memory among holders, with each holder's size as input,
  is directly the shape of synthesis § 3. Our holders are fewer and known at plan time.
- Hybrid hash join's "keep a first partition in memory" is partial residency in another
  domain.

**Safe claims and do-not-claim.**
- Safe: DuckDB assigns memory among concurrent joins with a cost model over each join's
  memory-to-size fraction, and its external join degrades gracefully in their evaluation.
- Do not claim: that the model is optimal or that it applies to graph kernels unchanged.

**Citation leads.** GRACE; hybrid hash join (DeWitt et al.); memory-adaptive joins (Zhang and
Larson; Pang et al.); Kuiper'24.

**Decision proposed.** adopt the model's shape for the planner's split (synthesis § 3),
experiment first.

## kumar-2016-gstore

```yaml
title: "G-Store: High-Performance Graph Store for Trillion-Edge Processing"
authors: Pradeep Kumar, H. Howie Huang
year: 2016
venue: SC 2016
doi: 10.1109/SC.2016.70
fulltext: authors' copy (George Washington University)
local: /home/tux/graphlab/papers/r8-scale/2016-kumar-gstore.pdf sha256:721ce9a31ff685c939866df713e49ad69095f9a548a187581892bcc75b39601d
code: not checked
record: Crossref 10.1109/sc.2016.70; Semantic Scholar pending (HTTP 429 on 2026-11-30)
read: full
read_parts: [all 12 pages: §§ I–IX, Tables I–III, Figs. 1–15 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph, roy-2013-xstream]
cited_by: []
```

**Problem and contract.** Semi-external BFS, PageRank and WCC on SSD arrays up to a trillion
edges; vertex metadata in memory, edges in 2-D tiles on disk.

**How it works.**
- **Format.** Undirected graphs store only the upper triangle; tiles of 2^16 × 2^16 vertices
  store 2-byte local ids ("smallest number of bits"), 4 bytes per edge (§ IV). Tiles are
  grouped into physical groups sized so that the group's metadata fits the LLC (§ V-A).
- **I/O.** Linux AIO with direct I/O, many tile reads batched in one call; selective reads
  of active tiles only (§ V-B).
- **Memory (slide-cache-rewind, § VI).** "Extra memory dedicated for streaming the graph
  data provides limited benefit" (Fig. 2(c)), so streaming gets the minimum: two 256 MB
  segments, one in I/O and one in compute. The rest is a **cache pool**. A processed
  segment goes into the pool; when the pool is full, rules on algorithm metadata keep only
  tiles that the next iteration needs ("proactive caching"). At the start of the next
  iteration the engine **rewinds**: it processes the pool and the last two segments first,
  with no I/O, then streams the rest.

**Results, with their conditions.** 2 × 14-core Xeon E5-2683, 8 SATA SSDs (Samsung 850 EVO)
in RAID 0, 8 GB for streaming and caching (4 GB for Twitter, Friendster, Subdomain).
- Over X-Stream: 17×/21×/32× (BFS/PageRank/CC) on Kron-28-16; over FlashGraph about 2×
  PageRank and 1.5× CC, 1.4× BFS on undirected graphs, 20% slower BFS on directed Twitter
  (§ VII-B, Fig. 9). FlashGraph's PageRank is a different (delta) algorithm.
- Slide-cache-rewind against two 4 GB segments with the same 8 GB: over 60% for BFS, over
  35% for PageRank and WCC on Kron-28-16 (Fig. 13).
- Cache size 1 → 8 GB on Kron-28-16: over 30% faster; Twitter 1 → 4 GB: up to 46% (BFS),
  39% (PageRank), 37% (WCC) (Fig. 14).
- The space saving gives more than its own factor (4.9× BFS for 4× less data), "because
  G-Store is able to cache more data" (Fig. 10).
- 4 SSDs: close to 4×; 8 SSDs: about 6×, PageRank CPU-bound first (Fig. 15).

**Limits.** Only BFS, PageRank, WCC; SATA SSD array; comparisons mix storage formats (the
symmetry trick halves bytes, which the baselines do not use).

**Takeaways for Everygraph.**
- Direct, independent evidence for synthesis § 2.2 lesson 1 and § 2.4: give the stream the
  minimum memory, give the rest to a **fixed resident set** reused across iterations, and
  process the resident part first. "Rewind" is the alternating scan made explicit. Where:
  E-R2, #46.
- Smaller bytes compound: a compact format both cuts reads and raises the resident
  fraction for the same budget (the same lever as GraphMP's compressed cache).
- The cache-size curve is measured on SATA SSDs, where f* > 0 by our model; it does not
  predict a gain on our NVMe for PageRank (f* = 0, P1).

**Safe claims and do-not-claim.**
- Safe: with 8 GB, minimal streaming segments plus a cache pool with rewind beat two large
  segments by 35–60% on their Kron-28-16 runs.
- Do not claim: G-Store's speed-ups as format-neutral; the baselines read 2–4× more bytes.

**Citation leads.** Graphene (same group); FlashGraph; GridGraph; Kumar and Huang's later
GraphOne (r9) and SafeGraph.

**Decision proposed.** evidence for T5 and E-R2 (fixed resident set, processed first).

## lee-2019-basc

```yaml
title: Pre-Select Static Caching and Neighborhood Ordering for BFS-like Algorithms on Disk-based Graph Engines
authors: Eunjae Lee, Junghyun Kim, Keunhak Lim, Sam H. Noh, Jiwon Seo
year: 2019
venue: USENIX ATC 2019
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/atc19/presentation/lee-eunjae
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/recent/basc-atc19.pdf sha256:06d0879ff077229fb884f0dbb76c2551200824a44287b647d25586f59e26487f
code: not checked
record: pending (Semantic Scholar HTTP 429 on 2026-11-30)
read: full
read_parts: [all 16 pages: §§ 1–7, Algorithm 1, Tables 1–3, Figs. 1–13 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, liu-2017-graphene, pearce-2010-asyncsemiext]
cited_by: [yang-2022-ioeorder, xu-2026-survey]
```

**Problem and contract.** BFS-like kernels (BFS, SP, APSP, diameter, BC, WCC) on
semi-external engines (FlashGraph; also Graphene), where each iteration activates vertices
"in a rather random manner".

**How it works.** A static cache (Basc) of edge lists chosen before the run, taken **from**
the page cache's memory, not added to it (§ 3). Greedy Vertex Selection (GVS) minimizes a
penalty for pages loaded mostly for one vertex's list; K rounds select M/K bytes each (§ 3.2).
Norder: bounded BFS (depth 2) from high in-degree vertices assigns consecutive ids, guided by
the cost model `Σ deg(v)·σ²(nbr(v))` (§ 4).

**Results, with their conditions.** Xeon E5-2683 v4, at most 10 GB of the 128 GB for caching,
one SATA SSD, 8 KiB pages, `O_DIRECT` with FlashGraph's own page cache, 8 compute threads + 1
I/O thread, 10 runs; LJ, WK, TW (1.9 B edges) and two small graphs. § 2.2: edge-list
reference counts are **nearly uniform across degrees** (Fig. 1), so "simply storing
frequently accessed edge lists in memory is not an effective approach". § 2.3: a 6× larger
page cache raised hit ratios by only 5–10%. Basc with GVS: 28.87% faster (harmonic mean)
than the same memory as page cache; **high-degree selection (HighD) and low-degree
selection (LowD) are both worse than GVS**, LowD sometimes worse than page cache alone
(Fig. 6, § 5.3). Moving memory from page cache to Basc improves time monotonically from 0% to
90% (Fig. 7). GVS takes 132 s (K = 1) to 5,612 s (K = 1000) on Twitter; loading 44.8 s
(Table 2), excluded from run times. Basc with Norder: 1.54× over page cache with Gorder.

**Limits.** SATA SSD; selection cost excluded from run times; BFS-like kernels only.

**Takeaways for Everygraph.**
- For frontier kernels, a fixed chosen set beats the same memory as LRU page cache: evidence
  for synthesis § 2.2 lesson 1 and § 2.4.
- **Which records:** Basc measured that picking by degree (high or low) is worse than
  picking by page utility (GVS). IOE-Order later claims degree bins beat Norder + GVS;
  ChunkGraph and ACGraph keep the tiniest lists in the index. The evidence disagrees, so
  § 2.4's "keep the blocks of the highest-degree nodes" is not settled; an experiment must
  compare these choices on our compressed records.
- Basc's selection cost (minutes to hours) only pays for repeated queries.

**Safe claims and do-not-claim.**
- Safe: on their workloads a 6× larger page cache raised hit ratios by only 5–10%, and a
  static cache chosen by GVS beat both degree-based choices.
- Do not claim: that this holds for whole-graph scans (PageRank), where every record is read
  each pass; that high-degree residency is best for frontiers.

**Citation leads.** GVS and Norder; IOE-Order (FAST'22, cites it); FlashGraph; Graphene.

**Decision proposed.** experiment (E-R2, frontier variant, with three resident-set choices).

## leis-2023-vmcache

```yaml
title: Virtual-Memory Assisted Buffer Management
authors: Viktor Leis, Adnan Alhomssi, Tobias Ziegler, Yannick Loeck, Christian Dietrich
year: 2023
venue: PACMMOD 1(1) (SIGMOD 2023)
doi: 10.1145/3588687
fulltext: https://www.cs.cit.tum.de/fileadmin/w00cfj/dis/_my_direct_uploads/vmcache.pdf
local: /home/tux/graphlab/papers/io-memory/2023-leis-vmcache.pdf sha256:a539b4da3ba46f8b0af396c05cd334a5d726242516871603d55bc11ab34e59be
code: https://github.com/viktorleis/vmcache (not read here)
record: S2:4d441bee67d978ff20047770191507abc2a31b85
read: secondary
read_parts: [the earlier review read it in full (sota-io-memory.md rows and § 2)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
```

**Problem and contract.** A buffer manager that uses virtual memory for translation but keeps
control of eviction and I/O (and exmap, a kernel module for fast unmapping).

**How it works (secondary).** A large anonymous virtual range for all pages; a page table of
states; explicit reads into the range; `madvise(DONTNEED)` or exmap to evict.

**Results, with their conditions.** Earlier review: io_uring with 256 in flight per thread
saturates 1.58 M IOPS with 3 threads, where blocking `pread` needs 11 (Fig. 9; their
machine).

**Limits.** Needs `mmap`/`madvise`; not portable to wasm (earlier review).

**Takeaways for Everygraph.** None new: our block cache copies into frames and runs over
`ByteSource`, portable to wasm; #263 found a `pread` pool within 1–6% of io_uring on this
drive.

**Safe claims and do-not-claim.** Safe: vmcache combines virtual-memory translation with
explicit buffer management. Do not claim its IOPS numbers for our drive.

**Citation leads.** LeanStore; Umbra; exmap; Calico and uCache (2026).

**Decision proposed.** reject for now (portability); monitor.

## liao-2026-kedagraph

```yaml
title: "Kedagraph: memory-efficient out-of-core graph processing system with high applicability"
authors: Bo-Cheng Liao, Shu-Chun Chou, Sun-Yuan Hsieh
year: 2026
venue: The Journal of Supercomputing 82(9), art. 530
doi: 10.1007/s11227-026-08638-8
fulltext: https://link.springer.com/content/pdf/10.1007/s11227-026-08638-8.pdf (CC BY; downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/liao-2026-kedagraph.pdf sha256:33efd1b1848031f7f6998b7a02da71f3b0e8f94a667df5e7b2153552293d5f69
code: none found (GitHub search "Kedagraph", 2026-11-30)
record: S2:8892ca23c03a4d97d25a23955d17e7feab89a20b (DBLP journals/tjs/LiaoCH26)
read: full
read_parts: [all 22 pages: §§ 1–6, Tables 1–7 (Tables 3–5 read with layout), Figs. 1–6]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zhu-2015-gridgraph, vora-2019-lumos, xu-2023-losc]
cited_by: []
```

**Problem and contract.** One out-of-core system with three "streamers": a 2-D grid streamer
(WCC, SpMV), a primary–secondary streamer with LUMOS-style future values (PageRank), and a
vertex streamer (label-propagation community detection).

**How it works.** GridGraph-like p × p blocks cut into subgrids of at most 24 MB; ids
compressed by XOR of neighbours plus Simple-8b (Table 7: Friendster 6.86 GB against
GridGraph's 14.45 GB; Twitter 3.58 GB against 11.75 GB); the primary–secondary streamer
replaces LUMOS's per-shard barriers with per-subgrid prerequisites (§ 2.2); reindexing by
in/out-degree ratio; "if sufficient memory is available, block_ii can be pinned".

**Results, with their conditions.** i7-4790 (8 threads), 16 GB, one SSD and one HDD, cgroup
at 8 GB, cold page cache at start, 3 runs. **Table 3 verifies the handoff's numbers:**
Friendster PageRank, 10 iterations, SSD: KedaGraph 107.74 s, LUMOS 352.83 s (3.27×). Table 4
(Twitter, SSD): PageRank 118 / 79 / 71 / 70 / 70 s at 2 / 4 / 6 / 8 / 12 GB; WCC 76 / 35 / 35
/ 35 / 35 s. Table 5: PageRank on SSD 274 s with 1 thread, 70 s with 8.

**Limits.** No ablation (the authors list one as future work), so the 3.27× mixes
compression, scheduling and residency. The compressed graph mostly fits the limit
(Twitter 3.58 GB; Friendster 6.86 GB against an 8 GB cgroup), while LUMOS's GridGraph-format one (14.45 GB for Friendster, plus its secondary layout)
does not: within a run the page cache can hold most of KedaGraph's data. The time curve of
Table 4 flattens at 6 GB, about where the compressed Twitter plus state fits. Machine of
2014.

**Takeaways for Everygraph.**
- The handoff's 107.74 s and 352.83 s are correct as quoted, but they compare a compressed
  graph that nearly fits against an uncompressed one that does not; they say little about
  out-of-core technique. Not comparable with our 34.7 s in-RAM Friendster PageRank
  (different machine, threads and algorithm variant).
- Table 4 is one more smooth time-against-budget curve: compression raises the resident
  fraction for a given budget (as in G-Store and GraphMP).

**Safe claims and do-not-claim.**
- Safe: in their Table 3, KedaGraph ran 10 PageRank iterations on Friendster in 107.74 s
  against LUMOS's 352.83 s, on an i7-4790 with an 8 GB cgroup and an SSD.
- Do not claim: that the 3.27× comes from its streamers; no ablation separates compression.

**Citation leads.** LUMOS, Grafu, LOSC, HUS-Graph, GraphSD (its § 5).

**Decision proposed.** handoff claim verified (with the caveat above); codec stays rejected
(earlier review); no new technique.

## liu-2017-graphene

```yaml
title: "Graphene: Fine-Grained IO Management for Graph Computing"
authors: Hang Liu, H. Howie Huang
year: 2017
venue: FAST 2017
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast17/technical-sessions/presentation/liu
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/graphene-fast17.pdf sha256:3d8b9d5b0140be94ab65e69f8e397481040a260333c2f3265e92563925a94e0b
code: none read
record: S2:1cefc16d33c2edae687ebe38aef12fd2770ee8c2
read: full
read_parts: [all 17 pages: §§ 1–9, Tables 1–3, Figs. 1–21 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph, roy-2013-xstream]
cited_by: [lee-2019-basc, kumar-2016-gstore, wang-2026-chunkgraph]
```

**Problem and contract.** Semi-external graph computing on an SSD array: metadata (vertex
state) in DRAM, CSR edges on SSDs, I/O requests at fine grain from the active set.

**How it works.** An IoIterator API hides I/O (§ 2). 512-byte blocks and one bitmap per SSD
(one bit per block): marking the bitmap sorts, deduplicates and merges all requests of an
iteration; merge gap up to 16 blocks, request size capped at 16 KiB because larger AIO
submissions start to block (§§ 3.1–3.3, Figs. 6–7). Kernel AIO (`libaio`) with direct I/O
"to avoid the OS-level page cache" and its "double copy" (§ 3.3, § 5). **One dedicated I/O
thread and one compute thread per SSD**, compute threads steal work (§ 4.2). Row-column
balanced 2-D partitions with equal edges (§ 4.1). Huge pages: preallocated 2 MB pages shared
by many I/O buffers, 1 GB pages for O(|V|) metadata (§ 5).

**Results, with their conditions.** 2 × 6-core Xeon E5-2620, 128 GB, 16 Samsung 850 SATA SSDs,
8-byte vertex ids. Over FlashGraph, GridGraph, X-Stream: 4.3×, 7.8×, 20×; against in-memory
Galois 90% of its speed, Ligra 1.1×, slower than both on BFS (§ 7.1). Dedicated I/O and
compute threads: **+54% on average**, about 2× for PageRank and SpMV (Fig. 14(c)). Bitmap
over a list-based merge: +27% (Fig. 14(a)); on HDD +1%, on NVMe and ramdisk about +70%
(Fig. 18). Huge pages +12%; TLB misses −177× (Fig. 12). 1 → 8 SSDs: 3.3×; 8 → 16 little,
because the CPU becomes the bound (§ 7.5). 512-byte blocks: 20% better I/O utility, "minimal
benefit" for PageRank and SpMV, which load the whole graph (Fig. 20).

**Limits.** SATA SSD array; raw 8-byte lists; its PageRank is delta-push.

**Takeaways for Everygraph.**
- Direct I/O to skip the page cache's double copy: direct support for H1 (synthesis § 1.3),
  now confirmed by P1.
- **Overlap measured:** splitting I/O and compute per device gave +54% on average, about 2×
  for PageRank. The same lever as H2; it sizes what P2 (threads above cores) or a read-ahead
  could give, on their machine. Where: #46, P2.
- Fine-grained blocks and bitmap merging help frontier kernels, not whole scans: our 16 KiB
  merge gap (PR #254) matches their best gap.

**Safe claims and do-not-claim.**
- Safe: Graphene uses direct I/O with kernel AIO; one I/O thread plus one compute thread per
  SSD gave 54% on average over one thread doing both, on their SATA SSD array.
- Do not claim: that the 54% transfers to one NVMe drive; that 512-byte blocks help PageRank.

**Citation leads.** FlashGraph; G-Store (same group); Basc (built on Graphene); Blaze.

**Decision proposed.** adopted (direct reads, T2); evidence for P2 and read-ahead.

## loukil-2025-scalingdown

```yaml
title: "Scaling down to scale up: benchmarking single-machine graph processing frameworks in a hardware-constrained environment"
authors: Mariem Loukil, Lilia Sfaxi, Riadh Robbana
year: 2025
venue: Computing 107, art. 152 (Springer)
doi: 10.1007/s00607-025-01510-2
fulltext: https://link.springer.com/content/pdf/10.1007/s00607-025-01510-2.pdf (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/scaling-down-2025.pdf sha256:b0179e7448edd85505460f0e03d3845f981d47ddbbed7e3b4594e97f94047a09
code: https://github.com/mariemloukill/Graph-Benchmark (not checked); data 10.5281/zenodo.14921891
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 25 pages: §§ 1–7, Tables 1–8, Figs. 1–3]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph, roy-2013-xstream]
cited_by: []
```

**Problem and contract.** An independent benchmark of GraphChi, Ligra, X-Stream, MMap,
GridGraph and GPOP on one consumer machine.

**How it works.** 6 cores / 12 threads, 16 GB, **one HDD**; five graphs up to twitter-2010
(larger than memory); PageRank (10 iterations), CC, triangle counting; 5 runs; default
settings of each framework; time by `time`, CPU and memory by system-wide `sar` (§ 4).

**Results, with their conditions.** twitter-2010 PR10: GraphChi 365.57 s, MMap 39.47 s,
GridGraph 1017.77 s (Table 5, read with the paper's caveats). Converting twitter-2010 to
binary CSR or Ligra's adjacency format failed for lack of memory (§ 5.1). Ligra and X-Stream
never exceeded about 8.4% CPU (Table 7), i.e. ran single-threaded.

**Limits.** Methodological: Ligra at about 8% CPU on 12 threads points to a build without its
parallel runtime; X-Stream ran only the smallest graph; memory is measured system-wide, page
cache included; default configurations only; an HDD. The numbers say more about setup than
about the designs.

**Takeaways for Everygraph.**
- Anti-echo-chamber check: an outside group could not reproduce the frameworks' claimed
  behaviour on a small machine, mostly from build and setup problems. Our harness's rule
  "check what a reference tool actually ran" (CLAUDE.md § 3) applies to any baseline we use.
- Preprocessing that needs the whole graph in memory fails exactly where out-of-core
  processing is needed; ingest must be out of core too (r6/r10, not this area).

**Safe claims and do-not-claim.**
- Safe: on their 16 GB HDD machine, CSR conversion of twitter-2010 failed for lack of memory,
  and GraphChi completed every workload.
- Do not claim: any framework ranking from this paper; its Ligra and X-Stream runs were not
  configured for parallelism.

**Citation leads.** GPOP; Graphalytics; GAP; GBBS.

**Decision proposed.** context only (anti-echo-chamber check); no change.

## maass-2017-mosaic

```yaml
title: "Mosaic: Processing a Trillion-Edge Graph on a Single Machine"
authors: Steffen Maass, Changwoo Min, Sanidhya Kashyap, Woonhak Kang, Mohan Kumar, Taesoo Kim
year: 2017
venue: EuroSys 2017
doi: 10.1145/3064176.3064191
fulltext: authors' copy (earlier review, helper)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/mosaic-eurosys17.pdf sha256:b813c9c130e96be8e7840481645e71fe4dd805299a4b0219ad7ef4a7c49c8b4a
code: not read
record: S2:4e28693070356f6ec08bd1246e61fd9e7aa5eac0
read: secondary
read_parts: [the earlier review's helper summary (memory-bounded I.7; ooc.md § 1)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zhu-2015-gridgraph, roy-2013-xstream]
cited_by: []
```

**Problem and contract.** A trillion-edge graph on one machine with NVMe SSDs and Xeon Phi
coprocessors.

**How it works (secondary).** Tiles of edges ordered by a Hilbert curve for locality;
compressed tile format; edge processing on the coprocessors, vertex updates on the host.

**Results, with their conditions.** Not re-read.

**Limits.** Special hardware (Xeon Phi); not a determinism design.

**Takeaways for Everygraph.** Hilbert-ordered tiles are a locality order for the 2-D grid of
#114, if it is ever built ("LATER" in the earlier review).

**Safe claims and do-not-claim.** Safe: Mosaic processes a trillion-edge graph on one machine
with Hilbert-ordered tiles. Do not claim timings.

**Citation leads.** MOSAIC-flash / later Hilbert-tile works; GraphChi.

**Decision proposed.** defer to #114.

## mcsherry-2015-cost

```yaml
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
```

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

## pang-1993-sort

```yaml
title: "Memory-Adaptive External Sorting"
authors: HweeHwa Pang, Michael J. Carey, Miron Livny
year: 1993
venue: VLDB 1993
doi: none (VLDB)
fulltext: https://www.vldb.org/conf/1993/P618.PDF
local: /home/tux/graphlab/papers/io-memory/1993-pang-memory-adaptive-sort.pdf sha256:e69831ecf8e8d8ea09a670d2acc306ad0dc6a7cc5f1beaf9c92befe0480c7268
code: none (simulation)
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 11 pages: §§ 1–7, Tables 1–9, Figs. 1–13 (the scan's OCR text; plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
```

**Problem and contract.** External sorts whose memory is taken away and given back during
the run, by higher-priority work. The sort must keep progressing and use extra memory when
it comes.

**How it works.** Three ways to handle a shortage in the merge phase: **suspend** the sort;
**page** its buffers (MRU paging, the DBMS's or OS's way); or **dynamic splitting**: the
sort itself splits the current merge step into sub-steps that fit, and combines steps again
when memory returns (§ 3.2). In the split phase, replacement selection with block writes
(N = 6 pages) gives memory back fast; Quicksort must finish a run first (§ 3.1).

**Results, with their conditions.** A simulation (DeNet) of a 1993 machine: 20 MIPS CPU,
one disk, 8 KB pages, 20 MB relation, 0.3 MB memory in the baseline, Poisson streams of
small and large memory requests (§ 4). Baseline response times: 141 s (repl6, opt, split)
to 320 s (quick, opt, susp) (Fig. 6, Tables 7–9). Splitting beats paging, and paging beats
suspension, in every setting; the gap grows when memory is small or fluctuations are large
(paging's extra I/O "is proportional to the extent of the memory shortage", and paging
"is unable to utilize memory that is in excess of its initial memory allocation") (§§ 5.2,
5.4).

**Limits.** Simulation only, HDD-era costs; a single sort at a time.

**Takeaways for Everygraph.**
- The classic statement of synthesis § 4's rule: **the algorithm, not the pager, should
  adapt to memory**. Paging (our mapped regime under pressure, or swapping) costs extra I/O
  in proportion to the shortfall and cannot use memory that arrives later. Same direction
  as Crotty'22 and Kuiper'24, thirty years earlier and from a simulation. Where: T7, #296.
- Give memory back in small steps (block writes) so that a request is served without
  draining the whole operator: for Leiden's buckets (#60), spill in blocks, not all at
  once.

**Safe claims and do-not-claim.**
- Safe: in their simulation, dynamic splitting was faster than paging, and paging than
  suspension, across all memory sizes and fluctuation patterns tested.
- Do not claim: any time on modern hardware.

**Citation leads.** Partially preemptible hash joins (Pang, Carey, Livny, SIGMOD'93; scan
only, not read: see missing.md); Zhang and Larson 1997 (dynamic memory mergesort); DBMIN
(Chou and DeWitt; card `chou-1985-dbmin` in r11, read in full there).

**Decision proposed.** evidence for T7 and § 3 (operators that give memory back).

## papagiannis-2020-fastmap

```yaml
title: "Optimizing Memory-mapped I/O for Fast Storage Devices"
authors: Anastasios Papagiannis, Giorgos Xanthakis, Giorgos Saloustros, Manolis Marazakis, Angelos Bilas
year: 2020
venue: USENIX ATC 2020
doi: none (USENIX)
fulltext: https://www.usenix.org/system/files/atc20-papagiannis.pdf
local: /home/tux/graphlab/papers/r1-ooc/2020-papagiannis-fastmap.pdf sha256:e50850e50e059160ca544515cfc16079f9b0587c1e860f9a5694bb3195f960d9
code: not checked
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 16 pages: §§ 1–7, Tables 1–2, Figs. 1–11 (plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [papagiannis-2021-aquila]
```

**Problem and contract.** Linux `mmap` on fast storage does not scale with cores when the
data does not fit in memory. FastMap is a **kernel module** that replaces the mapped I/O
path for a mount point or block device.

**How it works.** Per-core radix trees and per-core red-black trees for dirty pages instead
of the single `tree_lock`; full reverse mappings per VMA; its own DRAM cache with per-core
clean LRU queues, batched eviction (512 pages) with one TLB shootdown per batch; direct I/O
under the cache (§ 3).

**Results, with their conditions.** 2 × 8-core Xeon E5-2630 v3, Optane P4800X, kernel
4.14; an 80-thread server for scaling; null_blk and pmem to stress software.
- Linux mmap random page faults stop scaling at 8 threads, about 7.6 GB/s (2 M IOPS) on
  null_blk; kernels 4.14 and 5.4 behave alike; with 32 threads on Optane the queue depth is
  27.6 (§ 1, Fig. 1). For reads, almost 80% of Linux's time is in `address_space` work under
  the contended `tree_lock` (Fig. 5).
- FastMap: 3.7× (reads) and 6.6× (writes) Linux at 32 threads; up to 11.8× with
  speculative page faults at 80 threads (Fig. 4).
- Ligra BFS on an 18 GB R-MAT graph (Ligra needs about 64 GB) with 8 GB of memory, heap
  mapped on Optane: 6.42 s with FastMap against 21.3 s with Linux mmap; system time 10.3%
  against 27.4% (§ 5.1, Fig. 7).

**Limits.** Needs a kernel module (root); not a user-space option. The Ligra case maps the
heap, not a graph format designed for streaming. No comparison with explicit direct I/O for
the graph case.

**Takeaways for Everygraph.**
- Confirms Crotty'22 from the kernel side: the Linux mapped path under eviction is bound by
  page-cache locking and low queue depth, not by the drive. The fix exists only **inside
  the kernel**. Everygraph runs without root (CLAUDE.md § 7), so the mapped regime cannot be
  fixed this way; T7 (switch from mapped to streamed direct when it refaults) stands.
- Its design (own cache, per-core structures, batched eviction, direct I/O underneath) is
  what a user-space buffer manager does anyway (vmcache, our block cache).

**Safe claims and do-not-claim.**
- Safe: Linux 4.14/5.4 `mmap` random page faults did not scale beyond 8 threads in their
  null_blk test.
- Do not claim: that `mmap` can be made competitive for Everygraph; FastMap needs a kernel
  module.

**Citation leads.** Aquila (same group, EuroSys'21); Kreon; DI-MMAP; TriCache; vmcache
(user-space alternative).

**Decision proposed.** evidence for T7; reject kernel-side mmap fixes for the product.

## papagiannis-2021-aquila

```yaml
title: "Memory-mapped I/O on steroids (Aquila)"
authors: Anastasios Papagiannis, Manolis Marazakis, Angelos Bilas
year: 2021
venue: EuroSys 2021 (read as Chapter 5 of Papagiannis's PhD thesis, "Memory-Mapped I/O for Fast Storage", University of Crete, 2021)
doi: 10.1145/3447786.3456242
fulltext: https://tpapagian.github.io/files/apapag_phd_thesis.pdf (thesis); https://dl.acm.org/doi/pdf/10.1145/3447786.3456242 (paper, bot wall)
local: /home/tux/graphlab/papers/r1-ooc/2021-papagiannis-thesis.pdf sha256:e3623a6f96723dcf16f7daabec94d97cfae06896990b1d3a8135943e87b1843e
code: not checked
record: S2:73bdaf4ea143e28c173d499a6346f9c3c5294881
read: full (thesis chapter); the EuroSys paper itself was not obtained
read_parts: [thesis Chapter 5 in full (§§ 5.1–5.5, Figs. 5.1–5.11); Chapter 4 (FastMap) cross-checked against the ATC'20 paper; the EuroSys paper's graph (Ligra) experiment is not in the thesis chapter and was not read]
retrieved: 2026-11-30
area: r1-ooc
cites: [papagiannis-2020-fastmap]
cited_by: []
```

**Problem and contract.** Page faults over memory-mapped files cost too much for fast
devices even on a cache hit. Aquila is a library OS: the application runs in VMX non-root
ring 0 (Dune), handles its own page faults, and reaches the device directly (SPDK for
NVMe, DAX for NVM).

**How it works.** No ring switch on a fault (trap 552 against 1,287 cycles); its own DRAM
cache (lock-free hash, per-core and per-NUMA free lists, batched eviction of 512 pages and
batched TLB shootdowns); radix tree for VMAs; 1 GB huge pages; AVX2 copies for NVM (§ 5.2).
About 20 k lines of C and C++.

**Results, with their conditions.** 2 × 8-core Xeon E5-2630 v3, Optane P4800X, kernel
4.14, memory limited by cgroups.
- A Linux page fault costs 5,380 cycles on average; 2,724 cycles (1.13 µs) even without
  device I/O, "comparable to accessing an NVMe device" (§ 5 intro, Fig. 5.1).
- Aquila: 1.83× lower fault cost in memory, 2.06× out of memory (8 GB cache, 100 GB data).
- Random reads, shared file, out of memory: 2.17× Linux at 1 thread, 12.92× at 32 threads
  (Fig. 5.7).
- RocksDB, 32 GB data, 8 GB cache, YCSB C: Linux mmap "performs poorly" (it prefetches
  128 KB for 1 KB reads); on NVMe, Aquila and direct I/O with a user cache are within
  0.96–1.06× of each other, "because throughput is limited by the device itself"
  (Fig. 5.9).

**Limits.** Needs VT-x, Dune, a dedicated device or partition (SPDK) and changes at
application start; system calls cost more. Not usable in a product that runs as a normal
user process.

**Takeaways for Everygraph.**
- Even the best mapped path only **equals** direct I/O plus a user-space cache on an NVMe
  drive when the data does not fit. Direct reads with our own cache are the robust choice;
  this confirms T2/T7 from the side of mmap's best case.
- The cost of a page-cache hit (about 1 µs per 4 KiB fault on Linux) is the per-page form
  of P3's finding that a cached buffered stream still costs CPU (synthesis § 1.6).

**Safe claims and do-not-claim.**
- Safe: in their RocksDB test on NVMe with data 4× the cache, Aquila matched direct I/O
  (0.96–1.06×) and Linux mmap was far slower.
- Do not claim: Aquila's graph-processing results; the EuroSys paper's Ligra section was
  not read.

**Citation leads.** FastMap; Dune; DI-MMAP; TriCache (user-space mmap alternative);
vmcache.

**Decision proposed.** evidence for T7; reject library-OS approaches for the product.

## papon-2024-cave

```yaml
title: "CAVE: Concurrency-Aware Graph Processing on SSDs"
authors: Tarikul Islam Papon, Taishan Chen, Shuo Zhang, Manos Athanassoulis
year: 2024
venue: PACMMOD 2(3), art. 125 (SIGMOD 2024)
doi: 10.1145/3654928
fulltext: authors' copy (earlier review)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/cave-sigmod24.pdf sha256:5493197cc7fd4d3c04564d5ba5454bafc4d695ab7196937dbda03762641f6319
code: https://github.com/BU-DiSC/CAVE (Apache-2.0 per the earlier review; `Serializer.cpp`, `BlockCache.hpp` read there)
record: S2:b481c322e39717537b6ca15e9406a5319ebfe01a
read: full
read_parts: [all 26 pages: §§ 1–8, Algorithms 1–6, Tables 1–2, Figs. 1–14 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph, maass-2017-mosaic, liu-2017-graphene]
cited_by: [chen-2025-acgraph, papon-2024-phdsym]
```

**Problem and contract.** Graph traversals on SSDs that issue as many independent I/Os as the
device's measured concurrency k.

**How it works.** 4 KiB vertex blocks (degree, edge-block address) and 4 KiB edge blocks
(up to 1,024 4-byte ids; small lists bin-packed first-fit, large ones span blocks) (§ 4.1).
`ProcessQueue` gives each frontier vertex to a thread; `ProcessQueueBlock` groups the
frontier by edge block so each block is read once per iteration (§ 4.2). Concurrency comes
from **threads issuing blocking `pread` with `O_DIRECT`**, the thread count set to k (§ 5).
A CLOCK cache pool with one global lock held briefly (1.3% lock wait at 64 concurrent I/Os,
Fig. 6). BFS with CAS on `visited`; WCC by repeated parallel BFS; PageRank by pull over
all vertices.

**Results, with their conditions.** 2 × 20-core Xeon Gold 6230, 384 GB; Optane P4800X
(k_r = 6), PCIe P4510 (k_r = 60), SATA S4610 (k_r = 25); 3 runs. BFS speed-ups at a 3% cache:
7–984× GraphChi, 1.1–22× GridGraph, 0.1–5.2× Mosaic (Fig. 10(A)). Friendster: the blocked
variant is flat in cache size; the non-blocked one gains with cache (Fig. 7(A)). CPU below
5% while the disk is near 100%: I/O-bound (Fig. 10(B)). Time falls with concurrent I/Os
until saturation (16–32 on SATA), then rises from thread overhead (Fig. 9). **PageRank was
run only on YouTube, RoadNet and LiveJournal (≤ 1 GB)** (Fig. 13); dense SD graph: GridGraph
1.6× faster on WCC (Fig. 11(B)).

**Limits.** Speed-ups compare a frontier-selective engine with full-scan engines on default
settings; no PageRank on a graph larger than memory. ACGraph measured CAVE at ≤ 800 MB/s and
"prolonged zero I/O" at each iteration start, from single-threaded task distribution
(`chen-2025-acgraph` § 3.2). 4-byte offsets limit graph size.

**Takeaways for Everygraph.**
- Concurrency from **threads blocking in direct `pread`**, more threads than cores
  (60 on 40 cores for the P4510): the same mechanism as P2 and as Pearce'10. Where: P2, #46.
- A per-device k from a probe (#263's probe measured 64–256 readers here); k differs by
  device by 10×, so it must be measured (also `papon-2024-phdsym`: 60 or 80 for the same
  model in two texts).
- Reading each block once per iteration makes cache size irrelevant for that kernel, as our
  scans do (§ 2.3, f* = 0 when I/O hides).

**Safe claims and do-not-claim.**
- Safe: CAVE sets I/O concurrency to a measured per-device optimum; its BFS was I/O-bound
  with CPU below 5%.
- Do not claim: CAVE's PageRank or WCC numbers for large graphs (none on PageRank above
  1 GB); its speed-ups as technique-only gains.

**Citation leads.** ACE and the PIO model (`papon-2024-phdsym`); ACGraph; Blaze; Haas and
Leis (modern NVMe).

**Decision proposed.** adopted in #178 (queue depth from a probe); evidence for P2.

## papon-2024-phdsym

```yaml
title: "Enhancing Data Systems Performance by Exploiting SSD Concurrency & Asymmetry"
authors: Tarikul Islam Papon
year: 2024
venue: ICDE 2024 PhD Symposium
doi: 10.1109/ICDE60146.2024.00454
fulltext: https://cs-people.bu.edu/papon/pdfs/paper-icde24-phd-symposium.pdf
local: /home/tux/graphlab/papers/r1-ooc/2024-papon-phdsym.pdf sha256:4374c0ba0f9ae58723bbd5bc9081cdd21aeec0a4a57742cda44805b41c476574
code: none
record: S2:09dbf231c05ea0d1b8e10d13fb8fa75d243393d1
read: full
read_parts: [all 5 pages: §§ I–III and the CAVE summary, Figs. 1–6]
retrieved: 2026-11-30
area: r1-ooc
cites: [papon-2024-cave]
cited_by: []
```

**Problem and contract.** A thesis summary: storage-heavy systems ignore SSD read and write
**concurrency** (k_r, k_w) and **asymmetry** (α, write cost over read cost).

**How it works.** The Parametric I/O model PIO(M, k_r, k_w, α) (§ II). Two uses: ACE, a
buffer-pool manager that writes back k_w dirty pages concurrently when it must evict a dirty
page, evicts only clean pages, and may prefetch concurrently (§ III); and CAVE (card
`papon-2024-cave`).

**Results, with their conditions.** Device parameters measured on their server: Optane
P4800X α = 1.1, k_r = 6, k_w = 5; PCIe P4510 α = 2.8, k_r = 80, k_w = 8; SATA S4610
α = 1.5, k_r = 25, k_w = 9 (§ III-C). ACE in PostgreSQL 11.5: up to 32.1% lower latency on
the P4510; TPC-C mix 1.27–1.32× with four replacement policies; buffer misses up by at most
0.003%, writes by 0.12%. (CAVE's paper reports k_r = 60 for the same P4510; the symposium
text says 80.)

**Limits.** A 5-page summary of other papers; the PIO model and ACE are evaluated in full
elsewhere (ACE: ICDE 2023, not read).

**Takeaways for Everygraph.**
- Our device probe (#263, closed) measures read concurrency; it should also measure **write
  concurrency and asymmetry**, because spill-heavy phases (Leiden's buckets, #60) write.
  Batched concurrent write-back of k_w pages is the cheap lever there. Where: #60, #240.
- The two values of k_r for the same drive model (60 and 80) show that k is a measured
  setting, not a constant: the probe must run on the user's drive.

**Safe claims and do-not-claim.**
- Safe: on their P4510, writing back 8 dirty pages concurrently cut PostgreSQL workload
  latency by up to 32.1%.
- Do not claim: the PIO model's predictions for our drive.

**Citation leads.** ACE (ICDE'23); PIO model (Papon and Athanassoulis, DaMoN'21 / CIDR);
CAVE; ReStore.

**Decision proposed.** small addition to the device probe (k_w, α) when #60 spills in
production.

## pearce-2010-asyncsemiext

```yaml
title: "Multithreaded Asynchronous Graph Traversal for In-Memory and Semi-External Memory"
authors: Roger Pearce, Maya Gokhale, Nancy M. Amato
year: 2010
venue: SC 2010
doi: 10.1109/SC.2010.34
fulltext: https://parasol.tamu.edu/publications/download.php?file_id=686 (host down on 2026-11-30; read from the Wayback Machine copy of that URL)
local: /home/tux/graphlab/papers/r1-ooc/2010-pearce-asyncsemiext.pdf sha256:7bdf5ad581c719cb4f4329c3a30ff5f70c69219f84b056e2fde1f9b17794f5f7
code: HavoqGT (LLNL) is the later code base; not read
record: S2:400c8f6d1bc0284b887f3f6412e07f9be70650f8; Crossref 10.1109/sc.2010.34
read: full
read_parts: [all 11 pages: §§ I–VII, Figs. 1–7, Table I; figure values only where the text states them]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [zheng-2015-flashgraph, lee-2019-basc]
```

**Problem and contract.** BFS, SSSP and connected components on graphs whose vertex state
fits in memory but whose edges do not (the paper's definition of semi-external memory),
on multi-core CPUs and NAND flash.

**How it works.** Asynchronous label-correcting traversal: one prioritized visitor queue
per thread, the queue chosen by a hash of the vertex, so a visitor owns its vertex and needs
no vertex lock (§ III-A). No barrier between levels; a vertex may be visited more than
once. In the semi-external version the queues are also sorted by vertex id as a secondary
key, so reads of adjacent CSR lists come close together (§ IV-C). Reads use "explicit POSIX
standard I/O" from a custom file-based CSR (§ IV-C). I/O concurrency comes from **thread
oversubscription**: up to 512 threads on 16 cores (§ IV-A); Fig. 1 shows random reads per
second rising with the number of threads issuing reads on all three flash setups.

**Results, with their conditions.** 16-core AMD Opteron 8356; in memory on a 256 GB node,
semi-external on the same node type with 16 GB and three RAID-0 flash setups (4× FusionIO,
about 200 k random reads/s; 4× Intel X25-M, about 60 k; 4× Corsair, about 30 k). RMAT
graphs of 2^25–2^30 vertices (9–136 GB on flash) and five web graphs. In memory, the
asynchronous BFS is 1.6–1.8× MTGL and 2.3–5.3× SNAP; CC 2.8–13× MTGL (§ V-C). Semi-external
BFS and CC on the FusionIO and Intel setups are faster than **serial** in-memory BGL; the
slowest SSD is comparable to it (§ V-D, Fig. 7). In every in-memory test, 512 threads beat
16 threads on 16 cores.

**Limits.** The semi-external baseline is a single-threaded in-memory library (BGL), not a
parallel in-memory run: the paper gives no ratio of semi-external to parallel in-memory
time. Asynchronous order makes the visit count, and for CC the work, depend on timing; the
final labels are unique (minimum label, shortest distance), the work is not.

**Takeaways for Everygraph.**
- The earliest evidence in this area that **threads above cores** hide flash latency for
  a traversal: the same lever as H2 (synthesis § 1.3) and P2. Where: #46, P2.
- Sorting the frontier by vertex id before reading is our block order already (ascending
  blocks, ADR 0012); it is not new for us.
- Asynchronous traversal is safe for results only where the fixpoint is unique (BFS
  levels, CC minimum labels); it does not fit PageRank or Leiden (D14).

**Safe claims and do-not-claim.**
- Safe: on their 16-core machine, oversubscribing to 512 threads was faster than 16 threads
  in every in-memory BFS, SSSP and CC case they report.
- Do not claim: that semi-external traversal matched parallel in-memory speed; the
  comparison is against serial BGL.

**Citation leads.** HavoqGT (Pearce, IPDPS'13, SC'14); FlashGraph; Ajwani and Meyer on
external BFS; DI-MMAP (LLNL's mmap runtime, a lead for the mapped regime).

**Decision proposed.** evidence for P2 (threads above cores); no new technique to adopt.

## roy-2013-xstream

```yaml
title: "X-Stream: edge-centric graph processing using streaming partitions"
authors: Amitabha Roy, Ivo Mihailovic, Willy Zwaenepoel
year: 2013
venue: SOSP 2013
doi: 10.1145/2517349.2522740
fulltext: not fetched in this checkpoint
local: none
code: https://github.com/epfl-dcsl/x-stream (not read)
record: S2:4bc31853ab9de45df2e03a0ea991f89d9449e42b
read: secondary
read_parts: [descriptions in GridGraph ATC'15 § 2 and in the earlier review]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: [zhu-2015-gridgraph]
```

**Problem and contract.** Edge-centric scatter-gather over an unsorted edge list, streaming
partitions, sequential I/O only.

**How it works (secondary).** Scatter streams edges and writes updates; gather streams the
updates; vertex partitions sized to fit the cache or memory. GridGraph contrasts it: X-Stream
"first generat[es] and then stream[s] through the updates" (GridGraph § 3).

**Results, with their conditions.** Not read.

**Limits.** Writes an update stream every iteration; no selective scheduling.

**Takeaways for Everygraph.** None new: our pull kernels over sorted, compressed lists write
nothing per iteration. The update stream is the "vertex passing" family (P7 of the earlier
review rejects it for D14).

**Safe claims and do-not-claim.** Safe: X-Stream streams edges and updates sequentially.
Do not claim any number.

**Citation leads.** Chaos (scale-out X-Stream); GridGraph.

**Decision proposed.** reject (technique); a full read only if pass 2 finds a reason.

## sacco-1986-buffer

```yaml
title: Buffer management in relational database systems
authors: Giovanni Maria Sacco, Mario Schkolnick
year: 1986
venue: ACM Transactions on Database Systems 11(4):473–498
doi: 10.1145/7239.7336
record: crossref:10.1145/7239.7336
fulltext: owner download (ACM), 2026-11-30
local: /home/tux/graphlab/papers/r1-ooc/1986-sacco-buffer.pdf sha256:70d6ea56f8223ddafab208fd0d2e54a3972e1cd8e54a095ce5aac1fdc66a5c1c
code: none
read: full
read_parts: [§1–8, Tables I–III, Figs. 1–8 text]
retrieved: 2026-12-01
area: r1-ooc
cites: []
cited_by: []
```

The full journal form of the hot-set model; r11 carded the 1982 VLDB paper
(sacco-1982-hotset in `r11-architecture/cards.md`) and lists this one in its `missing.md`.

**Problem and contract.** Give each query the buffer it needs, known before it runs, so the
optimizer can cost plans by buffer size and the scheduler can avoid thrashing.

**How it works.** The fault count as a function of buffer size is a step curve: stable
intervals separated by a few jumps (§3). A hot point is the lower end of a stable interval;
any size inside an interval costs memory with no fewer faults. Looping reuse gives a sharp
jump at loop size + 1 under LRU (nested scan: faults P1 + P2 above 1 + P2, K1·(1 + P2) below);
index reuse gives a smooth one, interpolated between a cold and a hot point (§3.2–3.4). The
hot set is the chosen hot point: the largest under the buffer (§4.1), or better the one with
the smallest buffer consumption = size × response time, or a weighted sum of faults and
consumption (§4.2.2). Buffer manager (§4.2.1): one LRU chain per query capped at its hot set,
plus a shared free list; a "deficient" query below its hot set may not steal from others.

**Results, with their conditions.** Simulation of System R with 9 queries, buffers of 15 and
19 frames, 4–5 users, times in timerons (Table III). Experiment 1: 30,242 faults against
54,331 for global LRU (0.56×), throughput 1.16×, response 0.66×. Experiment 2: faults 0.83×,
throughput 1.07×, but worst-case unresponsiveness 6.87× worse (small queries queued).
Plan choice (§5): for R1 (20 pages, 5,000 tuples) ⋈ R2 (10 pages, 600 tuples) by nested
scans, the classic I/O cost picks R2 outer (6,010 against 50,200 page reads); with a buffer of
at least 11 frames R1 outer is better, and in [11, 20] the classic choice causes 5,980 more
faults. Fault curves of plans cross.

**Limits.** 1986 database sizes (buffers under 80 KB); a simulation that ignores CPU–I/O
overlap; hot points are an LRU artefact (Chou–DeWitt, r11).

**Takeaways for Everygraph.** It supports two existing rules and adds no new one. (1) Our
planner's grant for a cyclic scan (PageRank passes over a store larger than RAM) should be at
a step of the fault curve: either the whole loop fits or the minimum; memory in between buys
nothing under LRU (r11 T4 "no memory where a holder's curve is flat"; r1 § 3 partial
residency). (2) Plan and grant are chosen together, because plan costs cross as the grant
changes (§5); our planner already costs plans per budget. The space × time "buffer
consumption" matters only with concurrent queries, which 0.1 does not have.

**Safe claims and do-not-claim.** Safe: under LRU, a looping reference set one page larger
than the buffer faults on every reference, and plan costs computed without the buffer size
can pick the wrong join order (§3.2, §5 example). Do not claim: the simulation ratios as
measurements of a real system.

**Citation leads.** Chou–DeWitt DBMIN (r11, carded); Effelsberg–Härder buffer survey (TODS
1984); Denning working-set model.

**Decision proposed.** adopt the principle (already in r11 T4); no new issue. r11 can mark
its `missing.md` row as found and cite this card.

## sun-2019-graphmp

```yaml
title: "GraphMP: I/O-Efficient Big Graph Analytics on a Single Commodity Machine"
authors: Peng Sun, Yonggang Wen, Ta Nguyen Binh Duong, Xiaokui Xiao
year: 2019
venue: IEEE Transactions on Big Data (doi 10.1109/TBDATA.2019.2908384); read as arXiv 1810.04334v2
arxiv: 1810.04334
fulltext: https://arxiv.org/abs/1810.04334
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/graphmp-1810.04334.pdf sha256:7a41885efcb817e19bc7b1326a9f6b9a8fa0e4205ea5290a4a35d84dd1e5013a
code: none found
record: S2:26170c4e06b66e6381f04150889b84c2fc3d7237
read: full
read_parts: [the whole text of arXiv v2: §§ 1–5, Tables 1–8, Figs. 1–11 (figure text as extracted; plot values only where the text states them); reference list skimmed]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 2)
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: []
```

**Problem and contract.** Semi-external processing with a vertex-centric sliding window
(VSW): all vertices in memory, edge shards on disk, BSP iterations.

**How it works.** Three techniques (abstract): VSW, selective scheduling with Bloom filters
to skip shards with no active source, and a **compressed edge cache**. The cache keeps
loaded shards "if the cache system is not full", and never evicts (§ 2.4.2). It picks one of
five modes (page cache only; raw; snappy; zlib-1; zlib-3) as the smallest i with
S/γᵢ ≤ C, where S is the graph size, γᵢ the mode's ratio and C the cache size; if none
fits, it uses zlib-3 and "caches as many shards as possible in memory, and reads other
shards from disk".

**Results, with their conditions.** EU-2015, PageRank, first 10 iterations: about 48,650 s
with the page cache only, 42,075 / 34,077 / 9,678 / 5,868 s with caches 1–4 (§ 4.2,
Fig. 8). The text says "Cache-0 could cache about 20% of edge shards in memory without
data compressing" (§ 4.2); since cache 0 is the page cache only, this is most likely
cache 1. Cache 3 holds 84.3%, cache 4 all of them. Machine: 2 × Xeon E5-2620 (12 cores),
128 GB, a RAID-5 of four HDDs at up to 310 MB/s (§ 1 footnote, § 2.4.2). The first
iteration is slower because it fills the cache and the Bloom filters.

Arithmetic from these numbers: with about 20% resident, time is 0.86 of no cache; with
84.3% resident, 0.20; with all resident (but zlib-3 decode), 0.12. On this I/O-bound HDD
machine the time follows the non-resident fraction (1 − f) closely, which is what
synthesis § 2.3's model predicts when C·B ≪ S. It is the only published curve of time
against resident fraction found so far in this area, and it is on HDDs.

Other results:
- Selective scheduling (§ 4.1, Fig. 7, UK-2007): turned on only below 0.1% active
  vertices; total gain 5.8% (PageRank), 50.1% (SSSP), 9.5% (CC).
- Against in-memory GraphMat on Twitter (§ 4.3, Fig. 10), load time excluded: PageRank
  22 s against 28 s for 120 iterations, but SSSP 9.9 s against 1.3 s and CC 2.1 s against
  1.5 s. Shard-level skipping is coarse; a vertex-level frontier wins on sparse kernels.
- Tables 5–7 (minutes, first 10 iterations, load included): on Twitter, which fits the
  page cache of the 128 GB machine, NoCache and Cache differ little (PageRank 0.76 against
  0.67); on EU-2015 PageRank 797.98 against 94.48. Memory (Fig. 11, EU-2015 PageRank):
  23.53 GB without the cache, 91.37 GB with it (about 68 GB of cache).

**Limits.** HDDs: decompression at 903 MB/s per core beats the disk by far; on NVMe at
7 GB/s the trade differs. The mode rule is static; no cost model of compute. The cache
admits shards first come, first served, and never evicts; which shards stay is the order
of the first pass, not a choice. The comparison with other out-of-core systems counts
the first iteration with load; the comparison with GraphMat leaves preprocessing out in
one case and in in the other (§ 4.3), and the authors report both.

**Takeaways for Everygraph.**
- A fixed resident set, never evicted, sized to the memory left: the simplest form of
  partial residency for repeated scans (synthesis § 2.2, lesson 1). Where: #45, #46. Our
  store is already compressed (codec 0), so a "cache mode" is only "decoded or not".
  Test: E-R2.
- A first pass that fills the resident set costs nothing extra if the first pass reads
  the store anyway.

**Safe claims and do-not-claim.**
- Safe: GraphMP keeps as many shards as fit in an in-application cache and chooses the
  cache's compression from graph size and cache size; on HDDs this cut PageRank time by up
  to 8.3× (EU-2015, 10 iterations), and the time fell with the resident fraction.
- Do not claim: any gain on NVMe; that its rule is a cost model of time; that the cache
  chooses its resident shards (it keeps the first ones loaded).

**Citation leads.** GraphMP's earlier conference version (VSW); GraphZ; CLIP; selective
scheduling with Bloom filters.

**Decision proposed.** adopt the idea (fixed resident set in the ledger) through
experiment E-R2.

## vora-2019-lumos

```yaml
title: "Lumos: Dependency-Driven Disk-based Graph Processing"
authors: Keval Vora
year: 2019
venue: USENIX ATC 2019
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/atc19/presentation/vora
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/lumos-atc19.pdf sha256:a82d2b48aa391f695719d77245518f85de7d155fe6b15696ad20447a35dc3534
code: https://github.com/pdclab/lumos (licence not checked)
record: S2:ccd688b7d659c1773d29c6c4d3c651e62f4f6c37
read: full
read_parts: [all 15 pages: §§ 1–7, Algorithms 1–3, Tables 1–7, Figs. 1–9 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zhu-2015-gridgraph]
cited_by: [yang-2024-grafu, liao-2026-kedagraph, yang-2024-seraph, huan-2025-gem]
```

**Problem and contract.** Out-of-core BSP processing on GridGraph that computes values of
iteration t+1 while edges of iteration t are in memory, keeping synchronous semantics.

**How it works.** Partial aggregation: in iteration t, edges with p(u) < p(v) (and, with
intra-partition propagation, p(u) = p(v) while the partition is held) add `u_t` into
`secondary_sum[v]` (Algorithm 3, `CROSSPROPAGATE` with `ATOMICADD`). A secondary layout on
disk holds only the remaining edges, read in odd iterations (§ 3.3). Propagation distance 2
only: distance 3 gives under 0.01% of edges (Table 2). Degree-based partition heuristics
(HOF, HIL, HRF) raise the share (§ 5.3).

**Results, with their conditions.** AWS h1.2xlarge: 8 vCPU, 32 GB, one HDD at 278 MB/s;
TT, FT, YH, 10 iterations of six algorithms. Cross-iteration propagation covers 67.5–93.8%
(Table 6); LUMOS 1.65–1.74× faster than GridGraph (Table 5); GridGraph spends 74–83% of its
time reading (§ 6.2). RMAT29 PageRank, 64 GB: on 1 HDD 1.8×, on 2–4 HDDs 1.3–1.4×; on 1–4
i3.8xlarge NVMe SSDs (1.2–3.9 GB/s) about 1.4× and "doesn't vary much as SSDs increase"
(§ 6.3, Fig. 7). Disk space +7–33%.

**Limits.** Atomic float adds: the summation order depends on thread timing, so results are
not bit-identical between runs, let alone to an in-RAM BSP run. The gain falls as bandwidth
rises. Seraph (FAST'24) measured LUMOS at "barely any improvement" over GridGraph for
PageRank except on Twitter, on 2 NVMe drives (`yang-2024-seraph` § 4.1).

**Takeaways for Everygraph.**
- Future values save bytes; on fast drives the saving shrinks (their own NVMe runs and
  Seraph's independent ones). Our PageRank is not byte-bound with direct reads (P1). The
  order of additions also breaks D14 unless made fixed. Reject for now, on a full read.

**Safe claims and do-not-claim.**
- Safe: LUMOS was 1.65–1.74× faster than GridGraph on one HDD, about 1.4× on NVMe SSDs, in
  its evaluation.
- Do not claim: bit-identical results to BSP; that the HDD gain holds on NVMe.

**Citation leads.** Grafu; GraphSD; KedaGraph; Seraph's independent test; DynamicShards.

**Decision proposed.** reject for now (synthesis § 6 item 8).

## wang-2026-chunkgraph

```yaml
title: High-Performance Graph Processing on NVMe SSDs via Chunk-Based Representation and Access
authors: Rui Wang, Weixu Zong, Shuibing He, Songhua Zhou, Xinyu Chen, Zhenxin Li, Zheng Dang
year: 2026
venue: ACM Transactions on Storage
doi: 10.1145/3829357
fulltext: https://dl.acm.org/doi/pdf/10.1145/3829357 (CC BY; downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/wang-2026-chunkgraph.pdf sha256:eade18d3f20b7d1acf92ff18c6e5541999f82164ea7b8fbe142b204b523e6677; ATC'24 version /home/tux/graphlab/sota-2026-11-26/papers/ooc/chunkgraph-atc24.pdf
code: ATC'24 artifact on Zenodo (earlier review; licence not checked)
record: S2:92c3f07e1ba3e4b986f19b772f06efa39511b5c0
read: full
read_parts: [all 31 pages of the TOS version: §§ 1–7, Tables 1–5, Figs. 1–24 (figure values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [kim-2022-blaze, liu-2017-graphene, zheng-2015-flashgraph]
cited_by: [chen-2025-acgraph]
```

**Problem and contract.** Run an in-memory engine's algorithms (Ligra) on graphs whose
adjacency is on NVMe, with vertex metadata (about 20 B per vertex) in memory.

**How it works.** Lists of degree ≤ 2 stored **inside the in-memory index** (no I/O at all);
medium lists in aligned chunks of 4 KiB / 32 KiB / 256 KiB / 2 MiB so a list never straddles
two chunks; hubs on huge pages; a BFS-based reordering that also fills chunk gaps (§ 3).
TOS adds: SPDK user-space asynchronous I/O (device unbound from the kernel driver, about
2,000 lines), and a hotness-aware chunk cache (hotness = α·in/out-degree ratio + (1 − α)·
access count; evict by threshold or min-heap) (§ 4).

**Results, with their conditions.** 2 × Xeon Gold 5318Y (48 threads on one socket), 128 GB,
two Intel P5520 NVMe. Against Blaze 2.14–23.57×, against Ligra-mmap 1.45–3.65×, mostly on
sparse kernels; PageRank "sometimes even slightly slower" than both (§ 5.2). Blaze executed
up to 185.56× more CPU instructions than ChunkGraph (Fig. 13). SPDK: +1.12× read bandwidth,
1.17× run time on average; kernel software overhead up to 52.6% of I/O time but 9.47% of run
time (§ 5.3, Figs. 16–17). Hotness-aware cache: 1.08–1.18× on BFS; on CC and PR no gain,
up to 6% slower than FIFO/LRU (§ 5.3, Fig. 18). Memory budget 100% → 20% of Kron30: BFS
slows 3.43× (Ligra-mmap 7.44×); "a cache size of 20%–40% of the total edge data is
sufficient" (§ 5.5).

**Limits.** SPDK needs root and a dedicated device; io_uring was not measured against it.
Raw 4-byte lists. Baselines on default settings.

**Takeaways for Everygraph.**
- For whole scans (PR, CC) the **cache policy does not matter** (hotness ≈ FIFO ≈ LRU);
  only residency size does. This matches ACGraph's Fig. 2 and synthesis § 2.2 lesson 1.
- For frontier kernels, keep **tiny lists in memory with the index**: both ChunkGraph and
  ACGraph do it; it removes I/O for the most numerous vertices at nearly no memory cost.
  Candidate for the resident set of frontier kernels (§ 2.4), to be weighed against degree
  bins (IOE-Order) and GVS (Basc).
- SPDK is out for us (root); the kernel I/O software share (≤ 9.5% of run time) bounds what
  any I/O-stack change can give.

**Safe claims and do-not-claim.**
- Safe: on their NVMe machine, the hotness-aware cache helped BFS by up to 1.18× and did not
  help CC or PageRank.
- Do not claim: that ChunkGraph speeds up PageRank; an io_uring number.

**Citation leads.** TriCache; Blaze; Graphene; MBFGraph; XPGraph.

**Decision proposed.** chunk layout stays rejected (earlier review); adopt "tiny lists with
the index" as a candidate for frontier residency (experiment, § 2.4); reject SPDK.

## xu-2023-losc

```yaml
title: "LOSC: A locality-optimized subgraph construction scheme for out-of-core graph processing"
authors: Xianghao Xu, Fang Wang, Hong Jiang, Yongli Cheng, Yu Hua, Dan Feng, Yongxuan Zhang
year: 2023
venue: Journal of Parallel and Distributed Computing 172, 51–68
doi: 10.1016/j.jpdc.2022.10.005
fulltext: authors' version (earlier review, helper)
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/losc-jpdc22.pdf sha256:290cc00b018a81f28af6a1653fabfcd84723d26ab93842018406ae8cb7c82144
code: none found
record: S2:0d4b47651e28110facb1aa56147e5f58d787ca80
read: partial
read_parts: [abstract, § 3.5 I/O cost analysis, the bitmap and "I/O-based benefit evaluation model" passage; the earlier review read method and evaluation (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph, zhu-2015-gridgraph]
cited_by: [xu-2026-survey]
```

**Problem and contract.** Out-of-core vertex-centric processing with a compact edge format
and selective loading of active edges.

**How it works.** Two bitmaps (vertex state, interval) to skip intervals with no active
vertex. Each iteration compares two predicted I/O costs: a sequential load of all edges
(C_LOSC, total bytes over the sequential bandwidth) and a random load of the active
vertices' out-edges through an out-index (bytes over the random read bandwidth, plus the
vertex records over the sequential read and write bandwidths). It loads only the active
edges when the second is smaller. The four bandwidths are measured once with fio.

**Results, with their conditions.** Up to 9.4× and 5.1× faster than GraphChi and GridGraph,
up to 6.9× faster than FlashGraph (abstract); their machine, HDD-era settings per the
earlier review. Not re-checked.

**Limits.** I/O-only model: no compute term, so it cannot tell when I/O hides behind
compute. Bandwidths measured outside the system.

**Takeaways for Everygraph.**
- The shape of a per-iteration choice between "read all" and "read active" from measured
  device rates. `CompressedStream` uses a fixed rule (at most half of a block passes);
  a device probe and this comparison would replace it (earlier review P4). Where: #45,
  #46. Test: A/B of the rule against the model on PR #254's filtered scans.
- Add the missing compute term (synthesis § 2.3) before adopting it.

**Safe claims and do-not-claim.**
- Safe: LOSC chooses per iteration between sequential loading of all edges and random
  loading of active edges by comparing predicted I/O costs from measured bandwidths.
- Do not claim: that the model predicts time on NVMe; its speed-ups against modern systems.

**Citation leads.** GraphSD and HUS-Graph (same group); G-Store; NXGraph; GraphZ.

**Decision proposed.** experiment (with a compute term), inside P4 of the earlier review.

## xu-2026-survey

```yaml
title: A Survey of Large-Scale Out-of-Core Graph Processing
authors: Xianghao Xu, Fang Wang, Yongli Cheng, Yucheng Zhang
year: 2026
venue: ACM Computing Surveys 58(15), art. 399
doi: 10.1145/3838595
fulltext: https://dl.acm.org/doi/pdf/10.1145/3838595 (CC BY; downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/xu-2026-survey.pdf sha256:06fcca08f0ef17570ad6759efcf3a81fb70f3830da0011f7182833ea8d196097
code: none
record: S2:d5d04b02dd23887f2719ee06a1dfb19b941e2bca (DBLP journals/csur/XuWCZ26)
read: full
read_parts: [all 36 pages: §§ 1–9, Tables 1–6, Figs. 1–6; reference list skimmed]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [vora-2019-lumos, yang-2024-grafu, zhu-2015-gridgraph, zheng-2015-flashgraph, liu-2017-graphene, lee-2019-basc, yang-2022-ioeorder, wang-2026-chunkgraph, papon-2024-cave, kim-2022-blaze, chi-2016-nxgraph, kumar-2016-gstore, xu-2023-losc]
cited_by: []
```

**Problem and contract.** A survey of about 70 out-of-core graph systems, organized by
"dimensions of optimization".

**How it works.** Taxonomy (Fig. 1, Tables 1–4): preprocessing (static and dynamic
partitioning; degree-, locality-, future-propagation-aware, global and hardware ordering;
adjacency, id and global compression; reduction and approximation); execution model (BSP,
asynchronous, bounded asynchronous, block-centric); programming model (vertex, edge,
hybrid); access pattern (partition-sequential, page-random); storage (I/O parallelism,
merging, amplification, caching static and dynamic, multi-tier); application-specific,
distributed and GPU out-of-core. § 7 gives a compatibility table (Table 5) and per-pattern
recommendations (Table 6): frontier kernels → source-based or dynamic partitions,
asynchronous, page-random access, caching; global iteration (PageRank) → 2-D partitions,
BSP, sequential access, merging, future values.

**Results, with their conditions.** No new measurement. Numbers are quoted from the papers
(for example GridGraph's preprocessing pays off after 9 PageRank and 27 WCC iterations over
X-Stream on Twitter, § 3.5.2).

**Limits.** Same group as LOSC, HUS-Graph and GraphSD, which it cites prominently; its
recommendations restate the systems' own claims. It has **no section on memory budgets**:
how a system splits or adapts its memory, cost models for a resident fraction, or memory
arbitration do not appear.

**Takeaways for Everygraph.**
- **Saturation check (PROTOCOL coverage 2):** every technique family in its taxonomy is
  already covered by a card, the earlier review, or a routed area (r5 for ordering and
  compression, r9 for dynamic graphs, r8 for GPU and distributed). No new family that
  bears on a decision of this area.
- The gap it leaves (budget use, arbitration, adaptation) is exactly where this area's
  evidence comes from databases (DuckDB, Kuiper'24, Pang'93) and a few graph systems
  (GraphMP, NXgraph, G-Store, TurboGraph++). This is a finding about the literature, and it
  is the anti-echo-chamber result: the graph-systems view and the database view agree on
  scan forms, but only the database side studies budget smoothness.

**Safe claims and do-not-claim.**
- Safe: the survey classifies out-of-core graph systems by preprocessing, execution,
  programming model, access pattern and storage techniques, and recommends source-based
  random access for frontier kernels and 2-D sequential access for PageRank-like kernels.
- Do not claim: its quoted speed-ups as independent measurements.

**Citation leads.** GAC (adaptive caching), KLA (bounded asynchrony), TaijiGraph, PathGraph,
V-Part, MultiLogVC, DynamicShards (its Tables 1–4); all triaged in queue.md.

**Decision proposed.** used for the saturation check; no technique to adopt.

## yang-2022-ioeorder

```yaml
title: Practicably Boosting the Processing Performance of BFS-like Algorithms on Semi-External Graph System via I/O-Efficient Graph Ordering
authors: Tsun-Yu Yang, Yuhong Liang, Ming-Chang Yang
year: 2022
venue: FAST 2022
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast22/presentation/yang
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/recent/ioeorder-fast22.pdf sha256:5410d1fc90a5678bbf449dff60552af3229c431343095120cbed92600a2cd5cf
code: not checked
record: S2:392e208a701521d19c5561e1fc62a86667e4adb7
read: partial
read_parts: [§ 2.1 I/O cache and pre-caching, § 2.2 motivation with Fig. 2(b); the earlier review read it in full (helper)]
retrieved: 2026-11-30
area: r1-ooc
cites: [zheng-2015-flashgraph]
cited_by: [yang-2024-seraph]
```

**Problem and contract.** BFS-like algorithms on a semi-external system: many small random
reads of edge lists.

**How it works.** A graph ordering (BFDS: breadth first, degree second) plus a **static
cache**: data "pre-loaded and … not evicted during the whole execution" (§ 2.1). The static
cache must be re-filled "whenever the available memory space for static cache changes"
(online pre-processing).

**Results, with their conditions.** Motivation (§ 2.2, Fig. 2(b), uk-2007 under Norder):
with GVS's static cache at 0–40% of the edge data, time keeps falling, but I/O efficiency
reaches 73.1% only at 40%. The earlier review reports BFS 17–22% faster than Norder+GVS
(SATA SSD).

**Limits.** BFS-like kernels; one author group (also Seraph and Grafu): see the
anti-echo-chamber note in queue.md.

**Takeaways for Everygraph.** A static cache is a pure function of the budget and the
graph, so its bytes are reproducible: the right kind of residency for a deterministic
engine (synthesis § 2.2, lesson 1). For frontier kernels, which records to keep matters
(degree bins); for whole scans it does not. Where: #46, m7-03.

**Safe claims and do-not-claim.**
- Safe: static caches pre-load edge data that stays for the whole run; the paper measures
  the I/O efficiency of one such cache against its size.
- Do not claim: that a static cache beats LRU in general.

**Citation leads.** GVS / Lee et al. (the static cache cited as [28]); Basc/Norder (ATC'19).

**Decision proposed.** experiment, inside E-R2 (choice of resident records for BFS).

## yang-2024-grafu

```yaml
title: "Grafu: Unleashing the Full Potential of Future Value Computation for Out-of-core Synchronous Graph Processing"
authors: Tsun-Yu Yang, Cale England, Yi Li, Bingzhe Li, Ming-Chang Yang
year: 2024
venue: ASPLOS 2024
doi: 10.1145/3620665.3640409
fulltext: https://dl.acm.org/doi/pdf/10.1145/3620665.3640409 (downloaded by the owner, 2026-11-30)
local: /home/tux/graphlab/papers/r1-ooc/yang-2024-grafu.pdf sha256:98bff54f2858b5ac1a012f5665c0ab303dbe0b3c578e06836d890ed6d80e7d31
code: none found (GitHub search "Grafu graph")
record: S2:1aed767b103863a43ec33ae5cbfeddc99fe1f374
read: full
read_parts: [all 15 pages: §§ 1–5, Algorithms 1–3, Tables 1–4, Figs. 1–10 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [vora-2019-lumos, zhu-2015-gridgraph]
cited_by: [xu-2026-survey, liao-2026-kedagraph]
```

**Problem and contract.** Future-value computation (compute part of iteration t+1 from edges
loaded in iteration t) under BSP semantics, on a GridGraph-style 2-D grid, semi-external.
Processing distance 2: the gain saturates at PD ≥ 3 (Fig. 2).

**How it works.** (1) **Elevator order:** forward over grid columns in odd iterations,
backward in even ones; after the first iteration every loaded edge is also used for the
next iteration, so each later iteration loads about half the edges; the optimum at PD = 2 is
50% (§ 3.1). (2) **Conditional barrier:** a thread waits only before a grid whose source
partition's future values are not ready (§ 3.3). (3) **Greedy colouring** reorders vertices
to shrink diagonal grids, which must be held in memory to future-compute them (§ 3.4).
PageRank's code (Algorithm 3) adds `next_sum[target] += sum[source]` in the order the grids
are processed.

**Results, with their conditions.** Xeon Platinum 8160 limited to 16 threads, one SATA SSD
(550 MB/s), memory = all vertex data + 5% of edges; PR, WPR, LP, DP, BP, 20 iterations; 5
runs. Against GridGraph: I/O −47.4%, time −42.9% on average; LUMOS: I/O −34.4%, time
−24.2%; Grafu over LUMOS: −21.4% I/O, −23.0% time (§ 4.2, Fig. 7). Fully external (2 GB,
RMAT30): Grafu-fully 46.2% faster than GridGraph (§ 4.5).

**Limits.** SATA SSD only, where the runs are I/O-bound. Summation order: future-computed
contributions are added in a different order from a plain BSP pass over the same layout, so
floating-point sums differ from the in-RAM order unless both paths share it (not discussed).
Needs a 2-D grid layout. Seraph (FAST'24, same group) found LUMOS-style future values gave
"barely any improvement" for PageRank beyond Twitter on NVMe in its setting
(`yang-2024-seraph`).

**Takeaways for Everygraph.**
- The elevator order is the alternating scan #46 already has (`Settings::alternate`), used
  there for page-cache reuse, not for future values. Confirmed from the text.
- Future values cut **bytes**, not compute. On our NVMe PageRank, bytes are not the
  bottleneck once reads are direct (P1: 1.08×, f* = 0), so the ceiling of the gain is small;
  and the changed summation order conflicts with D14's bit-identical results across regimes.
  Reject for the semi-external NVMe case; reconsider only for slow drives (f* > 0) with a
  summation order shared by the in-RAM path.

**Safe claims and do-not-claim.**
- Safe: on a SATA SSD with vertex data plus 5% of edges in memory, Grafu cut I/O by 47.4%
  and time by 42.9% against GridGraph on average over five synchronous algorithms.
- Do not claim: a gain on NVMe; that its results are bit-identical to an in-memory BSP run.

**Citation leads.** LUMOS; GraphSD; Seraph; DynamicShards; KedaGraph (relaxed barriers).

**Decision proposed.** reject for now (synthesis § 6 item 8), now on a full read.

## yang-2024-seraph

```yaml
title: "Seraph: Towards Scalable and Efficient Fully-external Graph Computation via On-demand Processing"
authors: Tsun-Yu Yang, Yizou Chen, Yuhong Liang, Ming-Chang Yang
year: 2024
venue: FAST 2024
doi: none (USENIX)
fulltext: https://www.usenix.org/system/files/fast24-yang-tsun-yu.pdf
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/seraph-fast24.pdf sha256:88e086eb517592d9baa2d7390a2eb243b6289fbb52c713aa2d80d767b56b77fc
code: not found
record: S2:0c3a3e5fccac42ef39636d676238b3f46ec4baf8
read: full
read_parts: [all 16 pages: §§ 1–6, Tables 1–3, Figs. 1–12 (plot values only where the text states them)]
retrieved: 2026-11-30 (full read 2026-11-30, checkpoint 3)
area: r1-ooc
cites: [zhu-2015-gridgraph, vora-2019-lumos, liu-2017-graphene]
cited_by: [yang-2025-seraph]
```

**Problem and contract.** Fully external computation: vertex data and edges both larger
than memory; memory O(c) independent of graph size.

**How it works.** On-demand reads of active edge lists instead of grid streaming (§ 2.3:
GridGraph-ODP beat GridGraph and CLIP by 59.0% and 36.3% on SSDs, lost 24.1% on HDD).
**Hybrid format:** grids with many edges stay in grid format; sparse ones and diagonal ones
in row format (Twitter: 14 of 64 grids in grid format; Eu2015 all row format) (§ 3.2).
**Vertex passing:** updates to vertices not in memory go to 1 MB per-partition buffers spilled
to log files and merged when the partition is loaded (§ 3.3). **Selective pre-computation:**
future active vertices within an id gap of 32 of current ones are processed now, to reuse
loaded pages (§ 3.4). Vertex and index data through `mmap`; edges through Linux AIO with
direct I/O (§ 3.5).

**Results, with their conditions.** Xeon Platinum 8160, 16 threads by taskset, cgroups,
2 Samsung NVMe at 6 GB/s total. Memory: 130 MB (Twitter) to 18 GB (RMAT, 112 B edges)
(Table 3). Over GridGraph, V-Part, CLIP: 8.9×, 4.9×, 4.0× time on asynchronous kernels;
**V-Part and CLIP are the authors' own re-implementations** (§ 4). PageRank: "all systems
perform similarly"; LUMOS "improves GridGraph by 39.8% on Twitter, but barely any improvement
on the other evaluated graphs" (§ 4.1). Pre-computation −16.1% time on average, not usable
for PageRank (§ 4.2.2). Memory sweep on Gsh2015 (900 MB, 2.4, 4.8, 16 GB): every
fully-external system gets faster with memory; Seraph at 4.2 GB is within 10.6% of Graphene
at 16 GB; Ligra+ with 7.2× the memory is 1.83× faster on average, 2.87× on PageRank
(§ 4.3, Fig. 12).

**Limits.** Re-implemented baselines; vertex passing writes per-update logs (earlier review:
about 29 GB per PageRank iteration on Friendster, arithmetic). Pre-computation changes
evaluation order (asynchronous kernels only).

**Takeaways for Everygraph.**
- On-demand reads of active records: built (PR #254).
- An **independent test of future values on NVMe**: barely any gain for PageRank. Supports
  rejecting LUMOS/Grafu-style future values for us (§ 6 item 8).
- A smooth time-against-memory curve for a fully external design, and a memory-to-speed
  exchange rate against semi-external (Graphene) and in-memory (Ligra+): context for #114.
- For #114, vertex passing is the non-deterministic-friendly alternative to a 2-D grid; the
  grid stays preferred for D14 (earlier review P7).

**Safe claims and do-not-claim.**
- Safe: in Seraph's PageRank runs on NVMe, LUMOS improved GridGraph by 39.8% on Twitter and
  barely at all on the other graphs.
- Do not claim: Seraph's speed-ups over CLIP or V-Part as comparisons with the original
  systems (re-implementations).

**Citation leads.** Seraph TOS 2025; Oasis (FAST'25); V-Part; CLIP; GridGraph-ODP.

**Decision proposed.** adopted in part (on-demand reads, built); the rest deferred to #114.

## yang-2025-seraph

```yaml
title: Leveraging On-demand Processing to Co-optimize Scalability and Efficiency for Fully-external Graph Computation
authors: Tsun-Yu Yang, Yizou Chen, Yuhong Liang, Ming-Chang Yang
year: 2025
venue: ACM Transactions on Storage 21(2), art. 11, 31 pages (February 2025)
doi: 10.1145/3701037
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r1-ooc/yang-2025-seraph.pdf sha256:55b229d1dbb796ab24420cc69491103bc11c1d1fdba4927cf688c1e65ed74dae
code: none found
record: crossref:10.1145/3701037; S2:a208313307821cfc5cc4d3b466d7533be30546c3
read: full
read_parts: [§1–6, Algs. 1–4, Tables 1–5, Figs. 1–14 text]
retrieved: 2026-12-01
area: r1-ooc
cites: [yang-2024-seraph, zhu-2015-gridgraph, vora-2019-lumos, liu-2017-graphene, yang-2024-grafu]
cited_by: []
```

**Problem and contract.** The journal version of Seraph (FAST'24, `yang-2024-seraph`):
fully external computation, memory O(c) independent of graph size.

**What the journal version adds** (compared with the FAST'24 card, section by section):
- **Construction cost** (§3.2, Table 1): building the hybrid format costs O(5E + (V/P+1)·G +
  V) I/O against O(4E) for GridGraph's grid; measured 20.6 / 475.5 / 1,294.5 / 2,906.2 s for
  Twitter / Gsh2015 / Eu2015 / RMAT, about 1.3× GridGraph's 15.6 / 382.9 / 979.9 / 2,285.5 s.
- **The format rule, stated as a cost** (§3.3.2): each chunk takes the format with the smaller
  upper bound of I/O, computed as if every vertex were active: grid = read the chunk's vertex
  data, index and edges; row = log one update per edge of the chunk. One chunk per row of
  chunks may stay in row format whatever its size, since the destination partition fits
  beside the source. Index entries are 8 B.
- **Interface and applicability** (§3.6): pseudocode of row and grid processing and the
  user's update and adjustment functions (BFS, WCC, PageRank); selective pre-computation must
  be switched off by hand for synchronous kernels; Lumos- or Grafu-style future values could
  be added by reordering grid processing (§3.6.2), not implemented.
- **Thread scaling** (§4.2, Fig. 12, Gsh2015, 4–64 threads): Seraph saturates at 16 threads
  for BFS, WCC and APSP, at 8 for k-core, and at 32 for PageRank; GridGraph saturates at 8.
  From 8 to 16 threads Seraph gains 1.36× on average. Seraph with 4 threads is 10.4× faster
  than GridGraph with 16, and 2.94× and 3.79× faster than CLIP and V-Part with 16.
- **I/O tables for pre-computation** (Tables 4–5): on RMAT, −25.8% (BFS), −25.1% (WCC),
  −15.2% (k-core), −12.1% (APSP) bytes read.
- The rest (§2.3 motivation, §4.1 comparison, §4.3 ablation, §4.4 memory sweep) repeats the
  FAST'24 numbers: 8.9×, 4.9×, 4.0× over GridGraph, V-Part, CLIP (re-implemented); PageRank
  within 11.1% of GridGraph; Seraph at 4.2 GB within 10.6% of Graphene at 16 GB; Ligra+ 1.83×
  faster with 7.2× the memory, 2.87× on PageRank. New in §4.4: Seraph at 16 GB (semi-external
  mode) is 1.31× faster than Graphene.

**Results, with their conditions.** Same server as FAST'24: Xeon Platinum 8160, 1 TB RAM
limited by cgroups, 16 threads by taskset, two Samsung NVMe at 6 GB/s total. RMAT uses 8-byte
ids (8.6 B nodes, 112 B edges).

**Check against r8's m9-07 verdict** (`r8-scale/synthesis.md` § 2). No conflict, and nothing
that settles it. The journal makes explicit that Seraph's choice per chunk is a worst-case
cost comparison between logging every edge's update and reading the grid, done once at build
time under an all-active assumption. That is the same quantity r8's experiment E3 counts,
except that Seraph does not combine updates per destination (uncombined upper bound). r8's
reading of the 29 GB figure as a worst case stands. The thread-scaling result adds one fact
for #114: on 6 GB/s NVMe, a fully external design is I/O-bound for traversal kernels from 16
threads, but PageRank keeps scaling to 32 threads, so PageRank is compute-bound there.

**Limits.** As FAST'24: re-implemented baselines, no code, no determinism discussion; vertex
passing applies updates in log order, so float sums depend on the order of the log (inference).

**Takeaways for Everygraph.** For #114 and m9-07: if a grid is ever built, decide row or grid
per cell by Seraph's build-time cost rule, with combined pair counts (E3) instead of the
uncombined edge count; budget the build at about 1.3× a plain grid build (Table 1). Nothing
for 0.1.

**Safe claims and do-not-claim.** Safe: building Seraph's hybrid format took about 1.3× the
time of GridGraph's grid (Table 1); on Gsh2015 Seraph's traversal kernels stop gaining beyond
16 threads, PageRank beyond 32 (§4.2). Do not claim: new speed-ups over FAST'24 (the
comparison numbers are the same runs).

**Citation leads.** Oasis (FAST'25; TOS 2026, `yang-2026-oasis`); Wonderland; dynamic shards
([52] in the paper).

**Decision proposed.** monitor; #114 stays deferred; m9-07's verdict unchanged.

## yang-2026-oasis

```yaml
title: Enabling Cost-effective and Efficient All-Distance Sketching in Out-of-core Approximate Graph System
authors: Tsun-Yu Yang, Yizou Chen, Yi Li, Bingzhe Li, Ming-Chang Yang
year: 2026
venue: ACM Transactions on Storage 22(4), art. 39, 30 pages (journal version of Oasis, FAST'25)
doi: 10.1145/3813113
record: crossref:10.1145/3813113
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r1-ooc/2026-yang-oasis.pdf sha256:d7ee9056dc36f02051f8a74e43342962e4145b12955b53f45fb43e519dc4ed52
code: none found
read: full
read_parts: [§1–6, Algs. 1–11, Tables 1–3, Figs. 8–20 text]
retrieved: 2026-12-01
area: r1-ooc
cites: [yang-2024-seraph, zhu-2015-gridgraph, liu-2017-graphene]
cited_by: []
```

**Problem and contract.** All-distance sketches (ADS, k smallest ranks per distance; HIP
estimators) for neighbourhood function, distance, closeness, closeness similarity, effective
diameter, reverse rank and influence, built and queried with the sketches on SSD. Results are
approximate, with the usual ADS error bounds; ranks are random.

**How it works.** Construction (Alg. 3): the pruned Dijkstra/BFS of Cohen's "advanced" scheme
from all vertices at once, synchronous rounds over P × P partitions of the sketches (one
destination partition in RAM, active source entries streamed). Three designs: an edge layout
split by destination ranges so no locks are needed; **active data separation** (new entries
of a round go to a separate file, so a round reads only what changed: I/O O(2·V k log V)
instead of O(V k log V · P · I)); selective loading of destination sketches near the end.
Estimation (Alg. 4): queries sorted by vertex id and batched into an 8 MB buffer per thread;
pair queries grouped by partition pair.

**Results, with their conditions.** Xeon Platinum 8160, two NVMe (6 GB/s), 16 threads, 16
partitions by default. Graphs: soc-LiveJournal, Pokec, hollywood-2009, Twitter (Table 3).
- Sketch size and build, soc-LJ (527 MB graph) (Table 1): k = 32 sketches hold 14.1 GB
  (Basic scheme's memory ≈ sketch size), 27× the graph; the advanced in-RAM build needs
  33.1 GB at k = 32 and 63.4 GB at k = 64 (63–120× the graph). Advanced on Twitter, k = 32:
  3.4 days; single-threaded, k = 16: 23.9 h.
- Oasis build against in-RAM advanced: 13.8× less memory, 1.79× slower on average (§4.2.1).
  Partition sweep, soc-LJ, k = 32 (Fig. 20): P = 4 uses 8,638 MB and 676 s; P = 64 uses 668 MB
  and 1,236 s.
- Design effects (Fig. 9): active data separation 3.3–4.2× faster; lock-free layout
  1.76–2.97×; selective loading 9.5–12.8%.
- Estimation (Table 2, Twitter, k = 32, closeness of 15,000 vertices, **build excluded**):
  Graphene 9.2 h, Ligra+ 3.6 h, in-RAM ADS 0.014 s (147 GB), Oasis 0.024 s (1.4 GB), accuracy
  95.4%. soc-LJ end to end, build included: 754.6 s against 4.9 h exact for 10% of vertices
  (§4.3.1). Oasis is 3.5× slower than in-RAM ADS at 42× less memory.

**Limits.** Speed-ups against exact kernels leave out the build (days on Twitter). Accuracy
only on soc-LJ (Fig. 17). No seed or determinism discussion; the parallel build applies
updates within a round, but the final ADS set is fixed by ranks and distances (inference, if
ties are broken by rank).

**Takeaways for Everygraph.** For m3-09 (after 0.1), not for 0.1. (1) The size figure m3-09
uses for ADS against HyperBall now has its primary source: ADS at k = 32 is 27× the soc-LJ
graph (Table 1), so the "≈ 110 GB for Friendster" in m3-09 stays an extrapolation and should
say so. (2) The partition sweep prices m3-09's "HyperBall over budget" plan: on soc-LJ a 13×
smaller memory cost 1.8× the time (Fig. 20). (3) Active data separation is the out-of-core
form of HyperBall's "modified counters" rule: a round reads only counters that changed;
worth stating in m3-09's over-budget criterion. HyperBall stays the default.

**Safe claims and do-not-claim.** Safe: on soc-LiveJournal, ADS with k = 32 took 14.1 GB,
27× the graph (Table 1); Oasis built them in 676 s with 8.6 GB or in 1,236 s with 668 MB
(Fig. 20). Do not claim: that ADS answers are "orders of magnitude faster" without saying the
build is excluded.

**Citation leads.** Cohen, ADS and HIP (2015); Akiba–Yano, compact neighbourhood sketches
(KDD'16); DistanceSCAN.

**Decision proposed.** reject ADS as a kernel (HyperBall stays); adopt two notes for m3-09
(size source, active-only rounds).

## zheng-2015-flashgraph

```yaml
title: "FlashGraph: Processing Billion-Node Graphs on an Array of Commodity SSDs"
authors: Da Zheng, Disa Mhembere, Randal Burns, Joshua Vogelstein, Carey E. Priebe, Alexander S. Szalay
year: 2015
venue: FAST 2015
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/fast15/technical-sessions/presentation/zheng
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/flashgraph-fast15.pdf sha256:da1b7837bcd7460af27006b19dd9c17157cc30722ef1e3ffbca84dce417ffffa
code: https://github.com/flashxio/FlashX (Apache-2.0; not read in this checkpoint)
record: S2:23c2282d751ed5ef1bb55abf81a6451159a866f1 (arXiv 1408.0500)
read: full
read_parts: [the whole paper: §§ 1–7, Tables 1–2, Figs. 1–14 (bar values only where the text states them), reference list]
retrieved: 2026-11-30 (full read in checkpoint 2)
area: r1-ooc
cites: []
cited_by: [zhu-2015-gridgraph, liu-2017-graphene, chen-2025-acgraph]
```

**Problem and contract.** Semi-external graph processing: vertex state in memory, edge
lists on an SSD array, a vertex-centric programming model.

**How it works.** Built on SAFS, a user-space file system with its own scalable page cache
and an asynchronous "user-task" interface: vertex code runs on the data in the SAFS page
cache, so there is "no memory allocation and copy for asynchronous I/O" (§ 3.1). FlashGraph
merges I/O requests itself, only for the same or adjacent 4 KiB pages, which is "much more
light-weight" than relying on SAFS, the file system or the block layer (§ 3.6, § 5.5.1,
Fig. 12). It reads only the edge lists a computation needs (selective access). SAFS has
one I/O thread per SSD issuing Linux AIO (§ 3.1). The per-thread scheduler runs vertices in
id order, keeps up to about 4,000 running vertices per thread to merge requests, and
**alternates the scan direction between iterations** "so that pages accessed at the end of
the previous iteration [are] accessed at the beginning of the current iteration" (§ 3.7).
The in-memory index costs about 1.25 B per vertex (undirected) by storing degrees and one
offset per 32 lists (§ 3.5.1). PageRank is the delta-push form with at most 30 iterations;
fewer vertices are active as it converges (§ 4).

**Results, with their conditions.** 32 cores with hyper-threading, an array of SSDs giving
"around a million IOPS" (§ 5.1). Semi-external FlashGraph with a 1 GB cache keeps "up to
80%" of its in-memory version's performance; BFS and TC at least 40% (§ 5.1, Fig. 8; bar
values not in the text). "Most applications saturate CPU before saturating I/O" (§ 5.1);
triangle counting used "almost 8 CPU cores" in kernel space for its small requests
(Fig. 9). Cache size (§ 5.6, Fig. 14): with 1 GB, every application reaches at least 65% of
its performance with 32 GB; WCC and BC about 90%; PageRank gains most from a larger cache
because it runs more iterations.

Other results: 4 KiB SAFS pages beat larger pages for every application, even WCC
(§ 5.5.2, Fig. 13); random vertex order loses most of the performance of id order
(Fig. 12). Page graph (3.4 B vertices, 129 B edges, 4 GB cache): BFS 298 s with 22 GB of
memory, PageRank 2,041 s, TC 7,818 s (Table 2). Machine: 4 × Xeon E5-4620 (32 cores, HT),
512 GB, 15 OCZ Vertex 4 SSDs at about 900,000 reads/s, Linux 3.2.30, 32 threads (§ 5).

**Limits.** An SSD array, not one drive. The in-memory baseline is FlashGraph itself, not
the best in-memory code; Galois beats it on BFS and BC (direction-optimizing BFS, which
FlashGraph does not use semi-externally because it would read both edge directions,
§ 5.2). Ratios are read from bar charts. Its PageRank is a converging delta-push, not a
fixed number of dense iterations, so "PR performs the best" is not our PageRank.

**Takeaways for Everygraph.**
- The best published semi-external engine is CPU-bound with a user-space cache and
  asynchronous reads, and reaches "up to 80%" of its own in-memory version in its best
  applications (40% in the worst): our #46 goal (1.35×, i.e. 0.74) is in line, and the
  lever is CPU per byte, not bandwidth (synthesis § 1.3). P1 (exploratory) gives 1.08×
  with direct reads for our dense PageRank; the two are different kernels and machines,
  so this is a calibration, not a comparison. Where: #46.
- Alternating scan direction between iterations is FlashGraph's own technique (§ 3.7),
  the same as #46's alternating scans.
- Kernel-space CPU for I/O is a known cost (Fig. 9): it supports H1.
- The cache-size curve is smooth and flattens early: evidence for § 2's "use memory where
  the model says it helps".

**Safe claims and do-not-claim.**
- Safe: FlashGraph reports up to 80% of its in-memory performance with a 1 GB cache on an
  SSD array, and CPU saturation before I/O saturation for most applications.
- Do not claim: a ratio for PageRank alone (only "BC, WCC and PR perform the best"); any
  comparison with our numbers.

**Citation leads.** SAFS (Zheng et al., ICS'13 / SC'13); Graphyti (Louvain on FlashGraph,
earlier review); FlashR; later citers ACGraph, Blaze, CAVE.

**Decision proposed.** adopt as calibration and as support for H1/H2; no code to take.

## zhu-2015-gridgraph

```yaml
title: "GridGraph: Large-Scale Graph Processing on a Single Machine Using 2-Level Hierarchical Partitioning"
authors: Xiaowei Zhu, Wentao Han, Wenguang Chen
year: 2015
venue: USENIX ATC 2015
doi: none (USENIX)
fulltext: https://www.usenix.org/conference/atc15/technical-session/presentation/zhu
local: /home/tux/graphlab/sota-2026-11-26/papers/ooc/gridgraph-atc15.pdf sha256:45484cd1739df0b6582b2f8fe63e56262d644e88f93f5d2ac547df4bac39aec2
code: https://github.com/thu-pacman/GridGraph (licence not checked in this checkpoint)
record: S2:96f927ca20b614b3387b1187258e9a6877dbee53
read: partial
read_parts: [§ 2.1 grid format, § 3 streaming-apply and selective scheduling (text near l. 350), § 4.2–4.5 (I/O amount, page cache, scalability)]
retrieved: 2026-11-30
area: r1-ooc
cites: [roy-2013-xstream]
cited_by: [sun-2019-graphmp, yang-2024-seraph]
```

**Problem and contract.** Out-of-core processing on one machine with a 2-D grid of edge
blocks; vertex chunks of source and destination; streaming-apply updates (BSP).

**How it works.** Edges are partitioned into P×P blocks. A pass streams blocks in
column-oriented order so the destination chunk stays in memory while its sources stream.
Selective scheduling skips blocks whose source chunk has no active vertex. Memory: only a
small streaming buffer, "so that other free memory can be used by page cache to hold edge
data, which is very useful when active edge data becomes small enough to fit into memory"
(§ 3).

**Results, with their conditions.** I/O amount falls with convergence; once the active edges
fit in memory, "the page cache could buffer almost all of the edges … thus complete the
following computations very fast", more on web graphs than social graphs (§ 4.2–4.3). With
direct I/O on i2 instances, performance "scales almost linearly with disk bandwidth"
(§ 4.5). Their machines: AWS i2 and d2 instances.

**Limits.** Raw 4-byte edges; partial residency is left to the kernel; no budget control.

**Takeaways for Everygraph.**
- Block skipping is built (task skip on `main`, PR #254). Nothing new to take.
- GridGraph's partial residency is the kernel page cache, as ours is today: it gives a
  smooth byte curve, with no accounting and no control (synthesis § 2.1). The explicit form
  is GraphMP's.
- The 2-D grid is the deterministic fully external form for #114 (earlier review P7).

**Safe claims and do-not-claim.**
- Safe: GridGraph needs only streaming buffers and leaves the rest of memory to the page
  cache, which holds the active edges once they fit.
- Do not claim: an explicit cache in GridGraph; numbers comparable to ours.

**Citation leads.** X-Stream; GraphChi; Mosaic; Lumos and Grafu (future values on
GridGraph-like layouts); Seraph (fully external against GridGraph).

**Decision proposed.** monitor; the grid stays the reference for #114.
