---
id: zeng-2023-columnar
title: An Empirical Evaluation of Columnar Storage Formats
authors: Xinyu Zeng, Yulong Hui, Jiahong Shen, Andrew Pavlo, Wes McKinney, Huanchen Zhang
year: 2023
venue: Proceedings of the VLDB Endowment 17(2), 148-161 (issue dated October 2023; often cited as PVLDB 2024)
doi: 10.14778/3626292.3626298
arxiv: 2304.05028 (v3, extended version, the copy read)
record: crossref:10.14778/3626292.3626298
fulltext: https://arxiv.org/abs/2304.05028
local: /home/tux/graphlab/papers/ingest-query/2024-zeng-columnar-eval.pdf sha256:31b5cd00e5f31b37ef85419b942088ece96c32444ec0671d645bb88c43868006
code: none read (benchmark generator described in § 4; not cloned)
read: full
read_parts: [§1-7 of the arXiv extended version, Tables 1-4, 6-7, Figs 1, 5-19; page numbers below are those of the arXiv v3 PDF]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [pace-2025-lance, zeng-2025-f3]
---
**Problem and contract.** A study of Parquet and ORC internals (layout, encodings, block
compression, zone maps and Bloom filters, nested model, metadata) under data generated
from real-column statistics. It asks which design choices still pay on NVMe, S3 and GPUs.
Arrow is excluded on purpose: "Arrow is not meant for long-term disk storage" (§2, p. 2).
Read path only; no updates, no crash safety, no integrity checks are studied.

**How it works.** A generator draws columns from five parameters (NDV ratio, null ratio,
value range, sortedness, Zipf skew) fitted to Public BI, ClickHouse samples, UCI-ML, Yelp,
LOG, Geonames, IMDb (§4.1-4.3, Fig. 5, Table 4). Default table: 20 columns x 1M rows
(§5.2). Parquet and ORC are written by Arrow C++ 9.0 with default settings (Parquet: 1M-row
row groups, 1 MB dictionary limit; ORC: 64 MB stripes; Snappy on for both), page index
tests use parquet-rs v32 (§5.1, p. 7). AWS i3.2xlarge, 8 vCPU, NVMe; mean of three runs.
Scans decode into a fixed buffer, not into Arrow, to avoid favouring Parquet (§5.2).

**Results, with their conditions.**
- Dictionary encoding pays on most real columns: >80 % of integer and 60 % of string
  columns have NDV ratio < 0.01; 60 % of float columns < 0.1 (Fig. 5a, p. 6).
- Simple encodings decode faster: ORC's four-way integer encoder has 3x the branch
  mispredictions and 4x the subsequences of Parquet (Tables 6-7, p. 8). For floats, ORC's
  raw values decode faster than Parquet's dictionary codes, and the larger size costs less
  than the decode on NVMe (§5.3.2, Fig. 8a, p. 8).
- Block compression (Snappy/zstd) costs up to 4.2x in scan time and only helps on slow
  tiers (st1); on NVMe I/O time is negligible against compute (§5.4, Figs 8 and 10,
  pp. 8-9). Single thread, one 34 MB / 25 MB file, warm or cold not stated for Fig. 10.
- Metadata: Thrift/Protobuf footers decode sequentially, so projecting 10 of N columns
  costs time linear in N (Fig. 11, §5.5, p. 10).
- On S3, reading a Parquet file needs several round trips (footer length, footer, chunks)
  (§5.4, p. 9); ORC needs ~4x more GETs than Parquet in a top-k fetch because its zone
  maps are scattered per stripe (Fig. 17b, §5.8.2, p. 12).
- GPUs: aggressive compression pays because PCIe I/O dominates (Fig. 19, §5.9, p. 13).
- What it left out: Arrow IPC and newer formats; random access to single rows from disk
  (only selection scans and a vector-search fetch); write cost; multi-threaded CPU scans
  except the GPU section; integrity and durability.

**Limits.** Synthetic columns from fitted parameters, not the real files (they say real
Parquet files "mostly corroborate" Fig. 5, no numbers). One library per format, at 2022
versions; results mix format and implementation. Tabular data only; nothing on graphs or
on columns aligned with an adjacency.

**Takeaways for Everygraph.**
- (a) Container: Lesson 4 (centralized metadata with random access, p. 13) and the S3
  round-trip count support the `.eg` TOC as a fixed-width, name-sorted table found from a
  fixed header (eg-container § 2, § 4): no sequential decode of a schema, one read per
  level. Over HTTP range the open path is still three dependent reads (header, TOC,
  section). Cheapest test: count range requests to open one column of a remote `.eg`.
  The paper says nothing on hashes, A/B commits or deterministic bytes.
- (b) Property columns: the block-compression and raw-float results support storing
  uncompressed Arrow buffers on NVMe (eg-columns § 3.2) for scan speed; they say nothing
  for slow disks or HTTP, where the same paper shows compression helps. Dictionary
  encoding of low-NDV numeric columns (Parquet style) would shrink files; Everygraph
  dictionary-encodes strings only. Risk: a dictionary on numeric columns adds a decode
  step and a second read for random access (see pace-2025-lance §6.1.1).
- (c) Static base plus segments: says nothing (it notes lakehouse layers add a metadata
  layer over immutable files, §2, p. 2).

**Safe claims and do-not-claim.** Safe: "on NVMe, general block compression on top of
lightweight encodings slowed Parquet/ORC scans (up to 4.2x) in the authors' setup
(Zeng et al. 2023, Figs 8, 10)"; "most real columns have low NDV ratios (Fig. 5a)".
Do not claim: that block compression is never useful (it helps on st1, S3 and GPUs in the
same paper); that the results apply to Arrow IPC or to graph property data (not tested);
that the study covers random point access from disk.

**Citation leads.** CodecDB (Jiang et al., SIGMOD 2021) for encoding selection; Liu et al.
"A deep dive into common open formats for analytical DBMSs" (PVLDB 16(11), 2023), a
parallel study; BtrBlocks (SIGMOD 2023); Albis (ATC 2018, NVMe file format); Procella's
Artus format (O(1) seek in nested data).

**Decision proposed.** monitor. It is supporting evidence for uncompressed fixed-width
Arrow buffers on local NVMe and for a random-access TOC; it does not test anything that
would change an Everygraph decision directly.
