---
id: kerbiriou-2019-pugz
title: Parallel decompression of gzip-compressed files and random access to DNA sequences
authors: Maël Kerbiriou, Rayan Chikhi
year: 2019
venue: IPDPSW 2019
doi: 10.1109/IPDPSW.2019.00042
arxiv: 1905.07224
record: openalex:W2945334833; crossref:10.1109/IPDPSW.2019.00042
fulltext: https://arxiv.org/abs/1905.07224
local: /home/tux/graphlab/papers/r5-storage/2019-kerbiriou-pugz.pdf sha256:693e96691913b87ce280106adecf41619111c045373eb2c7cfb65e5eba12bccd
code: https://github.com/Piezoid/pugz (not cloned)
read: partial
read_parts: [abstract, §I, §VI-C (two-pass algorithm), §VII (setup, Tables I–II, Fig. 5)]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [knespel-2023-rapidgzip]
---
**Problem and contract.** Exact parallel decompression of gzip ASCII files by splitting at
block boundaries and decoding with an unknown 32 KiB context of unique symbols, resolved in
a second pass. Requires decoded bytes in 9–126 (knespel-2023-rapidgzip §1.2).

**How it works.** Two passes (Fig. 3): parallel first pass with symbolic context; second
pass substitutes the context from the previous part. Based on libdeflate.

**Results, with their conditions.** 2 × 12-core Xeon E5-2670 v3, 2.3 GHz; FASTQ in memory;
output unsynchronised to /dev/null (Table II): gunzip 37, libdeflate 118, pugz 32 threads
611 MB/s **of compressed input** (16.5× gunzip, 5.2× libdeflate). Unordered output.

**Limits.** ASCII only; unordered output in the headline; whole decoded file in memory.

**Takeaways for Everygraph.** Superseded by rapidgzip and its Rust port for our use;
cite only as origin of two-stage decoding. libdeflate's single-thread figure (118 MB/s
compressed ≈ 0.4 GB/s decoded at ratio ~3.5, agent's arithmetic) matches our lab's
zlib-rs 0.3–0.6 GB/s.

**Safe claims and do-not-claim.** Citable, with conditions (2 × 12-core Xeon
E5-2670 v3, FASTQ in memory, unordered output to /dev/null): pugz at 32 threads decodes
611 MB/s of compressed input, 5.2× libdeflate (Table II). Do not claim: that it handles
binary or non-ASCII data, or ordered-output rates.

**Citation leads.** Successor carded (knespel-2023-rapidgzip, which
cites it). Code: github.com/Piezoid/pugz.

**Decision proposed.** reject — ASCII-only, unordered; rapidgzip-core covers the need.
