# r5-storage: synthesis (review of 2026-12)

Area: storage, compression, orderings, ingest, interop formats. This synthesis builds on
`docs/research/sota-storage.md`, `docs/research/sota-ingest-query.md` and
`/home/tux/graphlab/sota-2026-11-26/compression.md` (called "the earlier reports"), and
does not repeat them. Every source has a card in `cards.md`. Every query is in
`search-log.md`; sources that stayed closed are in `missing.md`.

**Evidence labels.** *Paper*: the authors' number on their machine. *Code*: read in a
file, at the line named. *Count*: a size computed here; sizes do not depend on machine
load. *Project*: a repository result file. *Arithmetic*: our calculation from those.
*Hypothesis*: not measured by anyone. No time was measured for this synthesis.

---

## 0. Coverage

| Gap named by the earlier reviews | Status | Card |
|---|---|---|
| Laconic (PVLDB 17) | read in full, code read | `xu-2024-laconic` |
| CompressGraph (SIGMOD 2023) | read in full (an author's copy found), code read | `chen-2023-compressgraph` |
| Cologni–Vigna (WAW 2026) | **closed** (embargo to 2027-06-30); the code that implements it read | `webgraph-rs-2026`, `missing.md` |
| FrontOrder (ICDE 2025, PPoPP 2025 poster) | read in full 2026-12-01 (owner download); code read | `zhang-2025-frontorder`, `missing.md` |
| Corder (TPDS 2022) | read in full 2026-12-01 (owner download); code read | `chen-2022-corder`, `missing.md` |
| k²-trees (SPIRE 2009; depth-first k²-trees 2026) | read in full | `brisaboa-2009-k2trees`, `carmona-2026-k2treedfs` |
| ParaGrapher, PG-Fuse | read in full | `koohiesfahani-2024-paragrapher`, `koohiesfahani-2025-pgfuse` |
| PoTra (transposition) | read in full | `koohiesfahani-2025-potra` |
| WebGraph I | read in full | `boldi-2004-webgraph` |
| Besta–Hoefler survey | read in full | `besta-2018-compressionsurvey` |
| Roaring (2014/2016, 2016 run containers, 2018 CRoaring) | read in full | `chambi-2016-roaring`, `lemire-2016-roaring`, `lemire-2018-croaring` |
| Masked VByte; SIMD intersection | read in full | `plaisance-2015-maskedvbyte`, `lemire-2016-simdintersect` |
| rapidgzip (earlier: § 4.4–4.9 only) | read in full; pure-Rust port read | `knespel-2023-rapidgzip`, `rapidgzip-core-2026` |
| libdeflate, zlib-rs, ruzstd, zstd seekable, pugz | docs and code | `libdeflate-2026`, `zlib-rs-2026`, `ruzstd-2026`, `zstd-seekable-2026`, `kerbiriou-2019-pugz`, `gzippy-2026` |
| GraphCSR (PVLDB 2025), Rebo (IPDPS 2026), Li–Kuo (SSDBM 2025), Barik (IISWC 2020), Balaji–Lucia (IISWC 2018) | GraphCSR partial; Balaji, Rebo and Li–Kuo read in full 2026-12-01 (owner downloads); Barik abstract only | `gan-2025-graphcsr`, `chen-2026-rebo`, `li-2025-amortized`, `barik-2020-vertexreordering`, `balaji-2018-reordering` |
| External representations: Icebug, icebug-format, LadybugDB reader, GraphAr, Arrow, Parquet | code and specification | `icebug-2026`, `icebug-format-2026`, `ladybug-2026`, `li-2025-graphar`, `arrow-2026-format`, `parquet-2026-format` |

Not covered: the out-of-core caching literature (r1-ooc owns it), dynamic graph containers
(r9-dynamic), and LadybugDB and Icebug as competitors (r6-systems). The PROTOCOL's
condition 3 (a second reader for decision-changing takeaways) is the coordinator's.

---

## 1. Takeaways that bear on decisions

| # | Takeaway | Evidence | Where it goes |
|---|---|---|---|
| T1 | The ADR 0004 point-query trigger measures a 20–110 ns operation. A cheap derived index (plain per-node offsets and degrees, 12 B per node) is the first remedy to test, before the 4 B-per-entry raw tier | § 2; code `index.rs:280-335`, `ef.rs:287-305`; FINDINGS § M1-13 point queries; #337 | #337, ADR 0004 |
| T2 | Computational (rule-based) compression: **the one social-graph measurement is negative** (LiveJournal: CompressGraph keeps 89.12% and biclique VMiner 92.68% of the adjacency list, far from the 25% revisit threshold); its speed-ups exclude compression time, and its PageRank is not deterministic. Par-RCP is no longer a lead: dense graphs only, O(n²) input | § 3; `xu-2024-laconic`, `chen-2023-compressgraph`, `yang-2025-compactrep` Table III, `chavan-2026-parrcp` | monitor; no issue |
| T3 | Kernels can run on an external CSR without import only when it is `u32` targets with `u64`/`i64` offsets in one chunk (true zero-copy into our `Csr` source). Icebug (`u64`), GraphAr and Parquet are a copy or a decode. Every route needs a validation pass, and undirected input needs a symmetry check | § 4; `icebug-2026`, `arrow-2026-format`, `source.rs:258-290` | m6-03, m6-05 |
| T4 | Parquet CSR files are no smaller than codec 0 on our graphs; their value is interoperability | § 4 count | m6-05 |
| T5 | Partial residency of hub lists (raw beside the compressed store) costs 1.0–2.0 GiB on twitter-sym and 1.25 GiB on Friendster for 9–22% of the entries, needs no format change, and is a candidate alternative to m1-17's restart points for in-RAM runs | § 6 count | m1-17, m2-36, the planner (#45) |
| T6 | A derived representation should be chosen by a knapsack on benefit per byte, filled up to the budget, with a ski-rental rule when the session length is unknown; the choice must come from work counts, not timers, to be reproducible | § 6 | planner (#45), ADR 0004 condition 5 |
| T7 | A pure-Rust parallel gzip decoder now exists and matches C++ rapidgzip at 16 workers; it is native-only | § 7; `rapidgzip-core-2026` | #32 / C8 |
| T8 | Cold opening a compressed store gains at most its compression ratio over raw arrays (Friendster 1.38×), and only when the drive, not the decoder, is the limit | `koohiesfahani-2024-paragrapher` § 3, § 5.2 | ADR 0004, #46 |
| T9 | Orders: Balaji–Lucia's break-even against the input order is 873–6,771 PageRank runs for Gorder; cheap degree-class orders (DBG, Corder, Rebo, HubSort) gain only when the packing factor is high. Add the packing factor beside the log-gap gate | `balaji-2018-reordering` Table I, § V-B | m2-24, m1-09 stats |
| T10 | Triangle counts in some reference tools change with the vertex order (Ligra's directed variant: 187.6 M vs 946.4 M on soc-LiveJournal); our metamorphic tests should permute ids for triangles too | `mehrotra-2024-graphbenchsok` Table 4 | m3-16 |
| T11 | Intersections: decode then gallop or SIMD-merge beats intersecting compressed blocks; the lab triangle kernel uses a scalar merge only | `lemire-2016-simdintersect` Fig. 7, Table VIII; `79446ebc88b2:lab/m1-13-compressed/src/kernels.rs:426` | m3-08 performance pass |
| T13 | m2-24 overstates BP: its "3.7× faster" is an inverted-index number (CC-News, 95 → 26 min); on graphs the faster settings give 2.7× on LiveJournal at 4% worse log gap, and the paper's −46% on Twitter is against a natural order of 21.56 BV bits, while our twitter-sym gains −8.3%. A level-synchronized BP gives the same order as the recursive one, faster, which helps D14 | `mackenzie-2021-fasterbp` § 1 (checked: text line 37-38), `mackenzie-2022-bptradeoffs` Table 7, `dhulipala-2016-bp` Table 2 (checked), m1-09 | m2-24 text |
| T14 | Cheap degree orders repay fast; heavy orders rarely repay against a good input order: DBG breaks even after 1.9–4.4 PageRank iterations and is deterministic; Gorder needs thousands of runs; Rabbit Order varies ±5% between runs and is under an evaluation licence. **Qualified by full reads (2026-12-01):** DBG's gain is not general. In GPOP's coarse static partitions HC, FBC, DBG and degree sort averaged 1.09–1.54× slower than the input order (Corder), DBG ran at 0.46–0.86× of the input order on Ligra and GPOP (FrontOrder), and degree orders were negative on pokec and liveJournal (Li–Kuo); the cause given is a critical thread holding packed hubs. m1-09's DBG gains hold for our kernels as measured; any change of scheduling grain must re-check them (m1-09 at 1, 4, 16 threads). A BFS order is about as fast as RCM for traversal kernels and repays in the fewest runs (Li–Kuo, 47 of 60 cases, 8 of 12 graphs bipartite) | `faldu-2019-dbg` Table XII, `koohiesfahani-2021-localityanalysis` Tables II, IV, `arai-2016-rabbitorder` § III-B2, `chen-2022-corder` Table 5, `zhang-2025-frontorder` Table III, `li-2025-amortized` § 4.2 | m2-24, m1-09 |
| T15 | First-appearance ids (m2-07's default) have outside support: BOBA's sequential form is exactly that; its gains are against random ids | `drescher-2023-boba` Algorithm 2, Fig. 4 | m2-07 |
| T16 | Outside evidence on compressed speed conflicts with ours: BYO (64 cores, warm, in RAM, GBBS framework) finds compressed CSR 1.23× slower than raw at 3.8 B/edge, while our M1-13 finds PageRank 0.73–0.97× at 16 threads with a SIMD codec and batched decode. Both may hold (different codec, decode path, machine). ADR 0004's case is strongest on the memory budget; the speed claim should stay tied to our own conditions | `wheatman-2024-byo` Table 5 (checked: text line 728), FINDINGS § M1-13 | ADR 0004 wording |
| T17 | Integrity: a section hash is plain BLAKE3, so a Bao-style outboard (about 1.6% of a section at 4 KiB leaves, arithmetic) would let point reads, the block cache and HTTP range reads verify what they read, without a format break. A lost header write after an acknowledged flush (a real disk failure mode) is not detectable today; add it to the fault-injection tests | `oconnor-2021-blake3`, `bao-2025`, `bairavasundaram-2008-corruption` § 6.1.3 | m2-14, m2-29, m2-36 |
| T18 | Columns: keep raw, 4 KiB-aligned Arrow buffers for 0.1; do not embed Wasm decoders (F3: 9.6–29% slower end to end); a future column codec should be a lightweight deterministic cascade (BtrBlocks, FastLanes, Vortex), seeded by position | `pace-2025-lance` § 3.2, § 6.1.4; `zeng-2025-f3` Figs. 13, 15; `kuschewski-2023-btrblocks` Fig. 8; `vortex-2026` | m2-10, m2-36 |
| T19 | Static compressed base plus segments (m9-04) is supported: dynamic in-memory containers cost 1.31–1.44× raw time at 4.5–5.6 B/edge (BYO) and 3–11× raw memory (Su 2025); no paper measures a base plus LSM runs persisted in one file, so the merge cost of k segments is the open measurement | `wheatman-2024-byo` Table 5, `su-2025-revisiting` Table 9, `yu-2024-lsmgraph` | m9-04 (with r9-dynamic) |
| T20 | Several ingest comparisons in the earlier report do not hold at their source: PIGO's 3.5 s on Friendster loads the edge list (1.8 B rows) into RAM, unsorted and not deduplicated, not a CSR of 3.6 B entries; csveee's 1.8–2.1 GB/s per thread counts records without parsing integers (fully typed: about 0.31 GB/s per core, arithmetic from 40 GB/s on 128 cores); IPS4o's 8.37× is against its own sequential version; the staged id-mapping loop (m2-25) can gain about 2×, not 3–4× (two DRAM lines per endpoint, arithmetic). No published loader measures our output contract (sorted, deduplicated, id-mapped, persisted, deterministic); Ringo has the contract but leaves out parsing; Then et al. (GRADES'16) load Twitter into a relabelled, sorted, not deduplicated in-RAM CSR in 37 s on 40 threads from a ramdisk, and their two tables disagree (34–37 s against 88 s) | `gabert-2021-pigo` Fig. 8 and `csr.impl.hpp:55, 231-244`; `ellmann-2026-csveee` § 5.2, § 5.5, Fig. 10; `axtmann-2022-ips4o` Tables 1, 14; `grootkoerkamp-2025-ptrhash` Fig. 6, App. A.2; `perez-2015-ringo` Table 5 (reader H; not re-checked by this agent); `then-2016-loading` Tables 1–2 | sota-ingest-query C1, C2, C6, C7; m2-08, m2-25, ADR 0026 |
| T21 | Keep our MPHF solver: the MPHF survey names PtrHash and PHast as the practical choices, and none gives a deterministic, budget-bounded build that beats ours; `ph` output depends on the thread count | `lehmann-2026-mphfsurvey` § 9.1; `beling-2026-phast`; `vigna-2026-phastr` | m2-07 (monitor PHast, PHastR) |
| T22 | A stable scatter over a source-sorted CSR gives sorted in-lists, so the in-adjacency build need not sort each list | `dong-2024-dovetailsort` § 6.2 | m2-08, m2-11 |
| T12 | No codec change from this pass: Masked VByte is slower than Stream VByte; Roaring loses to a bitset at frontier densities ≥ 6%; k²-trees are 2.5 µs per neighbour | `plaisance-2015-maskedvbyte`, `lemire-2018-croaring` Tables 6–7, 12, `brisaboa-2009-k2trees` Table 3 | none |

---

## 2. ADR 0004's open trigger: point queries 2.1–2.5× slower compressed

**What is measured.** #337 (exploratory, loaded machine): neighbour lookups at 16
threads on orkut, 52–55 M queries per second compressed against 113–136 M raw (2.1–2.5×).
At one thread, idle (FINDINGS § M1-13): +0.02–0.11 µs per call on batch means (2.5–4.2×);
degree lookups alone 0.002 → 0.012 µs on orkut batch means; bidirectional BFS 1.13–1.41×;
3-hop with a budget 1.06–1.30× (twitter-sym 2.1× before prefix decode).

**Where the time goes (code read; the split is a hypothesis).** One `neighbors(v)` call on
the compressed store (`crates/everygraph-format/src/adjacency/decode.rs:443-512`) does:
1. `index.degree(v)`: one Elias–Fano `get_pair` on the entry offsets (`index.rs:280-283`);
2. `index.record_range(v)`: one `get_pair` on the byte offsets (`index.rs:329-332`);
3. a Stream VByte decode of the whole list into a buffer, and a check of the targets.

Each `get_pair` is a select: a sample read, a scan of the high bits, a read of the low
bits (`ef.rs:287-305`). So a call touches about six index cache lines and the data line,
and copies the list. A raw call reads two offsets and returns a slice. The index fits the
L3 cache on orkut (n = 3.07 M; about 3.5 MB per sequence, arithmetic) but not on
Friendster (n = 65.6 M; about 80 MB per sequence, arithmetic), so the ratio should grow
with n (hypothesis).

**What other compressed formats pay.** WebGraph's random access is 1.9–3.0× its
sequential access with copy chains capped at R ≤ 3, and 158× uncapped (`boldi-2004-webgraph`,
Table 8: .uk 611 vs 206 ns at R = 3). A 2× random-access penalty is the normal price of a
compressed list format; Everygraph pays it without copy lists.

**What the user sees.** A PyO3 call costs 28–40 ns empty (FINDINGS § F2); returning 76
neighbours as Python objects costs far more than the 70 ns difference (arithmetic, not
measured). The 2.1–2.5× is visible to in-process Rust code and to kernels that make many
random list reads, not to a Python loop.

**Remedies, in order of cost** (each is a derived representation, § 6):
- **R1. A flat index tier.** At open, decode both Elias–Fano sequences into plain arrays
  (or one array of `u64` byte offset plus `u32` degree): 12 B per node. Lookups then touch
  two lines plus the data, like raw. Costs: lj 46 MB, orkut 35 MB, twitter-sym 0.47 GB,
  Friendster 0.75 GB (arithmetic: 12 × n). Build: one sequential pass over the sequences
  (the `Iter` of `ef.rs`, a few ns per value). Against the raw tier (4 B per entry + 8 B
  per node: Friendster 13.95 GiB, FINDINGS § M1-13) it is about 5% of the memory.
- **R2. Fuse the target-range check into the decoder** (the max of the decoded words in
  the SIMD loop), named as a candidate by #337.
- **R3. The raw decode tier** where it fits and repays (ADR 0004 rule; break-even 0.85 M
  neighbour lookups on orkut, 8.2–8.7 M on Friendster, project arithmetic).
- **R4. Partial residency of the most-read lists** (§ 6) when the access pattern is skewed.

**Cheapest falsifiable test.** In `pq_bench` (`crates/everygraph-query/examples/`), an
interleaved A/B at 1 and 16 threads, orkut and Friendster, of neighbour and degree
lookups: Elias–Fano index (today) against the flat index R1, both on the same data, plus
`perf stat` LLC misses per call. Prediction to falsify: R1 brings the 16-thread ratio
under 1.5× on orkut, and the gain is larger on Friendster. Cost: about 100 lines in the
bench, minutes of machine time per run.

**Proposal for the trigger itself.** Keep the 1.5× test, but state the level of
measurement (CLAUDE.md § 3, "compare like with like"): the in-process call with the tier
the planner picks within the budget, and separately the Python call. With R1 in the
planner's tiers the trigger tests the format, not a missing 1% of memory.

---

## 3. Computational compression (Laconic, CompressGraph, k²-trees, virtual nodes)

**What it is.** Rule-based compression replaces repeated neighbour subsequences by rule
nodes, then runs kernels on the rule graph (`chen-2023-compressgraph`, `xu-2024-laconic`).
Virtual nodes (Buehrer–Chellapilla, Karande et al.) are the older form of the same idea
(`besta-2018-compressionsurvey` § 4.1.5; primary sources not read, `missing.md` leads).

**Evidence, with conditions** (cards):
- Datasets: Laconic, 12 web or host graphs (Table 1); CompressGraph, 11 web graphs and
  hollywood-2009, a clique-rich co-star graph. No twitter, no Friendster, no social graph
  with random-like ids. The only other non-web number is in CompressGraph's repository
  documentation: Reddit loses 40.09% of stored entries (code card).
- Speed-ups exclude the compression time and are against Ligra+, not raw CSR: Laconic mean
  2.13× (§ 5.5–5.6, Fig. 8, range about 0.5–6.5×, connected components near or below 1×
  on several graphs); CompressGraph 1.97× on CPU (§ 6.2).
- Compression time: the two papers disagree. CompressGraph claims 31.29% shorter than
  Ligra+ (§ 6.6); Laconic measured CompressGraph at 690 s against 605 s for Ligra+ on
  uk-2007-05 (Table 4). Laconic's rule stage alone: 190.62 s on uk-2007-05.
- Memory: Laconic's peak over compression and processing averages 1.32× the raw size
  (§ 5.2); gsh-2015-host 29.48 GB against 13.94 GB (Table 2).
- Determinism: CompressGraph's PageRank pushes rule sums with atomic float adds
  (`src/apps_ligra/pagerank.cpp:23-31, 115-116`), so its bits depend on the schedule and on
  the rule set. BFS and SSSP distances stay exact (rule edges add 0). Rule ids come from
  hash-map iteration order in Laconic (`compress.h:51`).
- Rules break gap coding: Laconic needs a whole-graph relabelling and still ends at 4.17
  bits per edge against WebGraph's 3.04 (§ 5.7).

**Break-even** (arithmetic from the papers, labelled): one run repays Laconic's rule stage
on uk-2007-05 only if the Ligra+ kernel takes at least 360 s (190.62 / (1 − 1/2.13));
CompressGraph needs at least 1,403 s. For connected components (speed-up ≈ 1) it never
pays.

**k²-trees.** One structure answers out- and in-neighbours at about the same cost: EU web
graph 5.21 bits per edge, 2.56 µs direct and 2.47 µs reverse per neighbour, single thread,
2009 hardware (`brisaboa-2009-k2trees`, Table 3b); web graphs 3.3–5.3 bits per edge. The
depth-first layout runs single-thread SpMV on uk-2005 in 8.54 s against 23.93 s for the
level-wise tree, about 9.1 ns per edge (`carmona-2026-k2treedfs`, Table 6, arithmetic).
There is no CSR baseline, no build time and no social graph in either paper.

**Answer to "is computational compression worth it?"** Not now. On the graphs
Everygraph's users load (social, unordered), there is no evidence that rules find
redundancy; where they do (web), the gain is a kernel speed-up that excludes a compression
cost of minutes, with peak memory above the raw graph, which conflicts with a hard budget;
and PageRank would lose bit-identical results across tiers (D14). The one cheap test that
could change this is a count, not a build: the share of entries covered by repeated
neighbour pairs (the first step of both algorithms) on lj, orkut, twitter-sym and
Friendster in input and BP order. Revisit only above 25% (`xu-2024-laconic` decision).
**Full reads of 2026-12-01 answer part of this count from outside:** on LiveJournal,
CompressGraph keeps 89.12% of the adjacency list's entries and the biclique compressor VMiner
92.68% (`yang-2025-compactrep` Table III, ICDE 2025); interval runs keep 80.98% at best. Par-RCP
(`chavan-2026-parrcp`) is not a lead for social graphs: it takes an adjacency matrix and was
tested at 3–98% density with at most 65 K vertices per side. Direct updates on a rule base
exist (`feng-2026-ruleupdate`), measured only on graphs of degree ≥ 100. The own count on
orkut, twitter-sym and Friendster stays optional.

---

## 4. Running kernels on external representations without import

**The question.** Can the kernels run on Arrow CSR, Icebug-memory, Icebug-disk, GraphAr
or Parquet without building a `.eg`? Separate three cases: true zero-copy (borrow the
buffers), a cheap copy (widen or narrow, at memory speed), and a decode (an encoded
format, page by page).

**What our code needs.** The `Csr<'a>` source borrows `&[u64]` offsets and `&[u32]`
targets and checks them in one parallel pass: offsets increase from 0 to the target
count, every target is below n (`crates/everygraph-kernels/src/edge_map/source.rs:258-290`).
It does not check that lists are sorted or free of duplicates; the source module states
that a kernel must not rely on order for anything but its answer (`source.rs:13-22`). The
graph semantics require strictly increasing pairs (`docs/spec/eg-adjacency.md` § 1).

| External form | Ids, offsets | Route into our kernels | Extra memory | Notes |
|---|---|---|---|---|
| Arrow `uint32` indices + `uint64`/`int64` indptr, one chunk, no nulls (m6-03's own layout) | 4 B, 8 B | **true zero-copy**: borrow as `Csr` after the check pass | none | alignment checked, not assumed (`arrow-2026-format`) |
| Arrow `LargeList<UInt32>` | 4 B, 8 B (signed) | **true zero-copy** (offsets reinterpreted after the monotonicity check) | none | the natural one-array export of our raw tier |
| SciPy CSR, `int32` indices, `int64` indptr | 4 B, 8 B | **true zero-copy** (range check proves indices non-negative) | none | `int32` indptr: widen 4(n + 1) bytes |
| Icebug-memory (`uint64` both), PyG/DGL (`int64`), GraphAr read as Arrow (`int64`) | 8 B, 8 B | **narrowing copy** to `u32`, or a second `Csr64` source | 4 B per entry while the input lives | `icebug-2026`: Icebug itself casts anything that is not one `uint64` chunk (`graph.pyx:322-324`) |
| Chunked Arrow arrays | any | concatenation copy, or a chunk-aware source | 4 B per entry | pyarrow and Polars often chunk |
| Arrow IPC with LZ4 or zstd bodies | any | **decode** | the decoded arrays | only uncompressed IPC maps zero-copy |
| Icebug-disk (Parquet, PLAIN `u64`, zstd, 1 Mi rows per row group) | 8 B, 8 B | **decode** page by page, then narrow | a page buffer (streamed) or the arrays | `icebug-format-2026`; LadybugDB decodes per query (`ladybug-2026`) |
| GraphAr (Parquet, DELTA_BINARY_PACKED, `src` and `dst`, offset chunks) | int64 | **decode** | as above | `li-2025-graphar` |
| `.eg` codec 0 | – | native (`Compressed`, `CompressedStream`) | none | |

**Validation is the real cost of zero-copy, and it is cheap except for symmetry.**
- Offsets and ranges: one read of 8(n + 1) + 4m bytes; Friendster 15 GB at tens of GB/s,
  about a second at 16 threads (arithmetic; the check runs today in `Csr::new`).
- Sorted and duplicate-free: the same pass, one comparison per entry.
- Symmetry of an "undirected" input: exact checking needs a transpose or a lookup per
  entry. A streaming alternative (hypothesis, not found in the sources read): sum a 64-bit
  hash of `(min(u,v), max(u,v))` separately over entries with `u < v` and with `u > v`;
  for strictly increasing lists the two sums are equal when the graph is symmetric, and
  differ with probability 1 − 2^−64 otherwise (loops excluded). One pass, no memory. It
  detects; it does not repair.
- Results on a borrowed CSR are D14-deterministic as a function of the arrays; they equal
  the results on the `.eg` of the same graph only when the arrays are canonical (sorted,
  deduplicated, symmetric). The validation pass above decides which statement holds.

**Decoding formats: how far can "without import" go?** A Parquet-backed `Source` could
serve sequential scans with one row group in memory, in the shape of `CompressedStream`
(index in memory, data through `ByteSource`); random access would cost a page decode per
list. LadybugDB does exactly this per query (`ladybug-2026`). For iterative kernels, a
decode per iteration costs more than an import once: Parquet decode is
zstd + PLAIN at roughly a GB/s per core (paper and docs figures for libzstd, 0.82 GB/s per
core, `knespel-2023-rapidgzip` Table 4), against Stream VByte at several G entries/s per
core. So for Parquet inputs, "without import" should mean "import into the raw tier in
RAM, without writing a `.eg`", and the import from an already sorted CSR skips the sort and
the id mapping: it is the cheapest ingest path there is.

**Interop sizes (count, input order, bits per entry of the target column).**

| | lj | web-google | roadnet-ca |
|---|---|---|---|
| codec 0, data only | 17.22 | 20.72 | 12.89 |
| codec 0, index included | 17.99 | 21.92 | 15.57 |
| Parquet DELTA_BINARY_PACKED (GraphAr's encoding), target only | 21.62 | 20.49 | 16.06 |
| Parquet PLAIN `u64`, zstd level 1 per 1 MiB page (icebug-disk's form) | 19.09 | 25.64 | 13.70 |
| Arrow `uint64` (Icebug-memory), plain | 64 | 64 | 64 |
| Arrow `uint32` (our raw tier), plain | 32 | 32 | 32 |

GraphAr adds 0.9–1.3 bits for its sorted `src` column and 0.3–0.9 for offsets. Scripts:
`/home/tux/graphlab/scratch/r5-storage-work/parquet_count.py`, `zcount.sh`.

**Proposals.**
- m6-03: export the raw tier as `LargeList<UInt32>` and as two arrays; import accepts the
  zero-copy forms above and copies the others, with the check pass and the symmetry hash;
  refuse, never repair silently. Test: a round trip of lj through pyarrow and SciPy with the
  buffer address checked, and the symmetry hash against a broken copy.
- m6-05: export icebug-disk (two Parquet columns and a Cypher schema) as the bridge to
  LadybugDB (S13); import Parquet CSR as an ingest without sort or id map.
- No `.eg` change: no external format is smaller than codec 0 on these graphs, and none
  has per-list random access.

---

## 5. Pareto view: codec × ordering × workload

Rows are representations of the adjacency. The columns are the four costs the owner
named. Numbers are the best evidence we have, with their source and conditions; "–" means
no evidence. "Fit" says whether it is pure Rust and wasm-safe today.

| Representation | Size, bits/entry (lj input → best order) | Sequential scan | Random list | Build cost | Fit | Source |
|---|---|---|---|---|---|---|
| raw `u32` CSR (+ `u64` offsets) | 35.7 | 12.4–13.7 G entries/s at 16 T, memory-bound | 93–113 ns | none (or decode 0.06–0.99 s at open) | yes | FINDINGS § M1-13 (idle) |
| **codec 0** (Stream VByte, EF offsets) | 17.99 → 14.98 | 14.9–27.5 G entries/s at 16 T; PageRank 0.73–0.97× raw | 87–217 ns per list; 2.1–2.5× raw at 16 T | encode at ingest | yes | spec § 7; m1-09; #337 |
| codec 0 + flat index (R1) | + 12 B per node | as codec 0 | hypothesis: near raw | one pass at open | yes | § 2 |
| codec 0124 per block | −1.1% (input), −3–4% after order | – | – | encode | yes | earlier count; m1-09 |
| Elias–Fano per list | 18.31 (web-google 17.12) | slower than byte codes | – | encode | yes | earlier count |
| entropy-coded tokens (Huffman bound) | 13.76 + 0.76 index | hypothesis: 3–5× slower decode | – | encode + tables | yes | earlier count (bound, no codec) |
| BV (WebGraph) | 14.33 → 10.87 | 9–22× slower than codec 0 | 1.4–1.7 µs (our machine) | LLP 64 s lj | Rust but C deps | FINDINGS § C, m1-09 |
| Zuckerli / Cologni–Vigna | Zuckerli −10–15% vs BV; CV "up to 15%" (abstract) | slower than BV | Zuckerli 2.74 µs | slow (Zuckerli 0.4–1.6 M edges/s) | no | earlier reports; paper closed |
| k²-tree | web 3.3–5.3 bits per edge; social: – | 9.1 ns per edge (DFS layout, 1 T) | 2.5 µs per neighbour (2009 hw) | – | – | § 3 |
| rule-based (Laconic, CompressGraph) | web only; 4.17 vs BV 3.04 | 2.13× / 1.97× vs Ligra+ (excl. compression) | – | 190–690 s on uk-2007-05; peak memory 1.32× raw | no | § 3 |
| Parquet DELTA (GraphAr) | 21.62 (+ src, offsets) | page decode | page granular | sort + encode | parquet crate | § 4 count |
| Parquet PLAIN u64 + zstd (icebug-disk) | 19.09 | zstd + PLAIN decode | page granular | sort + encode | parquet crate (zstd: C or pure-Rust) | § 4 count |
| Arrow u64 CSR (Icebug-memory) | 64 + offsets | memory-bound at 2× raw's bytes | like raw | sort | yes | § 4 |

**Orderings, against the input order** (m1-09, exploratory, interleaved A/B, 16 threads;
the reorder cost is the order's computation on a loaded machine):

| Order | Size change, codec 0 | PageRank | BFS | WCC (Afforest) | Cost | Deterministic |
|---|---|---|---|---|---|---|
| random | +5% to +31% | 1.05–2.08 slower | 1.07–1.61 | 1.09–2.08 | ~0 | yes (seeded) |
| DBG / degree class (Corder, Rebo, HubSort) | −9% to +3% | Friendster 0.54; twitter-sym mixed | 0.75–0.78 | 0.66–0.82 | O(n) | yes (Corder, Rebo: code read) |
| BFS | −10% to +6% | 0.59–0.98 | **0.31–0.64** | 0.59–1.56 | seconds (sequential) | yes |
| Leiden hierarchy DFS | **−12% to −17%**, but +8 to +12% on twitter-sym | 0.66–0.92 | 0.87–1.28 | **1.2–2.0 slower** on lj, orkut | seconds after Leiden | yes |
| BP (lab) | −8% to −16% | 0.62–0.97 | 0.80–1.01 | 1.47–1.89 slower | 74 s lj … 9,714 s twitter-sym | yes |
| LLP | −14% to −15% | 0.81 | 0.89–1.02 | 1.27–1.49 | 64–361 s | not shown |
| Gorder (paper) | – | best locality | – | – | twitter 25,475 s; break-even 873–6,771 PageRank runs (Balaji Table I) | yes, sequential |
| FrontOrder (paper) | works against gaps (inference) | 1.74–2.47× vs input on GPOP and Ligra (Δ-PageRank) | 1.31× (Ligra), 1.66× (GPOP) | 1.33–3.10× | 5.7–70.2 s, sampling excluded; 3–6× CSR peak memory (Tables VI–VII) | **no** (`srand(time(NULL))`, `pcp.h:83`) |

**What the table says.**
- No codec dominates: codec 0 is on the front for scans and random access; BV and the
  entropy bound are on the front for size; k²-trees and rules are on the front only on web
  graphs and only for size or for a kernel speed-up that excludes its build.
- No order dominates: BFS order wins BFS, community orders win size and PageRank on graphs
  with communities and lose on twitter-sym, and every community order slows Afforest WCC.
- The external formats are not on the front for any workload; they are interfaces.

---

## 6. Break-even model for derived representations, and partial residency

**Objects.** A *base* representation B is always present (codec 0 on disk or in RAM). A
*derived* representation R is built from B: the raw decode tier, the flat index (R1),
raw hub lists, an in-adjacency, a reordered copy, a forward (oriented) adjacency for
triangles, a degree-sorted working copy. Because of D14, every R gives the same results
as B; R changes only time and memory. So the choice is free of correctness risk, and only
its reproducibility needs care.

**Model.** For an operation kind k, let t_k(B) and t_k(R) be its times, Δ_k = t_k(B) −
t_k(R), C_R the build time, M_R the memory R holds, and N_k the number of k operations in
the session.
1. R is admissible only if M_R + M_state + M_other derived ≤ budget − headroom.
2. With N known (a declared workload: "PageRank 20 iterations", "10^6 neighbour
   lookups"), build R iff Σ_k N_k Δ_k > C_R. Break-even N* = C_R / Δ_k.
3. With N unknown (an interactive session), use the ski-rental rule: count the time that
   R would have saved, Σ Δ_k over the operations run so far, and build R when it reaches
   C_R. This rule never spends more than twice the optimum in hindsight (the deterministic
   ski-rental bound; a standard result, not checked against a graph system here).
4. **Reproducibility.** Estimate Δ_k from work counts (lists read at random, entries
   decoded, bytes read), multiplied by constants calibrated once per machine, not from
   timers. The decision is then the same for the same session, while results are the same
   anyway.
5. **Several candidates under one budget** form a knapsack. Rank them by benefit per byte,
   (Σ_k N_k Δ_k − C_R) / M_R, and fill greedily up to the budget. When a candidate is
   divisible (raw lists, a cache), take a fraction: this is how a budget of 12 GiB is used
   when the full in-RAM plan needs 15 (the owner's example), instead of falling back to the
   2 GiB plan.

**Instances with numbers** (project arithmetic unless stated):

| R | C_R | M_R | Δ, and break-even | Source |
|---|---|---|---|---|
| raw decode tier | 0.06 s orkut, 0.92–0.99 s Friendster (16 T, warm) | 4 B/entry + 8 B/node (0.90 GiB orkut, 13.95 GiB Friendster) | BFS: 6–7 runs; shortest paths: 280 (orkut) – 970 (Friendster) queries; neighbour lookups 0.85 M (orkut) – 8.7 M (Friendster). Never for PageRank, WCC, k-core, triangles, Leiden (Δ ≤ 0) | ADR 0004 |
| flat index (R1) | one pass over 2(n + 1) EF values | 12 B/node (0.75 GB Friendster) | hypothesis; measured by the test of § 2 | § 2 |
| raw hub lists, degree ≥ T | decode of those lists | table below | parallel split of hubs (S3, S10) without a format change; Δ unmeasured | count below |
| Leiden-hierarchy order | ~12 s + 11–22 s permute and encode on Friendster, after Leiden | a second store while rewriting | PageRank 0.54–0.69 on Friendster: pays in the first 20-iteration run (earlier report § 5 item 7, arithmetic) | m1-09 |
| BP order | 74 s (lj) – 9,714 s (twitter-sym) | graph in RAM | twitter-sym PageRank 0.62: about 0.38 × 15.4 s saved per 20-iteration run, so ~1,700 runs (arithmetic, loaded-machine times) | m1-09, FINDINGS § M1-13 |
| Gorder (paper) | 25,200 s twitter, single thread | – | 873–6,771 PageRank runs against the input order | `balaji-2018-reordering` Table I |
| triangle forward lists | two decode passes | 17.6–25.4 bits per undirected edge compressed | counting without them is 2.1× slower on orkut, not viable on twitter-sym | FINDINGS § M1-13 |

**Partial residency of hub lists (count, from the offsets only;
`/home/tux/graphlab/scratch/r5-storage-work/residency.py`).** Raw bytes (4 per entry +
8 per list) to hold every list of degree ≥ T beside the compressed store, and the share of
entries it covers:

| T | lj | orkut | twitter-sym | Friendster |
|---|---|---|---|---|
| 256 | 9.9% in 0.03 GiB | 26.7% in 0.23 GiB | 60.8% in 5.46 GiB | 45.0% in 6.08 GiB |
| 1,024 | 1.2% in 0.003 GiB | 3.9% in 0.03 GiB | 41.6% in 3.73 GiB | 9.3% in 1.25 GiB |
| 4,096 | 0.2% | 1.3% | 21.8% in 1.96 GiB | 0% |
| 65,536 | 0 | 0 | 11.2% in 1.01 GiB | 0 |
| top 1% of nodes | 16.9% in 0.04 GiB | 12.0% in 0.10 GiB | 46.1% in 4.14 GiB | 18.7% in 2.52 GiB |

What this gives (hypotheses, each with its test):
- **Hub restart points without a format change.** The frontier driver can split raw lists;
  on a compressed source a hub decodes serially (sota-review-2026-11 § 2). Holding lists
  above T raw gives every hub a restart point for 1.0–2.0 GiB on twitter-sym and 1.25 GiB
  on Friendster. This competes with m1-17 (#174) for the in-RAM case; m1-17 still matters
  when the budget is below the compressed store, where no raw copy fits. Test: twitter-sym
  BFS and k-core at 16 threads, compressed vs compressed + raw lists ≥ 4,096, interleaved;
  decide m1-17 on the difference that remains. This should run before m2-36 freezes the
  format.
- **A smooth tier between compressed and raw.** Friendster: compressed 10.4 GB, raw
  13.95 GiB. With a 12 GiB budget the planner can hold codec 0 plus raw lists of the top
  hubs up to what is left, instead of choosing between "all raw" and "all compressed". The
  value depends on the access pattern: degree-proportional access (traversals, random
  walks) favours hubs for decode cost in RAM (for I/O under a budget this is disputed:
  Basc measured high-degree selection below a page-utility pick, r1-ooc T11); uniform node access (point queries) favours the flat index first,
  because its fixed cost per list is the larger part.
- **Below the compressed size,** the same knapsack applies to the block cache of the
  streaming source (r1-ooc's area): resident blocks are a divisible R.

---

## 7. Ingest end to end

Friendster (32.4 GB text, about 9 GB gzip, 1.806 B edges) on this machine (16 cores,
NVMe at about 7 GB/s), as labelled arithmetic from the cards; no run was made:

| Stage | Today | Best known, pure Rust | Source |
|---|---|---|---|
| read from NVMe | text 4.6 s; gzip 1.3 s | same | arithmetic |
| gzip inflate | one thread, flate2 `MultiGzDecoder` (`crates/everygraph-ingest/src/text/decompress.rs:49`): 0.3–0.6 GB/s, 54–108 s | rapidgzip-core 0.3.1 on 16 workers: 1.66 GB/s on a FASTQ file (2× Xeon E5-2699 v4), so about 19 s; 9–12 s if Zen 4 cores are 1.5–2× faster (estimate) | `rapidgzip-core-2026` (BENCHMARKING.md, checked: 658.7 / 804.7 / 1,663.0 / 1,613.3 MiB/s at 1 / 4 / 16 / 44 workers) |
| zstd multi-frame inflate | ruzstd, 1.4–3.5× slower than libzstd | 4–8 s at 16 cores (estimate) | `ruzstd-2026`, `zstd-seekable-2026` |
| parse | 7.3–8.2 GB/s at 16 T: 4.0–4.4 s | SWAR parser (C6): about 2.2 s (estimate). csveee 0.2.1 (Rust, wasm32, 129 `unsafe`) is a candidate to test; its typed rate is about 0.31 GB/s per core on its own machine (arithmetic), so our 0.72 GB/s per thread is not behind | sota-ingest-query § 2.2; `ellmann-2026-csveee` |
| build + encode | 29.06 + 3.41 s (ADR 0026) | two-pass build without spill (C1): 15–22 s + 3.4 s (estimate) | ADR 0026; sota-ingest-query C1 |
| **total, gzip input** | **about 55–110 s** | **about 25–40 s** | sums of the rows (stages overlap partly) |

- rapidgzip-core: pre-1.0, 51 `unsafe` blocks each audited in its SAFETY.md, OS threads
  (native only, not wasm), peak 382 MB at 16 workers, licence BSD-3-Clause AND MIT. The
  decoded bytes depend only on the input, so D14 holds.
- The in-adjacency (transpose): PoTra's unsorted atomic transposition of twitter-2010 takes
  2.7 s on 128 Zen 2 cores (Table III), about 9–11 s at 16 cores by its own scaling
  (arithmetic); its output order depends on scheduling and the sort is left out of its
  timings (§ V-A). Our stable bucket transpose (12.3 s at 32 threads, ADR 0006) is in the
  same class; keep it, and try PoTra's one-byte degree counters.
- A Parquet CSR input (§ 4) skips parse, sort and id mapping: its cost is page decode plus
  encode.

---

## 8. Answers to the owner's questions that apply

- **Is Everygraph competitive with the best specialized implementation?** Storage: level
  with the literature's compute codecs (Ligra+, GBBS) on design; ahead of BV on decode
  speed (9–22×) and random lists (5×); behind on size by 22–27% after the best order, a
  byte-code floor no ordering removes (earlier reports). Random access: 2.1–2.5× behind raw
  at 16 threads, inside the range other compressed formats pay (§ 2). Ingest: behind on gzip
  input by 3–6× until a parallel inflate is used (§ 7).
- **Does it avoid useless work?** Gaps: whole-list decode where kernels read prefixes
  (earlier report P3, still open), and full decode of hubs on one thread (§ 6). The work a
  derived representation saves is now a model with numbers (§ 6).
- **Does it use the resources it is given well?** Not smoothly yet: the decode tier is all
  or nothing. § 6 gives a knapsack over divisible representations (raw hub lists, the
  flat index, cache blocks) that fills the budget gradually.
- **Running on external representations without import:** true zero-copy for `u32` CSR in
  Arrow, LargeList or SciPy; a copy for `u64` forms (Icebug, GraphAr as Arrow); a decode for
  Parquet, best done once into the raw tier (§ 4).
- **Derived representations, when they pay and how the planner chooses:** § 6.
- **Does every piece of complexity have a measurable benefit?** Rule-based compression,
  k²-trees, FrontOrder, Gorder, Roaring for frontiers, Masked VByte, and an Arrow sparse
  tensor have no measured benefit in our setting: do not add them (§ 3, § 5, T12).
- **Which decisions must come before 0.1 to avoid rework?** Two in this area: (a) m1-17
  against raw hub residency (§ 6), before m2-36 freezes `.eg`; (b) m6-03's import and
  export rules (§ 4), because a public API that accepts external buffers is hard to narrow
  later.
- **Architecture.** The `Source` trait already separates storage from kernels
  (`source.rs:1-22`): a new representation (flat index, raw hub lists, a Parquet stream) is
  one more implementation, not a kernel change. Icebug does the same with a template
  `GraphLike` interface and no virtual call per edge (`GraphR.hpp:117-205`). The cost of
  each new source is its checks and its tests; the knapsack needs one shared cost model
  (#45), not per-kernel logic.

---

## 9. Experiments proposed, with their cost

| # | Experiment | Decides | Cost |
|---|---|---|---|
| E1 | Flat index (R1) vs Elias–Fano index in `pq_bench`, 1 and 16 threads, orkut and Friendster, with LLC misses | ADR 0004 trigger (#337) | ~100 lines of bench; minutes per run; exploratory now, official in the M7 window |
| E2 | Raw hub lists ≥ T beside codec 0, BFS and k-core on twitter-sym and Friendster, 16 threads, interleaved | m1-17 go/no-go before m2-36 | ~150 lines in a lab crate; minutes per run under `MemoryMax=28G` (twitter-sym) |
| E3 | Count of repeated neighbour pairs (rule potential) on lj, orkut, twitter-sym, Friendster, input and BP order | revisit of rule-based compression | ~100 lines, sizes only, < 30 min of one core |
| E4 | m6-03 round trip: `LargeList<UInt32>` and two-array export, SciPy import, buffer address check; symmetry hash on a broken copy | m6-03 acceptance | ~1 day of work, no heavy run |
| E5 | rapidgzip-core vs flate2, decompress only, Friendster `.gz`, 16 threads, RSS | #32 / C8 | needs the crate built (coordinator approval); one minute per run |
| E6 | Intersection A/B: scalar merge vs merge + galloping vs SIMD V1, triangles on orkut and twitter-sym | m3-08 | lab code, ~200 lines |
| E7 | Packing factor beside the log-gap cost in the m1-09 statistics | m2-24 order choice | ~20 lines, sizes only |
| E8 | Parquet CSR decode-only throughput (pure-Rust `parquet`), 1 and 16 threads, against Stream VByte decode | m6-05 import path | small; crate build needs approval |

---

## 10. Open doubts

- The § 2 split of the point-query cost is read from code, not profiled.
- The symmetry hash (§ 4) is our proposal; no source read uses it. It is probabilistic.
- The ski-rental bound (§ 6) is a textbook result; no graph system read applies it.
- Several readers' figures come from vendor pages (zlib-rs, ruzstd) or READMEs (FrontOrder,
  rapidgzip-core benchmarks); they are labelled so in the cards.
- `balaji-2018-reordering` was read from a copy on a course page carrying a library
  licence stamp; the coordinator should decide whether to keep that copy (see `missing.md`).
- The citation-graph pass is § 11.

---

## 11. State of the survey, and the anti-echo-chamber checks

- **Cards:** 105. By read depth: 66 full (plus one full paper with partial code), 19
  partial, 13 code, 4 secondary (docs), 2 inaccessible (abstract only). The full reads
  cover every issue mapped in `queue.md`'s Scope block except the fuzzing, integration and
  drive-probe issues, which belong to other areas.
- **Queue:** 125 accepted, 72 rejected with a reason, about 200 pending leads (most of them
  one-hop chases that HTTP 429 blocked), 14 missing (`missing.md`).
- **Citation graph:** pending. The shared OpenAlex budget was spent; the coordinator runs
  `citegraph/seeds.txt` (28 seeds, two hops) with a key. The one-hop chases from csveee,
  PIGO and PtrHash did not finish.

**Anti-echo-chamber checks (PROTOCOL.md, condition 2).**

| Check | Result |
|---|---|
| Seeds span project-specific, seminal and recent works | yes: WebGraph I (2004), k²-trees (2009), LLP (2011) to Cologni–Vigna, PHastR, csveee (2026); project-specific: Icebug, GraphAr, LadybugDB |
| A query in an adjacent community's terms | yes: inverted-index compression (Pibiri–Venturini, PEF, SIMD-BP128, Mackenzie BP); ANN-index graph compression (Benocci); columnar databases (Lance, BtrBlocks, FastLanes, F3); bioinformatics k-mer counting (two leads queued, not read) |
| A query for failures, negative results or reproductions | yes: [Re] Gorder, BP reproducibility (ECIR 2019), Balaji–Lucia ("when is reordering an optimization"), the graph-benchmark SoK, disk corruption (Bairavasundaram); the Parquet-bug query found nothing and two failure queries were blocked by 429s |
| Rejected near-misses looked at again | partly: GraphCSR, SlashBurn, Apostolico–Drovandi and TurboPFor were read in full before rejection; the GNN-reordering rejections were not revisited |
| No single group, venue or benchmark dominates | not fully: Lemire's group (6 cards) and Vigna's group (6) are large, because they define the integer-codec and WebGraph lines; the Koohi Esfahani–Vandierendonck group has 4 cards; datasets are mostly web graphs in the compression literature and social graphs in ours, which several cards flag |

**Saturation: not declared.** Two search passes with different query families exist
(pass 1 by name; the second wave by issue and one-hop chasing), and the second wave
still found decision-relevant corrections (T13, T16, T20). The frontier not yet expanded:
the citation-graph pass; the pending chases of bundles G, H and I; the leads marked high
in `queue.md` (Tuna "To sort or to hash? Revisiting k-mer counting" and GGCAT for budgeted
deduplication; Opt-VByte, RISE, Vigna's ε-cost sharding, the algebraic vertex ordering,
the compact-representation ICDE 2025 paper and Par-RCP are now read in full, 2026-12-01).
