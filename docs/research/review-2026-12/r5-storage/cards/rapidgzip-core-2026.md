---
id: rapidgzip-core-2026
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
---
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
