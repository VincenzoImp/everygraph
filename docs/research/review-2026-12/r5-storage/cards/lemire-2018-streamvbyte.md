---
id: lemire-2018-streamvbyte
title: "Stream VByte: Faster byte-oriented integer compression"
authors: Daniel Lemire, Nathan Kurz, Christoph Rupp
year: 2018
venue: Information Processing Letters 130, pp. 1–6
doi: 10.1016/j.ipl.2017.09.011
arxiv: 1709.08990
record: crossref:10.1016/j.ipl.2017.09.011; arxiv:1709.08990 (journal_ref IPL 130); openalex:W2758508602
fulltext: https://arxiv.org/abs/1709.08990 (v2, 27 Sep 2017)
local: /home/tux/graphlab/papers/storage/2018-lemire-streamvbyte.pdf sha256:b5347f7d0954fdf34c4e053374bc92b144c99c456892c1babf7f426010af0274
code: https://github.com/lemire/streamvbyte @ 089549994faf3657c13e62f6a1a7b2f544308922 (2026-11-14, Apache-2.0; local copy /home/tux/graphlab/sota-2026-11-26/papers/compression/code/streamvbyte)
read: full
read_parts: [§1–5, Fig. 1–6, Table 1; code include/streamvbyte.h:27-102, src/ file list (0124, delta, arm, x64)]
retrieved: 2026-11-30
area: r5-storage
cites: [plaisance-2015-maskedvbyte, lemire-2016-simdintersect]
cited_by: [pibiri-2020-invertedsurvey, benocci-2026-annindex]
---
**Problem and contract.** Lossless coding of arrays of 32-bit unsigned integers, mostly small
ones, with very fast decoding. Sorted lists are coded as deltas; the decoder rebuilds them with
a prefix sum. Byte-aligned; one thread; no random access structure beyond the format itself.

**How it works.** The format is Google's varint-GB (2 bits per integer give a length of 1–4
bytes; one control byte per 4 integers), but all control bytes go in one stream and all data
bytes in a second stream (§4, Fig. 3). The decoder reads one control byte, loads 16 data bytes,
looks up a 16-byte shuffle mask and a length C in two 256-entry tables, applies `pshufb`, and
advances the data pointer by C (Fig. 4, 7 lines). Control bytes sit at predictable addresses,
so the CPU can load several ahead. A 4-wide SIMD prefix sum (2 shifts, 2 adds) restores the
deltas (§2). Groups of fewer than 4 integers, and the last bytes when fewer than 16 data bytes
remain, use a scalar path (§4). The count N must be stored outside the stream; the control
stream takes ⌈2N/8⌉ bytes. Code (not paper): a `0124` variant with lengths 0, 1, 2, 4 bytes
(`streamvbyte_encode_0124`, `streamvbyte_decode_0124`, header lines 27, 77), delta and zigzag
variants, NEON decoders, and branchy decoders 10–25 % slower on mixed widths (header lines 79-91).

**Results, with their conditions.** Intel i7-4770 (Haswell) 3.4 GHz, turbo off, one thread,
GCC 4.8; data in RAM, decoded into a 4096-integer buffer that stays in L1 (§5). ClueWeb09
posting lists of the 1 M most frequent words, grouped by length 2^K…2^(K+1)−1.
- Decode with delta: 4.0 G ints/s on the most compressible groups down to 1.1 G ints/s;
  varint-G8IU 2.7–1.1; Masked VByte and varint-GB 2.6–0.5; VByte 1.1–0.3 (Fig. 5a, text p. 8).
- At least 2.5× scalar VByte, up to 2× varint-G8IU; in the worst case 70 % of `memcpy` speed.
- Size: 0.5–2 bits per integer more than VByte (Fig. 5b).
- Seek (first value ≥ target) and select (i-th value) on blocks of 256 random integers: up to 3×
  faster than VByte (Fig. 6), fastest when all deltas fit in one byte.
Counted: decode plus prefix sum. Left out: the speed per list length (Fig. 5 groups by
compressibility, and short lists are mixed into the less compressible groups); per-list call
overhead; output to RAM; ARM; multithreading; any graph data.

**Limits.** The authors: no compression of runs of zero control bytes (they suggest RLE).
Ours: Everygraph lists have mean degree 17–76. A 17-entry list is 4 SIMD quads plus one scalar
integer, and it often has fewer than 16 data bytes left before its end, so the scalar tail and
the per-list setup are a large share of its cost. The 4.0–1.1 G ints/s figures are bulk figures
and an upper bound for such lists (inference). Fig. 6 measures seek inside one 256-integer
block, not across a list index.

**Takeaways for Everygraph.**
- Codec 0 (m2-03) is this format with zigzag first entry and gaps − 1. The paper confirms the
  decode design and the SIMD prefix sum (§2) that m2-03 lists as "untested in the lab". Cheapest
  test: a microbenchmark of decode time per list at 17, 32, 76 and 1,024 entries, warm and from
  RAM, against bulk decode of the same entries. If the per-list cost dominates below ~64
  entries, the gain is in batching lists (m2-03 batch decode API), not in the kernel.
- The 0124 variant exists only in code; the paper has no size or speed data for it. The m1-16
  census remains the only way to size it (no change to m1-16).
- Licence Apache-2.0; Everygraph's own Rust decoder copies no code, so the licence only matters
  for the test vectors.
- Hub handling: nothing in the paper. The format has no restart points; m1-17 must add them.

**Safe claims and do-not-claim.** Safe: "On a 3.4 GHz Haswell, one thread, ClueWeb09 posting
lists decoded into L1, Stream VByte decodes 1.1–4.0 billion delta-coded integers per second
and is at least 2.5× faster than scalar VByte (Lemire et al. 2018, Fig. 5a)"; "it uses 0.5–2
more bits per integer than VByte (Fig. 5b)". Do not claim: speeds for short adjacency lists,
speeds on ARM or wasm, or any number for the 0124 variant from this paper.

**Citation leads.** Citers 2022–2026 (Semantic Scholar): RISE, a Rust inverted-index library
(CIKM 2026, arXiv 2606.07187); GPU-native compressed neighbor lists (IPDPS 2026, arXiv
2602.19873); LICO, SIMD-aware learned inverted-index compression (PACMMOD 2026,
10.1145/3802079); SFVInt (DaMoN 2024, arXiv 2403.06898); Benocci et al. (carded).
Related, not a citer: FastLanes (PVLDB 16(9), 10.14778/3598581.3598587).

**Decision proposed.** adopt (already adopted as codec 0); experiment: the per-length decode
microbenchmark above before m2-03 freezes block framing.
