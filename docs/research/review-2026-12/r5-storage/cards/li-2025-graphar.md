---
id: li-2025-graphar
title: "GraphAr: An Efficient Storage Scheme for Graph Data in Data Lakes"
authors: Xue Li, Weibin Zeng, Zhibin Wang, Diwen Zhu, Jingbo Xu, Wenyuan Yu, Jingren Zhou
year: 2024
venue: PVLDB 18(3):530–543 (issue of November 2024; arXiv v4 read)
doi: 10.14778/3712221.3712223
arxiv: 2312.09577
record: openalex:W4409218696; crossref:10.14778/3712221.3712223
fulltext: https://arxiv.org/abs/2312.09577
local: /home/tux/graphlab/papers/ingest-query/2025-li-graphar.pdf sha256:3246d5b15873760280835ede546a6983a9b3537234fd38ffd1998cef60365fa8
code: https://github.com/apache/incubator-graphar @ 66d644764cd315ca81d80e3a2680340b2b2c59d9, 2026-11-26 (Apache-2.0)
read: partial
read_parts: [abstract, § 1, § 3 (layout), § 4 (PAC, delta encoding, BMI decoding), § 6 storage efficiency and neighbour retrieval text, Tables 2–3; earlier full read by reader C of sota-ingest-query.md; docs/specification/format.md lines 80-145 and 230-260; rust/Cargo.toml]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** Store labelled property graphs in a data lake as Parquet (or
ORC, CSV) files plus YAML metadata, so that tools that read Parquet can read the graph, and
so that neighbour retrieval and label filtering are fast without a graph database.

**How it works.** Vertices get dense internal ids; vertex tables are cut into chunks of a
fixed number of rows. An edge type is a logical table of `(src, dst, properties)` sorted
by source ("ordered_by_source", CSR-like) or by destination, cut into edge chunks aligned
with vertex chunks, plus an **offset table** per vertex chunk (format spec, lines 83-145).
Both `src` and `dst` columns are kept. Neighbour ids use Parquet's DELTA_BINARY_PACKED
encoding, decoded with a BMI/SIMD routine (§ 4.3–4.4). Labels are boolean columns with RLE,
filtered by intervals (§ 5). Page-aligned collections (PAC) fetch only the vertex-table
pages that hold neighbours (§ 4.2).

**Results, with their conditions.**
- The headline "average speed-up of 4452× for neighbour retrieval" is against "plain": an
  unsorted edge table with no offsets, scanned whole for each query. Against "plain +
  offset" it is 3.05×; against "delta + offset" 1.23×. Offsets alone account for 1993×
  (§ 6, "Performance of neighbor retrieval"). The fair gain over a sorted CSR in Parquet
  is the last two numbers.
- Storage: delta encoding takes "29.2% of the storage needed by plain + offset" on average
  over their datasets (§ 6, "Storage efficiency"). The baseline stores `int64` `src` and
  `dst` with PLAIN encoding, so it is about 128 bits per edge before offsets; the dataset set
  mixes web graphs with strong id locality (uk-2002, uk-2005, arabic, indochina, webbase)
  and social graphs (Table 1). No per-graph size is in the text read.
- Table 2 (SF100, one edge type): neighbour retrieval 0.053 s on tmpfs, 0.106 s on ESSD,
  2.145 s on OSS, against 6.4–189 s for "plain".
- The paper evaluates neighbour retrieval, label filtering and LDBC SNB queries; it does not
  evaluate whole-graph iterative analytics, and the earlier reading notes the authors do not
  position it as the store for them.

**Our own size count of the same encoding** (sizes only, input id order, lab CSRs; script
`/home/tux/graphlab/scratch/r5-storage-work/parquet_count.py`; DELTA_BINARY_PACKED with
blocks of 128 and miniblocks of 32 on the target column, page headers ignored): lj 21.62
bits per entry, web-google 20.49, roadnet-ca 16.06, plus 0.9–1.3 bits for the sorted
`src` column and 0.3–0.9 for the offsets. Codec 0 (index included): lj 17.99, web-google
21.92, roadnet-ca 15.57. A list boundary is a large negative delta, and with a mean degree
of 3–17 almost every miniblock of 32 holds one, so the bit width follows log2(n) unless
the ids are local (roadnet).

**Limits.** Page-granular access: one list costs at least one page decode. `int64` ids
(the Arrow read gives `int64`, so feeding our `u32` kernels is a narrowing copy). The Rust
crate is still a `cxx` binding to the C++ library (`rust/Cargo.toml`, version 0.1.0);
the last release is 0.13.0 (2025-08-29); the project is still in the Apache incubator.

**Takeaways for Everygraph.**
- GraphAr is an interchange format: import and export (m6-05), not a store to run kernels
  on. Running on it means a Parquet decode per page, then a narrowing copy to `u32`.
- Its size advantage over codec 0 is nil on our graphs (count above). Its random access is
  coarser.
- An exporter needs YAML and the pure-Rust `parquet` crate, not the C++ binding. Test: write
  lj as GraphAr, read it back with the C++ library's examples (licence Apache-2.0).

**Safe claims and do-not-claim.** Citable, with conditions: the 4452× neighbour-retrieval
speed-up is against an unsorted table with no offsets; against "plain + offset" it is
3.05× and against "delta + offset" 1.23× (§6). Delta encoding takes 29.2% of the storage of
plain + offset on their datasets (§6). Cite the PVLDB version (18(3), 2024); numbers were
read in arXiv v4. Do not claim: the 4452× as a gain over a sorted CSR, or that GraphAr is
smaller than `.eg` (our own count says it is not on lj, web-google, roadnet-ca).

**Citation leads.** Apache GraphAr format spec (incubator) and its Rust
work; "An empirical evaluation of columnar storage formats" (queue, bundle I).

**Decision proposed.** defer (export in m6-05 when a user asks); reject as an execution
format.
