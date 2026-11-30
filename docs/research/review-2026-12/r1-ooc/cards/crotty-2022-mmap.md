---
id: crotty-2022-mmap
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
---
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
