---
id: ge-2019-speculativecsv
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
---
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
