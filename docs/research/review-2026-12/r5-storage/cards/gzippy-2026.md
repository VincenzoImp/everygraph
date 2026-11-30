---
id: gzippy-2026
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
---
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
