---
id: vortex-2026
title: "Vortex: columnar file format and compressed arrays (code and specification card)"
authors: Vortex contributors (SpiralDB, Linux Foundation project)
year: 2026
venue: software
doi: none
record: none (software; no scholarly record; repository metadata)
fulltext: https://github.com/vortex-data/vortex (docs/specs/file-format.md, docs/specs/versioning.md)
local: /home/tux/graphlab/scratch/competitors/vortex
code: https://github.com/vortex-data/vortex @ 9752f88499d23f9928b02aaa5bd4c4cc2f200ba6, 2026-11-30 (Apache-2.0)
read: code
read_parts: [docs/specs/file-format.md, docs/specs/versioning.md, docs/concepts/layouts.md, vortex-file/flatbuffers/vortex-file/footer.fbs, vortex-file/src/segments/writer.rs:85-110, vortex-file/src/writer.rs:950-965, vortex-compressor/src/compressor/sample.rs:25-140, encodings/elias-fano/src/lib.rs:1-40, wasm-test/Cargo.toml, Cargo.toml deps]
retrieved: 2026-11-30
area: r5-storage
cites: [kuschewski-2023-btrblocks, afroozeh-2023-fastlanes, arrow-2026-format]
cited_by: []
---
**Problem and contract.** A columnar file format and a library of compressed in-memory
arrays, in Rust, that canonicalize to Arrow. Read compatibility is promised for frozen
"editions" from crate 0.36.0 and edition `core2025.05.0` (docs/specs/file-format.md:3-9).
Files are written once.

**How it works.** File (file-format.md:33-40): magic `VTXF`, data segments with optional
padding, a postscript (FlatBuffer, at most 65,527 bytes), `u16` version, `u16` postscript
length, magic. The postscript locates the dtype, layout, statistics and footer segments
and up to 16 user metadata segments, each `(offset u64, length u32, alignment exponent
u8)` (footer.fbs:25-53). Reading needs at most two round trips: a 64 KiB tail read covers
the postscript (footer.fbs:8-22). Segment alignment is the alignment of the segment's
first buffer, padded on write (segments/writer.rs:91-108); there is no fixed page
alignment. Segment length is `u32`. The data is a tree of *layouts* (flat, struct,
chunked, dictionary, zoned with statistics; docs/concepts/layouts.md). Arrays use
cascaded encodings chosen by a BtrBlocks-style sampling compressor (`vortex-btrblocks`,
`vortex-compressor`); the sample RNG has a fixed seed "ensuring deterministic compression
output" (sample.rs:40-41, 107). Encodings in the tree include FastLanes bit-packing/FOR/
delta (crate `fastlanes`), ALP, FSST, Pco, Zstd, sparse, run-end, and an Elias–Fano and
unary encoding that is *not* yet in a file edition (encodings/elias-fano/src/lib.rs:15-16).
Compatibility works by wire IDs per edition; a writer can target an older edition
(versioning.md). Embedding Wasm decoders in files is proposed, not implemented
(file-format.md:121-124).

**Results, with their conditions.** None read: the card is about the format and code, not
benchmarks. A `wasm-test` crate builds `vortex` with the `files` feature for
`wasm32-unknown-unknown` (wasm-test/Cargo.toml:1-24), so the file path is meant to work in
wasm; Zstd is a C dependency, behind features (Cargo.toml:299).

**Limits.** No checksum or hash at any level: the write summary carries `// TODO(ngates):
add a checksum` (vortex-file/src/writer.rs:960), and the segment specs have none. No
update or commit protocol: a file is written start to end. Segments are not page-aligned
by rule. `u32` segment length limits a segment to 4 GiB. The API follows semver with
frequent breaking changes; the format promise covers files, not code.

**Takeaways for Everygraph.**
- (a) Container: Vortex confirms the parts `.eg` already has (metadata at a known place,
  open in two reads, per-segment offsets) and lacks the parts `.eg` added (BLAKE3 per
  section, A/B header commit, 4 KiB alignment). Nothing to adopt. Its edition scheme
  (a writer targets an older reader's set of wire IDs) is a cleaner version of `.eg`'s
  required/optional feature bits plus codec values (`eg-container.md` § 10); worth one
  paragraph in m2-36 (format freeze): a writer option "write for format 1.0 readers".
- (b) Property columns: the only mature pure-Rust (Apache-2.0) BtrBlocks/FastLanes
  stack, with a seeded deterministic compressor and canonical decode to Arrow. If `.eg`
  ever adds a compressed column codec, encoding one column as a Vortex array inside a
  section is the cheapest path; the cost is a large dependency and an unstable API.
  Cheapest test: compress the orkut weight and a time column with `vortex-btrblocks`,
  check that two runs give identical bytes, compare size and decode time with raw Arrow.
- Its Elias–Fano encoding shows interest in sorted integer sequences, but it is not in a
  frozen edition: no interop value for `.eg`'s index today.
- (c) Static base plus segments: says nothing (no appends; a table of many files is left
  to table formats).

**Safe claims and do-not-claim.** Safe: "Vortex 2026 files carry no checksum (writer.rs:960)
and no page alignment rule"; "its compressor seeds sampling with a fixed seed for
deterministic output (sample.rs:40)". Do not claim: performance numbers (none read); that
the wasm build covers every encoding; that the Wasm-in-file idea is implemented.

**Citation leads.** BtrBlocks, FastLanes, ALP, FSST, Pco (arXiv 2502.06112), AnyBlox and
F3 (Wasm decoders in files; part A of this bundle), Lance (part A).

**Decision proposed.** monitor — no change to the container; note the edition idea for
m2-36; Vortex is the first candidate if a compressed column codec is ever tested.
