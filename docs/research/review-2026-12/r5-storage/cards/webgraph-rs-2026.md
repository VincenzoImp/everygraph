---
id: webgraph-rs-2026
title: "Code behind Cologni, Vigna — Fast, parallel, and scalable differential graph compression (WAW 2026): webgraph-rs BvCompZ and π codes; colobrodo/webgraph-rs hybrid Huffman"
authors: Davide Cologni, Sebastiano Vigna (paper); webgraph-rs and dsi-bitstream contributors; colobrodo (Huffman repository)
year: 2026
venue: code; paper in Modelling and Mining Networks (WAW 2026), LNCS, pp. 97–111 (closed, see missing entry)
doi: 10.1007/978-3-032-27193-8_7
record: crossref:10.1007/978-3-032-27193-8_7; openalex:W7162667322 (the paper; the card reads the code)
fulltext: none open (Springer paywall; Ca' Foscari IRIS preprint embargoed to 2027-06-30)
local: none
code: >-
  https://github.com/vigna/webgraph-rs @ e143cbc8f08e7f2e2fa3d604544e159c2bb674f9 (2026-11-10, Apache-2.0 OR MIT; equals remote HEAD on 2026-11-30);
  https://github.com/vigna/dsi-bitstream-rs @ 78254418ba56d6eb52ca573dd7e6d63e2696433e (2026-07-23, Apache-2.0 OR MIT);
  https://github.com/colobrodo/webgraph-rs @ a077b530817cac86fe75dbb6c68f3e49a1fa9f61 (2026-02-24, NO licence file, no licence field)
read: code
read_parts: [webgraph/src/graphs/bvgraph/comp/bvcompz.rs:1-280, comp/flags.rs:36-140, comp/impls.rs:250-430, comp/bvcomp.rs:128-150, dsi-bitstream src/codes/pi.rs:1-47, colobrodo README, src/huffman/common.rs, src/utils/integer_data.rs, src/graphs/context_model.rs:1-60, src/graphs/huffman_graph_decoder.rs (signatures), Cargo.toml; paper abstract via search snippets only]
retrieved: 2026-11-30
area: r5-storage
cites: [boldi-2004-webgraph]
cited_by: []
---
**Problem and contract.** Better reference selection and better integer codes for the BV
(WebGraph) format, with parallel compression that scales to Software Heritage (≈50 G nodes,
≈854 G arcs, per the abstract). The output of `BvCompZ` is the ordinary BV format: the
decoder does not change. Lossless; successor lists are sorted sets.

**How it works.** (Code, not paper.)
- `BvCompZ` (bvcompz.rs:28-57): Zuckerli-style selection. For each node of a chunk it
  estimates the bit cost of coding against each of the previous `compression_window` lists
  with a mock encoder (bvcompz.rs:205-245), keeps the best as the parent in a
  maximum-weight forest, then a dynamic program extracts the best subforest whose chains
  respect `max_ref_count`, and pruned references are greedily re-added. Defaults:
  `chunk_size` 10 000 (impls.rs:370), window 16 for BvCompZ (bvcompz.rs:100-105) against 7 for
  `BvComp`, `max_ref_count` 3, `min_interval_length` 4, residuals ζ_3 (flags.rs:43-54). Ties
  keep the nearest reference (bvcompz.rs:239-243), so the choice is deterministic within a
  chunk. Chunks bound memory and allow parallel compression.
- Streamlined π_k codes (dsi-bitstream pi.rs:8-32): Rice code with parameter 2^k of
  ⌊log₂(n+1)⌋, then n+1 without its top bit. Same lengths as Apostolico–Drovandi π codes,
  simpler decode, table-driven for π_2. π_0 = γ, π_1 = ζ_2 in length. Exposed as flags
  PI1–PI4 (flags.rs:98-101). The default residual code is still ζ_3.
- Hybrid Huffman (colobrodo): Zuckerli's hybrid integer scheme. Values < 16 are tokens;
  larger values become a token holding the exponent, the top 2 bits and the low bit, plus raw
  bits (common.rs:30-53). Canonical Huffman with at most 8-bit codewords, up to 256 contexts
  (common.rs:1-7). Context models: one context per BV component, or one context
  (context_model.rs). Not merged into webgraph-rs main: no `.rs` file there mentions Huffman
  (grep, 2026-11-30).

**Results, with their conditions.** Only the abstract is available: compression "up to 15 %
better" than the standard BV compressor, random access "up to 54 % faster" than the Zuckerli
implementation, graphs from 10^5 nodes to over 10^9 nodes plus Software Heritage. Graphs,
machine, threads, codes per row and the baseline settings are unknown. No number here can be
checked. Nothing was built or run.

**Limits.** Paper closed. The 54 % is against Zuckerli (a size-first format), not against BV
or a byte codec. colobrodo's repository has no licence: reading is fine, copying or reusing is
not. All codes are bit-granular: one integer at a time, branchy or table-driven, no SIMD.

**Takeaways for Everygraph.**
- Codec choice: nothing here argues for leaving byte-aligned Stream VByte. The gains are in
  size (≤ 15 % over BV, which is already far smaller than `.eg` on web graphs) and come from
  references, which `.eg` does not have (see `boldi-2004-webgraph`). π and Huffman codes are
  bit codes; their decode cost per integer is the opposite trade-off of ADR 0004.
- Where an idea could go: an optional cold-tier or archive encoding, not the default store.
  If Everygraph ever adds a reference tier, the forest-plus-DP selection with a fixed chunk
  size keeps output independent of thread count (D14) because chunks, not threads, define
  the work.
- Interop: since BvCompZ writes plain BV, an Everygraph BV reader (import path) needs no
  change for these graphs; π codes need a π decoder (dsi-bitstream is Apache-2.0 OR MIT,
  pure Rust).
- Cheapest falsifiable test: compress lj and orkut with webgraph-rs `BvComp` and `BvCompZ`
  (+PI2 residuals) in input and BP order, under an 8 GB scope; report bits/edge with offsets
  and random-access ns/list next to `.eg` in the same harness run. Only then decide whether a
  BV import or cold tier is worth an issue.

**Safe claims and do-not-claim.** Citable from the code (commit e143cbc): `BvCompZ`
selects references with a maximum-weight forest and a dynamic program per chunk of 10,000
nodes, and writes ordinary BV (bvcompz.rs:28-57). From the abstract only: up to 15% better
compression than BV and up to 54% faster random access than Zuckerli. Do not claim: any
number with its graphs, machine or baseline settings (paper closed).

**Citation leads.** Zuckerli, Apostolico–Drovandi π codes, "WebGraph: the
next generation" (queue). Ca' Foscari IRIS preprint after 2027-06-30.

**Decision proposed.** monitor. Re-read when the paper opens (2027-06-30 at the latest) or an
arXiv copy appears; recheck colobrodo's licence before any reuse.
