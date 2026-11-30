---
id: fifield-2019-zipbomb
title: A better zip bomb
authors: David Fifield
year: 2019
venue: 13th USENIX Workshop on Offensive Technologies (WOOT 19)
doi: none (USENIX open access; https://www.usenix.org/conference/woot19/presentation/fifield)
record: s2:c1087b6f404403390ca59bded1e52f7cb8de1422 (DBLP conf/woot/Fifield19)
fulltext: https://www.usenix.org/system/files/woot19-paper_fifield.pdf (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2019-fifield-zipbomb.pdf sha256:b8976f7ad5253d67670ce4546cf5df01e13b71abf4cb5bf269f036a0d1432b7c
read: full
read_parts: [abstract, §1–5 (construction, optimization), §7–9 skimmed (Zip64, bzip2, extra-field quoting), §10 discussion, Tables 1–2]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Build a zip file whose unzipped size is as large as possible
while staying compatible with common zip parsers. No recursion: one layer of zip. The
attack target is any program that extracts or scans untrusted zip files.

**How it works.** A DEFLATE stream alone cannot exceed a ratio of about 1032 (§1, §5.1).
The trick is in the container, not the codec: many central-directory entries point into
one shared "kernel" of compressed data (full overlap, §3). For compatibility the
quoted-overlap form (§4, Fig. 3) puts a 5-byte non-compressed DEFLATE block before each
local file header, so header N "quotes" header N+1 as data and all files share the kernel
as their tail. Output grows quadratically with the number of files (§5.2: S(N) is a
quadratic in N), until the format's 16- and 32-bit limits (§5.3); Zip64 lifts them (§7).

**Results, with their conditions.** Table 1: 42 kB → 5.5 GB (zbsm.zip, ratio about
128 thousand), 10 MB → 281 TB (zblg.zip, about 28 million), 46 MB → 4.5 PB with Zip64
(zbxl.zip, about 98 million). bzip2 has a single-stream ratio of about 1.4 million but
cannot be quoted, so it helps only for small files (§8, Fig. 6). Table 2: parser
compatibility differs widely; streaming parsers that read front to back do not follow
overlapping entries (§10).

**Limits.** A construction paper; no measurement of victims. The author says (§10) that
refusing overlap stops only this class; other bombs exist; sizes in metadata may not match
real sizes, so summing declared sizes is not a defence; robust protection is a sandbox
limiting time, memory and disk.

**Takeaways for Everygraph.**
1. Rule R-amp (all readers): no two pointers of the same kind may share bytes, and what a
   reader holds is linear in the bytes it read. The `.eg` spec § 7 "No amplification" now
   says this (sections may not overlap; names counted against the TOC length;
   `layout.rs` l. 195–204 checks `names_at + names_len == len` before
   `Vec::with_capacity(n)`). Test that exists: `verify.rs`
   `a_provenance_record_is_read_once_however_many_sections_refer_to_it` (reads < 3 × file).
   Test still missing: the earlier review's Challenge 1a assertion "held after open ≤
   2 × (header + TOC) bytes" under a counting allocator, run on every fuzz-corpus input.
   The fuzz runs only cap a single allocation at 64 MiB (`tools/fuzz.sh` l. 30), which
   for a 64 KiB container input still allows 1024× amplification.
2. The text reader bounds parallel zstd groups by output (`decompress.rs` l. 321–345:
   `16 × compressed + 64 KiB`) and streams the rest. Memory is bounded; **time is not**:
   our own test shows 4 compressed bytes → 100,000 output bytes (`text/tests.rs`
   l. 595–604, 25,000×). Rule: count decoded bytes as work and let a cap or progress
   report cover them; a 1 MiB file of such blocks is about 25 GB of empty lines
   (estimate from that ratio, not run).
3. `.egmap`/PMTiles: shared tile offsets and run-length entries are exactly the overlap
   pattern; the per-tile decoded-size cap of Challenge 10 is the right bound (m5-02).
Licence: paper text only.

**Safe claims and do-not-claim.** Safe: "a single DEFLATE stream is bounded near 1032×;
container-level pointer sharing is what reaches 10^7–10^8× (Fifield 2019, Table 1)". Do
not claim that rejecting overlap makes a reader safe (§10 says it does not).

**Citation leads.** Pellegrino et al., "In the Compression Hornet's Nest", USENIX Security
2015 (compression bombs in network services); Coldwind 2018 "Ten thousand security
pitfalls: the ZIP file format"; Nail (Bangert & Zeldovich, OSDI 2014); RFC 8878 (zstd
block sizes, for our own ratio bound).

**Decision proposed.** adopt (rules 1–2 already in the spec); experiment: the counting-
allocator amplification assertion in the container and egmap fuzz targets.
