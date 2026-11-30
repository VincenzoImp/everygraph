---
id: turbopfor-2026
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
---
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
