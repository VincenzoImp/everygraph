# r5-storage: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## afroozeh-2023-fastlanes

```yaml
title: "The FastLanes Compression Layout: Decoding > 100 Billion Integers per Second with Scalar Code"
authors: Azim Afroozeh, Peter Boncz
year: 2023
venue: PVLDB 16(9), 2132–2144
doi: 10.14778/3598581.3598587
record: crossref:10.14778/3598581.3598587
fulltext: https://www.vldb.org/pvldb/vol16/p2132-afroozeh.pdf (local copy below)
local: /home/tux/graphlab/papers/ingest-query/2023-afroozeh-fastlanes.pdf sha256:d0d54a946303eca46f10b8e596af04669c2f358567d2bb2cf5f86366dd936910
code: https://github.com/cwida/FastLanes @ 916286313e0c0a43ee6f990a098b1727b36e1a76 (MIT; not cloned); Rust port https://github.com/spiraldb/fastlanes @ 19f8696350d87043ce1ce9d22504e25080b2976f (Apache-2.0; crate `fastlanes` 0.8.3, used by Vortex)
read: full
read_parts: [§1–5, Listings 1–2, Figs. 1–16, Tables 1–3]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2015-simdbp128, plaisance-2015-maskedvbyte, parquet-2026-format]
cited_by: [afroozeh-2025-fastlanesfile, vortex-2026]
```

**Problem and contract.** A data layout for lightweight integer encodings (bit-packing,
FOR, DELTA, DICT, RLE) whose decoders are data-parallel on any SIMD width and fast even as
plain scalar code. Lossless; values are decoded a vector of 1,024 at a time; the layout
may permute values inside a vector. No file format here (that is the 2025 paper,
`afroozeh-2025-fastlanesfile`).

**How it works.** (1) Interleaved bit-packing for a virtual 1024-bit register: values of
width W are spread round-robin over 1024/T lanes of T bits (Fig. 1); 116 generated
unpack kernels, one per (W, T) (§2.1, Listing 2). The instruction set is load, store,
shift-with-mask, and/or/xor, add, set (Listing 1); a scalar path on `u64` emulates the
lanes. (2) The "transposed" layout for DELTA: a 1024-value vector is cut into register
rows so every lane holds an independent delta chain; one base per lane (Fig. 4). (3) The
Unified Transposed Layout: eight 8×16 tiles in the order 0,4,2,6,1,5,3,7 give full lane
use for T = 8, 16, 32 and 64 at once, so all columns of a table share one permutation
(§2.3, Fig. 6, with a proof that the order is unique). (4) FastLanes-RLE maps RLE to a
dictionary of run values plus a 1-bit DELTA index vector (Fig. 7). Bases cost 1 bit per
value, or about 0.21 bit when delta-coded per row group (§4, 7 → 7.21 bits for T = 64).

**Results, with their conditions.** Micro-benchmarks decode one vector 30 M times, data in
L1, turbo off, cycles per value; six CPUs (Ice Lake, Zen 3, Zen 4, M1, Graviton 2 and 3;
Table 2), clang (§3). Bit-unpacking reaches 70 values per cycle for T = 8, W = 1 (Fig. 8).
The `u64` scalar path is up to 8× faster than naive scalar for 8-bit lanes (Fig. 9).
Clang auto-vectorizes the scalar code to the speed of explicit intrinsics (Fig. 8, point
2). DELTA on the transposed layout is 3–40× faster than D4, DM, four-cursor and horizontal
SIMD (Fig. 15). FastLanes-RLE wins until runs exceed about 333 (Fig. 16). End to end:
`SUM(col)` over 10 GB of `u32` in RAM, Tectorwise, Ice Lake, up to 8 threads: up to 7×
faster than an uncompressed scan; the break-even falls from 4× compression (scalar) to
about 25% (Fig. 12). Left out: compression speed, real data (uniform random values for
Fig. 12), patching/exceptions (deferred), random access cost.

**Limits.** Authors: no exception scheme yet; cascades left to future work. Ours: the
1,024-value vector is the unit; a list shorter than that shares a vector with others, so
per-list access needs the vector's bases and a partial decode. The value permutation is
harmless in a relational scan but not for adjacency lists, where order inside a list is
the data. Uniform data only in the end-to-end test.

**Takeaways for Everygraph.**
- (a) Container: says nothing. One indirect point: the scalar code path auto-vectorizes,
  so a pure-Rust decoder needs no `unsafe` intrinsics and runs on wasm32 (the Rust crate
  `fastlanes` exists, Apache-2.0). That fits the core's rules better than hand-written
  SSSE3/NEON/simd128 decoders.
- (b) Property columns: per-pair or per-event `u32`/`i64` times and integer weights are
  the case FastLanes FOR/DELTA fits: long arrays aligned with the adjacency, read in
  order by kernels. The permutation inside a vector breaks alignment with entry offsets
  unless the column is decoded back to entry order, which the transposed layout makes
  free only for scans of whole vectors. Where: a future column codec (TOC codec field,
  `eg-container.md` § 5). Cheapest test: bytes and decode time of the orkut time or
  weight column with `fastlanes` FOR+bitpack vs raw `u32`, in one process.
- Adjacency (outside this bundle, for the codec readers): gap lists in 1,024-value
  interleaved vectors would cross list boundaries; the existing node-aligned Stream
  VByte records keep lists whole. Not a reason to change codec 0.
- (c) Static base plus segments: says nothing.

**Safe claims and do-not-claim.** Safe: "an interleaved 1024-bit layout lets scalar code,
auto-vectorized by clang, decode bit-packed integers as fast as explicit intrinsics on
x86 and ARM (Afroozeh and Boncz 2023, Fig. 8)". Do not claim: "100 billion integers per
second" for real columns (L1-resident micro-benchmark, 1-bit width, one core); that it
is faster than Stream VByte on graph lists (not compared); that rustc auto-vectorizes it
equally (only clang++ was tested).

**Citation leads.** Follow-ups: the FastLanes file format (carded), GPU FastLanes
(DaMoN 2024, 10.1145/3662010.3663450), ALP (10.1145/3626717), G-ALP; "Can Delta Compete
with Frame-of-Reference?" (VLDB workshops 2024). References: Lemire and Boytsov
(SIMD-BP128), Damme et al. (lightweight integer compression survey), Polychroniou and Ross.

**Decision proposed.** monitor — no change to codec 0 or to raw Arrow columns for 0.1.
If a column codec is added later, prefer the pure-Rust `fastlanes` crate over writing
SIMD intrinsics.

## afroozeh-2025-fastlanesfile

```yaml
title: "The FastLanes File Format"
authors: Azim Afroozeh, Peter Boncz
year: 2025
venue: PVLDB 18(11), 4629–4643
doi: 10.14778/3749646.3749718
record: crossref:10.14778/3749646.3749718
fulltext: https://www.vldb.org/pvldb/vol18/p4629-afroozeh.pdf
local: /home/tux/graphlab/papers/r5-storage/2025-afroozeh-fastlanesfile.pdf sha256:06747c0181f459b6c0234dbaf61237aadf4d05410d2a104409158c6f74a28dc2
code: https://github.com/cwida/FastLanes @ 916286313e0c0a43ee6f990a098b1727b36e1a76 (MIT; not cloned)
read: partial
read_parts: [abstract, §1, §2 (operators, expression pool, sampling; read quickly), §3 file format in full (Figs. 3–7), §4 evaluation in full (Tables 3–7), §5 related work skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [kuschewski-2023-btrblocks, afroozeh-2023-fastlanes, parquet-2026-format, nimble-2026]
cited_by: []
```

**Problem and contract.** An open columnar file format built only on lightweight,
data-parallel encodings (no Zstd/Snappy), with cascades written as "encoding expressions"
and multi-column compression (equality, one-to-one map between correlated columns).
Decoding is a vector (1,024 values) at a time; the API can return compressed vectors
(FOR, DICT) for compressed execution. Immutable files.

**How it works.** A table is cut into row groups of a fixed number of rows, a multiple of
1,024 (default 64 × 1,024; §3). Each row group has one column chunk per column; a chunk is
a set of **segments**, each holding one kind of encoded data (bit-packed codes, bases,
bit widths, dictionary bytes, offsets) plus an **entry-point array** with the offset of
each vector's data, so any vector can be decoded alone (§3, Figs. 5–7). The footer is a
FlatBuffer with row-group, column and segment descriptors (offset, size, expression, min
and max). The authors propose storing the footer apart from the data, in another file or
object (§3, "File Format Overview"). Encoding choice: rules first (constant, equal,
one-to-one columns), then trying a fixed expression pool (Table 2) on three sample
vectors, first, last and middle (Fig. 2: > 99% of the best ratio). The sample positions
are fixed, so the choice is a function of the data.

**Results, with their conditions.** One i4i.4xlarge (Ice Lake, 16 vCPU, 128 GiB); thread
count not stated (§4). Data: 36 Public BI tables, 64 K rows each (32 K for three), and
TPC-H (64 K rows per table). Size relative to FastLanes (Table 3): Public BI, Parquet+Snappy
+41%, Parquet+Zstd +2%, BtrBlocks +18%, DuckDB +66%; TPC-H, Parquet+Zstd 15.3% *smaller*
than FastLanes. Decode throughput (Table 4, row groups per second): on average 43× faster
than Parquet+Snappy, 44× than Parquet+Zstd, 7× than BtrBlocks, 29× than DuckDB. First-row
access (Table 5): 0.14 ms, 315× faster than Parquet+Snappy, 800× than BtrBlocks, 5× than
DuckDB — but Parquet is measured through a DuckDB `LIMIT 1` query and BtrBlocks by decoding
a whole block (§4, "Random access"), so this compares systems, not formats. AVX-512
cuts FastLanes decode time 42% vs SSE; Parquet and BtrBlocks gain nothing (Table 6).
Left out: encoding speed ("extremely basic", Table 4), files larger than 64 K rows, I/O,
cold cache, and any integrity check.

**Limits.** Authors: v0.1 encoder is slow; pool tuned on Public BI, weaker on TPC-H.
Ours: tiny samples per table make the throughput ratios fragile; no checksum anywhere in
the format; no alignment rule for segments (byte offsets in the footer, Fig. 7); C++.

**Takeaways for Everygraph.**
- (a) Container: per-vector entry points inside a segment are the same idea as `.eg`'s
  block directories (Elias–Fano byte offsets in the adjacency index): a fixed decode unit
  with an offset array. It has no integrity, no alignment and no commit protocol, so
  nothing to adopt for the container. Its footer-apart proposal is the opposite of
  `.eg`'s one-file rule (ADR 0007, 0027); the two-read open of `.eg` already gives the
  metadata-first access it wants.
- (b) Property columns: per-vector decode with entry points is how a compressed column
  could keep random access by row (a pair or event offset) at the cost of one vector
  (1,024 values) decoded. Fixed sample positions show that sampling-based selection can
  be deterministic, which D14 byte identity needs. Where: a future column codec, after
  0.1. Cheapest test: as in `afroozeh-2023-fastlanes`.
- Multi-column compression (equality, one-to-one) is relevant to `.eg` only where two
  columns are copies (e.g. a per-pair aggregate equal to a per-event value when every pair
  has one event); ADR 0028 already avoids that by storing per-event columns only when an
  `.events` section exists.
- (c) Static base plus segments: says nothing.

**Safe claims and do-not-claim.** Safe: "a lightweight-only format can match Parquet+Zstd
size on Public BI (+2% for Parquet+Zstd, Table 3) while decoding much faster (Table 4)".
Do not claim: that it beats Zstd in size generally (TPC-H: −15.3%); the 800× random-access
figure as a format property; any multi-threaded or I/O-bound result.

**Citation leads.** Related work names Bullion (CIDR 2024), Nimble, LanceDB, Albis,
Artus/Capacitor; surveys [3, 49, 67, 102]; "Data formats in analytical DBMSs" (VLDBJ
2025). ALP for floats. GPU decoding (G-ALP, GPU FastLanes).

**Decision proposed.** monitor — nothing for the 0.1 container; keep as the reference
design for a seekable compressed column codec if one is ever added.

## ahmed-2022-graphtango

```yaml
title: "GraphTango: A Hybrid Representation Format for Efficient Streaming Graph Updates and Analysis"
authors: Alif Ahmed, Farzana Ahmed Siddique, Kevin Skadron
year: 2022 (arXiv v1); journal version 2024
venue: arXiv cs.DS (v1, 2022-12-22); International Journal of Parallel Programming 52(3):147-170, 2024
doi: 10.1007/s10766-024-00768-x
arxiv: 2212.11935
record: crossref:10.1007/s10766-024-00768-x (also s2:d6efc905ae22595515ddb070b96424ba21c33e49)
fulltext: https://arxiv.org/abs/2212.11935v1
local: /home/tux/graphlab/papers/r9-dynamic/2022-islam-graphtango.pdf sha256:7c3e12371788bcfd584bdeb47d90976f5d4ed8a9b61ee594c9b725e5b39d66ae (file name says "islam"; the first author is Ahmed)
code: none read (paper says "will be made available on GitHub", p. 2)
read: full
read_parts: [arXiv v1 pp. 1-10: §§I-VII, Figs. 1-8, Tables I-IV]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** An in-memory, mutable graph store for "streaming" graphs: batches
of edge inserts and deletes (1 M edges each) alternate with analytics (BFS, PR, SSSP, CC) in
SAGA-Bench (§VI-A). Inserts check for duplicates first (footnote 1, p. 1). There is no
persistence, no file format, no compression, and no concurrent read during an update batch.
Vertex ids and edge properties are 64-bit (§VI-A B).

**How it works.** One cache-line-sized `edgeMeta` record per vertex (Fig. 2). Three vertex
types by degree: Type1 (deg <= TH0 = 7 unweighted, 3 weighted) stores the edges inside the
record; Type2 (TH0 < deg <= TH1 = 32) is a growable array with linear search; Type3
(deg > TH1) keeps the array plus an open-addressing hash table (load <= 0.5) that maps dst to
the array slot (§III, Fig. 2). Deletion swaps the last edge into the hole, so each list stays
dense and unsorted (§IV-B). The hash table probes inside one cache line before it moves to
another line (Fig. 3, §V-A). A per-thread power-of-two free-list pool backs all arrays
(§V-B, Fig. 4). Vertices are partitioned to fixed threads ("chunked", §V-C).

**Results, with their conditions.** Ryzen 3900X, 12 cores, 32 GB, SMT and turbo off;
graphs Orkut, LiveJournal, Wiki-topcats, Wiki-talk (5 M to 117 M edges, Table II), edges
shuffled, batches of 1 M, geometric mean of per-batch throughput (§VI-A). Against four
SAGA-Bench formats (all adjacency lists or hash tables, none compressed, none CSR):
4.5x insert, 3.2x delete, 1.1x analytics throughput on average (abstract, Figs. 5-6).
Memory per edge (Table III, p. 8): GraphTango 33.6-34.6 B/edge on the three larger graphs
and 116.9 B/edge on Wiki-talk; a plain shared adjacency list needs 8.8-23.3 B/edge.
So the hybrid costs 3.9x the memory of the simplest list on average (§VI-C). Left out: no
static CSR baseline, no compressed baseline, graphs of at most 117 M edges, no
persistence or crash cost, no point-query latency.

**Limits.** Authors: load imbalance of fixed vertex partitions (§V-C); Type1 slots waste
memory on very sparse graphs (Wiki-talk). Ours: the store is a heap of pointers; nothing
in it maps to an immutable, positional-read file. The memory cost (>= 33 B/edge with 8-byte
ids) is 15x or more above the `.eg` base (about 2-3 B/entry, 16-23 bits with index).

**Takeaways for Everygraph.**
(a) Single-file container, aligned sections, hashes, A/B commit, deterministic bytes: says
nothing. (b) Property columns: says nothing beyond a `[prop]` slot next to `dst` in each
edge (Fig. 2), a row layout. (c) Static compressed base plus segments: says nothing about
runs or compaction; it is a pure in-place mutable structure. The one transferable idea is
for an in-memory write buffer (the "memtable" of a future m9-04 segment writer): degree-
adaptive containers, with small lists inline in a fixed per-vertex record and hash
indexes only for hubs. LSMGraph's MemGraph (yu-2024-lsmgraph) makes the same split.
Where: m9-04, the buffer that becomes a segment on flush. Cost: a dedup hash per hub; the
buffer is transient and its iteration order must not leak into results (unsorted lists;
D14). Cheapest test: none needed now; m9-04 is not started.

**Safe claims and do-not-claim.** Safe: "a degree-adaptive in-memory format (inline,
array, array plus hash) beat four SAGA-Bench formats on update throughput at 3.9x the
memory of a plain adjacency list (Table III)". Do not claim: anything about CSR, compressed
graphs, disk or file formats, or graphs above 117 M edges. Do not cite the 1.1x analytics
gain as a gain over static stores; no static store was measured.

**Citation leads.** SAGA-Bench (Basak et al., ISPASS 2020) for the definition of short- and
heavy-tailed batches; DZiG (EuroSys 2021) and RisGraph (SIGMOD 2021) integrations
(Fig. 8); GraphTinker (IPDPS 2019); the IJPP 2024 version (not read; may differ from v1).

**Decision proposed.** reject for the format (in-memory only, no file, high memory per
edge); monitor its degree-adaptive split as one input to the m9-04 write buffer design.

## apostolico-2009-bfscompression

```yaml
title: Graph Compression by BFS
authors: Alberto Apostolico, Guido Drovandi
year: 2009
venue: Algorithms 2(3), pp. 1031–1044
doi: 10.3390/a2031031
record: crossref:10.3390/a2031031
fulltext: https://www.mdpi.com/1999-4893/2/3/1031/pdf (open access, CC BY 3.0)
local: /home/tux/graphlab/papers/r5-storage/2009-apostolico-bfs.pdf sha256:6e4641ca7a1ba5246fcc65050b5f8bbfcd513b96340c2e940279f263dc9c0c3f
code: none read (C implementation mentioned in §5)
read: full
read_parts: [§1–6, Tables 1–10, Fig. 1–5]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: [versari-2021-zuckerli]
```

**Problem and contract.** Compress web-like graphs without URL order, with fast retrieval of one
adjacency list and a fast edge test. Lossless; vertex ids are relabeled.

**How it works.** Phase 1: a BFS assigns consecutive ids to each node's unvisited neighbours and
stores only their count k_i (the "traversal list"); the BFS-tree edges (≈|V|−1) become implicit
(§3). Phase 2: nodes are coded in chunks of l ("compression level"). Each entry is a gap
against the previous entry in the list (α, φ types) or against the same position in the
previous list (β, χ types); runs of identical rows, degree gaps, runs of equal entries and
"boxes" of identical rows are run-length coded; types and flags by Huffman, numbers by a new
π_k code (§3–4). An edge test uses the BFS-tree range to answer without decoding when j ≥ a
(Fig. 4).

**Results, with their conditions.** LAW web graphs (cnr-2000 … arabic-2005); Core 2 Duo T7300
2 GHz, 2 GB; C (gcc 4.3) vs BV in Java 1.6, GC off (§5).
- Size (Table 8), bits/link, offsets not counted: l = 10^4: 1.00–2.71; l = 8: 1.57–3.48;
  l = 4: 2.09–4.20. BV R=3: 2.03–4.83; BV R=∞: 1.46–4.05.
- Random list (Table 9): l = 8 1.40–3.16 µs, l = 4 0.95–2.11 µs; BV R=3 1.66–2.80 µs.
- Edge test (Table 10): 0.59–1.81 µs, < 60 % of list time.
Counted: data bits only; offsets stored at 64 bits/node in the code but excluded from sizes.
Left out: social graphs, parallel decode, memory of the BFS at build time.

**Limits.** The authors: offset cost argued theoretically only. Ours: the method needs its own
BFS relabeling, so it cannot run on input order; on a 2009 laptop the timings are not
comparable to today; random access needs decoding up to l lists. Zuckerli later found it
worse than BV on hw-2009, tw-2010 and uk-2007 and crashing on eu-2015 (versari-2021-zuckerli,
Table 7).

**Takeaways for Everygraph.**
- Codec 0, hub handling: none.
- Compact tier: a chunked context coder with "gap against the previous row's same position"
  is an idea for ordered graphs; Zuckerli dominates it on size. Not a census candidate.
- Orders: BFS order is a cheap locality order; m1-09 already covers stronger ones.

**Safe claims and do-not-claim.** Safe: "BFS-order compression reached 1.0–2.7 bits/link on
LAW web graphs at l = 10^4, excluding offsets (Apostolico–Drovandi 2009, Table 8)". Do not
claim: results on social graphs or a size including offsets.

**Citation leads.** Chierichetti et al. KDD 2009 (social network compression); Asano et al.
COCOON 2008; Buehrer–Chellapilla WSDM 2008; Claude–Navarro Re-Pair (already queued by E).

**Decision proposed.** reject (superseded by Zuckerli and BV on size; needs its own relabeling).

## arai-2016-rabbitorder

```yaml
title: "Rabbit Order: Just-in-Time Parallel Reordering for Fast Graph Analysis"
authors: Junya Arai, Hiroaki Shiokawa, Takeshi Yamamuro, Makoto Onizuka, Sotetsu Iwamura
year: 2016
venue: IEEE IPDPS 2016, pp. 22–31
doi: 10.1109/IPDPS.2016.110
record: crossref:10.1109/ipdps.2016.110
fulltext: author copy (IEEE personal-use notice on p. 1), local file below
local: /home/tux/graphlab/papers/storage/2016-arai-rabbitorder.pdf sha256:87e20c22e6c816f79a1763428c9f246ac9ac9ae6ff44d49fbb9941f2ecc04313
code: https://github.com/araij/rabbit_order @ f93776e9c1e1d4a8962ee56bc7ff0091e6fe12dd (NTT "Software License Agreement for Evaluation", proprietary: read only, no reuse); clone /home/tux/graphlab/scratch/competitors/rabbit_order
read: full
read_parts: [§I–VI, Algorithms 1–4, Tables I–IV, Figs. 6–12, README.md, license.txt, rabbit_order.hpp (OpenMP and CAS sites)]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2011-llp, lim-2014-slashburn]
cited_by: [balaji-2018-reordering, faldu-2019-dbg, koohiesfahani-2021-localityanalysis, drescher-2023-boba, mehrotra-2024-graphbenchsok, zhang-2025-frontorder, chen-2026-rebo]
```

**Problem and contract.** A vertex permutation that cuts cache misses of SpMV-like kernels
(PageRank first), computed fast enough that reorder time plus analysis time beats analysis
on the unreordered graph ("just in time", §I, Problem 1 in §II-B). Results of the analysis
do not change; the permutation itself is not fixed (see Limits).

**How it works.** Two steps (Algorithm 2). (1) Community detection by incremental
aggregation (Shiokawa et al. AAAI 2013): visit vertices in increasing degree; merge each
into the neighbour community with the highest modularity gain ΔQ (Eq. 1) if ΔQ > 0, else
it becomes a top-level vertex; each merge is a dendrogram edge (§III-B1). Parallel
version (Algorithm 3): lazy aggregation; a 12-byte {degree, child} record per vertex is
updated by 16-byte CAS; a vertex being processed is invalidated by setting its degree to
UINT64_MAX; failed merges are retried later. Edges of a community are gathered only when
the community is itself merged (Algorithm 4). (2) Ordering: DFS of the dendrogram from each
top-level vertex, per tree in parallel, then concatenate (§III-C). So the order is "DFS of a
modularity dendrogram", the same family as m1-09's `hier` order (Leiden, then DFS of the
hierarchy).

**Results, with their conditions.** Dual Xeon E5-2697v2 (2×12 cores, HT, 48 threads),
256 GB; 10 graphs, 0.7 M–118 M vertices, up to 1.95 G edges (Table II). **Baseline is a
random relabelling, not the publisher's order** (§IV, para. 3: publisher orders were
"modified"; LAW graphs are LLP-ordered, README says Rabbit gains little on them). PageRank
to |Δ| < 1e-10, 48 threads. Against random: PageRank analysis 3.37× faster on average, up
to 5.25× on it-2004; LLP 3.34× (5.08×) (§IV-B, Fig. 8). End to end (reorder + PageRank):
2.21× average, 3.48× max; RCM next at 1.08× (Fig. 6). Reorder time: webbase (1.02 G
edges) 13.8 s; LLP about 70 min on the same graph (Fig. 7, §IV-B). Reordering scales
17.4× at 48 threads (Fig. 10). All orders do poorly on twitter (§IV-B). Small graphs
(enwiki, ljournal) gain little because L3 holds most of x (§IV-B). Other kernels,
sequential Boost code, end to end against random: DFS 1.32×, BFS 1.20×, SCC, pseudo
diameter and k-core 2.02–3.39× (Fig. 11). Parallel vs sequential Rabbit: modularity equal
or higher; PageRank time −5.1% to +3.2% (Table IV). Not reported: any size or compression
number; gain against the natural order; memory of the reorder; cold cache.

Break-even (our arithmetic from §IV-B numbers, labelled): end-to-end 2.21× with analysis
3.37× means reorder ≈ T_rand × (1/2.21 − 1/3.37) ≈ 0.16 × T_rand, so Rabbit pays back
within one PageRank run against random ids. Against an input order that already has
locality the analysis gain is smaller (not measured here), and the break-even is not
computable from the paper.

**Limits.** Authors: gains depend on structure; twitter gains little; lightweight kernels
(BFS, DFS) amortise less (§IV-E). Ours: (a) random baseline overstates gains on real
inputs, as the m1-09 brief already says (issue m1-09, literature bullet 3). (b) The parallel
result depends on thread timing (CAS retries, §III-B2: "results may differ from those of the
sequential algorithm"; `rabbit_order.hpp` uses `schedule(dynamic,1)` and CAS), so the
permutation is not deterministic. That breaks D14 if the permutation is stored. (c)
Incremental aggregation is one pass, no refinement: lower modularity than Leiden on some
graphs (Table IV: twitter 0.39). (d) No compression results at all. (e) Licence forbids
reuse.

**Takeaways for Everygraph.**
- m1-09's `hier` order already is the Rabbit idea with Leiden in place of incremental
  aggregation, and it is deterministic. m1-09 measured it against the input order
  (`9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md`, size and kernel tables): −12% to −17%
  bits on lj, orkut, Friendster; PageRank 0.66–0.69 on orkut and Friendster. So no Rabbit
  arm is needed for the decision; cite Rabbit as prior art of "dendrogram DFS" for
  m2-24 / compaction (`docs/research/sota-storage.md` ordering table).
- Rabbit's one transferable idea is speed: a one-pass, degree-ordered agglomeration is
  cheaper than Leiden. Where Leiden has not run, a sequential (deterministic) incremental
  aggregation could give a hierarchy in O(m)-ish time. Cost: a new algorithm; risk low;
  pure Rust; wasm fine sequential. Cheapest test: a sequential incremental-aggregation arm
  in `9f0476a5d069:lab/m1-09-hierarchy-order/src`, compare log-gap cost and time with `hier` on lj and
  twitter-sym.
- Do not reuse the code (evaluation licence).

**Safe claims and do-not-claim.** Safe: Rabbit Order orders vertices by DFS of a
dendrogram built by parallel incremental aggregation (§III); on 10 graphs at 48 threads it
made PageRank 3.37× faster on average than random ids and reordered a 1 G-edge graph in
13.8 s (§IV-B, Figs. 6–8). Do not claim: "Rabbit makes PageRank 3× faster" without "against
random ids"; any compression gain; determinism; any gain on LAW (LLP-ordered) inputs.

**Citation leads.** Shiokawa et al., AAAI 2013 (incremental aggregation). Karantasis et al.
SC 2014 (parallel RCM). Citers 2023–2026 met in the chase: Rebo, FrontOrder, HisOrder,
BOBA, Groot (EuroSys 2025), "Can graph reordering speed up GNN training?" (PVLDB 2024),
Community-based matrix reordering (ISPASS 2023), Esfahani et al. graph transposition (2025).

**Decision proposed.** reject as an implementation (non-deterministic, proprietary,
random-id baseline); monitor as prior art. m1-09's Leiden-DFS order covers the idea.

## arrow-2026-format

```yaml
title: Apache Arrow columnar format, C data interface, IPC and the experimental sparse tensor (CSR)
authors: Apache Arrow project
year: 2026
venue: specification (arrow.apache.org/docs/format; github.com/apache/arrow/format)
record: none (specification)
fulltext: https://arrow.apache.org/docs/format/Columnar.html ; https://arrow.apache.org/docs/format/CDataInterface.html ; https://github.com/apache/arrow/blob/main/format/SparseTensor.fbs
local: none (web pages; SparseTensor.fbs read through the GitHub API at commit 926885f1b1ede73badd24c2e6f63c9429441e99a, 2026-09-10)
read: secondary
read_parts: [format/SparseTensor.fbs lines 26-110; Columnar.html list and large-list layouts, buffer alignment; CDataInterface.html buffer and release rules; IPC body compression; earlier docs read in sota-ingest-query.md § 2.4 and C4]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A language-independent in-memory layout for columns, shared
between processes and libraries without copying (C data interface, PyCapsule), and an IPC
file format that can be memory-mapped.

**How it works (the parts that matter for a CSR).**
- There is no "graph" or "CSR" array type in the columnar format. A CSR is expressed in
  three ways: (a) two plain arrays, `indptr` and `indices` (what Icebug and m6-03 use);
  (b) a `LargeList<UInt32>`: its offsets buffer is `int64` (n + 1 values) and its child
  values are the targets, so one Arrow array is a CSR; `List` has `int32` offsets and caps
  the entries at 2^31 − 1; (c) the IPC `SparseTensor` with `SparseMatrixIndexCSX`
  (`indptrBuffer`, `indicesBuffer`, typed integers), marked "EXPERIMENTAL" in
  `SparseTensor.fbs:26` and not used by the graph tools read in this review.
- Buffers should be aligned to 8 bytes and 64 is recommended; the C data interface lets the
  producer own the memory until it calls `release`.
- IPC can compress each body buffer with LZ4 frame or zstd. A compressed IPC file must be
  decoded; only an uncompressed IPC file maps zero-copy.

**Results, with their conditions.** A specification; no performance numbers.

**Limits.** `List` offsets are signed 32-bit; `LargeList` is needed past 2^31 entries.
Nullable arrays carry a validity bitmap that a CSR consumer must check is absent (or all
valid). Chunked arrays (several buffers) are common in pyarrow and Polars output.

**Takeaways for Everygraph** (what zero-copy needs, against our `Csr<'a>` source,
`crates/everygraph-kernels/src/edge_map/source.rs:258-290`, which borrows `&[u64]` offsets
and `&[u32]` targets):
- True zero-copy: one chunk; `uint32` targets (or `int32` targets, reinterpreted after the
  range check proves them non-negative and below n); `int64`/`uint64` offsets (reinterpreted
  after the monotonicity check, which also proves them non-negative); no nulls; buffers at
  least 4-byte aligned for `u32` and 8-byte for `u64`, checked, not assumed.
- A narrowing or widening copy otherwise: `uint64` targets (Icebug, GraphAr, PyG/DGL
  `int64`), `int32` offsets (`List`, SciPy with `int32` `indptr`), several chunks.
- A decode otherwise: compressed IPC, Parquet, any encoded format.
- Every route needs our checks in one parallel pass: offsets, ranges, and, for
  `graph-semantics.md`'s pairs, strictly increasing lists; symmetry for undirected input.
- `LargeList<UInt32>` is the natural single-array export of our raw tier (m6-03): it is
  exactly our `(u64 offsets, u32 targets)` up to the sign of the offsets.

**Safe claims and do-not-claim.** Citable: Arrow has no graph or CSR array type;
a CSR maps to two plain arrays, to `LargeList<UInt32>` (int64 offsets), or to the IPC
`SparseTensor` CSX, which `SparseTensor.fbs:26` marks experimental. `List` offsets are int32,
so they cap a list array at 2^31 − 1 entries. Only an uncompressed IPC file maps zero-copy.
Do not claim: that Arrow "supports CSR" as a stable type, or any speed figure (the spec has
none).

**Citation leads.** Lance and Vortex (queue, bundle I) for encoded columnar
layouts; nanoarrow and the PyCapsule interface docs for the import path. No scholarly record.

**Decision proposed.** adopt (as the m6-03 import/export rules above); reject the
experimental `SparseTensor` CSR (no consumer).

## axtmann-2022-ips4o

```yaml
title: Engineering In-place (Shared-memory) Sorting Algorithms
authors: Michael Axtmann, Sascha Witt, Daniel Ferizovic, Peter Sanders
year: 2022
venue: ACM Transactions on Parallel Computing 9(1), pp. 1–62
doi: 10.1145/3505286
arxiv: 2009.13569
record: crossref:10.1145/3505286
fulltext: https://arxiv.org/abs/2009.13569 (v2, 3 Feb 2021; the text read)
local: /home/tux/graphlab/papers/ingest-query/2022-axtmann-ips4o.pdf sha256:f230f950f857c7d5a64fb17061db7407a7ebb202322f928da3972f0f7c5e6dd5
code: https://github.com/ips4o/ips4o and https://github.com/ips4o/ips2ra (BSD-2-Clause, licence from the GitHub API; not cloned). Rust crates read: rdst https://github.com/Nessex/rdst @ 2625fac53f749705845415ff30495eefcbda502b (MIT OR Apache-2.0), voracious_sort https://github.com/lakwet/voracious_sort @ ee64a6e9fdeb1837be40f4d3201431ae5d0b2030 (MIT), rayon-1.12.0 from the local cargo registry (MIT OR Apache-2.0)
read: full
read_parts: [§1–8, Algorithms 1–4, Tables 1–5 (Tables 1 and 4 checked on the rendered PDF pages 32 and 41), Figs. 11–17 (text only), App. A.2 with Table 6, App. B (first page), App. C Tables 7–15 (rows for uint32/uint64/Pair on A1x16), proofs of §5 skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [dong-2024-dovetailsort, dong-2023-semisort]
```

**Problem and contract.** General in-memory sorting of an array, sequential and shared-memory
parallel. Output goes back to the input array. IPS4o is comparison-based (any type with `<`);
IPS2Ra is an MSD radix sort for unsigned integer keys built on the same partitioning
framework (§6). Both are **unstable** (§7 list; Dong et al. 2023, Table 2, also mark them not
deterministic). "In-place" means O(k·b) extra words per thread, independent of n
(Theorem 5.1); with an explicit task stack it is O(t·k·log_k(n/n0)) (Theorem 5.2). With
k = 256 buckets and b ≈ 2 KiB blocks (§6) this is a few hundred KiB per thread.

**How it works.** Each partitioning step has four phases (§4.1, Fig. 2). Sampling picks
k−1 splitters and builds a branchless decision tree, with equality buckets when splitters
repeat (§4.1.1, Algorithm 1). Classification: each thread scans its stripe and fills k local
buffer blocks; a full buffer is flushed back into the already-read front of its own stripe
(§4.1.2, Fig. 3). Block permutation: per-bucket atomic read/write pointers (one 128-bit word,
CAS) move whole blocks to their bucket (§4.1.3, Figs. 5–7). Cleanup fixes partial blocks at
bucket edges (§4.1.4). Large subproblems run with thread groups sized to the subproblem;
small ones go to per-thread stacks, with voluntary work sharing (§4.2, Algorithm 2). IPS2Ra
replaces the tree by a digit extractor and uses SkaSort below 2^12 elements (§6). Base
case: insertion sort, n0 = 16 (§6). Sorted input is detected and returned early (§6).

**Results, with their conditions.**
- Setup (§7): gcc 7.5 `-march=native -O3`; machines A1x16 (Ryzen 9 3950X, 16 cores, 32 GiB),
  A1x64 (EPYC 7702P), I2x16 (2× E5-2683 v4), I4x20 (4× Gold 6138). Arrays generated in RAM,
  warm; average of all runs but the first; sequential sizes ≥ 2^18 B and parallel ≥ 2^21·t B
  enter the averages; Sorted, ReverseSorted and Zero are excluded from aggregates (§7.1).
  Sort only; no I/O, no dedup. Hyper-threading on (§7, §7.5.3).
- **Sequential, Table 1 (all machines, average slowdown, geometric mean):** totals for
  I1S2Ra / BlockPDQ / std::sort are uint64 1.07 / 1.54 / 2.95, uint32 1.16 / 1.93 / 3.93,
  Pair (8 B key + 8 B value) 1.10 / 1.97 / 2.45. As ratios: BlockPDQ is 1.4–1.8× and
  std::sort 2.2–3.4× slower than I1S2Ra. **This corrects** `sota-io-memory.md` C6 (copied into
  m2-08), which says "BlockPDQ 1.5–2.7×, std::sort 2.4–3.4×": 2.7× occurs only in single rows
  (e.g. Pair TwoDup 2.81 vs 1.01), not in the totals. Ratios of average slowdowns only
  approximate pairwise ratios. BlockPDQ wins on AlmostSorted (1.04–1.72× faster, §7.2.1).
- **Parallel, A1x16 (Table 14, our class of machine):** IPS4o / IPS2Ra totals: uint32 1.09 /
  1.07, uint64 1.03 / 1.17, Pair 1.02 / 1.19. On a 16-core desktop in parallel, the radix
  sort ties on u32 and loses on wider records. Across machines (Table 4) IPS2Ra beats IPS4o
  on uint32 by 1.37× on average (§7.5.1).
- **Scaling (Fig. 14, §7.5.3):** speedup of IPS4o over the *sequential I1S4o*, 2^30 uint64
  Uniform, interleaved array: 8.37 on A1x16 (32 threads on 16 cores), 40.92 on A1x64,
  17.49 on I2x16, 20.91 on I4x20. IPS2Ra's speedup is higher than IPS4o's at few cores and
  levels out at many cores. In parallel the permutation phase costs 11.59× (IPS4o) and 19.88×
  (IPS2Ra) more work than sequentially, "mainly caused by memory bottlenecks" (§7.6, Fig. 17).
- Small inputs: below n = 2^26 classification and setup dominate; excluding the sorter
  object's construction makes IPS4o 3.74× faster at n = 2^24 (§7.6).
- I/O volume (App. A.2, Table 6): one level of I1S4o moves 32n B (r+w twice) plus 16n once;
  non-in-place S4o 35n per level plus 49n once, from write-allocates, oracle and page zeroing
  ("done by a single thread" in Linux, footnote 8).
- NUMA (Tables 2–3): on one socket the array layout does not matter (≤ 1.03).

**Limits.** Authors: AlmostSorted inputs, small (cache-sized) inputs, and the x86-only
128-bit CAS (portable variant uses locks, slower with few distinct keys, §8). IPS2Ra is a
prototype with less careful choice of k (§7.6, §8). Ours: all data are synthetic
distributions of 2^i elements; no graph data. The speedup is self-relative to a comparison
sort, so a faster sequential code shows less speedup at the same bandwidth. Unstable and,
with payloads, not deterministic across runs or thread counts. No pure-Rust port: crate
`ips4o` 0.0.0 (2020) is an empty name reservation (crates.io API); `ips2ra` does not exist.

**Takeaways for Everygraph.**
- m2-08 / m3-22 scaling box: the "realistic ceiling about 8×" is IPS4o's self-speedup for
  2^30 u64 keys (8 GiB) on a 3950X with dual-channel DDR4. It is not a ceiling for a bucket
  sort of a small graph. The useful bound is bytes moved per phase ÷ measured bandwidth,
  which the planned per-phase GB/s profile gives. For lj-sized inputs, per-call setup
  matters (§7.6); reuse buffers across buckets.
- m2-08 radix box (C6): the sequential gain (1.4–1.8× over BlockPDQ on u32/u64/16 B) is the
  number that transfers, because each thread sorts its own bucket. If the bucket does not fit
  in cache, the parallel A1x16 numbers (radix ≈ samplesort) are the better predictor. Note:
  Rust's `sort_unstable` is no longer pdqsort; it is ipnsort (local core source,
  `library/core/src/slice/sort/unstable/mod.rs:15`, nightly 2026-11-24). rayon's
  `par_sort_unstable` is still parallel pdqsort with a sequential partition per level
  (`rayon-1.12.0/src/slice/sort.rs:8, 930–933, 829ff`): its top-level partition is serial.
- Determinism (D14): with a total key (packed `local_src|target`, plus time and input
  position for events, as m2-08 already says), any correct sort gives the same bytes, so an
  unstable parallel sort is safe. With a non-total key and payload columns it is not.
- Memory budget: the in-place property matters only if we sort a whole wave at once. The
  bucketed design already bounds extra memory to one bucket buffer per thread.
- Pure Rust options (crates.io API, 2026-11-30): `rdst` 0.20.14 (released 2024-02-02,
  MIT/Apache, 11 `unsafe` sites in `src/`, stable and unstable, LSB/MSD/Ska/regions tuners,
  a "mostly in-place" low-memory tuner, rayon optional); `voracious_radix_sort` 2.1.2
  (released 2026-11-28, MIT, ~550 `unsafe` occurrences, v2 rewrite days old, README tells to
  plan for a buffer as large as the array; its multithread sort is unchanged 1.x code derived
  from RegionsSort); rayon `par_sort` (stable merge sort, allocates a buffer of `len`,
  `sort.rs:1509, 1541`). wasm32 was not checked for any of them.
- Cheapest test: on Friendster buckets in RAM, time per-list `sort_unstable_by_key`
  (`crates/everygraph-ingest/src/build/finish.rs:137`) against one LSD radix of the packed
  key per bucket, 1 and 16 threads, hashes equal.

**Safe claims and do-not-claim.** Safe: "IPS4o is in-place with O(kb) extra per thread
(Thm 5.1)"; "sequentially I1S2Ra beats BlockPDQ by about 1.4–1.8× on u32/u64/16-byte pairs
(Table 1 totals)"; "IPS4o reaches 8.37× over its sequential version with 32 threads on a
16-core 3950X for 2^30 u64 keys (Fig. 14)". Do not claim: "sorting cannot scale beyond 8× on
16 cores"; "radix sort is faster than samplesort in parallel" (A1x16 Table 14 says it ties or
loses); "BlockPDQ is Rust's sort_unstable"; "IPS4o is deterministic".

**Citation leads.** RegionsSort (Obeya et al., SPAA 2019) and its Rust derivative in
voracious; RADULS2 (Kokot et al. 2017, already in papers/ingest-query); Polychroniou & Ross
SIGMOD 2014 (partitioning, non-temporal writes); ipnsort/driftsort write-ups (Bergdoll &
Peters, sort-research-rs) for Rust's current std sorts; Bingmann et al. 2020 small-set sorters.

**Decision proposed.** monitor. Keep the bucketed counting design; run the C6 radix A/B as
planned, judged on sequential per-bucket time. Do not port IPS4o (no Rust port, large
code, x86 128-bit CAS, unstable). Correct the C6 numbers and the "8× ceiling" wording.

## bairavasundaram-2008-corruption

```yaml
title: An Analysis of Data Corruption in the Storage Stack
authors: Lakshmi N. Bairavasundaram, Garth R. Goodson, Bianca Schroeder, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau
year: 2008
venue: FAST '08 (USENIX), pp. 223-238 — the copy read; extended version in ACM Transactions on Storage 4(3), 2008
doi: 10.1145/1416944.1416947 (the TOS version; the FAST '08 paper has no DOI)
record: crossref:10.1145/1416944.1416947
fulltext: https://www.usenix.org/legacy/event/fast08/tech/full_papers/bairavasundaram/bairavasundaram.pdf
local: /home/tux/graphlab/papers/r5-storage/2008-bairavasundaram-corruption.pdf sha256:9d20b444842fdee705aadf43c6e92cdb066792a6561ba3aa3aef5a5c1c52fd8b
read: partial
read_parts: [abstract, §1-3 (pp. 223-227), §4.1, §4.2 observations 1-5, observations 6-17 statements, §4.3.3 spatial locality, §5-8 (pp. 235-237); skipped most figure discussion of §4.2-4.4; TOS extension not read]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** Field study of *silent* corruption (not reported by the drive)
in NetApp storage systems: 1.53 million disks, 41 months from January 2004, logged by
Autosupport (§1, §3.2). It classifies corruption by how it is detected (Table 1, p. 225):
checksum mismatch (bit corruption, torn write, misdirected write), identity discrepancy
(lost write, misdirected write), parity inconsistency (lost write, memory corruption, bad
parity). It is a measurement paper; no file format is studied.

**How it works.** Each 4 KiB block carries a 64-byte data integrity segment: a checksum of
the block, the block's file-system identity (e.g., inode and offset), and a checksum of
the segment itself (Fig. 1, §2.2.1). The RAID layer checks the checksum on every read and
in bi-weekly scrubs; the file system checks identity on file reads (§2.2-2.3).

**Results, with their conditions.**
- About 400,000 checksum mismatches; 3,088 of 358,000 nearline disks (0.86 %) and 767 of
  1.17 million enterprise disks (0.065 %) had at least one (§4.1, p. 227). Mean 104 per
  corrupt disk, median 3, max 33,000.
- 8 % of mismatches on nearline disks were found during RAID reconstruction
  (Observation 17, §6.2).
- Strong spatial locality: much of it is consecutive blocks (Observation 10); strong
  temporal locality (Observations 11-12); mismatches are not independent within a disk or
  across disks of one system (Observations 8-9).
- Identity discrepancies (lost or misdirected writes that a block checksum cannot see)
  hit 365 disks; parity inconsistencies 3.5-4.4x fewer disks than checksum mismatches
  (§5, p. 235).
- One drive model acknowledged a cache flush without writing the data (§6.1.3); block
  identity plus RAID saved the data. Some block numbers, one holding a superblock-like
  structure, were much more often corrupt (§6.1.1, Fig. 12).
- Lessons (§6.2, p. 236): store redundant structures far apart; write them in different
  requests spaced in time; replicate important metadata.
- Conditions and gaps: hard disks of 2004-2007 behind one vendor's controllers, adapters
  and firmware; no SSDs, no consumer file systems; detection depends on scrub coverage,
  which the authors cannot verify (§3.2 Limitations); causes mostly unknown.

**Limits.** Old hardware; one vendor; rates are not transferable to today's NVMe drives
or to a laptop. The value for Everygraph is the taxonomy of failure modes and which check
catches which, not the rates.

**Takeaways for Everygraph.**
- (a) Container. The paper's taxonomy maps onto the `.eg` checks
  (eg-container §§ 2-4, 8):
  - A self-checksum catches torn and corrupted bytes but not a *lost* or *misdirected*
    write, because the stale block still matches its own checksum (Table 1; the
    related-work note on Prabhakaran et al., §7). `.eg` keeps each section's BLAKE3 in the
    TOC and the TOC's BLAKE3 in the header block: a checksum in the parent, as ZFS does
    (§7). So a lost or misdirected write of a section or a TOC is detected at read. The
    header block's `block` field (0 or 1, must match its position) is an identity check in
    the paper's sense: it catches one header block written over the other.
  - A lost write of the *header block itself* is the gap. eg-container § 7 already
    falls back, and verification names the lost generation, when the newest header block
    is invalid or its TOC is unusable ("a disk that acknowledged a sync it had not
    performed"). But if the step-3 write of block B is lost whole, block B still holds
    the commit before last with a valid self-hash, block A holds generation g, and the
    file reads as g with nothing invalid: the caller was told g + 1 was durable. §6.1.3
    shows real drives doing this. The only trace in the file is a whole, hash-consistent
    TOC past the committed end, which § 7 treats as bytes of an uncommitted write. Only
    an outside record of the generation can tell the two apart. Cheapest test: in the
    fault-injection suite (m2-29), drop the step-3 header write after a successful sync,
    reopen, and check what `verify --deep` reports; then decide whether verification
    should note "a complete TOC newer than the committed one" and say so in § 8.
  - Observation 10 and the §6.2 lesson ("store redundant structures distant from each
    other") apply to the two adjacent header blocks at offsets 0 and 4096. A burst over
    consecutive blocks can destroy both, and then no commit is readable even though the
    sections are intact (§ 7 then refuses the file). They are already written at
    different times (different commits), which the paper also recommends. Mitigation to
    consider: a recovery tool that scans 4 KiB boundaries for TOC magics (`EGTOC`) when
    both headers are invalid; a TOC carries no hash of itself, so a found TOC is only
    trusted if every section hash in it matches. Risk on SSDs with remapping is unknown; do not claim it is high.
  - Deterministic bytes: says nothing.
- (b) Property columns: says nothing.
- (c) Base plus segments: says nothing directly; any future segment manifest should also
  hold its children's hashes (parent checksums), for the same lost-write reason.

**Safe claims and do-not-claim.** Safe: "a block checksum stored with the block cannot
detect lost or misdirected writes; identity or parent checksums are needed
(Bairavasundaram et al. 2008, Table 1, §5.1)"; "real drives have acknowledged cache
flushes without persisting data (§6.1.3)"; "checksum mismatches show strong spatial
locality, often on consecutive blocks (Observation 10)". Do not claim: any corruption
rate for modern SSDs or for Everygraph users; that adjacent header blocks have been seen
to fail together (the paper does not study file formats).

**Citation leads.** Prabhakaran et al., "IRON file systems" (SOSP 2005) for detection and
recovery taxonomy; Sivathanu et al., data integrity survey; Rebello et al. (ATC 2020,
fsync failures, already cited in eg-container § 8); Zhang et al., "End-to-end data
integrity for file systems: a ZFS case study" (FAST 2010); Dixit et al., "Silent data
corruptions at scale" (Meta, arXiv 2102.11245) and Wang et al., "Understanding silent data
corruptions in a large production CPU population" (SOSP 2023, 10.1145/3600006.3613149):
CPU faults corrupt data *before* hashing, which per-section hashes cannot catch.

**Decision proposed.** experiment (small). Keep parent-held hashes as they are (they are
the right design against lost and misdirected writes). Add the dropped-header-write case
to fault injection and a sentence in eg-container § 8 on what a lost header write looks
like. Defer any change to header placement; record the adjacency risk in ADR 0007.

## balaji-2018-reordering

```yaml
title: "When is Graph Reordering an Optimization? Studying the Effect of Lightweight Graph Reordering Across Applications and Input Graphs"
authors: Vignesh Balaji, Brandon Lucia
year: 2018
venue: IISWC 2018 (pp. 203–214)
doi: 10.1109/IISWC.2018.8573478
record: openalex:W2904687209; crossref:10.1109/IISWC.2018.8573478
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30; replaces the CMU course-page copy, which is no longer at its recorded path
local: /home/tux/graphlab/papers/r5-storage/2018-balaji-reordering.pdf sha256:58425b7e443804f3df392d0bd08bf5b7b1c0c3eed9b1218a802a48ad26943b9c (slides: /home/tux/graphlab/papers/storage/2018-balaji-reordering-slides.pdf)
code: https://github.com/CMUAbstract/Graph-Reordering-IISWC18 (not cloned)
read: full
read_parts: [§I–VII, Algorithm 2, Tables I–V, Figs. 4–8 captions and text (bar heights not readable as text)]
retrieved: 2026-12-01 (full read of the owner copy)
area: r5-storage
cites: []
cited_by: [zhang-2025-hisorder, barik-2020-vertexreordering, chen-2022-corder, chen-2026-rebo, li-2025-amortized, mehrotra-2024-graphbenchsok, zhang-2025-frontorder]
```

**Problem and contract.** When does a lightweight order (Hub Sorting = frequency-based
clustering, Hub Clustering, Rabbit) give an end-to-end gain, reordering time included?
GAP and Ligra kernels, in memory, shared memory.

**How it works.** Hub Sorting: vertices with degree above the average get the first ids, in
descending degree; the others keep their input order (§II-C). Hub Clustering: same without
the sort. Out-degree for pull kernels, in-degree for push. A predictor, Packing Factor
(Algorithm 2): the number of cache lines that hold at least one hub in the input order,
divided by ceil(hubs / vertices per line). Reorder only if it is above 4 (§V-B).

**Results, with their conditions.** 2× Xeon E5-2660v4 (28 cores, 56 threads, turbo off,
2 GHz), 64 GB; 56 threads; mean of 16 of 17 trials, first trial dropped (warm). Baseline:
**the input order as shipped** (§IV, Fig. 4 caption), not random ids. Table I (GAP
PageRank, Gorder single-threaded): run time baseline / Gorder / Gorder time: gplus
6.40 / 4.48 / 1,686 s; web 7.84 / 7.77 / 460 s; pld 12.40 / 6.54 / 7,255 s; twitter
21.3 / 13.09 / 25,200 s; kron26 12.88 / 5.01 / 53,234 s. Their break-even column:
873, 6,477, 1,237, 3,072, 6,771 runs (our check for twitter: 25,200 / (21.3 − 13.09) =
3,069 runs; arithmetic). Lightweight orders: up to 1.75× end-to-end with selective Hub
Sorting, never more than 0.1% slowdown (abstract, Fig. 7); graphs with Packing Factor < 4
gain at most 1.25× before overhead (§V-B); speed-up correlates with Packing Factor,
r = 0.9, 15 graphs, PageRank and Radii (Fig. 6). BFS, BC and k-core gain little even before
overhead, because they touch few edges per iteration (Finding 6). Hub Sorting slows
bipartite graphs whose input order keeps the two sides apart (Finding 3, Fig. 5). Orders
change the iteration count of Components and MIS: 0.56×–2.27× iterations (Table IV).
Packing Factor costs ≤ 0.1% of one baseline run (§V-C footnote 4). Triangles excluded (GAP
already sorts by degree).

**Full read (2026-12-01).** §V–VII add no number beyond the earlier read: Packing Factor's
high-PF graphs also get fewer LLC and DTLB misses (Fig. 8, 28 threads); Takeaway 4 says push-only
kernels (PageRank-Delta, Bellman–Ford) lose to false sharing, not to reorder cost (Table V).
No takeaway changes.

**Limits.** Hub Sorting reorder times are only in bar charts (Fig. 4); no number to quote.
Same-machine Gorder is single-threaded, so its break-even is pessimistic. 2018 hardware,
70 MB LLC. No compression and no thread-count determinism discussion (Hub Sorting as
described is deterministic: a sort by degree with input-order ties, if stable).

**Takeaways for Everygraph.** (1) The input order is a real baseline with real locality;
gains against it are what matters (m1-09 agrees: random is worse on every kernel). (2) A
one-pass "is reordering worth it" gate before the expensive step is cheap: Packing Factor
for cache, our log-gap cost for storage (m1-09: correlation 0.998). Both belong in the
encoder statistics and `explain()`. (3) Orders can change iteration counts of
label-propagation-like kernels (WCC, MIS); our D14 says the result is the same, but time may
not be: m1-09's Afforest slowdown on community orders fits this. Cheapest test: compute
Packing Factor on the four m1-09 graphs and compare with the DBG PageRank ratios there.

**Safe claims and do-not-claim.** Citable, with the setup (2× Xeon E5-2660v4,
56 threads, warm, input order as the baseline): lightweight orders gave up to 1.75× end to
end with selective Hub Sorting, and graphs with Packing Factor < 4 gained at most 1.25×
before overhead (§V-B); Gorder needed 873–6,771 runs to break even for GAP PageRank
(Table I; single-threaded Gorder). Speed-up correlates with Packing Factor, r = 0.9, 15
graphs, PageRank and Radii (Fig. 6). Do not claim: that reordering "pays off" in general,
that Hub Sorting reorder times are known (bar charts only), or that the Gorder break-even
holds for a parallel Gorder.

**Citation leads.** Rabbit Order, Gorder, DBG and the IISWC 2021
locality analysis (all in the queue). Citers in this review: barik-2020-vertexreordering,
mehrotra-2024-graphbenchsok, li-2025-amortized, chen-2022-corder, chen-2026-rebo,
zhang-2025-frontorder. Code: github.com/CMUAbstract/Graph-Reordering-IISWC18 (not cloned).
Term: "packing factor".

**Decision proposed.** experiment: add Packing Factor (≈20 lines) beside the log-gap gate in
m1-09 / m2-24 statistics; no order adoption from this paper.

## bao-2025

```yaml
title: "Bao: BLAKE3 verified streaming (spec and Rust crate)"
authors: Jack O'Connor
year: 2025 (commit read)
venue: software and specification, github.com/oconnor663/bao
doi: none
record: none (software; no scholarly record)
fulltext: https://github.com/oconnor663/bao/blob/master/docs/spec.md
local: /home/tux/graphlab/papers/r5-storage/2025-oconnor-bao-spec.md sha256:a805b8585bc331a98ca721a04ceb709db912807d2efaddfa2709f3f30da85288 (copy of docs/spec.md); clone /home/tux/graphlab/scratch/competitors/bao
code: https://github.com/oconnor663/bao @ 3466bb34287f10f746d29d899d92429b81cf4302 (CC0-1.0 OR Apache-2.0), crate bao 0.13.1
read: code
read_parts: [docs/spec.md 1-310 (all), README.md 1-157 (all), Cargo.toml, src/decode.rs grep for CHUNK_SIZE/PARENT_SIZE]
retrieved: 2026-11-30
area: r5-storage
cites: [oconnor-2021-blake3]
cited_by: []
```

**Problem and contract.** Verify any byte range of a file against its plain BLAKE3 hash,
reading only that range plus tree nodes. Guarantees (spec.md 123-131): every byte the
decoder returns equals the original; any EOF it reports equals the real length; a full
decode to EOF succeeds under exactly one hash. The encoding itself is malleable (trailing
garbage, skipped parents; spec.md 272-310). Marked "beta cryptography software", not
audited (README).

**How it works.** Three formats (spec.md 20-81). *Combined*: 8-byte little-endian length,
then parents and 1 KiB chunks in pre-order. *Outboard*: the same without the chunks; the
decoder reads chunks from the original file. *Slice*: for (start, count), only the
parents and chunks a seek-then-read would touch, so a client streams it without seeking.
A decoder checks each node's CV as read; it must verify the final chunk before exposing the
length in any way, including the empty input and seeks relative to EOF (spec.md 83-121).
The length is not hashed as associated data, so `bao hash` equals `b3sum` (spec.md
140-149).

**Results, with their conditions.** README example (1,000,000 random bytes): combined
1,062,472 bytes, outboard 62,472 bytes (6.25%); a 100 KB slice at offset 500 KB is
107,272 bytes. One seek in the content means several seeks in the encoding, one per tree
level (README, "Verifying Slices"). No speed numbers.

**Limits.** The crate fixes leaves at 1 KiB (`CHUNK_SIZE`), so the outboard is 6.25% and a
range read needs one parent per level from 1 KiB up. Pre-order interleaving means a parent's
position depends on the whole tree size; it is computable but not page-aligned. No grouping
of chunks in this crate (iroh's `bao-tree` adds chunk groups; not read). The README shows
the slice as server-side work: "creating a slice requires the sender to seek over the full
encoding"; a plain static HTTP server cannot make slices, so a browser client must fetch
outboard nodes and content with separate range requests.

**Takeaways for Everygraph.**
(a) Container: Bao shows that verified range reads need no change to the section hashes
already in the TOC (they are BLAKE3 roots). For `.eg`, Bao's own layout fits badly: 1 KiB
leaves cost 6.25%, pre-order parents are scattered, and nothing is 4 KiB-aligned. A better
fit for a positional-read container is a level-ordered table of CVs at a coarser leaf
size (4-64 KiB), built with the `blake3::hazmat` API (see oconnor-2021-blake3), stored as a
derived section per large section. Bao's decoder rules still apply in full and should be
copied as test cases: verify the last leaf before trusting a length; handle the empty
section; never return bytes before their path is checked; loop on short reads (spec.md
181-213). (b) Columns: says nothing. (c) Segments: says nothing; each run's sections get
their own trees. Licence CC0/Apache-2.0 allows reuse of ideas and tests; the crate is pure
Rust over `blake3` (Cargo.toml), but adds no feature that `hazmat` lacks for our use.
Cheapest falsifiable test: same as the BLAKE3 card; add a fuzz target that mutates
outboard and content bytes and checks that no unverified byte is ever returned.

**Safe claims and do-not-claim.** Safe: "Bao's outboard encoding of a BLAKE3 tree costs
6.25% of the content at its fixed 1 KiB leaves and lets a reader verify any slice against
the ordinary BLAKE3 hash (Bao spec; README example)". Do not claim it is audited, that its
slices can be served by a static HTTP server, or that it supports coarser leaves.

**Citation leads.** `bao-tree` crate (n0/iroh) for chunk groups; iroh-blobs; BLAKE3 spec
§6.4; issue oconnor663/bao#41 on the length-tweak argument (spec.md 165-169).

**Decision proposed.** experiment (as the reference behaviour and test oracle for a
`.eg` verified-range outboard); reject Bao's byte layout for `.eg`.

## barik-2020-vertexreordering

```yaml
title: "Vertex Reordering for Real-World Graphs and Applications: An Empirical Evaluation"
authors: Reet Barik, Marco Minutoli, Mahantesh Halappanavar, Nathan R. Tallent, Ananth Kalyanaraman
year: 2020
venue: IISWC 2020 (pp. 240–251)
doi: 10.1109/IISWC50251.2020.00031
record: openalex:W3106919645; crossref:10.1109/IISWC50251.2020.00031
fulltext: none (IEEE closed; OSTI 1755111, report PNNL-SA-154319, says "no digital full text"; not on the WSU or PNNL pages)
local: none
read: inaccessible
read_parts: [abstract from OSTI record 1755111]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering, boldi-2004-webgraph]
cited_by: [zhang-2025-frontorder]
```

**Problem and contract.** Up to 11 orders, 34 real graphs, judged on linear-arrangement gap
measures and on two parallel applications: community detection (Grappolo, Louvain) and
influence maximization (OSTI abstract).

**How it works.** Not read.

**Results, with their conditions.** Not read. A citing paper (FuseIM, arXiv 2311.10201)
reports, from its own use of Barik's heuristics, that the clustering-based order (Grappolo)
was best for its traversals (search snippet; not checked).

**Limits.** Nothing checked at the primary source.

**Takeaways for Everygraph.** Its gap-measure tables would test m1-09's claim that log-gap
cost ranks orders for size, and its Louvain numbers relate to #146 (Leiden on reordered
graphs). Decision blocked: none directly; m1-09 measured both on our graphs.

**Safe claims and do-not-claim.** Citable only as the existence of an
empirical study of up to 11 orders on 34 graphs with Louvain and influence maximization
(OSTI abstract). Do not claim: any ranking of orders, any number, or that it supports or
contradicts m1-09; nothing was read at the primary source.

**Citation leads.** FuseIM (ICS 2024,
10.1145/3650200.3656621) uses its orders; Grappolo (clustering order). Full text: retry
the IEEE copy through the owner.

**Decision proposed.** monitor (low priority).

## beling-2026-phast

```yaml
title: "PHast – Perfect Hashing made fast"
authors: Piotr Beling, Peter Sanders
year: 2026
venue: 2026 Proceedings of the SIAM Symposium on Algorithm Engineering and Experiments (ALENEX), pp. 1–14
doi: 10.1137/1.9781611978957.1
arxiv: 2504.17918
record: crossref:10.1137/1.9781611978957.1 (arXiv API and Semantic Scholar returned 429 on 2026-11-30)
fulltext: https://arxiv.org/abs/2504.17918 (v6, 22 Oct 2025; extended version with §6–7, longer than the 14-page ALENEX paper)
local: /home/tux/graphlab/papers/ingest-query/2025-beling-phast.pdf sha256:a983677c992afe14ce2dcc3f1ee8d19408cd1c31cbbb333b99fd0e0be6f11dd5
code: https://github.com/beling/bsuccinct-rs @ eea2cc91088011f7bc33a0dc7662d8a66917d09d (2026-11-26), crate `ph` 0.11.0 (MIT OR Apache-2.0); shallow clone /home/tux/graphlab/scratch/competitors/bsuccinct-rs
read: full
read_parts: [abstract, §1–8, Tables 3.1, 5.1–5.5, Figs. 3.1–3.3, 4.1, 5.1–5.7 (plots as text), reference list; code ph/Cargo.toml, ph/src/phast/builder.rs:19–60, 246–300, function2.rs:130–170, 424–447]
retrieved: 2026-11-30
area: r5-storage
cites: [grootkoerkamp-2025-ptrhash, lehmann-2026-mphfsurvey]
cited_by: [vigna-2026-phastr, grootkoerkamp-2025-ptrhash, lehmann-2026-mphfsurvey]
```

**Problem and contract.** A (minimal) perfect hash function with the fastest possible query,
fast parallel build and < 2 bits/key (abstract). Static keys, no membership test, 64-bit hash
codes that may collide (u = log n + O(1) suffices, §1).

**How it works.** Key k → 64-bit hash c; bucket i = ⌊βc⌋ (linear, no skew function); seed
s = seeds[i], an S-bit fixed-width array (S = 8 is a byte array). Value = slice start
⌊(m−L+1)c/2^64⌋ + p(s, c), with p ∈ [0, L), slice length L ≈ 1024 (eq. 3.1). Seed 0 means
"bumped": the keys go to a next "map-or-bump" level with its own hash function; the last level
never bumps (§3.2). Values ≥ n1 are remapped into the holes below n1 with an Elias–Fano array
(PTHash's method). Seed choice (§3.1): buckets enter a window of W = 256 in index order; a
max-priority queue (size weight ℓ(s) − 1024·index) picks the next bucket; it gets the feasible
seed that *minimises the sum of its values* (not the first feasible one). A cyclic bitmap covers
only the window's value range, so the search is cache-friendly. PHast+ (§3.4) uses additive
placement p = c mod L + s − 1 or (c + δs) mod L (wrapping), so 64 seeds are tested at once by
OR-ing 64-bit words of the used-value bitmap (Fig. 3.3). Parallel build (§4, Fig. 4.1): the
seed array is cut into t chunks separated by gaps of ⌈LB/(m−L+1)⌉ buckets; chunks are solved in
parallel with no communication; then the gaps are solved. External memory (§6) is only
outlined, not implemented: scan keys, external sort by bucket, sweep, scan again for bumped keys.

**Results, with their conditions.** Machine: AMD Ryzen 5 5600G, 6 cores / 12 threads, 16 MB L3,
Rust 1.84.1, `target-cpu=native`, 12 threads for parallel runs (§5). Keys: MPHF-Experiments
random strings of 10–50 bytes (§5.2), GxHash for all Rust methods; parameter tuning (§5.1) used
10^? random u64 keys (exponent garbled in the txt). Size and query columns are averages of the
1- and 12-thread builds, which shows that the output differs with the thread count (§5.2).
- Table 5.3 (5·10^8 keys): PHast+ (3.3) δ=2, S=8, λ=4.35, EF: 2.07 bits/key, 26 ns query,
  98 ns/key build on 1 thread, 22 at 12 threads. PtrHash λ=3.5 cubic cEF on the same table:
  2.40, 32, 100, 20. PHast S=8, λ=4.3, EF: 1.94, 25, 623, 73. PHast+ (3.2) S=8: 2.24, 35, 74, 20.
- Table 5.2 (5·10^7 keys, fits L3 better): PHast S=8 λ=4.2 C: 2.05 bits/key, 9 ns; PtrHash
  default 2.40, 15 ns.
- Table 5.4: seed assignment is 76–99% of PHast build time; for PHast+ it falls to 16–63%, and
  hashing + picking bumped keys reach up to 48% each with ~30-byte strings at 5·10^8 keys.
- Table 5.5 (ablation, 5·10^7 u64, S=8, λ=4.5): first-feasible seed instead of min-sum raises
  1.92 → 2.39 bits/key; without slices (L = ∞) 3.47.
Not counted: queries are one at a time (no batching, listed as future work §8); peak memory is
not reported; no cold-cache runs; the external construction is not measured.

**Limits.** The ALENEX/arXiv tables mix 1- and 12-thread structures. Worst-case query time
depends on the number of levels (footnote 2). §7: smarter searches gave ≤ 0.08 bits/key at
≥ 10× build time. Vigna (vigna-2026-phastr §5) had to fix the parallel build of `ph`: "without
it, all threads but the first choose seeds using wrong bucket indices, and space grows with the
number of threads"; I did not check whether commit eea2cc9 contains that fix. Our code checks:
- **Determinism vs threads: no.** `build_mt` sets `threads_num = threads_num.min(rayon::
  current_num_threads()).min(buckets/4096).max(1)` (ph/src/phast/builder.rs:252), and chunk
  bounds follow from it (builder.rs:258–275). The `*_mt` constructors pass
  `std::thread::available_parallelism()` (function2.rs:429–431, 444–446). The same keys thus
  give a different function on a different machine or pool. A fixed `threads_num` gives a fixed
  result only if the rayon pool is at least that large. Single-threaded builds are deterministic.
- Gaps are re-swept serially after the parallel phase (builder.rs:283–293).
- `unsafe`: 101 occurrences in ph/src. `rayon` and `voracious_radix_sort` (multithread feature)
  are non-optional dependencies (ph/Cargo.toml:26–41). Licence MIT OR Apache-2.0. wasm32 not
  tested here.

**Takeaways for Everygraph.**
1. *ADR 0008 (our solver).* PHast's two ideas that transfer to our per-part design: fixed-width
   seeds made possible by **bumping** (no eviction loop, so no cycle risk and no RNG), and
   **min-sum seed choice in index order**, which is what saves space (Table 5.5). Both are
   deterministic functions of the key set. Cost: a second level per part (or global) and an
   Elias–Fano remap with dependent misses for ~1% of keys (PHastR Table 4 text: +220–260 ns per
   bumped query at 10^9 keys).
2. *Compatibility with deterministic, thread-independent parts.* The method is compatible: the
   chunk/gap split is a pure function of (n, L, B, t), so fixing t from n (not from the pool)
   makes the output thread-independent; PHastR's implementation does exactly this
   (`sweep_chunks`). The `ph` crate does not: its chunk count follows the pool. Inside our
   2^15-key parts, PHast would need L ≤ 512 for small n (§5.1: L = 512 for n < 140 000) and a
   per-part bumped level; space gains shrink at that size. Do not adopt `ph` as a dependency
   (rayon, `unsafe`, thread-dependent output).
3. *m2-25.* No batched/streamed query in PHast; its query reads one seed byte (plus the slice
   arithmetic) for ~99% of keys, so the staged-loop idea applies unchanged.
4. Space gain over our 2.61 bits/key is ~0.6 bits/key, ~0.3% of a 20-byte-key dictionary.

**Safe claims and do-not-claim.** Safe: "on 5·10^8 string keys (Ryzen 5600G, 12 threads),
PHast+ δ=2 S=8 uses 2.07 bits/key with 26 ns queries and builds at 22 ns/key; PtrHash default
2.40, 32, 20 (Table 5.3)"; "bumping permits fixed-width seeds and linear bucket mapping".
Do not claim: that PHast output is independent of the thread count (the `ph` crate is not);
that PHast queries beat PtrHash on large sets (at 5·10^8 the paper says the difference blurs,
§5.2 conclusions); that the external-memory build exists (outlined only, §6).

**Citation leads.** PHOBIC (ESA 2024, doi 10.4230/LIPIcs.ESA.2024.69; medium); SlickHash
(arXiv 2304.09283; low); bumped ribbon retrieval (Dillinger et al., SEA 2022, doi
10.4230/LIPIcs.SEA.2022.4; medium, the bumping origin); MPHF-Experiments fork with PHast+
(figshare 10.6084/m9.figshare.30272380.v6; low); Consensus-RecSplit (ESA 2025,
doi 10.4230/LIPIcs.ESA.2025.109; low for us).

**Decision proposed.** monitor. Borrow bumping and min-sum seed choice only if our solver shows
eviction trouble in m2-25's count; do not take the `ph` crate.

## benocci-2026-annindex

```yaml
title: Lossless Compression of Proximity Graph Indexes for Efficient Approximate Nearest Neighbors Search
authors: Francesco Benocci, Leonard Dahlmann, Francesco Gargiulo, Tobias Heuer, Silvio Martinico, Franco Maria Nardini, Cosimo Rulli, Rossano Venturini
year: 2026
venue: CIKM 2026 (35th ACM Int. Conf. on Information and Knowledge Management), pp. 8153–8161
doi: 10.1145/3799682.3840116
arxiv: 2610.37176
record: crossref:10.1145/3799682.3840116; arxiv:2610.37176 (v2, journal_ref CIKM '26)
fulltext: https://arxiv.org/abs/2610.37176 (v2, 2 Nov 2026; CC BY 4.0)
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/2026-annindex-compression.pdf sha256:7647d6e04d8592b6b1c36d04ed15c40c6fddbe31d48b498587d64fa36874f79b
code: promised in kANNolo (Rust); not released at the time of reading
read: full
read_parts: [§1–5, Tables 1–2, Fig. 1–5 captions and text]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2018-streamvbyte, boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** Compress the edges of HNSW graphs (degree cap 2M = 64, mean 30–50)
losslessly, with decode on the fly during each query, at no latency cost. Search results must
equal the uncompressed index at the same recall.

**How it works.** (1) Reorder nodes offline with EGB (recursive bisection, Rust) or KaMinPar;
store the inverse permutation bit-packed. (2) Sort each list, gap-code it, code it with Stream
VByte per list. (3) Offsets in Elias–Fano. Decoding goes into small stack buffers (§3).
Reference coding is ruled out by an upper bound: on eBayProducts7M a list of 49.9 edges shares
5.2 with its best reference; the ideal saving is 8.8 % overall (§3).

**Results, with their conditions.** Xeon Silver 4314 2.4 GHz; Rust nightly in kANNolo; M = 32;
latency of the fastest setting reaching Accuracy@10 ∈ {90, 94, 98} (§4). Bits/edge include all
HNSW levels, offsets and, when used, the permutation.
- Table 2, bits/edge (Plain ≈33.3–34.1): Stream VByte 16.1–19.4 (1.7–2.1×); Zeta 14.6–18.7;
  Elias–Fano 20.7–23.9; Bitpacker 20.2–24.1.
- Latency: Stream VByte equal to or faster than Plain on 3 of 4 datasets (e.g. eBay 177 vs 185
  µs at 90 %) and +5 % on Sift1M (58 vs 55 µs); Zeta up to +27 % (Sift1M) and +14 % (eBay);
  EF slowest everywhere.
- Gap entropy after EGB: 16.02 and 14.99 bits (Fig. 3); Stream VByte is < 1 bit/edge above Zeta
  (Fig. 5). Reordering costs 3.5–30 % of build time.
- Production at eBay: 44.3 % smaller graph, no latency loss (§1).
Counted: end-to-end query latency (distance computations dominate). Left out: thread count of
queries (not stated in what was read), decode time alone, cold cache.

**Limits.** The authors: HNSW only; low-degree graphs. Ours: query time is dominated by vector
distances, so a decode cost can hide; degree is bounded (no hubs); gaps after reordering are
spread (≈15–16 bits entropy), close to Everygraph's unordered social graphs.

**Takeaways for Everygraph.**
- Codec 0 (m2-03): the most direct external evidence for Everygraph's choice at short lists.
  On lists of 30–50 sorted ids, per-list Stream VByte gaps + EF offsets gave the best size/speed
  point, and bit-oriented Zeta saved only 4–10 % at up to 27 % latency cost. Same structure as
  codec 0 (EF offsets, per-list Stream VByte).
- Compact tier (m1-16): reference copying is near useless for such lists (8.8 % ceiling); the
  census can skip BV-style references for unordered social graphs and focus on entropy coding.
- Cheapest test: none new; cite in m2-03 as external support.
- Rust code will be in kANNolo; licence unknown yet.

**Safe claims and do-not-claim.** Safe: "on HNSW graphs with 30–50 edges per node, per-list
Stream VByte on reordered gaps reaches 16–19 bits/edge including offsets, with query latency
equal to uncompressed on 3 of 4 datasets (Benocci et al. 2026, Table 2)". Do not claim: decode
speed of Stream VByte alone, results for hub-heavy graphs, or that Zeta is always slower.

**Citation leads.** Severo et al., lossless compression of vector ids (arXiv 2501.10479); Coleman
et al. graph reordering for ANN (NeurIPS 2022); EGB (Mackenzie et al.); KaMinPar; kANNolo
(ECIR 2025); GINGER (arXiv 2611.08306).

**Decision proposed.** adopt as evidence for codec 0 (no code change).

## besta-2018-compressionsurvey

```yaml
title: Survey and Taxonomy of Lossless Graph Compression and Space-Efficient Graph Representations
authors: Maciej Besta, Torsten Hoefler
year: 2018
venue: arXiv preprint (v2, 27 Apr 2019; 54 pages)
arxiv: 1806.01799
record: openalex:W2805674303; arxiv:1806.01799 (no published version found)
fulltext: https://arxiv.org/abs/1806.01799
local: /home/tux/graphlab/papers/storage/2018-besta-compressionsurvey.pdf sha256:44a79b057a34a15e87aecab9b824a5d4baa2cfcfd8ac99921d6d0072d9c489d0
read: full
read_parts: [§1–11, Fig. 1–6, Tables 1–4; reference list skimmed for leads only]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: [chen-2023-compressgraph]
```

**Problem and contract.** A taxonomy of lossless graph compression, in three dimensions:
areas (§4–§9: web, social, biology, RDF, network, chemistry, geography, VLSI graphs, graph
databases, succinct lower-bound schemes, minimum-arrangement relabeling, remaining
schemes), techniques (§3.1.2: variable-length codes, relabeling, reference encoding with copy
lists, run-length of copy lists, Huffman degree encoding, log encoding, interval encoding, gap
encoding) and features (§3.1.3, §10: dynamic, problem-aware, graph-aware, streaming). It
describes about 450 papers. It reports no measurements of its own and quotes almost no
numbers from the works it lists.

**How it works.** The map is Fig. 1 (p. 4). Succinct and compact schemes are listed with their
size bounds in Tables 2–4 (pp. 23–25); nearly all target planar, k-page or separable graphs,
and the general-graph rows (Raman, Farzan, Fischer) give only asymptotic bounds. The
sections relevant to analytics engines are short: §4.1.4 WebGraph, §4.1.5 hierarchical
(virtual nodes, dense subgraphs, grammars), §6.2.4 Elias–Fano, §8.2 "compression for more
efficient computation", §8.2.1 Ligra+.

**Results, with their conditions.** No numbers. Every claim of speed or size is second hand.
The claims that touch analytics kernels, each to be checked at its primary source:
- Virtual nodes (Buehrer–Chellapilla; Karande et al.): PageRank, HITS, SALSA and
  neighbourhood-size estimates run "in time that depends on the size of the compressed graph"
  (§4.1.5, pp. 11–12). Mining costs O(m log m). Bicliques are frequent in web graphs; the
  survey gives no evidence for social graphs.
- Grammar compression (Maneth–Peternek): reachability in time linear in the grammar
  (§4.1.5, p. 12).
- Elias–Fano adjacency lists: skip to the next neighbour ≥ x in near-constant time, so
  "intersections of neighborhoods" are sublinear (§6.2.4, p. 27). No measurement given.
- k²-trees for BFS/DFS (Granskog–Striger, §8.2, p. 31): only the question is cited.
- Ligra+ (§8.2.1): parallel decode lowers memory pressure. No number.
- Dense-subgraph plus k²-tree or WebGraph+LLP (Hernández–Navarro, §4.1.5, p. 12):
  "outstanding compression ratios and performance of graph accesses". No number.
Left out: any comparison under a memory budget; any kernel timing; social graphs in input
order; byte-aligned SIMD codecs (Stream VByte, SIMD-BP128 are not in the survey at all).

**Limits.** The authors: lossy schemes are out of scope. Ours: the survey sorts by community,
not by access cost, so it cannot rank schemes for scans or traversals. It stops in 2019, so it
misses later analytics-on-compressed-data work. Several categories (RDF dictionaries, De
Bruijn graphs, meshes, chemistry, VLSI, terrain) have no bearing on a general graph engine.

**Takeaways for Everygraph.** Families of the taxonomy that the `.eg` design does not cover
(Everygraph covers gap encoding, a variable-length byte code, Elias–Fano offsets, and
relabeling as planned opt-in compaction):
1. Reference encoding with copy lists or copy blocks, and interval encoding (§3.1.2, §4.1.4).
   Evidence of value for kernels: scan speed only (WebGraph lazy iteration); random access gets
   slower with chain length. See card `boldi-2004-webgraph`.
2. Huffman degree encoding and entropy coding of gaps (§3.1.2, §4.1.1). Size only.
3. k²-trees (§4.1.3, §5.2). Size and in/out-neighbour queries; no kernel evidence.
4. Text and grammar schemes: CSA, Re-Pair, grammar rules (§4.1.2, §4.1.5). Reachability
   claim only.
5. Hierarchical schemes: supernodes, virtual nodes, dense subgraphs (§4.1.5, §8.1). The only
   family with a claim of kernel time proportional to compressed size (PageRank-type
   kernels). It changes the graph seen by the kernel, so results need a transform back.
6. Succinct structures for restricted classes (§6, Tables 2–4). Not applicable: social and
   web graphs are not planar or k-page with small k.
7. Bitmap-based schemes (§5.1, DEX) and Bloom filters (§4.3.1). Size only.
8. Problem-aware compression (§10.1: Shrink, Fan et al. for reachability and pattern queries).
   Query-specific; no general kernels.
9. Dynamic and streaming compression (§10.2–10.3). Out of Everygraph's static scope today.
10. Implicit labeling schemes (§9.2). Theory only.
Only family 5, and the Elias–Fano skip for intersections, carry any claim of value for
analytics kernels beyond size; both are claims, not measurements, in this source. Where it
would go: none directly; snowball to Karande et al. (virtual nodes) and to a
compressed-analytics line (for example CompressGraph) before any ADR. Cheapest test for
family 5: count on orkut and twitter-sym how many edges a greedy biclique miner collapses
(edges removed / m). Below about 10 %, drop it. Risk: virtual nodes change degree-based
kernels (k-core, triangles) and need exact back-transforms to keep D14 bit-identical results.

**Safe claims and do-not-claim.** Citable as a map: a taxonomy of about
450 lossless graph-compression works by area, technique and feature (Fig. 1, §3), with no
measurements of its own. It does not cover Stream VByte or SIMD-BP128. Do not claim: any
speed or size from this survey; its kernel claims (virtual nodes, grammar reachability,
Elias–Fano intersections) are second hand and must be cited at their primary sources.

**Citation leads.** Karande et al., Buehrer–Chellapilla,
Hernández–Navarro, Maneth–Peternek (queue). New: Granskog–Strigér, "A comparison of search
times on compressed and uncompressed graphs" (ref. [207], §8.2), the only kernel-on-k²-tree
lead; Claude–Navarro, "Fast and compact web graph representations" (TWEB 2010). Citer in this
review: chen-2023-compressgraph.

**Decision proposed.** monitor. The survey is a map with no numbers. It shows no family that
Everygraph lacks with measured value for scans or traversals under a memory budget. The two
leads (virtual nodes; Elias–Fano skips) need their primary sources.

## besta-2018-loggraph

```yaml
title: "Log(Graph): A Near-Optimal High-Performance Graph Representation"
authors: Maciej Besta, Dimitri Stanojevic, Tijana Zivic, Jagpreet Singh, Maurice Hoerold, Torsten Hoefler
year: 2018
venue: PACT 2018 (27th Int. Conf. on Parallel Architectures and Compilation Techniques), pp. 1–13
doi: 10.1145/3243176.3243198
arxiv: 2010.15879
record: crossref:10.1145/3243176.3243198; arxiv:2010.15879 (journal_ref PACT'18)
fulltext: https://arxiv.org/abs/2010.15879 (v1, full version)
local: /home/tux/graphlab/papers/storage/2018-besta-loggraph.pdf sha256:bc008791ac991c3073b4062fae48f05b82b46af995d9dcdc40497477a5529408
code: http://spcl.inf.ethz.ch/Research/Performance/LogGraph (not fetched)
read: partial
read_parts: [abstract, §1, §2 (Table 1), §3.1–3.8 incl. Listings 1–2, §4.1–4.5, §5.1–5.3.1, §5.6, §6, §7.1–7.6 text and key-insight paragraphs, §8.1–8.3 opening; figures 6–15 not read value by value; Appendix §10 not read]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, shun-2015-ligraplus]
cited_by: [versari-2021-zuckerli]
```

**Problem and contract.** Shrink the adjacency array (offsets O, adjacency A, weights) toward
storage lower bounds while keeping decode cheap, for GAPBS kernels (BFS, PR, SSSP, BC, CC,
TC) on shared and distributed memory.

**How it works.** Three families (§2, Fig. 2).
- Fine elements (§3): fixed-width ids, ⌈log n⌉ bits globally (LG-g) or ⌈log max(Nv)⌉ per list
  (LG-l, width stored next to the offset); "fixed-size gap encoding" codes all gaps of a list
  with the width of its largest gap (LG-l-gap, §3.7). An edge is read with one load and
  `bextr` (Listing 2). A greedy relabeling (Listing 1) lowers per-list maxima.
- Offsets (§4): O as a bit vector over blocks of A with select; succinct bvSD (Elias–Fano),
  bvEN, and plain/interleaved vectors via sdsl-lite.
- Adjacency (§5): permuter + transformer model. RB (recursive bisection + varint gaps), BRB
  (binary hierarchical labels), DMf/DMd (degree-descending relabel, then varint labels or
  varint differences, §5.6).

**Results, with their conditions.** Piz Daint XC40/XC50 and a 2×Xeon E5-2667 v3 node; SNAP,
KONECT, DIMACS, WebGraph datasets and Kronecker graphs (§7.1). Results are in figures read
only through the text.
- Fine elements: 20–35 % smaller than a 32-bit adjacency array, at GAPBS speed or faster
  (§1, §7.2.2); LG-l-gap ≈35 % below LG-l; relabeling adds 1–4 % (ork 0.614 → 0.604 GB, §7.2.4).
- Offsets: succinct vectors cut O by >90 % and match offset arrays for T ≥ 4 threads; bvSD
  fastest for T ≤ 4 among vectors; zlib 20 % smaller but orders of magnitude slower (§7.3.6–8).
- Adjacency: DMd "closely matches WebGraph" in size on tw, fr, ljm; up to 2× slower than raw
  for BFS/PR and >3× faster than a C++ proof-of-concept of WebGraph (§7.4.3, §7.5.1).
Counted: kernel time with warm-up excluded (first 1 %). Left out in what was read: absolute
bits/edge per graph in text, the WebGraph parameters and orders used, and decode cost alone.

**Limits.** The authors: BRB is 2–2.5× slower to resolve Nv (§7.4.2). Ours: "20–35 % below a
32-bit array" means roughly 21–26 bits/entry, above codec 0's 16–18. The WebGraph speed
baseline is the authors' own C++ re-implementation. The DMd-matches-WebGraph size claim
conflicts with Zuckerli's reading of the same table ("does not achieve better compression
ratios", versari-2021-zuckerli §4.4, Appendix A); we cannot settle it without the figure values.

**Takeaways for Everygraph.**
- Codec 0: no change. Fixed-width per-list packing is a census candidate already (m1-16
  "bit packing"); Log(Graph) gives no number that beats byte codes on size.
- Offsets: confirms Elias–Fano offsets cost nothing in parallel kernels (T ≥ 4). Everygraph's
  two EF sequences are in line; a single-thread point-query cost remains (Log(Graph) saw bvSD
  slower than plain arrays only at low T). Cheapest test: random offset lookups, EF against a
  plain u64 array, 1 and 16 threads (part of the m2-03 point-query trigger in ADR 0004).
- Degree-descending relabel (DM) is a cheap order to add to the m1-16 census orders.

**Safe claims and do-not-claim.** Safe: "Log(Graph) reports 20–35 % storage reduction over
a 32-bit adjacency array with GAPBS-level speed by fixed-width ids (Besta et al. 2018, §7.2)";
"succinct offset vectors match offset arrays at ≥4 threads (§7.3.8)". Do not claim: that
Log(Graph) matches WebGraph's compression (disputed; figure-only), or any bits/edge value.

**Citation leads.** Blandford et al. SODA 2003 (RB); sdsl-lite; Besta–Hoefler compression
survey (carded); Log(Graph) code.

**Decision proposed.** monitor; add DM (degree-descending) order to the m1-16 census as a cheap
extra order.

## boldi-2004-webgraph

```yaml
title: "The WebGraph Framework I: Compression Techniques"
authors: Paolo Boldi, Sebastiano Vigna
year: 2004
venue: WWW 2004, pp. 595–602
doi: 10.1145/988672.988752
record: openalex:W1994727615; crossref:10.1145/988672.988752
fulltext: https://vigna.di.unimi.it/ftp/papers/WebGraphI.pdf
local: /home/tux/graphlab/papers/storage/2004-boldi-webgraph.pdf sha256:919c0ac0313924f112668bc971e303924ce1b5a970120dfc55b67d5a2fced5b4
code: https://github.com/vigna/webgraph-rs @ e143cbc8f08e7f2e2fa3d604544e159c2bb674f9 (Apache-2.0 OR MIT) — current Rust heir, read for flags only
read: full
read_parts: [§1–8, Tables 1–8, Fig. 1–2]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [barik-2020-vertexreordering, besta-2018-compressionsurvey, brisaboa-2009-k2trees, carmona-2026-k2treedfs, chen-2023-compressgraph, koohiesfahani-2024-paragrapher, koohiesfahani-2025-pgfuse, li-2025-graphar, mehrotra-2024-graphbenchsok, webgraph-rs-2026, xu-2024-laconic, zhang-2025-frontorder]
```

**Problem and contract.** Lossless in-memory representation of a directed web graph and its
transpose, with sequential scan and random access to successor lists. Nodes are numbered in
lexicographic URL order. Successor lists are sets (sorted, no duplicates); original link order
is lost (footnote 2, p. 597).

**How it works.** Per node x (Table 6, p. 598): outdegree d; reference r ∈ [0, W] to a previous
list S(x−r); a copy list coded as copy blocks (run lengths of the copy bits, last block
implied); extra nodes split into intervals of length ≥ L_min (left extreme as gap from the
previous right extreme minus 2, length minus L_min) and residuals as gaps (first residual
relative to x through ν(z) = 2z or 2|z|−1). All integers use instantaneous codes; residuals use
ζ_k codes (ζ_3 in Table 7). Parameters: window W, maximum reference chain R, L_min. Offsets are
bit offsets, kept for every J-th node; outdegrees of a J-block are stored at the block start so
skipping needs no recursion (§5). Lazy iterators merge intervals, residuals and the masked
reference iterator, so no referenced list is expanded (§6).

**Results, with their conditions.** Java, 2.4 GHz Pentium, 512 MiB RAM, one thread, two web
crawls only (.uk 18.5 M pages / 300 M links; WebBase 118 M / 1 G).
- Size (Table 7, L_min = 3, ζ_3): .uk W=7: R=∞ 2.22 bits/link, R=3 3.00, R=1 3.46; W=1, R=1
  5.05. Transpose W=7: 1.98 / 2.10 / 2.22. WebBase W=7: 3.08 / 3.74 / 4.17; transpose 2.89 /
  3.10 / 3.28. So R=∞→R=1 costs +56 % on .uk but only +12 % on its transpose: the transpose
  lives on intervals, the graph on references.
- Average reference chain at R=∞ is 171–199 lists (.uk), 85–120 (WebBase).
- Access time per link (Table 8, .uk): sequential 198 ns (R=∞), 206 (R=3), 233 (R=1). Random
  access with J=1: 31 237 ns (R=∞), 611 (R=3), 442 (R=1). Random / sequential = 158×, 3.0×,
  1.9×. Transpose R=3: 342 vs 171 ns (2.0×). J=4 offsets (4× smaller offset array) add 18–45 %.
- Compression speed (footnote 2, p. 599): 111 000 nodes/s at W=1, 54 000 at W=7.
Left out: any ablation of intervals alone or references alone; any non-web graph; any order
other than URL order; decode cost in CPU cycles; cold cache; the effect of the code choice
(only ζ_3 reported).

**Limits.** The authors: Java timings, maybe 2× slower than C; comparisons with LINK and
others are across languages and machines. Ours: the gains rest on URL-order locality and
similarity. Social graphs in input order have neither; the paper gives no evidence for them.
Bit-granular codes decode one integer at a time, with branches.

**Takeaways for Everygraph.**
- Point-query cost. WebGraph's own random access is 1.9–3.0× its sequential access at R ≤ 3.
  Everygraph's compressed point queries are 2.1–2.5× slower than raw CSR with no references
  at all. Adding references would multiply the decode work of a point query by up to R+1
  lists. Any copy scheme in `.eg` must cap R at 1–3 and must count the chain in the ADR 0004
  point-query trigger.
- Intervals are cheap to test. They fit the per-node record without cross-list state, so they
  keep D14 and random access intact. Where: `docs/spec/eg-adjacency.md` (a run token). Helps
  only when runs of consecutive ids are common, which needs a locality order (Leiden-DFS or
  BP, `9f0476a5d069:lab/m1-09-hierarchy-order`).
- References and copy blocks: they need W previous lists at decode time and break the
  "no list depends on another" property of `.eg`. Batched decode for scans can keep a
  window; random access cannot.
- Cheapest falsifiable test (offline, no format change): on lj, orkut, twitter-sym and
  Friendster, in input order and in the planned BP order, count (a) entries inside runs of ≥ 4
  consecutive ids and (b) entries coverable by the best previous list within W = 7 under
  R = 1. If (a)+(b) < 15 % of entries in the orders Everygraph will ship, drop both ideas.
- Licence: webgraph-rs is Apache-2.0 OR MIT; the format is documented; reimplementation is
  allowed. No C/C++ needed.

**Safe claims and do-not-claim.** Citable, with conditions (Java, one thread,
2004 Pentium, two URL-ordered web crawls): .uk at W = 7, L_min = 3, ζ_3 is 2.22 bits/link
at R = ∞ and 3.46 at R = 1 (Table 7); random access at J = 1 costs 1.9× sequential at
R = 1 and 158× at R = ∞ (Table 8). Do not claim: these sizes for social graphs or for any
order other than URL order, or that references are cheap for random access.

**Citation leads.** Boldi–Vigna, "Codes for the World Wide Web"
(Internet Math. 2005) and "The WebGraph framework II" (DCC 2004) for ζ codes; LLP, Zuckerli,
"WebGraph: the next generation" (queue). Most paper cards of this review cite it (see
`cited_by`); it is the hub of the local citation graph.

**Decision proposed.** experiment (measurement only, as above). Adopt nothing until the
coverage numbers exist for social graphs in shipped orders.

## boldi-2011-llp

```yaml
title: "Layered Label Propagation: A MultiResolution Coordinate-Free Ordering for Compressing Social Networks"
authors: Paolo Boldi, Marco Rosa, Massimo Santini, Sebastiano Vigna
year: 2011
venue: WWW 2011 (Proceedings of the 20th International Conference on World Wide Web), pp. 587–596
doi: 10.1145/1963405.1963488
arxiv: 1011.5425
record: crossref:10.1145/1963405.1963488
fulltext: https://arxiv.org/abs/1011.5425 (v2, 14 Oct 2011)
local: /home/tux/graphlab/papers/storage/2011-boldi-llp.pdf sha256:d22dc46362d7c94320abddeab399515d3c9e152b5ae735132364565c697f55dd
code: LAW WebGraph (Java, GPL, per §3); Rust port in webgraph-rs (see webgraph-rs-2026), used by m1-09 through webgraph-cli 0.5.0
read: full
read_parts: [§1–9, Algorithm 1, Tables 1–8, Fig. 2 caption, footnotes 7, 20–23]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, apostolico-2009-bfscompression]
cited_by: [arai-2016-rabbitorder, dhulipala-2016-bp, webgraph-rs-2026, fontana-2024-webgraphrs]
```

**Problem and contract.** Find a node numbering that minimises BV bits per link
(WebGraph) on social networks, which have no URL order. The ordering must be
"coordinate-free": nearly the same result from any start order (§2). Lossless; the graph
is unchanged up to the permutation.

**How it works.** Base clusterer: Absolute Potts Model label propagation (APM, Algorithm
1): a node takes the neighbour label maximising k_i − γ(v_i − k_i), where k_i is the count
among neighbours and v_i the global label volume; random update order per round (§5).
LLP (§6): precompute APM labellings for γ ∈ {0} ∪ {2^−i, i = 0..K}; then iterate: pick γ_k
at random from that set, and re-sort nodes by (old position of the cluster's leader, old
position of the node). Clusters at all resolutions are thus nested into one order. Parallel
by task decomposition over node chunks (§7). Memory: 3n integers plus the graph (§9);
"possible in principle" without the graph in RAM at O(n log n) cost (footnote 21).

**Results, with their conditions.** BV with window 7, no intervalisation, reference
chains ≤ 3 (footnote 20). 2× Xeon X5660, 24 cores, 128 GB (§9). From the natural
(publisher) order, Table 6: LiveJournal 14.35 → 10.95 bits/link (−24%; our arithmetic),
Hollywood 15.20 → 5.17 (−66%), Flickr 13.87 → 8.90 (−36%), Amazon 16.92 → 9.12 (−46%);
web graphs in URL order gain less: uk 2.75 → 1.80 (−35%), indochina 2.19 → 1.68 (−23%),
eu 5.24 → 3.88 (−26%). LLP beats BFS by 25% on average (§9). From a random start (Table
7) results are within ~1–6% of Table 6, which shows coordinate-freedom. Random ids cost
+64% on LiveJournal against natural (23.50 vs 14.35, Table 6; our arithmetic) and 9–10×
on URL-ordered web graphs. Multiresolution beats the best single γ by 3–26% (Table 2).
Average gap cost (mean log2 gap) correlates 0.9681 with bits/link; mean log2 distance
only 0.1742 (§9, Fig. 2). Speed: ~80 M arcs/s per APM iteration, ~0.8 M arcs/s overall
with "typical settings" (§9). No kernel timings. No determinism claim.

Reorder time (our arithmetic, labelled): LiveJournal 79 M arcs at 0.8 M arcs/s ≈ 100 s on
24 cores (2011 Java). m1-09 measured webgraph-cli LLP at 64 s (lj) and 361 s (orkut) on 16
threads of a loaded 7950X (`9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md`, reorder cost
table). Rabbit Order reports ~70 min for LLP on webbase, 1 G edges (arai-2016-rabbitorder,
§IV-B).

**Limits.** Authors: no optimal γ in theory; compression only, BV only; social graphs stay
harder than web graphs (§9). Ours: (a) the update order and γ sequence are random; the
output is deterministic only with a fixed seed and a sequential or schedule-independent
update (the paper does not discuss it; webgraph-rs takes a seed, as m1-09 used). (b) Our
codec gains less than BV from the same order: m1-09 measured LLP −14.8% (lj) and −14.2%
(orkut) codec 0 bits against −24% and −26% BV, because Stream VByte has no
sub-byte gaps and no copy lists. (c) Time grows with the number of γ values; no budget
story. (d) No kernel speed data; Rabbit Order's Fig. 8 shows LLP-ordered PageRank close
to Rabbit's (against random).

**Takeaways for Everygraph.**
- The log-gap rule (§9, correlation 0.968) is now confirmed on our codec at 0.998–1.000
  (m1-09). It justifies a gate in `compact --order` (m2-24): apply a candidate order only
  if its log-gap cost beats the input's. Already in the m2-24 text; no change.
- LLP is a reference arm, not a product order: it needs γ sampling, many label-propagation
  passes and the whole graph in RAM. Our Leiden-DFS order is within 0.3 bits of LLP on lj
  and orkut (m1-09 size table) at seconds after Leiden. Keep LLP in the lab only, through
  webgraph-cli (Apache-2.0 OR MIT), never linked.
- Coordinate-freedom is a test we can copy cheaply: run each candidate order from the input
  and from a random start (m1-09 has the random arm). An order whose result depends on the
  input order hides the input's locality in its score.

**Safe claims and do-not-claim.** Safe: LLP cut BV bits/link by 24% on LiveJournal and
66% on Hollywood against the natural order (Table 6); mean log2 gap correlates 0.968 with
BV bits/link across their graphs and orders (§9). Do not claim: kernel speed-ups from LLP
(none measured here); that LLP is deterministic; that its BV gain carries over to a
byte-aligned codec (m1-09 shows about 60% of it).

**Citation leads.** Chierichetti et al. KDD 2009 (shingles, MLogA/MLogGapA); Safro and
Temkin 2010 (multiscale MLogA); Raghavan et al. 2007 (label propagation); Boldi, Santini,
Vigna 2009 "Permuting web and social graphs" (Gray order). Citers: BP (KDD 2016), Rabbit
Order, webgraph-rs.

**Decision proposed.** monitor: keep as the lab reference arm (webgraph-cli); no product
work. The log-gap gate it supports is already planned in m2-24.

## brisaboa-2009-k2trees

```yaml
title: "k²-trees for Compact Web Graph Representation"
authors: Nieves R. Brisaboa, Susana Ladra, Gonzalo Navarro
year: 2009
venue: SPIRE 2009 (LNCS 5721)
doi: 10.1007/978-3-642-03784-9_3
record: openalex:W1582690601; crossref:10.1007/978-3-642-03784-9_3
fulltext: https://users.dcc.uchile.cl/~gnavarro/ps/spire09.1.pdf
local: /home/tux/graphlab/papers/storage/2009-brisaboa-k2trees.pdf sha256:85509b573d96875bd7dc0a4a4f36b81df49e98840e8268a91cac9d6ecc5cd2db (text: /home/tux/graphlab/papers/storage/txt/2009-brisaboa-k2trees.txt)
read: full
read_parts: [§1–7, Fig. 1–3 incl. Tables 3(a), 3(b), 3(f)]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: [besta-2018-compressionsurvey, carmona-2026-k2treedfs, chen-2023-compressgraph, xu-2024-laconic]
```

**Problem and contract.** The k²-tree is a static, lossless, in-memory representation of the
adjacency matrix. It answers direct neighbours, reverse neighbours, a single edge, and range
queries with one structure (§2.1, §6). Out-lists come out sorted. There is no parallelism and
no external memory.

**How it works.** An MX-quadtree splits the matrix k×k at each level. One bit per node shows
whether a submatrix is non-empty. The upper levels form a bitvector T with rank support, and the
last level forms a bitvector L. child_i(x) = rank(T,x)·k² + i (Lemma 1). A row query goes down
k children per level, and a column query goes down the transposed k children (Fig. 2). A hybrid
variant uses k=4 at the top levels and k=2 below (§4). The worst-case size is
k²m(log_{k²}(n²/m)+O(1)) bits (§3.1). The paper describes a linear-time build from the matrix or
from adjacency lists with n cursors, in about the final size (§3.4). It gives no measured build
time or build memory.

**Results, with their conditions.** Machine: 2 GHz Xeon (8 cores), 16 GB, gcc -O9, single thread
(§5). Web graphs only: CNR, EU, Indochina, UK-2002. Space with a 5% rank overhead: 3.3–5.3 bpe,
4.22 on UK (§5.2). On EU, 2×2 gives 5.21 bpe with 2.56 µs per direct neighbour and 2.47 µs per
reverse neighbour. 4×4 gives 7.22 bpe with 1.47/1.42 µs (Table 3(b)). The time per neighbour is
measured by fetching the lists of *all* pages in random order, divided by m. So it is a full-scan
cost in random order, about 2.5 µs per edge in 2009. Whole list vs "Smaller" (Asano):
0.048 ms/page vs 2.34 ms/page on CNR (Table 3(f)). The baselines are WebGraph×2 and RePair×2,
which store graph plus transpose. Those are faster but larger (Fig. 3(d)).

**Limits.** Authors: no worst-case bound better than O(n) per row. The uniform-distribution
average is O(√m) (§3.3). Ours: (a) web graphs with URL order only. The space depends on clustering,
and social graphs with random-like ids get no measurement here. (b) No build time, so no
break-even can be computed from this paper. (c) A full scan at microseconds per edge is about
three orders of magnitude slower than a sequential CSR or Stream-VByte scan. That comparison
rests on general knowledge of CSR scans (about 1 ns per edge on current CPUs), not on this paper,
and the machines are 17 years apart.

**Takeaways for Everygraph.** (1) It is the only structure here where one copy serves both out- and
in-adjacency at the same cost (Table 3(b), direct ≈ reverse). It could replace a stored transpose
for *point* reverse queries on clustered graphs. (2) It is not a candidate for the kernel path:
PageRank-style full scans are microseconds per edge (but see carmona-2026-k2treedfs for a
depth-first layout that scans at about 9 ns per edge). (3) Pure Rust and wasm are easy:
bitvectors plus rank (sux-rs already has rank). The build is deterministic. Cheapest falsifiable
test: build a 2×2 k²-tree of twitter-sym and Friendster in input order (offline, 8 GB limit).
Compare bpe with the .eg out-list plus in-list bits per entry. If it is not below the sum, drop it.

**Safe claims and do-not-claim.** Citable, with conditions (2 GHz Xeon, one
thread, four URL-ordered web graphs): 3.3–5.3 bits per edge with a 5% rank overhead, and
direct and reverse neighbour lists at about the same cost, 2.56 and 2.47 µs per neighbour
on EU at 2×2 (Table 3(b)); those times are full scans in random order divided by m. Do not
claim: any build time or build memory (none measured), any result for social graphs, or a
comparison with CSR from this paper (the CSR figure in the card is our estimate).

**Citation leads.** Journal version: Brisaboa, Ladra, Navarro,
"Compact representation of Web graphs with extended functionality", Inf. Syst. 2014
(10.1016/j.is.2013.08.003), likely with build times. Claude–Navarro TWEB 2010 (the RePair
baseline). Citers here: besta-2018-compressionsurvey, carmona-2026-k2treedfs,
chen-2023-compressgraph, xu-2024-laconic.

**Decision proposed.** reject as primary storage. monitor as an optional reverse-index for
web-like, clustered graphs, pending the bpe test on our social graphs.

## carmona-2026-k2treedfs

```yaml
title: "Extended Depth-First Representations of k²-trees"
authors: Gabriel Carmona, Paolo Ferragina, Giovanni Manzini, Francesco Tosoni
year: 2026
venue: arXiv preprint; journal extension of Carmona, Manzini, "Depth First Representations of k²-trees", SPIRE 2025, LNCS, pp. 28–44, doi 10.1007/978-3-032-05228-5_4
arxiv: 2607.28136
record: openalex:W7171956788; arxiv:2607.28136
fulltext: https://arxiv.org/abs/2607.28136
local: /home/tux/graphlab/papers/storage/2026-carmona-k2treedfs.pdf sha256:c50efabde3b77b3ace8f5c9c5237f0d2f160d7098bd445f8714d4ac05e6685b0 (text: /home/tux/graphlab/papers/storage/txt/2026-carmona-k2treedfs.txt)
code: https://github.com/acubeLab/k2tree (EDF-1, CEDF), https://github.com/Yhatoh/k2tree (BP, CBP), https://github.com/Yhatoh/dfs-kdtree, https://github.com/Yhatoh/rpq-matrix (not cloned; licences not checked)
read: full
read_parts: [§1–7, Lemmas 1–7 (statements), Tables 1–8 in full, Tables 9–18 (text and headers), Figs. 1, 6, 7]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: []
```

**Problem and contract.** The paper studies static, lossless k²-trees (k=2) laid out depth-first,
so that whole-matrix operations scan memory in order. The operations are matrix-vector product
(SpMV, the PageRank kernel), matrix sum and matrix product. All are exact, on binary matrices,
in a single thread. A parallel version is future work (§7).

**How it works.** PDF (§4.1): the k² child bits of each internal node in DFS order. A
left-to-right scan of this bitvector gives SpMV in time linear in the structure. EDF (§4.2) adds
"skip" sizes for subtrees above τ = m_τ√N nodes, kept in a separate array, so a query can jump over
a subtree. EDF-1 also collapses all-ones submatrices. BP and CBP (§4.3, §5.1) use balanced
parentheses. CEDF and CBP (§5) find identical subtrees with a suffix array and LCP array over
(depth, 4-bit block) pairs, in linear time. They replace each repeated subtree with a pointer
(block 0000 plus array Rc). This "subtree grammar" is the k²-tree version of rule compression.

**Results, with their conditions.** Machine: Xeon Gold 6132 @ 2.6 GHz, 394 GiB. Time and peak
memory are measured with /usr/bin/time. SpMV is the mean of 100 runs (§6, §6.2). The paper does
not say whether loading is inside the timed part. Space (Table 3, bits per nonzero; web graphs
from LAW): UK-2005 (936 M edges) K2-TREE 2.89, EDF-1 2.02, CEDF 1.80. EU-2005 4.33/3.65/3.52.
AM-2008 (Amazon co-purchase, less clustered) 9.88/9.31/10.38. Wikidata relation matrices are
5.7–53 bpe (Table 4). Random matrices (only 1,000×1,000) are 13–34 bpe at densities 10⁻²–10⁻⁴
(Table 5). SpMV (Table 6): UK-2005 K2-TREE 23.93 s, EDF-1 8.54 s, CEDF 13.00 s. Our arithmetic:
that is 25.6, 9.1 and 13.9 ns per edge, single thread. On EU-2005, EDF-1 takes 0.31 s, or 16 ns
per edge. There is no CSR or WebGraph baseline. There are no neighbour or reverse-neighbour query
timings. There are no construction times. EDF-1 and CEDF have the lowest peak memory in matrix
sum and product (§6.6–6.7).

**Limits.** Authors: no layout wins every operation. K2-TREE is best on very sparse matrices
(§7). Ours: (a) SpMV at about 9 ns per edge, single thread, is likely several times slower than a
single-threaded CSR scan. This is our estimate: the paper has no CSR baseline. (b) No construction
time or construction memory, so the break-even cannot be computed. (c) The neighbour-query cost
of the DFS layouts is not measured. Single-entry access is "inefficient" in PDF (§4.1). (d) Web and
Wikidata only, with no social graphs, and no parallel code.

**Takeaways for Everygraph.** (1) A depth-first layout makes a full scan of a k²-tree sequential.
That closes much of the gap to CSR for SpMV (2.8× over level-wise on UK-2005). The scan is
direction-free, so one structure gives both A·x and Aᵀ·x. That is the only claim here that touches
our need to store out- and in-adjacency. (2) It is still unproven against CSR and on social
graphs, and it has no parallel version. Our kernels need per-vertex lists in parallel under D14.
(3) Pure Rust and wasm are easy, and the build is deterministic. Cheapest falsifiable test: extend
the test in brisaboa-2009-k2trees with a single-thread EDF-1 SpMV vs a single-thread .eg PageRank
iteration on twitter-sym, as an exploratory interleaved A/B.

**Safe claims and do-not-claim.** Citable, with conditions (Xeon Gold 6132,
one thread, mean of 100 runs, LAW web graphs): on UK-2005, EDF-1 is 2.02 bits per nonzero
and does SpMV in 8.54 s against 23.93 s for the level-wise k²-tree (Tables 3 and 6), about
9 ns per edge by our arithmetic. Do not claim: that it is competitive with CSR (no CSR
baseline), any construction time, any neighbour-query time, or any result for social
graphs or for parallel code.

**Citation leads.** Conference version: Carmona, Manzini, SPIRE 2025
(10.1007/978-3-032-05228-5_4). Tosoni et al., "Toward Greener Matrix Operations by Lossless
Compressed Formats", IEEE Access 2025 (10.1109/ACCESS.2025.3555119). Fariña et al. DFUDS
k²-tree and Arroyuelo et al. (queue). Code: github.com/acubeLab/k2tree.

**Decision proposed.** monitor. It is the best k²-tree scan result so far, but it has no CSR
baseline, no build cost, no social graphs and no parallelism.

## chambi-2016-roaring

```yaml
title: Better bitmap performance with Roaring bitmaps
authors: Samy Chambi, Daniel Lemire, Owen Kaser, Robert Godin
year: 2016
venue: Software: Practice and Experience 46(5)
doi: 10.1002/spe.2325
arxiv: 1402.6407
record: openalex:W2145195191; crossref:10.1002/spe.2325
fulltext: https://arxiv.org/abs/1402.6407 (v10, 15 Mar 2016)
local: /home/tux/graphlab/papers/r5-storage/2016-chambi-roaring.pdf sha256:9a30e699d91678a458fb399e9e91dde5b2b30cb2d5e86cf6d86ed89a95d83ee5
code: https://github.com/RoaringBitmap/RoaringBitmap (Java, Apache-2.0; not cloned)
read: full
read_parts: [§1–6, Alg. 1–4, Fig. 1–2, Tables I–II]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2016-simdintersect]
cited_by: [lemire-2016-roaring, lemire-2018-croaring]
```

Note: `papers/storage/2016-lemire-roaring.pdf` is a different paper (arXiv 1603.06549, run
containers; card `lemire-2016-roaring`). This one was downloaded from arXiv for this review.

**Problem and contract.** A compressed set of 32-bit integers with fast union, intersection,
membership, insert and delete. Exact.

**How it works.** The universe is cut into chunks of 2^16 values keyed by the top 16 bits
(§2). A chunk with ≤ 4096 values is a sorted array of 16-bit values; a denser chunk is a 2^16-bit
bitmap (8 KiB). Keys are a sorted array; lookup is binary search on keys, then a bit test or a
binary search (§3). Bitmap∩bitmap first counts with `popcnt`, then writes a bitmap or an array
(Alg. 3). Array∩array uses merge if sizes differ < 64×, else galloping (§4).

**Results, with their conditions.** Java 7, AMD FX-8150 3.6 GHz, one thread, in memory.
- Synthetic (Fig. 2, 10^5 ints, density 2^-10…0.5): Roaring 4–5× faster than WAH/Concise for
  AND; Java `BitSet` best on dense data, "> 10× slower" on sparse data.
- Real data (Table II, 100 pairwise ops, 200 sampled bitmaps): BitSet/Roaring time for AND is
  0.42 (CensusIncome, density 0.17) and 0.64 (Weather, 0.064), but 730 (Census1881, 0.0012)
  and 28 (Wikileaks, 0.0013). BitSet uses 2.9–3.5× Roaring's memory when dense, 42–55× when
  sparse. Roaring 8–23 bits/item at density ~10^-3 (Table I).
- Census 2000 (30 values per bitmap over 37 M): Roaring used 4× Concise's memory.
Left out: sorted arrays and hash sets (omitted "for simplicity", §5.1); iteration cost;
memory-allocation cost of BitSet clones counted inside the timing; multi-threading.

**Limits.** The authors: assumes density ≳ 0.1 %; below that "a bitmap is unlikely to be the
proper data structure" (§2). Ours: database bitmaps over universes ≤ 4.3 M, not graph
frontiers over 4–65 M nodes.

**Takeaways for Everygraph.** See `lemire-2018-croaring` for the frontier analysis. This paper
fixes the crossover: a plain bitset is about 2× faster than Roaring at densities ≥ ~6 %, and
Roaring wins by 1–3 orders of magnitude at ~0.1 %, where a bitset also costs ~40× the memory.

**Safe claims and do-not-claim.** Citable, with conditions (Java 7, one thread,
AMD FX-8150): on real data a Java `BitSet` takes 0.42–0.64 of Roaring's AND time at
densities 0.064–0.17 but 28–730× Roaring's time at density about 0.001 (Table II). Do not
claim: results against sorted arrays or hash sets (left out, §5.1), multi-threaded results,
or anything about graph frontiers.

**Citation leads.** Successors carded (lemire-2016-roaring,
lemire-2018-croaring). Rust `roaring` crate (software; licence and wasm build unchecked).

**Decision proposed.** defer (folded into `lemire-2018-croaring`).

## chavan-2026-parrcp

```yaml
title: "Speeding-Up Graph Algorithms via Parallel Randomized Clique Partitioning"
authors: Akshar Chavan, Sanaz Rabinia, Daniel Grosu, Marco Brocanelli
year: 2026
venue: IEEE TPDS 37(12):2793–2809
doi: 10.1109/TPDS.2026.3743036
record: crossref:10.1109/TPDS.2026.3743036
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2026-chavan-parrcp.pdf sha256:404eebd136b80523365ae5c6c983045ae090309293ce1ecd51c77a551c7b999b
code: https://github.com/aksharc2/parallelRandomCPGC (not cloned)
read: full
read_parts: [§I–VII, Algs. 1–2, Table I, Figs. 3–13 text]
retrieved: 2026-12-01
area: r5-storage
cites: [chen-2023-compressgraph, shun-2015-ligraplus, besta-2018-compressionsurvey]
cited_by: []
```

**Problem and contract.** Lossless restructuring of a (bipartite) graph: edge-disjoint
bicliques U×W are replaced by a new vertex z with edges U–z–W, so |U|·|W| edges become
|U|+|W|. Paths are kept; downstream kernels (Dinitz matching, APSP by BFS) map u–z–w back to
(u, w). Feder–Motwani's scheme, randomised and parallelised.

**How it works.** Right-side size k̂ = δ log n / log(2n²/m̂). Pick k̂ random vertices on the
right, take all their common neighbours as the left side, remove those edges, recompute k̂,
repeat while k̂ > 1 (Alg. 1). Par-RCP extracts many cliques per round (Alg. 2), with MPI on one
node. **Input is an adjacency matrix** (Alg. 1 input), so memory is O(n²) bits.

**Results, with their conditions.** Bridges-2, 2× EPYC 7742, 256 GB, 16–128 cores.
- Graphs: synthetic bipartite G(N, p) with **density 80–98%** and up to 65 K vertices per side
  (1.05 B edges); general G(n, p) at 60–70% density, 32 K vertices; R-MAT at 3.13–6.25%
  density (16–32 K vertices); five small SuiteSparse matrices (Table I).
- Edge reduction 2.3–4.62× on dense bipartite graphs (Figs. 3–4); about 2.95 on dense general
  graphs (Fig. 10); 1.44–1.54× on the sparsest R-MAT (Fig. 13).
- Speed-up over Seq-RCP up to 28.91× at 64–128 cores; over CPGR up to 89.35× (Figs. 7–9).
- Downstream: Dinitz matching 1.59× average, 2.06× best, restructuring included (Fig. 11);
  APSP-by-BFS on SuiteSparse 90.75× average, 213.34× best (cari: 251.34 s → 1.176 s) (Fig. 12).

**Limits.** No graph sparser than 3% density and none with more than 65 K vertices per side;
real social graphs have densities near 10⁻⁶ and millions of vertices, where an n² matrix does
not fit. δ must be tuned per graph; the cliques are random (no seed discussed), so G* differs
between runs. Distances on G* need the u–z–w = one hop rule in every kernel.

**Takeaways for Everygraph.** This changes synthesis § 3: Par-RCP is not "the lead most
likely to work on social graphs". It is built and tested for dense graphs, and its input
format excludes graphs of our size. Nothing to adopt.

**Safe claims and do-not-claim.** Safe: Par-RCP reduced edges 2.3–4.6× on synthetic
bipartite graphs of 80–98% density and 1.44–1.54× on R-MAT graphs of 3–6% density (Figs. 3,
4, 13). Do not claim: any result on sparse real-world graphs; deterministic output.

**Citation leads.** Feder–Motwani (STOC'91); CPGR (Chavan et al.); VMiner (see
`yang-2025-compactrep`).

**Decision proposed.** reject (dense-graph method; O(n²) input).

## chen-2022-corder

```yaml
title: "Workload Balancing via Graph Reordering on Multicore Systems (TPDS 2022); POSTER: Corder: Cache-Aware Reordering for Optimizing Graph Analytics (PPoPP 2021)"
authors: YuAng Chen, Yeh-Ching Chung
year: 2022
venue: IEEE TPDS 33(5):1231–1245; PPoPP 2021 poster pp. 472–473
doi: 10.1109/TPDS.2021.3105323 ; 10.1145/3437801.3441606 (PPoPP 2021 poster)
record: openalex:W3194406605; crossref:10.1109/TPDS.2021.3105323; crossref:10.1145/3437801.3441606 (poster)
fulltext: owner download of the TPDS paper (IEEE Xplore, Sapienza licence), 2026-11-30; poster not read
local: /home/tux/graphlab/papers/r5-storage/2022-chen-corder.pdf sha256:536374368907b0c041023973034db1477fef3d318342186a8b842e528722c7f5
code: https://github.com/yuang-chen/Corder-TPDS-21 @ c8f712d86d89fcb368efae0431c152d791e60ea4 (no licence file: all rights reserved, read only); clone /home/tux/graphlab/scratch/competitors/Corder-TPDS-21
read: full
read_parts: [TPDS §1–5, Eqs. 1–4, Tables 1–8, Figs. 6–11 text; code: README.md, main.cpp, global.hpp, order.hpp 47–60, 220–330 (Corder, fastCorder)]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, faldu-2019-dbg, wei-2016-gorder]
cited_by: [chen-2026-rebo, zhang-2025-frontorder, zhang-2025-hisorder]
```

**Problem and contract.** A lightweight order for partition-centric (GPOP) and vertex-centric
(Ligra, Polymer) frameworks. It aims at equal hot work per cache-sized partition. Results do
not change.

**How it works.** (Paper §3; code `order.hpp:270–330`.) Hot = out-degree above the average.
The id space is cut into partitions of L2 size (1 MB = 256 K vertices); each partition gets
the next ceil(hot/partitions) hot vertices, then cold vertices in input order. Inside a
partition hot vertices come first. O(n), degrees only; deterministic for a fixed partition
size. The paper's metric Locality-Skew(20%) is the share of degree sum in the heaviest 20% of
partitions (Table 6).

**Results, with their conditions.** 2× 10-core Xeon (1 thread per core, 20 threads), 1 MB L2,
13.75 MB LLC, 256 GB; GPOP with 1 MB partitions; mean of 5 runs; baseline = original order;
seven graphs (live, wiki, pld, twitter, mpi, kron, urand); kernels PR, PR-Delta, CC, SSSP,
BFS, Parallel Nibble; root = the highest-degree vertex.
- Corder: up to 2.59×, on average 1.45× over the original order on skewed graphs (abstract,
  Table 5); never slower except slightly on urand.
- **Degree orders slow down in GPOP**: average slowdowns HC 1.09×, FBC 1.37×, DBG 1.43×,
  Sort 1.54× (Finding 1). Random order sometimes beats Corder (PageRank on wiki; mpi 1.74 s
  → faster despite 3× the L2 misses) (Finding 2, Table 7).
- Regression of speed-up on critical-thread time, L2 misses and memory accesses: weights
  0.87 / 0.27 / −0.16 on PageRank, 0.92 / 0.05 / 0.08 on all kernels (Eqs. 3–4): the gain is
  load balance.
- On PCPM, Ligra, Polymer and NUMA-Ligra (PageRank, Fig. 11) Corder never slows skewed graphs
  except live on NUMA-Ligra; on Ligra HC, FBC and DBG "oftentimes deteriorate" (§4.7).
- Reorder overhead (Table 8): mapping 0.017–0.393 s, composing 0.000–0.271 s (s); 0.284
  PageRank iterations to repay on average; DBG 0.175; Gorder > 1,000 (> 1 h on 5 graphs).

**Limits.** One machine and one partition size; the slowdowns of HC, FBC and DBG come from
coarse static partitions (256 K vertices per task) and may not hold with fine dynamic
scheduling. Corder raises inter-partition edges and memory traffic (Fig. 8).

**Takeaways for Everygraph.** Confirms and sharpens the earlier card: the benefit of a
degree-class order depends on the scheduler's grain. With coarse per-thread partitions,
packing hubs together creates a critical thread and degree orders lose 1.09–1.54× on
average; spreading hubs (Corder) or even random ids can win. This is a second source against
reading Faldu's DBG gain as general (synthesis T14). For us the lever is the kernel scheduler
(work-weighted chunks), not the stored order. Cheapest test: m1-09's `dbg` arm on Friendster
PageRank with 1, 4 and 16 threads and two chunk sizes.

**Safe claims and do-not-claim.** Safe: in GPOP on a 20-core Xeon, HC, FBC, DBG and degree
sort were on average 1.09–1.54× slower than the original order, Corder 1.45× faster (Table 5,
Finding 1); a regression attributes the speed-up mainly to the critical thread's time
(Eqs. 3–4); the order costs about 0.3 PageRank iterations (Table 8). Do not claim: that degree
orders are slow in vertex-centric frameworks with dynamic scheduling.

**Citation leads.** VEBO (PPoPP'19); PCPM (IPDPS'18); Syze (TPDS 2023); Rebo (carded).

**Decision proposed.** reject the m1-09 `corder` arm; move the load-balance lever to the
kernel scheduler (thread-count check above).

## chen-2023-compressgraph

```yaml
title: "CompressGraph: Efficient Parallel Graph Analytics with Rule-Based Compression"
authors: Zheng Chen, Feng Zhang, JiaWei Guan, Jidong Zhai, Xipeng Shen, Huanchen Zhang, Wentong Shu, Xiaoyong Du
year: 2023
venue: SIGMOD 2023 (Proc. ACM Manag. Data 1(1), Article 4)
doi: 10.1145/3588684
record: openalex:W4380433106; crossref:10.1145/3588684
fulltext: https://people.iiis.tsinghua.edu.cn/~huanchen/publications/compressGraph-sigmod23.pdf (co-author Huanchen Zhang's page; publisher version)
local: /home/tux/graphlab/papers/r5-storage/2023-chen-compressgraph.pdf sha256:9093095aa77d2a1593deb029f23f31c1566508dcedfd8615e880924753d077e6 (text: /home/tux/graphlab/papers/r5-storage/txt/2023-chen-compressgraph.txt)
code: https://github.com/ZhengChenCS/CompressGraph @ 70a8b761842f2d6999fc7cce98aeb6d75e24ff0e (MIT); clone at /home/tux/graphlab/scratch/competitors/compressgraph
read: full
read_parts: [§1–8 text, Table 1, Listing 1, Alg. 1, Figs. 13–15 text (Figs. 11–12 bars not read value by value), README.md, docs/batch-compression.md, src/compress.cpp (head), src/apps_ligra/{pagerank,bfs,sssp,triangle}.cpp]
retrieved: 2026-12-01
area: r5-storage
cites: [besta-2018-compressionsurvey, boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: [koohiesfahani-2024-paragrapher, koohiesfahani-2025-pgfuse, xu-2024-laconic]
```

**Problem and contract.** CompressGraph runs kernels directly on a grammar-compressed adjacency
list. A repeated neighbour sequence becomes a rule, and a rule is a virtual vertex. The edge types
are v2v, v2r, r2v and r2r. The user gives one operation per edge type and one condition per element
type (§3.2). Results are exact for the kernels shown (correctness sketch §3.2 and §4.3), and the
paper names no approximation. BFS gives exact levels because r2v and r2r edges do not add 1
(Listing 1). The repository SSSP does the same (`src/apps_ligra/sssp.cpp:11,29`). The repository
BFS is plain Ligra BFS with parent pointers (`bfs.cpp:7,11`). There a parent can be a rule id, so
the tree is not the original BFS tree. Weighted graphs need aggregate weights per rule edge
(sum, min, max, avg) and a `src_root` record (§5). Their SSSP evaluation used random weights and
gave 27.52% space saving (§6.6).

**How it works.** Compression (§5): it sorts each list, puts one unique separator per vertex, and
runs a TADOC/Sequitur-style digram grammar over the whole concatenated text. This is serial and
O(V+E). The original repo compressor is Re-Pair with a heap and a hash table (`src/compress.cpp`).
A rule filter then removes rules with (freq−1)(len−1)−1 ≤ 16. Kernels (§4): "two-level traversal".
A rule is processed once per traversal and its result is reused by every parent. Traversal is
synchronization-free across levels, with a corrective step for distance kernels (§4.3). On GPU,
in-edges let each rule pull, which avoids atomics (§4.4). In the CPU code, PageRank first pushes
p/deg from real vertices into rules and real vertices. Then it pushes the rule sums down, one rule
depth at a time, with atomic `writeAdd` (`pagerank.cpp:16,23–31,115–116`). The work per iteration
is the compressed edge count, not |E|. A 2026 commit adds exact parallel batch compressors for CPU
and CUDA. They do L/R pair rounds with a minimum frequency of 16 and 12 rounds. The docs say they
are deterministic and that CPU and GPU give the same output (`docs/batch-compression.md`).
`src/apps_ligra/triangle.cpp` is a third-party extension. It marks rule ids as neighbours without
expanding them (`triangle.cpp:18–19,48`). So it looks wrong for graphs with rules. We did not run it.

**Results, with their conditions.** Machine: i9-10900X (10 cores, 20 threads), 128 GB, RTX 3090
(§6.1). Datasets (Table 1): 11 web or host graphs plus one social graph, hollywood-2009. Compression
ratio γ = adjacency-list size / compressed size. The Size column is about 7.6 bytes/edge
(sk-2005: 14.9 G for 1.95 G edges). γ goes from 2.15 (gsh-2015-host) to 6.77 (uk-2007-05@1M).
*hollywood-2009* (social, co-star cliques, favourable) has γ = 2.39, with 2.1 M rules for 114 M
edges. Its redundancy ratio is 57.8%, against 85.3% for sk-2005 (§2.2). CC throughput is
1.69×10⁷ edges/s at 8.81 bpe (Fig. 13, average over the datasets). Speed-ups are 1.97× vs Ligra+
on CPU and 3.95× vs Gunrock on GPU. For the four largest graphs the GPU baseline is GraphBIG,
because Gunrock ran out of memory (§6.2). PR and HITS gain the most. Compression time is excluded
from the speed-ups. The paper argues amortization over many users (§6.6, "Application scope").
Compression time: the paper says only "31.29% shorter than Ligra+" (§6.6) and gives no absolute
numbers. Laconic measured CompressGraph on the same graphs at 690 s on uk-2007-05 vs Ligra+ 605 s
(xu-2024-laconic, Table 4). It also measured CompressGraph's peak memory at 65.4 GB for a 28.65 GB
graph (Laconic Table 2). The two papers disagree. The repo docs give a batch-CPU run on Reddit
(115 M edges, 20 threads, i7-12700K): 2.64 s, which removed 40.09% of the stored entries.
Composition: the rule output is a normal CSR, so WebGraph can code it further. The combined bpe is
"the smallest" in Fig. 13, but the text gives no number.

**Limits.** Authors: optimal grammars are NP-hard. Rule length and frequency thresholds trade space
against speed, and they pick them with a learned MLP (82.5% accuracy) (§6.5). Ours: (a) one social
graph only, a favourable one. There is no twitter, Friendster or random-id graph. (b) Atomic float
adds and the changed summation order make PageRank bits depend on thread schedule and on the rule
set. (c) Kernels with set semantics (triangles, k-core, Leiden) need rule expansion. The
paper does not cover them. (d) The baseline is Ligra+ (byte codes), not raw CSR.
Break-even (our arithmetic): N = T_c / (T_base·(1 − 1/s)). With Laconic's T_c = 690.43 s for
uk-2007-05 and s = 1.97, N ≤ 1 needs a Ligra+ kernel run of ≥ 1,403 s. The paper gives no
absolute kernel times, so N per kernel cannot be computed.

**Takeaways for Everygraph.** It is the same idea as xu-2024-laconic, and the same decision
applies. (1) It belongs to an ADR on a rule tier, not to the codec spec. (2) It helps for
sum/min/or push or pull kernels (PageRank, BFS distances, WCC, SSSP) on graphs with repeated
sorted sub-sequences. (3) D14: PageRank would need a fixed rule set per dataset and a fixed
reduction order (pull through in-rules, level by level) to stay deterministic. Its bits would
still differ from the plain tier. (4) The new batch compressor (OpenMP, deterministic, about
2.6 s per 10⁸ edges in the repo docs) is the cheapest instrument for the test in
xu-2024-laconic. Run it offline on twitter-sym and Friendster under an 8 GB limit, and count
the removed entries. Pure Rust and wasm: feasible, nothing to reuse (MIT C++).

**Safe claims and do-not-claim.** Citable, with conditions (i9-10900X, 20
threads; 11 web or host graphs and hollywood-2009; compression time excluded): mean
speed-up 1.97× against Ligra+ on CPU and 3.95× against Gunrock on GPU (§6.2); compression
ratio 2.15–6.77 against an adjacency list of about 7.6 bytes per edge (Table 1). Do not
claim: speed-ups against raw CSR, results for social graphs with random-like ids, an
absolute compression time (the paper gives none; Laconic measured 690 s on uk-2007-05),
or deterministic PageRank (atomic float adds).

**Citation leads.** TADOC: Zhang et al., "Efficient document
analytics on compressed data", PVLDB 2018 (10.14778/3236187.3236203), the grammar method it
reuses. Citers in the queue: Par-RCP, space-efficient compact representations (ICDE 2025),
rule-graph updates, C²graph. Citers here: xu-2024-laconic, koohiesfahani-2024-paragrapher,
koohiesfahani-2025-pgfuse.

**Decision proposed.** monitor. The gains are kernel-only, vs Ligra+, on web graphs. The one social
graph is a clique-rich co-star graph. The compression-time claim conflicts with Laconic's
measurement.

## chen-2026-rebo

```yaml
title: "Rebo: Locality-Aware Graph Processing via Reordering and Blocking"
authors: YuAng Chen, Yeh-Ching Chung
year: 2026
venue: IPDPS 2026 (pp. 1037–1049)
doi: 10.1109/IPDPS65963.2026.00088
record: openalex:W7166723191; crossref:10.1109/IPDPS65963.2026.00088
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2026-chen-rebo.pdf sha256:b33bfe221939d0a6d664c6ba48382fb83f07f7c90191c37e4fe251f60d6879ef
code: https://github.com/yuang-chen/Rebo-IPDPS26 @ 2103a47194a44ce145ecc3f81e3a627d79641616 (2024-12-23; no licence file: read only); clone /home/tux/graphlab/scratch/competitors/Rebo-IPDPS26
read: full
read_parts: [§I–VII, Algs. 1–4, Tables I–IV, Figs. 1–8 text, artifact appendix; code: README.md, rebo/reorder.hpp 1–208, rebo/divide.hpp 1–60, app/mix.cpp]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, chen-2022-corder, faldu-2019-dbg, wei-2016-gorder, arai-2016-rabbitorder]
cited_by: []
```

**Problem and contract.** Pull PageRank, SpMV, BFS and CC on power-law graphs on a multicore
CPU. A degree-class order splits the matrix into dense, sparse and empty regions; the dense
region is cache-blocked. Results are those of the kernels (PageRank in float or double).

**How it works.** (§IV; the paper matches the code read earlier.) Hot: in-degree above the
average (factor ε = 1 is best, Fig. 8b). Cold: not hot, with an out-edge to a hot vertex.
Frozen: the rest. Ids hot, cold, frozen; input order kept inside each class. The dense
submatrix (hot+cold rows × hot columns) holds 85% of non-zeros on average on power-law graphs
in 2–11% of the matrix area (§V-B, C); it is split into 256 KB blocks, and a block-column
with more than twice the average non-zeros is halved until it is not (§IV-B). The sparse part
is a "flattened" CSC: each column's pointer and row ids packed into cache lines, the top bit
marking a pointer (§IV-C). Dense part: scatter–gather with bins and dynamic scheduling; sparse
part: static vertex-centric pull (§IV-D).

**Results, with their conditions.** 2× Xeon Silver 4210 (20 cores, no HT), 256 GB, g++-13,
`u32` ids. Graphs: live, orkut, track, wiki, pld, twitter, mpi, kron, host, road, urand.
- Motivation (Fig. 1, PageRank with blocking, against unordered blocking): most reorderings
  are slower; Hub Clustering is the best at 1.17× average and slows only orkut. Blocking
  beats plain pull by 1.14× on average, but not on live and wiki, which are already well
  ordered. "Some open-sourced graph datasets are already reordered" (§III).
- Reorder cost: degree orders repay in 5–7 PageRank iterations, Rabbit in > 58, Gorder in
  ~16 K (Fig. 1). Rebo's own preprocessing costs 4.9–18.1 pull iterations (average 11.7; the
  reorder alone 8.8) (Table IV).
- Against other frameworks (Table II, per iteration for PageRank and SpMV): 1.67× over GPOP
  on PageRank, 1.48× on BFS, 1.60× on CC; 1.94× over CSR5 on SpMV. GPOP wins on road and
  urand, where the order hurts (§V-D).

**Limits.** No run isolates the order from the blocking and the flattened format: there is
no "Rebo order, plain pull" against "input order, plain pull". Ligra numbers in Table II are
implausible as per-iteration PageRank times (live 2.085 s against 0.029 s for Rebo) and the
Ligra BFS on orkut is 0.013 s: the framework comparison is not usable. Neighbour lists of
non-hot rows are not re-sorted in the code (earlier read).

**Takeaways for Everygraph.** The full text does not meet the condition the earlier card set
for an m1-09 `hcf` arm (gains against the input order on plain pull PageRank). Two findings
that support existing takeaways: (1) a reorder can slow a blocked kernel on graphs whose
input order is already good (Fig. 1), so the order gate must be measured per graph (T9, T14);
(2) blocking belongs to the PageRank kernel (#218), and its gain depends on the input order
(live, wiki). The "frozen" class (no edge into a hub) is a cheap count that tells how much of
a pull pass can skip the hub block; not needed now.

**Safe claims and do-not-claim.** Safe: in Rebo's PageRank-with-blocking runs, Hub
Clustering was the best reorder at 1.17× over unordered blocking and most others were slower
(Fig. 1, 2× Xeon Silver 4210); Rebo's preprocessing repays after 4.9–18.1 pull iterations
(Table IV). Do not claim: Rebo's speed-ups over Ligra or GraphIt; any gain of the order alone.

**Citation leads.** Syze (TPDS 2023, 10.1109/TPDS.2022.3218885); LAV (dense/sparse split with
SIMD); GPOP (TOPC 2020); CoroGraph.

**Decision proposed.** reject the m1-09 `hcf` arm; keep blocking as a #218 kernel option.

## dhulipala-2016-bp

```yaml
title: Compressing Graphs and Indexes with Recursive Graph Bisection
authors: Laxman Dhulipala, Igor Kabiljo, Brian Karrer, Giuseppe Ottaviano, Sergey Pupyrev, Alon Shalita
year: 2016
venue: KDD 2016 (Proc. 22nd ACM SIGKDD), pp. 1535–1544
doi: 10.1145/2939672.2939862
arxiv: 1602.08820
record: crossref:10.1145/2939672.2939862; arxiv:1602.08820
fulltext: https://arxiv.org/abs/1602.08820 (v1, 29 Feb 2016; the copy read is the arXiv preprint, not the ACM version)
local: /home/tux/graphlab/papers/storage/2016-dhulipala-bp.pdf sha256:efc916be9497b285cd448c2171859c31d2ee1e9e892517b0a3cfcb6efb1c4460 (txt: /home/tux/graphlab/papers/storage/txt/2016-dhulipala-bp.txt)
code: none released ("corporate restrictions", §5.1). Open reimplementations: pisa-engine/ecir19-bisection (C++), jmmackenzie/enhanced-graph-bisection (Rust, rgbisect, MIT); see mackenzie-2019-bpreproducibility, mackenzie-2022-bptradeoffs
read: full
read_parts: [§1–6, Algorithms 1–2, Theorems 1–2, Tables 1–3, Figs. 3–8]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, ottaviano-2014-pef, shun-2015-ligraplus, apostolico-2009-bfscompression, boldi-2011-llp, lim-2014-slashburn]
cited_by: [besta-2018-compressionsurvey, besta-2018-loggraph, dhulipala-2018-gbbs, dubuisson-2026-copypredict, benocci-2026-annindex, mackenzie-2019-bpreproducibility, mackenzie-2021-fasterbp, mackenzie-2022-bptradeoffs]
```

**Problem and contract.** Find a vertex order that makes delta-coded adjacency lists (and
posting lists) small. The model (BiMLogA, §3.1) is a bipartite graph of query vertices Q
and data vertices D. The cost is the sum over q of log2 of the gaps between q's sorted
neighbours; its mean is "LogGap". A graph becomes this model by making every vertex both a
query and a data vertex. The problem is NP-hard (Theorem 1, for MLogGapA). The output is a
permutation only; the graph and results do not change. No precision issue. Resource model:
graph in RAM on one machine (C++, fork-join) or a Giraph cluster.

**How it works.** Algorithm 1: split D into two halves, order each half recursively,
concatenate. Algorithm 2 (bisection, §4): start from a split (random for graphs, minhash for
indexes, §5.3). Each iteration computes, for every data vertex, the move gain under the cost
sum_q [deg1(q) log(n1/(deg1(q)+1)) + deg2(q) log(n2/(deg2(q)+1))] (§4, p. 8). Sort each side
by gain; swap pairs from the top while the summed gain is positive. Gains are not updated
after each swap (unlike Kernighan–Lin). Stop at no swaps or 20 iterations (Fig. 5). Depth is
log n − 5: the last levels add almost nothing (Fig. 4). Time O(m log n + n log² n)
(Theorem 2). Parallel by independent subtrees, and inside a split by parallel gain and sort
(§4.1). The distributed version replaces sorting by an approximate gain histogram on one
host (§4.1).

**Results, with their conditions.** Sizes only; no graph kernel was timed.
- BV bits per edge (WebGraph, Table 2), natural → BP: LiveJournal 14.61 → 10.73 (−26.6%),
  Twitter 21.56 → 11.62 (−46.1%), web-Google 20.08 → 4.68, FB-NewOrlean 14.64 → 8.16. Best
  on all graphs but web-Google, where Multiscale wins (4.10). LLP on LiveJournal: 11.12
  (BP 3.5% smaller). LLP, TSP and Multiscale did not finish Twitter "within a few hours".
- Indexes (Table 3): PEF bits Gov2 3.12 → 2.44, ClueWeb09 4.99 → 4.34.
- LogGap correlates with BV bits (Pearson 0.9853), PEF (0.8487), BIC (0.8436) (§5.4, Fig. 8).
- Time (§5.5): 32-core Xeon E5-2660, 128 GB, C++: LiveJournal 3 min, Twitter 149 min,
  ClueWeb09 129 min; LLP (authors' code, defaults) 23 min on LiveJournal. Memory: "less than
  twice the space required to store the graph edges" (§5.5), not defined further.
- Distributed: FB-1B (300 G edges) 2,800 machine-hours; LogGap 19.63 → 8.66 (Table 2).
- Left out: thread count per run, cold/warm, run-to-run variance, any kernel speed, the cost
  of the WebGraph compression step itself. Initialization changes the result "to some
  extent", with no consistent winner (Fig. 3).

Our arithmetic (labelled, their numbers): LiveJournal 3 min for −3.88 BV bits per edge on
85.7 M edges ≈ 41.6 MB saved once. No kernel break-even is computable from this paper.

**Limits.** The authors' own: no released code, private large datasets, no tree-orientation
step (§6), cache effects left to future work (§6). Ours: the paper does not claim
determinism; random initialization and parallel sorts with ties can make the output depend
on the seed and the schedule. Its "Natural" Twitter (21.56 BV bits) is far worse than our
twitter-sym input ids (16.09 bits/entry codec 0 and only −8.3% from our BP, m1-09
`results/README.md` size table), although the edge count is the same (2,405,026,092). So
its −46% on Twitter is a gain against a poor input order, not against ours. LiveJournal here
is soc-LiveJournal1 (4.85 M vertices), not our com-lj (4.0 M): m1-09 already noted the
11.91 against 10.73 BV gap is not like for like.

**Takeaways for Everygraph.**
- m2-24 (BP as compaction): the algorithm is fully specified here (Algorithms 1–2, cost on
  p. 8, depth log n − 5, 20 iterations). Our lab `bp.rs` follows it. Cost: pure Rust, no
  C++; determinism needs a seeded start, id tie-breaks and per-subtree independence, which
  m1-09 showed byte-identical at 16 and 3 threads. Memory: the paper's "< 2× edges" is the
  only bound given; our budget accountant must measure ours. Cheapest test: m2-24's
  acceptance already compares bits and time against the m1-09 prototype.
- The LogGap–size correlation (0.985 with BV) supports the m1-09 gate (log-gap cost
  0.998–1.000 with our codec 0): rank candidate orders without encoding.
- Do not quote −46% for twitter in Everygraph docs: our twitter-sym input order is better
  than their Natural.
- Kernel speed is not in this paper; m1-09's A/B rows (PageRank 0.61–0.81 on orkut and
  twitter-sym, WCC 1.47–1.89 slower) are our only evidence.

**Safe claims and do-not-claim.** Safe: BP gave the smallest BV size on 5 of 6 public
graphs in Table 2; LogGap correlates 0.985 with BV bits (§5.4); 3 min LiveJournal and 149
min Twitter on a 32-core E5-2660 (§5.5); depth log n − 5 and 20 iterations are the paper's
defaults (§5.3). Do not claim: that BP speeds up graph kernels (not measured); that BP is
deterministic (not claimed); "−46% on Twitter" as a gain on real input orders; the memory
bound as a measured number.

**Citation leads.** Chierichetti et al. KDD 2009 (shingle order, MLogA); Safro–Temkin 2011
(Multiscale, beats BP on web-Google); Bar-Yehuda et al. JGAA 2001 (tree orientation, the
open post-pass); Shalita et al. NSDI 2016 (Social Hash, the distributed framework); Wang and
Suel PVLDB 2019 (reordering for intersection). Citers 2023–2026: parent chase (G).

**Decision proposed.** adopt (as the specification of m2-24's opt-in compaction order),
with its gains re-stated against our input orders, not the paper's Natural.

## dhulipala-2018-gbbs

```yaml
title: Theoretically Efficient Parallel Graph Algorithms Can Be Fast and Scalable
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2018
venue: SPAA 2018, pp. 393–404 (extended arXiv version v4, 2019)
doi: 10.1145/3210377.3210414
arxiv: 1805.05208
record: crossref:10.1145/3210377.3210414; arxiv:1805.05208
fulltext: https://arxiv.org/abs/1805.05208 (v4)
local: /home/tux/graphlab/papers/storage/2018-dhulipala-gbbs.pdf sha256:5c3d105f85bf8ce9d1b574455aa7034b7636aa8cfe542610a3fc35e7fe7cb8ea
code: https://github.com/ParAlgo/gbbs @ dbd1dcad582c0a316c5ba0d5524319d596dd82da (2026-10-11, MIT)
read: partial
read_parts: [abstract, §1 (compression paragraph), §6 intro, §6.4 primitives on compressed graphs, §7.1 setup and Table 2, compressed-format sentences in §5 (MSF, matching); code gbbs/macros.h:83, gbbs/encodings/byte_pd_amortized.h:180-215]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus, boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** Work-efficient, low-depth parallel graph algorithms (20 problems) on a
single 72-core machine with 1 TB, up to Hyperlink2012 symmetrized (3.56 G vertices, 225.8 G
edges). Compression is the means to fit the largest graphs; this card covers only that part.

**How it works.** The Ligra+ "parallel-byte" format: lists above a constant split into blocks of
1,000 neighbours (`macros.h:83 PARALLEL_DEGREE = 1000`), each block difference-coded from the
source, with block offsets (§6.4). GBBS adds primitives with O(log n) depth on these lists:
map (parallel over blocks), map-reduce, filter and pack (decode to a scratch array of deg(v) or
2·deg(v), then re-encode blocks in parallel with a prefix sum of sizes), and intersection that
binary-searches block starts and recurses (§6.4). The amortized variant stores per list a
"virtual degree" and per-block start offsets so pack can drop entries without moving blocks
(`byte_pd_amortized.h:194-215`).

**Results, with their conditions.** 72-core 4×Xeon E7-8867 v4, 1 TB, g++ 5.4, `numactl -i all`
(§7.1). LiveJournal, com-Orkut, Twitter, 3D-Torus run uncompressed; ClueWeb, Hyperlink2014,
Hyperlink2012 run compressed (§7.1).
- Hyperlink2012-Sym needs 330 GB compressed, "less than 1.5 bytes per edge" (§1); our
  division: 330e9 × 8 / 225.8e9 ≈ 11.7 bits/edge (web graph, order of the dataset).
- Uncompressed edges alone would exceed 900 GB (§1).
Counted: running times of the algorithms (Tables 3–4, not read in detail). Left out in the
parts read: any compressed against uncompressed time on the same graph.

**Limits.** The authors: none stated for compression. Ours: no A/B of compression cost in
the read sections; the size figure is for a web graph with natural locality and cannot be
compared to social graphs.

**Takeaways for Everygraph.**
- Hub handling (m1-17): GBBS shows which kernel primitives a chunked record must serve:
  parallel map over blocks, filter/pack via scratch decode, and intersection that skips by
  block starts. This sets the API of chunked records for m3-01 (edge map) and m3-08
  (triangles). Cheapest test: the m1-17 A/B already includes triangle forward lists; add one
  intersection kernel that skips by chunk start.
- The pack primitive rewrites compressed lists in place; Everygraph's store is read-only,
  so only map, filter and intersection transfer.
- Codec 0, compact tier: no change.
- Licence MIT; ideas only.

**Safe claims and do-not-claim.** Safe: "GBBS stores Hyperlink2012-Sym (225.8 G edges) in
330 GB with Ligra+ parallel-byte coding (Dhulipala et al. 2018, §1)"; "it implements map,
filter, pack and intersection on 1,000-entry difference-coded blocks with O(log n) depth
(§6.4)". Do not claim: a measured speed cost or gain of compression from this paper.

**Citation leads.** Dhulipala et al. 2016 recursive graph bisection (ref [43]); Aspen (PLDI
2019) and CPAM/PaC-trees (PLDI 2022), local PDFs; the GBBS benchmark paper (TOPC 2021).

**Decision proposed.** monitor; use §6.4 as the primitive list for the m1-17 design note.

## dhulipala-2019-aspen

```yaml
title: Low-Latency Graph Streaming Using Compressed Purely-Functional Trees
authors: Laxman Dhulipala, Guy E. Blelloch, Julian Shun
year: 2019
venue: PLDI 2019, 918–934
doi: 10.1145/3314221.3314598
arxiv: 1904.08380
record: crossref:10.1145/3314221.3314598
fulltext: https://arxiv.org/abs/1904.08380 (full version v1)
local: /home/tux/graphlab/papers/storage/2019-dhulipala-aspen.pdf sha256:bc0454b9ca55954b587c8dfbf3d9374edea2c11e34f9c1e95ccd49b863774d2b
code: https://github.com/ldhulipala/aspen (not read)
read: full
read_parts: [§1–9, Tables 1–15, Figs. 1–5, App. 10.4–10.5; App. 10.1–10.3 proofs skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus, besta-2018-loggraph]
cited_by: [pandey-2021-terrace, dhulipala-2022-pactrees, wheatman-2024-cpma, wheatman-2024-byo]
```

**Problem and contract.** An in-memory graph that accepts a stream of edge batches while
queries run on consistent snapshots. Purely functional: an update returns a new version;
one writer, many readers, strict serializability (§6). Unweighted, symmetrized graphs.

**How it works.** Tree of trees: a vertex tree (PAM weight-balanced tree) whose values are
per-vertex edge trees (§5). Edge trees are C-trees (§3.1): an element is a *head* if
hash(e) mod b = 0; each head carries the following non-heads as a chunk (its tail); a
prefix holds elements before the first head. Chunks are difference-coded with byte codes
(§3.2). Expected chunk size b = 2^8 (Table 5). Batch insert: sort, build per-source trees,
union into the old trees (§5). Global kernels first build a *flat snapshot*: an array of n
pointers to edge trees (§5.1). Pool allocator and reference-counting GC (§6).

**Results, with their conditions.** 72-core 4-socket Xeon E7-8867 v4, 1 TB, 144 threads,
g++ 7.3 (§7).
- Space (Table 9): Aspen 0.582 GB on LJ vs Ligra+ 0.246 (2.4×); Twitter 9.42 vs 5.1
  (1.85×); ClueWeb, Hyperlink2014/2012 exactly 2.0×. Abstract: 1.8–2.3× more than Ligra+.
- Compression inside chunks saves 1.2–2.3× over raw chunks (Table 2); C-trees with
  difference coding are 2.5–2.8× *faster* than uncompressed trees for BFS (Table 13).
- Speed against static compressed Ligra+ (Tables 14–15): global kernels 1.51× slower on
  average (1.2–2.19×); local kernels 1.45× slower.
- Flat snapshot costs 15–24% of a BFS and pays back within one run (Table 6).
- Updates: 105–442 M edges/s for 2 B-edge batches (Table 8); single updates 11–78 K/s with
  latency ≤ 86 µs (Table 7).
Counted: warm in-memory kernel time; the batch sort is included in update times (§7.4).
Left out: build time from disk; any persistence (none exists); ordering of inputs (not
relabelled; web graphs keep their crawl order, which helps difference coding).

**Limits.** Authors: no weights in the release; vertex tree not compressed. Ours: Aspen is
memory-only and has no file format; its framework differs from Ligra+'s (compiler,
scheduler), and BYO later measured compressed Aspen at 1.44× slower than CSR inside one
framework (BYO Table 5).

**Takeaways for Everygraph.**
- (c) A fully dynamic compressed structure cost about 2× the bytes and about 1.5× the
  time of the static compressed CSR it was compared with (Tables 9, 14, 15). Byte-codes on
  both sides, so the comparison isolates the structure. This is direct support for a static
  compressed base plus small runs, as long as runs stay few and compacted (m9-04).
- Flat snapshot = the same move as Everygraph's merged `Source`: pay O(n) once, then
  index by vertex. Its measured cost (15–24% of one BFS, Table 6) bounds what a
  per-query merge setup may cost.
- Determinism: heads depend only on the element and the hash (§3.1), so chunk boundaries
  are history-independent; the weight-balanced tree above them is not. A file format that
  wants byte-identical merges must not serialize such trees; it should serialize sorted
  lists. (a), (b): says nothing.

**Safe claims and do-not-claim.** Safe: "Aspen's compressed functional trees used 1.8–2.4×
the memory of Ligra+ and ran global kernels 1.2–2.2× slower on the same machine (Tables 9,
14, 15)." Do not claim that functional trees are 'competitive with static' without the
1.5× figure; do not cite Aspen's speedups over Stinger or LLAMA as container effects (BYO §2
shows framework effects are as large).

**Citation leads.** LLAMA (ICDE 2015, multiversioned CSR snapshots: closest to base +
delta); GraphOne (FAST 2019, edge log + adjacency, durable); Blandford–Blelloch compact
ordered sets (SODA 2004).

**Decision proposed.** reject as a store; adopt Tables 9/14/15 as evidence for the static
base, and the flat-snapshot cost as a bound for the m9-04 merged source.

## dhulipala-2022-pactrees

```yaml
title: "PaC-trees: Supporting Parallel and Compressed Purely-Functional Collections"
authors: Laxman Dhulipala, Guy E. Blelloch, Yan Gu, Yihan Sun
year: 2022
venue: PLDI 2022, 108–121
doi: 10.1145/3519939.3523733
arxiv: 2204.06077
record: crossref:10.1145/3519939.3523733
fulltext: https://arxiv.org/abs/2204.06077 (v1)
local: /home/tux/graphlab/papers/storage/2022-dhulipala-cpam.pdf sha256:6f469e90b12c8986b86c4fe70b2ec54688bb925c4cf832784e700a613fff6820
code: https://github.com/ParAlg/CPAM (not read)
read: full
read_parts: [§1–11, Tables 1–5, Figs. 1–15; §6 proofs skimmed; Fig. 11 bar labels read from pdftotext -raw of p. 16]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2019-aspen, dhulipala-2018-gbbs]
cited_by: [wheatman-2024-cpma, wheatman-2024-byo]
```

**Problem and contract.** Purely functional ordered sets, maps and sequences (library
CPAM) that are compact: a balanced binary tree whose leaves are blocks of B to 2B entries,
optionally compressed (Def. 4.1). Parallel batch operations, snapshots, augmentation.
Graphs are one application (§9, §10.5).

**How it works.** Weight-balanced tree (α = 0.29); a leaf ("flat node") holds B..2B entries
in an array; the first entry uncompressed, the rest difference-coded with byte codes (§1,
§3). Only `join` and `expose` know about blocks: `expose` unfolds a block into a balanced
tree, `node` folds subtrees of size B..2B back into a block (Fig. 5, §5). User-defined
block encoders (§8). Space: s(E) + O(|E|/B + B) where s(E) is the difference-coded size —
a deterministic bound, unlike Aspen's expected one (Thm. 4.2). Graph: vertex tree and edge
trees both PaC-trees, B = 64; 2–3 bytes per edge including tree nodes (§9).

**Results, with their conditions.** Same 72-core machine as Aspen, `numactl -i all`, 144
threads (§10).
- Maps of 10^8 keys: B = 128 is 1.01× the array lower bound; with difference coding 1.03×
  a single difference-coded array (§10.1, Fig. 13).
- Graph space (Table 4, Fig. 11): PaC-tree (Diff) 1.22–2.69× smaller than Aspen. Against the
  static GBBS difference-coded CSR, my reading of Fig. 11's bar labels (series order
  inferred from the legend and Table 4) gives PaC-tree (Diff) / GBBS (Diff) = 1.20 (DBLP),
  1.43 (YouTube), 1.42 (road), 1.44 (LJ), 1.50 (Orkut), 1.36 (Friendster), 1.56 (Twitter:
  7.598 vs 4.871 GiB). The text calls PaC-tree (Diff) "the smallest format", which holds
  only among the dynamic ones.
- Kernels: 1.12× faster than Aspen on BFS, MIS, BC (Table 5). **No kernel time against the
  static GBBS baseline is reported.**
- Batch inserts: up to 719 M/s (Orkut), 527 M/s (Twitter); 1.62× Aspen (Fig. 15).
- Concurrent queries 1.85× slower than solo; updates 1.07× (Fig. 14).

**Limits.** Authors: graph study is preliminary (§10.5 end). Ours: the space comparison
with static CSR is only in a figure; kernel time against static CSR is missing here and
comes from BYO (compressed CPAM 1.37× vs compressed CSR 1.23×, both against raw CSR).

**Takeaways for Everygraph.**
- (c) Even the best compressed functional tree is about 1.2–1.6× the bytes of a static
  difference-coded CSR on the same graphs (Fig. 11, as read). With BYO's 1.11× time gap,
  this is the price a fully dynamic store pays. A static base + runs avoids it for the base.
- Determinism: deterministic chunking and a deterministic space bound (Thm. 4.2) — but tree
  shape still depends on the history of joins. Serialize content, not shape.
- The "first entry uncompressed per block" rule is the same as Everygraph's per-node
  `zigzag32(x0 − v)` start; nothing new for the codec.
- (a), (b): says nothing about files or columns. User-pluggable block encoders (§8) are
  an in-memory idea only.

**Safe claims and do-not-claim.** Safe: "PaC-trees with difference coding stored graphs in
1.2–2.7× less space than Aspen (Table 4)"; "about 1.2–1.6× more than static GBBS (reading of
Fig. 11 labels)" — say it is a figure reading. Do not claim PaC-trees match static CSR in
kernel time; the paper does not measure it.

**Citation leads.** CPMA (PPoPP 2024, carded); Blandford–Blelloch (SODA 2004); BYO.

**Decision proposed.** reject as a store; cite as the space price of a dynamic compressed
structure.

## dong-2023-semisort

```yaml
title: High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems
authors: Xiaojun Dong, Yunshu Wu, Zhongqi Wang, Laxman Dhulipala, Yan Gu, Yihan Sun
year: 2023
venue: SPAA 2023 (35th ACM Symposium on Parallelism in Algorithms and Architectures), pp. 341–353
doi: 10.1145/3558481.3591071
arxiv: 2304.10078
record: crossref:10.1145/3558481.3591071
fulltext: https://arxiv.org/abs/2304.10078 (v1, 20 Apr 2023; the text read)
local: /home/tux/graphlab/papers/ingest-query/2023-dong-semisort.pdf sha256:8ac17c5f22d76ff0a233d9fa942a2ab326fd176aa2e86210b87dca8b7d723e2f
code: https://github.com/ucrparlay/Parallel-Semisort (MIT, licence from the GitHub API; C++/ParlayLib; not cloned)
read: full
read_parts: [§1–6, Algorithm 1, Tables 1–5, Figs. 1–4, appendix figure captions (Figs. 7–27)]
retrieved: 2026-11-30
area: r5-storage
cites: [axtmann-2022-ips4o, gu-2015-semisort, dhulipala-2018-gbbs]
cited_by: [dong-2024-dovetailsort]
```

**Problem and contract.** Semisort: reorder records so that equal keys are contiguous;
groups in any order (§2.1). Also histogram and collect-reduce (§3.5). Needs a hash function
and `=` (semisort=) or `<` (semisort<). **Stable and race-free, so deterministic once the
seed is fixed** (§2.2, §4.1, Table 2). O(n) extra space (array T of size n, §3.4); "in-place"
means only that output overwrites the input.

**How it works.** (1) Sample n_L·log n keys; keys seen ≥ log n times get their own heavy
bucket (≤ 500), all others go to n_L = 2^10 light buckets by `h(k) mod n_L` (§3.1).
(2) Blocked distributing: split the input into ≤ 5000 subarrays; count per (subarray, bucket)
in a matrix C; column-major prefix sum gives each subarray's write offset in each bucket;
scatter (Alg. 1 lines 11–22, Fig. 2). Exact counts, so T has size n; C and X are sized to
fit the last-level cache (§3.6). (3) Recurse on light buckets; base case α = 2^14 by a
sequential chained hash table (=) or a stable comparison sort (<) (§3.3). A and T swap roles
across levels to avoid copy-backs (§3.4).

**Results, with their conditions.** 4× Xeon Gold 6252 (96 cores, 192 threads), clang 14 -O3,
`numactl -i all`; four runs, median of the last three (§5).
- n = 10^9, 64-bit keys and values, 15 distributions (Table 3): geometric mean semisort=
  0.807 s, semisort< 0.797, IPS4o 1.08, PLSS 1.44, PLIS 1.41, RegionsSort 1.46, IPS2Ra 1.53,
  GSSB 2.59.
- **Graph transpose** (Table 4), 32-bit vertex ids, input a CSR in RAM: Twitter (1.47 B)
  semisort-i= 0.714 s, semisort-i< 0.834, IPS4o 0.814, PLIS 0.900; LJ (69.0 M) 0.042 s vs
  PLIS 0.039; SD (2.04 B) 0.916 s. semisort-i uses the identity hash, so light buckets are
  `id mod 2^10`: **groups do not come out in vertex-id order**. The CSR offsets and any
  reordering of groups are not timed. So 0.714 s is not a sorted transpose.
- Self-speedup 50–80× for semisort= / semisort<, 30–50× for the integer versions (Fig. 3a,
  §5.1), on 192 threads.

**Limits.** Authors: O(n) extra space; the distribution step could borrow IPS4o's in-place
blocks (§6). Ours: group order depends on the hash and on which keys the sample marks heavy
(heavy ids follow light ids, §3.1), so the layout is reproducible with a fixed seed but not
canonical. A 4-socket machine only. No Rust port (crates.io: no `semisort` crate).

**Takeaways for Everygraph.**
- m2-28 `par::scatter` / m2-08 pass 2: the blocked-distributing step is the same design as
  our scatter table (blocks × buckets counts, prefix sum, stable writes). The paper supplies
  sizing evidence: keep the count matrix in LLC (2^10 buckets × ≤ 5000 subarrays, §3.6).
  Our table can reach 2048 buckets × many blocks × 8 B: check that it fits the 7950X's
  32 MiB L3 per CCD, or cap the block count. Cheapest test: vary the block count on orkut
  and time pass 2.
- Collect-reduce with a stable, deterministic order supports non-commutative reductions
  (§3.5, §4.1). That matches `duplicates="sum"` / `collapse` (first row in input order) only
  if the scatter is stable; ours is.
- Semisort is not the right primitive for the `.eg` adjacency: lists must be in node order
  with sorted neighbours. It fits group-by tasks where order is free (e.g. the ID
  dictionary's hashed path in m2-07/m2-25), but there the canonical-bytes rule (D14) again
  needs a fixed order.

**Safe claims and do-not-claim.** Safe: "a stable, race-free blocked distribution makes
parallel semisort deterministic and beats IPS4o by about 1.35× on 10^9 64-bit records on 96
cores (Table 3)". Do not claim: "Twitter transpose in 0.714 s" as a CSR build; any per-core
rate on a desktop.

**Citation leads.** Blelloch, Gibbons, Simhadri SPAA 2010 (low-depth cache-oblivious
samplesort, source of blocked distributing); Do, Graefe, Naughton TODS 2023 (sorting,
duplicate removal, grouping, aggregation); ParlayLib (SPAA 2020); Blelloch et al. PPoPP 2012
(internally deterministic parallel algorithms).

**Decision proposed.** monitor. It confirms the design of our deterministic scatter; adopt
nothing new beyond the cache-sizing check of the scatter table.

## dong-2024-dovetailsort

```yaml
title: "Parallel Integer Sort: Theory and Practice"
authors: Xiaojun Dong, Laxman Dhulipala, Yan Gu, Yihan Sun
year: 2024
venue: PPoPP 2024 (29th ACM SIGPLAN Symposium on Principles and Practice of Parallel Programming), pp. 301–315
doi: 10.1145/3627535.3638483
arxiv: 2401.00710
record: crossref:10.1145/3627535.3638483
fulltext: https://arxiv.org/abs/2401.00710 (v1, 1 Jan 2024, with appendices A–C; the text read)
local: /home/tux/graphlab/papers/ingest-query/2024-dong-integersort.pdf sha256:f41fb5d25b5bf1288557eb218efe54972b4c428b368ea0ba06839f027bc1078d
code: https://github.com/ucrparlay/DovetailSort (MIT, licence from the GitHub API; C++/ParlayLib; not cloned)
read: full
read_parts: [§1–7, Algorithms 1–3, Tables 1–4, Figs. 1–4, App. A (determinacy), App. B (counting sort), App. C (scalability text; Figs. 5–36 by caption only)]
retrieved: 2026-11-30
area: r5-storage
cites: [axtmann-2022-ips4o, dong-2023-semisort, gu-2015-semisort]
cited_by: []
```

**Problem and contract.** Parallel **stable** integer sort of n records with keys in [r]
(§2.3). Output in the input array, but O(n) extra space (§2.3, Table 2: "In-place: No").
Deterministic once the random seed is fixed (App. A: race-free, internally deterministic).
The paper also proves O(n·sqrt(log r)) work for parallel MSD sorts (Thms 4.1, 4.4, 4.5).

**How it works.** MSD radix with digit γ ≈ sqrt(log r), in practice log2(n)/3 capped to
8–12 bits; base case θ = 2^14 by comparison sort (§6 "Parameter Selection"). Each level:
(1) sample, and give each heavy (frequent) key its own bucket placed right after the light
bucket of its MSD zone (§3.1, Alg. 2); (2) stable counting sort by bucket id (§3.2, App. B:
per-subarray count matrix, prefix sum, scatter); (3) recurse on light buckets only (§3.3);
(4) "dovetail merge" heavy buckets into the sorted light bucket of the same zone: copy the
smaller side out, place heavy buckets by binary search, use two reversals when source and
destination overlap (§3.4, Alg. 3, Fig. 3). Ping-pong between A and T to avoid copy-backs;
an overflow bucket replaces a max-key pass (§5).

**Results, with their conditions.** One machine: 4× Xeon Gold 6252, 96 cores / 192
hyper-threads, 1.5 TB, `numactl -i all`; six runs, median of the last five; in-memory
arrays, sort only (§6).
- Synthetic, n = 10^9, (32-bit key, 32-bit value) (Table 3): geometric mean DTSort 0.472 s,
  PLIS 0.601, RegionsSort 0.679, IPS4o 0.629, IPS2Ra 0.698. On 64-bit pairs: DTSort 0.882,
  IPS4o 1.07, PLIS 1.46.
- **Graph transpose** (Table 4): stable sort of the edges by target, (32, 32)-bit pairs, input
  already a CSR in RAM. LJ (69.0 M edges): DTSort 0.043 s, PLIS 0.043, RegionsSort 0.065,
  IPS4o 0.159, IPS2Ra segfault. Twitter (1.47 B): DTSort 0.888, IPS4o 0.891, PLIS 0.942,
  RS 1.05, IPS2Ra 3.24. ClueWeb (42.6 B): IPS4o 24.6 s fastest, DTSort 28.5. Not counted:
  reading, building the offsets, dedup, writing. The Twitter "0.714–0.888 s" range in
  `sota-ingest-query.md` § 2.3 mixes this paper (0.888, a sorted transpose) with the
  semisort paper's 0.714 s (a grouped, not id-ordered, output); see dong-2023-semisort.
- Heavy-key detection gains 25% (32-bit) and 1.50× (64-bit) on average over the same code
  without it (§6.3, Fig. 4a–b). DTMerge speeds the merge step up by up to 2.8× (§6.3).
- Scaling: "up to 72× on 192 hyper-threads" (App. C), self-relative. IPS2Ra and RADULS do
  not scale past 24 threads on the adversarial BExp inputs (§6.1, App. C).

**Limits.** Authors: worst case is keys right at the heavy threshold (Unif-10^3) and the
BExp distribution (§6.1). Ours: only a 4-socket 96-core machine, so the scaling says
nothing about a 16-core dual-channel desktop. O(n) extra space. Transpose input is a ready
CSR; the cost of the rest of a build is absent. C++ with ParlayLib; no Rust port found
(crates.io search "dovetail", 2026-11-30: no sort crate).

**Takeaways for Everygraph.**
- m2-08 in-adjacency (directed graphs): the paper states the method: "stably integer sort
  all edges using the key as the second vertex" (§6.2). If the out-CSR is sorted by source,
  a **stable** scatter by target yields in-lists already sorted by source, with no per-list
  sort. Our deterministic blocked scatter (m2-28 `par::scatter`, a count matrix with a
  column-major prefix sum) is stable by construction. Test: build in-adjacency both ways on
  lj and orkut, compare hashes and time.
- Dense u32 ids with n ≪ m are the counting-sort regime the paper sets aside (§1, §2.3: "the
  main use case for integer sort is when r = Ω(n)"). Our ≤ 2048 source-range buckets plus a
  per-bucket sort is a two-level MSD with a fixed first digit; the paper's parameters (8–12
  bits per level, base case 2^14) support keeping one level of ≤ 2^11 buckets.
- Heavy-key separation matters for duplicates. In our build, duplicate *pairs* are rare
  except with `duplicates="events"`; hub targets are frequent keys only in the transpose.
  It is not worth the dovetail machinery for our sizes.
- Memory: O(n) buffer, i.e. 2× the array; under our budget only per bucket, not globally.

**Safe claims and do-not-claim.** Safe: "DovetailSort transposes Twitter (1.47 B edges,
32-bit ids) in 0.888 s on 96 cores / 192 threads, sort only (Table 4)"; "stable and
deterministic with a fixed seed (App. A)". Do not claim: a per-core rate as if it held on a
16-core desktop; that it builds a CSR (offsets are not timed); that semisort and DTSort
times are the same task.

**Citation leads.** ParlayLib integer sort (PLIS, Blelloch et al. SPAA 2020); RegionsSort
(Obeya et al. SPAA 2019); Gu, Obeya, Shun APOCS 2021 (parallel in-place algorithms);
Wassenberg & Sanders Euro-Par 2011 (multi-core radix); citers of this paper not chased
(Crossref count 9).

**Decision proposed.** monitor. Adopt only the transferable rule (stable scatter gives
sorted transposed lists) as a test in m2-08 / m3-22; do not implement DovetailSort.

## drescher-2023-boba

```yaml
title: "BOBA: A Parallel Lightweight Graph Reordering Algorithm with Heavyweight Implications"
authors: Matthew Drescher, Muhammad A. Awad, Serban D. Porumbescu, John D. Owens
year: 2023
venue: arXiv preprint (cs.DC), v2 21 Jun 2023; no journal reference in the arXiv record
arxiv: 2306.10410
record: arxiv:2306.10410v2
fulltext: https://arxiv.org/abs/2306.10410v2
local: /home/tux/graphlab/papers/storage/2023-drescher-boba.pdf sha256:dbc7e5f4b93a7343a23a954ca291ef70bf9ae712ca4a81464127fc1d344a7d89
code: not read (the paper says "Our code is" available; link cut in the text copy)
read: full
read_parts: [§1–7, Algorithms 2–3, Proposition 10, Corollary 9, Table 1, Figs. 1–7 captions and text, "Summary of results"]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, arai-2016-rabbitorder, balaji-2018-reordering, faldu-2019-dbg, koohiesfahani-2021-localityanalysis, chen-2022-corder]
cited_by: []
```

**Problem and contract.** A reordering cheap enough to pay back inside one COO → CSR
build plus one kernel run ("Problem 3", §1), for edge lists whose labels are random or
not numeric. Results of the kernels do not change.

**How it works.** Sequential form (Algorithm 2): concatenate the source column I and the
destination column J of the edge list; number each vertex by its first appearance in I++J.
That is all. Inspired by preferential attachment: in a PA graph, attachment order is the
best order for their neighbour score (Corollary 9). For a d-regular COO sorted by
destination it is a (d+1)-approximation of NScore (Proposition 10). Parallel GPU form
(Algorithm 3): each edge slot writes its index into r[v] if smaller, without an atomic
min, then a key map; so the chosen index is "no longer guaranteed to be the lowest" (§4).
An AtomicMin restores the sequential result; the authors found no gain from it. Cost: 2m
reads, O(n) writes, no degree computation.

**Results, with their conditions.** V100 GPU (32 GB) for kernels and BOBA; other orders
on CPU (EPYC 7402, Xeon E5-2698 v4); GPU framework of Osama et al. with merge-path load
balance (§5). **All inputs are randomly relabelled first, and all speed-ups are against
random** (§3.2 last para.: "we measured our success ... against ... randomly labeled
inputs"; degree-based grouping and hub clustering are excluded for that reason). SpMV
after reorder: 1.17–6.25× (median 3.5×) on skewed graphs, 2.25–5.5× (median 3.4×) on road
graphs; end-to-end SpMV including reorder and COO → CSR: 1.36–3.22× (median 2.35×); max
end to end 3.45× ("Summary of results"). The CPU COO → CSR build itself gets 1.3–4.8×
faster (§5, Fig. 4). Triangle counting end to end is 0.6× (slower) on the two Kronecker
graphs (contention). Reorder time: under 100 ms for most graphs; arabic-2005 224 ms
against ~3.5 s for degree sorts and 77 s (Gorder), 93.5 s (RCM) (§5, reordering time);
kron_g500-logn20 17 ms against Gorder 42 s (§1.2.4). Gorder has the best NBR (cache lines
per neighbourhood) everywhere; BOBA is second on road graphs (Table 1). No size or
compression results; no comparison with the publisher's order.

Break-even (paper's own example, §1.2.4): reorder 16 ms, SpMV 9 → 5 ms (a net loss of 16 − 4 = 12 ms
on the kernel alone; the paper writes "11 ms"), but COO → CSR 8,000 → 5,000 ms. So the
payback comes from the build, not the kernel, and only against random labels.

**Limits.** Authors: no help for uniform degree with a random edge order (§1.2.3, §5.6);
TC slows down; Kronecker graphs gain little. Ours: (a) baseline is random labels;
against an input order that already has locality BOBA can do nothing better than restore
it, and on real exports (SNAP, LAW) the natural order is often good (m1-09: twitter-sym
input ids are already better than every cheap order). (b) The GPU version is
non-deterministic. (c) The result depends on the edge order of the file, so it is not
coordinate-free in the LLP sense (boldi-2011-llp §2).

**Takeaways for Everygraph.**
- BOBA's sequential form is "number vertices by first appearance in the edge list", which
  is the default id policy of m2-07 (`plan/issues/m2-07-id-mapping.md`, acceptance: "any
  other key kind by first appearance in the input ... never hash order"). This paper is
  outside evidence that first appearance beats random/hash order for kernels and for the
  CSR build (Fig. 4). Note one difference: BOBA scans all sources, then all destinations
  (I++J); m2-07 uses the smallest input position over the interleaved stream. Which one is
  better for gaps is untested. Cheapest test: on lj with string keys, compare bits/entry
  and log-gap cost of the two first-appearance variants and of random ids (three
  permutations of one CSR; a few seconds each, inside m2-07's planned test).
- Deterministic by construction in our setting: m2-07 already requires the smallest input
  position at any thread count. No new risk; no new code.
- Do not use BOBA as a compaction order: it cannot beat an already ordered input.

**Safe claims and do-not-claim.** Safe: ordering vertices by first appearance in the
edge list gave 1.36–3.22× end-to-end SpMV speed-ups on a V100 against random labels,
mostly from a faster COO → CSR build (Summary, Fig. 4). Do not claim: gains against the
publisher's order; any compression gain; determinism of the parallel version; gains for
triangle counting (it slowed down).

**Citation leads.** Balaji and Lucia's reordering tool (Graph-Reordering-IISWC18) used for
hub sort; Osama et al. GPU framework; Karantasis et al. SC 2014 (parallel RCM); Merrill
and Garland merge-path SpMV. Venue of a published version: not found in the arXiv record.

**Decision proposed.** adopt as evidence only: it supports m2-07's first-appearance
default; no new code. Add the I++J vs stream-order variant to m2-07's planned test.

## dubuisson-2026-copypredict

```yaml
title: "Copy, Predict, Code the Rest: Lossless Graph Compression with Decoder-Side Neighbor Prediction"
authors: Jimmy Dubuisson
year: 2026
venue: arXiv preprint (cs.SI), v3 of 23 Nov 2026
arxiv: 2605.21510
record: arxiv:2605.21510 (no journal_ref, no DOI)
fulltext: https://arxiv.org/abs/2605.21510 (v3)
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/2026-dubuisson-v2.pdf sha256:0f841f6f9211b8a9c97177cc0841731ea19b4112f7c3e0fdfefbec66bcb65804 (the file is named v2 but its stamp reads arXiv:2605.21510v3, 23 Nov 2026); v1 at /home/tux/graphlab/papers/storage/2026-dubuisson-copypredict.pdf not compared
code: https://github.com/jimbotonic/Adjacently.jl @ ef2432e2f99eb18913c1aa04f0fc5dd9d00593e4 (Julia; cited in ref [9]; not cloned, licence not checked)
read: partial
read_parts: [abstract, §1, §2, §3 (CG streams, Table 2, worked example; CS summary), §4 candidate generators (Table 3, first part), §5.1 accounting and baselines, §5.2–5.5 (Tables 7–11 text), §6 conclusion paragraphs; appendices not read]
retrieved: 2026-11-30
area: r5-storage
cites: [versari-2021-zuckerli, boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** The smallest lossless file for a directed graph, with exact decode.
Three native coders: CB (candidate-bit, sequential only), CG (reference coder, faster), CS-RA
and CG-RA (indexed, per-list queries). A "portfolio" tries several vertex orders (community/LLP,
BP, spectral cluster) and both storage directions, and keeps the smallest file (§1, §3).

**How it works.** Rows are coded as: copy from an earlier row; predict further targets from the
already decoded graph (reciprocal links, neighbours of in-neighbours; Table 3) and code each
proposal's presence with an adaptive mixed probability; code the rest with a popularity-aware
model. A 32-bit range coder with hybrid tokens (K = 5, 150 symbols, 100 contexts) and adaptive
counts serves CG and CS (§3). Models learn online and reset at chunk restarts.

**Results, with their conditions.** AMD EPYC 9655P, 16 cores exposed, one application thread
for the native coders; Julia; warm runs (§5.1).
- Size: on 17 count-matched non-development inputs the selected file is 1.7–58.7 % smaller than
  the best of WebGraph, Zuckerli and published HyperFast (§1, Table 7); uk-2002 1.175 bpe vs
  Zuckerli 1.303. The 17 graphs were reused across development rounds; the author states they
  are not an independent test set (§1).
- Decode: CG takes 2.8–6.1× Zuckerli archive time and 1.8–4.1× WebGraph on 8 large inputs
  (Table 9). CB decodes uk-2002 (292 M arcs) in 407 s (≈0.7 M arcs/s, our division) and enwiki
  in 6,355 s (Table 10).
- Random access: CS-RA cold queries 0.8–107 ms per list (median 9.2 ms) against WebGraph
  0.38–7.01 µs; median ratio ≈8,900×; CS-RA failed with a stack overflow on enwiki (§5.5).
Counted: bytes of the selected file; baselines run only on the original direction and without
the spectral order. Timing rules differ per codec (§5.1).

**Limits.** The author: slow CB decode, sequential only; CS-RA unbounded reference recursion.
Ours: decode rates are 3–4 orders of magnitude below a compute codec; the portfolio's per-graph
search (up to 8 h per arm) is an encoder cost; Julia, not Rust.

**Takeaways for Everygraph.**
- Codec 0, hub handling: none.
- Compact tier (m2-20): it fails m2-20's random-access need (ms per list). As a pure archive it
  sets a size frontier only. The one transferable idea is the portfolio: try both directions
  (G and Gᵀ) and keep the smaller. Cheapest test: count codec-0 bits on lj and twitter-sym for
  out-lists vs in-lists in the m1-16 census (sizes only).
- Determinism: exact decode, but adaptive mixing in floating point would need care in a port.

**Safe claims and do-not-claim.** Safe: "a 2026 preprint reports files 1.7–58.7 % smaller than
WebGraph and Zuckerli on 17 graphs, at decode rates far below both (Dubuisson 2026, Tables
7, 9, 10)". Do not claim: these as independent results (development reuse, single author,
preprint), or any random-access suitability.

**Citation leads.** HyperFast (hyperbolic-embedding compression); Backlinks scheme (Chierichetti
et al.); CLOVE; Petri–Mackenzie BP implementation.

**Decision proposed.** reject for Everygraph's tiers; monitor as the size frontier.

## ellmann-2026-csveee

```yaml
title: "One Pass to Parse Them All: Fused Parallel CSV Processing"
authors: Simon Ellmann, Thomas Neumann
year: 2026
venue: PVLDB 19(11), pp. 3579–3591
doi: 10.14778/3836663.3836710
record: crossref:10.14778/3836663.3836710
fulltext: https://www.vldb.org/pvldb/vol19/p3579-ellmann.pdf
local: /home/tux/graphlab/papers/ingest-query/2026-ellmann-csveee.pdf sha256:8e409efbc11fdd7e1509fdf2a3d26efa5d15a43afba9cada5bb4a05935b32161
code: https://github.com/ackxolotl/csveee @ 02f19322dabf70b412b53721e1f834a50d66b85a (2026-11-18, MIT OR Apache-2.0; crates.io csveee 0.2.1); artifact https://github.com/ackxolotl/csveee-evaluation @ 09dcd0aa5631d9ec631acf5b336a7c97ff62c413 (2026-07-23, no licence file; vendored csveee 0.1.0)
read: full
read_parts: [§1–7, Tables 1–3, Figs. 1–12, refs; crate src/scheduler/merge.rs:24-123, src/error.rs:1-80, Cargo.toml, CHANGELOG.md, README.md; artifact vendor/csveee/src/parser/mod.rs:345-397, src/lib.rs:1-4,42-49, Cargo.toml, rust-toolchain.toml, benchmarks/processing/src/main.rs:60-150]
retrieved: 2026-11-30
area: r5-storage
cites: [langdale-2019-simdjson, stehle-2020-parparaw, ge-2019-speculativecsv, muehlbauer-2013-instantloading]
cited_by: []
```

**Problem and contract.** Parallel parsing of real CSV files (any delimiter, quotes, `""` or
backslash escapes, LF/CRLF, records that span lines) on a multicore CPU, fused with the user's
processing in one pass. The user gives a fixed field count N (const generic in the paper) and three
closures: `init` (per-chunk state), `acc` (fold one record, may reject it), `merge` (fold chunk
states in file order) (§3.2, Fig. 4). Output = `merge` over chunk states in file order. All input
is UTF-8 validated (§4.6). No skip-and-continue: a file that fails under every assumption is
rejected (§6 "Richer Error Recovery").

**How it works.** The file is cut into equal 1 MiB chunks; threads take chunks from an atomic
counter (§4.1). A chunk owns the records whose first byte lies in it and reads past its end to
finish the last one (§3.2). Each chunk is parsed under assumptions in priority order: first "out
of quotes", then "in quotes" (§4.3). A wrong assumption is detected by the oracle: wrong field
count, invalid UTF-8, or an `acc` error such as a failed type conversion (§3.1, "Dual role of
f_acc"). A sequential merge walks chunks in order with a cursor and keeps the pass whose first
record starts where the previous chunk's last record ended (§3.2, Fig. 3). If no pass matches, the
chunk must be reparsed from the cursor ("false positive"). Per 64-byte vector: compare masks for
delimiter, terminator, quote; quote mask → in-quote mask by prefix XOR (carry-less multiply);
field-begin, field-end and remove masks by shifts (Fig. 5); field count checked with `pext` +
`popcnt` against a rotated pattern (Fig. 6). Set bits are turned into offsets by a scalar loop
(§4.4). I/O uses per-thread `read` into a double-mapped ring buffer; one shared `mmap` scaled to
only 34 GB/s versus 183 GB/s with `read` (§4.5).

**Results, with their conditions.** Server: AMD EPYC 9745, 128 cores / 256 threads, 2.4/3.7 GHz,
1 TB DDR5, measured memory bandwidth 240 GB/s (Table 2, §5.1). rustc 1.95 nightly, `-C
target-cpu=native`. One warm-up run, then mean of ten runs (§5 "Datasets"): the 79 GB lineitem file
fits in RAM, so the runs are warm page cache (the paper does not say "page cache"; our inference).
- Thread scaling, record counting only, TPC-H lineitem SF100 (16 columns, ~130 B/record, our
  arithmetic): 1 thread 1.8 GB/s quoted mode, 2.1 GB/s unquoted; Rust `csv` 0.7 GB/s; peak
  181 GB/s unquoted at 198 threads, 167 GB/s quoted at 256 threads (§5.2, Fig. 10).
- Type conversion, all threads, lineitem: baseline count 188 GB/s; one `u32` field per record
  (`str::parse::<u32>`, overflow-checked) 186 GB/s; all 16 columns typed (u64, f64, chrono
  dates) 40 GB/s, 4.7× slower (§5.5 table; artifact benchmarks/processing/src/main.rs:60-150).
  40 GB/s over 128 cores is ~0.31 GB/s per core (our arithmetic).
- Cost per input byte (8 synthetic 100 MB files, Table 3): SIMD core ~1 cycle/byte, constant;
  index construction ~0.5 cycle/byte for 5–10 B fields (plain-small, quoted-small); more with
  escapes; UTF-8 validation nearly free (§5.3, Fig. 11). Record counting only.
- 1,000 Kaggle files: speedups vs Rust `csv` up to ~256× above 10 GB, slower below 100 KB
  (Fig. 9a). csveee rejects 45 files (26 bad UTF-8, 13 field counts, 6 line endings) (§5.1).
- Speculation: of 885K chunks, 74.6% succeed on pass 1, 21.0% more on pass 2, "95.5%" combined
  (the two figures sum to 95.6%); 725 files all on pass 1; no false-positive reparse occurred.
  The oracle was structural only (field count + UTF-8). A Project Gutenberg file with 700 KiB
  records and 0.1% first-pass success still ran at 4.9 GB/s (§5.4).
What is counted: parse + count (or one fold); no output is materialised, sorted or written. I/O
from page cache is included. Header sniffing is done by DuckDB's sniffer outside the timing.

**Limits.** Fixed field count in the paper; `flexible()` mode exists in the crate but then the
oracle rejects little and wrong passes run to the chunk end (crate README "How it works"). On
files below ~1 MB setup costs dominate. Single-byte special characters only. Errors carry a byte
offset, not a line number (crate src/error.rs:3-8; artifact src/lib.rs:42 `Position` "not used
yet"). `acc` may see the same bytes twice under a wrong assumption (README "Usage"), so its side
effects must be chunk-local. Code status, verified:
- Paper artifact (csveee 0.1.0): nightly only (`#![feature(generic_const_exprs, portable_simd,
  ...)]`, src/lib.rs:1-4; rust-toolchain `nightly`); merge on mismatch calls
  `unimplemented!("this file cannot be parsed with this parser")` (vendor/csveee/src/parser/mod.rs:383-384).
  The paper states the same (§4.1).
- Crate 0.2.1 / main @02f1932: builds on stable Rust 1.89 (CHANGELOG 0.2.0), runtime ISA
  dispatch (AVX-512, AVX2, SSE2, NEON), builds for wasm32-unknown-unknown with `parse_slice` /
  `parse_stream` and no threads, copying ring buffer (CHANGELOG 0.2.1). The false-positive reparse
  is implemented: src/scheduler/merge.rs:86-123 calls `reparse(expected, chunk_end)` sequentially.
  A DFA backend covers dialects the SIMD path does not. 129 `unsafe` occurrences in src (grep
  count), depends on `libc`. No wasm simd128 path was found in src/parser/simd/isa.rs (x86_64 and
  aarch64 only). README quotes "4.7 GB/s with the DFA parser on stable", which conflicts with the
  CHANGELOG; not resolved.

**Takeaways for Everygraph.**
1. Per-thread comparison (m2-05). csveee's 1.8–2.1 GB/s per thread is record counting on
   ~130 B records with 16 fields; no integer is parsed. Our 0.72 GB/s per thread includes two
   integer conversions per ~15–20 B line. csveee never measured the dense-number case; its only
   full-typing number is ~0.31 GB/s per core (40 GB/s / 128 cores). So "behind 2–3× per thread on
   the number path" (sota-ingest-query.md, table row #32) is not supported by this paper. Cheapest
   test: build csveee 0.2.1 (stable) in a lab crate, parse orkut's text with `acc` doing
   `u32` parse of both fields into a per-chunk Vec, at 1 and 16 threads from page cache; compare
   GB/s and cycles/byte with `text_parse` example.
2. Chunk-boundary exactness. Our product reader (crates/everygraph-ingest/src/text/mod.rs:31-37)
   forbids line breaks inside quotes, so newline resync is exact and needs no speculation. Keep
   that. If multi-line quoted fields are ever needed, csveee's merge + reparse gives output equal
   to a sequential parse provided `acc` is pure per chunk; Everygraph's pass 1 sets bits in a
   shared id bitmap (79446ebc88b2:lab/b1-core/crates/glab-core/src/ingest.rs:3-4), which is not discardable, so
   a speculative pass would corrupt it. ParPaRaw-style quote parity is the simpler exact path.
3. Determinism. Chunks have fixed size, the merge is sequential in chunk order, and the reported
   error is the one of the first chunk in file order. So results do not depend on thread count
   (D14-compatible), but they depend on chunk size if `merge` is not associative; Everygraph
   already fixes 4 MiB chunks by offsets.
4. Error reporting. Byte offsets only. Our line-number contract (ux-contract § 6.1) needs a
   per-chunk newline count + prefix sum; csveee would not give it.
5. I/O. Per-thread `read` beat one shared `mmap` 183 vs 34 GB/s at 128 cores (§4.5). At 16
   threads this effect is unmeasured; relevant to ByteSource only if we see mmap scaling limits.
6. Dependency: MIT OR Apache-2.0, pure Rust plus `libc`, stable, wasm build claimed. Pre-1.0,
   "API not stable" (README Status). Do not adopt as a core dependency now.

**Safe claims and do-not-claim.** Safe: "csveee reaches 1.8–2.1 GB/s per thread counting
records of TPC-H lineitem on a Zen 5 EPYC, and 167–181 GB/s on 128 cores from memory"; "typing
all 16 lineitem columns cuts throughput 4.7×"; "the published crate (0.2.x) builds on stable Rust
and implements the false-positive reparse". Do not claim: that csveee parses integers at 2 GB/s
per thread; that its numbers are cold-cache or disk numbers; that the paper's artifact handles
false positives; that speculation can change output (it cannot once reparse exists, if `acc` is
chunk-pure).

**Citation leads.** Kumaigorodski et al., "Fast CSV loading using GPUs and RDMA", BTW 2021
(CUDAFastCSV; low). Crotty, Leis, Pavlo, "Are you sure you want to use mmap...", CIDR 2022
(medium: I/O backend choice). van den Burg et al. 2019 and Döhmen et al. 2017 on dialect detection
(low: m2-05 delimiter/header detection). DuckDB CSV reader source (speculation by schema; medium).
zsv parallel mode miscounts quoted rows (§5.1 footnote; low).

**Decision proposed.** experiment — one lab benchmark of csveee 0.2.1 on our integer edge lists
(test 1) to get a real per-thread number for the dense-integer case. Do not adopt the
speculation design: our line-only records already make chunking exact.

## faldu-2019-dbg

```yaml
title: A Closer Look at Lightweight Graph Reordering
authors: Priyank Faldu, Jeff Diamond, Boris Grot
year: 2019
venue: IISWC 2019 (IEEE International Symposium on Workload Characterization), pp. 1–13
doi: 10.1109/IISWC47752.2019.9041948
arxiv: 2001.08448
record: crossref:10.1109/iiswc47752.2019.9041948; arxiv:2001.08448
fulltext: https://arxiv.org/abs/2001.08448 (v2)
local: /home/tux/graphlab/papers/storage/2020-faldu-dbg.pdf sha256:477bec16895d8297fff7d36e6ed1b957e24025580105fe360a2ac673fc66f709
code: https://github.com/faldupriyank/dbg @ 3737683c0a0bcff6469a4691c16f51425a6bbfd3 (Apache-2.0, LICENSE on raw.githubusercontent; repo also carries Ligra, GAP and Balaji et al. code under their own licences); read ligra/dbg.h only (fetched, not cloned)
read: full
read_parts: [§I–VII, Listing 1, Tables I–XII, Figs. 3–11; code ligra/dbg.h:313–375 (generateDBGMapping)]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, balaji-2018-reordering, shun-2015-ligraplus]
cited_by: [koohiesfahani-2021-localityanalysis, drescher-2023-boba, zhang-2025-frontorder, chen-2026-rebo]
```

**Problem and contract.** A lightweight, skew-aware vertex order for in-memory graph
analytics (Ligra, 40 threads). Goal: pack hot (high-degree) vertices' properties into few
cache lines while keeping the input order's community structure. Results unchanged (roots
mapped, §V-A).

**How it works.** Listing 1: K groups with geometric degree ranges; each vertex goes to
the group of its degree; within a group the input relative order is kept; groups are laid
out hottest first. Default 8 groups: [32A, ∞), [16A, 32A), …, [A, 2A), [A/2, A), [0, A/2),
A = average degree (§V-C). Sort, HubSort and HubCluster are special cases (Table V). Code
(`ligra/dbg.h:313–375`): integer A = m / n; thresholds with `<=`; one OpenMP
`schedule(static)` pass into per-thread bucket lists, joined in thread order. That is a
stable partition: the result does not depend on the thread count. Memory: the bucket lists
and the new-id array, about 8 bytes per vertex. Degree used: out-degree for pull-push
kernels, in-degree for push kernels (Table VIII), a per-kernel choice.

**Results, with their conditions.** 2× Xeon E5-2630 v4 (Broadwell, 25 MB LLC each), 40
threads, 128 GB, THP on; 10 timed runs after one warm-up, CoV ≤ 2.3% (§V-B). Baseline =
"no reordering" = the dataset's input order. Graph loading excluded.
- Speed-up excluding reorder time, mean of 40 points (Fig. 6, §VI-A): DBG 16.8%, Gorder
  18.6%, HubCluster 11.6%, Sort 8.4%. Unstructured inputs (kr, pl, tw, sd): DBG 28.1%,
  Gorder 31.5%. Structured inputs (lj, wl, fr, mp): DBG 6.5%, Gorder 6.9%, Sort −3.7%,
  slow-downs up to 38.4% for Sort/HubSort; DBG worst −4.9% on 4 points.
- PRD (push) slows with most orders (coherence traffic, Fig. 9).
- Random relabelling costs 9.6–28.5% (Radii, cache-block granularity, Fig. 3).
- No-skew graphs (uniform, road): skew-aware orders change time by ≤ 1.2% (Fig. 7).
- With reorder time (Fig. 10, tw, sd, fr, mp): DBG net +6.2% mean, net gain on 14 of 20
  points, up to 31.4%; Gorder down to −96.5%.
- Break-even in PageRank iterations (Table XII): DBG 1.9 (tw), 2.4 (sd), 3.2 (fr), 4.4
  (mp); Sort 3.3–18.2; Gorder 112–1,359, and that is after dividing Gorder's single-thread
  time by 40 (§V-C), an optimistic assumption.
- SSSP: DBG needs about 8 traversals to net +11.5% (Fig. 11).
- Not measured: compressed size, BFS alone, memory, cold cache.

**Limits.** The authors': gains depend on skew and on whether the input order is
"structured"; small graphs (lj, wl) fit their hot set in L3 and gain little. Ours: their
"structured" label is defined by Random's slow-down (> 25%, Table IX), a property of the
input order, not of the graph. Sizes not measured. The degree choice per kernel means one
stored order cannot be "the DBG order" for all kernels.

**Takeaways for Everygraph.**
- m1-09 already has a `dbg` arm (8 groups). Its numbers agree in shape: Friendster
  (structured here, fr) PageRank 0.54, BFS 0.75, WCC 0.82; twitter-sym BFS 0.78, WCC 0.66;
  bits −8.6% Friendster, −3.1% twitter-sym, +2.5% lj (m1-09 `results/README.md`). DBG's
  paper reports fr PR gains only in a bar chart, so no like-for-like ratio.
- DBG is the cheapest locality win: one stable pass, deterministic at any thread count
  (verified in the code), O(n) memory, pure Rust in ~30 lines, wasm-safe. It costs 0.1–1.7 s
  in m1-09. Break-even of 2–5 PageRank iterations (Table XII) makes it a candidate for a
  planner-time working copy (not the stored order), when a kernel is run many times.
- For storage, DBG is not a size order (+2.5% on lj). The log-gap gate of m1-09 would reject
  it where it hurts.
- Cheapest falsifiable test: in m1-09, compare `dbg` built from in-degree against
  out-degree on Friendster PageRank (pull) and on bits.

**Safe claims and do-not-claim.** Safe: on a 40-thread Broadwell with Ligra, DBG gave 16.8%
mean speed-up over the input order across 40 kernel × graph points, against 18.6% for Gorder
(§VI-A); DBG amortizes in 2–5 PageRank iterations on four billion-edge graphs (Table XII).
Do not claim: that DBG reduces storage size; Gorder's break-even as measured (it is divided
by 40); per-kernel numbers beyond the text (bars only).

**Citation leads.** Faldu et al. GRASP (HPCA 2020, domain-specialized cache management,
ref [44]); Mukkara et al. BDFS (MICRO 2018, ref [37]); Zhang et al. Cagra (ref [5]); Beamer
GAP; Jaleel et al. RRIP.

**Decision proposed.** experiment: already an m1-09 arm; consider it as an opt-in in-memory
working-copy order for repeated kernels, never as the stored default.

## feng-2023-kuzu

```yaml
title: KÙZU Graph Database Management System
authors: Xiyang Feng, Guodong Jin, Ziyi Chen, Chang Liu, Semih Salihoğlu
year: 2023
venue: CIDR 2023
doi: none (CIDR proceedings have no DOI)
record: none — Semantic Scholar returned 429 on three tries; Crossref has no CIDR record. Bibliographic data from the paper's title page (CC BY 4.0)
fulltext: https://www.cidrdb.org/cidr2023/papers/p48-jin.pdf (CIDR open proceedings)
local: /home/tux/graphlab/papers/ingest-query/2023-jin-kuzu.pdf sha256:01dc584f203c4a183431beab17d956ee5fcefabd2b834f0b90e505a4d0c1a1b6
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266 (MIT; Kùzu fork, clone at /home/tux/graphlab/scratch/competitors/ladybug)
read: full (paper); code partial
read_parts: [§1–6, Tables 1–3, Figs. 1–6; code: CMakeLists.txt:181-185, cmake/templates/system_config.h.in:46-58, src/include/common/constants.h:80-81, src/include/storage/table/csr_node_group.h:85-135, src/include/storage/compression/compression.h:115-121]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** An embeddable, disk-based, transactional but read-optimized
graph DBMS (property graph model, openCypher). The paper is mostly about the query
processor (factorized vectors, ASP-Join, multiway WCO join); storage gets one paragraph
(§2).

**How it works.** Storage (§2, p. 2): structured node properties in "vanilla column files";
edges double-indexed (forward and backward) in CSR adjacency indices holding neighbour ids
(and labels unless DDL fixes them); edge properties in separate CSR structures "parallel"
to the adjacency, also double-indexed, "this has storage and update costs" but gives
sequential scans of a node's edges and their properties in both directions. Hash primary-key
index per node table. Buffer manager with fixed 4 KB pages and GClock. WAL; one writer,
many readers, serializable (§2, p. 3). The paper does **not** describe node groups or
compression. The code of the Ladybug fork (not the 2023 system) shows: node groups of
2^17 rows (`CMakeLists.txt:181`); CSR regions of 2^10 lists with a packed-CSR gap density of
0.8 to 1.0 (`constants.h:80-81`, `csr_node_group.h:102-112`), i.e. PMA-style gaps for
in-place inserts; a scan pins one persistent chunked group plus a list of in-memory groups
(`csr_node_group.h:120-134`), i.e. a per-node-group base plus in-memory delta merged at
checkpoint; column compression kinds: uncompressed, integer bitpacking, boolean bitpacking,
constant, ALP floats (`compression.h:115-121`). No gap/delta coding of neighbour ids appears
in that list.

**Results, with their conditions.** 2 × E5-2670 (16 cores), 256 GB, 8 threads, 64 GB buffer
pool, best of 3 (§4). LDBC-SNB SF100 short reads: Kùzu wins 2–4-hop reads, DuckDB 0.4 wins
1-hop (Table 1). Selectivity sweeps (Table 2) and cyclic queries on web-BerkStan and LJ
(Table 3). **No storage size, load time or update measurement.** Not relevant to analytics
kernels.

**Limits.** Authors: vision paper; outer joins not optimized; cardinality estimates are
magic constants (§3.6). Ours: the storage claims are design statements without numbers.

**Takeaways for Everygraph.**
- (b) Supports Everygraph's split: hot edge properties stored in CSR order next to the
  adjacency, so a list scan reads its properties sequentially (§2). Kùzu pays a second
  copy for the backward direction; Everygraph's `.in` side would pay the same.
- (b) Lightweight column encodings in the fork (bitpacking, constant, ALP;
  `compression.h:115-121`) are per-chunk choices, not Arrow buffers. Evidence that a
  graph store chose lightweight codecs over plain buffers for properties; it gives no
  numbers.
- (c) Kùzu's answer to updates is gapped CSR per node group plus in-memory deltas merged at
  checkpoint (code). Same shape as base + segments, but mutable in place; gaps cost space.
- (a) 4 KB pages with WAL and a single-writer commit — a database file, not a
  hash-checked, append-only container. Determinism of bytes: says nothing.

**Safe claims and do-not-claim.** Safe: "Kùzu stores edge properties in CSR structures
parallel to the adjacency, in both directions (CIDR 2023, §2)." Do not cite the CIDR paper
for node groups or compression; cite the code at a commit, and say it is the Ladybug fork.

**Citation leads.** Gupta, Mhedhbi, Salihoglu, "Columnar Storage and List-based Processing
for GDBMSs" (PVLDB 14, 2021, doi 10.14778/3476249.3476297) — the storage design Kùzu
implements; A+ Indexes (ICDE 2021); Kùzu SIGMOD Record 2023 (doi 10.1145/3631504.3631514).

**Decision proposed.** monitor; queue Gupta et al. 2021 for property-column layout (b).

## feng-2026-ruleupdate

```yaml
title: "Enabling Efficient (Direct) Update on Rule-Based Compressed Graph"
authors: Lin Feng, Feng Zhang, Zheng Chen, Yuxin Tang, Jiawei Guan, Xiaowei Zhu, Xiaoyong Du
year: 2026
venue: Proc. ACM Manag. Data 4(1) (SIGMOD 2026), article 32, 27 pages
doi: 10.1145/3786646
record: crossref:10.1145/3786646
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2026-feng-ruleupdate.pdf sha256:361768de7dc9610a406d373465e638c6babc101d5f3a1ce6a7dcd40170e9b899
code: none found in the paper
read: full
read_parts: [§1–7, Axioms 1–3, Theorems 1–2, Alg. 1, Tables 1–6, Figs. 3, 8–13 text]
retrieved: 2026-12-01
area: r5-storage
cites: [chen-2023-compressgraph, dhulipala-2019-aspen, fuchs-2022-sortledton, su-2025-revisiting, boldi-2004-webgraph, brisaboa-2009-k2trees]
cited_by: []
```

**Problem and contract.** Insert and delete edges in a CompressGraph-style rule grammar
without decompressing it. The decompressed graph after updates must equal the updated graph
(Definition 1).

**How it works.** Adjacency lists stay separate in the root rule (Theorem 1). An index list
per vertex samples (neighbour, path of rule offsets) every I = 10 entries up to depth D = 10;
lookup is binary search, then a bounded scan (Theorem 2). Insertions go to an uncompressed,
sorted delta buffer; at 100,000 edges it is compressed into an L1 subgraph; 10 L1 subgraphs
merge into L2 (§5.3). Deletions copy-on-write the affected rules, then background "rule
folding" and recompression every 100,000 deletions (§5.4).

**Results, with their conditions.** i7-12700K, 128 GB, 20 threads for batch updates. Seven
graphs chosen for "degree ≥ 100" regularity (Table 1: pkustk14, coPapers DBLP and Citeseer,
dielFilterV3clx, RM07R, hollywood-2009, sk-2005), plus LDBC SNB SF10 and R-MAT.
- Compression ratio over CSR on those graphs: 2.30 (hollywood) to 11.40 (RM07R); sk-2005 5.67
  (Table 1).
- Peak RSS, 100,000 updates (Table 4): sk-2005 30,404 MB against WebGraph decompress-recompress
  34,020 MB, Aspen 45,568 MB, Sortledton 65,810 MB; "50.1% less than the best dynamic
  compressed system" on average.
- Batch of 100,000 updates: orders of magnitude faster than decompress-recompress; 2.86×
  faster than Teseo, 5.24× than Sortledton; Spruce is faster (Fig. 9).
- LDBC SF10 update workloads: 35.4× Sortledton's throughput at 62.7% of its memory, helped by
  "shallower compression rules" on that graph (§6, Fig. 12).

**Limits.** Dense graphs by selection; the authors advise compressing a delta only when its
edges exceed its vertices by about two orders of magnitude (§5.3). No social graph of our kind
for size. Rule ids and order inherit CompressGraph's non-determinism (`chen-2023-compressgraph`).

**Takeaways for Everygraph.** No change to r5's verdict on rule compression (monitor, § 3).
For r9 nothing changes either: its update design is a base plus an uncompressed sorted delta
plus periodic merges in two levels, which is the base-plus-segments shape already in T19 and
m9-04; the paper measures it only on a rule base. So r9 need not cite it.

**Safe claims and do-not-claim.** Safe: on graphs of average degree ≥ 100, direct updates on
a rule-compressed graph kept peak memory at 30.4 GB for sk-2005 against 45.6 GB for Aspen and
65.8 GB for Sortledton (Table 4). Do not claim: any compression ratio on sparse social graphs.

**Citation leads.** GraphZIP; ZipG; dynamic k²-tree; Spruce (carded by r9).

**Decision proposed.** monitor (with the rule tier).

## fontana-2024-webgraphrs

```yaml
title: "WebGraph: The Next Generation (Is in Rust)"
authors: Tommaso Fontana, Sebastiano Vigna, Stefano Zacchiroli
year: 2024
venue: Companion Proceedings of the ACM Web Conference 2024 (WWW '24 Companion), pp. 686–689
doi: 10.1145/3589335.3651581
record: crossref:10.1145/3589335.3651581
fulltext: local copy (open author version)
local: /home/tux/graphlab/papers/storage/2024-fontana-webgraphrs.pdf sha256:4750350a9acecbed868d5be8e1e1b4389d0dbcfa7d897aed5ee8c048b693986f
code: https://github.com/vigna/webgraph-rs (code read in webgraph-rs-2026 @ e143cbc8, Apache-2.0 OR MIT)
read: full
read_parts: [§1–7, Tables 1–2]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** A clean-slate Rust port of the WebGraph framework (BV format), with
crates dsi-bitstream (bit streams read by words), sux (composable Elias–Fano with rank/select),
epserde (ε-copy memory-mapped deserialization) and mem_dbg. Same BV format and semantics as
the Java version.

**How it works.** Word-at-a-time bit reading with native endianness and optional decode
tables for small codes (§4). A monomorphic decoder with static dispatch, and one with function
pointers for any parameters. Graph pointers in Elias–Fano. Labels are "labelings" zipped onto
graphs; BV components may use any encoder (§4).

**Results, with their conditions.** Rust 1.75 vs GraalVM 21 Java; enwiki-2023 and eu-2015 on an
i7-12700KF, swh-2023 on a Xeon Gold 6342; best of 3; random access = successors of 10 M random
nodes; BFS = whole-graph visit (§5).
- Sizes (Table 1): enwiki-2023 13.55 bits/arc (deg 24.9), eu-2015 1.19 (deg 85.7), swh-2023 3.07.
- Random access ns/arc (Table 2): enwiki 61 → 31, eu-2015 24 → 17, swh 104 → 47 (Java → Rust).
  Our product: enwiki ≈ 31 ns × 24.9 ≈ 0.77 µs per list.
- BFS ns/node: enwiki 1,450 → 734; eu-2015 1,580 → 971; swh 1,140 → 359.
- Future work: ANS gives a further 10–15 % (eu-2015 hc 0.9 → 0.8 bits/arc) at about half the
  decode speed (§6).
Counted: one thread, warm. Left out: multithreaded scans, comparison with byte codecs, wasm.

**Limits.** The authors: Rust version not yet at feature parity. Ours: only three graphs, two
machines; no list-length breakdown; 31 ns/arc is ≈30 M arcs/s per thread on a social-like graph,
far below a byte codec; nothing on wasm32 (the issue m2-15 records native dependencies).

**Takeaways for Everygraph.**
- m2-15 (webgraph feature): this is the dependency's design paper. The ≈100 M arcs/s figure in
  m2-15 matches eu-2015 (17 ns/arc) but not enwiki (31 ns/arc); quote per graph.
- Compact tier (m2-20): BV through webgraph-rs gives ≈0.77 µs per enwiki list (estimate from
  Table 2); random access at that cost is acceptable for an archival tier.
- Codec 0: no change.
- Cheapest test: none new; m2-15 acceptance covers import time.

**Safe claims and do-not-claim.** Safe: "the Rust WebGraph reads successors at 17–47 ns/arc
in random access, 1.4–2.2× faster than Java (Fontana et al. 2024, Table 2)". Do not claim: a
general arcs/s figure for BV, any wasm support, or the ANS numbers as measured results (they
are preliminary, §6).

**Citation leads.** Cologni–Vigna WAW 2026 (missing, see webgraph-rs-2026); Koohi Esfahani et
al. trillion-scale datasets (BigData 2023); ε-serde docs.

**Decision proposed.** monitor (input to m2-15; no new experiment).

## fuchs-2022-sortledton

```yaml
title: "Sortledton: a Universal, Transactional Graph Data Structure"
authors: Per Fuchs, Domagoj Margan, Jana Giceva
year: 2022
venue: PVLDB 15(6):1173-1186
doi: 10.14778/3514061.3514065
record: crossref:10.14778/3514061.3514065
fulltext: https://www.vldb.org/pvldb/vol15/p1173-fuchs.pdf
local: /home/tux/graphlab/papers/dynamic/2022-fuchs-sortledton.pdf sha256:b4cf3b014be787cbee34ce34de99c20fcf902ca2e95869df51d2e375766f755d
code: https://github.com/PerFuchs/gfe_driver (not cloned)
read: full
read_parts: [pp. 1173-1184: §§1-9, Tables 1-2, Figs. 4, 6-14 (text and captions)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [su-2025-revisiting, yu-2024-lsmgraph]
```

**Problem and contract.** An in-memory graph store that takes single-edge transactional
updates (MVCC, serializable) while analytics, traversals and triangle counting run on
consistent snapshots (§§1-3). Durability is out of scope: "we propose using group
commits, command write-ahead logging, and snapshotting ... However, we do not implement
it" (p. 1179); disk logging is off for all systems in the evaluation (§7, p. 1180).

**How it works.** Adjacency-list design: a two-level concurrent vector maps dense vertex
ids to records (Fig. 5). Each neighbourhood is a sorted set: a power-of-two sorted vector
below the block size, an unrolled skip list of sorted blocks (fill 50-100%) above it
(§4.2, Fig. 6). Block size 512 in the evaluation (§7). Edge properties sit at the end of
each block, in edge order ("columnar", §4.2). Versions are a linked list behind the edge
only when an edge has more than one version (§5). A sparse-to-dense id translation
(hash map plus vector) costs 2|V| (§7.3). The analysis in §3 drives the design: blocks of
>= 256 edges scan as fast as one contiguous vector (Fig. 4b); a dense id domain matters
more (up to 6x, Fig. 4c) than sequential vertex order.

**Results, with their conditions.** Dual Xeon E5-2680v4, 256 GB, gcc 10.2, median of 5
(§7). Graphs: Graphalytics set, stored as undirected with 8 B per vertex and 16 B per
weighted edge (Table 1). Up to 4.8 M checked inserts/s at 56 threads on graph500-24
(Fig. 12). Kernels within 1.22x of CSR on average (abstract; Fig. 13). Memory on
graph500-24 in the insert/delete mix (Fig. 11c, §7.3): Sortledton 18 GB, Stinger 27 GB,
Teseo 48 GB, against 8.3 GB for a static CSR, so 2.1x; the authors attribute it to 75% block
fill and the 2|V| translation. Left out: the CSR baseline is uncompressed with 16-byte
weighted edges; no compressed store; no persistence cost; the "1.2x of CSR" is an average
over kernels and graphs where some cells are missing (Fig. 13).

**Limits.** Authors: per-vertex locks hurt bursty, creation-ordered loads (Fig. 10,
§7.2); delete_vertex is O(D). Ours: no file format at all; the store is pointer-linked
blocks. Its memory (about 2x a 16 B/edge CSR) is far above the `.eg` base (2-3 B/entry).

**Takeaways for Everygraph.**
(a) Container: says nothing. (b) Property columns: one small point that agrees with ADR
0009/0028: hot edge properties stored in the same order as the adjacency, apart from it
(§4.2). (c) Base plus segments: Sortledton argues against read- and write-optimized
segments ("lower read performance or reduced freshness", unstable throughput, §8 and
Fig. 11b). That critique targets freshness at single-edge granularity, which Everygraph
does not promise; m9-04 appends batches and commits. Two measured points do transfer:
blocks of >= 256 neighbours lose nothing on scans (Fig. 4b), so segment merges need not
produce one contiguous list per node to keep scan speed; and a dense id domain is worth
more than vertex order (Fig. 4c), which supports ADR 0028's layered dictionary that keeps
every id dense on growth. Cheapest test: the m9-04 run-count experiment.

**Safe claims and do-not-claim.** Safe: "an in-memory transactional sorted-set store used
about 2.1x the memory of an uncompressed weighted CSR on graph500-24 and ran Graphalytics
kernels within 1.2x of it on average (Fuchs et al. 2022, Fig. 11c, Fig. 13)". Do not claim it
persists, or that its 2.1x holds against a compressed base. Do not cite the 1.2x for
billion-edge graphs beyond those in Fig. 13.

**Citation leads.** Teseo (PVLDB 2021); LLAMA (ICDE 2015) for multi-snapshot CSR runs;
GraphOne (FAST 2019); unrolled skip list of Platz et al.; Gupta et al. on columnar edge
properties (ref. [24] there, "Columnar storage and list-based processing for graph DBMSs",
Kuzu line of work).

**Decision proposed.** monitor. No format consequence; the block-size and dense-id
measurements are inputs for m9-04.

## gabert-2021-pigo

```yaml
title: "PIGO: A Parallel Graph Input/Output Library"
authors: Kasimir Gabert, Umit V. Catalyurek
year: 2021
venue: 2021 IEEE International Parallel and Distributed Processing Symposium Workshops (IPDPSW), pp. 276–279
doi: 10.1109/IPDPSW52791.2021.00050
record: crossref:10.1109/IPDPSW52791.2021.00050
fulltext: copy already in the archive (IEEE Xplore print, 4 pages); open copy listed in docs/research/sota-ingest-query.md (graphanalysis.org/GrAPL2021)
local: /home/tux/graphlab/papers/ingest-query/2021-gabert-pigo.pdf sha256:700975ff09ff08b1ed17066088e14dba2867febdab9d00a21510dbeaaba59b27
code: https://github.com/GT-TDAlab/PIGO @ 1662bcf0ce5c9460700fa3b370cce046022fd972 (BSD-3-Clause; commit dated 2026-09-23, unreleased after v0.6 of 2022-03-24, so not the code of the paper)
read: full
read_parts: [§I–IV, Algorithm 1, Figs. 1–9 (Figs. 1, 7, 8, 9 read from page renders at 150–600 dpi), include/pigo/impl/csr.impl.hpp:45–250 and 531–620, coo.impl.hpp:403–500, pigo.impl.hpp:40–75, CHANGELOG.md]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [koohiesfahani-2024-paragrapher, sahu-2025-gvel]
```

**Problem and contract.** A header-only C++11 library (OpenMP) that reads a graph file into
memory as COO or CSR, and writes COO or CSR files (§II). Input: ASCII edge list (EL),
adjacency list (AL), Matrix Market, and PIGO binary files. Output: arrays in RAM. Ids are
used as they are: `n = max id + 1` (coo.impl.hpp:496–499); there is no id dictionary. No
memory budget; the whole file is memory-mapped (pigo.impl.hpp:47–73: `open(… O_DIRECT)`,
then `mmap(MAP_SHARED|MAP_NORESERVE)` and `madvise(MADV_WILLNEED)`; the `O_DIRECT` flag
has no effect on a mapping, so reads go through the page cache). Optional template flags:
symmetrize, keep upper triangle, drop self-loops (coo.hpp:63–73, all off by default).

**How it works.** Text read in two passes (§II-B, Algorithm 1). The file is split into
equal byte ranges per thread; each thread moves its range start to the next line
(§II-E). Pass 1 counts newlines (and integers for AL) per thread. A prefix sum gives each
thread its write position. Pass 2 parses again and writes the integers. The COO is
therefore in file order, independent of the thread count (coo.impl.hpp:403–500). EL → CSR
is a second step, `convert_coo_` (csr.impl.hpp:110–250): degree count with
`omp atomic` on one shared array (l. 171–176), per-thread prefix sum of degree ranges
(l. 179–214), then a scatter of each COO entry with `omp atomic capture` on a per-node
cursor that counts down (l. 231–244). Sorting (`sort()`, l. 531–570: `std::sort` per list)
and deduplication (`new_csr_without_dups()`, l. 572 ff., which sorts first and then builds a
second CSR) are separate calls; `CSR::read_` does not call them (l. 45–66).

**Results, with their conditions.** Machine (§III): 2× Xeon E5-2695 v4 (2 × 18 cores,
2.1 GHz), 1 TB RAM, one Intel DC P3700 2 TB NVMe on PCIe 3.0, Ubuntu 16.04, ext4,
GCC 9.1. Thread count of Figs. 1 and 8 is not stated; Fig. 9 goes to 64 threads.
Cache state of Figs. 1, 8, 9 is not stated; only Fig. 7 (10 GB of random bytes) states
cold and warm: parallel mmap ~2× faster than sequential cold, 15× warm.
- Friendster "3.5 seconds (from an edge list)" (§I text, next to Fig. 1). Fig. 8 (log scale,
  read from the render) shows PIGO on com-Friendster at about 3.5 s for "I:EL" and about
  10 s for "I:EL + O:CSR" ("reading, converting to CSR, and then writing", caption).
- The file is "31 GB on disk" (Fig. 8 caption). That is the size of the 1.806 B-line SNAP
  file Everygraph uses (ADR 0026: 31 GiB). Fig. 1's "3.6 B edges" is twice the line count;
  PIGO's default `Graph`/`CSR` does not symmetrize (csr.impl.hpp:55, COO with
  `symmetric=false`). So the 3.5 s covers 1.8 B rows: about 0.52 G rows/s, 8.9 GB/s of text.
- **Does 3.5 s include the CSR build? Not settled by the paper; most likely not.** For:
  §I says the PIGO+Ligra/GAPbs/Galois load takes 3.5 s, and those systems need a CSR
  (Fig. 5 builds a `pigo::Graph`). Against: Fig. 8 has a separate column that adds "converting
  to CSR" and writing (~10 s), and Fig. 9's caption names "ASCII processing and COO to CSR
  conversions" as the two things that scale past the NUMA boundary, so "I:EL" alone looks
  like EL → COO. Fig. 1's PIGO bars sit on a 0–300 s axis and cannot separate 3.5 s from 7 s
  (600 dpi render: about 4 s, ±2 s). GVEL's re-measurement agrees with "not included": on
  sk-2005 (1.95 B edges, 33 GB) PIGO took ~2.6 s to read the edge list and ~8 s to read it
  into CSR (sahu-2025-gvel, Figs. 6 and 7, other machine).
- **Lists are neither sorted nor deduplicated** in any of these numbers: no sort or dedup in
  the read path (code above; the paper names only self-loop removal and symmetrization as
  preprocessing, §II-A). The list order is that of the atomic scatter, so it depends on
  thread timing for nodes whose edges fall in more than one thread's chunk.
- Binary CSR read of Friendster: 0.5 s (§I), warm cache likely (31 GB → ~8 GB binary in
  0.5 s exceeds one P3700).
- Persisted output: only "I:EL + O:CSR" writes; no `fsync`/`msync` is shown, and with
  1 TB RAM the write can stay in the page cache. Bytes written are not reported.

**Limits.** Four pages; no table of numbers; thread count, cache state and repetitions
unstated for the headline figures. No determinism claim. No memory figure: COO (8 B/row
with u32) plus CSR (4 B/entry + 8 B/node) plus the mapped file, all in RAM at once. No
out-of-core path. Ids are not mapped, so sparse or string ids are not supported. GVEL
reports that PIGO reads only the stored triangle of symmetric MTX files (sahu-2025-gvel §1).
Ours: the repo's current commit is four years newer than the paper; the 2021 code was not
checked.

**Takeaways for Everygraph.**
- Issue m2-08 cites "the two-pass structure of PIGO" for its no-spill path. The two passes
  in PIGO are the *text* passes (count lines, prefix sum, parse into a COO in file order). The
  CSR step is a third pass over an in-RAM COO (8 B/row more memory), with atomics. m2-08's
  plan (count degrees while parsing, then parse again and scatter straight into the targets
  array, then sort and dedup each list) is closer to GVEL's single-parse + count than to
  PIGO, and does not hold a COO. Correct the attribution in m2-08; the design stands.
- Rate comparison for ADR 0026 (Friendster, sustained 29.06 s = 62 M rows/s; rested
  17.7 s = 102 M rows/s; 32 threads; id-mapped, symmetrized to 3.6 B entries, sorted,
  deduplicated, validated, written to disk). PIGO's comparable figure is the ~10 s of
  "I:EL + O:CSR" (about 180 M rows/s, 36 cores, 1.8 B entries, unsorted, no dedup, no id
  map, write likely to page cache). Gap: about 1.8× against our rested run and 2.9× against
  sustained, for less than half the work in entries and none of the sort, dedup or
  determinism. The earlier review's "≈ 1 G entries/s" (sota-ingest-query.md, row "PIGO")
  doubled the rows and probably left out the CSR build; correct it.
- Cheapest falsifiable test: time our parse-only phase (text → per-thread rows, no
  dictionary) on Friendster with the file in page cache at 32 threads; if it is far above
  3.5 s, the parser, not the drive or the sort, is the gap to PIGO.
- Pure Rust: no crate (crates.io search "pigo", 2026-11-30: no match). Nothing to depend on;
  the method is simple to restate. Licence BSD-3-Clause; copy no code.

**Safe claims and do-not-claim.** Safe: "PIGO reads the 31 GB Friendster edge list in about
3.5 s on a 2×18-core Broadwell server (IPDPSW 2021, §I, Fig. 8), into unsorted arrays in
RAM." Safe: "PIGO's text read is two passes (count, prefix sum, parse)." Do not claim:
"3.6 B edges in 3.5 s", "1 G edges/s", or that 3.5 s includes a CSR, sorting, dedup or a
disk write; do not claim a cold-cache figure for Friendster.

**Citation leads.** Citers: GVEL (carded), ParaGrapher (carded). Crossref lists only 2
citations (is-referenced-by-count, 2026-11-30); a Semantic Scholar citer list was not
fetched (429). Lead: the "graph I/O" line of HPEC/GrAPL workshops after 2021.

**Decision proposed.** reject as a source of Everygraph's ingest design beyond what is
already adopted (the counting prefix-sum idea is textbook); monitor nothing. Correct the
PIGO row of sota-ingest-query.md and the attribution in m2-08.

## gan-2025-graphcsr

```yaml
title: "GraphCSR: A Degree-Equalized CSR Format for Large-Scale Graph Processing"
authors: Xinbiao Gan, Tiejun Li, Chunye Gong, Dongsheng Li, Dezun Dong, Jie Liu, Kai Lu
year: 2025
venue: PVLDB 18(11):4255–4268
doi: 10.14778/3749646.3749691
record: openalex:W4413978139; crossref:10.14778/3749646.3749691
fulltext: https://www.vldb.org/pvldb/vol18/p4255-gan.pdf (CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/r5-storage/2025-gan-graphcsr.pdf sha256:eed07221c0bbc6d252b6058372ccc8c10806b2cefa616c50e6be3b9c229c96bc
code: https://anonymous.4open.science/r/GraphCSR-450E (not fetched)
read: partial
read_parts: [abstract, §1, §3.1–3.3 with Algorithms 2–3, Table 1, §5.1 text, §5.5–5.6, §6]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A CSR variant that drops per-vertex row pointers for low-degree
vertices. Exact; no compression of the column array (`COL is identical for all CSRs`,
§5.1 footnote 2).

**How it works.** Vertices must be sorted by descending degree first (§3.3). Vertices with
degree > Thr keep a normal row-pointer array. Vertices with degree ≤ Thr are grouped by
degree; a group stores one start offset, and a vertex's list is found by arithmetic. Pairs
of complementary degrees (1+4, 2+3 for Thr = 4) are "fused" into synthetic vertices, with a
`fusion_count` array (§3.1–3.2). Thr ≈ 9 on Kronecker graphs (§4.3).

**Results, with their conditions.** Memory and GTEPS on Tianhe-Exa (up to 79,024 nodes,
Phytium 16-core) and a 512-node HG2 system; Graph500 BFS 1.6× the June 2023 top entry
(abstract, Table 2). Preprocessing (the degree sort) "only 2.07 seconds" at 512 nodes
(§5.6), graph and thread count not stated in that sentence. No single-machine kernel gains
against the input order; baselines are other formats (CSR, DCSR, CSCSR, BCSR, CSR5, CSB),
not other orders.

**Limits.** The saving is on the offsets array only. The required degree-descending order
destroys the input order's gap locality (m1-09: random-like orders cost 5–31% of our bits;
degree sort was not measured there, DBG was). Distributed HPC setting; no
determinism or memory-budget discussion.

**Takeaways for Everygraph.** None to adopt. Our offsets are already two Elias–Fano
sequences (0.23–0.76 bits per entry with index on m1-09 graphs, `m1-09 results/README.md`,
locality table note); GraphCSR's gain is on that part only, and it costs a degree order.
Its "implicit degree from group" idea is weaker than Elias–Fano for our access pattern.

**Safe claims and do-not-claim.** Citable: GraphCSR removes row pointers of
low-degree vertices by grouping vertices of equal degree, which requires a degree-descending
order; the column array is unchanged (§3, §5.1 footnote 2). Graph500 BFS results are on
Tianhe-Exa and HG2 clusters (Table 2). Do not claim: any single-machine gain, any gain
against an input order, or that it reduces the size of the neighbour ids.

**Citation leads.** None worth chasing for storage. Code:
anonymous.4open.science/r/GraphCSR-450E (not fetched).

**Decision proposed.** reject (for storage); read: partial is enough because it cannot
change a decision.

## ge-2019-speculativecsv

```yaml
title: "Speculative Distributed CSV Data Parsing for Big Data Analytics"
authors: Chang Ge, Yinan Li, Eric Eilebrecht, Badrish Chandramouli, Donald Kossmann
year: 2019
venue: SIGMOD 2019, pp. 883–899
doi: 10.1145/3299869.3319898
record: crossref:10.1145/3299869.3319898
fulltext: https://www.microsoft.com/en-us/research/uploads/prod/2019/04/chunker-sigmod19.pdf
local: /home/tux/graphlab/papers/ingest-query/2019-ge-speculativecsv.pdf sha256:5a0f37d3b54c439029c411bc61183dfdada62191095d94fa355d5434188fc5ef
code: none public (Spark 2.2.2 modification, Mison CSV parser in C++ via JNI)
read: full
read_parts: [§1–8, Figs. 1–15, Algorithm 1; appendices A–B referenced but not read in detail]
retrieved: 2026-11-30
area: r5-storage
cites: [muehlbauer-2013-instantloading]
cited_by: [langdale-2019-simdjson, stehle-2020-parparaw, ellmann-2026-csveee]
```

**Problem and contract.** Parse RFC 4180 CSV split into arbitrary chunks (HDFS, S3) in
parallel, in one pass in the common case, with output identical to a sequential parse, and with
detection of the first syntax error in the file (§5, "error-detectable": Property 4).

**How it works.** Framework (§3.1): each worker parses an "adjusted chunk" from its first record
delimiter to the first record delimiter after its end. Two-pass baseline (§3.2, as in ParaText):
pass 1 counts quotes and notes the first newline after an even and after an odd quote count; the
master prefix-sums quote counts and picks the boundary; pass 2 parses. Speculative method (§3.3,
§4): a worker scans a 64 KB prefix of its chunk. A "q-o" pattern (quote then ordinary char) or
"o-q" pattern (ordinary char then quote) fixes the state for all start states (Fig. 6), so the
chunk is unambiguous (Properties 2–3). An ambiguous chunk is decided by a probability ratio of
the two interpretations (§4.5), and a chunk with no quotes is assumed unquoted. The master checks
that adjusted chunks connect end to end (Property 1, Algorithm 1); if not, it discards all results
and runs the two-pass method. Errors: the master reports the first error whose chunk lies in the
connected prefix (§5.4).

**Results, with their conditions.** Azure, Spark 2.2.2, 1 master + 8 workers, 4 vCPU, 128 GB
RAM, 2 TB SSD each; one worker per node in the experiments; Kaggle, >11,000 well-formed files
(3 B–11 GB) plus 41 ill-formed; query `SELECT count(*)`, mean of 3 runs (§7).
- Files > 1 GB: speculative 7.4× over sequential with the default parser (ideal 8×); 20% faster
  than two-pass with the default parser, 60% faster with Mison (§7.2, Fig. 10); up to 2.4× on
  single files (Fig. 9b).
- Mispredictions: 1.0 × 10⁻⁷ at 64 KB speculation size, measured over >9.6 M chunks made equal
  to the speculation size; 2.6 × 10⁻⁸ at best; zero reparse time above 4 KB on real 8-chunk
  runs (§7.3, Figs. 11–12). ~70% of chunks have no quotes and are ambiguous by definition (Fig. 13).
- Worst case (speculation size forced to 256 B, 201 files): 2.1× slower than two-pass (§7.4).
- All 41 ill-formed files: first error found and reported; no misprediction (§7.6).
What is counted: Spark end-to-end time of a count query; parsing dominates. Not counted: typed
output, materialisation. Throughput in GB/s is only in Fig. 15 (plot).
Determinism: output is exact; only time varies with misprediction.

**Limits.** RFC 4180 only (quote-escaped quotes); other dialects need new patterns. Coarse
chunks (≫ record size) assumed. A misprediction throws away all speculative work. Distributed
Spark setting; per-core rates are not reported. No error positions beyond "first error".

**Takeaways for Everygraph.**
1. The two-pass baseline (per-chunk quote count + newline candidates, prefix sum) is the exact,
   simple method for multi-line quoted CSV, and is the CPU form of ParPaRaw's scan. Pattern
   speculation saves one quote-counting pass, worth 20% in Spark; on a 16-thread machine reading
   from page cache, a quote count fused with the newline search costs little. Not needed while
   records cannot span lines (crates/everygraph-ingest/src/text/mod.rs:34-37).
2. Correction to sota-ingest-query.md (rejected list): speculation here does not threaten
   byte-identical output; validation plus fallback makes output exact. The real reason not to
   use it is complexity for no gain under our line-only contract.
3. Error policy: "report the first error in file order" with a connected-prefix rule matches our
   strict default; our reader already keeps problems in line order.

**Safe claims and do-not-claim.** Safe: "pattern-based speculation mispredicted about once in
10⁷ 64 KB chunks of Kaggle CSV (Fig. 12)"; "speculative parsing was 20% faster than two-pass with
Spark's parser and 60% with a Mison-style parser on 8 workers". Do not claim per-core GB/s from
this paper, or that speculation gives approximate output.

**Citation leads.** ParaText (open-source two-pass parallel CSV, Wise.io; medium: code to read for
the two-pass method). Mison (PVLDB 2017; low). Sparser (Palkar et al., PVLDB 11, 2018; low).
NoDB (Alagiannis et al., SIGMOD 2012; low).

**Decision proposed.** reject as a mechanism for Everygraph now (line-only records make it
moot); keep the two-pass quote-count method as the reference design if multi-line fields are
ever accepted.

## gienieczko-2025-anyblox

```yaml
title: "AnyBlox: A Framework for Self-Decoding Datasets"
authors: Mateusz Gienieczko, Maximilian Kuschewski, Thomas Neumann, Viktor Leis, Jana Giceva
year: 2025
venue: Proceedings of the VLDB Endowment 18(11), 4017-4031
doi: 10.14778/3749646.3749672
record: crossref:10.14778/3749646.3749672
fulltext: https://www.vldb.org/pvldb/ (PVLDB open access; local copy read)
local: /home/tux/graphlab/papers/ingest-query/2025-gienieczko-anyblox.pdf sha256:f478a12bc150622f4211a1f1cf17dd4baf7fa7b3c326401bbcad50c601f16622
code: https://github.com/AnyBlox/vldb-2025 (artifact; not cloned)
read: full
read_parts: [§1-6 (pp. 4017-4027), Tables 1-2, Figs 1-9 captions and text, multithread table in §5.3; reference list skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [arrow-2026-format, parquet-2026-format]
cited_by: []
```

**Problem and contract.** The N x M problem: N systems each need code for M formats, so
new encodings are not adopted (§1, Fig. 1). AnyBlox bundles data with a WebAssembly
decoder that turns any encoding into Arrow record batches; a host links `libanyblox`
(Rust, Wasmtime/Cranelift) and asks for tuple ranges (§3). Read-only; projection
pushdown only, no predicate pushdown (§4.6).

**How it works.**
- Decoder API (§3.5): one function `decode_batch(data, data_length, start_tuple,
  tuple_count, state, projection_mask)`; all pointers are `i32` into linear memory. The
  decoder cannot make system calls, has no clock or randomness, gets a zeroed state page
  per job, and must be correct on the first call, so the same file and parameters give
  equivalent results (§3.5, p. 4022).
- Metadata (§3.3): schema, row count, decoded-size estimate, minimum batch size;
  optionally a decoder URI and a cryptographic checksum of the decoder, so a host may
  download it or swap in a native decoder for a well-known URI.
- Memory (§3.6): the dataset file descriptor is memory-mapped *into* the decoder's linear
  memory (read-only), after the module's initial pages; the decoder's allocations follow.
  Each thread keeps an 8 GiB guarded virtual reservation (Wasmtime's 32-bit software
  fault isolation) and reuses it across jobs. Remote files must be downloaded first.
- Embedding in Parquet (§4.4): a "decoder page" followed by opaque pages decoded by it,
  prototype in parquet-rs.

**Results, with their conditions.** 32-core Xeon Gold 6430, 256 GB; median after two
warm-up runs, so disk reads, compilation and thread start are excluded (§5).
- TPC-H SF20 lineitem in DataFusion, single thread: Vortex (native or in AnyBlox) has more
  than 2x lower scan latency than Parquet/Snappy with predicate pushdown off; AnyBlox vs
  native Vortex: +5 % scan latency, +1 % total (§5.2, Fig. 6).
- DuckDB, full TPC-H SF20 workload: native table 47.4 / 978.2 MT/s, AnyBlox (Vortex) 33.7 /
  593.2, Parquet (Snappy) 16.5 / 396.3 at 1 / 32 threads (§5.3 table).
- Decoder microbenchmarks (§5.5): run-end decoding native ~40 % faster than Wasm, scalar
  and SIMD (Wasm v128 vs SSE2); Wasm SIMD 2.5x faster than Wasm scalar; FSST in Wasm
  >43 % slower. Batch sizes 10^4-10^7 are stable. Decoders compile in ~2 ms, ~30 kB;
  first job per thread costs 3-10 ms to map 8 GiB.
- Integration cost: 461-1305 LoC and 2-15 person-days per host (Table 2).
- Left out: cold reads from disk; files over 4 GB (ClickBench was split into 4 files,
  §5.3.2); remote data; a host that is itself Wasm; write path; corruption or hostile
  inputs beyond the sandbox argument.

**Limits.** The authors state the 4 GB per-file limit of 32-bit Wasm (§3.7) and say
Wasm64 is incompatible with their 8 GiB guard trick (§5.5.2). Their explanation of the
FSST slowdown ("Wasm is 32-bit, which forces it to emulate one 8-byte read with two
4-byte reads", §5.5.2) is doubtful: wasm32 has native `i64.load`; only the address space
is 32-bit. Do not repeat it without checking the decoder code. Security rests on
Wasmtime/Cranelift correctness (§3.1.2). Whole-file mmap rules out positional reads over
HTTP.

**Takeaways for Everygraph.**
- (a) Container. Two points transfer. First, AnyBlox's per-file 4 GB cap comes from
  mapping the whole file into wasm32 linear memory; `.eg` avoids it by design (positional
  reads only, no allocation above 2 GiB, eg-container § 3), and this paper is evidence
  that the design choice matters for wasm32. Second, its decoder determinism argument (no
  syscalls, zeroed state, idempotent calls) is a cheap model for Everygraph's wasm32
  build: the same section bytes and parameters must give the same output. It says
  nothing on hashes, A/B commits or crash safety; the decoder checksum in §3.3 protects
  code, not data.
- (b) Property columns. AnyBlox chooses Arrow as the one output format (§3.2) for the
  same reasons Everygraph chose Arrow IPC for property columns: wide support and
  zero-copy hand-off (DataFusion zero-copy; DuckDB/Spark convert). It also shows the cost
  of the alternative: a better encoding (Vortex) wins over Parquet on scans even through
  Wasm, but loses 30-40 % against the engine's own native table (§5.3 table). For `.eg`
  this supports raw Arrow buffers for hot columns and does not argue for shipping
  decoders. Wasm SIMD numbers (v128 only, ~40 % behind SSE2 for RLE) are a useful prior
  for Everygraph's own wasm32 kernels and the Stream VByte wasm decoder.
- (c) Base plus segments: says nothing.
- Embedding decoders in `.eg`: reject, for the reasons in zeng-2025-f3 (closed format
  set, wasm host problem, attack surface, runtime size), plus AnyBlox's whole-file
  mapping.

**Safe claims and do-not-claim.** Safe: "self-decoding files with Wasm decoders reached
within 5 % of native scan latency for Vortex in DataFusion (Gienieczko et al. 2025,
§5.2), warm, single thread"; "AnyBlox limits each mapped file to 4 GB because of 32-bit
Wasm addressing (§3.7)". Do not claim: cold-cache or remote performance; that Wasm cannot
do 8-byte loads; that the sandbox is proven safe (it relies on the runtime).

**Citation leads.** Faasm (shared memory mapping for Wasm); Jangda et al. (Wasm vs
native, ATC 2019); Kuschewski et al., BtrBlocks (SIGMOD 2023); Vortex (code); Substrait
for portable predicates; DuckDB blog "Query engines: gatekeepers of the Parquet file
format" (2025) on writers avoiding new Parquet encodings. F3 (zeng-2025-f3) is the
parallel work; neither paper cites the other.

**Decision proposed.** reject (self-decoding files for `.eg`); monitor (as evidence for
Arrow as the hand-off format and for positional reads under wasm32).

## graphbrew-2026

```yaml
title: "GraphBrew: composable vertex layouts (C++17/OpenMP framework, UVA LavaLab)"
authors: UVA-LavaLab (repository; no paper found)
year: 2026
venue: software (GitHub)
record: none (no paper found: arXiv API "all:GraphBrew" 0 hits; Crossref title query no match, 2026-11-30)
fulltext: https://github.com/UVA-LavaLab/GraphBrew
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/code/GraphBrew
code: https://github.com/UVA-LavaLab/GraphBrew @ f979a2089e430a7e81bed2df998b443fcfb92c6a (commit date 2026-09-01; BSD-3-Clause text with "Copyright (c) 2015, The Regents of the University of California", inherited from GAPBS)
read: code
read_parts: [README.md, LICENSE, wiki/Reordering-Algorithms.md, wiki/Benchmark-Suite.md (Amortization), wiki/FAQ.md, file list of bench/include/graphbrew/reorder/ (19 files, 27,877 lines), reorder_gorder.h header comment]
retrieved: 2026-11-30
area: r5-storage
cites: [arai-2016-rabbitorder, wei-2016-gorder, faldu-2019-dbg, chen-2022-corder, zhou-2024-gograph, balaji-2018-reordering]
cited_by: []
```

**Problem and contract.** A benchmark framework on GAPBS that builds a vertex permutation
from three explicit stages, `<P,B,L>`: a partitioner P (GVE-Leiden, Rabbit), a block order B
(identity, size-descending, super-graph order) and a local order L inside each block (BFS,
RCM, local Gorder). Final id: `pi(v) = block_offset(B(P(v))) + L[P(v)](v)` (README,
"Layout model"). Kernel answers do not change; the tool records a mapping fingerprint and
answer fingerprints (wiki/Reproducible-Experiments.md).

**How it works.** 17 order ids (wiki/Reordering-Algorithms.md, quick reference): ORIGINAL,
RANDOM (SplitMix64 Fisher–Yates, seed 0, "thread-independent"), degree SORT, HUBSORT,
HUBCLUSTER, DBG, two compact DBG variants, Rabbit (native CSR port and the original Boost
code), Gorder (CSR sliding window, w = 5, serial; a relaxed parallel "9:fast" variant),
Corder, RCM variants, the composable GraphBrewOrder (`-o 12`), MAP (load a permutation),
AdaptiveOrder (a policy dispatcher), LeidenOrder (GVE-Leiden plus a layout policy) and a
GoGraph core (`-o 16`, "diagnostic", its Rabbit clustering stage omitted). Orders can be
chained (`-o 12:leiden -o 16`). Break-even formula used by its analysis scripts:
`break-even reuse = T_m / (T_b − T_r)` (wiki/Benchmark-Suite.md, Amortization).

**Results, with their conditions.** No result tables in the repository read; results go to
`results/data/benchmarks.json`, which is not in the clone. The docs state that "no
graph-domain label determines the winner" and list why reordering can hurt: input order
already structured; too few kernel runs to amortise; layout does not match the access
pattern; ids change the executed work (wiki/FAQ.md). They state that standalone Rabbit
mappings are "schedule-sensitive" (wiki/Reordering-Algorithms.md, §Community-based) and
that the Rabbit CSR and Boost versions "can reverse order by graph".

**Limits.** No paper, so no peer-reviewed numbers. Large (27.9 K lines of reorder headers
alone). Its Leiden is GVE-Leiden (OpenMP, asynchronous), whose output depends on the
schedule; the docs pin fingerprints rather than claim determinism. It measures kernels
(cache and time), not compressed size.

**Takeaways for Everygraph.**
- The `<P,B,L>` model names exactly the design space m1-09 explored by hand: P = Leiden
  level-0 or the whole hierarchy, B = DFS of the dendrogram, L = id, degree or BFS (`flat`,
  `hier`, `hier-deg`, `hier-bfs`; `9f0476a5d069:lab/m1-09-hierarchy-order/results/README.md`). m1-09
  found L changes size by ≤ 0.4% on lj and orkut and makes twitter-sym up to 1.5% worse, so
  "order by id inside a community" stays. GraphBrew adds L = local Gorder and L = RCM, which
  m1-09 did not try. Cheapest test: one `hier-rcm` arm in m1-09 (RCM per leaf community,
  deterministic start = smallest id), log-gap cost first (correlation 0.998 with our bits).
- The documentation's reporting rules match CLAUDE.md § 3: run ORIGINAL first, report
  mapping time and kernel time apart before amortised totals, use one pre-generated
  permutation for all kernels. m2-24's acceptance already does this; no change.
- Use as a lab reference harness only: BSD-3 allows reuse, but it is C++/OpenMP, which the
  core forbids. Read, do not link.

**Safe claims and do-not-claim.** Safe: GraphBrew composes partition, block order and local
order into one permutation and ships 17 order ids including Rabbit, Gorder, DBG, Corder,
RCM and a partial GoGraph (wiki/Reordering-Algorithms.md); its docs call standalone Rabbit
mappings schedule-sensitive. Do not claim: any speed-up number from GraphBrew (none read);
that its GoGraph is a faithful reimplementation (the docs say it is not); determinism of its
Leiden-based orders.

**Citation leads.** GVE-Leiden (Sahu 2023; not the local
`2023-sahu-gvel.pdf`, which is GVEL, the edge-list loader) for the partition stage;
"Practically Tackling Memory Bottlenecks of Graph-Processing Workloads" (IPDPS 2024, a
2023–2026 citer of Rabbit and Gorder; not read); HisOrder and FrontOrder as L candidates.

**Decision proposed.** monitor: a reference harness; at most one `hier-rcm` arm in m1-09.

## grootkoerkamp-2025-ptrhash

```yaml
title: "PtrHash: Minimal Perfect Hashing at RAM Throughput"
authors: Ragnar Groot Koerkamp
year: 2025
venue: 23rd International Symposium on Experimental Algorithms (SEA 2025), LIPIcs 338, pp. 21:1–21:21
doi: 10.4230/LIPIcs.SEA.2025.21
arxiv: 2502.15539
record: datacite:10.4230/lipics.sea.2025.21; s2:075da9a0f00a0b1ac9928afe440f397551eec680 (DBLP conf/wea/Koerkamp25). Crossref has no record (404); arXiv API returned 429.
fulltext: https://arxiv.org/abs/2502.15539 (v2, 27 May 2025, the SEA camera-ready with appendices)
local: /home/tux/graphlab/papers/ingest-query/2025-grootkoerkamp-ptrhash.pdf sha256:aa9a1cad7b06187d09dce7d58fc87be8c8ab72ead3420085ea42debccfdd9001
code: crates.io ptr_hash 2.1.5 (MIT), local registry ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ptr_hash-2.1.5 (upstream https://github.com/RagnarGrootKoerkamp/PtrHash)
read: full
read_parts: [abstract, §1–5, Tables 1–2, Figs. 1–7 (captions; plots as text), app. A (A.1–A.3), app. B (B.1), reference list; code src/build.rs:100–330, src/lib.rs:225–300, 379–389, 550–600, 640–680, Cargo.toml]
retrieved: 2026-11-30
area: r5-storage
cites: [fontana-2024-webgraphrs, pibiri-2024-pthashem]
cited_by: [beling-2026-phast, vigna-2026-phastr, lehmann-2026-mphfsurvey]
```

**Problem and contract.** A static minimal perfect hash function (MPHF) over n distinct keys,
tuned first for query throughput, second for build speed, with space up to 3 bits/key
(§1 "Problem statement"). No membership test: a foreign key gets some value in [0, n).
Main target: 64-bit integer keys (k-mers); strings are hashed to 64 or 128 bits first.

**How it works.** Keys are hashed to 64 bits (FxHash multiply for integers, GxHash for strings,
128-bit GxHash above ~4·10^9 keys, §3.1). The hash range is cut into P equal parts; each part
has the same number S of slots and B of buckets, so no part-offset table is read at query time
(§3.1, eq. 1–2; the same idea as Vigna's ε-cost sharding). A bucket assignment function γ
skews bucket sizes; the "cubic" γ3 is a cheap approximation of PHOBIC's optimum (§3.3).
Each bucket stores one 8-bit pilot; slot = part·S + reduce(h ⊕ C·(pilot ⊕ seed), S) (eq. 2–3).
Construction (§3.2): per part, sort buckets large to small; give each the first pilot in
[0, 256) that maps its keys to free slots (bit vector of taken slots). If none exists, choose
the pilot with the least weighted collisions (weight s² per colliding bucket of size s), evict
the colliding buckets onto the priority queue, and protect the 16 most recently placed buckets
against eviction. A part fails after 10·S evictions (§4.1.2); the code then tries the next
global seed (lib.rs:640–680, at most 10 tries, seeds from `ChaCha8Rng::seed_from_u64(31415)`).
α ≈ 0.99 gives ~1% spare slots; keys landing at slots ≥ n are remapped into the holes below
n through one global table, a plain `Vec<u32>` or CacheLineEF (44 values per 64-byte line,
11.6 bits/value, §3.4). Part size: αS ≥ 80 000·ln(n/80 000) keys (eq. 4), far larger than
2^15. Streaming queries (app. A): hash key i, prefetch its pilot line 32 iterations ahead,
then finish key i−32; batching (two passes over a block) is the slower alternative (Fig. 6).
Sharding (app. B): split hashes by range into shards of ~2^31–2^32 keys, solved one by one, by
re-hashing the keys per shard (in-memory) or by spilling hashes to disk (hybrid); the final
structure does not depend on the strategy.

**Results, with their conditions.** Machine for all: i7-10750H, 6 cores, HT off, 2.6 GHz pinned,
12 MiB L3, 64 GiB DDR4-3200 (§4). Integer keys are random u64 hashed by FxHash, so key hashing
costs almost nothing.
- Table 1 (n = 10^9 u64, MPHF incl. remap, one thread): Default (λ=3.5, γ3) pilots 2.29 + Vec
  0.33 bits/key; loop 20.0 ns, streamed 8.6 ns; with CacheLineEF 0.12 (2.41 total), 21.0/8.7 ns.
  Fast (λ=3.0, γ1, Vec): 2.67 + 0.33; loop 12.5, streamed 8.8. Compact (λ=4.0): 2.00 + 0.12.
- Build: "converges to around 19 ns/key" for small λ at 6 threads (Fig. 5 text, §4.1.2), split
  1 hash / 5 sort / 12 pilot search / 1 remap. The Default point is not given as a number in the
  text; Fig. 5 only. Compact ≈ 50 ns/key; λ = 4.0 "sometimes ends up in endless eviction cycles".
- Table 2 (3·10^8 random strings of 10–50 bytes, 6-thread build, one query at a time via
  MPHF-Experiments; PtrHash streamed is a modified harness): Default 2.40 bits/key, 32 ns/key
  build, 37 ns query, 23 ns streamed. Fast 2.99, 27, 33, 16. Compact 2.12, 63, 35, 23. String
  hashing dominates queries: 12–18 ns (u64) become 33–35 ns (§4.2).
- App. A: the "8 ns/key" is Fig. 6, n = 10^9, one thread, *PHF without remap*, streaming with
  lookahead ≥ 16; the bound is 7.4 ns per random line on this CPU. With many threads all
  variants converge to the 25.6 GB/s DRAM limit, about 2.5 ns/key (Fig. 7, §5). Queries are
  over a key list known in advance; the paper says the usual for-loop measures throughput, not
  latency (A.2).
- App. B.1: 5·10^10 u64 keys, 6 threads, 64 GB laptop, 24 shards: 2.40 bits/key (15 GB),
  peak ~50 GB RAM; 3098 s in-memory sharding, 2494 s hybrid with 128 GB of disk.
What is not counted: key generation; for integers, no real hashing; no I/O of keys; peak
memory is not reported except in B.1; no thread-count study of build time.

**Limits.** No theory for eviction convergence (§5). Compact parameters can loop forever.
CacheLineEF needs BMI2 PDEP, slow on AMD Zen 2 (footnote 7). Build memory is dominated by the
keys and their hashes (§4.1). The crate differs from the paper: (1) the `Default` params are
now `default_fast` (λ = 3.0, linear, lib.rs:225–242, 296–300), and the paper's Default is
`default_balanced`; (2) `PtrHash` has `SINGLE_PART = true` by default (lib.rs:379, 389), which
builds on one thread: PHastR's Table 3 measures PtrHash 2.1.2 default at 405 ns/key with no
speedup from 1 to 96 threads (vigna-2026-phastr Table 6). Our checks of 2.1.5:
- **Nondeterministic eviction RNG**: `let mut rng = fastrand::Rng::new();` (src/build.rs:139),
  used only on the eviction path: `let p0 = rng.u8(..) as u64;` "Start at a random pilot to
  prevent eviction cycles" (src/build.rs:223–224). `fastrand::Rng::new()` is seeded per call
  from a thread-local generator, so parts that need evictions get different pilots run to run.
  The global seed is fixed (lib.rs:651). The 10·S abort is at build.rs:176.
- `unsafe`: 25 occurrences in src/ (12 in build.rs, `get_unchecked` in the hot loops).
- Licence MIT; non-optional deps include `colored`, `rand` 0.10, `rand_chacha`, `fastrand`,
  `gxhash` and several hash crates (Cargo.toml:111–200). ADR 0008 amendment lists the wasm32
  and `cargo deny` failures.
- The PDF title page prints DOI 10.4230/LIPIcs.SEA.2025.19; DataCite gives .19 to another paper
  ("GreedyML") and .21 to PtrHash. Cite .21.

**Takeaways for Everygraph.**
1. *ADR 0008 amended (own solver).* The same construction is used: 8-bit pilots, λ = 3.5, cubic
   γ, α ≈ 0.99, remap of slots ≥ n. Our 2.61 bits/key equals Table 1 Default + Vec (2.29 + 0.33)
   plus a part table (~0.008 bits/key). Two real differences: our parts are ~2^15 keys with
   per-part slot counts and a part-table row per part (mphf.rs:7–25), which PtrHash avoids by
   design to save one lookup (§3.1); and our eviction scan starts at pilot 0 with ties to the lowest pilot (mphf.rs:345–365), not a
   random pilot. The paper's eviction scheme (random start, s² weights, 16 protected buckets,
   10·S limit) is needed against cycles; a seeded start from hash(seed, bucket, eviction count)
   keeps determinism. Our limit is 20n + 10 000 (mphf.rs:280), not 10·S: m2-25 says "10·S as in
   PtrHash", so either the issue or the code must change. Cheapest test: m2-25's eviction count
   over 1 000 parts of 2^15 keys, pilot-0 vs hashed start.
2. *m2-25 (staged loop).* Correct the citation: 8 ns/key is single-thread, u64 keys, PHF without
   remap, streaming with prefetch (Fig. 6); MPHF is 8.6–8.8 ns (Table 1); string keys streamed
   are 16–23 ns (Table 2). The paper picks *streaming* (prefetch 32 ahead), not batching. Our
   loop does at least two random DRAM lines per endpoint (pilot, then slot→id), so its floor is
   bandwidth: 3.6·10^9 × 2 × 64 B = 461 GB. At the paper's 25.6 GB/s that is 18 s; the review's
   "6–8 s" assumes ≥ 58–77 GB/s of random-line throughput, which must be measured on the bench
   machine. The official run already meets the target (34–38 s, ADR 0008); expected gain is at
   most ~2×, not "3–4×", unless the machine has much more bandwidth. Prefetch from safe Rust is
   not shown here: without it, gains come only from out-of-order overlap (the for-loop rows).
3. *Determinism.* App. B states the shard strategy does not change the output; this is true only
   when no part needs the RNG eviction path. A crate-level fix would be one seeded RNG per part.
4. *Space.* At 500 M keys the pilots take ~143 MB against ~24 B/key for the whole dictionary
   (MPHF ≈ 1.3%). Space work on the MPHF does not pay.

**Safe claims and do-not-claim.** Safe: "PtrHash streams MPHF queries at 8.6 ns/key on 10^9 u64
keys with one thread on an i7-10750H (Table 1)"; "multi-threaded queries reach the 25.6 GB/s
DRAM limit, ~2.5 ns/key (Fig. 7)"; "Default uses 2.29 bits/key of pilots plus 0.33 (Vec) or
0.12 (CacheLineEF)". Do not claim: "8 ns/key" for minimal hashing or for string keys; that our
id-mapping loop can reach 8 ns/key (it does two dependent structures and 20-byte keys); that
PtrHash output is deterministic or shard-strategy independent in ptr_hash 2.1.5; that PtrHash
builds in parallel by default (crate default is single part).

**Citation leads.** Vigna, ε-cost sharding, arXiv 2503.18397 (part sizing formula eq. 4,
high: governs part size vs. oversubscription); Hermann MSc thesis 2023, doi 10.5445/IR/1000164413
(independent 8-bit pilots + cuckoo eviction, §4.5, §5 analysis; medium); PHOBIC ESA 2024
doi 10.4230/LIPIcs.ESA.2024.69 (optimal γ; medium); Groot Koerkamp et al., non-minimal
k-perfect hashing ESA 2026 (local PDF 2026-grootkoerkamp-nonminimal-kperfect; medium, static
hash tables); epserde (Vigna, Fontana) for zero-copy stored forms (low).

**Decision proposed.** adopt (as the design reference, already adopted in ADR 0008); fix two
issue details: m2-25's 8 ns citation and its "10·S as in PtrHash" vs our 20n + 10 000 limit.

## gu-2015-semisort

```yaml
title: A Top-Down Parallel Semisort
authors: Yan Gu, Julian Shun, Yihan Sun, Guy E. Blelloch
year: 2015
venue: SPAA 2015 (27th ACM Symposium on Parallelism in Algorithms and Architectures), pp. 24–34
doi: 10.1145/2755573.2755597
record: crossref:10.1145/2755573.2755597
fulltext: https://www.cs.cmu.edu/~jshun/semisort.pdf (author copy)
local: /home/tux/graphlab/papers/ingest-query/2015-gu-semisort.pdf sha256:abb2b1a43162b72ff545364474c7f3561503e16b272a202246c8dabdba5ea10e
read: partial
read_parts: [abstract, §1, Algorithm 1 outline, §5 setup lines]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [dong-2023-semisort, dong-2024-dovetailsort]
```

**Problem and contract.** Parallel semisort of hashed keys in O(n) expected work and space,
O(log n) depth (abstract, §3). Sampling separates heavy and light keys; records go to random
slots of over-allocated buckets by compare-and-swap with linear probing, then light buckets
are sorted locally and packed.

**How it works.** Top-down use of the Rajasekaran–Reif integer sort on hashed keys (abstract).

**Results, with their conditions.** 40-core 4× E7-8870 with hyper-threading, 10^7–10^9
records: 1.7–1.9× faster than a similarly tuned radix sort, up to 38× self-speedup
(abstract, §5).

**Limits.** Not stable and not deterministic (parallel hash table, random scatter), extra
space from load factor < 1, O(n) random writes, input must be pre-hashed collision-free
keys (Dong et al. 2023, §1, §2.3, §4.1). Superseded by dong-2023-semisort.

**Takeaways for Everygraph.** None beyond dong-2023-semisort. Its random CAS scatter breaks
D14 (bytes independent of thread count).

**Safe claims and do-not-claim.** Safe: "first practical parallel semisort, linear work".
Do not claim it is deterministic or faster than current sorts.

**Citation leads.** Rajasekaran & Reif 1989 (parallel integer sort); Valiant (semisort origin).

**Decision proposed.** reject (superseded; nondeterministic).

## gzippy-2026

```yaml
title: gzippy — parallel gzip in Rust
authors: Jack Danger and contributors
year: 2026
venue: software (crates.io gzippy 1.0.1, 2026-11-22; Zlib licence)
record: none (software)
fulltext: https://github.com/jackdanger/gzippy
local: none
code: https://github.com/jackdanger/gzippy (not cloned)
read: secondary
read_parts: [crates.io metadata; rapidgzip-rust BENCHMARKING.md § public FASTQ snapshot and PERFORMANCE_AUDIT.md § Closing the remaining ISA-L gap]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** Parallel gzip compressor and decompressor in Rust.

**How it works.** Per the rapidgzip-rust audit: a parallel marker pipeline for single
members; default x86-64 build uses a whole-loop assembly kernel with multi-literal
Huffman decode (`src/decompress/parallel/asm_kernel.rs` at fa2862a).

**Results, with their conditions.** Third-party (rapidgzip-rust host, FASTQ): 798.1 MiB/s
one worker, 2,034.5 at 16, 1,342.7 at 44.

**Limits.** 259 downloads; assembly kernel on x86-64 (not portable Rust); not read.

**Takeaways for Everygraph.** A second candidate behind the same feature gate; its fast
path is assembly, so its portable speed is unknown. Re-check in 2027.

**Safe claims and do-not-claim.** Citable only as third-party measurements on one host
(rapidgzip-rust benchmarks, FASTQ, Xeon E5-2699 v4): 798.1 MiB/s on one worker and 2,034.5
at 16. Do not claim: portable Rust speed (the fast path is x86-64 assembly) or results on
edge lists.

**Citation leads.** None scholarly. Re-check the crate in 2027.

**Decision proposed.** monitor.

## icebug-2026

```yaml
title: Icebug — NetworKit fork with a read-only graph over Arrow CSR arrays (GraphR)
authors: Ladybug Memory (fork of NetworKit; NetworKit contributors)
year: 2026
venue: software (GitHub, PyPI `icebug`)
record: none (software)
fulltext: https://github.com/Ladybug-Memory/icebug
local: /home/tux/graphlab/scratch/competitors/icebug (clone made by r6-systems)
code: https://github.com/Ladybug-Memory/icebug @ 3299989df9ec954285dffcfc90483fc2ce58bd0d, 2026-11-19 (MIT, License.txt)
read: code
read_parts: [README.md, docs/ICEBUG_DESIGN.md, include/networkit/graph/GraphR.hpp:30-120 and 295-330, networkit/cpp/graph/GraphR.cpp:1-75 and 140-175, networkit/graph.pyx:144-200 and 316-430]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** Run NetworKit's algorithms on a graph whose adjacency is held by
someone else, as Apache Arrow arrays, without building NetworKit's own vector-of-vectors
graph. The graph is immutable. Undirected graphs store each edge in both lists.

**How it works.** `GraphR` (`GraphR.hpp:41`) holds `std::shared_ptr<arrow::UInt64Array>`
for `indices` and `indptr` (out, and in for directed graphs) and optional
`arrow::DoubleArray` weights. A neighbour range is a pointer pair into
`indices->raw_values()` (`GraphR.hpp:51-65`): kernels read the Arrow buffer directly; the
iteration methods are templates, so there is no virtual call per edge
(`GraphR.hpp:117-205`). Edge lookup bisects the list (`GraphR.cpp:58-75`), because the class
declares `alwaysSortedNeighborhoods = true` (`GraphR.hpp:72`). The Python entry
`Graph.fromCSR` takes pyarrow arrays through the Arrow C data interface and keeps them alive
in a registry (`graph.pyx:144-200`, `ICEBUG_DESIGN.md` "Memory Management"). A higher-level
`fromIcebugMemGraph` picks the columns of an `IcebugMemGraph` (`graph.pyx:316-430`).

**What is true zero-copy and what is not** (code read, not run):
- Zero-copy only when each array is already one `uint64` chunk. Any other integer type is
  cast and multi-chunk columns are combined (`graph.pyx:322-324`, `:416-419`): a copy.
  A non-`UInt64Array` input to `fromCSR` is rebuilt with `pa.array(…, type=pa.uint64())`.
- Ids and offsets are 8 bytes each. The adjacency therefore costs 64 bits per entry,
  against Everygraph's raw tier at 32 (u32 targets) and codec 0 at 16–23.
- The constructor checks only lengths (`GraphR.cpp:24-45`). It does not check that offsets
  increase, that targets are below `n`, that lists are sorted (although lookups bisect on
  that assumption), that there are no duplicates, nor that an "undirected" input is
  symmetric. `m` is `indices.length / 2` for undirected input (`GraphR.cpp:27-28`). A bad
  offset or target is an out-of-bounds read in C++.

**Results, with their conditions.** The README claims "5x more CPU and 5x more memory
efficient when using columnar memory such as Apache Arrow"; the design note says CSR takes
"~40-50% less memory" than the vector form. Neither gives a measurement, a graph, or a
machine. No benchmark of GraphR against NetworKit's own `Graph` was found in the files read.
The r6-systems area owns the performance comparison.

**Limits.** No validation (above). 8-byte ids double the memory of a u32 CSR. Attribute
maps and edge ids are not supported on `GraphR` (`GraphR.cpp:138-142`). The in-memory
graph is plain CSR: no compression, no out-of-core regime.

**Takeaways for Everygraph.**
- *Interop target (m6-03).* The Icebug-memory layout is "two Arrow `uint64` arrays". To lend
  our graph to Icebug zero-copy, the raw tier would have to hold `u64` targets (8 B per
  entry; Friendster 28.9 GB, arithmetic). Lending our `u32` raw tier costs a widening copy
  of 8 B per entry, or Icebug must accept `uint32`. Cheapest test: export lj as
  `uint64` Arrow, call `nk.graph.Graph.fromCSR`, check that the buffer address is ours.
- *Consuming Icebug-memory in Everygraph.* Our `Csr<'a>` source borrows `&[u64]` offsets and
  `&[u32]` targets (`crates/everygraph-kernels/src/edge_map/source.rs:258-290`) and checks
  them in one parallel pass. Icebug's `uint64` indices cannot be borrowed as `&[u32]`: it is a
  narrowing copy (read 8, write 4 bytes per entry) or a second `Csr64` source. Both are
  cheap next to any kernel, but the copy doubles peak memory while the Arrow arrays live.
- *Validation is our advantage, not our cost.* Our `Csr::new` checks offsets and ranges; it
  does not check order or duplicates. A borrowed external CSR needs those checks too
  (graph-semantics: lists are strictly increasing pairs), plus a symmetry check for
  undirected input (see the synthesis: a multiset hash makes it one streaming pass).
- *Licence:* MIT; reading only.

**Safe claims and do-not-claim.** Citable from the code (commit 3299989): `GraphR` reads
uint64 Arrow `indices` and `indptr` buffers directly; non-uint64 or multi-chunk input is
cast or combined, which is a copy (`graph.pyx:322-324`, `:416-419`); the constructor checks
only lengths (`GraphR.cpp:24-45`). Do not claim: the README's "5x" CPU and memory figures
(no measurement found), or any speed comparison with NetworKit's own graph.

**Citation leads.** NetworKit papers (r6-systems owns them); the r6 card
on Icebug performance.

**Decision proposed.** monitor (as a competitor: r6) and experiment (as an interop target:
one zero-copy round trip in m6-03's acceptance). Do not adopt `u64` targets in our raw tier
for this: it doubles the tier's memory.

## icebug-format-2026

```yaml
title: Icebug format — icebug-disk (Parquet CSR) and icebug-memory (Arrow CSR), with converters
authors: Ladybug Memory
year: 2026
venue: software and format description (GitHub)
record: none (software)
fulltext: https://github.com/Ladybug-Memory/icebug-format
local: /home/tux/graphlab/scratch/competitors/icebug-format; README copy in /home/tux/graphlab/sota-2026-11-26/papers/ingest-query/icebug/format-README.md
code: https://github.com/Ladybug-Memory/icebug-format @ be7ca65f5e12e84a0036fc5451f65fcb5599ed4d, 2026-08-22 (MIT)
read: code
read_parts: [README.md (format v1), icebug_format/_convert_datafusion.py:1-250 and 290-450, icebug_format/_convert_pyarrow.py:130-160 and 300-310, icebug_format/convert_parquet.py:210-220, icebug_format/cli.py:40-50, tests/test_memory.py]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** An interchange layout for property graphs as CSR, so that a
graph database (LadybugDB, the only reader today) can mount a graph without importing it.
Two forms: icebug-disk (Parquet files) and icebug-memory (Arrow tables). Both are directed;
an undirected graph is stored as two directed edges.

**How it works.** For each relationship table: `indices_<name>.parquet` with one row per
edge (column `target`, then edge properties), sorted by source; `indptr_<name>.parquet`
with N + 1 row pointers (column `ptr`); `nodes_<name>.parquet` with the node table;
`schema.cypher` to mount it (README "Output structure"). Each Parquet file carries
`icebug_disk_version` in its footer metadata. Writer choices (code):
- `target` and `ptr` are `uint64` (`_convert_pyarrow.py:139`, `tests/test_memory.py:39-50`).
- Compression is zstd (`cli.py:48`, `convert_parquet.py:213`); `target` and node keys are
  written with PLAIN encoding because "a dictionary of N distinct values costs roughly 2x
  the plain data" (`_convert_datafusion.py:180-186`); other columns keep dictionary
  encoding.
- Row groups of about 1 Mi rows (`_convert_datafusion.py:44-47`, `:205-209`).
- Node ids are dense positions after sorting the node table by primary key, or the input
  row order with `input_sorted` (`_convert_datafusion.py:292-307`, `:338-339`).
- Three converter back ends: pure pyarrow in RAM, DuckDB with external sort, DataFusion
  with spilling sorts under a memory limit (README table).

**Results, with their conditions.** The repository has benchmark scripts (`bench/`) but no
result tables were read. No sizes or rates are claimed in the README.

**Limits.** Edges are sorted by (source, target) but not deduplicated in the code read
(no `DISTINCT` or `unique` on the edge path); duplicates and self-loops pass through.
`uint64` targets with PLAIN encoding leave all compression to zstd on 1 MiB pages. Our
count (below) shows what that costs.

**Size of the icebug-disk `target` column, counted here** (sizes only, so machine load does
not matter; script `parquet_count.py` and `zcount.sh` in
`/home/tux/graphlab/scratch/r5-storage-work/`, input id order, the lab CSRs; each 1 MiB page
of PLAIN `u64` compressed alone with the zstd CLI): see the synthesis § "Interop sizes",
which lists roadnet-ca, web-google and lj against codec 0.

**Takeaways for Everygraph.**
- *Export (m6-05):* writing icebug-disk is two Parquet columns and a Cypher schema. It is
  the cheapest route by which LadybugDB can query a graph we built (S13, ADR 0021). It is
  pure Rust with the `parquet` crate if zstd comes from a pure-Rust encoder or is left off.
  Cost: 8 B per entry before compression. Test: export lj, mount it in LadybugDB, run a
  2-hop count, compare with ours.
- *Import:* reading icebug-disk is a Parquet decode (zstd + PLAIN `u64` → `u32`), never
  zero-copy. It is an ingest from an already sorted CSR: no sort, no id map; the encoder is
  the remaining cost.
- *Not a storage format for us:* 64 bits per entry plain, page-granular random access.

**Safe claims and do-not-claim.** Citable from the code (commit be7ca65): icebug-disk
stores `target` and `ptr` as uint64 Parquet columns, PLAIN-encoded and zstd-compressed, in
row groups of about 1 Mi rows; the edge path does not deduplicate. Do not claim: any
format-level size or speed from the project (none claimed); our own size counts are in the
synthesis and must be cited there.

**Citation leads.** The `bench/` scripts of the repository (no result
tables read); LadybugDB (carded as ladybug-2026).

**Decision proposed.** experiment (export to icebug-disk as the bridge to LadybugDB, inside
m6-05 or m9-03); reject as an internal format.

## kerbiriou-2019-pugz

```yaml
title: Parallel decompression of gzip-compressed files and random access to DNA sequences
authors: Maël Kerbiriou, Rayan Chikhi
year: 2019
venue: IPDPSW 2019
doi: 10.1109/IPDPSW.2019.00042
arxiv: 1905.07224
record: openalex:W2945334833; crossref:10.1109/IPDPSW.2019.00042
fulltext: https://arxiv.org/abs/1905.07224
local: /home/tux/graphlab/papers/r5-storage/2019-kerbiriou-pugz.pdf sha256:693e96691913b87ce280106adecf41619111c045373eb2c7cfb65e5eba12bccd
code: https://github.com/Piezoid/pugz (not cloned)
read: partial
read_parts: [abstract, §I, §VI-C (two-pass algorithm), §VII (setup, Tables I–II, Fig. 5)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [knespel-2023-rapidgzip]
```

**Problem and contract.** Exact parallel decompression of gzip ASCII files by splitting at
block boundaries and decoding with an unknown 32 KiB context of unique symbols, resolved in
a second pass. Requires decoded bytes in 9–126 (knespel-2023-rapidgzip §1.2).

**How it works.** Two passes (Fig. 3): parallel first pass with symbolic context; second
pass substitutes the context from the previous part. Based on libdeflate.

**Results, with their conditions.** 2 × 12-core Xeon E5-2670 v3, 2.3 GHz; FASTQ in memory;
output unsynchronised to /dev/null (Table II): gunzip 37, libdeflate 118, pugz 32 threads
611 MB/s **of compressed input** (16.5× gunzip, 5.2× libdeflate). Unordered output.

**Limits.** ASCII only; unordered output in the headline; whole decoded file in memory.

**Takeaways for Everygraph.** Superseded by rapidgzip and its Rust port for our use;
cite only as origin of two-stage decoding. libdeflate's single-thread figure (118 MB/s
compressed ≈ 0.4 GB/s decoded at ratio ~3.5, agent's arithmetic) matches our lab's
zlib-rs 0.3–0.6 GB/s.

**Safe claims and do-not-claim.** Citable, with conditions (2 × 12-core Xeon
E5-2670 v3, FASTQ in memory, unordered output to /dev/null): pugz at 32 threads decodes
611 MB/s of compressed input, 5.2× libdeflate (Table II). Do not claim: that it handles
binary or non-ASCII data, or ordered-output rates.

**Citation leads.** Successor carded (knespel-2023-rapidgzip, which
cites it). Code: github.com/Piezoid/pugz.

**Decision proposed.** reject — ASCII-only, unordered; rapidgzip-core covers the need.

## knespel-2023-rapidgzip

```yaml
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
```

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

## koohiesfahani-2021-localityanalysis

```yaml
title: Locality Analysis of Graph Reordering Algorithms
authors: Mohsen Koohi Esfahani, Peter Kilpatrick, Hans Vandierendonck
year: 2021
venue: IISWC 2021 (IEEE International Symposium on Workload Characterization), pp. 101–112
doi: 10.1109/IISWC53511.2021.00020
record: crossref:10.1109/iiswc53511.2021.00020
fulltext: author copy (local PDF, "© 2021 IEEE. Personal use" preprint notice). The arXiv id 2111.12281 in the task brief resolves to another paper (Satav et al., arXiv API 2026-11-30); not used
local: /home/tux/graphlab/papers/storage/2021-esfahani-localityanalysis.pdf sha256:7c76eab048eb518b17690cb642b2adf233d606df87ac8f23155bd189c38fb874
code: none read (Gorder commit 7ccdfe9 and Rabbit Order commit f67a79e used, §IV)
read: full
read_parts: [§I–X, Algorithm 1, Tables I–VII, Figs. 1–6]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, arai-2016-rabbitorder, lim-2014-slashburn, faldu-2019-dbg, balaji-2018-reordering, barik-2020-vertexreordering, boldi-2011-llp]
cited_by: [drescher-2023-boba]
```

**Problem and contract.** Explain why SlashBurn (SB), Gorder (GO) and Rabbit Order (RO)
help some graphs and hurt others, for a pull SpMV traversal (PageRank-like). Tools: a
trace-driven L3 simulator (§V-B, 15% total-miss error, 1.4% relative error), the N2N AID
spatial metric (mean gap between consecutive sorted in-neighbours, Eq. 1), miss rate by
degree, "effective cache size" (ECS), asymmetry and degree-range decomposition.

**How it works.** Five locality types (§IV-D): I neighbours of one vertex close (spatial);
II consecutive vertices share neighbours (temporal); III consecutive vertices have nearby
neighbours; IV–V shared-cache reuse across threads. N2N AID is close to the delta-coding
gap of one adjacency list, so it relates directly to compressed size (our inference; the
paper does not measure size). Their SpMV: pthreads, NUMA interleave, work stealing on
edge-balanced partitions, 8-byte vertex data, 1.2–2.1× faster than GraphGrind, GraphIt,
Galois (§III-B).

**Results, with their conditions.** 2× Xeon Gold 6130 (32 cores, 22 MB L3 per socket), 768
GB, no hyper-threading. Nine graphs, 1.0–7.9 B edges, zero-degree vertices removed (Table
I). Baseline "Bl" = input order. One SpMV traversal (Table IV, ms):
- Social: Twitter-MPI Bl 354, SB 339, GO 299 (−16%), RO 366 (+3%); Friendster Bl 771, SB
  761, GO 578 (−25%), RO 667 (−13%).
- Web: WebBase Bl 90, SB 145 (+61%), GO 89, RO 79 (−12%); SK Bl 117, SB 168, GO 109, RO
  109; Web-CC12 Bl 438, GO 311, RO 297 (−32%); UK-Union Bl 282, SB 486 (+72%), RO 285;
  ClueWeb09 Bl 2,221, SB 2,811 (+27%); GO and RO did not run on the largest graphs.
- Reorder time (Table II, s) and memory (GB): GO 5,697 s (Twitter-MPI), 4,894 s
  (Friendster), 6,587 s (Web-CC12), 19–33 GB; RO 35–139 s, 62–407 GB; SB 46–1,040 s, 29–116
  GB. RO's output varies run to run, up to ±5% (§IV-B): not deterministic.
- Twitter-MPI pull traversal: 100 K out-hubs cover 44% of edges; SK-Domain pull: 4% (Fig.
  6). Web graphs traverse faster in CSR (push-read), social graphs in CSC (Table VI).
- Fixes (§VIII, Table VII): stopping SB after its first iterations cuts preprocessing about
  in half and traversal 3–19%; restricting RO to an effective degree range cut Friendster
  preprocessing 139 → 103 s and Twitter-MPI 66 → 12 s with the same traversal time.

Labelled arithmetic (their numbers, one SpMV = one PageRank iteration): break-even
iterations = reorder time / time saved. GO: Friendster 4,894 s / 0.193 s ≈ 25,000;
Twitter-MPI 5,697 / 0.055 ≈ 104,000. RO: Friendster 139 / 0.104 ≈ 1,300; Web-CC12 72 /
0.141 ≈ 510; WebBase 37 / 0.011 ≈ 3,400. SB on web graphs never breaks even (slower).

**Limits.** One kernel shape (pull SpMV); BFS-like kernels are argued, not measured. Single
runs of RO. No size measurement. Simulation is L3 only. Input orders of the datasets are
whatever the sources ship (LAW web graphs are already well ordered, which is why SB and GO
gain little or lose there).

**Takeaways for Everygraph.**
- Strong negative-result evidence for m1-09 and m2-24: on already-ordered inputs (LAW web
  graphs) community and hub orders gain ≤ 12% or lose up to 72% for one SpMV; hours of
  Gorder pay back only after 10^4–10^5 iterations. This matches m1-09's twitter-sym result
  (input ids already good; Leiden DFS +7.6% bits). The log-gap gate (apply only if the new
  order's log-gap cost is lower) is the right guard; a kernel-side gate needs a kernel A/B.
- RO is not deterministic (±5%, §IV-B) and needs 62–407 GB: it fails D14 and our budget as
  published (see arai-2016-rabbitorder).
- Push vs pull asymmetry (Table VI): the best order depends on the traversal direction;
  our planner picks direction per kernel, so a single stored order cannot be optimal for
  all. Record this in m1-09's "what the order is for".
- N2N AID ≈ our log-gap cost per list: one metric can serve the encoder's locality score
  (challenge 7) and the planner's explain().
- Cheapest falsifiable test: none new; m1-09's A/B table already covers PageRank, BFS, WCC.

**Safe claims and do-not-claim.** Safe: on a 32-core Xeon Gold 6130, Gorder cut one pull
SpMV by 16–25% on Twitter-MPI and Friendster but took 1.4–1.6 h to compute (Tables II, IV);
SlashBurn slowed LAW web graphs by 27–72% (Table IV); Rabbit Order output varied up to ±5%
between runs (§IV-B). Do not claim: any compression effect; results for BFS or CC; the
arXiv id 2111.12281 for this paper.

**Citation leads.** Ref [31]: the same authors' "How do graph relabeling algorithms improve
memory locality?" (ISPASS 2021, pp. 84–86), the short precursor. Their later hub-centred
locality work: search Crossref by author, not yet done. Mukkara et al. BDFS; Jaleel et al.
RRIP; space-filling curves for graphs (refs [63], [64]). Citers: parent chase (G).

**Decision proposed.** monitor. It is evidence for the m1-09 gate and against Gorder and
SlashBurn as stored orders; monitor the authors' later hub-tiling work for kernel-side
locality.

## koohiesfahani-2024-paragrapher

```yaml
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
```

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

## koohiesfahani-2025-pgfuse

```yaml
title: Accelerating Loading WebGraphs in ParaGrapher (PG-Fuse and CompBin)
authors: Mohsen Koohi Esfahani
year: 2025
venue: arXiv preprint
arxiv: 2507.00716
record: openalex:W4416887889; arxiv:2507.00716 (no published version found)
fulltext: https://arxiv.org/abs/2507.00716
local: /home/tux/graphlab/papers/ingest-query/2025-koohiesfahani-paragrapher-accel.pdf sha256:04f7f4d3ccb49154329f4b13d98d73825ab4b46f26f6f287330d7e8ed2822592
code: https://github.com/MohsenKoohi/WG2CompBin, https://github.com/MohsenKoohi/ParaGrapher (not cloned)
read: full
read_parts: [§I–VI, Table I, Figs. 1–4 (captions and text; bar values not extractable)]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, chen-2023-compressgraph, koohiesfahani-2024-paragrapher]
cited_by: [koohiesfahani-2024-paragrapher]
```

**Problem and contract.** Two fixes for ParaGrapher's slow decode on fast storage:
PG-Fuse, a FUSE caching file system with 32 MiB blocks, and CompBin, a CSR whose ids use
⌈log2|V| / 8⌉ bytes (so 4 bytes, i.e. plain binary CSR, for every graph with |V| ≥ 2^24).

**How it works.** PG-Fuse turns the JVM's 128 kB reads into 32 MiB block reads and caches
blocks with an atomic per-block state (-3..>0, Fig. 1) and LRU revocation (§III). CompBin
decodes an id with b shifts and adds (Eq. 1).

**Results, with their conditions.** 2 × EPYC 7702, 128 c, 2 TB, shared Lustre with an SSD
pool (§V-A). PG-Fuse: 0.9–7.6× faster load; 10% slower on twitter-2010 (§V-B). CompBin:
21.8× on enwiki-2023 (3-byte ids), and for graphs "smaller than g500" binary CSR beats
WebGraph with or without PG-Fuse (§V-C). The crossover: when WebGraph is smaller than
binary CSR by less than ~50 GiB, binary wins; above ~100 GiB, WebGraph wins (Fig. 4, §V-D).
The thresholds depend on storage bandwidth and core count. No absolute times in the text.

**Limits.** Shared Lustre (noisy); figures only; one machine; the threshold is a statement
about this Java decoder at 128 cores. Twitter-2010 WebGraph 2.5 GiB vs CompBin 5.8 GiB
(Table I) still loads faster as binary.

**Takeaways for Everygraph.**
1. Independent evidence that a slow heavy codec loses to raw arrays on fast storage unless
   the size gap is large. It supports ADR 0004's light codec (Stream VByte) over BV-style
   codecs for the default store; it does not tell us whether `.eg` beats raw (see
   koohiesfahani-2024-paragrapher, takeaway 1, for the test).
2. Large read requests matter on network file systems: our readers should issue ≥ MiB
   reads. Cheap check in `everygraph-io`; no ADR.

**Safe claims and do-not-claim.** Citable, with conditions (2 × EPYC 7702,
128 cores, shared Lustre): PG-Fuse loads 0.9–7.6× faster than plain ParaGrapher, and binary
CSR beats WebGraph unless WebGraph saves more than about 50–100 GiB (Fig. 4, §V-D). Do not
claim: absolute load times (none in the text) or that the crossover holds for other
decoders, storage or core counts.

**Citation leads.** WG2CompBin and ParaGrapher code (not cloned).
No published version found.

**Decision proposed.** monitor — no new technique for us; it is supporting evidence.

## koohiesfahani-2025-potra

```yaml
title: On Optimizing Locality of Graph Transposition on Modern Architectures (PoTra)
authors: Mohsen Koohi Esfahani, Hans Vandierendonck
year: 2025
venue: arXiv preprint
arxiv: 2501.06872
record: openalex:W6948437865; arxiv:2501.06872 (no published version found)
fulltext: https://arxiv.org/abs/2501.06872
local: /home/tux/graphlab/papers/storage/2025-esfahani-transposition.pdf sha256:1d020623f1ee1d910cf987cce8fed82481195ab45a1669a579732a02959f9fc3
code: https://github.com/DIPSA-QUB/LaganLighter (C, OpenMP; not cloned; licence not checked)
read: full
read_parts: [§I–VII, Algorithms 1–2, Eqs. 1–3, Tables I–IV, Figs. 2–14 (values only where in text)]
retrieved: 2026-11-30
area: r5-storage
cites: [koohiesfahani-2024-paragrapher]
cited_by: []
```

**Problem and contract.** Shared-memory CSR → CSC transposition in RAM. Output lists are
**unsorted and in thread-dependent order** unless a sort follows; the sort is excluded from
all timings except §V-B (§V-A: "we do not include the sort time"). Extra memory near cache
size, unlike ScanTrans/MergeTrans, whose per-thread O(|V|) arrays use 6–26× the graph
size (Fig. 2) and run out of memory from clueweb09 up.

**How it works.** Atomic GT (Alg. 1): count in-degrees with `fetch_add`, prefix sum, then
scatter with `fetch_add` on insertion points. PoTra (Alg. 2): sample 1% of |V| positions
of the edges array, take the most frequent targets as high-degree vertices (HDV), number
of HDV k = |cache| / (|r|/α + d·t) (Eq. 1); a hash table maps HDV to a dense index; HDV get
per-thread 1-byte low counters + high-byte overflow counters and per-thread insertion
points, LDV use shared atomics. Each thread must process in step 3 the same partitions it
took in step 1 (`part2tid`), because HDV slots are private. A probe on a few edges picks
Atomic or HLH at run time (Step 0). Model: Eq. 2–3; HLH wins only if a cache-hit write
plus a hash probe costs less than an atomic miss.

**Results, with their conditions.** Zen2: 2 × EPYC 7702, 128 c, 2 TB, 8 NUMA nodes; Zen3:
2 × 7713; SPR: 2 × 6438Y+ with SMT (Table I). gcc 9.2, OpenMP, data in RAM.
- Atomic GT baseline on Zen2, 128 threads, unsorted (Table III): **twitter-2010 (1.5 G
  edges) 2.7 s** in CSR natural order, 3.7 s randomised; CSC 5.8 / 3.3 s. Friendster
  (3.6 G) 11.1 / 13.8 s.
- PoTra vs Atomic: 0.9–6.2× on Zen2, 0.9–8.7× on Zen3, mean 1.6× / 1.7× (§V-C, Figs. 8–9);
  on small graphs (|V| < 200 M, includes twitter and Friendster) at most 1.3× (Fig. 7);
  1.4–3.5× on randomised orders. On Sapphire Rapids HLH averages 0.9 ± 0.3× (§V-D): fast
  atomics there (540 ps miss vs 260 ps hit write) leave no room for the hash probe.
- Atomics cost < 10% over plain writes on SPR, Zen2, Zen3; 2.7× on SkyLakeX (Fig. 3).
- Scaling 16 → 128 cores: 3.2–4× (Fig. 11, g500 and msa10, not twitter). Step 3 dominates
  (Fig. 12). Neighbour sort with serial quicksort per list: up to ~60 s on the largest
  graphs, longer for random orders (Fig. 13). Sampling 0.4–1.6 s (Table IV).

**Limits.** Authors: load imbalance in step 3 (3.8 ± 4.4%), unimplemented fix; hash probe
cost machine-dependent. Ours: output order depends on scheduling (atomics, dynamic
partitions), so the bytes are not deterministic without a sort; no desktop CPU, no
two-channel memory system; the 16-core numbers are relative only.

**Takeaways for Everygraph.**
1. Our transpose (`crates/everygraph-ingest/src/build/transpose.rs`: stable counting sort
   into target buckets, each list sorted) is already deterministic. PoTra's gain is in
   unsorted scatter on random orders; with a stable bucket scatter, the order comes for
   free and no final sort runs. Do not adopt atomic scatter: it would need the sort that
   PoTra does not time.
2. Scale check for ADR 0006's target (≤ 15 s twitter-2010 at 16 threads): an unsorted
   atomic transpose takes 2.7 s on 128 Zen2 cores with 16 memory channels; at 16 cores
   and 3.2–4× less scaling, ~9–11 s on Zen2 (agent's arithmetic). The lab's 12.3 s at 32
   threads, sorted and deterministic, is in the same class. 15 s is reachable; a large
   win from PoTra itself is not expected on twitter (≤ 1.3×, Fig. 7).
3. Cheap idea that transfers: 1-byte counters with overflow for the degree count of the
   in-adjacency pass, which keeps the count array in L2/L3 (84% of vertices have degree
   < 256, Fig. 4). Deterministic; pure Rust; wasm-safe.
4. Falsifiable test (#240): a micro-benchmark on the 7950X of random `fetch_add` vs plain
   write miss rate (their LaganLighter `random-mem-bench` recipe), then the twitter
   transpose at 16 threads, phase times, sorted output, idle machine.

**Safe claims and do-not-claim.** Citable, with conditions (2 × EPYC 7702, 128
threads, data in RAM, unsorted output): atomic transposition of twitter-2010 takes 2.7 s
from the natural-order CSR (Table III); PoTra averages 1.6× over atomics on Zen2 and is at
most 1.3× on graphs with |V| < 200 M (Fig. 7); on Sapphire Rapids it averages 0.9×.
Do not claim: sorted or deterministic output from PoTra, timings that include the sort
(excluded except §V-B), or 16-core rates (our arithmetic only).

**Citation leads.** Wang et al., "Parallel Transposition of Sparse
Data Structures", ICS 2016 (10.1145/2925426.2926291), the ScanTrans/MergeTrans baselines.
Same group: "Exploiting in-Hub Temporal Locality in SpMV-based Graph Processing", ICPP 2021
(10.1145/3472456.3472462); LOTUS, PPoPP 2022 (10.1145/3503221.3508402). LaganLighter
random-memory benchmark (queue).

**Decision proposed.** experiment — only the byte-counter trick and the atomics probe;
reject atomic unsorted scatter for the product (determinism).

## kuschewski-2023-btrblocks

```yaml
title: "BtrBlocks: Efficient Columnar Compression for Data Lakes"
authors: Maximilian Kuschewski, David Sauerwein, Adnan Alhomssi, Viktor Leis
year: 2023
venue: Proceedings of the ACM on Management of Data 1(2), article 118 (SIGMOD 2023)
doi: 10.1145/3589263
record: crossref:10.1145/3589263
fulltext: author's version (TUM), local copy below
local: /home/tux/graphlab/papers/ingest-query/2023-kuschewski-btrblocks.pdf sha256:e3e8ae1911a776d83786bb511db1845fa7cbde4db604d01705d93e16cc9e65ac
code: https://github.com/maxi-k/btrblocks @ c950c3c01c1fbf91007936b05781d431a29a60d3 (MIT; not cloned, licence file read)
read: full
read_parts: [§1–8 (body text), Table 1, Listings 1–3, Figs. 1–8, Tables 2–5; related work §7 skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2015-simdbp128, lemire-2016-roaring, parquet-2026-format]
cited_by: [afroozeh-2025-fastlanesfile, vortex-2026, zeng-2023-columnar]
```

**Problem and contract.** A columnar compression scheme for data lakes: compress typed
columns (integers, doubles, strings) losslessly, bit-exact, so that a scan from S3 at
100 Gbit/s is not bound by decompression. It only produces compressed blocks; metadata,
statistics and indexes are "completely orthogonal" and left to other layers (§2.1,
"Metadata & Statistics"). No update model: blocks are written once.

**How it works.** Each column is cut into blocks of 64,000 values (§2.2). Per block, a
recursive scheme picker (Listing 1, §3): collect min, max, unique count and average run
length; drop schemes that cannot win (RLE if mean run < 2; Frequency if ≥ 50% unique);
compress a sample with every remaining scheme and keep the best ratio; recurse on the
scheme's outputs (RLE values and lengths, dictionary codes, ...) up to depth 3. The sample
is 10 runs of 64 values from random positions in non-overlapping parts of the block (1%,
Fig. 2). The pool (Table 1, Fig. 3): RLE, One Value, Dictionary, Frequency (top value +
bitmap + exceptions), FOR + bit-packing (SIMD-FastBP128, SIMD-FastPFOR from Lemire's
library), FSST for strings, and Pseudodecimal Encoding, new, for doubles (§4: a double
becomes (digits, exponent) when some power of ten round-trips exactly; −0.0, ±Inf, NaN
and the rest are patches; Listing 2). NULLs and exceptions are Roaring bitmaps (C++
CRoaring). Decoders are AVX2 and may write up to 32 bytes past the output end (Listing 3).

**Results, with their conditions.** One c5n.18xlarge (36 cores, AVX-512, 192 GiB), GCC
10.3, TBB, memory pre-touched, repeated runs averaged (§6). Data: 43 largest tables of
the Public BI benchmark, 119.5 GB in memory, 2,451 columns (§6.1), plus TPC-H. Sampling
costs 1.2% of compression time, picks a scheme within 2% of the best 77% of the time and
compresses 3.3% worse than the optimum (§6.3, Figs. 5–6). Compression ratio beats every
format except Parquet+Zstd (Fig. 7). In-memory decompression, all threads: 2.6×, 3.6×,
3.8× faster than Parquet, Parquet+Snappy, Parquet+Zstd on Public BI; 2.6×, 3.9×, 4.2× on
TPC-H (§6.6, Fig. 8). Full-dataset loads from S3, five largest workbooks, 10,000 loads
each: cost $0.97 vs $2.47 (Parquet), $1.74 (Snappy), $1.70 (Zstd); BtrBlocks reaches
T_c = 86.2 Gbit/s of compressed data against 91 Gbit/s for the raw S3 client (Table 5).
Scalar versions of every decoder are only 17% slower, still 2.3× faster than the best
Parquet (§6.8). What it counted: decode into memory only, no query work. What it left out:
the column-at-a-time S3 test (9× cheaper) is skewed by BtrBlocks storing one file per
column against Parquet's three dependent footer reads, as the authors say (§6.7, "Cost
comparability"); compression is "similar to Parquet" but given only qualitatively;
Parquet readers were Arrow C++ low-level API with row group 2^17.

**Limits.** Authors: no metadata layer, no compressed execution, x86 intrinsics. Ours:
the sample positions are random (§3.1), so the chosen cascade, and so the bytes, depend on
the RNG unless it is seeded (the code's seeding was not checked). Decoders over-write the
output buffer by up to 32 bytes. Block size 64,000 is not a power of two. C++ only, with
C++ dependencies (FastPFOR, CRoaring, FSST). Data is BI tables, not graph columns.

**Takeaways for Everygraph.**
- (a) Single-file container with 4 KiB sections, per-section hashes, A/B commit,
  deterministic bytes: says nothing. It argues for keeping metadata out of the data file,
  which `.eg` does the other way (one file, TOC at the end). One lesson does carry: the
  S3 result shows that a footer needing dependent reads costs real money on remote
  storage; `.eg` opens in two reads (header blocks, then TOC; ADR 0007), which is the
  right order.
- (b) Property columns as Arrow buffers: the main lesson. A small pool of lightweight
  schemes picked per block by sampling reaches about Parquet+Zstd size at several times
  the decode speed. `.eg` columns are raw Arrow buffers (`eg-columns.md` § 3): zero-copy,
  no decode. For hot per-pair weights and per-event times (ADR 0028) the gain would be
  size, at the cost of a decode step and of the zero-copy Arrow export (ADR 0019). Where:
  a later column codec value in the TOC (`eg-container.md` § 5, codec field), after 0.1.
  Conditions: cold or wide columns, and HTTP-range reads where bytes cost. Risk: the
  picker must be deterministic (seeded, or a fixed rule) for D14 byte identity; the C++
  code cannot be used; Vortex's `vortex-btrblocks` (Rust, Apache-2.0) is the
  alternative (card `vortex-2026`). Cheapest test: write the orkut `f32` weight and a
  `u32` time column with Vortex's compressor and with raw Arrow, compare bytes and the
  weighted PageRank iteration time (#240).
- (c) Static base plus segments: says nothing; blocks are immutable.
- Pseudodecimal shows the cost of exact float round-trip: −0.0 and NaN payloads are
  exceptions. `.eg` already writes canonical NaN and no −0.0 in result sections
  (`eg-container.md` § 1), which makes such a scheme simpler, not harder.

**Safe claims and do-not-claim.** Safe: "cascaded lightweight encodings picked by
sampling decompress 2.6–3.8× faster in memory than Parquet variants on Public BI, at a
ratio below only Parquet+Zstd (Kuschewski et al., §6.6, Fig. 8)". Do not claim: that
BtrBlocks is 9× cheaper to scan than Parquet in general (that test mixes file layout
with compression, §6.7); that it beats Zstd on size; that its results hold for graph
property columns, or for single-threaded decode (Fig. 8 is all threads).

**Citation leads.** Citers (Semantic Scholar, 92): FastLanes file format (carded),
ALP (10.1145/3626717, floats; in Vortex), "Data formats in analytical DBMSs" (VLDBJ,
10.1007/s00778-025-00911-1), Pcodec (arXiv 2502.06112), "Can Delta Compete with FOR?"
(VLDB workshops 2024), G-ALP and GPU FastLanes, "Towards Functional Decomposition of
Storage Formats" (CIDR 2025), "Virtual: Compressing Data Lake Files" (EDBT 2025),
OptFSST, "When Is a Columnar Scan Bandwidth-Bound?" (arXiv 2606.22423). Reference:
Damme et al. on cascades (cost model), FSST (PVLDB 2020).

**Decision proposed.** monitor — no change for 0.1: raw Arrow columns stay. Revisit as a
column codec when a column's size, not its read time, limits a target graph; test with
the Rust implementation in Vortex, never the C++ one.

## ladybug-2026

```yaml
title: LadybugDB — the icebug-disk reader (Parquet-backed relationship tables)
authors: LadybugDB contributors (Kùzu fork)
year: 2026
venue: software (GitHub)
record: none (software)
fulltext: https://github.com/LadybugDB/ladybug
local: /home/tux/graphlab/scratch/competitors/ladybug (clone made by r6-systems)
code: https://github.com/LadybugDB/ladybug @ ea5848c65e85c5fc5c746154dafdfec2945fc266, 2026-11-29 (MIT)
read: code
read_parts: [docs/icebug-disk.md, src/storage/table/ice_disk_rel_table.cpp:1-230]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** Query a graph stored as icebug-disk Parquet files with Cypher,
without importing it. Tables are immutable (`docs/icebug-disk.md`).

**How it works.** A relationship table backed by icebug-disk opens two `ParquetReader`s per
scan state, one for `indices` and one for `indptr` (`ice_disk_rel_table.cpp:76-99`). The
whole `indptr` file is decoded once into a `std::vector` shared by all threads
(`loadIndptrData`, `:192-230`). A scan from a set of bound source nodes reads only the rows
`[indptr[minNode], indptr[maxNode + 1])` and the row groups that cover them
(`:124-176`); the comment says this turns a full-query scan "from O(#batches × #edges) into
O(#edges) total". The edge rows are then decoded by the Parquet reader, row group by row
group. Object-store URIs (`s3://`, `https://`) are accepted as storage.

**Results, with their conditions.** None read. The r6-systems area owns LadybugDB's speed.

**Limits.** This is decoding, not zero-copy: every query that touches a list decodes the
Parquet pages (zstd, then PLAIN `u64`) that hold it. Random access is at row-group or page
granularity: a 1-neighbour lookup decodes at least one page. Range pruning uses the
min-max of the bound nodes, so a scattered frontier reads the whole span between them.

**Takeaways for Everygraph.**
- Evidence that "running on an external CSR without import" in a database means a
  per-query decode of a columnar file, with the row pointers held decoded in RAM. The same
  shape fits our `CompressedStream` source: index in memory, data read through
  `ByteSource`. A Parquet-backed `Source` would decode pages instead of Stream VByte
  records and could serve sequential scans; it would be slow for random lists.
- For the bridge to LadybugDB (S13, ADR 0021), icebug-disk export is enough; LadybugDB does
  not need our bytes.

**Safe claims and do-not-claim.** Citable from the code (commit ea5848c): an icebug-disk
relationship scan decodes the whole `indptr` file once into memory and reads only the row
groups that cover `[indptr[minNode], indptr[maxNode + 1])`
(`ice_disk_rel_table.cpp:124-230`). Do not claim: zero-copy access, or any speed (none read;
r6-systems owns it).

**Citation leads.** Kùzu (CIDR 2023, queue); r6-systems' LadybugDB card.

**Decision proposed.** monitor; use as the reader side of the export experiment of
`icebug-format-2026`.

## langdale-2019-simdjson

```yaml
title: "Parsing gigabytes of JSON per second"
authors: Geoff Langdale, Daniel Lemire
year: 2019
venue: The VLDB Journal 28(6), pp. 941–960
doi: 10.1007/s00778-019-00578-5
arxiv: 1902.08318
record: crossref:10.1007/s00778-019-00578-5
fulltext: https://arxiv.org/abs/1902.08318 (v7, 23 Jul 2024)
local: /home/tux/graphlab/papers/ingest-query/2019-langdale-simdjson.pdf sha256:504e85a963f5d8f23fddb0d8e04192cdedaf6540488866104e48e9f5ad0f7363
code: https://github.com/simdjson/simdjson (C++, Apache-2.0, not cloned); Rust port https://github.com/simd-lite/simd-json @ 00a71f6a931f7f365c23d7fc8d1f84ad693304d3 (2026-10-27, Apache-2.0 OR MIT; crates.io simd-json 0.19.0)
read: full
read_parts: [§1–5, Appendix B, Tables 1–13, Figs. 1–9; simd-json Cargo.toml features, README Safety/portable, src/lib.rs simd128 dispatch]
retrieved: 2026-11-30
area: r5-storage
cites: [muehlbauer-2013-instantloading, ge-2019-speculativecsv]
cited_by: [ellmann-2026-csveee, stehle-2020-parparaw]
```

**Problem and contract.** Full, validating JSON parsing (RFC 8259, UTF-8 validation, number
range checks) into a tape of 64-bit words, on one core. Integers outside [−2^63, 2^63) and floats
such as 1e309 are rejected, not rounded (§2). One error code per document; no line numbers.

**How it works.** Two stages (§3). Stage 1 reads 64-byte blocks with SIMD: odd-length backslash
runs mark escaped quotes (Fig. 3); unescaped quotes → in-string mask by prefix XOR with one
carry-less multiply (Fig. 4); `vpshufb` nibble lookups classify structural and white-space bytes
(§3.1.2, Table 1); set bits become an index array, 8 at a time unconditionally (Fig. 6); UTF-8 is
validated with SIMD (§3.1.5). Stage 2 walks the index with a goto-based state machine and parses
strings and numbers. Numbers are parsed character by character; only a run of ≥ 8 fractional
digits uses a SWAR check plus a `pmaddubsw`/`pmaddwd` conversion of 8 digits (§3.2.1, Fig. 7).
Carry between blocks is a few bits of state (footnote 2).

**Results, with their conditions.** Intel i7-6700 Skylake, 3.4 GHz (3.7 turbo), and i3-8121U
Cannon Lake (Table 3); one thread, hyper-threading off; documents already in memory, no disk or
network (§4). GCC 9.1.
- Speed, Skylake (Table 10): twitter 2.2 GB/s, gsoc-2018 3.2, canada (mostly floats) 1.1,
  numbers (random floats) 1.1, marine_ik 0.94, mesh 0.95. RapidJSON 0.38–0.86; sajson 0.46–1.0.
- Stage 1 costs 0.65–1.22 cycles/byte (Table 12, first column). The sota-ingest-query summary
  "stage 1 is 0.5–1 cycle/byte" is slightly low: random is 1.22.
- Cost model, R² ≥ 0.99 (§4.3): total cycles ≈ 19·F + 11·S + 0.92·B on Skylake (F floats,
  S structural characters, B bytes). Each number costs dozens of cycles.
- Large file (84 MB, not in cache): 1.4 GB/s (Table 13).
- Parse then traverse twitter: 1.8 GB/s versus 2.2 GB/s parse only (Table 9).
What is counted: parse + validate into the tape; the tape is in memory; nothing persisted.
Determinism: one thread; output is a function of the input.

**Limits.** Single-threaded; the authors only say stage 1 "can be further parallelized" (§5).
Numbers are the slow path and were not optimised for integers. No dense-integer benchmark (files
of integer arrays are absent; numbers.json is floats). JSON, not CSV.
Rust port: simd-json 0.19.0 (2026-10-27), Apache-2.0 OR MIT, `rust-version` 1.88. Default
features include `swar-number-parsing` and `runtime-detection`. Has AVX2, SSE4.2, NEON and wasm
`simd128` paths (src/lib.rs, `impls::simd128`). README: "uses a lot of unsafe code"; 526 `unsafe`
occurrences in src (grep count). It parses in place (mutable input buffer).

**Takeaways for Everygraph.**
1. Integer parsing (m2-05): the paper gives no fast integer path to copy; its trick is for ≥ 8
   fractional digits. Our reader already does unchecked accumulation for ≤ 19 digits and checked
   accumulation beyond (crates/everygraph-ingest/src/text/parse.rs:215-252), which is the right
   overflow design. A SWAR 8-digit conversion for ids of ≥ 8 digits (Friendster, Twitter ids) is
   the transferable piece; cheapest test: micro-benchmark `decimal()` with and without an 8-digit
   SWAR step on the id fields of twitter-sym text, cycles per field.
2. Structural scan: prefix-XOR quote mask + classification would replace our per-line `find`
   calls. Gain is bounded: at ~7 cycles/byte today, the scan is not the dominant cost unless the
   number path is fixed first. Use `std::arch` per ISA or a portable SWAR; no new dependency.
3. JSON Lines edge input, if ever planned: simd-json is a usable pure-Rust crate, but its unsafe
   volume argues for a fuzzed boundary; serde_json is the safe fallback.

**Safe claims and do-not-claim.** Safe: "simdjson parses and validates JSON at 0.94–3.2 GB/s
on one Skylake core, documents in memory (Table 10)"; "number-heavy files run at about 1 GB/s".
Do not claim: multi-core numbers; "1 cycle per byte" for the whole parse (that is stage 1 only);
that it speeds up integer parsing in general.

**Citation leads.** Mison (Li et al., PVLDB 10, 2017; low). Mytkowicz et al., "Data-parallel
finite-state machines", ASPLOS 2014 (medium: enumerative FSM, same idea as ParPaRaw on CPU).
Lemire's later "Number parsing at a gigabyte per second" (SPE 2021; medium for float columns,
weights). Keiser & Lemire, "Validating UTF-8 in less than one instruction per byte" (SPE 2021; low).
Langdale & Lemire later "On-demand JSON" work (low).

**Decision proposed.** monitor — technique source for a later SIMD scan of the text reader;
no dependency and no change to m2-05 now.

## lecuyer-2021-gorderreplication

```yaml
title: "[Re] Speedup Graph Processing by Graph Ordering"
authors: Fabrice Lécuyer, Maximilien Danisch, Lionel Tabourier
year: 2021
venue: ReScience C 7(1), #3
doi: 10.5281/zenodo.4836230
record: datacite:10.5281/zenodo.4836230 (Zenodo; not in Crossref)
fulltext: https://doi.org/10.5281/zenodo.4836230
local: /home/tux/graphlab/papers/storage/2021-lecuyer-gorderreplication.pdf sha256:8d25df75988bd50132ac65396cdefeffce7662d8a861248f6f321d283333e18c
code: https://github.com/lecfab/rescience-gorder (SWH swh:1:dir:e318a0ad72f81e2cb2af1ca614d1c171dd3f0909; not cloned, licence not checked)
read: full
read_parts: [§1–5, Tables 1–3, Figs. 1, 3–6, S1]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, lim-2014-slashburn, balaji-2018-reordering, boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** An independent replication of wei-2016-gorder: ten orders
(Original, Random, MinLA, MinLogA, RCM, InDegSort, ChDFS, simplified SlashBurn, LDG, Gorder
w = 5), nine kernels, nine datasets (the original eight plus epinion). Their own CSR and
kernel code; Gorder's unit heap taken from the authors' code (§2.3).

**How it works.** Re-implements the kernels from the paper's short descriptions (§2.1: NQ
sums neighbour degrees; PR 100 iterations, α = 0.85; DS greedy; Diam 5,000 SSSP). SlashBurn
is simplified (one hub per step, isolated nodes only, §2.3). MinLA/MinLogA by local search;
simulated annealing did no better (Fig. 3). perf/ocperf cache counters (§3.5).

**Results, with their conditions.** SGI UV2000, Xeon E5-4650L 2.6 GHz, 128 GB, 20 MB L3;
kernels single-threaded (not stated otherwise).
- Gorder is first in 40 of 81 series; RCM first in 24, ChDFS in 16 (Fig. 6a). The
  original paper had Gorder outranked once. RCM wins BFS, SP and Diam; ChDFS wins DFS
  (§3.3).
- Against the input order: "10 to 50% faster than without ordering" (§1); on sdarc runtime
  −15% to −50% with the same CPU-execution time, a 3× cut of cache stall (§3.5, Fig. 1).
  Up to 2.5× for Diam on sdarc against the input order, 3.7× against Random (PR, wiki).
- The input order beats MinLA and MinLogA (§3.3).
- Ordering time (Table 2, seconds): Gorder livejournal 118, twitter 25,475 (7.1 h), sdarc
  32,488 (9.0 h); RCM 10 / 158 / 406; InDegSort 1 / 30 / 85; ChDFS 1 / 54 / 76. Gorder
  throughput falls from 380 K edges/s (pokec) to 60 K edges/s (sdarc): not linear. Their
  hardware is 2–5× slower than the original's for the same codes.
- PR cache (Table 3): L1 miss sdarc Original 19.0% → Gorder 9.3%, RCM 11.0%, ChDFS 11.8%;
  Random 23.4%.
- Window w from 64 to 2,048 gives 3% more PR speed than w = 5 on flickr (Fig. 4).

Labelled arithmetic (their numbers): Gorder on twitter costs 25,475 s; RCM costs 158 s and
is within a few percent of Gorder on most kernels (Fig. 5, Fig. 6a; exact ratios only in
bars). So against RCM, Gorder's extra 25,317 s must be repaid by the small remaining gap:
thousands of runs, as the authors say citing balaji-2018-reordering (§4).

**Limits.** Kernel implementations differ from the original (descriptions were short);
SlashBurn simplified; per-kernel ratios only in figures; no memory, size or determinism
numbers; Random is the only added baseline. Single-threaded kernels on a NUMA machine.

**Takeaways for Everygraph.** The replication moves the weight from Gorder to cheap
traversal orders: RCM and DFS orders are as good in half the cases for 1–2% of the cost.
This supports m1-09's arms (BFS order: BFS 0.31–0.64, PageRank 0.59 on Friendster, 218 s
sequential there) and argues against adding Gorder. If a kernel-locality order is ever
wanted, test RCM (a BFS from low-degree starts, deterministic with id tie-breaks) before
anything heavier. Cheapest test: an `rcm` arm in `9f0476a5d069:lab/m1-09-hierarchy-order/src` beside
`bfs`, bits and A/B kernels.

**Safe claims and do-not-claim.** Safe: an independent replication confirmed Gorder as best
on average but found RCM or ChDFS faster in about half of 81 series (Fig. 6a), and Gorder
ordering times of 7.1 h (twitter) and 9.0 h (sdarc) on an E5-4650L (Table 2). Do not claim:
exact per-kernel ratios (figures only); that Gorder is "always best".

**Citation leads.** balaji-2018-reordering (amortization, already carded); Then et al. VLDB
2014; Stanton–Kliot KDD 2012; Corneil et al. 2003 (BFS diameter).

**Decision proposed.** reject (Gorder, on this evidence); prefer traversal orders (BFS, RCM)
for any kernel-locality arm.

## lehmann-2026-mphfsurvey

```yaml
title: "Modern Minimal Perfect Hashing: A Survey"
authors: Hans-Peter Lehmann, Thomas Mueller, Rasmus Pagh, Giulio Ermanno Pibiri, Peter Sanders, Sebastiano Vigna, Stefan Walzer
year: 2026
venue: ACM Computing Surveys 58(10), 1–36
doi: 10.1145/3797036
arxiv: 2506.06536
record: crossref:10.1145/3797036
fulltext: https://arxiv.org/abs/2506.06536 (v3, 5 Feb 2026)
local: /home/tux/graphlab/papers/ingest-query/2025-lehmann-mphf-survey.pdf sha256:2f83203a7258ccb031217715bf66eb0565b7bb8578210676157a435c49f92a91
code: https://github.com/ByteHamster/MPHF-Experiments @ 8fd76faa296b3543651bc66a6acdc5289b86a182 (GPL, per the survey §9; licence file not checked)
read: full
read_parts: [§1–10, Tables 1–7, Figs. 1–12, app. A–F, reference list; txt copy, figures only as text]
retrieved: 2026-11-30
area: r5-storage
cites: [pibiri-2024-pthashem]   # also cites PtrHash, PHast, Consensus-RecSplit, BBHash: sibling H cards, ids to reconcile
cited_by: []
```

**Problem and contract.** A survey of static minimal perfect hash functions (MPHF): a bijection
from a fixed key set S of n keys to [n], undefined on keys outside S, with no key storage.
Lower bound n·log2(e) ≈ 1.443 bits/key (§1). It sorts methods into three families: through
retrieval (BPZ, GOV, SicHash, ShockHash, MorphisHash; §5), through brute force (bucket
placement: FCH, CHD, PTHash, PHOBIC, PtrHash, PHast; recursive splitting: RecSplit,
SIMDRecSplit, Consensus-RecSplit; §6), and through fingerprinting (BBHash, FMPH, FMPHGO, FiPS;
§7). It adds asymptotics (§8, Table 5) and one shared benchmark (§9, app. C–F).

**How it works.** Shared tools (§3.1): a master hash of 64 or 128 bits makes the build
independent of the key distribution and of key length; partitioning by hash (with prefix sums,
or PtrHash's equal output range per part and a remap of the slots past n); remapping of a
non-minimal function by rank or by a list of free slots (PTHash's way). Bucket placement (§6.1,
Table 2): map keys to buckets with a skewed function, place buckets by falling size, search a
per-bucket seed ("pilot") by brute force, store the seeds in a compressed array. PtrHash stores
one byte per bucket and evicts placed buckets cuckoo-style when no seed in 0..255 works; PHast
uses uniform buckets, fixed-width seeds, no partitions, a small output window per bucket, and
takes the seed with the smallest hash values; PHast+ uses additive placement and bit-parallel
seed tests. Consensus (§6.2) encodes all seeds jointly with backtracking and reaches 1.444
bits/key.

**Results, with their conditions.** One machine for the main results: Intel i7-11700, 8 cores
/ 16 threads, clock pinned at 2.5 GHz, 2 memory channels, L3 16 MiB; GCC 14.2, Rust 1.85;
code state of 12 Oct 2025 (§9 p. 22). Keys: synthetic strings of uniform random length
10–50 bytes, random bytes except 0. Single-threaded; n = 10^8 for the main table. What is
counted: build time from keys in RAM to the finished structure (no I/O, no dedupe: keys are
distinct by construction); query time per key, measured as throughput, warm. No figure or
table reports peak build memory. No claim about determinism appears anywhere in the text.
- Table 6 (app. C, p. 38; bits/key, build ns/key, query ns, L1 misses): PtrHash λ=3.0 linear
  vec 2.990 / 141 / 45 / 1.0; PtrHash λ=4.0 cubic EF 2.118 / 358 / 47 / 1.0; PHast S=7 λ=3.7
  1.998 / 750 / 43 / 1.1; PHast+ δ=2 S=8 λ=4.35 2.074 / 181 / 38 / 1.1; PTHash λ=6 α=0.95 EF
  2.150 / 1125 / 119; PTHash-HEM same config 2.150 / 1137 / 126; PHOBIC λ=6 IC Rice 2.076 / 603
  / 123; FMPH γ=1.5 3.013 / 103 / 139; FiPS γ=1.5 3.119 / 103 / 123; SicHash α=0.97 2.080 /
  349 / 140; bipartite ShockHash-RS ℓ=128 1.489 / 371,678 / 296; Consensus k=32768 1.444 /
  71,301 / 445.
- Guidance (§9.1 p. 23): "Because PtrHash and PHast cover such a large range of
  configurations, they are a good initial choice in practice." App. C: "PtrHash a good
  choice optimizing the overall trade-off." §9.2: PHast is the query winner, "almost three
  times faster than most other competitors, and only PtrHash gets close".
- Scaling in n (§9.3, Fig. 8, 10^6 to 2·10^8 keys): bucket-placement builds scale almost
  linearly; PtrHash and PHast queries drop past 10^7 keys when the structure leaves the cache;
  FMPH, BBHash and CHD builds slow down most with n (random access to a large bit vector).
- Parallel build (§9.4, Fig. 9; self-speedups only, no absolute times): strong scaling at
  10^8 keys and weak scaling at 10^7 keys per thread, up to 16 threads. BBHash, PTHash (direct
  parallel), FMPH and FMPHGO reach about 5× at 16 threads; PTHash-HEM scales best among
  externally partitioned methods; PtrHash scales well but gains little from hyperthreading;
  PHast scales because each thread works on a window with a gap to the next one. App. E
  (Fig. 11): the same on an EPYC 7702P, 64 cores, 8 channels, up to 1.28·10^9 keys in weak
  scaling, again only as self-speedups.
- Small sets (app. D, Table 7, 10^4 keys): PHOBIC's interleaved coding costs 40–62 bits/key,
  PHast and PHast+ builds cost 44,000–60,700 ns/key (start-up cost); PtrHash stays at 3.16
  bits/key and 147 ns/key.
- ARM (app. F, Ampere Altra): same ranking; PtrHash queries slightly slower there.

**Limits.** Authors: absolute times depend on clock pinning (app. F notes that an earlier
version without pinning gave different results); multi-threaded numbers are biased by how
well each code partitions (§9.4). Ours: the survey has no external-memory section and no
external-memory experiment; external memory appears only as a property of PTHash-HEM [146],
EMPHF and GOV in the related text. It does not measure peak build memory, determinism across
thread counts, or behaviour with duplicate keys. Keys are synthetic and distinct; there is no
real string set (URLs, hex addresses). The parallel plots give only self-speedups, so no
parallel ns/key can be read from them. The survey lists implementations by paper, not by
language, except "FMPH ... in the Rust programming language" (§7).

**Takeaways for Everygraph.**
1. ADR 0008 choice confirmed by an independent source: the PtrHash construction is one of the
   two methods the survey recommends first (§9.1). Our 2.61 bits/key at λ=3.5 cubic, 8-bit
   pilots sits between Table 6's two PtrHash rows (2.99 at λ=3.0 linear; 2.12 at λ=4.0 cubic
   with EF-coded remap). No change to ADR 0008.
2. Size: at our scale the hash function is not where the bytes are. Our dictionary is 24.3
   bytes/key at 500 M 20-byte keys (ADR 0008 official re-run); the function is 0.33 bytes/key
   (1.3 %). The smallest practical bucket-placement row (PHast, 1.85–2.0 bits/key) would save
   about 0.08 bytes/key, about 40 MB at 500 M keys, and Consensus (1.444) about 0.15
   bytes/key at 100–1,500× the build time. Not worth a second solver.
3. Query: the survey's query numbers are for the function alone. Our verified forward lookup
   also reads slot→id and compares the key in the key store, so PHast's 43 ns against
   PtrHash's 45–47 ns (Table 6) does not move our lookup or the 3.6 B mapping loop. The
   mapping loop is DRAM-bound on slot→id; see #m2-25 (staged loop).
4. Build: Table 6 gives PtrHash 141–358 ns/key single-threaded at 2.5 GHz; our solver
   measured 5.69 M keys/s on one thread (about 176 ns/key; different machine and clock;
   ADR 0008 review evidence). No surveyed method with ≤ 2.6 bits/key is clearly faster to
   build per thread; PHast+ δ=2 (181 ns/key, 2.07 bits) is level. The 76 s of the 500 M build
   is dominated by dedupe and key-store work, not by the solver (ADR 0008: the dedupe pass is
   the ingest bottleneck).
5. Determinism: the survey gives no help. For the Rust codes it names, PHast's parallel build
   in `ph` splits buckets by the thread count (`bsuccinct-rs/ph/src/phast/builder.rs:252–275`
   @ eea2cc9: `buckets_per_thread` from `threads_num`, which is also capped by
   `rayon::current_num_threads()`), so the stored seeds depend on the thread count. PtrHash's
   crate draws eviction randomness from a clock-seeded generator (ADR 0008 amendment). Our
   parts of 2^15 keys solved independently remain the deterministic option.
6. Pure Rust in the survey's set (crates.io, 2026-11-30): `ptr_hash` 2.1.5 (MIT; PtrHash);
   `ph` 0.11.0 (MIT OR Apache-2.0; FMPH, FMPHGO, PHast, PHast+; 101 `unsafe` occurrences in
   `ph/src` at eea2cc9; uses rayon); `sux` 0.15.5 (Apache-2.0 OR MIT; Vigna's PHastR and
   static functions; 675 `unsafe` occurrences in sux 0.15.4 `src`); `boomphf` 0.6.0 (MIT;
   BBHash port, last release 2023). `pthash` 0.4.0 on crates.io is a GPL-3.0 binding to the
   C++ code, not Rust. wasm32 builds were not checked. None is adoptable as is under our
   rules (deterministic output, own stored form, `cargo deny`).
- Cheapest falsifiable test: none needed for the decision. If the size question returns,
  compute the share of the hash function in the dictionary at the 65 M-key hex set; adopt a
  smaller function only if that share exceeds 5 %.

**Safe claims and do-not-claim.** Safe: "The 2026 MPHF survey recommends PtrHash and PHast as
a good initial choice (§9.1)"; "on 10^8 synthetic strings, single thread at 2.5 GHz, PtrHash
queries take 45–47 ns and PHast 43 ns (Table 6)"; "Consensus-RecSplit reaches 1.444 bits/key
at 71 µs/key build". Do not claim: that the survey evaluates external-memory construction,
determinism or peak memory (it does not); that its parallel figures give build rates (they
give self-speedups only); that its numbers transfer to real string sets or to unpinned
clocks. Do not mix its absolute times with those of the PtrHash, PHast or PHOBIC papers: the
earlier review (`docs/research/sota-ingest-query.md` § 2.1) lists Consensus-RecSplit at
"30,245 / – ns, 199 ns query" and PHOBIC at "254 / 40 at 8 t, 57" for the i7-11700; v3
Table 6 gives 71,301 ns and 445 ns for Consensus and 603 ns and 123 ns for PHOBIC λ=6. The
earlier figures come from other sources or an unpinned-clock version; cite Table 6 of v3 or
the journal version. The survey is now ACM CSUR 58(10), 2026, not only arXiv.

**Citation leads.** PHOBIC (Hermann et al., ESA 2024, 10.4230/LIPICS.ESA.2024.69): optimal
bucket function, small partitions. FiPS in Lehmann's thesis (10.5445/IR/1000176432):
sorting-based, cache-friendly construction, relevant to a bounded-memory build. Parallel BuRR
(Becht, Lehmann, Sanders, arXiv 2411.12365). PaCHash (Kurpicz, Lehmann, Sanders, ALENEX 2023,
10.1137/1.9781611977561.CH14): packed hash tables with few external accesses, relevant to the
`[key | id]` slot layout of #m2-07. Gaffney and Patel, "Is Perfect Hashing Practical for OLAP
Systems?" (CIDR 2024): MPHF inside a database engine. Botelho and Ziviani, external perfect
hashing (CIKM 2007, 10.1145/1321440.1321532). MorphisHash (arXiv 2503.10161). Citers of the
CSUR version were not chased (Crossref count 4 on 2026-11-30).

**Decision proposed.** monitor. The survey confirms the PtrHash construction of ADR 0008 and
shows no surveyed method with a better size/build/query trade-off that matters at our
dictionary size. Re-read only if the hash function's share of the dictionary grows (for
example integer keys with no key store) or if a deterministic parallel PHast-style build
appears.

## lemire-2015-simdbp128

```yaml
title: Decoding billions of integers per second through vectorization
authors: Daniel Lemire, Leonid Boytsov
year: 2015
venue: Software: Practice and Experience 45(1), pp. 1–29 (online 2013)
doi: 10.1002/spe.2203
arxiv: 1209.2137
record: crossref:10.1002/spe.2203
fulltext: https://arxiv.org/abs/1209.2137 (v7, 30 Jan 2021)
local: /home/tux/graphlab/papers/storage/2015-lemire-simdbp128.pdf sha256:9e099ed1147092054629fb84a2b516bf3a9b38e5784d6047bec2ce8cf9f07f68
code: https://github.com/lemire/FastPFor (not cloned; Apache-2.0 per the repository, not checked)
read: partial
read_parts: [abstract, §1, §3 (differential coding), §4 bit unpacking (text, Fig. 10 caption), §5 SIMD-BP128 and SIMD-FastPFOR format text, §6.1–6.5 text, §7 discussion, §8 conclusion, Appendix (2-optimality); Tables IV–V values only where quoted in the text]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [pibiri-2020-invertedsurvey, ottaviano-2014-pef]
```

**Problem and contract.** Fast lossless coding of 32-bit integer arrays (posting lists, column
values), mostly sorted and coded as deltas. Sequential decode of whole arrays; one thread.

**How it works.**
- SIMD-BP128: blocks of 128 integers bit-packed in a "vertical" layout (4 lanes); 16 blocks form
  a 2048-integer meta-block preceded by a 128-bit descriptor of 16 bit widths (§5). Padding for
  128-bit alignment costs 0.3–0.4 bits/int (text near Table V).
- SIMD-FastPFOR: the same packing with patched exceptions stored per bit width in pages.
- Vectorized differential coding "D4": δi = xi − x(i−4), so the prefix sum is one SIMD add per
  4 values (§3). It runs at ≈5,000 M ints/s against ≈2,000 M for the scalar prefix sum, but the
  deltas are 4× larger: about +1 bit/int for SIMD-BP128, up to +2 bits (§3, §6.4).
- **Integers left over after the last full 128-block are coded with Variable Byte** (§5,
  "We compress the remainder using Variable Byte").

**Results, with their conditions.** Intel Core i7-2600 3.4 GHz, one thread, data in RAM,
warm (§6.1).
- Synthetic ClusterData/Uniform: on short arrays (2^15 integers, ≥14 bits/int) decode ranges
  from 220 M ints/s (Variable Byte) to 2,500 M ints/s (SIMD-BP128 with D4) (§6.4).
- Vectorized unpacking of bit width ≤ 8: ≈6,000 M ints/s (Fig. 10b); it needs blocks of 128.
- GOV2 and ClueWeb09 posting lists, aggregated by AOL query-log weights (Table V): SIMD-BP128
  dominates varint-G8IU, PFOR and PFOR2008 on size and speed; above 1,300 M ints/s only
  SIMD-BP128, SIMD-BP128 D4 and SIMD-FastPFOR D4 remain (§6.5.2). BP32 5.5 bits/int,
  SIMD-BP128 6.3, OptPFD 4.5 on GOV2 (§7).
- Decode speed drops on short, poorly compressible arrays, most for the new schemes; varint-G8IU
  and Simple-8b depend less on length (§6.5.1, Fig. 12c, g).
Counted: decode including prefix sum. Left out: lists shorter than 128 (the VByte tail), random
access, ARM, graph data.

**Limits.** The authors: blocks of 128 limit random-access granularity (§7). Ours: at mean
degree 17–76 every Everygraph list is shorter than one block, so SIMD-BP128 would code it
entirely with Variable Byte. The paper's speed and size apply only to hub lists. D4 coding
breaks the "gap − 1" form and adds ~1 bit/entry.

**Takeaways for Everygraph.**
- Codec 0: no change. The format does not fit short lists.
- Hub handling and the compact tier (m1-16, m1-17): 128-word bit packing of hub blocks is
  already in the m1-16 census list. This paper gives the decode-speed ceiling for it (≈6 G
  ints/s unpack at width ≤ 8, Fig. 10b) and the 0.3–0.4 bits/int alignment cost. Cheapest
  test: the census's hub-block count; only if it shows ≥15 % on hub blocks, a lab decoder.
- Prefix sum: the scalar prefix sum alone caps decode near 2 G ints/s (§3). Everygraph's SIMD
  prefix sum on 4 lanes keeps exact gaps, so D4 is not needed.
- wasm: vertical 4-lane layout maps to `simd128`; no blocker seen (not tested).

**Safe claims and do-not-claim.** Safe: "SIMD-BP128 decodes up to ≈2.5 G ints/s with
vectorized differential coding on a Core i7-2600, one thread (Lemire–Boytsov 2015, §6.4)";
"arrays are packed in blocks of 128 and the remainder is coded with Variable Byte (§5)". Do
not claim: any speed for arrays shorter than 128, or that SIMD-BP128 beats Stream VByte (the
two were never measured together here).

**Citation leads.** FastLanes (PVLDB 2023, 10.14778/3598581.3598587), which widens the
interleaved layout to 1,024 values; Lemire–Boytsov–Kurz SIMD intersection (carded as
lemire-2016-simdintersect); Trotman QMX.

**Decision proposed.** reject for codec 0 (short lists); monitor for hub blocks through the
m1-16 census.

## lemire-2016-roaring

```yaml
title: Consistently faster and smaller compressed bitmaps with Roaring
authors: Daniel Lemire, Gregory Ssi-Yan-Kai, Owen Kaser
year: 2016
venue: Software: Practice and Experience 46(11)
doi: 10.1002/spe.2402
arxiv: 1603.06549
record: openalex:W2949366051; crossref:10.1002/spe.2402
fulltext: https://arxiv.org/abs/1603.06549 (v4, 2 Mar 2018)
local: /home/tux/graphlab/papers/storage/2016-lemire-roaring.pdf sha256:6e4a1e84d755ac48ddee938cd743b392fe5cbf63df92b1f41fc252c00a862d07
code: https://github.com/RoaringBitmap/RoaringBitmap v0.5 (Java, Apache-2.0; not cloned)
read: full
read_parts: [§1–7, Alg. 1–3, Tables I–VI, App. A]
retrieved: 2026-11-30
area: r5-storage
cites: [chambi-2016-roaring, lemire-2016-simdintersect]
cited_by: [lemire-2018-croaring]
```

**Problem and contract.** Add run containers to Roaring so sorted data with long runs
compresses as well as RLE bitmaps, without losing Roaring's speed. Exact.

**How it works.** Third container: sorted (start, length−1) pairs of 16-bit values, 2 + 4r bytes
(§4). `runOptimize` converts a container to runs only if smaller; run counting on bitmaps uses
popcount of `(C << 1) ANDNOT C` and stops early above 2047 runs (Alg. 1). Six container pairs
for each operation, with predicted output types (§5.1). Lazy unions skip cardinality updates.

**Results, with their conditions.** Java 8 (JMH), i7-4770 3.4 GHz, one thread, 8 datasets × 200
bitmaps (universes 0.2–4.3 M), heap and memory-mapped.
- Size (Table Ic): Roaring+Run 0.34–15.1 bits/int; on sorted data it beats Concise/WAH in 3 of 4
  cases (WeatherSort 0.34 vs 0.43); plain Roaring 3.2 there.
- Speed (Table III, relative to Roaring+Run): random access 14–920× faster than Concise/WAH;
  successive intersections 3.5–460×; unions 1.7–43×. Runs cost at most ~25 % on random access
  and make sorted-data intersections up to 2× faster.
Left out: uncompressed bitsets, sorted arrays, hash sets (only bitmap formats compared, §6);
multi-threading; graph data.

**Limits.** No baseline that Everygraph would use. Gains depend on sorted (run-rich) data.

**Takeaways for Everygraph.** Run containers matter for view masks only if masks are runs of
consecutive ids, which happens after a locality order (Leiden-DFS, BP) or for id-range views.
Cheapest test: count runs per 2^16 chunk of real view masks (for example a k-core or a
community in BP order) and compute Roaring+Run size against n/8 bytes. Frontier use: see
`lemire-2018-croaring`.

**Safe claims and do-not-claim.** Citable, with conditions (Java 8, one thread,
i7-4770, 8 datasets, universes up to 4.3 M): Roaring with run containers is 0.34–15.1 bits
per integer (Table Ic) and runs cost at most about 25% on random access (Table III). Do not
claim: results against uncompressed bitsets or sorted arrays (not compared), or any result
on graph data.

**Citation leads.** CRoaring (carded). Rust `roaring` crate (software).

**Decision proposed.** defer.

## lemire-2016-simdintersect

```yaml
title: SIMD Compression and the Intersection of Sorted Integers
authors: Daniel Lemire, Leonid Boytsov, Nathan Kurz
year: 2016
venue: Software: Practice and Experience 46(6)
doi: 10.1002/spe.2326
arxiv: 1401.6399
record: openalex:W2951870329; crossref:10.1002/spe.2326
fulltext: https://arxiv.org/abs/1401.6399 (v13, 20 Apr 2020)
local: /home/tux/graphlab/papers/storage/2016-lemire-simdintersect.pdf sha256:8423c15c9f1377052cc27fc421dee459e716dba9bf7758f87ddd7d05f99adf66
code: https://github.com/lemire/SIMDCompressionAndIntersection (Apache-2.0, per §7.1; not cloned)
read: full
read_parts: [§1–8, Tables I–VIII, Fig. 1–10, Alg. 1–4, App. A–B]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [chambi-2016-roaring, lemire-2016-roaring, lemire-2018-croaring]
```

**Problem and contract.** Decode sorted 32-bit lists compressed with deltas fast, and intersect
sorted lists fast, for conjunctive queries. Exact results.

**How it works.** Codecs: S4-BP128 (bit packing in blocks of 128 interleaved for 4-lane SIMD),
S4-FastPFOR (patched), VARINT. Deltas D1 (x_i − x_{i−1}), D2, DM, D4 (x_i − x_{i−4}); D4 is
4× larger deltas (~2 bits/int more) but needs one `paddd` per 4 ints (Table III). The prefix
sum is fused into unpacking, halving register stores (§5, Alg. 1). Intersections on
uncompressed arrays (§6): V1 compares one value of the short list with T = 8 values of the long
list; V3 adds a two-level search in 4T blocks; SIMD galloping doubles the step in units of T.
Hybrid: V1 if ratio < 50, V3 if < 1000, galloping above (§6.2.1). Lists are always decompressed
before intersecting (§7.7).

**Results, with their conditions.** Xeon E5-1620 (Sandy Bridge) 3.6 GHz, one thread, GCC 4.7,
data in RAM, SSE only.
- Decode (Table V, ClusterData, 2^16 ints): S4-BP128-D4 5.4 G ints/s at 6.0 bits/int (dense),
  4.4 G at 16.5 (sparse); D1 3.9 / 3.0; VARINT 1.2 / 0.3 G ints/s at 8.0 / 17.2 bits/int.
- Intersection (Fig. 7, synthetic): long list 2^22 ints, short list from 2^22 down to ~420.
  V1 best up to 16:1, galloping best beyond 1024:1; SIMD hybrid up to 2× scalar galloping up to
  64:1, near equal beyond. Uniform data is up to 2.5× slower than clustered (§7.6).
- Real queries (Table VI, uncompressed): SIMD SvS 0.5 / 0.7 / 1.5 ms per query vs galloping
  0.7 / 1.4 / 2.8 vs merge 2.8 / 3.3 / 6.6 (GOV2 sorted, GOV2 unsorted, ClueWeb09). Short lists
  in these queries have 140 K–480 K entries (Table IV).
- Compressed plus bitmaps (Table VII): ClueWeb09 S4-BP128-D4 5.6 ms at 7.5 bits/int without
  bitmaps, 1.9 ms at 9.1 bits/int with B = 32; VARINT 17.5 ms.
- Skipping inside compressed lists (Table VIII, VARINT, blocks of 32 or 256): slower than
  decode-and-gallop in most cases (up to 60 %), faster in a few (up to 15 %).
Left out: lists of tens of entries (the shortest list tested is ~420); multi-threading;
AVX2/AVX-512, ARM; cost of the scalar tail when lengths are not multiples of T.

**Limits.** Posting-list workloads with long lists. Graph intersections in triangle counting
on a degree-ordered forward adjacency are mostly short-vs-short (both lists bounded by about
√(2m) out-degree) with a hub tail. That regime is not measured here.

**Takeaways for Everygraph.**
- Triangle and common-neighbour kernels: the lab merge is a branchless scalar merge
  (`79446ebc88b2:lab/m1-13-compressed/src/kernels.rs:426`). Candidates: V1 with T = 8 for ratios < 50, and
  galloping for ratios ≥ 1000 (hub against a small list). Pure Rust with `core::arch` SSE2,
  NEON and wasm simd128 `i32x4.eq`; counts are exact, so D14 holds. Cheapest test: interleaved
  A/B of merge vs merge+galloping-above-ratio vs V1 on orkut and twitter-sym forward lists, in
  one harness run.
- Compressed-domain intersection: the evidence says decode-then-intersect wins for fast
  codecs; skipping needs a sampled index (~2 bits/int for Skipper) and still loses. Do not
  pursue intersection on Stream VByte blocks without full decode.
- Codec: D4 or DM deltas would speed the prefix sum of Stream VByte decode at a size cost of
  1–2 bits/entry; Everygraph's lists are short, so the prefix sum is a small share of decode.
  Not worth a format change without a measured decode profile.
- Bitmap hybrid for hub lists (HYB+M2, up to ~3× faster queries, larger index) maps to "hub
  rows as bitsets" for triangle counting; it costs n/8 bytes per hub and must fit the budget.

**Safe claims and do-not-claim.** Citable, with conditions (Xeon E5-1620,
one thread, SSE only, warm): S4-BP128-D4 decodes 5.4 G ints/s at 6.0 bits/int on dense
ClusterData (Table V); the V1/galloping hybrid is up to 2× scalar galloping up to 64:1 size
ratios (Fig. 7); skipping inside VARINT lists was slower than decode-and-gallop in most
cases (Table VIII). Do not claim: results for lists of tens of entries (shortest tested
about 420), for AVX2, ARM or wasm, or for graph triangle workloads.

**Citation leads.** Stream VByte, SIMD-BP128, Culpepper–Moffat
HYB+M2 (queue). Code: github.com/lemire/SIMDCompressionAndIntersection.

**Decision proposed.** experiment (intersection kernel A/B; no format change).

## lemire-2018-croaring

```yaml
title: "Roaring Bitmaps: Implementation of an Optimized Software Library"
authors: Daniel Lemire, Owen Kaser, Nathan Kurz, Luca Deri, Chris O'Hara, François Saint-Jacques, Gregory Ssi-Yan-Kai
year: 2018
venue: Software: Practice and Experience 48(4)
doi: 10.1002/spe.2560
arxiv: 1709.07821
record: openalex:W2759878005; crossref:10.1002/spe.2560
fulltext: https://arxiv.org/abs/1709.07821 (v6, 7 Feb 2022)
local: /home/tux/graphlab/papers/storage/2018-lemire-roaringsoftware.pdf sha256:ee5dcfcbbe5b7f6e20db5a9b122d81a13efb2b257ddd002007891510087e8e95
code: https://github.com/RoaringBitmap/CRoaring v0.2.33 (C, Apache-2.0; not cloned)
read: full
read_parts: [§1–6, Tables 1–13, Fig. 1–9, Alg. 1–3, App. A–C]
retrieved: 2026-11-30
area: r5-storage
cites: [chambi-2016-roaring, lemire-2016-roaring, lemire-2016-simdintersect]
cited_by: []
```

**Problem and contract.** CRoaring, a C Roaring library with SIMD set operations, benchmarked
against an uncompressed bitset, a sorted `std::vector`, `std::unordered_set`, BitMagic,
EWAH, WAH and Concise. Exact sets of 32-bit integers.

**How it works.** Roaring (bitset, array, run containers; see `chambi-2016-roaring`,
`lemire-2016-roaring`) plus: `bts`/`sbb` to set bits and track cardinality at ~1.8
cycles/bit (§3.2); AVX2 Harley–Seal popcount, ~2× `popcnt` (§4.1); SSE4.2 `pcmpistrm`
array intersection (§4.2, Fig. 6); SIMD merge network for unions (§4.3); SIMD difference and
symmetric difference (§4.4–4.5).

**Results, with their conditions.** i7-6700 (Skylake) 3.4 GHz, turbo off, one thread, GCC 5.4
`-O3 -march=native`, warm, inputs immutable, outputs materialized. Densities from Table 3.
| per input value | bitset | sorted vector | Roaring |
|---|---|---|---|
| memory, bits (Table 4) | 5.7 (d 0.17) … 888 (d 0.0008) | 32 | 0.34 … 15.1 |
| iterate, cycles (Table 5) | 6.7–10 (d ≥ 0.06); 33–46 (d ≈ 0.001) | "practically free" | 5.2–9.6 |
| membership, cycles/query (Table 6) | 2.4–3.7 | 152–661 | 17–77 |
| 2-by-2 AND, cycles (Table 7a) | 0.13–0.42 (d ≥ 0.06); 19.5–33 (d ≈ 0.001) | 3.3–7.8 | 0.08–1.43 |
| 2-by-2 OR, cycles (Table 7b) | 0.13–0.40; 13.6–23.7 | 5.5–7.7 | 0.17–3.87 |
| wide union of 200 (Table 8) | 0.09–0.35; 9.9–16 | 37–619 | 0.04–3.26 |
Large set (App. B, Table 12: 100 × 10^7 ClusterData ints in [0, 10^9), density 1 %): bitset
100 bits/value, AND 25.4 cycles; vector 32 bits, AND 11.2; Roaring 13.5 bits, AND 2.58,
membership 381 cycles vs bitset 4.9. SIMD code gives 1.2–5× over CRoaring's own scalar code
(Tables 10, 13).
Left out: multi-threaded operations; frontier-style workloads (a set built once per BFS level
and scanned once); the cost of clearing a bitset between uses; ARM; universes above 10^9.

**Limits.** The authors: no single structure wins everywhere; run-container operations are not
vectorized; random access is up to 3× slower than BitMagic because of the key binary search.
Ours: the tests are database bitmaps, not graph frontiers.

**Takeaways for Everygraph.** (Frontier sets, view masks, visited sets.)
- Visited sets and dense frontiers: use a plain bitset. At densities ≥ ~6 % a bitset is 1.5–2×
  faster than Roaring on AND/OR and 5–20× faster on membership (Tables 6–7). A visited set
  over Friendster (65.6 M nodes) is 8.2 MB as a bitset (arithmetic), small next to the
  adjacency, and its membership test is the hot path of BFS. Roaring would cost 17–77 cycles
  per test.
- Sparse frontiers: a sorted array (which Everygraph's frontier drivers already take as node
  lists, `crates/everygraph-kernels/src/edge_map/mod.rs:21-65`) iterates for free; building
  one is a sort or a scan. Roaring helps only when sparse sets must be intersected or unioned
  with each other, which BFS-like kernels do not do.
- View masks: Roaring fits masks kept between calls over large universes at low density
  (≤ 1 %), for example a community or k-core shell in a 65 M-node graph: 13.5 bits/value at
  1 % vs 100 bits for a bitset (Table 12). With run containers and a locality order it can be
  far smaller (see `lemire-2016-roaring`).
- Cost and risk: results are exact and order-free, so D14 holds; parallel set operations are
  by key range. Pure Rust: a Rust port exists (`roaring` crate; licence and wasm build not
  checked here); CRoaring is C and is excluded from the core.
- Cheapest falsifiable test: record frontier densities per BFS level on orkut, twitter-sym and
  Friendster (counts only), and the densities of the view masks the API creates. If no
  persistent mask falls below ~1 % density on graphs ≥ 10 M nodes, Roaring has no role.

**Safe claims and do-not-claim.** Citable, with conditions (i7-6700, one thread,
turbo off, warm): membership costs 2.4–3.7 cycles in a bitset and 17–77 in Roaring
(Table 6); at 1% density over [0, 10^9) Roaring takes 13.5 bits per value against 100 for a
bitset (Table 12). Do not claim: multi-threaded results, frontier workloads (not tested),
or ARM results.

**Citation leads.** Rust `roaring` crate (licence and wasm build to
check); BitMagic (software).

**Decision proposed.** defer (bitset for visited/dense frontiers, sorted arrays for sparse
frontiers stay; revisit Roaring only for persistent sparse view masks after the density count).

## lemire-2018-streamvbyte

```yaml
title: "Stream VByte: Faster byte-oriented integer compression"
authors: Daniel Lemire, Nathan Kurz, Christoph Rupp
year: 2018
venue: Information Processing Letters 130, pp. 1–6
doi: 10.1016/j.ipl.2017.09.011
arxiv: 1709.08990
record: crossref:10.1016/j.ipl.2017.09.011; arxiv:1709.08990 (journal_ref IPL 130); openalex:W2758508602
fulltext: https://arxiv.org/abs/1709.08990 (v2, 27 Sep 2017)
local: /home/tux/graphlab/papers/storage/2018-lemire-streamvbyte.pdf sha256:b5347f7d0954fdf34c4e053374bc92b144c99c456892c1babf7f426010af0274
code: https://github.com/lemire/streamvbyte @ 089549994faf3657c13e62f6a1a7b2f544308922 (2026-11-14, Apache-2.0; local copy /home/tux/graphlab/sota-2026-11-26/papers/compression/code/streamvbyte)
read: full
read_parts: [§1–5, Fig. 1–6, Table 1; code include/streamvbyte.h:27-102, src/ file list (0124, delta, arm, x64)]
retrieved: 2026-11-30
area: r5-storage
cites: [plaisance-2015-maskedvbyte, lemire-2016-simdintersect]
cited_by: [pibiri-2020-invertedsurvey, benocci-2026-annindex]
```

**Problem and contract.** Lossless coding of arrays of 32-bit unsigned integers, mostly small
ones, with very fast decoding. Sorted lists are coded as deltas; the decoder rebuilds them with
a prefix sum. Byte-aligned; one thread; no random access structure beyond the format itself.

**How it works.** The format is Google's varint-GB (2 bits per integer give a length of 1–4
bytes; one control byte per 4 integers), but all control bytes go in one stream and all data
bytes in a second stream (§4, Fig. 3). The decoder reads one control byte, loads 16 data bytes,
looks up a 16-byte shuffle mask and a length C in two 256-entry tables, applies `pshufb`, and
advances the data pointer by C (Fig. 4, 7 lines). Control bytes sit at predictable addresses,
so the CPU can load several ahead. A 4-wide SIMD prefix sum (2 shifts, 2 adds) restores the
deltas (§2). Groups of fewer than 4 integers, and the last bytes when fewer than 16 data bytes
remain, use a scalar path (§4). The count N must be stored outside the stream; the control
stream takes ⌈2N/8⌉ bytes. Code (not paper): a `0124` variant with lengths 0, 1, 2, 4 bytes
(`streamvbyte_encode_0124`, `streamvbyte_decode_0124`, header lines 27, 77), delta and zigzag
variants, NEON decoders, and branchy decoders 10–25 % slower on mixed widths (header lines 79-91).

**Results, with their conditions.** Intel i7-4770 (Haswell) 3.4 GHz, turbo off, one thread,
GCC 4.8; data in RAM, decoded into a 4096-integer buffer that stays in L1 (§5). ClueWeb09
posting lists of the 1 M most frequent words, grouped by length 2^K…2^(K+1)−1.
- Decode with delta: 4.0 G ints/s on the most compressible groups down to 1.1 G ints/s;
  varint-G8IU 2.7–1.1; Masked VByte and varint-GB 2.6–0.5; VByte 1.1–0.3 (Fig. 5a, text p. 8).
- At least 2.5× scalar VByte, up to 2× varint-G8IU; in the worst case 70 % of `memcpy` speed.
- Size: 0.5–2 bits per integer more than VByte (Fig. 5b).
- Seek (first value ≥ target) and select (i-th value) on blocks of 256 random integers: up to 3×
  faster than VByte (Fig. 6), fastest when all deltas fit in one byte.
Counted: decode plus prefix sum. Left out: the speed per list length (Fig. 5 groups by
compressibility, and short lists are mixed into the less compressible groups); per-list call
overhead; output to RAM; ARM; multithreading; any graph data.

**Limits.** The authors: no compression of runs of zero control bytes (they suggest RLE).
Ours: Everygraph lists have mean degree 17–76. A 17-entry list is 4 SIMD quads plus one scalar
integer, and it often has fewer than 16 data bytes left before its end, so the scalar tail and
the per-list setup are a large share of its cost. The 4.0–1.1 G ints/s figures are bulk figures
and an upper bound for such lists (inference). Fig. 6 measures seek inside one 256-integer
block, not across a list index.

**Takeaways for Everygraph.**
- Codec 0 (m2-03) is this format with zigzag first entry and gaps − 1. The paper confirms the
  decode design and the SIMD prefix sum (§2) that m2-03 lists as "untested in the lab". Cheapest
  test: a microbenchmark of decode time per list at 17, 32, 76 and 1,024 entries, warm and from
  RAM, against bulk decode of the same entries. If the per-list cost dominates below ~64
  entries, the gain is in batching lists (m2-03 batch decode API), not in the kernel.
- The 0124 variant exists only in code; the paper has no size or speed data for it. The m1-16
  census remains the only way to size it (no change to m1-16).
- Licence Apache-2.0; Everygraph's own Rust decoder copies no code, so the licence only matters
  for the test vectors.
- Hub handling: nothing in the paper. The format has no restart points; m1-17 must add them.

**Safe claims and do-not-claim.** Safe: "On a 3.4 GHz Haswell, one thread, ClueWeb09 posting
lists decoded into L1, Stream VByte decodes 1.1–4.0 billion delta-coded integers per second
and is at least 2.5× faster than scalar VByte (Lemire et al. 2018, Fig. 5a)"; "it uses 0.5–2
more bits per integer than VByte (Fig. 5b)". Do not claim: speeds for short adjacency lists,
speeds on ARM or wasm, or any number for the 0124 variant from this paper.

**Citation leads.** Citers 2022–2026 (Semantic Scholar): RISE, a Rust inverted-index library
(CIKM 2026, arXiv 2606.07187); GPU-native compressed neighbor lists (IPDPS 2026, arXiv
2602.19873); LICO, SIMD-aware learned inverted-index compression (PACMMOD 2026,
10.1145/3802079); SFVInt (DaMoN 2024, arXiv 2403.06898); Benocci et al. (carded).
Related, not a citer: FastLanes (PVLDB 16(9), 10.14778/3598581.3598587).

**Decision proposed.** adopt (already adopted as codec 0); experiment: the per-length decode
microbenchmark above before m2-03 freezes block framing.

## li-2025-amortized

```yaml
title: "Amortized Cost in Graph Reordering: Why BFS Ordering Deserves More Attention"
authors: Shang-Lin Li, Tung-Wei Kuo
year: 2025
venue: SSDBM 2025 (article 2, 12 pages)
doi: 10.1145/3733723.3733730
record: openalex:W4411469363; crossref:10.1145/3733723.3733730
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-li-amortized.pdf sha256:255e25309ad087c8da4982f882b4d9b9d21791a9efed22fb39e31f5bd3224581
code: none found
read: full
read_parts: [§1–6, Tables 1–5, Figs. 2–11 (bar and line charts: values read only where the text states them)]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, faldu-2019-dbg, wei-2016-gorder, arai-2016-rabbitorder, drescher-2023-boba, lim-2014-slashburn]
cited_by: []
```

**Problem and contract.** Amortized cost = T_reorder / (T_before − T_after): the number of
kernel runs that pay for a reorder; ∞ when there is no gain (§2.3). Compares the input order,
a BFS order, Gorder (window 5), RCM, DegSort, Hub Sort, Hub Clustering and DBG on Ligra.

**How it works.** BFS order: BFS from one random vertex, neighbours in input order, no
sorting inside a level; vertices not reached are appended in input order (§3.2). It differs
from RCM in three ways: random start instead of the lowest degree, no sort by degree, only
the start's component. 20 random starts hit the largest component at least 16 times on every
graph (Table 3). **Reorder time includes the edge-list → CSR conversion** for every method
(§4.2.2).

**Results, with their conditions.** Intel i9-9900K (8 cores, 16 threads; thread count of
the runs not stated), 128 GB, Ligra kernels: BC, Bellman–Ford SP, PageRank, PageRank-Delta,
Radii. 12 real graphs: 4 directed (pokec, flickr, liveJournal, pld-arc, Table 4) and 8
bipartite (Table 5); BA and Powerlaw-Cluster graphs of 1 M nodes.
- PageRank-Delta amortized cost on pokec / liveJournal: Gorder 111.28 / 77.68 runs, RCM
  24.93 / 19.29 (Table 1).
- Average speed-up: BFS order 24%, RCM 26% (§4.2.1, Fig. 2); degree orders are negative on
  pokec and liveJournal (Fig. 2f, Table 2).
- BFS order has the lowest amortized cost in 47 of 60 cases and ∞ once, against 8–15 times
  for the others; on average 25% below RCM and 80% below Gorder and the degree orders
  (§4.2.3).
- BA graphs: every order's cost rises with density m; PC graphs: BFS and RCM speed-ups grow
  with clustering p, near 100% at p = 1 (Figs. 6–7, 11).

**Limits.** (1) **8 of 12 real graphs are bipartite with a constructed input order:** right
side ids 0…r−1, then the left side (§4.1.1). That puts every edge across a large id gap, so
any traversal order gains; the paper says BFS order "achieves greater acceleration on
bipartite graphs" for this reason (§4.2.1). The headline "90% lower on bi-fkr" is such a
case. (2) The start vertex is random and not seeded in the text: not reproducible as
described. (3) Speed-ups are bar charts; only Table 1 gives numbers. (4) No compressed size,
no BFS kernel, no WCC timing (MIS and CC changed iteration counts and MIS size, §6).

**Takeaways for Everygraph.** Supports m1-09 and m2-24 in a narrower form than the abstract:
on the four non-bipartite graphs a single BFS order is about as fast as RCM for traversal
kernels and much cheaper than Gorder (Table 1). It gives no evidence on bits per entry, where
m1-09 measured BFS order at −10% to +6%. Use: BFS order stays the cheap traversal order, with
a fixed start (lowest id of the largest component, or a seeded choice) for D14. The metric
"runs to break even" is the right one for `explain()` (synthesis § 6).

**Safe claims and do-not-claim.** Safe: on Ligra, an 8-core i9-9900K, and 12 graphs of which
8 bipartite, a BFS order had the lowest amortized reorder cost in 47 of 60 cases (§4.2.3); on
pokec and liveJournal PageRank-Delta, Gorder needed 111 and 78 runs to repay, RCM 25 and 19
(Table 1). Do not claim: the 90% figure without "bipartite graph with sides numbered apart";
any effect on compression; a deterministic BFS order from this paper.

**Citation leads.** Parallel RCM (Karantasis et al., SC'14); SeqDFS; the butterfly-counting
degree-sort variant for bipartite graphs.

**Decision proposed.** adopt the metric (break-even runs) in `explain()`; BFS order stays an
m1-09/m2-24 candidate with a deterministic start; no new arm.

## li-2025-graphar

```yaml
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
```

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

## libdeflate-2026

```yaml
title: libdeflate (and the Rust binding libdeflater)
authors: Eric Biggers (libdeflate); libdeflater maintainers
year: 2026
venue: software
record: none (software)
fulltext: https://github.com/ebiggers/libdeflate ; https://github.com/libdeflater/libdeflater
local: none (README read online)
code: https://github.com/ebiggers/libdeflate (MIT; commit not recorded); libdeflater 1.26.1 on crates.io, 2026-09-17
read: partial
read_parts: [libdeflate README (licence, performance claim, "no support for streaming"), crates.io metadata of libdeflater and libdeflate-sys]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** Whole-buffer DEFLATE/zlib/gzip in C; "no support for
streaming" (README); the caller must know an output bound.

**How it works.** Not read beyond the README.

**Results, with their conditions.** README claims "significantly faster than zlib" with no
number. Third-party: 118 MB/s compressed input on a 2.3 GHz Xeon E5-2670 v3
(kerbiriou-2019-pugz, Table II).

**Limits.** C; whole-buffer only, so a 30 GB file needs chunked framing (BGZF-like) to
use it; libdeflater wraps the C library (`libdeflate-sys`), so it breaks the no-C rule.

**Takeaways for Everygraph.** Not usable in the core (C, no streaming). zlib-rs is already
within reach of zlib-ng and of ISA-L on one core (zlib-rs-2026, rapidgzip-core-2026), so
there is no single-thread case for a C inflate.

**Safe claims and do-not-claim.** Citable: whole-buffer only, "no support for
streaming" (README). Do not claim: any speed (the README gives none; 118 MB/s comes from
kerbiriou-2019-pugz, Table II).

**Citation leads.** None.

**Decision proposed.** reject — C dependency, no streaming.

## lim-2014-slashburn

```yaml
title: "SlashBurn: Graph Compression and Mining beyond Caveman Communities"
authors: Yongsub Lim, U Kang, Christos Faloutsos
year: 2014
venue: IEEE TKDE 26(12):3077–3089
doi: 10.1109/TKDE.2014.2320716
record: crossref:10.1109/tkde.2014.2320716
fulltext: author copy (journal layout), local file below
local: /home/tux/graphlab/papers/storage/2014-lim-slashburn.pdf sha256:51d1194b5391f832e54a3c3122b071af1c3998a8fb5b1882484a6677debbb2be
code: none read
read: full
read_parts: [§1–5, Algorithms 1–3, Lemmas 1–2, Tables 3–7 captions and text, Figs. 4–13 captions; per-graph numbers in Figs. 9 and 11 are plots, not read as values]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [arai-2016-rabbitorder, faldu-2019-dbg, koohiesfahani-2021-localityanalysis]
```

**Problem and contract.** Reorder nodes so that the adjacency matrix has few, dense b×b
blocks, for block-compressed storage and block matrix-vector products on MapReduce (§2.1).
Lossless. The cost model is blocks, not gaps: cost_nz = non-empty blocks; cost_it = an
information-theoretic bits-per-edge bound per block (§2, Eqs. 1–2).

**How it works.** Algorithm 1: remove the k highest-degree nodes (the "k-hubset") and give
them the lowest free ids; find connected components of the rest; give the non-giant
components ("spokes") the highest free ids, by decreasing component size; recurse on the
giant component until it has ≤ k nodes. Variants (§2.5): greedy hub selection (update
degrees after each removal) and "hub-ordering" of spokes (sort by the last hub they touch,
then size). k = 0.5% of n is the suggested setting (§2.4). Time O(|E| + |V| log |V|) per
iteration, i = n·w(G)/k iterations, w(G) the "wing width ratio"; space O(|V|) beyond the
graph (Lemmas 1–2). Sequential.

**Results, with their conditions.** Seven to eight graphs, the largest LiveJournal (4.8 M
nodes, 69 M edges; Table 3). Against random and natural order and DegSort, cross
association, spectral and shingle orders (§4). Non-empty blocks up to 20× fewer than
random and 6.1× fewer than the second best; information-theoretic bits per edge up to 2.1×
lower than random and 1.2× lower than the second best (Fig. 9 caption). The gain against
the natural order per graph is only in plots. One Hadoop PageRank iteration on gzip-coded
blocks of LiveJournal: SlashBurn gives the smallest file and the shortest time (Fig. 11,
plot only). Real graphs shatter fast: w(G) 0.037–0.099; Erdős–Rényi 0.358–0.611; Chung–Lu
graphs match the real ones (Table 4). Larger k cuts run time sharply with a small bits
increase (Fig. 13). No reorder wall times in the text; Rabbit Order ran SlashBurn
sequentially with k = 0.02n and found it trailing Rabbit, LLP and RCM on PageRank
(arai-2016-rabbitorder §IV-B).

**Limits.** Authors: ties between equal giant components are broken at random; no order
inside a component (§2.4, §2.5.2). Ours: (a) the cost model (blocks, entropy bound, gzip)
is far from a gap codec; no gap or BV result. (b) Hubs first, spokes last, giant
component in the middle: neighbours of low-degree nodes can be far apart in id space,
which a per-node gap codec pays for. (c) Sequential, many CC passes on hub-heavy graphs.
(d) Not deterministic as written (random ties, unordered components); fixable by
tie-breaking on id.

**Takeaways for Everygraph.**
- No product use. The hub-first idea overlaps DBG (degree grouping, already an m1-09 arm:
  −3.1% bits on twitter-sym, +2.5% on lj). SlashBurn's spoke ordering is not a gap
  objective.
- The shattering fact (removing ~4–10% top-degree nodes splits power-law graphs; Table 4)
  is useful elsewhere: it bounds how many "hub" rows a hub-aware layout (a separate hub
  block, as GraphCSR or Rebo do) must hold. Cheapest test: count the giant component after
  removing the top 1%, 5% of nodes by degree on lj and twitter-sym (one BFS each).

**Safe claims and do-not-claim.** Safe: SlashBurn recursively removes top-degree hubs and
places the small components after them; real power-law graphs shatter after removing
3.7–9.9% of nodes (Table 4). Do not claim: any gap-codec or BV size gain; any kernel
speed-up beyond one Hadoop PageRank iteration on one graph; per-graph gains against the
natural order (plots only).

**Citation leads.** Kang and Faloutsos ICDM 2011 (the conference version,
10.1109/ICDM.2011.26); Chierichetti et al. KDD 2009 (shingle order); cross-association
(Chakrabarti et al. KDD 2004).

**Decision proposed.** reject for Everygraph's codec and kernels; its cost model does
not match ours, and its one kernel test is MapReduce.

## mackenzie-2019-bpreproducibility

```yaml
title: "Compressing Inverted Indexes with Recursive Graph Bisection: A Reproducibility Study"
authors: Joel Mackenzie, Antonio Mallia, Matthias Petri, J. Shane Culpepper, Torsten Suel
year: 2019
venue: ECIR 2019 (Advances in Information Retrieval, LNCS 11437), pp. 339–352
doi: 10.1007/978-3-030-15712-8_22
record: crossref:10.1007/978-3-030-15712-8_22
fulltext: author copy (local PDF; origin as recorded in /home/tux/graphlab/papers/storage/)
local: /home/tux/graphlab/papers/storage/2019-mackenzie-bpreproducibility.pdf sha256:51de944b33acf800bfe6bcf00d6ed77de3e2072cb5e3e2028ce45576e49133bd (txt: .../storage/txt/2019-mackenzie-bpreproducibility.txt)
code: https://github.com/pisa-engine/ecir19-bisection @ e56decba24ababcc9ade8d50a7b66b51e8393a0f (licence file not found on raw.githubusercontent main/master; not cloned); BP also in https://github.com/pisa-engine/pisa @ 775ad8a889b8205df4b82f69283ec2a4f06610dd (licence not checked)
read: full
read_parts: [§1–5, Algorithm 1, Tables 1–3, Figs. 1–2]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2016-bp, ottaviano-2014-pef, lemire-2018-streamvbyte]
cited_by: [mackenzie-2021-fasterbp, mackenzie-2022-bptradeoffs]
```

**Problem and contract.** A clean-room reimplementation of BP (dhulipala-2016-bp) for
inverted indexes, to check that the original gains hold and to publish code. Same contract:
a document (vertex) permutation; query results unchanged (checked on test queries, §4).

**How it works.** Algorithm 1 (p. 5) restates BP with an explicit move-gain formula. The
engineering that the original omitted (§3.1): a VarintGB-compressed forward index as input;
pointer swaps instead of moving documents; TBB fork-join over subtrees; per-partition term
degrees in a thread-local array cleared in O(1) by a generation counter (V[i] valid iff
G[i] = C); a per-term gain cache with two branch-hinted variants; SIMD log terms; parallel
sort (Intel PSTL). Leaves are sorted by document id. Only posting lists of ≥ 4,096 entries
drive the reordering; all are compressed (Table 1). 20 iterations, depth log n − 5. The
initial split is "sort by id, cut in half": the input order is the initialization (§4.3).

**Results, with their conditions.** 2× Xeon Gold 6144, 512 GiB, 32 threads, idle machine
(§4).
- Size (Table 2, bits per posting, docIDs): BP beats the best baseline by 2–15% and Random
  by up to ~50% (PEF). Against the natural (URL or crawl) order, PEF: Gov2 4.37 → 3.67
  (−16%), ClueWeb09 6.12 → 5.49 (−10%), CC-News 3.38 → 3.31 (−2%), Wikipedia 7.83 → 6.17
  (−21%). Stream VByte gains little: Gov2 11.44 → 11.30 (−1.2%), CC-News 10.92 → 10.92.
- Time (Table 3): NYT 2 min, Wikipedia 5, Gov2 28, ClueWeb09 90, CC-News 97 min. Original
  paper: Gov2 29, ClueWeb09 129 min; not comparable (Indri vs Tika postings, other servers).
- Memory (§4.2): CC-News peak 110 GiB including the graph, for a 25 GiB compressed forward
  index (4.4×); the gain cache trades memory for time.
- Iterations (Fig. 1): a better input order needs fewer iterations and less time per
  iteration; ClueWeb09 from Natural or Minhash is competitive at 10 iterations (~50 min).
  Random input is slower and ends worse.
- Initialization changes final LogGap by at most ±5%, no consistent winner (§4.3, Fig. 2).
  Depth log n − 5 confirmed; even on CC-News, BP only starts to beat the input order at
  depth ~14 and converges at 19–20 (Fig. 2).
- Left out: graph data (indexes only), kernel or query speed, determinism, thread scaling.

**Limits.** Indexes, not graphs. The Stream VByte column matters for us: a byte-aligned
codec turns most of BP's LogGap gain into nothing on indexes (Table 2: Gov2 LogGap −19%,
SVByte −1.2%). On graphs our codec 0 still gained 8–16% from BP (m1-09), because graph gaps
are larger than 1 byte far more often; the paper does not test graphs. No determinism
claim; parallel sort with equal gains can depend on the schedule (our inference).

**Takeaways for Everygraph.**
- Our codec is Stream VByte. Table 2 is a warning: byte codecs capture less of a reorder
  than bit codecs. m1-09 already saw it on graphs (codec 0 −16% against BV −29% on orkut).
  The 0124 variant (m1-16) is the cheap way to recover part of it.
- Input order as initialization (§4.3) is cheaper than random when the input is already
  ordered (Fig. 1). For m2-24: start from the input ids (m1-09 measured 11.87 against 11.91
  BV bits on lj, no quality loss) and allow fewer iterations when the input log-gap is
  already low. Cheapest test: run lab `bp.rs` on twitter-sym from input ids with 10
  iterations and compare time and bits with the 9,714 s run.
- The O(1)-clear degree array (§3.1) answers the lab's objection to rgbisect (two n-sized
  arrays per subproblem): one thread-local array plus a generation counter. Pure Rust,
  wasm-safe, bounded memory: thread count × n counters.
- Memory: plan for ~4× the compressed input in a BP rewrite (their 110/25 GiB); our budget
  accountant must refuse below a measured minimum (m2-24 scope).

**Safe claims and do-not-claim.** Safe: an independent reimplementation reproduced BP's
index gains on six collections (Table 2); BP times on a 32-thread Xeon Gold 6144 (Table 3);
initialization changes LogGap by ≤ 5% (§4.3); Stream VByte gained ≤ 2.6% from BP on these
indexes (Table 2). Do not claim: any graph result from this paper; that the O(1)-clear
array is their invention (they cite Fredriksson–Kilpeläinen for the related idea); any
determinism.

**Citation leads.** Wang and Suel PVLDB 2019 (reordering for faster intersection, swap
cycles); Ding–Attenberg–Suel WWW 2010; Silvestri ECIR 2007 (URL order); Hawking–Jones ADCS
2012; Fredriksson–Kilpeläinen SPE 2016 (array initialization).

**Decision proposed.** adopt (as engineering reference for m2-24: input-order start,
generation-counter degree arrays, memory planning); its numbers are index-only.

## mackenzie-2021-fasterbp

```yaml
title: Faster Index Reordering with Bipartite Graph Partitioning
authors: Joel Mackenzie, Matthias Petri, Alistair Moffat
year: 2021
venue: SIGIR 2021 (Proc. 44th ACM SIGIR), pp. 1910–1914 (short paper)
doi: 10.1145/3404835.3462991
record: crossref:10.1145/3404835.3462991
fulltext: author copy (local PDF; origin as recorded in /home/tux/graphlab/papers/storage/)
local: /home/tux/graphlab/papers/storage/2021-mackenzie-fasterbp.pdf sha256:ebcd9ea41cbdc12947c3ae28518de7c8f2eba2f81ad3c647c6aabc1adc8d919e (txt: .../storage/txt/2021-mackenzie-fasterbp.txt)
code: https://github.com/mpetri/faster-graph-bisection @ 4ba3bb2c3f8479b61535b34601e861feebcbfe72 (MIT, LICENSE on raw.githubusercontent; crate name `rgb`; not cloned)
read: full
read_parts: [§1–4, Figs. 1–5, Tables 1–4]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2016-bp, mackenzie-2019-bpreproducibility, boldi-2004-webgraph, ottaviano-2014-pef, pibiri-2020-invertedsurvey]
cited_by: [mackenzie-2022-bptradeoffs]
```

**Problem and contract.** Make BP faster with the same or nearly the same LogGap. Indexes
only. The preliminary version of mackenzie-2022-bptradeoffs; the TKDE paper supersedes it
and adds web graphs.

**How it works.** Three changes (§2): (1) cooling: in iteration i swap only if the bias
difference exceeds i bits, which damps swap cycles (the f_l = f_r = 1 flip-flop, Table 1);
(2) two cheaper bias estimators, Eq. 4 (assumes equal halves, log2(1+x) ≈ 1.44x, four logs)
and Eq. 5 (log2 f_r − log2 f_l, two logs, symmetric); (3) sort-free swapping: with signed
biases on a common scale, the median (Floyd–Rivest, O(N) expected) splits the documents, so
the two sorts per iteration disappear (Fig. 3). Rust, Rayon work stealing.

**Results, with their conditions.** 2× Xeon Gold 6144, 512 GiB, 32 threads, in memory.
- Baseline BP (Eq. 2), URL input, Table 3: Wikipedia LogGap 3.33 in 352 s, Gov2 1.83 in
  1,967 s, CC-News-En 1.29 in 5,674 s.
- CC-News-En: 95 → 26 min (3.7×) "with no loss of compression effectiveness" (§1).
  Wikipedia: Eq. 4 + cooling 77 s (4.6×), LogGap 3.32 (§3). BIC sizes within 1% (§3).
- Median instead of sort (Table 4, Eq. 5, no cooling): CC-News 1,829 → 1,780 s; with a
  sequential sort 1,979 s. Sorting is a small part of the time.
- "Input order does not alter the experimental outcomes" (§3), not shown in a table.
- Left out: graphs, memory, determinism, thread scaling, any query speed.

**Limits.** Short paper; graph results appear only in the TKDE extension, where the gains
are smaller (2.7× on LiveJournal with 4% worse LogGap, mackenzie-2022-bptradeoffs Table 7).
The 3.7× headline is for a dense inverted index (M/N ≈ 200), the case where cooling and Eq.
5 help most. The three estimators give quite different orders (Fig. 5), so an estimator is a
format-visible choice if the order must be reproducible.

**Takeaways for Everygraph.** m2-24 cites this paper for "about 3.7× faster". For graphs,
cite mackenzie-2022-bptradeoffs instead (see its card). Our lab `bp.rs` already has cooling.
Determinism: Floyd–Rivest with a fixed pivot rule and an id tie-break is deterministic;
with random pivots it needs a seeded generator per subproblem (our inference). Cheapest
test: Eq. 4 against Eq. 2 in `bp.rs` on orkut (282 s lab baseline), bits and time.

**Safe claims and do-not-claim.** Safe: on CC-News-En (an inverted index) BP time fell
from 95 to 26 min at the same LogGap, 32 threads (§1, Table 3). Do not claim: "3.7× faster
BP on graphs"; that sort removal is the main speed-up (Table 4: about 3–10%).

**Citation leads.** Wang and Suel PVLDB 2019 (swap cycles); Arroyuelo et al. IP&M 2018
(hybrid lists for reordered collections); CIFF (Lin et al. SIGIR 2020).

**Decision proposed.** monitor: superseded by mackenzie-2022-bptradeoffs; keep only as the
origin of the "3.7×" figure that m2-24 quotes, which should be restated.

## mackenzie-2022-bptradeoffs

```yaml
title: Tradeoff Options for Bipartite Graph Partitioning
authors: Joel Mackenzie, Matthias Petri, Alistair Moffat
year: 2022
venue: IEEE Transactions on Knowledge and Data Engineering (early access 2022, pp. 1–15 in the Crossref record)
doi: 10.1109/TKDE.2022.3208902
record: crossref:10.1109/tkde.2022.3208902
fulltext: author copy (local PDF; origin as recorded in /home/tux/graphlab/papers/storage/)
local: /home/tux/graphlab/papers/storage/2022-mackenzie-bptradeoffs.pdf sha256:7d1b3b4940cff5f7fcfa27546db0aa972d1ec9fd74012a52b0a0e7b538cdc7fa (txt: .../storage/txt/2022-mackenzie-bptradeoffs.txt)
code: https://github.com/jmmackenzie/enhanced-graph-bisection @ a1fa7b928ed2b5ffb1075f76187426b4369f6d22 (MIT, LICENSE and Cargo.toml `rgbisect`, read on raw.githubusercontent; not cloned; read earlier for lab/m1-09 `src/bp.rs`)
read: full
read_parts: [§1–6, Figs. 1–12, Tables 1–7]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2016-bp, mackenzie-2019-bpreproducibility, mackenzie-2021-fasterbp, boldi-2004-webgraph, ottaviano-2014-pef, lemire-2015-simdbp128, lemire-2018-streamvbyte, pibiri-2020-invertedsurvey]
cited_by: [benocci-2026-annindex]
```

**Problem and contract.** Faster BP for web/social graphs and inverted indexes, at about
the same LogGap. Same contract as dhulipala-2016-bp: a vertex permutation; results
unchanged.

**How it works.** All of mackenzie-2021-fasterbp (cooling C(iter) = iter, estimators Eq. 4
and Eq. 5, median split by Floyd–Rivest with a bitvector S[] of n bits marking side
changes, §4.6), plus:
- Level-synchronized iterative schedule (§5.2, Fig. 8): queues per depth; all sections of
  depth d run in parallel; a barrier before depth d+1. With d0 = 1 it "will compute exactly
  the same document reordering" as the recursive version (§5.2). It removes the inter-level
  contention of work-stealing recursion (Fig. 7) and saves more than 25% of time.
- Partial parallelism (§5.1): parallel gain computations only above depth d′; d′ ≈ 10 beat
  log2 p ≈ 5 on their machine.
- Skipping the first d0 − 1 levels (§5.5, Fig. 11): start from 2^(d0−1) sections of the
  input order. Pays when the input is already ordered (URL), not for graphs.
- log2 x memoized for x < 4,096 (footnote 5): −20% time for the Eq. 2 baseline.
- Complexity with the median split: O(L·M·log N) expected (§4.6).
- Wasted capacity in the start-up levels, Eq. 6 and Table 6: useful fraction 31.8% at
  p = 32 (lower bound, model with M = 10^8).

**Results, with their conditions.** Rust 1.49, Rayon, 2× Xeon Gold 6144, 512 GiB, 32
threads, in memory. Datasets normalized differently from the KDD paper (§3.2): "numeric
values should not be compared across the two papers".
- LogGap tracks compressed size for four codecs (Fig. 3): Pearson r = 0.951 (BIC), 0.940
  (PEF), 0.937 (SIMD-BP128), 0.910 (Stream VByte), over seven datasets and four orders.
  BV also "highly correlated" (§3.3, no number).
- LiveJournal (SNAP soc-LiveJournal1, N = 4.31 M, M = 69.0 M, Table 1), LogGap and seconds
  (Table 3): Random 15.68, Length (degree) order 13.02; BP Eq. 2 7.51 in 565 s; + cooling 7.65
  in 510 s; Eq. 4 7.82 / 491 s; Eq. 5 + cooling 8.46 / 407 s. Google: Eq. 2 4.01 in 24 s.
- Final configuration (level-synchronized, Eq. 5, cooling, median) against the Eq. 2
  baseline (Table 7): LiveJournal 104.0% LogGap in 37.7% of the time (2.7×); Google
  100.9%, 5.9×; Facebook 102.2%, 8.9×; CC-News-En 100.6%, 4.2×.
- Recommended (§4.4): for web graphs Eq. 2 + cooling; for indexes Eq. 5 + cooling.
- Where the time goes (Fig. 12): on LiveJournal and Google most time is in the deep levels;
  on CC-News-En and Facebook the first levels are slowest.
- Thread scaling (Fig. 9): doubling 16 → 32 threads gives 1.0–1.3×.
- The opposite trade (§5.7): no frequency cutoff and min size 8 instead of 16 improve
  compression up to 5% for 8–12× the time (indexes).
- Left out: memory, determinism across thread counts, graph kernels, cold start, any graph
  larger than LiveJournal (no Twitter).

**Limits.** The authors': graph savings are smaller than index savings, and level skipping
does not help graphs (Fig. 11 left). Ours: the input order of the graph runs is "Length"
(degree order), not the natural order, so Table 3 says nothing about gain against an
input order. LiveJournal is the hardest case: the cheapest settings cost 4–13% LogGap
(8.46 against 7.51). No memory number is given; the bitvector S[] and the per-term
frequency arrays scale with n. The level-synchronized claim of an identical order is about
the schedule, not about thread counts; with the median split and equal biases, ties need
a fixed rule (our inference).

**Takeaways for Everygraph.**
- m2-24 quotes "about 3.7× less" for twitter-sym. For graphs the right figure is 2.7× on
  LiveJournal at +4% LogGap, or ~1.1× at +1.9% with Eq. 2 + cooling (565 → 510 s, Table 3).
  Labelled arithmetic: 9,714 s (our lab twitter-sym BP) / 2.7 ≈ 3,600 s ≈ 1 h, only if
  twitter-sym behaves like LiveJournal, which is unknown (our lab saw top levels dominate on
  twitter-sym, 6,700 of 9,714 s, the opposite of their Fig. 12 for LiveJournal). Restate
  m2-24's estimate as "1 h or more, unmeasured".
- Level-synchronized schedule: fits D14 determinism (a fixed function of depth, section and
  seed) and our budget (one level's working set at a time). Barrier per level costs little
  (> 25% faster than recursion, §5.2). Pure Rust (Rayon) like ours; wasm32 single-threaded
  runs the same loop.
- Thread scaling flattens at 16–32 threads (Fig. 9, Table 6): BP is not a "more cores"
  problem; budget it by levels and iterations (m2-24 scope already says depth × iterations
  × m).
- Cheapest falsifiable test: in lab `bp.rs`, add Eq. 4/Eq. 5 and the log2 table; run orkut
  (282 s baseline, −16.4% bits) and report time and bits; accept if ≥ 2× faster at ≤ 1%
  worse bits.
- Licence: MIT; we read, we do not copy (m1-09 did the same).

**Safe claims and do-not-claim.** Safe: on SNAP LiveJournal the authors' fastest BP took
37.7% of the baseline time with 4% worse LogGap, 32 threads (Table 7); LogGap correlates
0.91 with Stream VByte size over their seven datasets (Fig. 3); 16 → 32 threads gave
1.0–1.3× (§5.4). Do not claim: 3.7× on graphs; any memory figure; determinism across
thread counts; gains against natural graph orders (their graph baseline is degree order).

**Citation leads.** Wang and Suel PVLDB 2019; Anh and Moffat DCC 2010 (local modelling for
WebGraph); Pibiri–Venturini clustered Elias–Fano (TOIS 2017); Mackenzie–Petri–Moffat anytime
ranking (TOIS 2022). Benocci et al. 2026 (benocci-2026-annindex) uses this code (EGB) for ANN
graph indexes: a recent graph user.

**Decision proposed.** adopt for m2-24's implementation plan (level-synchronized schedule,
cooling, memoized log2, estimator choice measured on our graphs); experiment for Eq. 4/5.

## mehrotra-2024-graphbenchsok

```yaml
title: "SoK: The Faults in our Graph Benchmarks"
authors: Puneet Mehrotra, Vaastav Anand, Daniel Margo, Milad Rezaei Hajidehi, Margo Seltzer
year: 2024
venue: arXiv preprint (cs.DB), v1 2024-03-31
arxiv: 2404.00766
record: openalex:W4393905636; arxiv:2404.00766; s2:d178c42b4b4f1aec8a2e3a229ddcc64581fce1ba (no published version found)
fulltext: https://arxiv.org/pdf/2404.00766
local: /home/tux/graphlab/papers/r5-storage/2024-mehrotra-graphbenchsok.pdf sha256:f0934b56aa26181ce85b64884fc6b5796113831e0c2459552209f3123df72ad2
read: partial
read_parts: [abstract, §3.1 (vertex orderings, Figs. 6–7 captions), §3.1.2 with Table 4, §3.2.1 start, recommendations (§ "Vertex Orderings")]
retrieved: 2026-11-30
area: r5-storage
cites: [balaji-2018-reordering, boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** How dataset properties, including the vertex order, distort graph
system benchmarks. Snowball from Balaji 2018 (cites it as [56]).

**How it works.** Same graph in three orders: default (as shipped), ascending degree,
descending degree. PageRank and CC on Galois, Gemini, GraphChi, Ligra; total user time
across threads; warm cache; 25 runs per case (§3.1.1).

**Results, with their conditions.** Degree order is ~40% faster than the default order for
PageRank on Twitter-2010; the best order differs across systems for citPatents and
soc-LiveJournal (§3.1.1, Fig. 6). Triangle counts change with the vertex order on Ligra for
directed graphs, because its "trust triangle" rule compares ids (§3.1.2, Table 4:
soc-LiveJournal ground truth 946,400,853 trust triangles; Ligra 187,551,052). Advice: report
the order; test default, degree and reverse degree.

**Limits.** Machine and thread counts not read; degree orders only; no reorder cost; no
compression.

**Takeaways for Everygraph.** (1) A metamorphic test: every kernel's answer, relabelled, must
be the same under a random permutation of ids; m1-09 already checks BFS, WCC and PageRank
this way, and triangles should be added (`m3-16-metamorphic-oracle`). (2) Benchmarks should
state the stored order and include the input order and one degree order. Cost: tests only;
no product risk.

**Safe claims and do-not-claim.** Citable, with conditions (warm cache, 25
runs): degree order made PageRank on Twitter-2010 about 40% faster than the default order,
and the best order differs between systems (§3.1.1, Fig. 6); Ligra's trust-triangle count
on soc-LiveJournal changes with the order, 187,551,052 against 946,400,853 (Table 4). Do not
claim: machine or thread details (not read), or any reordering cost.

**Citation leads.** Anand et al., "Smooth Kronecker", GRADES-NDA
2020 (10.1145/3398682.3399161), same group, synthetic-graph benchmarks. No published version
of the SoK found.

**Decision proposed.** adopt (as a test and reporting rule for m3-16 and the bench specs).

## muehlbauer-2013-instantloading

```yaml
title: "Instant Loading for Main Memory Databases"
authors: Tobias Mühlbauer, Wolf Rödiger, Robert Seilbeck, Angelika Reiser, Alfons Kemper, Thomas Neumann
year: 2013
venue: PVLDB 6(14), pp. 1702–1713
doi: 10.14778/2556549.2556555
record: crossref:10.14778/2556549.2556555
fulltext: https://www.vldb.org/pvldb/vol6/p1702-muehlbauer.pdf
local: /home/tux/graphlab/papers/ingest-query/2013-muehlbauer-instantloading.pdf sha256:a6afe57301174545961f8af38110c682aaa59a8c19e362d0a24792beec160a8c
code: none public (HyPer)
read: full
read_parts: [§1–7, Table 1–2, Figs. 1–14]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [langdale-2019-simdjson, ge-2019-speculativecsv, stehle-2020-parparaw, ellmann-2026-csveee]
```

**Problem and contract.** Bulk-load CSV into the HyPer main-memory database at "wire speed":
parse, deserialise and validate typed fields, insert into row or column storage, and build
primary indexes, all task-parallel (§3). Schema given; single-byte special characters (plus
`\r\n`). On error an exception is raised; in offline mode the database may stay partly loaded
(§4). No line numbers are mentioned.

**How it works.** Input is cut into fixed-size chunks; tasks (Intel TBB) parse and deserialise
their chunk into partition buffers that already have the target layout, and build per-buffer
indexes; buffers are then merged into partitions (insert, copy or chunk-reference merge) and
indexes are merged (hash table with chaining, ART) (§3.1–3.6). Chunk borders: in "fast mode" a
task starts at the first unescaped record delimiter and reads past its end ("widows and
orphans"); this is wrong if record delimiters may appear unescaped inside quotes. "Safe mode"
splits by one sequential scan that tracks quotes (§3.3). Parsing uses SSE 4.2 `pcmpistri`
EQUAL ANY to find the next special character 16 bytes at a time, or 64 bytes as four masks;
integer deserialisation validates digits with `pcmpestri` RANGES for fields longer than 3 bytes
and falls back to scalar code below (§3.4). Best chunk size: 0.25–1.0 × L3 / hardware threads
(256 KB–1 MB on their CPU) (§3.3, Fig. 13).

**Results, with their conditions.** Intel i7-3770 (Ivy Bridge), 4 cores / 8 threads, 3.4 GHz,
8 MB L3, 32 GB DDR3-1600; source is ramfs (in memory) to emulate a fast network; file-system
caches flushed before each run (§5).
- Parse + deserialise only, TPC-H SF10 (~10 GB) into heap buffers: > 1.6 GB/s at 8 threads with
  SSE versus ~1.0 GB/s without SSE (Fig. 9). Branch misses 194 → 89 per kB.
- End to end, TPC-H SF10 into an unpartitioned column store with copy merge: 6.9 s (Fig. 12),
  about 1.45 GB/s (our arithmetic). Saturates an HDD (160 MB/s) and an SSD (500 MB/s) with
  `madvise` prefetch; reaches ~10% of in-memory wire speed (Fig. 11).
- Safe mode is 10% slower than fast mode at 8 threads (§3.3).
- perf of lineitem load: 37% of cycles find delimiters, 11.2% numerics, 9.1% dates, 6.5%
  integers (§5.5).
- Linear scale-up SF10 → SF100 on an 8-core Xeon X7560 (Table 2).
What is counted: Fig. 9 is parse + typed deserialisation; Fig. 12 adds storage and indexes.
Determinism: not discussed. Buffers are reused per thread and merged by chunk reference, so row
order in storage can depend on scheduling (our inference, not stated).

**Limits.** Fast mode is incorrect for quoted record delimiters; ParPaRaw reports that the
authors' code "could not handle the yelp dataset due to its incomplete handling of quoted strings
in parallel loads" (stehle-2020-parparaw §5.2). SSE 4.2 string instructions are slow on later
CPUs and absent on ARM and wasm. 2013 hardware. Overflow handling of integer fields is not
described.

**Takeaways for Everygraph.**
1. Our reader already follows the "fast mode" design and makes it correct by contract: records
   cannot span lines (crates/everygraph-ingest/src/text/mod.rs:31-37). Keep that contract.
2. Chunk size rule (0.25–1 × L3 per thread) gives 0.5–2 MiB on the 7950X (64 MB L3 in two
   32 MB CCDs, 32 threads; our arithmetic, a 2013 rule of thumb) versus our 4 MiB. Cheapest test: interleaved A/B of 1, 2,
   4 MiB chunks at 16 threads on orkut text (exploratory).
3. The cycle split (37% delimiter search vs ~25% typed conversion) supports doing the delimiter
   scan with SIMD before tuning numbers; for edge lists, with two integer fields per short line,
   the ratio is unmeasured. Measure our split with `perf` before choosing.
4. Do not copy `pcmpistri`; use byte-compare masks (portable to NEON and wasm simd128).

**Safe claims and do-not-claim.** Safe: "Instant Loading parsed and deserialised TPC-H CSV at
over 1.6 GB/s on a 4-core i7-3770 with 8 threads from ramfs (Fig. 9)". Do not claim it handles
quoted newlines in parallel, or that 1.6 GB/s includes storage and indexing.

**Citation leads.** Dziedzic et al. 2016 data-loading analysis (medium). Leis et al., ART (ICDE
2013; low). Alagiannis et al., NoDB (low). Kemper & Neumann, HyPer (low).

**Decision proposed.** monitor — historical baseline; its fast-mode boundary rule is what we
already use under a line-only contract.

## nimble-2026

```yaml
title: "Nimble: columnar file format by Meta (code card)"
authors: Meta / facebookincubator contributors
year: 2026
venue: software
doi: none
record: none (software; no scholarly record; repository metadata)
fulltext: https://github.com/facebookincubator/nimble
local: /home/tux/graphlab/scratch/competitors/nimble
code: https://github.com/facebookincubator/nimble @ acead744054eb006da753390ba80d3b6a29212ce, 2026-08-07 (Apache-2.0)
read: code
read_parts: [README.md, dwio/nimble/docs/Encodings.md (first 60 lines), dwio/nimble/tablet/Constants.h:20-40, tablet/Postscript.h:25-75, tablet/TabletWriter.cpp:255-280 and 715-735, tablet/TabletReader.cpp:736-761, tablet/Footer.fbs:26-80, encodings/ directory listing]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [afroozeh-2025-fastlanesfile]
```

**Problem and contract.** A columnar format for very wide tables (thousands of columns or
streams, ML feature data), meant to replace ORC/Parquet inside Meta's Velox stack. The
README says it gives no stability or versioning guarantee yet, and discourages other
implementations of its spec ("a product, not a specification").

**How it works.** A file (a "tablet") holds stripes; each stripe holds streams; stream
offsets and sizes live in FlatBuffer stripe groups in the footer (Footer.fbs:26-80), with
named optional metadata sections (`columnar.schema`, `columnar.stats`, `columnar.indexes`,
Constants.h:34-39). The last 20 bytes are a postscript: footer size, compression type,
checksum type, an 8-byte checksum, major and minor version, magic `0xA1FA`
(Postscript.h:25-30). Streams are encoded per block with cascaded encodings (Trivial,
Constant, MainlyConstant, RLE, Dictionary, FixedBitWidth, Varint, Delta, FOR, PFOR, ALP,
FSST, Huffman, Sentinel, Nullable, SparseBool, Prefix; Encodings.md, encodings/) chosen
by pluggable selection policies; Zstd can be applied at each level.

**Results, with their conditions.** None read (no benchmark in the files read).

**Limits.** Integrity is one checksum over the whole file (XXH3-64 by default,
TabletWriter.h:71): the writer feeds every byte it writes into one running checksum
(TabletWriter.cpp:715-735); the reader's `calculateChecksum` re-reads the whole file in
chunks to check it (TabletReader.cpp:736-761). So a reader of one stream cannot check that
stream, and a 64-bit non-cryptographic hash detects accidental damage only. No update
protocol: written once. C++ with folly and Velox dependencies; no wasm path.

**Takeaways for Everygraph.**
- (a) Container: Nimble is the counter-example for per-section hashes. A whole-file
  checksum makes verification all-or-nothing and needs the whole file read; `.eg`'s
  BLAKE3 per section lets `verify` check the sections a reader uses and lets a range
  reader check one section (`eg-container.md` § 4; m2-14). Keep the `.eg` design.
- (b) Property columns: its encoding list overlaps BtrBlocks and FastLanes; nothing new
  for `.eg` beyond those cards.
- (c) Static base plus segments: says nothing.

**Safe claims and do-not-claim.** Safe: "Nimble checks integrity with one XXH3-64 checksum
over the whole file (TabletWriter.cpp:715-735, TabletReader.cpp:736-761)". Do not claim:
any performance property; a stable format (the README disclaims one).

**Citation leads.** The Nimble talk linked from the README (not watched); Bullion (CIDR
2024, Meta-adjacent wide-table format); Velox (PVLDB 2022).

**Decision proposed.** reject as a model for `.eg` integrity; monitor otherwise.

## oconnor-2021-blake3

```yaml
title: "BLAKE3: one function, fast everywhere"
authors: Jack O'Connor, Jean-Philippe Aumasson, Samuel Neves, Zooko Wilcox-O'Hearn
year: 2021 (spec version 20211102173700)
venue: specification, BLAKE3-team/BLAKE3-specs
doi: none
record: none (no Crossref/arXiv record; Semantic Scholar search returned 429, pending). Bibliographic data from the PDF title page.
fulltext: https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf @ ac784c9f22a48327782f042ec2f4d8126b3b1744
local: /home/tux/graphlab/papers/r5-storage/2021-oconnor-blake3.pdf sha256:ce179e62f29a6e43ec1ac2fe62b5e063a18632cf936c430d1373bfa0b81fb349
code: https://github.com/BLAKE3-team/BLAKE3 @ 282d06646f0f47d90091e3413d0be2ba5bee3b1e (CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception), crate version 1.8.8
read: partial
read_parts: [§§1, 2.1-2.6, 3 (text, Figs. 3-4), 5.1-5.4, 6.4, 6.5, 7.1, 7.5, 7.6; code: Cargo.toml features, build.rs 281-380, src/hazmat.rs 1-80, 180-220, 286-380]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [bao-2025]
```

**Problem and contract.** A cryptographic hash (128-bit security, 256-bit default output,
extendable output) built as a binary Merkle tree over 1 KiB chunks (§2.1). The output is a
pure function of the input bytes and mode; there are no variants (§1).

**How it works.** Chunks of 1,024 bytes are leaves; left subtrees are complete and hold a
power-of-two number of chunks >= the right sibling (§2.1). Each chunk is compressed with
its chunk index as counter (§2.4, §7.5), so equal chunks at different positions get
different chaining values (CVs). Parent node = one compression of the two child CVs
(§2.5). Flags separate chunks, parents and root (Table 3, §7.7). An incremental hasher
keeps a stack of at most 54 CVs, 1,728 bytes (§5.4). Multi-threading splits the input
recursively at the largest power-of-two chunk count (§5.2).
Verified streaming (§6.4): to verify one chunk, fetch the parent nodes on its path from
the root (64 bytes each) and check each CV against the parent above. Parents in pre-order
next to the chunks cost "two CVs per chunk, or 6.25%". A reader that seeks must first
verify the final chunk to trust the length. Incremental update (§6.5): rewriting bytes in
place re-hashes only the changed chunks and their ancestors; insertions shift everything.

**Results, with their conditions.** Single thread, AWS c5.metal (Cascade Lake-SP,
AVX-512): peak 4x BLAKE2b, 8x SHA-512, 12x SHA-256 (abstract, Fig. 3); throughput is stable
from 16 KiB of input (§3). 1 KiB chunks reach at least 90% of the peak of a 64 KiB chunk
size (§7.1). Multi-threaded scaling on 48 cores in Fig. 4. These are the authors' numbers
with their assembly kernels, not the pure-Rust build.

**Limits.** Ours, from the code: on x86_64 the default build uses assembly and a C
compiler for SSE4.1/AVX2/AVX-512; on aarch64 NEON is C intrinsics (build.rs 335-370). The
`pure` feature, which Everygraph already sets (`crates/everygraph-format/Cargo.toml:17`,
`crates/everygraph-determinism/Cargo.toml:16`), keeps Rust intrinsics for SSE2/SSE4.1/AVX2,
drops AVX-512, and on aarch64 drops NEON entirely (portable code only). wasm32 SIMD is
pure Rust (`wasm32_simd` feature, build.rs 296-301). The `hazmat` module (subtree CVs,
`set_input_offset`, `merge_subtrees_*`) is marked hazardous and needs careful testing
against `blake3::hash` (hazmat.rs 1-30).

**Takeaways for Everygraph.**
(a) Container. The `.eg` section hash is "BLAKE3 of the section's length bytes"
(`docs/spec/eg-container.md` § 4). That value already is the root of a BLAKE3 tree over the
section. So the section can be verified piecewise, without any change to header, TOC or
existing hashes: store the CVs of the tree down to some granularity G as an extra derived
section (an "outboard"), and a reader of one range fetches the range plus the
log2(section/G) parent nodes on its path. Today a section is checked only when it is used
for something that must be right, never on open (`eg-container.md` § 7), so point queries,
the block cache (m2-23) and HTTP range reads (m9-01) consume unverified bytes. Size of the
outboard, by arithmetic: about 64 bytes per leaf of size G, so 6.25% at 1 KiB (Bao's
default), 1.56% at 4 KiB, 0.39% at 16 KiB, 0.1% at 64 KiB. Sections start on 4 KiB
boundaries, and subtrees of 2^k KiB start at multiples of 2^k KiB from the section start,
so G = 4 KiB or 64 KiB leaves line up with the file's pages and with the block cache's
4 KiB-aligned spans. The outboard bytes are a deterministic function of the section and
G. Building it costs no second pass if done while the section is hashed (`hazmat`
`finalize_non_root` per subtree, then merges). (b) Columns: says nothing. (c) Segments:
§6.5 says nothing new for append-only runs; each new section gets its own tree.
Where: an ADR amendment to 0007 or a new issue next to m9-01 ("verified range reads");
`docs/spec/eg-container.md` § 5 would need a kind for "hash tree of section X".
Risks: hazmat misuse (wrong offsets give garbage CVs); the 2 GiB allocation rule is not at
risk (CVs are tiny). Alternatives: a plain per-4 KiB-page hash list (simpler, 32 B per page
= 0.78%, but a second hash per page and not tied to the section hash); CRC per page (no
authenticity). Cheapest falsifiable test: build CVs at G = 4, 16, 64 KiB for every section
of the lj `.eg` with `hazmat`, check that merging them reproduces each TOC hash, and
measure bytes added and hashing time against plain `blake3::hash` (interleaved A/B).

**Safe claims and do-not-claim.** Safe: "BLAKE3 is a binary tree hash over 1 KiB chunks;
any chunk can be verified against the root with the parent nodes on its path, at a
6.25% space cost for a full tree at 1 KiB (O'Connor et al., spec §6.4)". Do not claim the
spec's speed numbers for the `pure` build or for wasm; they were measured with assembly on
AVX-512. Do not claim the spec defines coarser outboards; that is Bao/`hazmat` usage built
on §2.1.

**Citation leads.** Bao (bao-2025); the `bao-tree` crate used by iroh (chunk groups;
not read); KangarooTwelve (contrast, infinite fanout, §7.6); Tree Hash Exchange format and
BitTorrent BEP 30 (§6.4); Sufficient conditions for sound tree hashing (Bertoni et al.,
ePrint 2009/210).

**Decision proposed.** experiment: a verified-range-read outboard built on the existing
section hashes (see takeaways). Keep `pure`; note that aarch64 then hashes without SIMD.

## ottaviano-2014-pef

```yaml
title: Partitioned Elias-Fano Indexes
authors: Giuseppe Ottaviano, Rossano Venturini
year: 2014
venue: SIGIR 2014, pp. 273–282
doi: 10.1145/2600428.2609615
record: crossref:10.1145/2600428.2609615
fulltext: author copy (local)
local: /home/tux/graphlab/papers/storage/2014-ottaviano-pef.pdf sha256:b4a0f68c65a36e678397029f08a2b4e6ece3f3a85b25ecc038173b4b817d1c8f
code: http://github.com/ot/partitioned_elias_fano/tree/sigir14 (not cloned)
read: partial
read_parts: [abstract, §1, §2 background, §3 Elias–Fano and the motivation for partitioning, §4 two-level structure, dense chunks, cost model F, approximation algorithm (statements, not proofs), §5 setup, Tables 2–6, Fig. 1 text]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2015-simdbp128]
cited_by: [pibiri-2020-invertedsurvey]
```

**Problem and contract.** Elias–Fano (EF) costs ≈2 + log(u/m) bits per element whatever the
local clustering. Split each sorted list into chunks, code each chunk in its own universe,
and keep Access/NextGEQ fast (§3).

**How it works.** Two levels: chunk endpoints and sizes in EF; each chunk coded in the cheapest
of EF, a bitmap (dense chunk), or nothing (chunk = full range) (§4). Fixed cost per chunk
F ≤ 2 log u + log m bits (endpoint, size, pointer). Partition: uniform (b = 128 best on Gov2,
Fig. 1) or optimal by shortest path on a sparsified DAG, linear time, within (1+ε) of optimal;
real overhead ≤ 1.5 % at ε₂ = 0.3 (§4.2, §5).

**Results, with their conditions.** 24-core Xeon E5-2697 Ivy Bridge 2.7 GHz, one thread per
query, C++11 gcc 4.9 without SIMD, memory-mapped and warm (§5). Gov2 and ClueWeb09, URL order.
- Space (Table 2), docIds bits/int: EF single 7.53/7.46, EF uniform 4.63/6.58, EF-optimal
  4.10/5.85, Interpolative 4.03/5.33, OptPFD 4.72/6.42, varint-G8IU 10.60/10.99.
- OR queries: block codecs 7–17 % faster than EF-optimal (Table 3). AND: EF-optimal 14–26 %
  faster than OptPFD, 34–40 % on selective queries (Table 4).
Counted: whole index incl. skip structures. Left out: single-list latency, short lists
separately (last block of block codecs is VByte), multithreaded throughput.

**Limits.** The authors: construction cost of the optimal partition. Ours: for a 17–76 entry
list, F (≈2 log u bits per chunk) makes partitioning useless; PEF reduces to plain EF in the
list's own range. Gains come from clustered long lists.

**Takeaways for Everygraph.**
- Index offsets (m2-03): Everygraph's byte-offset and entry-offset sequences already cost
  0.11–0.41 bits/edge; PEF could shrink them but the upside is below 0.3 bits/edge. No change.
- Compact tier (m1-16): "EF per list" is a census row; for short lists it is plain EF. PEF
  matters only for hub lists after reordering. Cheapest test: in the census hub-block count,
  add a PEF size (uniform b = 128) next to bit packing.
- Hub handling (m1-17): NextGEQ on PEF hubs would let intersections skip inside a hub list.
  The chunk-start skip of Ligra+/GBBS is the cheaper first step.
- Pure Rust: sux-rs (used by webgraph-rs) already implements EF in Rust; no PEF there (not
  checked in depth).

**Safe claims and do-not-claim.** Safe: "partitioned EF shrinks EF by 11–65 % on Gov2 and
ClueWeb09 docIds and keeps AND queries 14–26 % faster than OptPFD (Ottaviano–Venturini 2014,
Tables 2, 4)". Do not claim: gains on short lists or on graph adjacency.

**Citation leads.** Vigna quasi-succinct indices (WSDM 2013); Clustered Elias–Fano (Pibiri–
Venturini TOIS 2017, 10.1145/3052773); ds2i/pisa code.

**Decision proposed.** monitor (hub lists only; PEF size row in the census).

## pace-2025-lance

```yaml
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
```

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

## pandey-2021-terrace

```yaml
title: "Terrace: A Hierarchical Graph Container for Skewed Dynamic Graphs"
authors: Prashant Pandey, Brian Wheatman, Helen Xu, Aydin Buluc
year: 2021
venue: SIGMOD 2021, 1372–1385
doi: 10.1145/3448016.3457313
record: crossref:10.1145/3448016.3457313
fulltext: local copy (author-distributed PDF already in the library)
local: /home/tux/graphlab/papers/storage/2021-pandey-terrace.pdf sha256:c2a16d3f263a098627fa6e36fac99fc6e55cbad4e5b17322ebb76722efb372b0
code: none read
read: full
read_parts: [§1–8, Tables 1–11, Figs. 2–12; references skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2019-aspen, shun-2015-ligraplus, zhang-2017-cagra]
cited_by: [wheatman-2024-byo]
```

**Problem and contract.** An in-memory, uncompressed, updatable graph container that keeps
CSR-like scan speed on skewed graphs. Directed, optionally weighted; batch inserts and
deletes run in phases separate from queries (locks per vertex and in the PMA; §5, §6).

**How it works.** Three levels chosen by degree (§3–4, Fig. 5): (1) a vertex block of one
cache line holding degree, a B-tree pointer and up to S = 13 neighbours in place (S = 14
with weights, two lines); (2) one shared Packed Memory Array (PMA) for vertices with
degree ≤ S + L = 1024, so a list fits in a few 4 KB pages; (3) one B-tree per higher-degree
vertex. Neighbours stay globally sorted across levels. Batch update: sort the batch, merge
per vertex, move a vertex between PMA and B-tree when it crosses the cutoff (§5). PMA lower
density bounds 0.125–0.25, upper 0.75 to (log N − 1)/log N; it uses about twice a packed
array (§6.3, §8).

**Results, with their conditions.** 48 cores of a Xeon 8275CL on one socket (24 cores,
48 threads), 189 GB, Cilk/Tapir clang 9 for Terrace, g++ 7.5 for Ligra and Aspen; all
graphs symmetrized and **randomly relabelled** (§6, Datasets).
- Kernels (Table 7, 48 threads): BFS Terrace 1.2× faster than Ligra on average; PR 1.3×
  faster; CC 1.2× faster; BC 0.8–1.1×. Against Aspen 1.6–3×. SSSP 1.6–1.9× slower than
  Ligra (Table 8); TC up to 2.2× slower except rMAT (Table 9).
- Memory (Table 10): Terrace 1.43 GB on LJ, Ligra 0.34, Aspen 1.18; Twitter 43.78 vs
  9.87 vs 20.85 GB. So Terrace is about 4.2–4.4× uncompressed CSR (Ligra) and up to 2.1×
  Aspen.
- Updates (Table 6): up to 48 M inserts/s; faster than Aspen to 1 M-edge batches on LJ,
  slower at 10 M; deletes slower than Aspen above 1000 edges.
What was counted: kernel time, warm. Left out: compressed baselines (Ligra+ "was slower",
§1, not shown), build time, and a fixed framework: Terrace and Ligra differ in compiler,
runtime and Terrace's VertexSubset "all vertices" flag (§5). BYO later re-ran Terrace in one
framework and found it 1.20× *slower* than CSR on average (BYO Table 5), not faster.

**Limits.** Authors: no compression; batch deletes not optimized; B-tree level weak on
Twitter (52% of edges there, Table 11). Ours: the "faster than Ligra" claim does not
survive a fixed framework (BYO); random relabelling helps no format but removes the locality
a static order would give CSR.

**Takeaways for Everygraph.**
- (c) The cost of in-place updatability is space: about 4× the bytes of uncompressed CSR
  (Table 10). Under a hard memory budget this rules out PMA-style gapped in-place stores
  for the base. Segments that are immutable and dense do not pay this.
- The skew split (small lists inline, large lists separate) is a layout idea for a mutable
  in-memory delta, not for `.eg`.
- (a) says nothing about files. (b) weights: storing them in the PMA level is costly
  (SSSP 1.6–1.9× slower, §6.2); says nothing about columns. Determinism: says nothing;
  PMA layout depends on insertion history.

**Safe claims and do-not-claim.** Safe: "Terrace, an uncompressed updatable container,
uses about 4× the memory of a CSR (Ligra) on LJ and Twitter (Table 10)." Do not claim
Terrace is faster than static CSR; that result depends on its framework and did not hold
in BYO.

**Citation leads.** PCSR/PPCSR (Wheatman and Xu 2018, 2021); SSTGraph (2021); BYO (2024)
for the controlled re-run.

**Decision proposed.** reject as a store design; keep Table 10 as the space price of
in-place updatability.

## parquet-2026-format

```yaml
title: Apache Parquet format — encodings, pages and the page index
authors: Apache Parquet project
year: 2026
venue: specification (github.com/apache/parquet-format)
record: none (specification)
fulltext: https://github.com/apache/parquet-format/blob/master/Encodings.md
local: none (read through the GitHub API at commit 24102ed5c56e51b610a4897e5f79e76e43732d1d, 2026-08-19)
read: secondary
read_parts: [Encodings.md table of encodings and § Delta Encoding (DELTA_BINARY_PACKED); earlier docs read in sota-ingest-query.md § 2.4 (page index, Zeng et al.)]
retrieved: 2026-12-01
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A columnar file format for tables. A column chunk is a sequence
of pages; each page is encoded (PLAIN, RLE_DICTIONARY, DELTA_BINARY_PACKED, …) and then
optionally compressed (Snappy, gzip, LZ4_RAW, zstd, Brotli). The optional page index
(column and offset index) lets a reader skip pages by row range and statistics.

**How it works (for a CSR `target` column).** DELTA_BINARY_PACKED stores, per block of 128
values, a minimum delta (zigzag ULEB128) and four miniblocks of 32 values, each bit-packed
with its own width (Encodings.md, "Delta Encoding"). The deltas run across the whole
column, so in a CSR column the first neighbour of each list is a negative or large delta
that sets the width of its miniblock. PLAIN stores fixed-width little-endian values.

**Results, with their conditions.** Our size count of the target column, lab CSRs, input
order (`/home/tux/graphlab/scratch/r5-storage-work/`; sizes, load-independent):

| bits per entry | lj | web-google | roadnet-ca |
|---|---|---|---|
| DELTA_BINARY_PACKED, target only | 21.62 | 20.49 | 16.06 |
| PLAIN `u64`, zstd level 1 per 1 MiB page (icebug-disk's form) | 19.09 | 25.64 | 13.70 |
| PLAIN `u64`, zstd level 3 per page | 19.18 | 23.84 | 14.40 |
| codec 0, data part only (spec § 7, earlier count) | 17.22 | 20.72 | 12.89 |
| codec 0, index included | 17.99 | 21.92 | 15.57 |

The zstd rows exclude the `indptr` file; the DELTA row excludes the 0.3–0.9 bits of
offsets. So on these three graphs a Parquet CSR is 0–25% larger than codec 0's data, and
smaller than codec 0 with its index on roadnet-ca only (whose per-node index is large,
2.68 bits per entry).

**Limits.** Random access below a page needs the page decoded from its start (and
decompressed). The `parquet` crate is pure Rust, but its zstd and some other codecs bind C
libraries unless pure-Rust alternatives are selected (not checked in detail here).

**Takeaways for Everygraph.**
- The size argument for keeping a graph in Parquet, against `.eg`, does not hold on these
  graphs. The argument is interoperability.
- Parquet is an import and export format (#33, m6-05). Reading a Parquet CSR (icebug-disk,
  GraphAr) is a decode at page granularity followed by our encoder; no id mapping or sort
  is needed when the file is already a sorted dense CSR, which makes it the cheapest
  ingest path we have after `.eg` itself.
- Test: decode-only throughput of a Parquet `u64` CSR column (zstd) with the pure-Rust
  `parquet` crate, one and 16 threads, against Stream VByte decode of the same lists.

**Safe claims and do-not-claim.** Citable: DELTA_BINARY_PACKED uses blocks of 128
values with four bit-packed miniblocks of 32 (Encodings.md). Our size count (input order,
lab CSRs) gives 21.62, 20.49 and 16.06 bits per entry for lj, web-google and roadnet-ca,
against codec 0 with index at 17.99, 21.92 and 15.57. Do not claim: page-index or decode
speeds (not measured), or that the size result holds beyond these three graphs.

**Citation leads.** "An empirical evaluation of columnar storage
formats" (PVLDB 2024), BtrBlocks, FastLanes (queue, bundle I).

**Decision proposed.** adopt as import/export only (already the plan); reject as an
execution format.

## perez-2015-ringo

```yaml
title: "Ringo: Interactive Graph Analytics on Big-Memory Machines"
authors: Yonathan Perez, Rok Sosič, Arijit Banerjee, Rohan Puttagunta, Martin Raison, Pararth Shah, Jure Leskovec
year: 2015
venue: Proceedings of the 2015 ACM SIGMOD International Conference on Management of Data (demo), pp. 1105–1110
doi: 10.1145/2723372.2735369
record: crossref:10.1145/2723372.2735369
fulltext: http://cs.stanford.edu/people/jure/pubs/ringo-sigmod15.pdf (author copy)
local: /home/tux/graphlab/papers/ingest-query/2015-perez-ringo.pdf sha256:4a3e5d98b11fffbada8a6f119d234d762b19ac72f0b2ded7bc7fb58337b4a8b6
code: https://github.com/snap-stanford/snap @ 6924a035aabd1ce0a547b94e995e142f29eb5040 (BSD-3-Clause; commit of 2023-02-27, not the 2015 code)
read: full
read_parts: [§1–5, Tables 1–6, snap-core/conv.h:192–523 (ToGraphMP), snap-core/table.cpp:5297–5410 (key-value quicksort), glib-core/ds.h:987–1000 (CopyUniqueFrom)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** An in-memory Python + C++ (SNAP, OpenMP) system that builds
graphs from relational tables and runs SNAP's algorithms (§1–2). A directed graph is a
hash table of nodes; each node has a sorted in-vector and out-vector (§2.2, §2.4). Node ids
are the table values (int, or string-pool ids); there is no renumbering into 0..n−1. All
data in RAM; no persistence of the graph in the measured path; no memory budget.

**How it works.** Table → graph is "sort-first" (§2.4; `ToGraphMP`, conv.h:192):
copy source and destination columns twice (4 arrays, l. 203–243), sort (src, dst) and
(dst, src) pairs with a parallel quicksort on the full pair (table.cpp:5297–5410, OpenMP
tasks above 500 K elements), cut the sorted arrays at node boundaries per thread, count
nodes per part, merge the two node lists, then copy each node's run into its vectors with
`CopyUniqueFrom` (conv.h:509, 516; ds.h:987), which drops adjacent repeats. So lists are
**sorted and deduplicated**, and the order is a total order on (node, neighbour), hence
**independent of thread count** (in this code; the pivot is random but the result is
fixed). The reserve loop runs on 1 thread (conv.h:461).

**Results, with their conditions.** Machine (§3): 4× Xeon E7-4870 (40 cores, 80
hyperthreads), 2.4 GHz, 1 TB RAM, CentOS 6.4; mean of 5 runs.
- Table → graph (Table 5): LiveJournal 69 M edges, 8.5 s, 13.0 M edges/s; Twitter2010
  1.5 B edges, 81.0 s, 18.0 M edges/s. Graph → table: 1.5 s and 29.2 s (46.0 and
  50.4 M edges/s).
- **What is counted:** only the conversion from an in-memory table. Loading the text file
  into the table (`LoadTableTSV`) is not in Table 5 and has no figure. Output: in- *and*
  out-adjacency (2 entries per edge), sorted, deduplicated, in RAM, not written.
- Memory (Table 2): Twitter2010 text 26.2 GB, table 23.5 GB, graph 13.2 GB (≈ 4.5 B per
  stored entry with in+out). Peak during conversion not reported; by the code it holds the
  table, four 4-byte column copies (16 B/row, ~24 GB for Twitter) and the graph at once.
- Other tables (3, 4, 6): PageRank 10 iterations 60.5 s and triangles 263.6 s on Twitter;
  select and join rates. Not ingest.

**Limits.** A 2-page demo: no breakdown by phase, no scaling curve, no thread count other
than "80 hyperthreads". The code read is SNAP 2023, not the 2015 Ringo branch. `TInt` is a
32-bit `int`, so row counts and ids are limited to 2^31; `CompareKeyVal` returns `K1 − K2`
(table.cpp:5306), which overflows for ids more than 2^31 apart. Hash-table graph, not CSR.

**Takeaways for Everygraph.**
- Ringo is the one loader read in this set whose output matches Everygraph's contract on
  order (sorted, deduplicated, deterministic, both directions). Its rate is the useful
  floor for that contract on 2015 hardware: 13–18 M edges/s on 40 cores *excluding text
  parsing*. Everygraph's ADR 0026 rates (lj 90 M rows/s; Friendster 62 M rows/s sustained,
  32 threads, text included, persisted) are 3.4–7× higher; the comparison crosses a decade
  of hardware and is not like with like. Use it only to say that a sort-first, deterministic
  build was already the practical choice in 2015, not as a competitor number.
- m2-08 sorts per bucket after a scatter; Ringo sorts the whole edge array twice on pair
  keys. Ringo's way costs O(m log m) with 16 B/row of copies; m2-08's bucketed counting
  scatter is the cheaper path to the same canonical output. Nothing to adopt.
- Pure Rust: none (SNAP is C++; snap.py is a SWIG binding). BSD-3-Clause.

**Safe claims and do-not-claim.** Safe: "Ringo converts an in-memory table of 1.5 B
edges into a hash-table graph with sorted, deduplicated in- and out-lists in 81 s on
80 hyperthreads (SIGMOD 2015 demo, Table 5)." Do not claim: a text-to-graph rate (parsing
is not counted); that Ringo produces a CSR; determinism of the 2015 binary (only the 2023
code was read).

**Citation leads.** Ringo's own references are distributed systems and GraphChi/TurboGraph,
not loaders. SNAP's later `LoadTableTSV` parallel loader (`TTable::LoadSSPar`,
table.cpp:507) could be read if a text-rate number for SNAP is needed (low priority).
Citers not fetched (Semantic Scholar 429).

**Decision proposed.** reject as a design source; keep as context for "sorted and
deduplicated" contracts. Correct sota-ingest-query.md, which lists Ringo's 13.0 and
18.0 M edges/s without saying the text parse is excluded and the output has two directions.

## pibiri-2020-invertedsurvey

```yaml
title: Techniques for Inverted Index Compression
authors: Giulio Ermanno Pibiri, Rossano Venturini
year: 2020
venue: ACM Computing Surveys 53(6), article 125, pp. 1–36
doi: 10.1145/3415148
arxiv: 1908.10598
record: crossref:10.1145/3415148; arxiv:1908.10598
fulltext: https://arxiv.org/abs/1908.10598 (v2, 3 Aug 2020)
local: /home/tux/graphlab/papers/storage/2020-pibiri-invertedsurvey.pdf sha256:b9460bd6b7d4b09cb19b98c708e6b4a87d8e25f6cd8e90b875d3b2419404477e
code: https://github.com/jermp/2i_bench (not cloned)
read: partial
read_parts: [§1, Table 1, §2 byte-aligned codes (VByte, varint-GB, G8IU, Masked VByte, Stream VByte, SC-dense), §3 Elias–Fano and partitioning (incl. Opt-VByte paragraph), entropy-coding intro, §5 related, §6 experiments (Tables 9–13 text, Table 11 values), §7 conclusions; §2.1–2.5 universal codes and §4 list-level methods skimmed only]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2018-streamvbyte, plaisance-2015-maskedvbyte, lemire-2015-simdbp128, ottaviano-2014-pef, chambi-2016-roaring, lemire-2016-roaring, lemire-2018-croaring]
cited_by: []
```

**Problem and contract.** A survey of codes for sorted integer lists (posting lists), with an
experimental comparison of 12 representations on sequential decode, AND and OR.

**How it works.** Covers integer codes (unary, γ/δ, Golomb/Rice, ζ, Fibonacci, VByte family incl.
Stream VByte), list codes (block-based PFor/Simple/BP, Elias–Fano and partitioned EF, BIC,
Roaring, Slicing, DINT, Opt-VByte), and entropy coding (Huffman, ANS). Opt-VByte (§3): a list
is split optimally into blocks coded either with VByte or as a bitmap, in Θ(n) time (Pibiri–
Venturini 2019).

**Results, with their conditions.** Intel i9-9900K 3.6 GHz, 64 GB, gcc 9.2 `-O3 -march=native`,
memory-mapped and warmed, 3 runs (§6). Gov2, ClueWeb09, CCNews with URL-ordered docIds.
**Only lists longer than 4,096 are kept** (93–98 % of postings) (§6 Datasets).
- Table 11 (bits/int; ns/int sequential decode), Gov2 / ClueWeb09 / CCNews:
  VByte (Masked) 8.81/9.20/9.29; 0.96–1.09 ns. Opt-VByte 3.89/5.72/6.42; 0.72–0.92 ns.
  PEF 3.12/4.99/5.45; 0.76–1.31 ns. BIC 2.94/4.43/5.24; 5–7 ns. Opt-PFor 3.63/5.46/6.07;
  1.4–1.8 ns. Roaring 6.63/9.78/9.49; 0.50–0.71 ns.
- Prefix sum of gaps costs 0.5 ns/int, "sometimes dominating" gap decoding (§6).
- AND/OR: Roaring and Slicing fastest; PEF, DINT, Opt-VByte, Simple16, Opt-PFor and QMX form one
  trade-off cluster (Tables 12–13, Fig. 7).
Counted: full-list decode into 32-bit buffers; query time materializing results. Left out:
Stream VByte in the experiments (only Masked VByte), lists ≤ 4,096, random single access,
multithreading.

**Limits.** The authors: no single best method; data-dependent. Ours: the experiment excludes
exactly the list lengths of Everygraph (17–76 on average); its gap distributions come from
URL-ordered documents, which have many gaps of 1, unlike social graphs in input order.

**Takeaways for Everygraph.**
- Codec 0: no direct evidence for short lists. The 0.5 ns/int prefix-sum cost supports the
  SIMD prefix sum item in m2-03.
- Compact tier (m1-16): Opt-VByte (VByte blocks or bitmap blocks, optimal partition) is the
  survey's best byte-level trade-off (≈4–6 bits/int on long, ordered lists at < 1 ns/int).
  It is a candidate the census does not list; it pays only where dense runs exist (web graphs,
  reordered graphs). Cheapest test: add "Stream VByte block or bitmap block, optimal partition"
  as one size-only row of the census on the reordered graphs.
- Hub lists (m1-17): for lists of millions, PEF and Opt-VByte give NextGEQ skips in the list
  itself. Useful for intersections in triangle kernels; the chunked record of m1-17 is the
  simpler version.

**Safe claims and do-not-claim.** Safe: "on posting lists longer than 4,096, PEF uses 3.1–5.5
bits/int and Masked VByte 8.8–9.3 at ≈1 ns/int (Pibiri–Venturini 2020, Table 11)"; "the prefix
sum costs about 0.5 ns per integer (§6)". Do not claim: rankings for short lists or for graph
adjacency; any Stream VByte number from this survey's experiments.

**Citation leads.** Pibiri–Venturini, "On optimally partitioning variable-byte codes" (TKDE
2019/2020, Opt-VByte); DINT (Pibiri, Petri, Moffat, SIGIR 2019); Moffat–Petri ANS-based index
compression (CIKM 2017, ADCS 2018); Clustered Elias–Fano (TOIS 2017).

**Decision proposed.** experiment: one size-only Opt-VByte-style row in the m1-16 census.

## pibiri-2024-pthashem

```yaml
title: "Parallel and External-Memory Construction of Minimal Perfect Hash Functions With PTHash"
authors: Giulio Ermanno Pibiri, Roberto Trani
year: 2024
venue: IEEE Transactions on Knowledge and Data Engineering 36(3), 1249–1259
doi: 10.1109/TKDE.2023.3303341
arxiv: 2106.02350
record: crossref:10.1109/TKDE.2023.3303341
fulltext: https://arxiv.org/abs/2106.02350 (v2, 6 Aug 2023)
local: /home/tux/graphlab/papers/ingest-query/2023-pibiri-pthash-parallel-em.pdf sha256:c6c65ba940c86fbd58a45ff1392df935310355e98dfa25bf6c6cd3983b5be060
code: https://github.com/jermp/pthash @ aea56137938e03b0b35ebd046f917b0d73169ce1 (MIT; code not read)
read: full
read_parts: [§1–6, Algs. 1–3, Tables 1–5, Figs. 1–4, appendix (proof of Theorem 1), references]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [lehmann-2026-mphfsurvey]
```

**Problem and contract.** Build a PTHash minimal perfect hash function (MPHF) for a set of n
distinct keys in four settings: sequential or parallel, internal or external memory (§1).
The output is the same kind of structure as sequential PTHash: a compressed pilot table P
and an Elias–Fano `free` list for the remap. Lookups need no keys. Duplicate keys are an
error the build checks for, not something it removes.

**How it works.** Alg. 1: Map, Merge, Search, Encode.
- *Map* (§3.1): hash each key to a pair ⟨bucket id, 64-bit hash⟩ (q = 12 bytes with a 4-byte
  id). Skewed buckets: about 60 % of keys into 30 % of m = ⌈c·n/log2 n⌉ buckets. Pairs are cut
  into K blocks, each sorted by (id, hash). A block is either one thread's share (internal
  memory) or one memory-full run flushed to disk (external memory, §4.3: blocks of ⌈M/q⌉
  pairs, so K = ⌈q·n/M⌉ files).
- *Merge* (§3.2): a K-way heap merge by (id, hash) groups each bucket's hashes. Equal hashes
  are adjacent, so one scan detects duplicate keys and 64-bit hash collisions. Buckets go
  into L buffers by size (L < 40 at billions of keys), written to L files when memory is
  full, so Search reads buckets sequentially from largest to smallest.
- *Search* (§3.3, Alg. 2): a bitmap `taken` of N = ⌈n/α⌉ bits; for each bucket try pilots
  k = 0, 1, 2, … until all its keys land on free slots at (h(x) ⊕ h(k)) mod N. Expected time
  O(n^(1+Θ(α/c))) (Theorem 1, appendix), so it is superlinear in n.
- *Parallel search* (§4.1, Fig. 2): K threads take consecutive buckets (thread i takes
  bucket j with j mod K = i). Each thread tries pilots against the current bitmap and
  pauses on the first pilot that fits; threads commit strictly in bucket order through a
  shared turn counter (busy waiting, no locks). A paused thread re-checks after each commit.
- *HEM* (§5.1): the folklore alternative. Partition keys by hash into parts of about
  b = 5·10^6 keys, build each part independently with ⌊m/r⌋ buckets so the total bucket
  count matches the unpartitioned function.
- *External memory* (§4.3): Map and Merge spill to disk; `taken` (N/8 bytes) and the
  positions array always stay in RAM; pilots ⟨id, pilot⟩ are buffered, spilled and merged
  by id at the end.
- *Encode* (§3.4): new partitioned compact (PC) coding: blocks of 256 pilots at the
  block's maximum bit width, plus an offset array; two memory accesses, no branch.

**Results, with their conditions.** Machine: Intel i9-9900K, 8 cores at 3.6 GHz, 64 GB DDR3,
inputs on a 5,400 rpm HDD; disk cache cleared before each build, so construction includes
reading the keys cold from disk (§5 methodology). Builds: mean of 3 runs. Lookup: one core,
every input key, keys in RAM (in 8 GB batches for the large sets), warm structure, mean of
5 runs. PTHash parameters α = 0.94, c = 7.0. Datasets (Table 3): real strings, UK2005 URLs
(39.5 M, avg 71 B), ClueWeb09-B URLs (49.9 M), GoogleBooks 2-grams (666 M, 17 B), TweetsKB
IDs (1.98 G, 19 B), ClueWeb09-Full URLs (4.78 G, 67 B), GoogleBooks 3-grams (7.38 G, 23 B).
No peak memory or I/O volume is measured; memory is given only as formulas.
- Internal memory, Table 4: GoogleBooks 2-gr, PTHash (PC) 410 s sequential, 156 s at 8
  threads (2.6×), 2.67 bits/key, 69 ns lookup; PTHash-HEM (PC) 167 s sequential, 34 s at 8
  threads (4.9×), 2.67 bits/key, 80 ns. EF coding: 2.38 bits/key, 121 ns (PTHash) and 159 ns
  (HEM). D-D coding: 2.97 bits/key, 63 ns. HEM costs 10–16 % lookup time on most rows and no
  space (§5.1). On UK2005 URLs: 9 s (5 s at 8 threads), 2.82 bits/key, 49 ns.
- Parallel search used to shrink the function instead (Figs. 3–4): at the sequential c = 7
  time budget, 8 threads allow c = 5, D-D 2.97 → 2.63 bits/key (α = 0.94). With α = 0.99,
  c = 4 and EF: 1.98 bits/key (§5.1).
- External memory, Table 5, budget M = 16 GB of 64 GB ("no appreciable difference" with
  more or less memory, §5.2): GoogleBooks 3-gr (7.38 G keys), PTHash (PC) 163 min (98 min at
  8 threads), 2.56 bits/key, 143 ns lookup; PTHash-HEM (PC) 87 min (59 min at 8 threads),
  2.57 bits/key, 190 ns. TweetsKB: PTHash-HEM 17 min (10 min at 8 threads). GOV: 180 (108)
  min, 2.23 bits/key, 242 ns; EMPHF 629 min; BBHash γ=1 337 (160) min, 305 ns.
- Memory model (§4.2): internal-memory build peak max{n(q1+2q2)+m·q2, ⌈n/(8α)⌉ + 8m +
  8(⌈n/α⌉−n) + (n+m)q2} bytes, "at most 20n + 8m bytes" for α > 1/2: about 20 bytes/key.
  External memory: M bytes plus the resident bitmap of n/(8α) bytes (about 0.13 bytes/key,
  about 0.98 GB at 7.38 G keys at α = 0.94; our arithmetic).

**Limits.** Authors: partitioned functions are usually 30–50 % slower and 20 % larger (§1,
citing [16], [17]); parallel speedup is eroded by I/O in external memory (§5.2). Ours:
- 64-bit hashes. The paper reports no collision in its runs (§3.2 footnote 4). Our
  arithmetic: the expected number of colliding pairs is about n²/2^65, about 1.5 at
  7.38·10^9 keys and about 0.007 at 5·10^8. The build fails on a collision instead of
  retrying, as far as the paper says.
- The text and the tables disagree in places: §5.1 says HEM takes "170 seconds" where
  Table 4 says 167; §5.2's bullets say "seconds" where Table 5 is in minutes; the bullet
  "3× faster at lookup time (91 vs. 242 ns/key)" against BBHash γ=1 quotes GOV's 242 ns,
  while Table 5 gives BBHash 305 ns. Cite the tables.
- Times include a cold HDD read whose share is not separated; the 8-thread runs use 8
  cores with no SMT. All baselines are given at the authors' suggested parameters only.
- Determinism is not discussed. See the takeaways for what follows from the algorithm.

**Takeaways for Everygraph.**
1. *Deterministic parallel search is possible without parts, by ordered commit.* Our
   reading of Alg. 2 and §4.1: the bitmap only gains bits, so a pilot that fails against an
   earlier bitmap also fails against a later one; with commits in bucket order and a re-check
   after each commit, every bucket gets the same pilot as in the sequential search, for any
   K. The paper does not state this; it follows from the algorithm. It does not apply to
   PtrHash-style cuckoo eviction (our solver), where placing one bucket can evict another, so
   ordered commit would not reproduce the sequential result cheaply. Our independent parts
   of 2^15 keys (ADR 0008 amendment) remain the simpler way to the same property. No change.
2. *The external-memory recipe is the one ADR 0008 already uses, and it is
   budget-independent by construction.* Map to (part, hash) pairs, spill sorted runs, merge
   by key: the merged stream is the same for any number of runs, so the output does not
   depend on M (our inference; the paper only says time did not change). Everygraph's
   spilling dedupe plus per-part solving has the same property. Confirms the 4 GiB design.
3. *Fuse the dedupe into the merge.* PTHash's merge finds duplicates in one scan because
   equal hashes become adjacent. Our dedupe pass (ADR 0008: the ingest bottleneck; first
   pass at about 15 M keys/s in RAM, spilling not yet measured at scale) could emit, per hash
   part, sorted (hash128, first input position) runs; a merge would drop duplicates (keep
   the smallest position, which gives first-appearance ids at any thread count) and hand
   each part straight to the solver. That saves one read of the distinct keys. Where: #m2-07
   follow-up or #m2-25. Cost: one more sort key; risk low; determinism preserved because the
   merge order is total. Cheapest test: on the 65 M hex set, time dedupe + MPHF as today
   against one fused pass, interleaved A/B, same budget; keep the fused path only if it is
   ≥ 15 % faster at 16 threads.
4. *Partitioning is faster for a superlinear search.* HEM is 2.45× faster sequentially and
   4.9× at 8 threads on 666 M keys (Table 4), at no space cost when the total bucket count
   is held. This supports our small parts. Our solver has near-linear expected time per part,
   so the gain there comes from cache locality, not from the n^(Θ(α/c)) term.
5. *Scale check, not like with like.* PTHash-HEM: 666 M real strings, cold from HDD, 8
   threads, 34 s, MPHF only (Table 4). Ours: 500 M 20-byte keys, 16 threads, 76.4 s for the
   whole dictionary (dedupe, MPHF, slot→id, key store) under a 4 GiB budget (ADR 0008
   official re-run). Different machines, threads, inputs and scope; no conclusion on speed.
   Memory: PTHash's internal build needs about 20 bytes/key, about 10 GB at 500 M keys
   (our arithmetic), so it would have to run in its external mode under our 4 GiB budget.
6. *Pure Rust.* None. The `pthash` crate (0.4.0, GPL-3.0-or-later, Software Heritage) is a
   binding to the C++ library; the C++ library is MIT. Not usable in our core (no C/C++).
7. *Encoding idea.* PC coding (per-256 bit width) is an option only if we ever compress
   pilots; with 8-bit pilots (PtrHash construction) the pilot array is already one byte per
   bucket. No action.

**Safe claims and do-not-claim.** Safe: "PTHash-HEM built an MPHF for 7.4·10^9 strings in
59 minutes at 8 threads with a 16 GB memory budget, 2.57 bits/key, reading from an HDD
(Table 5)"; "partitioning made the PTHash build 2.45× faster on 666 M keys at equal space
(Table 4)"; "the parallel search commits pilots in bucket order (§4.1)". Do not claim: that
the paper proves or tests thread-count independence (it is our inference from the
algorithm); that its times exclude I/O (they include a cold read); the §5.2 bullet
comparisons that contradict Table 5; peak-memory figures (only formulas are given). The
earlier review's "PTHash-HEM (7.4·10^9 strings, 16 GB budget, HDD)" is correct (Table 5,
§5.2); its venue "TKDE 2024" is correct per Crossref (36(3), March 2024).

**Citation leads.** Botelho, Pagh and Ziviani, "Practical perfect hashing in nearly optimal
space" (Inf. Syst. 2013, 10.1016/J.IS.2012.06.002): the HEM scheme and the 30–50 % /
20 % partition cost figures. Belazzougui et al., EMPHF, cache-oblivious peeling (DCC 2014,
10.1109/DCC.2014.48). Genuzio, Ottaviano, Vigna, GOV (SEA 2016; Information and Computation
2020): external, parallel static functions; Sux4J. Dietzfelbinger and Walzer, dense peelable
hypergraphs (ESA 2019). Citers (Crossref count 13 on 2026-11-30) not chased; likely PHOBIC,
PtrHash, the 2026 survey, SSHash-family k-mer dictionaries.

**Decision proposed.** monitor, plus one experiment for #m2-07/#m2-25: the fused
dedupe-and-partition pass (takeaway 3). The paper confirms ADR 0008's external-memory
pattern and gives no method that beats our size/build/query trade-off at 500 M keys.

## plaisance-2015-maskedvbyte

```yaml
title: Vectorized VByte Decoding
authors: Jeff Plaisance, Nathan Kurz, Daniel Lemire
year: 2015
venue: 1st International Symposium on Web AlGorithms (iSWAG 2015)
arxiv: 1503.07387
record: openalex:W1546170802; arxiv:1503.07387 (journal_ref: iSWAG 2015; no DOI)
fulltext: https://arxiv.org/abs/1503.07387 (v4, 14 Jan 2017)
local: /home/tux/graphlab/papers/storage/2015-plaisance-maskedvbyte.pdf sha256:9a56944376b69402cc49cc9b938dc3ce22c143ad7dc4392387df617fa40c1cba
code: http://maskedvbyte.org (C, open-source licence per §V; not cloned)
read: full
read_parts: [§I–VI, Tables 1–2, Fig. 1–2, Alg. 1; cross-check in Lemire–Kurz–Rupp Stream VByte (papers/storage/2018-lemire-streamvbyte.pdf) §results, Fig. 5]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** Decode standard VByte (7 payload bits per byte, high bit = "more
bytes follow", LEB128-like) faster with SIMD, without changing the format. 32-bit integers,
optional delta decoding (prefix sum).

**How it works.** `pmovmskb` gathers the continuation bits of up to 48 input bytes into a mask.
A 12-bit slice of the mask indexes a 4096-entry table that gives the bytes consumed (2–12) and
one of 170 shuffle patterns (§IV). Three cases: 6 integers of ≤ 2 bytes (64 patterns), 4
integers of ≤ 3 bytes (81), 2 integers of ≤ 5 bytes (25). `pshufb` moves bytes, masks and
shifts rebuild the integers; a 4-wide SIMD prefix sum applies deltas. Two 48-bit masks are
kept in flight. With fewer than 16 bytes left it falls back to the scalar decoder (Alg. 1).

**Results, with their conditions.** Intel i7-4770 (Haswell) 3.4 GHz, turbo off, one thread,
GCC 4.8; ClueWeb09 posting lists (1 M most frequent words), lists grouped by length
2^K…2^(K+1)−1, decoded to an L1-resident buffer of 4096 integers, warm cache (§V).
- Masked VByte 2700 → 650 M ints/s as compressibility falls from 8 to ~16 bits/int; scalar
  VByte 1100 → 300 M ints/s; ratio 2–4× (Fig. 2).
- Full decode to RAM instead of an L1 buffer: −15 % (2700 → 2300 M ints/s).
- Against Stream VByte (Stream VByte paper, same ClueWeb setup, Fig. 5a and text): Stream VByte
  4.0 → 1.1 G ints/s, Masked VByte 2.6 → 0.5 G ints/s. Stream VByte uses 0.5–2 more bits/int
  than VByte (Fig. 5b).
Left out: the speed per list length (Fig. 2 is by bits/int, not by length); lists shorter than
16 bytes (scalar path); ARM or wasm; random access into a list; any graph data.

**Limits.** The authors: comparison only with scalar VByte; group formats left aside. Ours:
graph lists at mean degree 17–76 are 17–150 bytes. The mask pipeline amortizes over 48-byte
windows; a 17-entry list uses one partial window and a scalar tail. So the 2–4× is an upper
bound for Everygraph's typical lists (inference, not measured). The decoder needs `pshufb`
and `pmovmskb`; NEON and wasm simd128 have shuffles but no direct movemask, so ports cost
extra instructions.

**Takeaways for Everygraph.**
- Speed: Masked VByte is slower than the Stream VByte decoder Everygraph already has, at every
  compressibility in the only shared benchmark (2.6–0.5 vs 4.0–1.1 G ints/s). It would not
  reduce the 2.1–2.5× point-query cost, which is per-list overhead, not bulk throughput.
- Size: VByte has no 2-bit control per integer. Whether it is smaller on `.eg` depends on the
  gap distribution: VByte needs 2 bytes for gaps in [128, 256) and 3 bytes for [2^14, 2^16),
  where Stream VByte needs 1 and 2 bytes plus 2 control bits. Cheapest test: histogram of
  gap bit lengths over lj, orkut, twitter-sym, Friendster (count only, no timing), then
  compute both sizes exactly.
- Interop: same bytes as VByte/varint lets one decoder read Lucene vInt or protobuf varint
  streams. No graph format Everygraph imports was found to store bare VByte adjacency
  without its own framing (sign bit, degree, blocks), so the interop gain is small. Not
  checked per system.
- Licence of the C code is irrelevant: the core is pure Rust; a port is small.

**Safe claims and do-not-claim.** Citable, with conditions (i7-4770, one
thread, ClueWeb09 posting lists, L1-resident output): Masked VByte decodes 2700 → 650 M
ints/s against scalar VByte 1100 → 300 M ints/s (Fig. 2); in the Stream VByte paper's
setup Stream VByte is faster (4.0–1.1 against 2.6–0.5 G ints/s). Do not claim: speeds for
short lists (the 2–4× is an upper bound for our lists, an inference), or ARM and wasm
results.

**Citation leads.** Stream VByte (queue, bundle F).

**Decision proposed.** reject as the default decoder; run the size count once (monitor).

## pmtiles-2026

```yaml
title: PMTiles Version 3 Specification
authors: Protomaps (Brandon Liu and contributors)
year: 2026 (commit read); spec version 3.6
venue: specification, github.com/protomaps/PMTiles spec/v3/spec.md
doi: none
record: none (specification; no scholarly record)
fulltext: https://github.com/protomaps/PMTiles/blob/main/spec/v3/spec.md
local: /home/tux/graphlab/papers/r5-storage/2026-protomaps-pmtiles-v3-spec.md sha256:2caa91c973f7959b175ee00d09a41998693ef59388ad9c26543a537c0269a49e (copy); clone /home/tux/graphlab/scratch/competitors/PMTiles
code: https://github.com/protomaps/PMTiles @ aec8fa1341222fdddb3318e9ffa8e18e19b312f7 (reference implementations BSD-3-Clause; spec public domain / CC0)
read: full
read_parts: [spec/v3/spec.md 1-475 (all), spec/v3/CHANGELOG.md, js/src/index.ts 325-475, 586-603]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A single-file archive of map tiles that a client reads with HTTP
range requests from a static host, with no server logic (spec.md 9-40). Readers must reach
any tile in a small, bounded number of requests.

**How it works.**
- Header: fixed 127 bytes at offset 0: magic "PMTiles", version 3, offset and length of root
  directory, metadata, leaf directories and tile data; counts; clustered flag; internal and
  tile compression; tile type; zoom and bounds (spec.md 42-227).
- The header plus the compressed root directory must fit in the first 16,384 bytes, so one
  request gets both (spec.md 26, 264); the JS client reads bytes 0-16383 first
  (index.ts:586). Other sections may sit anywhere.
- Directories: entries (TileID, Offset, Length, RunLength); RunLength 0 points to a leaf
  directory. TileID is a position on Hilbert curves, cumulative over zoom levels (spec.md
  278-292). Encoding is columnar: count, then delta-coded TileIDs, run lengths, lengths,
  offsets, each as varints; an offset equal to the previous end is written as 0 (spec.md
  310-345, A.1). Each directory is then compressed on its own (gzip, brotli, zstd or none;
  spec.md 229-239, 347-348). One level of leaves is the norm; deeper is discouraged
  (spec.md 268).
- Clustered: tile data in TileID order, so offsets are contiguous; dedup lets an entry point
  back to an earlier blob (spec.md 150-163). RunLength covers runs of equal tiles.
- Integrity: none. The spec has no checksum or hash of any section (no match for checksum,
  hash, crc in spec/). The JS client detects a changed file only through a strong HTTP
  ETag that differs between requests, or a 416 status, and then reloads (index.ts 331-336,
  405-452). It ignores weak ETags and does not send If-Match, for CORS and caching reasons
  (index.ts 405-409).
- Determinism: not required. A writer "might need several attempts" to fit the root
  directory under the limit (spec.md 264).

**Results, with their conditions.** The spec has no measurements.

**Limits.** No integrity, no versioning inside the file, no append: any change rewrites the
archive. Offsets are relative to sections, so sections cannot move without rewriting
directories. Leaf directory size is left to the writer.

**Takeaways for Everygraph.**
(a) Container. PMTiles is the reference for "single file, static host, range reads". Three
points. First, open latency: `.eg` needs the header blocks (first 4,224 bytes) and then the
TOC, which sits at the committed end of the file (`eg-container.md` §§ 7-8). Over HTTP that
is two sequential round trips; PMTiles needs one. Without a format change, a remote reader
can send the head request and a suffix range request (`bytes=-N`) at once, and use the tail
when the header's TOC offset falls inside it; m9-01 can measure this. Second, consistency:
`.eg` has a stronger tool than an ETag; the header generation and the TOC hash identify
the commit, and every section hash is fixed by it. A remote reader should pin the
generation it opened and re-read the header on any mismatch, as PMTiles does with ETags.
Third, integrity: PMTiles trusts every byte; `.eg` hashes sections but checks them only
whole (§ 7). Range reads in m9-01 therefore need the verified-range outboard proposed in
oconnor-2021-blake3 to give more than PMTiles does. (b) Columns: PMTiles directories are a
small columnar, delta-plus-varint, then general-compressed layout: the same "light
encoding, then optional zstd" cascade as a TOC-like index. No transfer needed; the `.eg`
TOC is fixed-width for direct access. (c) Segments: says nothing (no append); Hilbert
clustering is a locality order like Everygraph's planned hierarchy order for the map
viewer's tiles (r4-maps area).

**Safe claims and do-not-claim.** Safe: "PMTiles v3 puts a 127-byte header and the root
directory in the first 16 KiB so a client can start with one range request; the format has
no checksums, and the reference JS client detects a replaced file only by strong ETags
(spec.md 26, 264; index.ts 331-452)". Do not claim PMTiles verifies data or supports
updates in place.

**Citation leads.** r4-maps card pmtiles-2026 (map side); go-pmtiles and planetiler
writers (directory sizing); COG (Cloud-Optimized GeoTIFF) and FlatGeobuf as other
range-read single-file formats; zstd seekable format (zstd-seekable-2026 card in this
area).

**Decision proposed.** experiment: in m9-01, measure remote open with parallel head and
suffix requests, and pin the opened generation. No format change from PMTiles itself.

## rapidgzip-core-2026

```yaml
title: rapidgzip-rust / rapidgzip-core — pure-Rust parallel gzip, zlib and raw-DEFLATE decoder
authors: COMBINE-lab contributors (repository owner COMBINE-lab)
year: 2026
venue: software (crates.io rapidgzip-core 0.3.1, 2026-08-10)
record: none (software)
fulltext: https://github.com/COMBINE-lab/rapidgzip-rust
local: /home/tux/graphlab/scratch/competitors/rapidgzip-rust
code: https://github.com/COMBINE-lab/rapidgzip-rust @ 97d5d16c059281de6f2364d3f73d56888904f30b (2026-08-10; BSD-3-Clause AND MIT)
read: code
read_parts: [README.md (§ Performance status), BENCHMARKING.md (§ public FASTQ snapshot 2026-07-31, § v0.2.0 release qualification 2026-08-04, adaptive-admission diagnostic), PERFORMANCE_AUDIT.md (§ Current conclusion, § Closing the remaining ISA-L gap), SAFETY.md (opening), crates/rapidgzip-core/Cargo.toml, test file list, unsafe count]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A decoder-only Rust 2024 port of rapidgzip's marker/window
method for gzip, multi-member gzip, BGZF, zlib and raw DEFLATE, with zlib-rs
(`libz-rs-sys` 0.6.6) as the authoritative inflate and fallback. CRC/footers verified
("verified decoding", README). Gives an incremental `Read + Send` stream and opt-in index.
Non-seekable input decodes sequentially.

**How it works.** As knespel-2023-rapidgzip; differences recorded in
PERFORMANCE_AUDIT.md: in-chunk matches copy within the chunk's symbol vector; the
coordinator resolves only the last 32 KiB per chunk; full marker replacement runs
concurrently; an adaptive admission controller may choose a sequential path when
parallel workers would not pay (BENCHMARKING.md, adaptive-admission diagnostic: 1 worker
"Sequential" 658.9 MiB/s, 4 workers "MarkerWindow" 801.1 MiB/s).

**Results, with their conditions.** All by the authors, 2 × Xeon E5-2699 v4 (22 c per
socket, 2.2 GHz base, `powersave` governor), pinned to 44 physical cores, 2 warm-ups + 9
runs, median, output discarded.
- Public FASTQ (`SRR22403185_2.fastq.gz`, 97 MB → 362 MB, one member), MiB/s at 1 / 4 /
  16 / 44 workers: rapidgzip-core **658.7 / 804.7 / 1,663 / 1,613**; C++ rapidgzip ISA-L
  718.3 / 600.9 / 1,591 / 1,603; gzippy 798.1 / 735.8 / 2,034.5 / 1,342.7.
  Peak RSS 8 MB / 114 MB / 382 MB / 389 MB.
- Synthetic 256 MiB FASTQ-like (highly compressible; the authors call it a regression
  matrix, not a speed claim): up to 7.9 GB/s at 16 workers for BGZF or 1,024 members.
- One-worker profile: 88.8% of cycles in zlib-rs `inflate_fast_help_avx2`.
- Left out: any machine faster per core; inputs > 362 MB real data; consumer cost.

**Limits.** Pre-1.0, 0.2.0 → 0.3.1 in six days; one main host; ~20 k lines in
`rapidgzip-core/src`; 51 `unsafe {` blocks (zlib-rs FFI-style ABI, SIMD, buffers), with
`deny(unsafe_op_in_unsafe_fn)` and a per-site audit in SAFETY.md; tests: 8 integration
files in the core crate (217 `fn` items) plus 2 CLI test files and proptest. Uses OS threads (`std::thread`, crossbeam):
not for wasm32 without threads. 9.4 k downloads.

**Takeaways for Everygraph.**
1. It answers C8's open questions: pure Rust over zlib-rs, a C++ parity claim that holds
   at ≥ 16 workers on FASTQ (1,663 vs 1,591 MiB/s), BSD-3-Clause AND MIT (compatible with
   our Apache-2.0 OR MIT; the BSD notice must ship). Where: `everygraph-ingest`
   `text/decompress.rs` (`Compression::Gzip`, today `flate2::read::MultiGzDecoder`, one
   core), behind a native-only feature; the wasm build keeps flate2/zlib-rs.
2. Determinism: decoded bytes are fixed by the input; scheduling only changes speed. The
   memory in flight (≈ 380 MB at 16 workers on FASTQ) must be reserved from the budget.
3. **Friendster budget, 7950X, gzip input (agent's arithmetic, labelled):**
   - read 9 GB at 7 GB/s = 1.3 s; text 32.4 GB.
   - inflate today, zlib-rs 1 thread at 0.3–0.6 GB/s (FINDINGS § B1) = 54–108 s.
   - inflate with rapidgzip-core, 16 workers, FASTQ-class 1.74 GB/s on 2.2 GHz Broadwell
     = 18.6 s; ×1.5–2 per-core clock assumption for Zen 4 → 9–12 s (estimate, untested).
   - parse 7.3–8.2 GB/s at 16 threads = 4.0–4.4 s; it shares the cores with inflate.
   - build + encode, text case, sustained: 29.06 + 3.41 = 32.5 s today (ADR 0026); C1's
     estimate 15–22 s + 3.4 s.
   - gzip end to end today ≈ 55–110 s (inflate-bound); with parallel inflate the inflate
     stops being the bound: ≈ max(9–19 s inflate, 18–33 s rest) + core sharing ≈ 25–40 s.
4. Cheapest falsifiable test: decompress-only, Friendster `.gz`, 1 / 8 / 16 / 32 workers,
   rapidgzip-core vs flate2-zlib-rs, interleaved, idle machine, peak RSS; then the same
   inside `text` with parsing attached (C8).

**Safe claims and do-not-claim.** Citable, with conditions (authors' host, 2 × Xeon
E5-2699 v4, 44 cores, warm, output discarded, one public FASTQ of 362 MB decoded):
658.7 MiB/s on one worker and 1,663 MiB/s on 16, against C++ rapidgzip with ISA-L at 1,591;
peak RSS 382 MB at 16 workers. Do not claim: rates on edge lists or on Zen 4 (our
estimate only), or the 7.9 GB/s synthetic figure as a speed claim.

**Citation leads.** None scholarly; knespel-2023-rapidgzip is the method.

**Decision proposed.** experiment — native-only feature, after the decompress-only test;
adopt only if ≥ 3× over flate2 on Friendster `.gz` at 16 threads and RSS fits the budget.

## ruzstd-2026

```yaml
title: ruzstd (zstd-rs) — pure-Rust zstd decoder and encoder
authors: Moritz Borcherding (KillingSpark) and contributors
year: 2026
venue: software (crates.io ruzstd 0.9.1, 2026-10-11; MIT)
record: none (software)
fulltext: https://github.com/KillingSpark/zstd-rs
local: none
code: https://github.com/KillingSpark/zstd-rs (commit not recorded; MIT)
read: partial
read_parts: [README (speed, encoder status, fuzzing); crates/everygraph-ingest/Cargo.toml:19–21]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** zstd decoding (and a slower encoder) in Rust; used by Everygraph
(`ruzstd 0.9.1`, pinned past RUSTSEC-2026-0344).

**How it works.** Not read beyond the README.

**Results, with their conditions.** README: ~3.5× slower than libzstd on enwik9.zst, ~1.4×
slower on an Ubuntu ISO (low ratio). No machine given. Fuzzed on random input and a
decode corpus. Encoder "does not yet reach the speed, ratio or configurability" of zstd.

**Limits.** Speed gap to libzstd; README does not mention wasm or unsafe.

**Takeaways for Everygraph.** Per core, assume libzstd 0.82 GB/s (EPYC 7702, Table 4 of
knespel-2023-rapidgzip) / 1.4–3.5 → 0.23–0.59 GB/s on a 2 GHz core; on multi-frame input
and 16 Zen 4 cores, ~4–9 GB/s (agent's estimate). Then Friendster text (32.4 GB) decodes
in ~4–8 s, close to the parse rate: multi-frame zstd is the input format to recommend
to users who can choose. Single-frame zstd stays one core (~0.3–0.6 GB/s, ~55–110 s).
Test: decode-only throughput of a 4 MiB-frame Friendster `.zst` at 1 and 16 threads.

**Safe claims and do-not-claim.** Citable: the README reports about 3.5× slower than
libzstd on enwik9.zst and about 1.4× on an Ubuntu ISO, with no machine given. Do not claim:
the 4–9 GB/s multi-frame figure (our estimate) as measured.

**Citation leads.** None.

**Decision proposed.** adopt (already adopted) — keep; document "multi-frame zstd" as the
fast compressed input.

## sahu-2025-gvel

```yaml
title: "GVEL: Fast Graph Loading in Edgelist and Compressed Sparse Row (CSR) Formats"
authors: Subhajit Sahu, Kishore Kothapalli (published version); arXiv v5 read lists Subhajit Sahu alone
year: 2025
venue: Euro-Par 2024 Parallel Processing Workshops, LNCS, Springer, 2025, pp. 268–280 (not read); arXiv:2311.14650v5 (28 Jun 2024, read)
doi: 10.1007/978-3-031-90200-0_22
arxiv: 2311.14650
record: crossref:10.1007/978-3-031-90200-0_22; arxiv:2311.14650 (arXiv API, 2026-11-30: v5, journal_ref Euro-Par 2024 Workshops, LNCS 15385, pp. 268-280)
fulltext: https://arxiv.org/abs/2311.14650 (v5)
local: /home/tux/graphlab/papers/ingest-query/2023-sahu-gvel.pdf sha256:8de02c5b12983f7839b1ddb1de606dc2751b181c5e5f734f4ef7fcba8b19d50c
code: https://github.com/puzzlef/graph-csr-openmp @ 49f361bd306a496b9ed14787401aa259854cfc15 (MIT)
read: full
read_parts: [§1–6, Algorithms 1–2, Table 1, Figs. 1–9 (Figs. 5–8 read from a page render), main.cxx, inc/io.hxx:227–400, inc/_mman.hxx:25–35]
retrieved: 2026-11-30
area: r5-storage
cites: [gabert-2021-pigo]
cited_by: [koohiesfahani-2024-paragrapher]
```

**Problem and contract.** Read a Matrix Market / edge-list text file into per-thread edge
lists, then into one CSR in RAM, as fast as possible (§1, §4). 1-based ids are shifted to
0-based; no id dictionary (`N = max(rows, cols)` from the header, main.cxx:66). No sort, no
dedup, no validation beyond optional format checks, no output file. No memory budget.

**How it works.** `mmap(MAP_PRIVATE|MAP_NORESERVE)` + `madvise(MADV_WILLNEED)`
(_mman.hxx:30–32). One parse pass (Algorithm 1, io.hxx:227–260): the file is cut into
256 KiB blocks handed out with `schedule(dynamic)`; each thread appends to its own
source/target arrays and does `omp atomic ++degrees[t mod 4][u]`. CSR (Algorithm 2,
io.hxx:319–400): exclusive scan per partition, scatter into 4 partition CSRs with
`atomic capture` on per-partition cursors, sum the 4 degree arrays, global scan, then copy
each node's 4 partition slices into the global CSR (`schedule(dynamic, 2048)`). The "4
partitions" (t mod 4) cut atomic contention on hubs; Fig. 4 shows 4 is best and §4.2.4
gives 2.9× over one shared CSR. Custom integer parser; making the `weighted` flag a
template parameter gave 40–50% (§4.1.6, attributed to code-cache fit, not measured).

**Results, with their conditions.** Machine (§5.1): 2× Xeon Gold 6226R (2 × 16 cores,
2.9 GHz), 512 GB RAM, 12 × 10k-rpm SAS HDDs behind a MegaRAID SAS-3 3008, CentOS 8,
GCC 8.5; 64 threads (main.cxx `MAX_THREADS 64`); mean of 5 runs. Graphs from SuiteSparse
(Table 1).
- Edge-list read: 1.9 B edges/s on sk-2005 (1.95 B edges, 33 GB) (§5.3; Fig. 8 ~1.03 s).
  33 GB/s cannot come from 12 HDDs (≤ 12 × 241 MB/s ≈ 2.9 GB/s), so the file was in the
  page cache (our arithmetic; the paper does not state cache state).
- CSR read (edge list + CSR): sk-2005 ~4.3 s (≈ 450 M edges/s), com-Orkut ~0.48 s,
  com-LiveJournal ~0.12 s (Fig. 8, read from the render). On average 1.8× PIGO, 78× Hornet,
  112× Gunrock (Fig. 5–6); 2.6× PIGO for the edge-list read alone (Fig. 7). PIGO on sk-2005:
  ~2.6 s edge list, ~8 s CSR (Figs. 7, 6).
- Scaling: 25.0× (edge list) and 13.9× (CSR) at 32 threads over 1 thread; 27.2× and
  16.4× at 64 (§5.4, Fig. 9).
- **What is counted:** the timed region (main.cxx:88–91) excludes `mmap`, the header
  parse and all allocations; it includes page faults on the mapped file. The benchmark sets
  `symmetric = false` ("We don't want the reverse edges", main.cxx:87), so for the
  symmetric SNAP graphs (com-Orkut, com-LiveJournal; stored as one triangle in SuiteSparse)
  GVEL also loads only half the entries — the same thing §5.2 holds against PIGO.
- **Determinism:** none. Edge-list order depends on dynamic block assignment; CSR list order
  depends on atomics. Lists are not sorted or deduplicated.
- **Memory:** main.cxx:75–84 reserves source and target arrays of `size` entries for *each*
  of 64 threads (plus 4 partition arrays), relying on lazy `MAP_NORESERVE`-style
  overcommit; §1 says untouched pages are not mapped. Touched: about 8 B/edge of
  per-thread lists + 4 B/edge partition targets + 4 B/edge final targets + 4 × (n+1) ×
  (4+8) B of degrees and offsets. No figure in the paper.

**Limits.** Technical report quality: one machine, warm cache implied, no table of raw
times, no error bars, numbers only in bar charts. Speed-ups mix PIGO's and GVEL's
choices on symmetric inputs (see above). Virtual over-reservation of 2 × 64 × M entries
would fail under `vm.overcommit_memory=2` or a hard budget. The published Euro-Par
chapter (two authors) was not read; it may differ from v5.

**Takeaways for Everygraph.**
- Issue m2-08 (no-spill path): GVEL is the closer precedent to its pass 1 (degree count
  while parsing). Its per-thread edge lists are what m2-08 avoids by parsing twice; GVEL
  pays 8 B/edge of RAM for one parse. Under Everygraph's budget that is a planner choice:
  one parse + 8 B/edge buffered rows, or two parses + no buffer. Worth one A/B line in
  m3-22's Step 0 (Friendster at 32 GB: buffered rows fit; at 8 GB they do not).
- Contention: GVEL's "t mod 4" degree/cursor copies address hub contention for atomic
  scatters. Everygraph's `par::scatter` (m2-28) already gives each block its own range by
  a per-(block, bucket) prefix sum, with no atomics; GVEL adds nothing there, and its
  output order is not deterministic.
- Rates against ADR 0026 (not like with like: GVEL 64 threads on 32 cores, ours 32
  threads on 16 cores; GVEL bar values read from a chart, about ±10%). GVEL CSR of
  com-Orkut, 117 M entries unsorted, in RAM: ~0.48 s (≈ 244 M entries/s). Everygraph
  orkut: 0.781 s median for 117.2 M rows → 234 M entries, id-mapped, sorted,
  deduplicated, validated, persisted (ADR 0026 table): 150 M rows/s, 300 M entries/s.
  Per row ours is ~1.6× slower; per stored entry ~1.2× faster. lj: GVEL ~0.12 s
  (≈ 290 M rows/s) vs ours 0.386 s (90 M rows/s, 180 M entries/s): ~3.2× slower per row,
  ~1.6× per entry. Friendster not measured by GVEL; sk-2005 at
  ~450 M edges/s (64 threads, warm, unsorted) is the ceiling for an in-RAM unsorted CSR on
  that class of machine — about 7× our sustained 62 M rows/s, which is drive-bound.
- Pure Rust: no crate (crates.io search "gvel", 2026-11-30: no match). MIT code; restate,
  do not copy.

**Safe claims and do-not-claim.** Safe: "GVEL parses a 33 GB edge list at 1.9 B edges/s on
2×16 cores with the file in page cache and builds an unsorted CSR of 1.95 B edges in about
4.3 s (arXiv v5, §5.3, Fig. 8)." Do not claim: an HDD read rate (the data came from page
cache); sorted or deduplicated output; the 1.8× over PIGO as a like-for-like figure on
symmetric graphs; anything from the published chapter.

**Citation leads.** Citer: ParaGrapher (carded). Note for the coordinator: the
graphbrew-2026 card points to this PDF as "GVE-Leiden"; GVE-Leiden is a different Sahu
report (arXiv 2312.13936, not checked here). Sahu's other loaders/builders in puzzlef
(e.g. dynamic CSR updates) were not chased.

**Decision proposed.** experiment (small): add "single parse with per-thread row buffers"
as an arm of m3-22's Step 0 A/B where the buffer fits the budget; otherwise monitor.

## shun-2015-ligraplus

```yaml
title: "Smaller and Faster: Parallel Processing of Compressed Graphs with Ligra+"
authors: Julian Shun, Laxman Dhulipala, Guy E. Blelloch
year: 2015
venue: 2015 Data Compression Conference (DCC), pp. 403–412
doi: 10.1109/DCC.2015.8
record: crossref:10.1109/DCC.2015.8
fulltext: author copy (CMU), local file
local: /home/tux/graphlab/papers/storage/2015-shun-ligraplus.pdf sha256:380088279207bfbb7d60a25ee2c332938a84799f148f0a6127e44f53c9c526c4
code: https://github.com/jshun/ligra @ 8763202ef09ebf8c5f7d7787cf72f3ca55efbe4c (2024-02-18, MIT)
read: full
read_parts: [§1–5, Fig. 1–7, Tables 1–2; ligra/byte-pd.h:36, 100-140]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: [dhulipala-2018-gbbs, besta-2018-loggraph, chen-2023-compressgraph, xu-2024-laconic, besta-2018-compressionsurvey]
```

**Problem and contract.** Run a broad set of parallel graph algorithms (BFS, BC, radii,
components, PageRank, Bellman–Ford) directly on compressed adjacency, in memory, with the Ligra
interface unchanged. Lossless; shared memory; 40 cores.

**How it works.** Per list: first neighbour as a signed difference from the source, then gaps
(§2). Three codes (§3): byte codes (7 data bits + continue bit), nibble codes (4-bit), and
"byte-RLE": runs of up to 64 gaps with the same byte length (1–4) share one header byte (2 bits
length, 6 bits count), so no continue bits. Offsets and degrees are stored uncompressed.
**Hub chunks:** lists longer than T split into chunks of T edges; each chunk's first edge is
coded relative to the source; the list stores a 4-byte offset per chunk except the first
(`byte-pd.h:108-128`, `PARALLEL_DEGREE 1000` at line 36). Chunks decode in parallel; the dense
edge map's early exit works inside each chunk. Extra space ≤ |E|/T − |V| offsets (§3).

**Results, with their conditions.** 40-core 4×Xeon E7-8870, hyper-threading, 256 GB, Cilk Plus,
icpc 12.1, median of 3 (§4). Best of several reorderings per graph ("locality … already quite
good without reordering").
- Size incl. offsets and degrees (Table 1): com-Orkut 950 MB raw → 440 MB byte (15.0 bits/edge
  by our division), 466 MB byte-RLE, 421 MB nibble; com-LJ 294 → 152 MB byte (17.5 bits/edge);
  uk-union 45.9 → 15.5 GB byte, 10.9 GB nibble. Average 53 % (byte), 56 % (byte-RLE), 49 %
  (nibble) of raw.
- Time (Table 2, Fig. 6): on 40 cores byte-RLE is 14 % faster than Ligra on average, byte 8 %
  faster, nibble 35 % slower; range 2.2× faster to 1.1× slower. On one thread byte-RLE is 3 %
  slower, byte 13 %, nibble 73 %.
- Hub chunks: without them some application/graph pairs were up to 2× slower; T from 100 to
  10,000 performed alike; T = 1,000 chosen (§3, no table).
Counted: algorithm time; encoding time excluded. Left out: random single-list latency,
cold cache, memory budgets, the size of chunk offsets alone.

**Limits.** The authors: offsets and degrees uncompressed. Ours: the chunking claim has no
table; "up to 2× slower" is text only. The chunk early exit changes the order of
`srcTarg` calls; Ligra's algorithms tolerate it, but Everygraph's D14 determinism needs results
independent of that order.

**Takeaways for Everygraph.**
- Codec 0: byte codes after the best reordering land at 15.0 (orkut) and 17.5 (lj)
  bits/edge, the same range as codec 0 in input order (16.64, 17.99). Byte-RLE is the
  closest scalar relative of Stream VByte and was the fastest of the three. No change.
- Hub handling (m1-17): the reference design. Chunk first entry relative to source; one 4-byte
  offset per chunk; T = 1,000; ≈0.032 bits/entry for offsets plus a larger first code per chunk
  (our arithmetic). Chunk boundaries depend only on the degree, so they are data-defined (D14
  safe). Cheapest test: the m1-17 A/B at T ∈ {256, 1,024, 4,096} as already specified; this
  paper adds that T is flat over 100–10,000, so one T suffices for a go/no-go.
- Licence MIT; ideas only.

**Safe claims and do-not-claim.** Safe: "Ligra+ splits lists above T = 1,000 into chunks,
each restarting from the source, with one offset per extra chunk (Shun et al. 2015, §3)";
"on 40 cores byte-RLE is 14 % faster than uncompressed Ligra on average (Fig. 6)". Do not
claim: a measured gain of hub chunking (text only, no table), or that compressed is faster
on one thread.

**Citation leads.** Blandford et al. (SODA 2003, ALENEX 2004); Kourtis et al. CSX (PPoPP 2011);
citers: CPAM/PaC-trees (PLDI 2022, local PDF), CPMA (PPoPP 2024), "Traversing Large Compressed
Graphs on GPUs" (IPDPS 2023), CompressGraph (carded).

**Decision proposed.** adopt the chunk design as the m1-17 candidate; experiment as m1-17 says.

## stehle-2020-parparaw

```yaml
title: "ParPaRaw: Massively Parallel Parsing of Delimiter-Separated Raw Data"
authors: Elias Stehle, Hans-Arno Jacobsen
year: 2020
venue: PVLDB 13(5), pp. 616–628
doi: 10.14778/3377369.3377372
arxiv: 1905.13415
record: crossref:10.14778/3377369.3377372
fulltext: https://arxiv.org/abs/1905.13415 (v2, 15 Apr 2020)
local: /home/tux/graphlab/papers/ingest-query/2020-stehle-parparaw.pdf sha256:aa2577df4cc38e754bb5ecc79a0dc6b3bd6df604d90b3e45bc0c194fc2e4dcb4
code: none linked in the paper; GitHub search not run (API rate limit, 2026-11-30)
read: full
read_parts: [§1–6, Tables 1–2, Figs. 1–13 (Figs. 10, 12, 13 read as plots only), refs]
retrieved: 2026-11-30
area: r5-storage
cites: [muehlbauer-2013-instantloading, ge-2019-speculativecsv, langdale-2019-simdjson]
cited_by: [ellmann-2026-csveee]
```

**Problem and contract.** Exact parallel parsing of delimiter-separated text (CSV per RFC 4180,
logs) on a GPU, with no sequential pre-pass and no restriction on the input. Parsing rules are a
DFA. Output: Apache Arrow columns in record order, with type conversion, optional validation,
column/record skipping, and type inference for numbers (§4.3).

**How it works.** Input is cut into tiny chunks (31 bytes per thread by default, §5.1). Each
thread runs one DFA copy per possible start state and writes a state-transition vector: start
state → end state (§3.1, Fig. 2). Composition of these vectors is associative, so an exclusive
parallel scan (Merrill–Garland single-pass scan) gives every chunk its true start state. Each
thread then re-runs one DFA and writes three bitmaps (record delimiter, field delimiter, control
symbol). Record offsets come from a prefix sum of `popcnt`s; column offsets from a scan over
(relative|absolute, count) pairs (§3.2, Fig. 4). Symbols are then stably radix-sorted by column
tag, and each column's concatenated string is indexed and converted, with thread, block or device
collaboration for long fields (§3.3). UTF-8 continuation bytes at a chunk start are skipped
(§4.2). GPU details: a register-resident array (MFIRA) and SWAR symbol matching (§4.5).

**Results, with their conditions.** GPU: NVIDIA Titan X (Pascal), 3,584 cores, 12 GB; host
Xeon E5-1650 v4. CPU baselines on a 4-socket Xeon E5-4650 (32 cores), 512 GB (§5). DFA with 6
states for RFC 4180.
- On GPU, data resident: up to 14.2 GB/s (abstract); 10 MB of yelp in ~1 ms (9.75 GB/s); 1 MB
  inputs reach only 2.1–2.7 GB/s (Fig. 10 text). First 512 MB of each dataset.
- Prefix scan < 2% of time for reasonable chunk sizes (§5.1, Fig. 9). Type conversion is about
  one third of the time on NYC taxi (5.2 B per field), ~20% on yelp.
- End to end with PCIe transfers: yelp reviews 4.8 GB (all fields quoted, 721 B/record) in
  0.44 s (§5.2, Fig. 13). Instant Loading could not parse yelp in parallel "due to its
  incomplete handling of quoted strings"; on NYC taxi (9.1 GB, no quoted newlines) Instant
  Loading on 32 cores is ~4× slower than ParPaRaw (text; exact bar values not in the text).
What is counted: end-to-end includes reading from RAM and writing Arrow back to host memory.
Determinism: exact; the scan makes output independent of thread or chunk counts.
Memory: tagged mode writes a 4-byte record tag per symbol; inline-terminated and vector-delimited
CSS modes reduce this (§4.1, Fig. 6). Streaming uses double-buffered partitions; 128–256 MB was
best (Fig. 12).

**Limits.** GPU only; no CPU implementation was measured. The work per byte is |S| times a
sequential DFA in the first pass. Per-chunk overheads dominate on small inputs. CPU baselines are
old (MonetDB, Spark, pandas, Instant Loading 2013). No released code found.

**Takeaways for Everygraph.**
1. Exact chunk-start resolution is cheap when the DFA is small. For RFC 4180 with `""` escapes,
   in/out-of-quote collapses to quote-count parity, so the transition "vector" is one bit per
   chunk plus a count: a per-chunk quote count, an exclusive XOR scan, then the parse. This is
   exact, deterministic, thread-count independent (D14) and needs no speculation. It is the path
   to take if m2-05 ever accepts line breaks inside quoted fields; today the product reader
   rejects them (crates/everygraph-ingest/src/text/mod.rs:34-37), so nothing is needed now.
2. Cost: one extra read of each chunk (or a fused pre-scan in cache), versus csveee's
   speculation. With 4 MiB chunks the scan is negligible; the extra pass over text is the cost.
3. Line numbers: the same scan pattern (per-chunk newline count, exclusive prefix sum) gives
   absolute line numbers for error messages; our reader already does per-part line counts.
4. GPU path: out of scope (no GPU in the core).

**Safe claims and do-not-claim.** Safe: "ParPaRaw resolves parse context exactly with a
parallel scan over per-chunk DFA transition vectors, without a sequential pass"; "4.8 GB of
quoted CSV parsed end to end in 0.44 s on a Pascal GPU including PCIe". Do not claim CPU
throughput from this paper, or that it beats modern CPU parsers (no such comparison).

**Citation leads.** Merrill & Garland, single-pass prefix scan with decoupled look-back (NVIDIA
TR 2016; low). Hillis & Steele, data-parallel algorithms (1986) and Fischer's parallel FSM (1975;
low, background). Dziedzic et al., "DBMS data loading: an analysis on modern hardware" (ADMS 2016;
medium: loading is CPU-bound). RAPIDS cuDF CSV reader (low).

**Decision proposed.** defer — keep as the exact method for multi-line quoted fields if a user
story needs them; record it in m2-05 as the chosen design for that case.

## su-2025-revisiting

```yaml
title: Revisiting the Design of In-Memory Dynamic Graph Storage
authors: Jixian Su, Chiyu Hao, Shixuan Sun, Hao Zhang, Sen Gao, Jiaxin Jiang, Yao Chen, Chenyi Zhang, Bingsheng He, Minyi Guo
year: 2025
venue: Proceedings of the ACM on Management of Data 3(1) (SIGMOD 2025), Article 70
doi: 10.1145/3709720
arxiv: 2502.10959
record: crossref:10.1145/3709720
fulltext: https://arxiv.org/abs/2502.10959v1 (full version with appendix)
local: /home/tux/graphlab/papers/dynamic/2025-su-revisiting-dgs.pdf sha256:7eb807b94f4d683732cd46d8cebbd71fda1818f4f3576185f2393a5c7a4feeb4
code: https://github.com/SJTU-Liquid/DynamicGraphStorage (not cloned)
read: full
read_parts: [§§1-8, Tables 1-9, Tables 14-15 (appendix), Figs. 1-8, 19-21; Figs. 9-18 read for captions and text only]
retrieved: 2026-11-30
area: r5-storage
cites: [fuchs-2022-sortledton, shun-2015-ligraplus]
cited_by: []
```

**Problem and contract.** An experimental study of in-memory dynamic graph stores (DGS)
that serve concurrent reads and single-edge writes with serializable isolation: LiveGraph,
Sortledton, Teseo, Aspen, LLAMA (Table 2). It splits each design into a vertex index, a
neighbour index and a concurrency scheme, re-implements the parts in one C++ framework
(about 7,800 lines, §5), and compares them with two static baselines, CSR and a sorted
adjacency list (AdjLst). No store in the study persists to disk.

**How it works.** A cost model T = T_CC + sum(alpha_p T_p) over the primitive operators
(Eq. 1, §3.2). Fine-grained stores keep a version per neighbour: element size 3 words
(id, timestamp, pointer) against 1 word for Aspen's coarse snapshots (§4.2, "Space").
Segmented neighbour sets use blocks of |B| = 256 (§5.1). Aspen keeps blocks delta-coded with
byte codes (§4.1.4).

**Results, with their conditions.** AMD EPYC 7543, 32 cores, 128 GB; g++ 10.5 -O3 (§5).
Analytics are run single-threaded (§5.2, "Workload Executor").
- Analytics, single thread, no concurrency control (Table 5, p. 17): CSR is 1.2x to 53.7x
  faster than the best segmented store per case. PR on lj: CSR 4.66 s, AdjLst 9.00 s,
  Teseo 13.19 s, Sortledton with adaptive index 13.06 s, Aspen flattened 13.72 s.
- Memory, OS resident set (Table 9, p. 23): lj (4.8 M nodes, 42.8 M edges, Table 3) CSR
  0.67 GB, Aspen 3.58 GB, Sortledton with versions 4.31 GB, LiveGraph 6.24 GB, Teseo
  30.98 GB. Abstract: Aspen 3.3-10.8x CSR; best fine-grained store 4.1-8.9x CSR. Teseo runs
  out of memory on ldbc, tw and nft. Friendster-size graphs were dropped because the stores
  "frequently run out of memory" (§5.2).
- Batches (Fig. 19): coarse snapshots (Aspen) win above batch size 2^8; fine-grained
  locking collapses as batches grow (§6.3).
What it counted and left out: CSR here is uncompressed, with ids "assumed 8 bytes" for the
synthetic sets (§5.2); the CSR memory is a process RSS, not a byte count. No compressed
static store (Ligra+, WebGraph) is measured. No LSM-style base-plus-runs store is in the
study. Graphs at most 265 M edges. Analytics single-threaded, so the parallel scan
bandwidth gap (Table 8) is measured only for micro-operations.

**Limits.** Authors: re-implementations (Teseo gets one PMA leaf per vertex and so more
memory than the original, Table 14); labels and properties are out of scope (§7). Ours: the
"CSR" baseline is a raw u64 CSR, so every ratio understates the gap to a compressed base.
The study covers in-memory mutable stores only; it does not test a design where the
mutable part is small and the base is immutable.

**Takeaways for Everygraph.**
(a) Container: says nothing (no files). (b) Property columns: says nothing; it names
columnar property storage as open work (§7). (c) Base plus segments: this is the strongest
recent evidence that a mutable per-neighbour store costs 3-11x the memory of a raw CSR
and 1.2-54x its analytics time (Tables 5, 9). It supports the m9-04 design: keep the base
static and compressed, put changes in small immutable runs, and version whole runs, not
neighbours (the authors' own "coarse-grained version" direction, §8). Coarse versions are
also the only kind that "can be effectively combined with data compression" (§4.2).
Where: m9-04 "why" paragraph and `docs/research/sota-dynamic.md`. Cost: none now.
Cheapest falsifiable test: the m9-04 experiment already planned (base 90% + runs of 1%,
PR and BFS on 1-11 runs against compacted) measures the run-count penalty that this study
did not.

**Safe claims and do-not-claim.** Safe: "in one framework on 8 graphs up to 265 M edges,
dynamic in-memory stores used 3.3-11x the resident memory of an uncompressed CSR and ran
single-threaded PageRank and triangle counting 1.2-54x slower (Su et al. 2025, Tables 5
and 9)". Do not claim the ratios against a compressed CSR, against multi-threaded
analytics, or for billion-edge graphs (not run). Do not cite it about persistence.

**Citation leads.** Teseo (De Leo, Boncz, PVLDB 14(6) 2021); Aspen (Dhulipala et al.,
PLDI 2019) for compressed C-trees with snapshots; Terrace (SIGMOD 2021); LiveGraph (PVLDB
2020); A+ indexes (Mhedhbi et al. 2021) for property layout next to adjacency; citers of
this paper in 2025-2026 (not chased: OpenAlex budget spent; pending).

**Decision proposed.** adopt as evidence for m9-04 (static compressed base + coarse
immutable runs; no per-edge versions). No code change.

## then-2016-loading

```yaml
title: "Evaluation of parallel graph loading techniques"
authors: Manuel Then, Moritz Kaufmann, Alfons Kemper, Thomas Neumann
year: 2016
venue: GRADES 2016 (SIGMOD workshop), pp. 1–6
doi: 10.1145/2960414.2960418
record: crossref:10.1145/2960414.2960418
fulltext: owner download (ACM), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2016-then-loading.pdf sha256:a170eaedd17a65163eedce3f1222fc00c9d52814e8fa3bd4c4ebdca4985f6c82
code: none
read: full
read_parts: [all 6 pages: §1–7, Figs. 1–4, Tables 1–2]
retrieved: 2026-12-01
area: r5-storage
cites: [muehlbauer-2013-instantloading]
cited_by: [koohiesfahani-2025-pgfuse]
```

**Problem and contract.** Load a text or binary edge list into an in-memory CSR (or a map of
neighbour lists) with dense ids, on all cores. Output: CSR with or without sorted lists; ids
relabelled to 0…n−1 in first-seen order; not deduplicated; not persisted.

**How it works.** Two processes (§2, Fig. 1). Single pass: parse into thread-local
neighbour lists partitioned by source, count degrees, write the CSR from vertex ranges.
Two pass: count and build the id map on the first read, write the CSR directly on the
second; about 50% less memory, slower (§6.4). Parsing: `iostream`, `strtol` (2–3× faster), a
hand loop `id = id*10 + c − '0'` (8–11× faster again); SIMD parsing gave no further gain;
binary input 8× faster than the hand loop (§6.2, Fig. 2). Relabelling (§4): global map with
an atomic counter, cached global map, global or local collection; global map is less than 2×
slower than no relabelling and best overall (Fig. 3).

**Results, with their conditions.** 2× Xeon E5-2660 v2 (40 threads), 256 GB, input on a
ramdisk. LDBC SNB SF1000 (3.6 M nodes, 447 M edges, 12 GB) and Twitter (41.6 M, 1.5 B, 25 GB
text). Twitter, non-partitioned input, global map, CSR (Table 1): load 34 s unsorted, 37 s
with sorted lists, 25 s into a map without relabelling, which then runs PageRank 5.9× slower
(193 s against 33 s for 20 iterations). Table 2 gives 88 s (non-partitioned) and 34 s
(source-partitioned) for Twitter, against PGX 2,153 s and GraphBIG out of memory; LDBC 24 s
and 7 s. **Tables 1 and 2 disagree** for the same case (34–37 s against 88 s); the paper does
not say why.

**Limits.** RAM-disk input, no I/O; no deduplication, no self-loop removal, no persistence;
a 2016 machine; per-edge times only as bar charts.

**Takeaways for Everygraph.** One more published loader below our output contract (sorted,
deduplicated, id-mapped, persisted, deterministic): it supports T20's point that no loader
measures our contract. Two facts worth keeping: sorting the neighbour lists cost 3 s of 37 s
on Twitter (about 8%), and a two-pass load halves peak memory at the cost of a second parse,
which is our trade under a budget (m2-08, m2-25). Its first-seen dense ids are m2-07's
default.

**Safe claims and do-not-claim.** Safe: on 40 threads with input on a ramdisk, Twitter (1.5 B
edges) loaded into a relabelled CSR in 34 s, 37 s with sorted lists (Table 1); the two-pass
process used about 50% less memory (§6.4). Do not claim: a single Twitter load time without
noting the 34–88 s disagreement between Tables 1 and 2.

**Citation leads.** Mühlbauer et al., instant loading (carded); PGX loader; LDBC SNB.

**Decision proposed.** monitor; supports T20 and the two-pass design of m2-08.

## turbopfor-2026

```yaml
title: "TurboPFor: integer compression library (code card)"
authors: powturbo (Hamid Buzidi) and contributors
year: 2026
venue: code (no paper)
record: none (software; no scholarly record found)
fulltext: https://github.com/powturbo/TurboPFor-Integer-Compression
local: /home/tux/graphlab/scratch/competitors/turbopfor
code: https://github.com/powturbo/TurboPFor-Integer-Compression @ 1f646d98d65ee91befd3066f351f2cf386593442 (2026-10-08, GPL-2.0; commercial licence on request)
read: code
read_parts: [README.md:1-160 and 464-466 (licence), include/ic.h:234, 1028-1268 (TurboByte, TurboBitByte v8n* API), lib/v8.c:1-120 (shuffle tables), rust/Cargo.toml, GitHub issue #96 (TurboBitByte vs Stream VByte benchmark, 2023-03-23)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A C library of integer codecs for 8/16/32/64-bit arrays: PFor
variants with direct access, SIMD bit packing, variable byte (scalar TurboVByte and SIMD
"TurboByte", a group-varint of the Stream VByte family, `lib/v8.c:24`), a hybrid
"TurboBitByte" (`v8nenc128v32`, ic.h:1246), Simple variants, Elias–Fano, interpolative coding,
and transforms (delta, zigzag, xor). Lossless; single-threaded calls.

**How it works.** Codecs work on blocks of 128 or 256 integers (README "Note: … a small fixed
size (ex. 128 integers) is in general used"). TurboBitByte picks per 128/256-block between the
group varint and bit packing (README line 23; issue #96). TurboPFor stores outliers as patches
and supports direct access to one value without decoding the block ("TurboPForDA"). There are
SSE/AVX2/NEON/Altivec paths. The `rust/` crate `ic` builds C bindings with bindgen
(rust/Cargo.toml); there is no Rust port.

**Results, with their conditions.** All are the author's own, single thread, from README
tables marked "2019.11" (machine not stated in the table; separate issue pages name a Skylake
i7-6700 and an ARM A73).
- gov2.sorted docIds, block 128, delta: Stream VByte 11.50 bits/int, decode 9,476 MB/s;
  TurboByte+TurboPack 5.90 bits/int, 10,444 MB/s; TurboPFor 4.44 bits/int, 6,088 MB/s;
  EliasFanoV 5.04 bits/int, 3,652 MB/s (README gov2 table).
- Zipf synthetic, 100 M ints: Stream VByte and TurboByte 10.00 bits/int; TurboPFor256
  5.04 bits/int at 10,950 MB/s decode.
- Issue #96: on values in [0, 255], TurboBitByte is 25 % of raw size against 31 % for Stream
  VByte and decodes 1.8–2.6× faster; on values in [0, 10^8] sizes are equal and speeds equal
  or slower.
Counted: in-memory throughput over large arrays in 128/256 blocks. Left out: lists shorter
than a block, per-list overhead, random list access, graph data, independent replication.

**Limits.** GPL-2.0 makes the code unusable in Everygraph's core (pure Rust, permissive
licence) and its tables cannot be cited as independent evidence. Benchmarks are vendor
numbers on long arrays. Block sizes of 128–256 exceed Everygraph's typical lists (17–76).

**Takeaways for Everygraph.**
- Codec 0: no change. The 2-bit-per-integer floor of Stream VByte is what costs 11.5 vs
  5.9 bits/int on gov2; this is the same floor m1-16 measures (codec 0 at ≥10 bits/gap).
- Compact tier (m1-16): the idea "choose bit packing or group varint per block" is a
  per-block codec choice, which the census already counts (bit packing in groups of 32 and
  128, per-block minimum). No new candidate. Cheapest test: none beyond the census.
- Hub blocks (m1-17, m1-16): direct access into a PFor block (TurboPForDA) is an idea for
  NextGEQ inside hub lists; idea only, no code reuse.
- Licence: GPL-2.0; do not copy, do not link. Ideas are free.

**Safe claims and do-not-claim.** Safe: "TurboPFor is GPL-2.0 C code with bindgen Rust
bindings (rust/Cargo.toml)"; "its README reports 11.50 bits/int for Stream VByte on gov2 with
block 128 (vendor numbers)". Do not claim: that TurboBitByte is "3× faster than Stream VByte"
in general (only on 8-bit data, issue #96), or any speed for short graph lists.

**Citation leads.** Issue #47 (Skylake benchmark), #49 (ARM benchmark); IcApp benchmark tool.

**Decision proposed.** reject (licence; no new candidate beyond the m1-16 census).

## versari-2021-zuckerli

```yaml
title: "Zuckerli: A New Compressed Representation for Graphs"
authors: Luca Versari, Iulia-Maria Comsa, Alessio Conte, Roberto Grossi
year: 2020
venue: IEEE Access 8, pp. 219233–219243
doi: 10.1109/ACCESS.2020.3040673
arxiv: 2009.01353
record: crossref:10.1109/ACCESS.2020.3040673; arxiv:2009.01353
fulltext: https://arxiv.org/abs/2009.01353 (v1)
local: /home/tux/graphlab/papers/storage/2021-versari-zuckerli.pdf sha256:a1feedf0135f0eb7b17ff46906b9fb0d694d2bf20fea83afd8c13a077b70c81f
code: https://github.com/google/zuckerli @ 874ac40705d1e67d2ee177865af4a41b5bc2b250 (2022-09-28, Apache-2.0)
read: full
read_parts: [§1–5, Alg. 1, Tables 2–10, Fig. 1–2, Appendix A; code src/ file list, huffman.cc:46-126, compressed_graph.cc:68-101]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph, besta-2018-loggraph, apostolico-2009-bfscompression, brisaboa-2009-k2trees, besta-2018-compressionsurvey]
cited_by: [dubuisson-2026-copypredict, carmona-2026-k2treedfs]
```

**Problem and contract.** Lossless graph compression with two modes: full decompression
(ANS, no access to single lists) and list decompression (Huffman, any list on demand). No
single-edge access. Node order is taken as given (LAW files).

**How it works.** BV structure (reference list, copy blocks, residual gaps) with changes
(§3.2): (1) every integer is a hybrid token — values < 2^k are symbols; larger values give a
symbol for (exponent, i high bits, j low bits) plus raw bits (§2, Alg. 1); chosen k=4, i=1,
j=0 (Table 2: finer tokens do not help); (2) many contexts: degree delta, last reference,
first/even/odd block, residual count and previous residual symbol select the distribution
(§3.3); (3) degrees delta-coded inside chunks of C nodes (C = 32 in list mode) — the price of
random access is decoding up to C degrees; (4) runs of zero gaps replace BV intervals;
(5) residual gaps skip values already copied; (6) reference choice by iterated cost estimates
and a DP that bounds chain length R with a (1 − 1/(R+1)) guarantee (§3.4). Tables stored once,
fixed during decode.

**Results, with their conditions.** 32-core AMD 3970X, 256 GB; LAW graphs in LAW order; W = 32,
R = 3, C = 32 (§4).
- Size (Table 7, list mode): tw-2010 12.12 bits/edge vs WebGraph 14.46 (84 %); hw-2009 4.47
  vs 4.94; web graphs 75–77 % of WebGraph, e.g. uk-2007-02 1.18 vs 1.56; full mode tw 11.97.
- Where bits go (Table 8): on tw-2010, residuals take 10.29 of 12.12 bits; references, blocks
  and degrees < 1 bit together. Without contexts: tw 13.27 (Table 6).
- Random list, during BFS/DFS (Table 9, µs per list): tw-2010 uncompressed 0.27, Zuckerli 2.74,
  WebGraph (Java) 4.61; hw-2009 0.28 / 3.39 / 5.58.
- Full sequential decode (Table 10): tw-2010 24.5 s (≈60 M edges/s, our division), WebGraph
  35.7 s; one thread.
- Compression speed 0.4–1.6 M edges/s (Table 7).
Counted: decode to memory, C++ vs Java WebGraph. Left out: multithreaded kernels on the
compressed form, reorderings, memory budgets.

**Limits.** The authors: no single-edge access; no lazy list iteration in this code. Ours:
2.7 µs per list on twitter is 5× the m2-03 target (≤ 0.5 µs on orkut) and 10× raw; decode
≈60 M edges/s/thread is far below codec 0 (Everygraph scans >1.7 G edges/s/thread target).

**Takeaways for Everygraph.**
- Compact tier (m1-16, m2-20): Zuckerli is the existence proof of the census row "Huffman over
  hybrid-integer tokens with per-block tables". On a social graph, almost all bits are
  residual gaps (Table 8), so reference copying adds little and the gain comes from entropy
  coding the gaps with context: 12.12 vs BV 14.46 on tw-2010. The census's k=4, i=1, j=0
  setting should be the first one tried (Table 2). Contexts are worth ≈10 % (Table 6).
- Cost: list access 2.7 µs and ≈60 M edges/s mean a compact tier only, never the compute codec.
- wasm and pure Rust: the method is plain integer code (Huffman decode tables, no SIMD); a Rust
  port is feasible; Apache-2.0 allows reading. Determinism: decode is exact.
- Cheapest test: the m1-16 census row already specified; add one row "Huffman tokens with
  previous-symbol context" to see the context gain on lj/orkut/twitter-sym.

**Safe claims and do-not-claim.** Safe: "Zuckerli's list-access mode stores twitter-2010 in
12.12 bits/edge against WebGraph's 14.46, on LAW order (Versari et al. 2020, Table 7)";
"on twitter-2010, residual gaps take 10.29 of 12.12 bits/edge (Table 8)"; "random list access
cost 2.74 µs against 0.27 µs uncompressed, in BFS on an AMD 3970X (Table 9)". Do not claim:
gains on reordered graphs, multithreaded speed, or comparison with byte codecs.

**Citation leads.** JPEG XL hybrid-uint coding (ref [2]); Zopfli iteration (ref [3]); citers:
Dubuisson (carded), Carmona k²-tree DFS (carded), Severo et al. vector-id compression (arXiv
2501.10479), Random Edge Coding (arXiv 2305.09705), Cologni–Vigna BvCompZ (webgraph-rs-2026).

**Decision proposed.** experiment (through the m1-16 census row; no separate build).

## vigna-2026-phastr

```yaml
title: "PHastR: Faster Minimal Perfect Hashing with Rotated Layouts"
authors: Sebastiano Vigna
year: 2026
venue: arXiv preprint (cs.DS), v4 17 Nov 2026
arxiv: 2610.17833
record: arxiv:2610.17833 (arXiv API, 2026-11-30: title and sole author confirmed; latest version v4, first published 2026-10-13)
fulltext: https://arxiv.org/abs/2610.17833 (v4)
local: /home/tux/graphlab/papers/ingest-query/2026-vigna-phastr.pdf sha256:035bc106fdbfd160e2f5f6906bf16ac53e612cd38d6b8281c4a3bd3b9ddd0fef
code: crates.io sux 0.15.4 (Apache-2.0 OR MIT), local registry ~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/sux-0.15.4/src/func/phastr/; benchmarks https://github.com/vigna/phastr-bench (not cloned)
read: full
read_parts: [abstract, §1–8, Tables 1–7, Figs. 1–5 (plots as text), proofs of Props. 1–3 skimmed, reference list; code sux src/func/phastr/builder.rs:160–184, 265–310, 585–690, 762–767, stream.rs:25–37, mod.rs:355–390, 564–610, Cargo.toml features]
retrieved: 2026-11-30
area: r5-storage
cites: [beling-2026-phast, grootkoerkamp-2025-ptrhash, pibiri-2024-pthashem, lehmann-2026-mphfsurvey]
cited_by: []
```

**Problem and contract.** An MPHF of the PHast family (fixed-width seeds, slices, bumping to
next levels, Elias–Fano remap) with bit-parallel seed search like PHast+, but with almost no
self-collisions (§1). Static keys; 64-bit hash plus a second hash for bumped keys; duplicates
are detected (§3 "Colliding hashes").

**How it works.** Bucket = hi(h·B), slice start = hi(h·(m−L+1)); the free low half o = lo(h·B)
gives R = 4 independent in-slice offsets ("layouts"), 16 bits each (§3). Seed s: low 2 bits pick
the layout, the rest a rotation j that moves all keys of the bucket by j·T along their "ring"
(slots ≡ base slot mod T), wrapping inside the slice. The used-slot bitmap is stored by residue
class mod T, so a key's ring is one 64-bit word; OR of the cyclically shifted words gives all
free rotations of a layout at once (Fig. 3). Among free rotations the sweep takes the one with
the least sum of log-distances from the bucket origin (table lookup, order-independent); ties go
to the first layout and rotation (§3 "Search"). Buckets enter a 256-wide window in index order;
FIFO queues per bucket size replace the heap. Hashes are bucket-sorted lazily during the sweep
(≤ 256 parts, regions per thread batch, ~150 KB cache parts). Levels after the first rehash once
from (h, h′). Parallel build: chunks separated by gaps of ⌈LB/(m−L+1)⌉+1 buckets; chunks swept
in parallel, then all gaps in parallel (§3 "Parallel construction"). Offline (§6): 16-byte
records (h, h′) spilled to ≤ 16 files by partition; each partition is sorted in memory when
the sweep reaches it; the structure is identical to the in-memory one when the chunks are the
same.

**Results, with their conditions.** Machine: AWS m8a.metal-24xl, one AMD EPYC 9R45, 96 cores,
384 MiB L3 (32 MiB per 8 cores), 384 GiB RAM; Rust "1.100", opt 3, thin LTO, native CPU (§5).
Keys: distinct u64 (index × odd constant ⊕ constant), all methods hashed with GxHash; build
time includes hashing; queries one at a time over consecutive keys, median of 9 rounds of
2·10^6 (§5). 10^9-key builds are a single run.
- Table 3 (10^9 keys): PHastR S=8, L=1024, λ=4.25: 1.942 bits/key, build 42 ns/key (1 t),
  6.2 (8 t), query 15.4 ns. PtrHash compact λ=3.9: 2.143, 125, 23.8, 29.3. PtrHash default
  (2.1.2, λ=3, linear, Vec, single part): 2.990, 405, 399.8, 16.5. PHast S=8: 1.885, 533, 70.9,
  17.1. PHast+ wrap δ=7: 1.939, 113, 17.9, 23.4.
- Table 4: first-level keys cost ~14 ns at 10^9 for all; a bumped key costs +220–260 ns
  (dependent misses into level 2 and the EF remap). PHastR bumps 0.5% (λ=4.25), PHast 1.0%,
  PHast+ wrap 4.2%.
- Table 6 (10^9 keys, S=8, build ns/key by threads 1/8/64/96): PHastR 42.1/6.3/1.9/1.7
  (speedup 22.2 at 64 t); PtrHash compact 125.2/23.6/4.0/3.2; PtrHash default flat ~398.
  Peak RSS with 8 threads 10.6 bytes/key excluding keys (PtrHash not measured).
- §6: offline on 10^9 keys allocates ≤ 0.38 B/key (1 t) and 0.41 (8 t), 46.7 / 15.8 ns/key.
  10^12 keys, 48 threads, r8a.metal-24xl, 16 TB temp on EBS gp3: 9.3 h (33.4 ns/key), peak RSS
  463 GB (0.46 B/key), 1.942 bits/key, query 48.5 ns.
- Table 7 / Prop. 3: with slices of W slots, any placement bumps ≥ ~n/2W keys (0.049% at
  W = 1024); PHastR bumps ~10× that, so ≤ ~0.05 bits/key remain for better searches.
Not counted: batched queries (not a design goal, §5; but sux 0.15.4 has `get_batch` with
prefetch, mod.rs:600–610); string keys (only u64); cold cache.

**Limits.** Only u64 keys in the paper; strings would add hashing cost as in PtrHash Table 2.
The default structure depends on the thread count (§3: "The structure built depends on the
chunks, and thus, by default, on the number of threads"). The paper benchmarks PtrHash in
configurations that do not match PtrHash's paper (default = single part, no streaming), which
makes PtrHash's build look 64× slower at 8 threads. Code checks (sux 0.15.4):
- **Determinism.** `max_sweep_chunks()` = `sweep_chunks.unwrap_or_else(num_threads)`
  (builder.rs:292–294), and `num_threads()` is `rayon::current_num_threads()` (builder.rs:762–
  767). With `sweep_chunks` set, the chunk count is `min(max_chunks, buckets / max(64·gap,
  4096)).max(1)` (builder.rs:670–674): a function of the level geometry only, so the function is
  the same for any pool. The doc remark on `sweep_chunks` (builder.rs:160–184): levels too small
  for that many chunks use fewer chunks "depending only on their size"; each extra chunk costs a
  gap sweep, "on 10⁸ keys with one thread, construction in 16 chunks is about 3% slower than in
  one chunk, and in 64 chunks about 10% slower, using 0.003 more bits per key"; advice: set it to
  the largest thread count you will use. stream.rs:25–37: offline output equals in-memory output
  given the same pool size or a fixed `sweep_chunks`; seed choice depends on the multiset of
  signatures, not their order. I found no RNG in the phastr module.
- `unsafe`: 36 occurrences in src/func/phastr, 675 in sux/src. Licence Apache-2.0 OR MIT.
  Default features pull `rayon`, `flate2` and `zstd` (zstd links C code); they can be disabled.
  Non-optional deps include `tempfile`, `rand`, `rdst`, `crossbeam-channel`, `xxhash-rust`.

**Takeaways for Everygraph.**
1. *Verified numbers.* sota-ingest-query.md § 2.1 rows for PHastR (1.942, 42 / 6.2 at 8 t, 15.4;
   PtrHash compact 2.143, 125 / 23.8, 29.3, Table 3) and "10^12 keys, ≤ 0.46 B/key RSS" (§6) are
   correct. Add: queries are one at a time and on u64 keys only.
2. *Compatibility with deterministic thread-independent parts: yes, by construction.* The
   output is a function of (hash seed, key multiset, chunk count), and the chunk count can be
   fixed from n. Two ways for us: (a) one global PHastR with a chunk count derived from n
   (cost: ≤ 10% build, +0.003 bits/key at 64 chunks); (b) PHastR inside each 2^15-key part
   (slice L shrinks to the smallest power of two > m/2, §3 "Slice length"; parts that small need
   their own level 2 and remap, so most of the space gain is lost). (a) also gives an offline
   mode at < 0.5 B/key, which fits our 4 GiB budget better than 10.6 B/key in memory.
3. *ADR 0008.* Gain over our solver: 2.61 → 1.94 bits/key (−42 MB at 500 M keys, ~0.3% of the
   dictionary) and build 42 vs ~176 ns/key/thread (our 5.69 M keys/s). In the 76.4 s 500 M-key
   build, solving is a few seconds at 16 threads. Not worth a rewrite now; C11 stands.
4. *m2-25.* For 99.5% of keys a PHastR query reads one seed byte and no remap; ours reads a
   part-table row (cache-resident), a pilot and, for ~1% of keys, the remap. Both then need the
   slot → id read. So the DRAM floor of our mapping loop (two random lines per endpoint) is the
   same with either MPHF: changing the MPHF does not fix m2-25.

**Safe claims and do-not-claim.** Safe: "PHastR (S=8, λ=4.25) uses 1.942 bits/key, builds at
42 ns/key on one EPYC 9R45 thread and 6.2 at 8, and answers single queries in 15.4 ns on 10^9
u64 keys (Table 3)"; "its output is thread-independent when the number of sweep chunks is fixed
(§3; sux builder.rs:160–184)". Do not claim: that PHastR is deterministic by default; that it
is faster than PtrHash's *streamed* queries (never compared); that it was measured on strings;
that PtrHash "does not scale" (only its single-part default does not).

**Citation leads.** Vigna, ε-cost sharding, arXiv 2503.18397 (high, part sizing; cited by
PtrHash too); Genuzio, Ottaviano, Vigna, Information and Computation 273:104517 (2020) (offline
bucketing by fixed-point multiply; medium); Groot Koerkamp et al., non-minimal k-perfect
hashing, ESA 2026 LIPIcs 388 20:1–20:23 (medium; local PDF exists); phastr-bench repository
(medium: exact PtrHash settings used).

**Decision proposed.** monitor. Keep our solver (ADR 0008 amended). Revisit with option (a)
only if m2-25 or a 3·10^9-key build shows MPHF solve > ~20% of dictionary wall time (C11), or
the memory budget forces an offline build.

## vortex-2026

```yaml
title: "Vortex: columnar file format and compressed arrays (code and specification card)"
authors: Vortex contributors (SpiralDB, Linux Foundation project)
year: 2026
venue: software
doi: none
record: none (software; no scholarly record; repository metadata)
fulltext: https://github.com/vortex-data/vortex (docs/specs/file-format.md, docs/specs/versioning.md)
local: /home/tux/graphlab/scratch/competitors/vortex
code: https://github.com/vortex-data/vortex @ 9752f88499d23f9928b02aaa5bd4c4cc2f200ba6, 2026-11-30 (Apache-2.0)
read: code
read_parts: [docs/specs/file-format.md, docs/specs/versioning.md, docs/concepts/layouts.md, vortex-file/flatbuffers/vortex-file/footer.fbs, vortex-file/src/segments/writer.rs:85-110, vortex-file/src/writer.rs:950-965, vortex-compressor/src/compressor/sample.rs:25-140, encodings/elias-fano/src/lib.rs:1-40, wasm-test/Cargo.toml, Cargo.toml deps]
retrieved: 2026-11-30
area: r5-storage
cites: [kuschewski-2023-btrblocks, afroozeh-2023-fastlanes, arrow-2026-format]
cited_by: []
```

**Problem and contract.** A columnar file format and a library of compressed in-memory
arrays, in Rust, that canonicalize to Arrow. Read compatibility is promised for frozen
"editions" from crate 0.36.0 and edition `core2025.05.0` (docs/specs/file-format.md:3-9).
Files are written once.

**How it works.** File (file-format.md:33-40): magic `VTXF`, data segments with optional
padding, a postscript (FlatBuffer, at most 65,527 bytes), `u16` version, `u16` postscript
length, magic. The postscript locates the dtype, layout, statistics and footer segments
and up to 16 user metadata segments, each `(offset u64, length u32, alignment exponent
u8)` (footer.fbs:25-53). Reading needs at most two round trips: a 64 KiB tail read covers
the postscript (footer.fbs:8-22). Segment alignment is the alignment of the segment's
first buffer, padded on write (segments/writer.rs:91-108); there is no fixed page
alignment. Segment length is `u32`. The data is a tree of *layouts* (flat, struct,
chunked, dictionary, zoned with statistics; docs/concepts/layouts.md). Arrays use
cascaded encodings chosen by a BtrBlocks-style sampling compressor (`vortex-btrblocks`,
`vortex-compressor`); the sample RNG has a fixed seed "ensuring deterministic compression
output" (sample.rs:40-41, 107). Encodings in the tree include FastLanes bit-packing/FOR/
delta (crate `fastlanes`), ALP, FSST, Pco, Zstd, sparse, run-end, and an Elias–Fano and
unary encoding that is *not* yet in a file edition (encodings/elias-fano/src/lib.rs:15-16).
Compatibility works by wire IDs per edition; a writer can target an older edition
(versioning.md). Embedding Wasm decoders in files is proposed, not implemented
(file-format.md:121-124).

**Results, with their conditions.** None read: the card is about the format and code, not
benchmarks. A `wasm-test` crate builds `vortex` with the `files` feature for
`wasm32-unknown-unknown` (wasm-test/Cargo.toml:1-24), so the file path is meant to work in
wasm; Zstd is a C dependency, behind features (Cargo.toml:299).

**Limits.** No checksum or hash at any level: the write summary carries `// TODO(ngates):
add a checksum` (vortex-file/src/writer.rs:960), and the segment specs have none. No
update or commit protocol: a file is written start to end. Segments are not page-aligned
by rule. `u32` segment length limits a segment to 4 GiB. The API follows semver with
frequent breaking changes; the format promise covers files, not code.

**Takeaways for Everygraph.**
- (a) Container: Vortex confirms the parts `.eg` already has (metadata at a known place,
  open in two reads, per-segment offsets) and lacks the parts `.eg` added (BLAKE3 per
  section, A/B header commit, 4 KiB alignment). Nothing to adopt. Its edition scheme
  (a writer targets an older reader's set of wire IDs) is a cleaner version of `.eg`'s
  required/optional feature bits plus codec values (`eg-container.md` § 10); worth one
  paragraph in m2-36 (format freeze): a writer option "write for format 1.0 readers".
- (b) Property columns: the only mature pure-Rust (Apache-2.0) BtrBlocks/FastLanes
  stack, with a seeded deterministic compressor and canonical decode to Arrow. If `.eg`
  ever adds a compressed column codec, encoding one column as a Vortex array inside a
  section is the cheapest path; the cost is a large dependency and an unstable API.
  Cheapest test: compress the orkut weight and a time column with `vortex-btrblocks`,
  check that two runs give identical bytes, compare size and decode time with raw Arrow.
- Its Elias–Fano encoding shows interest in sorted integer sequences, but it is not in a
  frozen edition: no interop value for `.eg`'s index today.
- (c) Static base plus segments: says nothing (no appends; a table of many files is left
  to table formats).

**Safe claims and do-not-claim.** Safe: "Vortex 2026 files carry no checksum (writer.rs:960)
and no page alignment rule"; "its compressor seeds sampling with a fixed seed for
deterministic output (sample.rs:40)". Do not claim: performance numbers (none read); that
the wasm build covers every encoding; that the Wasm-in-file idea is implemented.

**Citation leads.** BtrBlocks, FastLanes, ALP, FSST, Pco (arXiv 2502.06112), AnyBlox and
F3 (Wasm decoders in files; part A of this bundle), Lance (part A).

**Decision proposed.** monitor — no change to the container; note the edition idea for
m2-36; Vortex is the first candidate if a compressed column codec is ever tested.

## webgraph-rs-2026

```yaml
title: "Code behind Cologni, Vigna — Fast, parallel, and scalable differential graph compression (WAW 2026): webgraph-rs BvCompZ and π codes; colobrodo/webgraph-rs hybrid Huffman"
authors: Davide Cologni, Sebastiano Vigna (paper); webgraph-rs and dsi-bitstream contributors; colobrodo (Huffman repository)
year: 2026
venue: code; paper in Modelling and Mining Networks (WAW 2026), LNCS, pp. 97–111 (closed, see missing entry)
doi: 10.1007/978-3-032-27193-8_7
record: crossref:10.1007/978-3-032-27193-8_7; openalex:W7162667322 (the paper; the card reads the code)
fulltext: none open (Springer paywall; Ca' Foscari IRIS preprint embargoed to 2027-06-30)
local: none
code: >-
  https://github.com/vigna/webgraph-rs @ e143cbc8f08e7f2e2fa3d604544e159c2bb674f9 (2026-11-10, Apache-2.0 OR MIT; equals remote HEAD on 2026-11-30);
  https://github.com/vigna/dsi-bitstream-rs @ 78254418ba56d6eb52ca573dd7e6d63e2696433e (2026-07-23, Apache-2.0 OR MIT);
  https://github.com/colobrodo/webgraph-rs @ a077b530817cac86fe75dbb6c68f3e49a1fa9f61 (2026-02-24, NO licence file, no licence field)
read: code
read_parts: [webgraph/src/graphs/bvgraph/comp/bvcompz.rs:1-280, comp/flags.rs:36-140, comp/impls.rs:250-430, comp/bvcomp.rs:128-150, dsi-bitstream src/codes/pi.rs:1-47, colobrodo README, src/huffman/common.rs, src/utils/integer_data.rs, src/graphs/context_model.rs:1-60, src/graphs/huffman_graph_decoder.rs (signatures), Cargo.toml; paper abstract via search snippets only]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: []
```

**Problem and contract.** Better reference selection and better integer codes for the BV
(WebGraph) format, with parallel compression that scales to Software Heritage (≈50 G nodes,
≈854 G arcs, per the abstract). The output of `BvCompZ` is the ordinary BV format: the
decoder does not change. Lossless; successor lists are sorted sets.

**How it works.** (Code, not paper.)
- `BvCompZ` (bvcompz.rs:28-57): Zuckerli-style selection. For each node of a chunk it
  estimates the bit cost of coding against each of the previous `compression_window` lists
  with a mock encoder (bvcompz.rs:205-245), keeps the best as the parent in a
  maximum-weight forest, then a dynamic program extracts the best subforest whose chains
  respect `max_ref_count`, and pruned references are greedily re-added. Defaults:
  `chunk_size` 10 000 (impls.rs:370), window 16 for BvCompZ (bvcompz.rs:100-105) against 7 for
  `BvComp`, `max_ref_count` 3, `min_interval_length` 4, residuals ζ_3 (flags.rs:43-54). Ties
  keep the nearest reference (bvcompz.rs:239-243), so the choice is deterministic within a
  chunk. Chunks bound memory and allow parallel compression.
- Streamlined π_k codes (dsi-bitstream pi.rs:8-32): Rice code with parameter 2^k of
  ⌊log₂(n+1)⌋, then n+1 without its top bit. Same lengths as Apostolico–Drovandi π codes,
  simpler decode, table-driven for π_2. π_0 = γ, π_1 = ζ_2 in length. Exposed as flags
  PI1–PI4 (flags.rs:98-101). The default residual code is still ζ_3.
- Hybrid Huffman (colobrodo): Zuckerli's hybrid integer scheme. Values < 16 are tokens;
  larger values become a token holding the exponent, the top 2 bits and the low bit, plus raw
  bits (common.rs:30-53). Canonical Huffman with at most 8-bit codewords, up to 256 contexts
  (common.rs:1-7). Context models: one context per BV component, or one context
  (context_model.rs). Not merged into webgraph-rs main: no `.rs` file there mentions Huffman
  (grep, 2026-11-30).

**Results, with their conditions.** Only the abstract is available: compression "up to 15 %
better" than the standard BV compressor, random access "up to 54 % faster" than the Zuckerli
implementation, graphs from 10^5 nodes to over 10^9 nodes plus Software Heritage. Graphs,
machine, threads, codes per row and the baseline settings are unknown. No number here can be
checked. Nothing was built or run.

**Limits.** Paper closed. The 54 % is against Zuckerli (a size-first format), not against BV
or a byte codec. colobrodo's repository has no licence: reading is fine, copying or reusing is
not. All codes are bit-granular: one integer at a time, branchy or table-driven, no SIMD.

**Takeaways for Everygraph.**
- Codec choice: nothing here argues for leaving byte-aligned Stream VByte. The gains are in
  size (≤ 15 % over BV, which is already far smaller than `.eg` on web graphs) and come from
  references, which `.eg` does not have (see `boldi-2004-webgraph`). π and Huffman codes are
  bit codes; their decode cost per integer is the opposite trade-off of ADR 0004.
- Where an idea could go: an optional cold-tier or archive encoding, not the default store.
  If Everygraph ever adds a reference tier, the forest-plus-DP selection with a fixed chunk
  size keeps output independent of thread count (D14) because chunks, not threads, define
  the work.
- Interop: since BvCompZ writes plain BV, an Everygraph BV reader (import path) needs no
  change for these graphs; π codes need a π decoder (dsi-bitstream is Apache-2.0 OR MIT,
  pure Rust).
- Cheapest falsifiable test: compress lj and orkut with webgraph-rs `BvComp` and `BvCompZ`
  (+PI2 residuals) in input and BP order, under an 8 GB scope; report bits/edge with offsets
  and random-access ns/list next to `.eg` in the same harness run. Only then decide whether a
  BV import or cold tier is worth an issue.

**Safe claims and do-not-claim.** Citable from the code (commit e143cbc): `BvCompZ`
selects references with a maximum-weight forest and a dynamic program per chunk of 10,000
nodes, and writes ordinary BV (bvcompz.rs:28-57). From the abstract only: up to 15% better
compression than BV and up to 54% faster random access than Zuckerli. Do not claim: any
number with its graphs, machine or baseline settings (paper closed).

**Citation leads.** Zuckerli, Apostolico–Drovandi π codes, "WebGraph: the
next generation" (queue). Ca' Foscari IRIS preprint after 2027-06-30.

**Decision proposed.** monitor. Re-read when the paper opens (2027-06-30 at the latest) or an
arXiv copy appears; recheck colobrodo's licence before any reuse.

## wei-2016-gorder

```yaml
title: Speedup Graph Processing by Graph Ordering
authors: Hao Wei, Jeffrey Xu Yu, Can Lu, Xuemin Lin
year: 2016
venue: SIGMOD 2016 (Proc. 2016 International Conference on Management of Data), pp. 1813–1828
doi: 10.1145/2882903.2915220
record: crossref:10.1145/2882903.2915220
fulltext: author copy (local PDF; the repository also ships it as paper.pdf)
local: /home/tux/graphlab/papers/storage/2016-wei-gorder.pdf sha256:6cf8931cb081ac7824a7c8e3dbe591712496393e6102c57ac076b2c157b85bb4
code: https://github.com/datourat/Gorder @ 7ccdfe9315641525dd3e4c445b208ad010260dd6 (MIT); clone /home/tux/graphlab/scratch/competitors/Gorder
read: full
read_parts: [§1–5, Algorithms 1–5, Theorems 2.1–3.5, Tables 1–10, Figs. 1, 5–9, Appendix Exp-A–D, Figs. 11–15; code main.cpp:53, Graph.cpp:144–200 (Transform), 415–623 (GorderGreedy), 652– (RCMOrder), UnitHeap.cpp:69–80]
retrieved: 2026-11-30
area: r5-storage
cites: [lim-2014-slashburn, boldi-2011-llp, boldi-2004-webgraph]
cited_by: [lecuyer-2021-gorderreplication, faldu-2019-dbg, koohiesfahani-2021-localityanalysis, balaji-2018-reordering, li-2025-amortized, drescher-2023-boba, zhou-2024-gograph, graphbrew-2026]
```

**Problem and contract.** A vertex order that cuts CPU cache misses for any graph
algorithm, without changing the algorithm or the data structure. Results do not change;
only ids. Objective: maximize F(φ), the sum of S(u, v) over pairs at most w = 5 apart in
the order, with S = common in-neighbours (siblings) + edges between u and v (§2, Eq. 1–3).
NP-hard (Theorem 2.1). Single machine, in RAM, single-threaded ordering.

**How it works.** GO-PQ (Algorithm 2): a greedy best-neighbour heuristic. Start at the
vertex of largest in-degree. Repeatedly append the unplaced vertex with the largest score
against the last w placed vertices. Keys change by ±1 when a vertex enters or leaves the
window (its neighbours and its in-neighbours' out-neighbours). The priority queue is a
"unit heap": a doubly linked list by key plus a head table; lazy updates keep a negative
`update` field and fix the list only on increments or at pop (Algorithms 3–5); 8 billion
updates on Flickr needed only 0.66 billion list moves (§3.3). Out-degree > √n vertices
("huge nodes") are skipped in sibling updates (§3.2; Kendall τ 0.7 against no pruning on
Flickr). Time O(Σ d_out(u)²) (Theorem 3.4); space O(n) plus the graph. 1/(2w)-approximation
(Theorem 3.1).

Code (read): `main.cpp:53` seeds `rand()` with `time(0)`, but the ordering never calls it.
`Graph::Transform` (`Graph.cpp:144`) first renumbers the graph by an RCM-like BFS order
(`RCMOrder`, `Graph.cpp:652`, `std::sort` by degree without a tie rule) and only then runs
`GorderGreedy` (`Graph.cpp:415`). The paper does not mention this RCM pre-pass. The first
vertex is the first of maximal in-degree in id order (strict `>`); heap ties follow list
position. Zero-degree vertices go to the end (`Graph.cpp:623`). So the order is a
deterministic function of the input ids and the libstdc++ `std::sort`, single-threaded.

**Results, with their conditions.** Machine: Core i7-4770 (8 MB L3), 32 GB, g++ 4.9.2.
Kernels single-threaded (Appendix Exp-A adds 4 threads). PR 100 iterations; NQ, PR, Diam
once; others 10 runs, total time. Eight directed graphs, 30 M–1.9 B edges (Table 2).
- Against the original ids (the input order): Fig. 9 shows Gorder faster in 69 of 72
  (graph × kernel) cases against all orders; "best speedup over Original larger than 2"
  (§4 Exp-2). Per-kernel ratios against Original are only in Fig. 9 bars; not read as
  numbers. Readable: Diam (Table 10) twitter Original 48,238 s → Gorder 32,808 s (−32%),
  sd1-arc 50,784 → 30,202 s (−41%), LiveJournal 3,040 → 2,556 s (−16%).
- Cache (Tables 3, 4, 6, 7, perf): PR L1 miss ratio Flickr 52.1% → 37.9%, sd1-arc
  58.4% → 31.5%; L3 references sd1-arc 180.0 B → 79.5 B.
- Ordering time (Table 8–9): LiveJournal 39.5 s, twitter 5,339 s (1.48 h), sd1-arc
  5,665 s (1.57 h); RCM 144 s and DegSort 5.9 s on twitter.
- Not measured: compressed size, memory of the ordering, determinism, multi-threaded
  ordering, input-order sensitivity.

Labelled arithmetic (their numbers). Break-even on twitter for Diam (5,000 SSSP runs):
saved 48,238 − 32,808 = 15,430 s per Diam run, cost 5,339 s → pays in 0.35 of one Diam run.
For a PageRank of 100 iterations it needs the Fig. 9 ratio, not read. Against RCM, which is
nearly as good and takes 144 s, Diam saves 40,730 − 32,808 = 7,922 s per run.

**Limits.** The authors': the ordering is offline; graph updates degrade Gscore without
recomputation (Fig. 15). Ours: (1) "Original" is the input order, the right baseline, but
the per-kernel gains are only in a bar chart; (2) the code's RCM pre-pass means the published
Gorder is "Gorder after RCM", which the paper does not say; (3) Diam is the most favourable
kernel for break-even (≥ 30,000 s runs); (4) no compression measurement; (5) O(Σ d_out²) is
bad for symmetric hub-heavy graphs, the huge-node pruning helps only for out-degree > √n;
(6) single-threaded (koohiesfahani-2021-localityanalysis Table II: 5,697 s on Twitter-MPI,
4,894 s on Friendster, 19–33 GB).

**Takeaways for Everygraph.**
- Not a candidate for the compaction order (m2-24, m1-09): no size evidence, single-threaded
  greedy with a linked-list heap, hours on twitter-scale graphs. m1-09's cheap orders give
  the same kernel shape: BFS order 0.31–0.64 BFS and 0.59 PageRank on Friendster; DBG 0.54
  PageRank on Friendster (m1-09 `results/README.md` kernel table).
- Its score is a useful lens for our kernels: siblings (shared in-neighbours) dominate pull
  PageRank reuse. The log-gap cost (m1-09 gate) measures gaps within one list, which is
  "type I" locality in koohiesfahani-2021-localityanalysis; Gorder targets types II–III.
  The two objectives differ; a store order chosen for size need not be the best for
  kernels.
- Determinism: the code is deterministic for a given input and libstdc++, but its RCM
  sort has no tie rule; a port must add id tie-breaks (D14). Licence MIT; read only.
- Cheapest falsifiable test, if ever wanted: run the clone on lj (39.5 s in the paper)
  under an 8 GB limit, then feed the permutation to m1-09's eval for bits and PageRank A/B.

**Safe claims and do-not-claim.** Safe: on an i7-4770, single thread, Gorder ran Diam 32–41%
faster than the input ids on twitter and sd1-arc (Table 10) and took 1.5 h to compute on
those graphs (Table 9); Gorder beat 9 other orders in 69 of 72 cases in the authors' runs
(Fig. 9). Do not claim: a per-kernel speed-up figure for PR or BFS from this paper (bar
chart only); anything about compression; that the code is the algorithm alone (it runs RCM
first); that the replication found the same ranking (it did not, see
lecuyer-2021-gorderreplication).

**Citation leads.** Then et al. VLDB 2014 (MS-BFS, BFS256); Chierichetti et al. KDD 2009;
Stanton–Kliot KDD 2012 (LDG); Fisher et al. best-neighbour maxTSP heuristic; Ailamaki et
al. VLDB 1999. Citers: parent chase (G).

**Decision proposed.** reject as a storage or compaction order; monitor as a kernel-locality
reference (its objective informs m1-09's choice of kernel benchmarks, not the format).

## wheatman-2024-byo

```yaml
title: "BYO: A Unified Framework for Benchmarking Large-Scale Graph Containers"
authors: Brian Wheatman, Xiaojun Dong, Zheqi Shen, Laxman Dhulipala, Jakub Łącki, Prashant Pandey, Helen Xu
year: 2024
venue: PVLDB 17(9), 2307–2320
doi: 10.14778/3665844.3665859
record: crossref:10.14778/3665844.3665859
fulltext: https://www.vldb.org/pvldb/vol17/p2307-wheatman.pdf (publisher open copy; CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/storage/2024-wheatman-byo.pdf sha256:3aa84f738d7734f140a918c15230e88112eba33af543f1c4bf982114066f7015
code: https://github.com/wheatman/BYO (named in the paper; not cloned, not read)
read: full
read_parts: [§1–7, Tables 1–6, Figs. 2–3, 6, reference list]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus, chen-2023-compressgraph, dhulipala-2019-aspen, dhulipala-2022-pactrees, pandey-2021-terrace, wheatman-2024-cpma]
cited_by: []
```

**Problem and contract.** Measure what the graph *container* alone costs, with the
framework, algorithms, compiler and scheduler fixed. 27 containers (static CSR, compressed
CSR, Aspen, CPAM/PaC-trees, Terrace, SSTGraph, PMA/CPMA, DHB, std/Abseil sets) run the
same 10 GBBS algorithms (BFS, BC, Spanner, LDD, CC, ADS, k-core, coloring, MIS, PR;
Table 2) on 10 symmetrized, unweighted graphs up to 4.2 B edges (Table 3). In-memory only.
Separate test: batch-insert throughput (§6.6, Fig. 3).

**How it works.** A thin translation layer under GBBS. NeighborSet API: per-vertex set with
`map` and `size` (optional early-exit and parallel map, batch insert/delete); GraphContainer
API: `map_neighbors`, `num_vertices` (optional `degree`, `num_edges`, parallel and
early-exit maps) (§4.1–4.2). BYO keeps degrees when the container does not (§4.3). It adds
Terrace's "inline" trick (about 10 neighbours stored next to the vertex pointer; §4.1) to
every set container, and a bit-array dense frontier (§4.4). All compressed containers use
difference coding with byte codes (§3.1, last paragraph); "Compressed CSR" is that
Ligra+/GBBS byte format. Machine: 2 × Xeon Gold 6338, 64 cores / 128 threads, 1 TiB
(§6.2). 3 trials after 1 warm-up (§6.2).

**Results, with their conditions.** Table 5 (time normalized to uncompressed CSR, average
over 100 settings; bytes per edge min/avg/max over the graphs that report space):
- CSR 1.00; 4.1 / 5.1 / 10.6 B/edge. Compressed CSR 1.23 (95th 1.5, max 1.6);
  2.3 / 3.8 / 10.6 B/edge.
- Compressed CPAM 1.37 (max 1.9); 3.4 / 4.5 / 8.9. Compressed Aspen 1.44 (max 2.6);
  3.4 / 5.0 / 12.1. Compressed PMA, one array (CPMA) 1.31 (max 2.2); 3.1 / 5.6 / 17.7.
- Uncompressed dynamic: CPAM+inline 1.11, Aspen+inline 1.14, DHB 1.15, PMA 1.15,
  Terrace 1.20 (max 3.3; 9.3 / 17.7 / 47.8 B/edge), Abseil B-tree+inline 1.22 (max 2.6).
- "Compression does not help performance": compressed CSR, Aspen, PaC-trees and PMA are
  1.1–1.23× slower than their uncompressed versions (§6.5, "Effect of compression").
  Compressed structures use about 2× less space (§6.5, "Space usage").
- Bytes per edge vary 2–10× across graphs for one container; road (avg degree 2) is the
  worst case (§6.5).
- Batch inserts on Twitter (Fig. 3): the one-array PMA is 2–5× faster than the Abseil B-tree
  on large batches; Terrace is about 10× slower than the B-tree; CPAM+inline is 1.15× slower
  than the B-tree (§6.6).
What it counted: kernel time only, warm, all data in RAM. Left out: build/load time,
I/O, cold cache, NUMA placement, input vertex order (not stated; compression ratio depends
on it), weighted graphs, directed graphs, time-to-flat-snapshot for tree containers, and
any base-plus-delta (LSM, segment) container. No SIMD decoder (Stream VByte etc.) is tested.
Table 5's "max" bytes per edge is 10.6 for both CSR and compressed CSR; that looks like a
graph where the offsets dominate, but the paper does not say which graph.

**Limits.** Authors: billions of edges only; compression matters for feasibility at
hundreds of billions (§6.5, end). Ours: one 1 TiB machine with 64 cores and no memory
pressure, so the test cannot show the benefit of compression under a budget. The average
hides per-algorithm effects: Table 6 lists compressed CPAM fastest for k-core on RD and LJ.
Averages are of ratios over mixed graph sizes.

**Takeaways for Everygraph.**
- (c) static base plus segments. BYO is the cleanest evidence on what an updatable
  structure costs against a static array. The best compressed dynamic container is
  1.37/1.23 ≈ 1.11× slower and 4.5/3.8 ≈ 1.2× larger than compressed CSR (Table 5, ratios of
  averages). Uncompressed, the gap is 1.07–1.2×. So the gap is real but small. BYO does not
  test a static base with deltas. It supports this reading: a static compressed base is the
  fastest and smallest form, and a design that keeps nearly all edges in it and merges few
  small runs should stay near the static numbers. It does not prove that; the merge cost
  of k runs per neighbour list is untested. Where: m9-04 experiment (lj, orkut; base 90% +
  1% runs, PageRank and BFS on 1, 2, 4, 11 runs against compacted). Add compressed-CSR-
  versus-runs to that table so the result can be put next to Table 5.
- ADR 0004 (compressed default). BYO measures byte-code compression 1.1–1.23× *slower* in
  RAM (§6.5). Everygraph's Stream VByte with SIMD may differ, but the defensible reason for
  a compressed default is the memory budget, not speed. Cheapest test: lab run of PageRank
  and BFS on orkut, raw CSR tier against compressed, with no memory pressure, 16 threads.
- (a) container: says nothing. (b) property columns: says nothing (unweighted only).
- Determinism: says nothing.
- API: a minimal map + degree + num_edges API is 1.16× slower than the full API on CSR;
  early exit and parallel map matter on skewed graphs (Table 4). This supports a narrow
  `Source` trait with a parallel per-list map.

**Safe claims and do-not-claim.** Safe: "In one framework on one 64-core machine, the
fastest dynamic containers were 1.1–1.4× slower than CSR on 10 GBBS kernels, and byte-code
compression made each container 1.1–1.23× slower and about 2× smaller (BYO, Table 5,
§6.5)." Do not claim: that compression is slower in general (no SIMD codec, no memory
pressure); that base-plus-delta designs were tested; that the numbers hold for weighted
or directed graphs; any per-graph number from Table 5 (only aggregates are given).

**Citation leads.** CPMA (PPoPP 2024, carded: wheatman-2024-cpma); BP-CSR (HPEC 2024,
closed); DHB (SEA 2022); SSTGraph (BigData 2021); VCSR (CCGrid 2022); DGAP (SC 2023).
Citers: "Enabling Efficient Update on Rule-Based Compressed Graph" (PACMMOD 2026, closed
behind an anti-bot wall); DCSR (EDBT 2026); dynamic-graph survey (TKDE 2026).

**Decision proposed.** adopt as the reference numbers for m9-04 and for ADR 0004's
rationale (memory budget, not speed); no format change.

## wheatman-2024-cpma

```yaml
title: "CPMA: An Efficient Batch-Parallel Compressed Set Without Pointers"
authors: Brian Wheatman, Randal Burns, Aydin Buluc, Helen Xu
year: 2024
venue: PPoPP 2024, 348–363
doi: 10.1145/3627535.3638492
arxiv: 2305.05055
record: crossref:10.1145/3627535.3638492
fulltext: https://arxiv.org/abs/2305.05055 (v3, 18 Feb 2024)
local: /home/tux/graphlab/papers/r5-storage/2024-wheatman-cpma.pdf sha256:273f37b7ead06ea081bd22a3a6d80dcd40716eacf9adbdd8f4563499a44c5990
code: not read
read: partial
read_parts: [abstract, §1, §5 opening, §6 (Tables 4–7, Figs. 9–10), §7; §3–4 skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [dhulipala-2022-pactrees, dhulipala-2019-aspen]
cited_by: [wheatman-2024-byo]
```

**Problem and contract.** A compressed, updatable ordered set in one array with gaps (a
Packed Memory Array), with parallel batch insert and delete. F-Graph stores a whole graph
as one CPMA of 64-bit (src << 32 | dst) keys; phased updates, one writer (§6).

**How it works.** Each PMA leaf keeps its first element (head) uncompressed; the rest are
deltas in byte codes. Density bounds count bytes, not elements (§5). Search is a binary
search on heads, then a leaf scan. In F-Graph, delta coding removes the source from all
edges except leaf heads and the first edge of each vertex (§6). Growing factor 1.2×.

**Results, with their conditions.** 64-core Xeon 8375C, 256 GB (AWS), 10 trials after one
warm-up (§6).
- Graph memory (Table 7): Twitter F-Graph 7.63 GB, C-PaC 8.92, Aspen 12.4; Friendster
  13.21 / 14.99 / 22.76. Twitter 7.63 GB over 2.405 G edges ≈ 3.2 B/edge (my division).
  No static CSR baseline in the table.
- Kernels (Fig. 9): 1.2× faster than C-PaC, 1.3× faster than Aspen on PR, CC, BC (PR 1.5×).
- Batch inserts 2× faster than C-PaC and Aspen (Fig. 10).
- In BYO's fixed framework the one-array compressed PMA is 1.31× slower than raw CSR and
  5.6 B/edge on average, against compressed CSR's 1.23× and 3.8 B/edge (BYO Table 5).
Counted: in-memory kernel time. Left out: a static compressed CSR baseline, build time,
weighted graphs.

**Limits.** Authors: key store only (no weights); undirected in practice. Ours: the gaps
of a PMA cost space under a budget; the structure has no persistence.

**Takeaways for Everygraph.**
- (c) The closest dynamic design to Everygraph's base: one flat, delta-coded array with
  uncompressed block heads. Even so, the gaps and per-leaf heads put it about 1.5× above
  static compressed CSR in bytes (BYO Table 5 averages 5.6 vs 3.8; Twitter 3.2 B/edge vs
  GBBS-Diff about 2.2 B/edge from the PaC-tree paper's Fig. 11, different machines). A
  static dense base with immutable runs pays none of the gap space.
- (a), (b), determinism: says nothing (PMA layout depends on insertion history).

**Safe claims and do-not-claim.** Safe: "A compressed PMA graph store used 7.63 GB for
Twitter and ran PR/CC/BC 1.2–1.3× faster than compressed trees (Table 7, Fig. 9)." Do not
claim it matches static compressed CSR; the paper never compares with it.

**Citation leads.** BP-CSR (HPEC 2024, closed); Rewired PMA (De Leo and Boncz).

**Decision proposed.** reject as a store; monitor.

## xu-2024-laconic

```yaml
title: "Improving Graph Compression for Efficient Resource-Constrained Graph Analytics (Laconic)"
authors: Qian Xu, Juan Yang, Feng Zhang, Zheng Chen, Jiawei Guan, Kang Chen, Ju Fan, Youren Shen, Ke Yang, Yu Zhang, Xiaoyong Du
year: 2024
venue: PVLDB 17(9), 2212–2226
doi: 10.14778/3665844.3665852
record: openalex:W4401352035; crossref:10.14778/3665844.3665852
fulltext: https://www.vldb.org/pvldb/vol17/p2212-xu.pdf
local: /home/tux/graphlab/papers/storage/2024-xu-laconic.pdf sha256:791b0abfc31de7ac39757a8e154d8ea760c552dff33f96d557d692e7a1775af4 (text: /home/tux/graphlab/papers/storage/txt/2024-xu-laconic.txt)
code: https://github.com/xuqianmamba/Laconic @ b38f8bfbfeb54ca2e787fe9a4971a2aa00efa1a7 (MIT); clone at /home/tux/graphlab/scratch/competitors/laconic
read: full
read_parts: [§1–7, Tables 1–4, Figs. 1–8 (Fig. 8 read from the page image, p. 2223), README.md, Laconic_parallel/core/compress.h, Laconic_parallel/core/filter.h, Encoding&Apps/bfs_reorder.py, Encoding&Apps/gen_csr.py, benchmarks/ listing]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph, brisaboa-2009-k2trees, chen-2023-compressgraph]
cited_by: []
```

**Problem and contract.** Laconic is a lossless, rule-based ("grammar") compressor for adjacency
lists. It targets kernels that run on the compressed form with less peak memory and a shorter
compression time than CompressGraph (chen-2023-compressgraph) and Ligra+. The output is a CSR in
which the first |V| rows are real vertices and the next rows are binary rules (virtual vertices).
A kernel sees each rule as a vertex whose out-list expands to a pair of symbols. Expansion is exact
(proof of unique leftmost derivation, §4.3.4). The paper does not say how each kernel treats
rule vertices. It refers to CompressGraph for that (§2.1, "More details can be found in [20]").
The kernels are CC, BC, triangle counting, SSSP and PR (§5.1). The paper states no approximation.
It states no result-equality test either.

**How it works.** (1) Memory-aware slicing (§4.2): it cuts the CSR by source id into batches (default
10, 100 for the 360 GB graphs), so that O(|V_sub|·|V| + |E_sub|) ≤ M (Lemma 1). (2) Parallel
binary-rule mining (§4.3, Alg. 1): each round hashes every adjacent pair (a[i], a[i+1]) inside each
list into one of 40 buckets (`thread_num = 40`, `compress.h:24`). It counts the pairs and keeps
those with frequency ≥ 4 or 5 (`threshold`, `compress.h:24,40`). Then it replaces the pairs greedily
from left to right in each list (`compress.h:77–101`). It runs 3 rounds, so rules nest to depth 3
(`compress_rate = 3`, `compress.h:150`). (3) Rare-rule filter: a rule is expanded back when
(freq−1)(len−1)−1 ≤ threshold (`filter.h:25`). (4) Locality recovery (§4.4): a BFS relabels all
ids, real and rule, to cut the "log gap". The released script is a Python DFS stack over the whole
graph (`Encoding&Apps/bfs_reorder.py`). So the output ids are a permutation of the input ids.
(5) Delta + byte coding with Ligra+ (§4.4.1). The paper does not specify the code. The README says
"built on top of Ligra+". The kernel code is not in the repository: `Encoding&Apps/ligra` is a
gitlink to commit 7755d95 with no `.gitmodules` file, so it cannot be fetched.

**Results, with their conditions.** Machine: i7-12700K (12 cores, 20 threads), 128 GB; for uk-2014
and clueweb12, a Xeon Gold 6230 (40 cores, 80 threads), 600 GB (the README says 300 GB). The paper
does not state the thread count per run. *All 12 datasets are web graphs or host graphs*
(Table 1). There is no social graph and no graph with random-like ids. Compression ratio
(original adjacency-list size / compressed size, Table 3): Laconic 3.15 (BerkStan) to 16.30
(uk-2014), mean 7.29. On the same graphs CompressGraph gives a mean of 4.61 and Ligra+ 2.95. The
"original size" is about 7.6–8 bytes per edge (uk-2007-05: 28.65 GB for 3.74 G edges). So the ratios
inflate against 32-bit CSR by about 2×. In bits per edge, Laconic averages 4.17 and WebGraph 3.04
(§5.7, CC only). Rule-stage compression time (Table 4, PFT=5, 3 rounds): uk-2007-05 190.62 s
vs CompressGraph 690.43 s and Ligra+ 605.03 s; sk-2005 68.19 s; gsh-2015-host 183.03 s. Table 4
leaves out the BFS reorder (Python) and the encoding stage. Peak memory over compression plus
processing (Table 2): uk-2007-05 24.86 GB vs original 28.65 GB; gsh-2015-host 29.48 GB vs 13.94 GB;
in-2004 314 MB vs 153 MB. The mean is 1.32× the original size (§5.2). So the peak is often *above*
the raw graph. Kernel speed-up (Fig. 8, vs Ligra+ on compressed input, compression excluded,
§5.5–5.6: "we store the intermediate results… and conduct several tasks on them"): mean 2.13×
(§5.6). The range read from Fig. 8 is about 0.5–6.5×. Triangle and SSSP gain the most. CC is near
1× or below on several graphs (UK, SK, IT). The baseline is Ligra+, not raw-CSR Ligra. The paper
reports no raw-CSR run time.

**Limits.** Authors: subgraph size trades compression ratio against peak memory (§5.3). Ours: (a) no
evidence for social graphs. The method relies on repeated adjacent pairs, which need locality
and the copy property. (b) Thread-dependent constants: the 40 hash buckets fix the rule set, but
rule ids come from `absl::flat_hash_map` iteration order (`compress.h:51`). So ids may differ
between runs. The rule *set* and the replacements are deterministic. (c) Each thread reserves
hash tables for 80 M + 40 M slots (`compress.h:153`). This does not match the claim of a bounded
budget. We did not measure the RSS. (d) The relabelling permutes the result ids. (e) We cannot
reproduce the kernels, because the app code is missing.
Break-even (our arithmetic from paper numbers): N = T_c / (T_base·(1 − 1/s)). For uk-2007-05,
T_c = 190.62 s (rule stage only) and s = 2.13 (mean). So N ≤ 1 only if a Ligra+ kernel run takes
≥ 360 s. For CC (s ≈ 1 in Fig. 8) the compression never pays back. The paper gives no absolute
kernel times. So N per kernel cannot be computed from the paper.

**Takeaways for Everygraph.** (1) A rule tier would be a new storage variant plus a rule-aware
version of each kernel (ADR level, not a codec swap). It helps only on web-like graphs with locality.
None of our current targets (lj, orkut, twitter, Friendster in input order) is tested anywhere.
(2) Composition with gap coding is real but costly: rules break gaps. Laconic needs a whole-graph
relabelling to recover them, and still ends at 4.17 bpe vs WebGraph 3.04. (3) Determinism (D14):
pre-aggregation through rules changes the float summation order. PageRank results would then differ
bit-wise between a rule tier and the plain tier. If the planner picks the tier by memory budget,
D14 breaks unless rule use is fixed per dataset. (4) Pure Rust and wasm are feasible (hash maps,
arrays). There is nothing to reuse: the code is MIT but C++/Python and incomplete. Cheapest falsifiable
test: one pass over twitter-sym and Friendster .eg lists that counts adjacent pairs with frequency
≥ 16 and sums the edges a single round would remove. If that is under 15% of entries, drop the idea
for social graphs.

**Safe claims and do-not-claim.** Citable, with conditions (i7-12700K or Xeon Gold 6230;
12 web or host graphs; compression excluded from speed-ups): mean compression ratio 7.29
against CompressGraph 4.61 and Ligra+ 2.95, over an adjacency list of about 7.6–8 bytes per
edge (Table 3); rule-stage time on uk-2007-05 190.62 s against CompressGraph 690.43 s
(Table 4); mean peak memory 1.32× the original graph (§5.2); mean kernel speed-up 2.13×
against Ligra+ (§5.6). Do not claim: a bounded memory budget, gains against raw CSR,
results on social graphs, or reproducible kernels (app code missing).

**Citation leads.** TADOC (PVLDB 2018, 10.14778/3236187.3236203);
CompressGraph citers in the queue.

**Decision proposed.** monitor. The evidence covers web graphs only. The compressed peak memory is
often above the raw graph. Speed-ups are vs Ligra+ with compression excluded. The kernel code is
unpublished. Revisit only if the pair-count test shows more than 25% reduction on our social graphs.

## yang-2025-compactrep

```yaml
title: "Space-Efficient Compact Representations for Graph Analytics"
authors: Boyu Yang, Lingfei Zheng, Xiang Lian, Weiguo Zheng
year: 2025
venue: ICDE 2025, pp. 3411–3424
doi: 10.1109/ICDE65448.2025.00255
record: crossref:10.1109/ICDE65448.2025.00255
fulltext: owner download (IEEE Xplore, Sapienza licence), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-yang-compactrep.pdf sha256:d528b1a9c69af17300564786a787a55e51ab4f328764537ec68848c306b793b8
code: https://github.com/Byy-0024/CompGraphRep (not cloned)
read: full
read_parts: [§I–VII, Lemmas 1–6, Theorems 1–4, Algs. 1–2, Tables I–V, Fig. 4 text]
retrieved: 2026-12-01
area: r5-storage
cites: [boldi-2004-webgraph, chen-2023-compressgraph, besta-2018-compressionsurvey, brisaboa-2009-k2trees]
cited_by: []
```

**Problem and contract.** Undirected, unweighted graphs. Two representations that need no
decoding: UI (every maximal run of consecutive ids as a [left, right] pair) and HVI (runs of
width ≥ 2 as pairs, single ids as is; 32-bit elements, top two bits mark boundaries). Size is
given relative to the plain adjacency list ("compactness").

**How it works.** Size of UI under an order φ is 4m − 2·Σ|N(φ⁻¹(i)) ∩ N(φ⁻¹(i+1))| (Lemma 2):
consecutive ids with shared neighbours make runs. Minimising it is Max-Hamiltonian-path on
the complete graph weighted by common-neighbour counts (Theorem 1, NP-hard). Method: keep the
k heaviest weights per vertex (O(kn) edges, Theorems 3–4 give approximation ratios), estimate
weights by length-2 random walks (Alg. 2), then run a Max-HPP heuristic (Greedy, matching,
Serdyukov). Kernels replace neighbour loops by run loops; intersection as in Roaring.

**Results, with their conditions.** Xeon E5-2640, 220 GB, RTX A6000. 15 graphs (Table II),
mostly web, scientific and brain graphs; social: Catster (avg degree 73), LiveJournal; LDBC:
Wiki-Talk, Datagen.
- Average compactness, native order: UI 78.26%, HVI 49.58%; Greedy order: UI 54.68%, HVI
  35.42% (Table III). The averages are carried by web and dense graphs (Uk-2005 2.71%, TSOPF
  0.87%).
- **Social and LDBC graphs gain little** (Table III, HVI with Greedy): LiveJournal 80.98%
  (native 91.56%), Wiki-Talk 83.48% (native 79.85% is better), Datagen 85.41%. On
  LiveJournal the structural compressors do no better: CompressGraph keeps 89.12% and VMiner
  92.68% of the adjacency list.
- Edge dropping is needed: without it the weight graph grows 33× (Bnu) to 1.6 × 10⁶× (Ip,
  25 TB) (Table IV).
- Speed-ups of HVI over CSR are in bar charts only (Fig. 4); greedy order over native order
  up to 10.44× (CPU) per domain (Table V). Reorder and construction times are "in the
  repository", not in the paper.

**Limits.** Sizes count 32-bit elements, so HVI on LiveJournal (81% of 32 bits ≈ 26 bits per
entry, arithmetic) is far above our codec 0 (15–18 bits per entry, synthesis § 5). No reorder
time in the paper. Undirected only.

**Takeaways for Everygraph.** One new fact for synthesis § 3: the first measured rule-based
(CompressGraph) and biclique (VMiner) sizes on a social graph, LiveJournal, are 89% and 93% of
the adjacency list (Table III). That is far below the 25% threshold § 3 set for revisiting
computational compression. Interval runs (WebGraph's intervals) also give little on social
graphs; our gap codec already exploits the same runs at a lower cost.

**Safe claims and do-not-claim.** Safe: on LiveJournal, CompressGraph kept 89.12% and VMiner
92.68% of the adjacency list's entries, and the best HVI order 80.98% (Table III, ICDE 2025).
Do not claim: HVI speed-ups (bars only) or reorder times (not in the paper).

**Citation leads.** VMiner (biclique virtual nodes); the CompGraphRep repository for times.

**Decision proposed.** reject as a representation; the LiveJournal numbers close the § 3
question for social graphs (monitor only for web graphs).

## yu-2024-lsmgraph

```yaml
title: "LSMGraph: A High-Performance Dynamic Graph Storage System with Multi-Level CSR"
authors: Song Yu, Shufeng Gong, Qian Tao, Sijie Shen, Yanfeng Zhang, Wenyuan Yu, Pengxi Liu, Zhixin Zhang, Hongfu Li, Xiaojian Luo, Ge Yu, Jingren Zhou
year: 2024
venue: Proceedings of the ACM on Management of Data 2(6) (SIGMOD 2024), Article 243
doi: 10.1145/3698818
arxiv: 2411.06392
record: crossref:10.1145/3698818
fulltext: https://arxiv.org/abs/2411.06392v2
local: /home/tux/graphlab/papers/dynamic/2024-yu-lsmgraph.pdf sha256:31244be9caf373de6ecea2623d4813a47c6566f6584ef437ce266cc09828f9be
code: none named in the paper
read: full
read_parts: [pp. 243:1-243:24: §§1-7, Tables 1-3, Figs. 5-18 (Fig. 14 read off the page image, p. 21)]
retrieved: 2026-11-30
area: r5-storage
cites: [fuchs-2022-sortledton]
cited_by: []
```

**Problem and contract.** A disk-based (SSD) dynamic graph store that ingests edge inserts
and deletes and serves analytics on consistent snapshots under a memory limit (§1). It
combines an LSM tree's levels with a CSR per level.

**How it works.**
- *MemGraph* (§4.1, Fig. 5): a hash map from vertex to its edges; low-degree vertices get
  fixed segments of a shared edge array in arrival order, high-degree vertices a skip list.
  64 MB, two buffers alternate (§5.1).
- *Multi-level CSR* (§4.2.1): flushes go to L0 as whole CSR files; each level Li (i > 0)
  holds one CSR split into vertex-range segment files, capacity x10 per level (T = 10), at
  most 5 levels (§5.1). Each vertex's edges at a level sit in one segment; a hub may get a
  segment of its own. Compaction merges one segment of Li with the overlapping segments of
  Li+1 (partial leveling) by a k-way merge on (src, dst) (Fig. 7).
- *File format* (Fig. 6): per CSR segment, an edge file (header with counts, min/max src,
  creation time; a Bloom filter; sparse `<src, offset>` pairs; edge bodies
  `<dst, ts, offset into property file, delete marker>`) and a separate property file.
  Properties are stored as strings (§5.1). No compression.
- *Multi-level index* (§4.2.2, Fig. 8): per vertex, the first L0 file id plus two
  `(file, offset)` slots; more positions spill to 4 KiB pages per range of 1,024 vertices.
  It is updated in place and not persisted; after a crash it is rebuilt from the edge
  offsets in the CSR files (p. 243:13).
- *Versions* (§4.3): a version chain for MemGraph and L0 only; for deeper levels, the index
  itself is the version, with a per-vertex "minimum readable L0 file id"; snapshots filter
  edges by a per-edge timestamp.

**Results, with their conditions.** AliCloud ecs.i2.4xlarge, 16 vCPU, 128 GB limited to
16 GB by cgroup, 2 SSDs at about 500 MB/s; 8-byte vertex ids; 16 threads, half for
compaction in write tests; IT-2004, UK-2007, Twitter, Friendster (1.1-3.3 B edges,
Table 3); 80% loaded first, the rest inserted in random order (§5.1).
- Insert throughput: 2.85x LLAMA, 11.6x RocksDB, 50.6x LiveGraph (§5.2, Fig. 10).
- Analytics: 3.1x LLAMA, 30.8x RocksDB, 24.4x LiveGraph, 6.6x MBFGraph on average
  (§5.3, Fig. 12).
- Disk space (Fig. 14, read off the bar chart, approximate): about 70 GB for UK-2007
  (3.3 B edges) and 55 GB for Friendster (2.6 B edges), so roughly 21 B/edge, against
  50 GB and 39 GB for the 8-byte-id binary input (Table 3). RocksDB, with compression, is
  smallest (§5.4).
- Multi-level index against file-range lookup: fewer bytes read and shorter time on IT
  (Fig. 16); 1.05-1.32x over Bloom filters (Fig. 17).
What it counted and left out: no static CSR baseline, compressed or not, so the read cost of
levels against one compacted CSR is not measured. No run-count sweep. LLAMA ran with a 40 s
snapshot interval, not its default (§5.1). RocksDB ran without WAL; LSMGraph's own
durability (WAL, fsync) is not described. Compaction runs in the background, so the run
layout at query time depends on timing.

**Limits.** Authors: deletes need a lookup first (§5.2). Ours: many files per graph (edge
file and property file per segment, a vertex file, plus an in-memory index); no
compression; 21 B/edge on disk is about 8-10x the `.eg` base. Per-edge timestamps serve
snapshot isolation, which Everygraph does not need inside a committed file.

**Takeaways for Everygraph.**
(a) Container: LSMGraph does not persist to a single file and has no integrity hashes. Its
one container lesson: the per-vertex run index is derived data that can be rebuilt from
the runs; `.eg` can likewise store run indexes as ordinary sections and rebuild them on
`compact` or `verify`. (b) Property columns: properties live in a separate file reached by
an offset per edge, the "cold column behind an edge id" layout, here for every property.
(c) Base plus segments: the closest published design to m9-04. Parameters already quoted
in m9-04 (T = 10, <= 5 levels, 64 MB buffer) are correct per §5.1. Three details m9-04 can
take: segments split by vertex range with each node's list in one segment per level, so a
read touches at most one place per level; partial merges of one segment instead of a whole
level; a per-node "where are my runs" index so a scan skips runs that hold nothing for the
node (Figs. 8, 16). One detail m9-04 must not take: background, timing-driven compaction.
Everygraph needs results independent of how runs were merged (m9-11); merges should be
explicit commits that are pure functions of their inputs. Cheapest test: the m9-04
experiment (base 90% + 10 runs of 1%, PR and BFS on 1-11 runs vs compacted) plus a variant
with a per-node run bitmap, to measure what the multi-level index buys over a plain union.

**Safe claims and do-not-claim.** Safe: "LSMGraph stores each LSM level as a CSR split into
vertex-range segments, with T = 10 and at most 5 levels, and reports 2.9x LLAMA's insert
throughput and 3.1x its analytics speed on 1-3 B-edge graphs under 16 GB (Yu et al. 2024,
§5.1, Figs. 10, 12)". Do not claim it is single-file, compressed, durable by default, or
that its read amplification against a compacted CSR was measured (it was not).

**Citation leads.** LLAMA (Macko et al., ICDE 2015); GraphSSD (ISCA 2019); MBFGraph;
Bentley-Saxe transformation (refs. [20, 71] there); Chucky and SlimDB for level-locating
filters (§6); Spruce (SIGMOD 2024, ref. [74]) for vertex-grained buffers; citers 2025-2026
(pending, OpenAlex budget spent).

**Decision proposed.** experiment within m9-04: adopt vertex-range segmentation per level
and a per-node run index as candidates; reject background compaction.

## zeng-2023-columnar

```yaml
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
```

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

## zeng-2025-f3

```yaml
title: "F3: The Open-Source Data File Format for the Future"
authors: Xinyu Zeng, Ruijun Meng, Martin Prammer, Wes McKinney, Jignesh M. Patel, Andrew Pavlo, Huanchen Zhang
year: 2025
venue: Proceedings of the ACM on Management of Data 3(4) (SIGMOD), Article 245
doi: 10.1145/3749163
record: crossref:10.1145/3749163
fulltext: https://doi.org/10.1145/3749163 (open access, CC BY 4.0)
local: /home/tux/graphlab/papers/ingest-query/2025-zeng-f3.pdf sha256:fdc1d725ca74eb369eae4d9c78a227d6ec4ba2259d7e9f6ce7d9f2f110ef7fc0
code: https://github.com/future-file-format (not cloned; nothing to reuse)
read: full
read_parts: [§1-9 (pp. 245:1-245:24), Listing 1, Figs 1-17, Tables 1-3, references]
retrieved: 2026-11-30
area: r5-storage
cites: [zeng-2023-columnar, arrow-2026-format]
cited_by: []
```

**Problem and contract.** A columnar file format meant to stay readable as encodings
change. Three parts are specified: the metadata, the physical grouping of encoded data,
and a decoding API that is independent of the encoding (§1). Every file can carry the
WebAssembly (Wasm) binary of each decoder it uses, so an old reader can decode a new
encoding (§6.2). Write-once files; random access and updates are named as needs (§1) but
updates are not addressed.

**How it works.**
- Layout (§3, Fig. 2): PAX row groups as logical partitions only; physical *IOUnits*
  (default 8 MB, sized for S3) flushed per column when full, so the writer never buffers a
  whole row group (§5.1, Fig. 4); each IOUnit holds *EncUnits*, opaque byte buffers that
  are the unit of decoding. Built-in encodings are Vortex's (BtrBlocks/FastLanes cascades,
  >15 schemes); no block compression by default (§5.1).
- Metadata (§4, Fig. 3, pp. 245:6-7): OptData (key-value; Wasm binaries, room for indexes
  and filters), ColMetadata (one FlatBuffer per column per row group with IOUnit offsets,
  sizes, dictionary kind and EncUnit metadata; no in-place page headers), Footer (a
  FlatBuffer directory: schema, offsets, shared-dictionary table), Postscript (sizes of
  ColMetadata and Footer, a checksum of everything before the Postscript, version).
  Optional per-IOUnit checksums are kept in the IOUnit metadata so one unit can be
  verified without reading the file (§4, p. 245:7). The checksum algorithm is not named.
- Dictionary scope is per IOUnit: none, local, or shared by id across IOUnits and even
  across columns (§5.2, Fig. 6).
- Nested data: Arrow's length-and-presence model (§5.3).
- Decoding API (Listing 1, §6.1): `check`, `init(bytes, kwargs)`, `decode() ->
  Option<ArrayRef>`; output is always Arrow arrays.
- Wasm (§6.2-6.4): writer compiles each decoder to Wasm and stores it in OptData; reader
  uses native code when the encoding id and semantic version match, else the embedded
  Wasm (Wasmtime, AOT, instance pool with static memory). Input EncUnit bytes are copied
  into guest memory; output Arrow buffers are passed out zero-copy as "BufferViews" whose
  deallocator calls back into Wasm (Fig. 8). A reader that itself runs in Wasm (browser)
  cannot run the embedded decoders yet (§6.5).

**Results, with their conditions.** 2x Xeon Platinum 8474C, 1 TB RAM, Intel P5620 NVMe;
OS page cache cleared before scans; mean of 5 runs; default settings of each format;
F3 prototype in nightly Rust; Parquet-rs 53.2, ORC C++ 2.1.1, Lance 0.20, Vortex 0.21,
Nimble a135e2f (§7.1).
- Metadata for 10 of N float columns, 64K rows: linear in N for every format; FlatBuffer
  *verification* makes FlatBuffer formats slower than Nimble's hand-written metadata;
  with verification off F3 is fastest; ~10 ms at thousands of columns, an order of
  magnitude below Parquet (§7.2, Fig. 9).
- Compression ratio slightly worse than Parquet (no block compression), scan throughput
  equal or better (§7.3, Fig. 10a-b; values in figures only).
- Random access to one row (10 rows, mean latency): Lance fastest because it has no
  cascades; F3 second; Parquet slowest (§7.4, Fig. 10c).
- Write memory: Parquet grows with row-group size, ~2 GB at 1M rows on LAION with 768-d
  embeddings; F3 and Lance flat (§7.5, Fig. 11).
- Wasm vs native decode: 15-35 % slower for int and float, up to 46 % for strings
  (memcpy into guest) (Fig. 13); end-to-end scan 9.6-29 % slower (Fig. 15); extension
  decoders are tens of KB, the built-in Vortex Wasm is about 1 MB after zstd, and its
  AOT compile time is "relatively high" (Fig. 14, §7.7).
- Per-IOUnit checksum overhead is "negligible" (§7.8, Fig. 17); no numbers in text, no
  algorithm, no failure injected.
- Left out: cold Wasm startup in the scans (AOT done before); browsers; a reader built
  for wasm32; durability or crash behaviour; how many rows a random access reads; any
  test of checksum detection.

**Limits.** Prototype; the authors' own benchmark data (core, bi, ... from
zeng-2023-columnar); figures without tables. The Wasm sandbox is a security claim, not a
verified one (side channels named in §6.5). The "Wasm is always readable" argument relies
on the decoding API and the Wasm runtime staying stable (§6.5).

**Takeaways for Everygraph.**
- (a) Container. F3's metadata design converges with `.eg`: metadata separate from data,
  a directory that lets a reader fetch one column's metadata only, and hashes per unit
  next to a whole-file hash. `.eg` goes further in two ways F3 does not cover: hashes are
  held by the parent (TOC holds section hashes, header holds the TOC hash) and the file
  is updatable by an A/B header commit; F3 is write-once with a trailing Postscript.
  §7.2 has one concrete lesson: FlatBuffer verification is a real cost at open. Each
  `.eg` column section is an Arrow IPC file with a FlatBuffer footer that arrow-rs
  verifies; the `.eg` TOC itself is a fixed-width table and needs none. Cheapest test:
  time opening 1 of 10,000 property columns of one `.eg` and count bytes read.
  Deterministic bytes: F3 says nothing; its Wasm decoders are deterministic functions
  but the paper does not discuss float NaN handling in Wasm.
- Embedded Wasm decoders: reject for `.eg`. Everygraph owns both writer and reader, has
  one encoding set specified in `docs/spec/`, and its core already builds for wasm32;
  F3's reader cannot run embedded Wasm when it is itself Wasm (§6.5), which is exactly
  Everygraph's browser case. It would add a Wasm runtime and compiler (Wasmtime in F3) to a
  pure-Rust core and a code-execution surface to file opening. The real lesson
  is the version rule (§6.4): an encoding id plus a semantic version per unit, which
  `.eg` covers with section `kind`, `codec` and feature bits (eg-container § 5, § 10).
- (b) Property columns. F3 stores encoded EncUnits and *decodes to* Arrow; `.eg` stores
  Arrow buffers and decodes nothing. F3 shows the price of decoding (random access needs
  a cascade decode, Lance beats F3 there, §7.4) and the price of not decoding (larger
  files: its Fig. 10a reports file size over in-memory Arrow size well below 1 for most
  datasets). For Everygraph the choice stays: raw Arrow for hot, fixed-width columns
  aligned with the adjacency (mmap, zero decode, deterministic); a cascade codec could be
  a later `codec` value for cold columns, measured first.
- (c) Static base plus segments: says nothing. Per-IOUnit flush (§5.1) is a write-memory
  idea that `.eg` already has through 2^26-row batches.

**Safe claims and do-not-claim.** Safe: "F3 embeds Wasm decoders in each file; in the
authors' tests Wasm decoding was 15-46 % slower than native per kernel and 9.6-29 %
slower end to end (Figs 13, 15)"; "F3 keeps a checksum over the data before its
Postscript and optional per-IOUnit checksums (§4)"; "FlatBuffer verification dominated
metadata cost in their wide-table test (§7.2)". Do not claim: that per-unit checksums
were shown to detect corruption (no injection test); that F3 handles updates or crashes;
that the Wasm path works in browsers (it does not yet, §6.5); exact ratios read off
Fig. 10.

**Citation leads.** Prammer et al., CIDR 2025 (functional decomposition of formats);
NULLS! (Zeng et al., DaMoN 2024, null representation; relevant to validity bitmaps);
Liu et al., PVLDB 16(11) 2023 (open formats deep dive); Bullion (arXiv 2404.08901); LeCo
(PACMMOD 2024); Mukhtarov 2024 thesis (nested encodings in FastLanes); Apache TsFile
(PVLDB 17(12)); Vortex (code). AnyBlox (gienieczko-2025-anyblox) is a parallel design.

**Decision proposed.** reject (embedded Wasm decoders) / monitor (metadata layout).
Nothing to adopt now; one cheap measurement (open cost of one column's Arrow footer) is
worth running when wide property tables arrive.

## zhang-2017-cagra

```yaml
title: "Making Caches Work for Graph Analytics (Cagra); arXiv v2 title: Optimizing Cache Performance for Graph Analytics"
authors: Yunming Zhang, Vladimir Kiriansky, Charith Mendis, Matei Zaharia, Saman Amarasinghe
year: 2017
venue: IEEE BigData 2017, pp. 293–302
doi: 10.1109/BigData.2017.8257937
arxiv: 1608.01362
record: crossref:10.1109/bigdata.2017.8257937; arxiv:1608.01362v4
fulltext: https://arxiv.org/abs/1608.01362v2 (the local copy is v2, 5 Aug 2016; the published version is v4)
local: /home/tux/graphlab/papers/storage/2017-zhang-cagra.pdf sha256:d845137a5491684c2cf1b48f660fb20098697e347b4a68a9050e865947c5719f
code: not read
read: full
read_parts: [§1–8 of arXiv v2, Algorithm 1, Propositions 1–2, Tables 1–9, Figs. 1–11 captions]
retrieved: 2026-11-30
area: r5-storage
cites: [shun-2015-ligraplus]
cited_by: [balaji-2018-reordering, faldu-2019-dbg, drescher-2023-boba, mehrotra-2024-graphbenchsok]
```

**Problem and contract.** Cut DRAM stalls of pull-style kernels (PageRank, collaborative
filtering, betweenness, BFS) on one multicore machine, with almost no extra instructions.
Two techniques: a degree-based vertex reordering and "CSR segmenting" (a cache-sized 1-D
partition of the source vertices). Exact results (associative, commutative aggregation).

**How it works.** Reordering (§3): parallel sort of vertices by out-degree, relabel, rebuild
CSR; Proposition 2 proves degree order optimal within a cache set under an independent
access model. For Twitter they use a *stable* sort on ⌊outdegree/10⌋ so that cold
vertices keep the input order and its community locality (§3, "Interactions with other
graph orderings"). This is in effect a coarse degree grouping (the DBG family). Needs
work-estimating load balance afterwards because hubs cluster. Segmenting (§4): split
sources into LLC-sized segments (30 MB → 4 M doubles); one CSR per segment; process
segments in turn with all threads; merge per-segment sparse partial vectors in L1-sized
blocks. Expansion factor q (merges per vertex) < 5 on their graphs; random ids make q much
worse (Fig. 7).

**Results, with their conditions.** 2× 12-core Xeon (48 SMT threads), 30 MB LLC per socket,
Cilk Plus (§6). Graphs: LiveJournal, Twitter, RMAT27, Netflix variants (Table 1). Gains
are given against GraphMat and Ligra, i.e. framework plus order together; up to 4.3× for
PageRank over GraphMat (Table 2, Fig. 1). Reordering alone: "less effective for
LiveJournal and Twitter because they are already in BFS based order" (§6.3); gains are
larger on RMAT (synthetic, no locality) and on a randomised Twitter. Preprocessing (Table
9): degree reorder 0.1 s (LiveJournal), 0.5 s (Twitter), 1.4 s (RMAT27); segment build 0.2,
0.48, 3.8 s; plain CSR build 12.7, 6.3, 39.3 s. Break-even given by the authors (§6.6):
RMAT27, 1.41 s reorder saves 0.68 s per PageRank iteration (1.63 → 0.95 s), so ≈ 2.1
iterations (our division); Twitter BC: 0.50 s saves 0.29 s per iteration ≈ 1.7
iterations. Hilbert-order PageRank variants are 3× slower than segmenting at 12 cores
(Fig. 10). No compression results.

**Limits.** Authors: reordering needs load balancing; gains shrink on graphs that already
have a good order. Ours: (a) the per-graph split of "reorder" and "segment" gains is only
in Fig. 8 (plot); the strong numbers mix framework, segmenting and order. (b) Degree sort
breaks gap locality: it scatters neighbours by degree (DBG and Balaji–Lucia make the same
point); the coarse stable variant keeps cold vertices in order. (c) Deterministic only with
a stable sort (they use one for Twitter); a plain parallel sort is not.

**Takeaways for Everygraph.**
- Segmenting, not reordering, is the transferable idea: it is a kernel-side tiling that
  works with any stored order and needs no permutation of the `.eg` ids. It belongs in the
  edge-map / PageRank kernel design (`m3`-era kernel issues; production PageRank #218),
  not in r5-storage. Cheapest test: in the m1-09 proof PageRank, add a segmented pull with
  4 M-vertex segments on Friendster (raw CSR) and compare with the input order and with
  `dbg`; interleaved A/B, 16 threads, MemoryMax=24G.
- For ordering: Cagra's stable coarse degree sort equals m1-09's `dbg` arm in spirit.
  m1-09 found `dbg` helps PageRank on Friendster (0.54) but not size on lj (+2.5%). No new
  arm needed.

**Safe claims and do-not-claim.** Safe: a stable coarse out-degree sort took 0.1–1.4 s on
LiveJournal, Twitter and RMAT27 and paid back in about two PageRank iterations on RMAT27
(Table 9, §6.6); the authors say reordering gives less on LiveJournal and Twitter because
their input order is already BFS-like (§6.3). Do not claim: "degree sorting makes PageRank
4× faster" (that figure is the whole system against GraphMat); any compression effect.

**Citation leads.** GraphMat (Sundaram et al. PVLDB 2015); GridGraph (ATC 2015); Hilbert
order for graphs (McSherry et al. "COST", HotOS 2015, ref. [19]); GraphIt (Zhang et al.
OOPSLA 2018), the same group's follow-up that ships segmenting as a schedule.

**Decision proposed.** defer: segmenting goes to the kernel work as a candidate
schedule; nothing for storage order.

## zhang-2025-frontorder

```yaml
title: "FrontOrder: Frontier-Guided Graph Reordering (ICDE 2025); POSTER: Frontier-guided Graph Reordering (PPoPP 2025)"
authors: Xinmiao Zhang, Cheng Liu, Shengwen Liang, Chenwei Xiong, Yu Zhang, Lei Zhang, Huawei Li, Xiaowei Li
year: 2025
venue: ICDE 2025 (pp. 3453–3466); PPoPP 2025 poster (pp. 542–544)
doi: 10.1109/ICDE65448.2025.00258 ; 10.1145/3710848.3710895
record: openalex:W4413360254; crossref:10.1109/ICDE65448.2025.00258; crossref:10.1145/3710848.3710895 (poster)
fulltext: owner download (IEEE Xplore, Sapienza licence) and ACM PDF of the poster, 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-zhang-frontorder.pdf sha256:3eace8fd83f99433bc9ff4eb301f4e5009ee9cc9e31bfdd5d6fae730cc2f39fa ; poster /home/tux/graphlab/papers/r5-storage/2025-zhang-frontorder-poster.pdf sha256:122cf716267e0053f356faae89c3e9c28190c6b769651554dfdade5e4316645b
code: https://github.com/RecoderChris/FrontOrder @ bd20f256d9e03d5e0c89fbcf7b79b7e3dfed75da (Apache-2.0); local clone /home/tux/graphlab/sota-2026-11-26/papers/compression/code/FrontOrder
read: full
read_parts: [ICDE paper §I–VIII, Algs. 1–3, Tables I–VII, Figs. 8–15 text; poster pp. 542–544 in full; code: README.md, main.cpp, order.hpp (FrontOrder() 110–300), tools/embedding.py, system/GPOP/bfs/bfs.cpp 80–165, system/GPOP/include/pcp.h 81–90]
retrieved: 2026-12-01
area: r5-storage
cites: [balaji-2018-reordering, faldu-2019-dbg, chen-2022-corder, wei-2016-gorder, arai-2016-rabbitorder, lim-2014-slashburn]
cited_by: [zhang-2025-hisorder]
```

**Two documents, one work.** The PPoPP poster is the 2-page version of the ICDE paper (the
paper says "Extended version of a 2-page poster on PPoPP 2025", p. 3453 footnote). Same
method and testbed; the poster reports 2.65× (Ligra) and 1.73× (GPOP) average speed-ups, the
paper 2.33× and 1.57× after more runs. Not a duplicate to skip: one card covers both.

**Problem and contract.** A vertex order for in-memory partition-centric (GPOP) and
vertex-centric (Ligra) systems. Goal: fewer cache misses and better load balance. Kernel
results do not change (a relabelling).

**How it works.** Vertex locality is defined as the number of shared k-hop in-neighbours
summed over k (Eq. 1). The paper shows that this equals co-activation in the same BFS level,
over BFS runs from every vertex (Eqs. 2–5), and estimates it from m random BFS runs (m = 10
in the evaluation, § VI-A). Feature of a vertex: its BFS level in each run. K-means with a
Hamming distance (Eq. 6), K from the elbow method (16–128 per graph, Table IV), stop when 90%
of centroids are unchanged or after 100 iterations. Speed-ups: deduplicate identical feature
vectors and skip centroids that did not move (Alg. 3; 1.59–10.28× and 1.45–6.43× faster).
Then frontier-guided partitioning (Alg. 2): each cluster is split into hot (degree above
average) and cold vertices, dealt evenly over the smallest multiple of t partitions of L2
size that holds it. The code seeds BFS sources with the clock (`pcp.h:83`) and sizes
partitions from the thread count (`main.cpp:61, 86–99`): not deterministic.

**Results, with their conditions.** 2× Xeon Platinum 8163 (48 cores, HT), 1 MB L2, 512 GB;
Ligra defaults; GPOP partition = L2 size; BFS and SSSP averaged over 50 random sources;
10 repetitions; baseline = original order (OG) as shipped (Table III). Graphs: roadNet-CA,
sk-2005, DBpedia, Kronecker-26, com-Twitter, Twitter-MPI, com-Friendster, RMAT-27.
- Average speed-up over OG (Table III): FrontOrder 1.31× (BFS), 2.41× (SSSP), 3.10× (WCC),
  2.47× (PageRank Δ = 0.5) on Ligra; 1.66×, 1.56×, 1.33×, 1.74× on GPOP.
- **Degree orders slow down against OG in this setup** (Table III averages): DBG 0.74×,
  0.55×, 0.86×, 0.46× on Ligra and 0.61×, 0.65×, 0.55×, 0.68× on GPOP; Sort, FBC and HC
  similar. Corder and Rabbit stay ≥ 1.04×. The authors blame load imbalance from packed hubs
  (§ VI-B).
- Ablation (Fig. 10): clustering alone gives 1.05× (Ligra) and 1.06× (GPOP) on BFS; most of
  the gain is the load balancing. An "ideal" order (BFS visit order from the query's own
  source, plus their partitioning) gives 2.02× on GPOP BFS; FrontOrder reaches 89.6% of it
  (Fig. 9).
- L2 misses on GPOP BFS: 0.707× of OG on average (Table V).
- Reorder time, mapping table only (Table VI): 5.7–70.2 s (TW 10.6 s, FR 33.9 s), against
  DBG 0.01–1.0 s and Corder 0.02–1.4 s; the BFS sampling time is not reported. Peak memory
  2.99–6.01× the CSR, 27.41× on roadNet-CA (Table VII).

**Break-even (arithmetic from Tables III and VI).** Twitter, Ligra BFS: 10.6 s / (0.21 −
0.16 s) ≈ 212 BFS runs; Corder: 0.8 s / (0.21 − 0.19 s) ≈ 40 runs. Twitter, Ligra PageRank
(Δ = 0.5): 10.6 s / (46.81 − 15.60 s) < 1 run. So the cost repays fast only where the
baseline kernel is slow.

**Limits.** Speed-ups are on two research frameworks; the Ligra PageRank baselines (e.g. TW
46.81 s, DBG 127.81 s) are far slower than our kernels' times on similar graphs, so the
ratios may not transfer. No effect on compressed size is reported; spreading each cluster
over all partitions works against gap coding (inference from Alg. 2). Not deterministic
(code). Sampling time excluded from Table VI.

**Takeaways for Everygraph.** No order adoption: non-deterministic, 3–6× CSR peak memory,
and its gain is load balance, which our scheduler should provide without a relabelling. One
finding that changes a takeaway: FrontOrder's own baselines show DBG, HubSort and HubCluster
slower than the input order on both frameworks (Table III). With Corder's Table 5 and Li–Kuo
Fig. 2, three papers now disagree with Faldu's DBG gains; see synthesis T14. Cost of the
check that matters for us: rerun m1-09's `dbg` arm on twitter-sym and Friendster at 1, 4 and
16 threads; if the ratio moves with the thread count, the gain or loss is load balance, not
locality.

**Safe claims and do-not-claim.** Safe, with the setup above: FrontOrder averages 1.31–3.10×
over the original order on Ligra and 1.33–1.74× on GPOP (Table III), at 5.7–70.2 s of reorder
time (Table VI) and 3–6× the CSR in peak memory (Table VII); in the same runs DBG averaged
0.46–0.86× of the original order's speed. Do not claim: that DBG is slow in general (two
frameworks, one machine), or any compressed-size effect.

**Citation leads.** HisOrder (FCPC'25, carded); GPOP (TOPC 2020); VEBO (PPoPP'19 poster);
ReCALL (HiPC'17); Pre-Select (ATC'19).

**Decision proposed.** reject as an Everygraph order; the DBG disagreement goes to T14 and
to an m1-09 thread-count check.

## zhang-2025-hisorder

```yaml
title: "HisOrder: A Historical Frontier-Aware Graph Reordering for Efficient BFS"
authors: Xinmiao Zhang, Xiaorong Qin, Lei Zhang, Cheng Liu
year: 2025
venue: FCPC '25 (1st FastCode Programming Challenge, PPoPP 2025 workshop), pp. 14–18
doi: 10.1145/3711708.3723445
record: crossref:10.1145/3711708.3723445
fulltext: owner download (ACM, CC BY 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r5-storage/2025-zhang-hisorder.pdf sha256:4a34ef54303a44d9197eca850c299a9dbff13d79dfcd9bd656239b8c0e755cb5
code: none found
read: full
read_parts: [all 5 pages: §1–5, Alg. 1, Tables 1–3, Fig. 3]
retrieved: 2026-12-01
area: r5-storage
cites: [zhang-2025-frontorder, chen-2022-corder, faldu-2019-dbg, wei-2016-gorder]
cited_by: []
```

**Problem and contract.** FrontOrder's method (same group, same month) applied to the GAP
BFS kernel for the SpeedCode competition. Not a duplicate of FrontOrder, but a 5-page
variant with no new technique.

**How it works.** As FrontOrder: 8 BFS samples, BFS level per sample as the feature,
K-means (K = 32) with Hamming distance, deduplicated features and lazy centroid updates
(Alg. 1), then hot and cold vertices dealt over 128 KB partitions (§3–4). Extra changes for
the contest: 1-byte distances and removal of isolated and degree-1 vertices before BFS (§4).

**Results, with their conditions.** 24 cores, 96 GB, GAP BFS with direction optimisation.
Four small-diameter graphs: COL (1.1 M nodes, 113 M edges), SOC (4.9 M, 85.8 M), WEB (6.6 M,
300 M), SYN (10 M, 1 B). Traversal speed in BTEPS (Table 3): original 28.91, 7.32, 19.17,
24.13; Corder 33.10, 8.31, 20.25, 27.33; HisOrder 36.35, 9.60, 22.79, 28.69. Average 1.20×
over the original order from the order; 1.29× more from the two extra changes (Fig. 3).
Preprocessing: only "2.92–12.92× faster" from deduplication; no absolute time.

**Limits.** No reorder time, no sampling time, no other kernel, no thread count stated for
the runs; the sources of the sampled BFS and of the timed BFS are not said to differ.

**Takeaways for Everygraph.** None beyond FrontOrder's card. The 1-byte distance array is a
plain BFS-kernel trick (levels < 256 on small-world graphs), already a kernel choice, not a
storage one.

**Safe claims and do-not-claim.** Safe: on GAP BFS over four graphs, HisOrder gave 9.60
BTEPS on SOC against 7.32 (original) and 8.31 (Corder) (Table 3). Do not claim: any
preprocessing cost or a gain on other kernels.

**Citation leads.** None new.

**Decision proposed.** reject (same reasons as FrontOrder).

## zhou-2024-gograph

```yaml
title: "Fast Iterative Graph Computing with Updated Neighbor States (GoGraph)"
authors: Yijie Zhou, Shufeng Gong, Feng Yao, Hanzhang Chen, Song Yu, Pengxi Liu, Yanfeng Zhang, Ge Yu, Jeffrey Xu Yu
year: 2024
venue: IEEE ICDE 2024, pp. 2449–2462 (journal extension "GoGraph: Accelerating Graph Processing Through Incremental Reordering", IEEE TKDE 38:366–379, 2026, 10.1109/TKDE.2025.3623928, not read)
doi: 10.1109/ICDE60146.2024.00193
arxiv: 2407.14544
record: crossref:10.1109/icde60146.2024.00193; arxiv:2407.14544v1; crossref:10.1109/tkde.2025.3623928 (extension)
fulltext: https://arxiv.org/abs/2407.14544v1
local: /home/tux/graphlab/sota-2026-11-26/papers/compression/2024-gograph.pdf sha256:a50c08227eb02986cbcc6c94892a70def659f3cb2a57c5ffdec6e2f60a605212
code: https://github.com/iDC-NEU/GoGraph @ d1a6f7320f21aff29cbaaf496472f662496a89bb (no licence file: all rights reserved, read only); clone /home/tux/graphlab/scratch/competitors/GoGraph
read: full
read_parts: [§I–VII of arXiv v1, Eqs. 1–3, metric M(·), Algorithm (divide and conquer), Table II, Figs. 1–13 captions and text; README.md and code/ file list]
retrieved: 2026-11-30
area: r5-storage
cites: [wei-2016-gorder, arai-2016-rabbitorder, balaji-2018-reordering]
cited_by: []
```

**Problem and contract.** Choose a vertex *processing* order that cuts the number of
rounds of asynchronous (Gauss–Seidel style) iterative algorithms: PageRank, PHP, SSSP,
BFS (§I). Objective M(O) = number of "positive" edges, whose source precedes the
destination (§III); maximising it is NP-hard. Results converge to the same fixed point
(monotone update functions, §III); intermediate iterates and round counts depend on the
order. PageRank and PHP stop at a per-vertex change below 1e-6 (§V).

**How it works.** Divide and conquer (§IV): (1) take out high-degree vertices; (2)
partition the rest (Rabbit's partition by default; Metis, Louvain, Fennel tried, Fig. 13);
(3) inside each part, insert each vertex at the position near its neighbours that maximises
M, starting from a randomly selected vertex; (4) order parts as super-vertices by the same
rule; (5) re-insert hubs and isolated vertices. The result is used as the new id order, so
it also changes cache locality.

**Results, with their conditions.** Xeon Gold 6248R, 98 GB, GCC 7.5; thread count not
stated in the text read (§V). Six graphs: indochina-2004, sk-2005, web-Google,
wikipedia-2009, cit-Patents, soc-LiveJournal (Table I). **Baseline "Default" is the
original ids** (§V, competitors). Against Default, end-to-end runtime of the kernels (not
counting reorder time): 2.10× average, up to 3.33×; rounds −52% average, up to −71%.
Against Gorder 1.62×, Rabbit 1.80×, degree sort 1.66×, hub sort 1.85×, hub clustering 1.93×
(Fig. 5, §V-B). Async + GoGraph vs Sync + Default: 1.56–6.30× (3.04× average) (Fig. 8).
On web-Google PageRank, rounds barely drop: its default order is already good (§V-B).
Cache misses −30% on average against competitors (Fig. 9). Memory: same as Async +
Default (Fig. 11). **No reorder time and no break-even are reported in the parts read**;
so the runtime gains exclude the cost of computing the order. No compression results.

**Limits.** Authors: partitioner choice matters; synthetic BA graphs gain less because
their generated order is already good (Fig. 12). Ours: (a) reorder cost missing, so no
break-even. (b) The gain comes from asynchronous updates; Everygraph's kernels are
synchronous (Jacobi) and deterministic (D14). Parallel asynchronous updates are not
deterministic; a sequential Gauss–Seidel sweep is, but is single-threaded. (c) Random
start vertex and Rabbit-based partition make the order itself non-deterministic unless
seeded and made sequential. (d) Results for SSSP/BFS rounds mix in the source choice.

**Takeaways for Everygraph.**
- Storage order: no use. GoGraph's objective (forward edges) is not a gap objective, and its
  gains need asynchronous kernels that D14 rules out for the default path.
- One idea to keep for kernels: a deterministic sequential Gauss–Seidel PageRank (or a
  block-Jacobi with in-block Gauss–Seidel, fixed block order) converges in fewer rounds
  when blocks follow a good order. That is a kernel question for the PageRank issue, not
  r5-storage. Cheapest test: count rounds to 1e-6 for Jacobi vs per-block Gauss–Seidel
  (blocks of 64K nodes, fixed order) on lj in input and `hier` order; rounds are a count, so
  the test is valid on a loaded machine.
- Licence: none; read only.

**Safe claims and do-not-claim.** Safe: ordering vertices to maximise edges whose source
comes first cut asynchronous iteration rounds by 52% on average against the original ids
on six graphs (§V-B, Fig. 6). Do not claim: end-to-end speed-ups including reorder time
(not reported); any effect on synchronous kernels or on compression; determinism.

**Citation leads.** TKDE 2026 extension (incremental reordering for evolving graphs;
10.1109/TKDE.2025.3623928): pending. FBSGraph (forward/backward sweeps), PathGraph, Maiter
(asynchronous delta iteration), PriorIter.

**Decision proposed.** reject for storage; monitor the Gauss–Seidel idea for the PageRank
kernel issue.

## zlib-rs-2026

```yaml
title: zlib-rs — a memory-safe zlib in Rust (and miniz_oxide for comparison)
authors: Trifecta Tech Foundation (Folkert de Vries et al.)
year: 2026
venue: software; blog posts 2024-11-19 ("The fastest WASM zlib") and 2025-02-25 ("zlib-rs is faster than C")
record: none (software)
fulltext: https://github.com/trifectatechfoundation/zlib-rs ; https://trifectatech.org/blog/zlib-rs-is-faster-than-c/ ; https://trifectatech.org/blog/fastest-wasm-zlib/
local: none (blog read online)
code: zlib-rs 0.6.9 (crates.io, 2026-11-24; Zlib licence); miniz_oxide 0.9.1 (2026-03-13; MIT OR Zlib OR Apache-2.0)
read: secondary
read_parts: [two blog posts (text and quoted figures), crates.io metadata; rapidgzip-rust PERFORMANCE_AUDIT.md profile of zlib-rs]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** API-compatible zlib in Rust, used by Everygraph through
`flate2` feature `zlib-rs` (`crates/everygraph-ingest/Cargo.toml:16–18`).

**How it works.** Runtime SIMD dispatch (AVX2 `inflate_fast`, PCLMULQDQ CRC); wasm
simd128 path.

**Results, with their conditions.** Vendor claims, relative only: faster than zlib-ng in
chunked decompression by > 10% at 1 KB chunks and > 6% at 64 KB, 1.4% slower at 16 B
(2025-02-25 post). Wasm (2024-11-19 post): 294 ms vs 257 ms native SSE4.2 vs 218 ms AVX2
on one input; ~2× faster than miniz_oxide; 10–20% faster than zlib-ng compiled to wasm.
Independent point: 658.7 MiB/s one thread on FASTQ, Xeon E5-2699 v4, vs ISA-L 718.3
(rapidgzip-core-2026). Our lab: 0.3–0.6 GB/s on edge-list `.gz` (FINDINGS § B1).

**Limits.** No absolute GB/s from the vendor; blog benchmarks are the vendor's own.

**Takeaways for Everygraph.** Keep zlib-rs as the single-thread and wasm inflate; it is
within ~10% of ISA-L and ~1.3–2× miniz_oxide. Its one-core ceiling (~0.5–0.7 GB/s) is
the reason a Friendster `.gz` takes ~1 min; only parallel decode changes that.

**Safe claims and do-not-claim.** Citable: the vendor reports relative figures only
(faster than zlib-ng in chunked decompression by more than 10% at 1 KB chunks); an
independent point is 658.7 MiB/s on one FASTQ worker, Xeon E5-2699 v4
(rapidgzip-core-2026). Do not claim: an absolute rate from the vendor posts.

**Citation leads.** None.

**Decision proposed.** adopt (already adopted) — keep; no change.

## zstd-seekable-2026

```yaml
title: Zstandard seekable format v0.1.0 and multi-frame parallel decode (pzstd)
authors: Meta Platforms (zstd contrib)
year: 2026
venue: format spec (contrib/seekable_format, dated 2017-11-04, v0.1.0)
record: none (specification)
fulltext: https://github.com/facebook/zstd/blob/dev/contrib/seekable_format/zstd_seekable_compression_format.md
local: none
code: https://github.com/facebook/zstd (BSD-3-Clause OR GPL-2.0; commit not recorded)
read: partial
read_parts: [seekable format spec (all sections), pzstd rates from knespel-2023-rapidgzip Table 4]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
```

**Problem and contract.** A zstd file of independent frames plus a final skippable frame
(magic 0x184D2A5E) holding a seek table: per frame compressed size (4 B), decompressed
size (4 B), optional XXH64-low-32 checksum; 9-byte footer ending with magic 0x8F92EAB1.
Any zstd decoder reads it as a plain multi-frame file.

**How it works.** Frames decode independently, so N threads decode N frames; the table
gives offsets without scanning.

**Results, with their conditions.** pzstd on 2 × EPYC 7702: 6.78 GB/s at 16 cores on a
multi-frame file, 0.88 GB/s on a single-frame file, 8.8 GB/s at 128 cores
(knespel-2023-rapidgzip, Table 4).

**Limits.** Spec is "initial version" since 2017; 4-byte sizes cap a frame at 4 GiB.

**Takeaways for Everygraph.** Our zstd reader already decodes frames in parallel
(`crates/everygraph-ingest/src/text/decompress.rs:157–270`) by scanning frame headers. For
files we write (exports, spills, interchange), emit fixed-size frames (e.g. 4–16 MiB
decoded) and the seek table: any reader can then seek and decode in parallel, and our
reader can skip the scan. Deterministic if the frame size is fixed by position (C10).
Where: `docs/spec/eg-container.md` or the export writer. Test: write Friendster text as
4 MiB frames; decode at 16 threads with ruzstd.

**Safe claims and do-not-claim.** Citable: the seekable format is a multi-frame zstd
file with a final skippable seek-table frame (magic 0x184D2A5E) of 4-byte sizes, so a frame
is at most 4 GiB; any zstd decoder reads it. pzstd decodes 6.78 GB/s at 16 cores on
multi-frame input and 0.88 GB/s on single-frame input (knespel-2023-rapidgzip, Table 4).
Do not claim: that the spec is final (v0.1.0, "initial version").

**Citation leads.** None scholarly.

**Decision proposed.** adopt for our own zstd outputs (fixed frame size + seek table);
for inputs, keep the current frame scan.
