---
id: knespel-2023-rapidgzip
title: "Rapidgzip: Parallel Decompression and Seeking in Gzip Files Using Cache Prefetching"
authors: Maximilian Knespel, Holger Brunst
year: 2023
venue: HPDC '23
doi: 10.1145/3588195.3592992
arxiv: 2308.08955
record: openalex:W4385623118; crossref:10.1145/3588195.3592992
fulltext: https://arxiv.org/abs/2308.08955
local: /home/tux/graphlab/papers/ingest-query/2023-knespel-rapidgzip.pdf sha256:e2ba8d3f91b5b684e947562f656d38c79e3be810c9b9bc3ff42a8b1589061d45
code: https://github.com/mxmlnkn/rapidgzip @ 0c895cbe67a44436d785307a6125ef0eb6d2e3e4 (2026-11-08; MIT OR Apache-2.0, files LICENSE-MIT, LICENSE-APACHE)
read: full
read_parts: [§1–6, Tables 1–5, Figs. 1–12, README.md § "Scaling Benchmarks" (EPYC 7702, Ryzen 3900X tables)]
retrieved: 2026-11-30
area: r5-storage
cites: [kerbiriou-2019-pugz]
cited_by: []
---
**Problem and contract.** Parallel decompression of any gzip file (not only BGZF or
pugz's ASCII 9–126 files), with output in order and identical to sequential gunzip, plus
an optional seek-point index (bit offset, byte offset, last 32 KiB window). Memory: about
2 × parallelism chunks; 4 MiB compressed chunks; ~80 MiB per thread at ratio 10, worst
case 8.3 GiB per thread at ratio 1032 (§1.4).

**How it works.** Chunks of the compressed file go to a thread pool. Each worker finds a
deflate block start with a block finder (dynamic-Huffman header checks via a 14-bit LUT
and precode histogram tests, Table 1; stored-block length/NLEN check), then decodes with
an unknown window: back-references into it become 16-bit markers (two-stage decoding from
pugz, §2.2). False positives only pollute the cache and are never used (§3). The main
thread resolves the last 32 KiB of each chunk serially to get the next window; marker
replacement of the rest runs in parallel. With an index, chunks decode directly with zlib
(or ISA-L in later versions). Fixed-Huffman blocks are not searched; files that are one
huge block (`igzip -0`) do not parallelise (§4.8).

**Results, with their conditions.** 2 × EPYC 7702 (2 GHz base, 128 c, SMT on), output to
/dev/null, data in /dev/shm, rapidgzip 0.5.0 (Table 5).
- One thread: rapidgzip 0.153 GB/s, igzip 0.656, bgzip(zlib) 0.297, zstd 0.820 (Table 4,
  Silesia, ratio 3.11). GNU gzip 0.157–0.172.
- **16 cores, Silesia, gzip-compressed: 1.86 GB/s without index, 4.25 GB/s with index;
  pzstd 6.78 GB/s only on multi-frame zstd, 0.88 on single-frame** (Table 4).
- 128 cores: 5.6 GB/s Silesia, 8.7 GB/s base64, 4.9 GB/s FASTQ peak at 48 cores (§4.4–4.6).
- Component rates, one core (Table 2): marker replacement 1.25 GB/s; dynamic block finder
  43 MB/s (of compressed input searched); newline count 9.5 GB/s.
- README (rapidgzip 0.9–0.10, not peer-reviewed): Ryzen 3900X, 12 threads, Silesia ×20
  from scratch **1.9 GB/s**, with index 5.6 GB/s; base64 4.1 / 4.5 GB/s; EPYC 128 c up
  to 12 GB/s without index, 24 GB/s with index.
- Left out: reading from a real drive; any consumer of the output; checksum (CRC32) was
  not computed in the paper's version (§6 lists it as future work).

**Limits.** Authors: memory grows with ratio; one-block files and fixed-Huffman-only files
are serial; NUMA effects past one socket. Ours: edge-list text has many long
back-references (repeated source ids), so it should behave like Silesia/FASTQ (the costly
two-stage path), not like base64. C++; not usable in the core.

**Takeaways for Everygraph.**
1. The rate to plan with for a gzip edge list at 16 cores, first read, is ~1.9 GB/s of
   output (Silesia class), not the 8.7 GB/s headline. With a stored index it is 4–5 GB/s.
2. Output bytes are a pure function of the input, so parallel decode keeps D14 by
   construction; only memory (chunks in flight) must be budgeted.
3. A seek-point index could be cached next to a `.gz` input the first time it is read,
   halving the cost of re-ingest. Low priority: re-ingest from the same `.gz` is rare once
   `.eg` exists.
4. The pure-Rust port is the actionable item: see rapidgzip-core-2026.

**Safe claims and do-not-claim.** Citable, with conditions (2 × EPYC 7702, data
in /dev/shm, output to /dev/null): on Silesia at 16 cores rapidgzip decodes 1.86 GB/s
without an index and 4.25 GB/s with one; pzstd reaches 6.78 GB/s only on multi-frame zstd
(Table 4). Do not claim: the 8.7 GB/s base64 or 12–24 GB/s README peaks as rates for edge
lists, results from a real drive, or CRC-verified rates (not in the paper's version).

**Citation leads.** Rust port carded (rapidgzip-core-2026).
ISA-L igzip (software). Cites kerbiriou-2019-pugz.

**Decision proposed.** experiment — through the pure-Rust port, native builds only.
