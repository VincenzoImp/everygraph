---
id: nimble-2026
title: "Nimble: columnar file format by Meta (code card)"
authors: Meta / facebookincubator contributors
year: 2026
venue: software
doi: none
record: none (software; no scholarly record; repository metadata)
fulltext: https://github.com/facebookincubator/nimble
local: /home/tux/graphlab/scratch/competitors/nimble
code: https://github.com/facebookincubator/nimble @ acead744054eb006da753390ba80d3b6a29212ce, 2026-08-07 (Apache-2.0)
read: code
read_parts: [README.md, dwio/nimble/docs/Encodings.md (first 60 lines), dwio/nimble/tablet/Constants.h:20-40, tablet/Postscript.h:25-75, tablet/TabletWriter.cpp:255-280 and 715-735, tablet/TabletReader.cpp:736-761, tablet/Footer.fbs:26-80, encodings/ directory listing]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [afroozeh-2025-fastlanesfile]
---
**Problem and contract.** A columnar format for very wide tables (thousands of columns or
streams, ML feature data), meant to replace ORC/Parquet inside Meta's Velox stack. The
README says it gives no stability or versioning guarantee yet, and discourages other
implementations of its spec ("a product, not a specification").

**How it works.** A file (a "tablet") holds stripes; each stripe holds streams; stream
offsets and sizes live in FlatBuffer stripe groups in the footer (Footer.fbs:26-80), with
named optional metadata sections (`columnar.schema`, `columnar.stats`, `columnar.indexes`,
Constants.h:34-39). The last 20 bytes are a postscript: footer size, compression type,
checksum type, an 8-byte checksum, major and minor version, magic `0xA1FA`
(Postscript.h:25-30). Streams are encoded per block with cascaded encodings (Trivial,
Constant, MainlyConstant, RLE, Dictionary, FixedBitWidth, Varint, Delta, FOR, PFOR, ALP,
FSST, Huffman, Sentinel, Nullable, SparseBool, Prefix; Encodings.md, encodings/) chosen
by pluggable selection policies; Zstd can be applied at each level.

**Results, with their conditions.** None read (no benchmark in the files read).

**Limits.** Integrity is one checksum over the whole file (XXH3-64 by default,
TabletWriter.h:71): the writer feeds every byte it writes into one running checksum
(TabletWriter.cpp:715-735); the reader's `calculateChecksum` re-reads the whole file in
chunks to check it (TabletReader.cpp:736-761). So a reader of one stream cannot check that
stream, and a 64-bit non-cryptographic hash detects accidental damage only. No update
protocol: written once. C++ with folly and Velox dependencies; no wasm path.

**Takeaways for Everygraph.**
- (a) Container: Nimble is the counter-example for per-section hashes. A whole-file
  checksum makes verification all-or-nothing and needs the whole file read; `.eg`'s
  BLAKE3 per section lets `verify` check the sections a reader uses and lets a range
  reader check one section (`eg-container.md` § 4; m2-14). Keep the `.eg` design.
- (b) Property columns: its encoding list overlaps BtrBlocks and FastLanes; nothing new
  for `.eg` beyond those cards.
- (c) Static base plus segments: says nothing.

**Safe claims and do-not-claim.** Safe: "Nimble checks integrity with one XXH3-64 checksum
over the whole file (TabletWriter.cpp:715-735, TabletReader.cpp:736-761)". Do not claim:
any performance property; a stable format (the README disclaims one).

**Citation leads.** The Nimble talk linked from the README (not watched); Bullion (CIDR
2024, Meta-adjacent wide-table format); Velox (PVLDB 2022).

**Decision proposed.** reject as a model for `.eg` integrity; monitor otherwise.
