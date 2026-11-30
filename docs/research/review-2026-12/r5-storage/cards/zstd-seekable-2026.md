---
id: zstd-seekable-2026
title: Zstandard seekable format v0.1.0 and multi-frame parallel decode (pzstd)
authors: Meta Platforms (zstd contrib)
year: 2026
venue: format spec (contrib/seekable_format, dated 2017-11-04, v0.1.0)
record: none (specification)
fulltext: https://github.com/facebook/zstd/blob/dev/contrib/seekable_format/zstd_seekable_compression_format.md
local: none
code: https://github.com/facebook/zstd (BSD-3-Clause OR GPL-2.0; commit not recorded)
read: partial
read_parts: [seekable format spec (all sections), pzstd rates from knespel-2023-rapidgzip Table 4]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** A zstd file of independent frames plus a final skippable frame
(magic 0x184D2A5E) holding a seek table: per frame compressed size (4 B), decompressed
size (4 B), optional XXH64-low-32 checksum; 9-byte footer ending with magic 0x8F92EAB1.
Any zstd decoder reads it as a plain multi-frame file.

**How it works.** Frames decode independently, so N threads decode N frames; the table
gives offsets without scanning.

**Results, with their conditions.** pzstd on 2 × EPYC 7702: 6.78 GB/s at 16 cores on a
multi-frame file, 0.88 GB/s on a single-frame file, 8.8 GB/s at 128 cores
(knespel-2023-rapidgzip, Table 4).

**Limits.** Spec is "initial version" since 2017; 4-byte sizes cap a frame at 4 GiB.

**Takeaways for Everygraph.** Our zstd reader already decodes frames in parallel
(`crates/everygraph-ingest/src/text/decompress.rs:157–270`) by scanning frame headers. For
files we write (exports, spills, interchange), emit fixed-size frames (e.g. 4–16 MiB
decoded) and the seek table: any reader can then seek and decode in parallel, and our
reader can skip the scan. Deterministic if the frame size is fixed by position (C10).
Where: `docs/spec/eg-container.md` or the export writer. Test: write Friendster text as
4 MiB frames; decode at 16 threads with ruzstd.

**Safe claims and do-not-claim.** Citable: the seekable format is a multi-frame zstd
file with a final skippable seek-table frame (magic 0x184D2A5E) of 4-byte sizes, so a frame
is at most 4 GiB; any zstd decoder reads it. pzstd decodes 6.78 GB/s at 16 cores on
multi-frame input and 0.88 GB/s on single-frame input (knespel-2023-rapidgzip, Table 4).
Do not claim: that the spec is final (v0.1.0, "initial version").

**Citation leads.** None scholarly.

**Decision proposed.** adopt for our own zstd outputs (fixed frame size + seek table);
for inputs, keep the current frame scan.
