---
id: ellmann-2026-csveee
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
---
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
