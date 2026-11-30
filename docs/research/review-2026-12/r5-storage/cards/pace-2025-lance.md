---
id: pace-2025-lance
title: "Lance: Efficient Random Access in Columnar Storage through Adaptive Structural Encodings"
authors: Weston Pace, Chang She, Lei Xu, Will Jones, Albert Lockett, Jun Wang, Raunak Shah
year: 2025
venue: arXiv preprint (cs.DB), v1 21 April 2025; no peer-reviewed version found
arxiv: 2504.15247
record: datacite:10.48550/arXiv.2504.15247 (DataCite API, 2026-11-30; title, 7 authors and year match the card)
fulltext: https://arxiv.org/abs/2504.15247
local: /home/tux/graphlab/papers/ingest-query/2025-pace-lance.pdf sha256:cb7b4f27c12d288c870f38757cb6b0776b4bf809ce05257ab92e45b8f6f22e4c
code: https://github.com/lancedb/lance (not cloned; paper studies the lance Rust crate, file format 2.0 and 2.1)
read: full
read_parts: [§1-8 (pp. 1-12), Figs 1-18, data-type table of §6.1, scenario table of §6.2, references]
retrieved: 2026-11-30
area: r5-storage
cites: [zeng-2023-columnar, arrow-2026-format, parquet-2026-format]
cited_by: []
---
**Problem and contract.** Columnar files on NVMe (or an NVMe cache in front of S3) must
serve both full scans and random "take" of rows by index. The paper separates
*structural encoding* (how a possibly nested column becomes buffers: validity, offsets,
repetition/definition levels) from *compressive encoding*, and argues that the structural
part sets the number of IOPS per random access (§3, p. 3). Metric: IOPS per value and read
amplification; a small "search cache" (target 0.1 % of data) is read at open and kept in
RAM; only warm searches are measured (§2.3, p. 3). Read path only; files are immutable.

**How it works.**
- Arrow-style structure (§3.2, p. 4): dense leaf buffers, one validity bitmap per level,
  one offsets buffer per list level, whole-buffer compression only. Uncompressed, it has no
  read amplification, no decode cost and no search cache. But a `List<String>` with nulls
  needs 5 IOPS in 3 dependent phases per value (Fig. 4).
- Parquet-style (§3.1): pages hold rep/def levels plus values; page offset index as search
  cache; 1 IOP per value with read amplification of one page; parquet-rs keeps 20 B per
  page in RAM (§4.2.4, p. 7).
- Lance 2.1 picks per column by value width (threshold 128 B per value, §4.1, p. 5):
  *full zip* for large values (each value is preceded by a 1-4 byte control word of
  rep/def bits; variable-width values need a bit-packed "repetition index" of byte
  offsets, not cached; at most 2 IOPS; only transparent per-value compression allowed;
  nulls of fixed-width types keep full-width filler, §4.1.3-4.1.4); *mini-block* for small
  values (chunks of a power-of-two count of values, <= 4096 values, target 4-8 KiB,
  8-byte-aligned buffers, 2 B of on-disk metadata per chunk, opaque compression allowed;
  a whole chunk is decoded per access, §4.2.1-4.2.2, p. 6).
- Struct packing stores a whole struct as one column: fewer IOPS for all fields, loses
  single-field projection (§4.3, §6.4, Fig. 18).

**Results, with their conditions.** One machine: Samsung 970 EVO Plus 2 TB, i7-10700K
8C/16T; disk peak 850K 4 KiB random reads/s and 3,400 MiB/s (§5, p. 7). Random data, 10 %
nulls at top level only; takes of 256 random indices for 10 s; 1 billion rows for small
types so that coalescing is rare (§5.4, §6.1). Results are in figures without tables;
numbers below are the ones stated in text.
- parquet-rs defaults: 5,500 rows/s on small scalars; tuned (8 KiB pages, no compression,
  no dictionary, row selectors, own multi-file wrapper, best of several row-group/thread
  settings reported): 350,000 rows/s (§5, p. 7; §5.2). Compression gave 88 % of ideal;
  dictionary encoding 2 % of ideal (§6.1.1, p. 9).
- Arrow-style (via Lance 2.0, since Arrow IPC readers were too slow to test, §5.3) beats
  Parquet on simple types and loses on strings and string lists; validity buffers cost
  little on NVMe because coalescing effectively caches them (§6.1.2, Fig. 11).
- Lance 2.1 ties or beats Parquet, but is slightly slower than Lance 2.0 on simple types,
  because a mini-block chunk must be decoded whole (§6.1.3, Fig. 11-12).
- Neither format reached the disk on small values: pages are not aligned to sectors
  (2-3 sectors per I/O) and `pread64` syscall cost dominates (§6.1.4, p. 10).
- Scans: Parquet reaches about half of disk bandwidth (I/O scheduling, not compute);
  8 KiB pages scored best for scans in all but one category (0.997 there); page statistics
  inline hurt scans and size (§6.3.1, pp. 10-11). Lance scans match or beat Parquet
  (Fig. 16), measured as file reads per second.
- Left out: cold-cache random access (search cache always warm); S3 numbers beyond Fig. 1;
  write cost and write memory; compression ratios as numbers (Fig. 13 only); the Arrow IPC
  file format itself (stood in by Lance 2.0, which differs for null lists); multiple
  machines; authors are the Lance developers.

**Limits.** Authors' own system, own benchmarks, one disk. Random data (except §6.2-6.3).
Lance 2.1 was "experimental" at the time (§2). Chunk sizing is heuristic and not
sector-aligned (§4.2.1). The repetition index for full zip is not cached and could be
larger than the data with RLE (not implemented, §4.1.5).

**Takeaways for Everygraph.**
- (a) Container: §6.1.4 is direct support for `.eg`'s 4 KiB section and buffer alignment
  (eg-container § 3, eg-columns § 3.2): unaligned pages cost 2-3 sectors per random read.
  It also says per-read syscall cost dominates small reads, which matters for point
  property lookups through `pread` (positional reads only). Nothing on hashes, A/B commit
  or deterministic bytes.
- (b) Property columns as Arrow buffers: the paper's own data say Arrow-style structure is
  the best case for *fixed-width, non-nested, uncompressed* columns (no read
  amplification, no search cache, 1 IOP; §3.2, Fig. 11 Lance 2.0 beating 2.1 on scalars).
  That is exactly what eg-columns uses for numeric hot columns. The costs it names apply
  to Everygraph in two places: (1) a nullable column needs a second read for the validity
  bitmap; (2) a dictionary-encoded string column needs index -> offsets -> bytes, i.e.
  up to 3 dependent reads unless the dictionary (offsets and strings) is held in memory as
  a "search cache". Everygraph has no nested types and no compression in columns, so the
  Lance 2.1 machinery (control words, repetition index, mini-blocks) does not apply.
  Cheapest test: count reads and bytes for 10^5 random row lookups on a nullable `f64`
  column and a dictionary `utf8` column of a large `.eg`, cold and warm; if the dictionary
  path costs > 1 read per lookup warm, keep the dictionary resident (memory-budget
  accounting needed).
- (c) Static base plus segments: says nothing (files are immutable, cached under a table
  format's MVCC, §1).
- Licence: paper CC BY-NC-ND 4.0; Lance code Apache-2.0 (not checked at a commit; not
  needed, nothing is reused).

**Safe claims and do-not-claim.** Safe: "for nested and variable-width types, Arrow-style
buffers need several dependent IOPS per random value (Pace et al. 2025, §3.2, Fig. 4)";
"unaligned pages cost 2-3 disk sectors per read on NVMe in their tests (§6.1.4)";
"parquet-rs random access went from 5,500 to 350,000 rows/s with tuning (§5)". Do not
claim: that Lance beats Arrow for fixed-width columns (their figure shows the opposite);
that Arrow IPC was measured (it was not; Lance 2.0 stood in); any S3 result; any number
read off a figure as if it were in a table.

**Citation leads.** Prammer et al., "Towards Functional Decomposition of Storage
Formats", CIDR 2025 (statistics outside the data file); Rottnest (Wang et al. 2025,
indexing data lakes); Bullion (Liao et al., CIDR 2025); Duwe et al., "Five-Minute Rule for
the Cloud", CIDR 2025; Procella/Artus skip tables (PVLDB 12(12), 2019); Nimble and Vortex
(code only); Lance v2 blog (2024). Citing works not fetched: the Semantic Scholar and
arXiv APIs answered 429 during this session (see A.log.md).

**Decision proposed.** monitor. It confirms the current choice (uncompressed,
4 KiB-aligned Arrow buffers for flat columns) and names two concrete random-access costs
(validity bitmap, dictionary indirection) worth one counting experiment before m2 property
lookups are tuned. Nothing to adopt.
