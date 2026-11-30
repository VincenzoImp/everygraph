---
id: plaisance-2015-maskedvbyte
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
---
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
