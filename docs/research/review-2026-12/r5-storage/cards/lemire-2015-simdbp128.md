---
id: lemire-2015-simdbp128
title: Decoding billions of integers per second through vectorization
authors: Daniel Lemire, Leonid Boytsov
year: 2015
venue: Software: Practice and Experience 45(1), pp. 1–29 (online 2013)
doi: 10.1002/spe.2203
arxiv: 1209.2137
record: crossref:10.1002/spe.2203
fulltext: https://arxiv.org/abs/1209.2137 (v7, 30 Jan 2021)
local: /home/tux/graphlab/papers/storage/2015-lemire-simdbp128.pdf sha256:9e099ed1147092054629fb84a2b516bf3a9b38e5784d6047bec2ce8cf9f07f68
code: https://github.com/lemire/FastPFor (not cloned; Apache-2.0 per the repository, not checked)
read: partial
read_parts: [abstract, §1, §3 (differential coding), §4 bit unpacking (text, Fig. 10 caption), §5 SIMD-BP128 and SIMD-FastPFOR format text, §6.1–6.5 text, §7 discussion, §8 conclusion, Appendix (2-optimality); Tables IV–V values only where quoted in the text]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [pibiri-2020-invertedsurvey, ottaviano-2014-pef]
---
**Problem and contract.** Fast lossless coding of 32-bit integer arrays (posting lists, column
values), mostly sorted and coded as deltas. Sequential decode of whole arrays; one thread.

**How it works.**
- SIMD-BP128: blocks of 128 integers bit-packed in a "vertical" layout (4 lanes); 16 blocks form
  a 2048-integer meta-block preceded by a 128-bit descriptor of 16 bit widths (§5). Padding for
  128-bit alignment costs 0.3–0.4 bits/int (text near Table V).
- SIMD-FastPFOR: the same packing with patched exceptions stored per bit width in pages.
- Vectorized differential coding "D4": δi = xi − x(i−4), so the prefix sum is one SIMD add per
  4 values (§3). It runs at ≈5,000 M ints/s against ≈2,000 M for the scalar prefix sum, but the
  deltas are 4× larger: about +1 bit/int for SIMD-BP128, up to +2 bits (§3, §6.4).
- **Integers left over after the last full 128-block are coded with Variable Byte** (§5,
  "We compress the remainder using Variable Byte").

**Results, with their conditions.** Intel Core i7-2600 3.4 GHz, one thread, data in RAM,
warm (§6.1).
- Synthetic ClusterData/Uniform: on short arrays (2^15 integers, ≥14 bits/int) decode ranges
  from 220 M ints/s (Variable Byte) to 2,500 M ints/s (SIMD-BP128 with D4) (§6.4).
- Vectorized unpacking of bit width ≤ 8: ≈6,000 M ints/s (Fig. 10b); it needs blocks of 128.
- GOV2 and ClueWeb09 posting lists, aggregated by AOL query-log weights (Table V): SIMD-BP128
  dominates varint-G8IU, PFOR and PFOR2008 on size and speed; above 1,300 M ints/s only
  SIMD-BP128, SIMD-BP128 D4 and SIMD-FastPFOR D4 remain (§6.5.2). BP32 5.5 bits/int,
  SIMD-BP128 6.3, OptPFD 4.5 on GOV2 (§7).
- Decode speed drops on short, poorly compressible arrays, most for the new schemes; varint-G8IU
  and Simple-8b depend less on length (§6.5.1, Fig. 12c, g).
Counted: decode including prefix sum. Left out: lists shorter than 128 (the VByte tail), random
access, ARM, graph data.

**Limits.** The authors: blocks of 128 limit random-access granularity (§7). Ours: at mean
degree 17–76 every Everygraph list is shorter than one block, so SIMD-BP128 would code it
entirely with Variable Byte. The paper's speed and size apply only to hub lists. D4 coding
breaks the "gap − 1" form and adds ~1 bit/entry.

**Takeaways for Everygraph.**
- Codec 0: no change. The format does not fit short lists.
- Hub handling and the compact tier (m1-16, m1-17): 128-word bit packing of hub blocks is
  already in the m1-16 census list. This paper gives the decode-speed ceiling for it (≈6 G
  ints/s unpack at width ≤ 8, Fig. 10b) and the 0.3–0.4 bits/int alignment cost. Cheapest
  test: the census's hub-block count; only if it shows ≥15 % on hub blocks, a lab decoder.
- Prefix sum: the scalar prefix sum alone caps decode near 2 G ints/s (§3). Everygraph's SIMD
  prefix sum on 4 lanes keeps exact gaps, so D4 is not needed.
- wasm: vertical 4-lane layout maps to `simd128`; no blocker seen (not tested).

**Safe claims and do-not-claim.** Safe: "SIMD-BP128 decodes up to ≈2.5 G ints/s with
vectorized differential coding on a Core i7-2600, one thread (Lemire–Boytsov 2015, §6.4)";
"arrays are packed in blocks of 128 and the remainder is coded with Variable Byte (§5)". Do
not claim: any speed for arrays shorter than 128, or that SIMD-BP128 beats Stream VByte (the
two were never measured together here).

**Citation leads.** FastLanes (PVLDB 2023, 10.14778/3598581.3598587), which widens the
interleaved layout to 1,024 values; Lemire–Boytsov–Kurz SIMD intersection (carded as
lemire-2016-simdintersect); Trotman QMX.

**Decision proposed.** reject for codec 0 (short lists); monitor for hub blocks through the
m1-16 census.
