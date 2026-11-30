---
id: koohiesfahani-2024-paragrapher
title: Selective Parallel Loading of Large-Scale Compressed Graphs with ParaGrapher
authors: Mohsen Koohi Esfahani, Marco D'Antonio, Syed Ibtisam Tauhidi, Thai Son Mai, Hans Vandierendonck
year: 2024
venue: arXiv preprint (v4, the version read). A short version, retitled "ParaGrapher: A Parallel and Distributed Graph Loading Library for Large-Scale Compressed Graphs" (author order Koohi Esfahani, Tauhidi, D'Antonio, Mai, Vandierendonck), is in IEEE BigData 2025, pp. 255–260; not read
doi: 10.1109/BigData66926.2025.11401782 (BigData 2025 short version, not read)
arxiv: 2404.19735
record: openalex:W4396821498; arxiv:2404.19735; crossref:10.1109/BigData66926.2025.11401782 (published short version)
fulltext: https://arxiv.org/abs/2404.19735
local: /home/tux/graphlab/papers/storage/2024-esfahani-paragrapher.pdf sha256:e54361a2780e12d12d398cb423d88a2ebe21d87605835325d2252ada21d70db2 (identical copy: papers/ingest-query/2024-koohiesfahani-paragrapher.pdf)
code: https://github.com/DIPSA-QUB/ParaGrapher (not cloned; licence not checked)
read: full
read_parts: [§1–8, Tables 1–3, Figs. 1, 4–10 (bar values only where printed in the text), Appendix A]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, chen-2023-compressgraph, koohiesfahani-2025-pgfuse]
cited_by: [koohiesfahani-2025-pgfuse, koohiesfahani-2025-potra]
---
**Problem and contract.** A C API that loads a WebGraph-compressed graph (whole or by
edge blocks) into a caller's CSR, sync or async with callbacks. Decoding is done by the Java
WebGraph library in a separate JVM, linked through shared-memory buffers (§4.4). Exact,
lossless; no validation beyond what WebGraph does. No memory budget beyond buffer count ×
buffer size (default 64 M edges per buffer, 2 × cores buffers on SSD, §5.5).

**How it works.** The load model (§3, Fig. 1): with storage bandwidth σ, compression ratio
r and decompression bandwidth d, load bandwidth b satisfies σ ≤ b ≤ min(σr, d). On slow
storage (HDD, NAS) the ratio dominates; on SSD the decoder dominates. The C side marks
buffers through a five-state protocol; Java threads decode one 64 M-edge block each. The
offsets array is stored as a separate binary file so that partitioning needs no decode (§6).

**Results, with their conditions.** Intel W-2295 (18 c / 36 t), 256 GB, PCIe 4 NVMe
measured at ~3.6 GB/s, HDD at 160 MB/s, page cache dropped (§5, §5.1, Fig. 4).
- SSD: ParaGrapher reaches at most **260 M edges/s**, while binary CSX in GAPBS reaches
  ~504 M edges/s; the decoder is the bound (§5.2, Fig. 5). HDD: up to 129 M edges/s,
  3.2× binary CSX. NAS: 179 M edges/s, 7.3× binary CSX.
- Decoded from memory on 2 × EPYC 7702 (128 c): at most 952 M edges/s = 3.8 GB/s (Fig. 7);
  only 3.8× speedup from 16 to 128 cores (Fig. 9); 12.9–60.6% of the time is the
  sequential metadata load (`loadMapped`, §5.6).
- Bits per edge (Table 1): text COO 82.9, binary CSX 32.8, WebGraph 13.2 (their datasets).
- Counted: load to memory. Left out: the one-time compression (RD 6.4 s, G5 2,480 s, §5),
  any parsing from text, CSR validation, and sorting.

**Limits.** Java decoder behind a C front end; one SSD; only web/bio/synthetic graphs (no
social graph except Twitter in Fig. 5, values not tabulated); figures give bars without
error bars. Ours: WebGraph's ratio comes from locality orders, which `.eg` does not use by
default (input order).

**Takeaways for Everygraph.**
1. The σ ≤ b ≤ min(σr, d) bound applies to opening `.eg`. Friendster `.eg` is 23.17 bits per
   entry vs 32 for a u32 CSR, so r ≈ 1.38: on a 7 GB/s NVMe a cold open can be at most
   1.38× faster than raw u32 arrays, and only if the decode of all touched lists runs at
   ≥ 9.7 GB/s of raw-equivalent output. Where: ADR 0004 trigger notes. Test: cold-cache
   full scan of Friendster `.eg` vs raw CSR at 1 and 16 threads, bytes read and seconds.
2. Store the per-node offsets so that a partition plan needs no decode (§6). `.eg` already
   has Elias–Fano offsets; no action.
3. An asynchronous block-callback load API is the shape that out-of-core kernels need;
   our batched decode already gives it.
Determinism, wasm, pure Rust: not affected (we would copy no code).

**Safe claims and do-not-claim.** Citable, with conditions (W-2295, 18
cores, PCIe 4 NVMe at about 3.6 GB/s, page cache dropped): ParaGrapher loads at most 260 M
edges/s on SSD against about 504 M for binary CSX in GAPBS, so the decoder is the bound
(§5.2, Fig. 5); load bandwidth b satisfies σ ≤ b ≤ min(σr, d) (§3). Cite the arXiv v4 for
these numbers. Do not claim: that the BigData 2025 short version contains them (not read),
or that WebGraph's 13.2 bits per edge (Table 1) holds for input-order social graphs.

**Citation leads.** IEEE BigData 2025 version
(10.1109/BigData66926.2025.11401782). "MS-BioGraphs" dataset announcement, IISWC 2023
(10.1109/IISWC59245.2023.00029). Gera, Kim, "Traversing Large Compressed Graphs on GPUs",
IPDPS 2023 (10.1109/IPDPS54959.2023.00013). LaganLighter (queue).

**Decision proposed.** monitor — the model confirms our trade-off; no technique to adopt.
