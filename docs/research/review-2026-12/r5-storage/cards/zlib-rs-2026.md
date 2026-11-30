---
id: zlib-rs-2026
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
---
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
