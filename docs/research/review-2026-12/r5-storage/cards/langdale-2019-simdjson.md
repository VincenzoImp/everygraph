---
id: langdale-2019-simdjson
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
---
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
