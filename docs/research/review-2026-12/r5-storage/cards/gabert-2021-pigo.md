---
id: gabert-2021-pigo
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
---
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
