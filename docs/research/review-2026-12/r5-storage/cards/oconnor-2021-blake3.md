---
id: oconnor-2021-blake3
title: "BLAKE3: one function, fast everywhere"
authors: Jack O'Connor, Jean-Philippe Aumasson, Samuel Neves, Zooko Wilcox-O'Hearn
year: 2021 (spec version 20211102173700)
venue: specification, BLAKE3-team/BLAKE3-specs
doi: none
record: none (no Crossref/arXiv record; Semantic Scholar search returned 429, pending). Bibliographic data from the PDF title page.
fulltext: https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf @ ac784c9f22a48327782f042ec2f4d8126b3b1744
local: /home/tux/graphlab/papers/r5-storage/2021-oconnor-blake3.pdf sha256:ce179e62f29a6e43ec1ac2fe62b5e063a18632cf936c430d1373bfa0b81fb349
code: https://github.com/BLAKE3-team/BLAKE3 @ 282d06646f0f47d90091e3413d0be2ba5bee3b1e (CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception), crate version 1.8.8
read: partial
read_parts: [§§1, 2.1-2.6, 3 (text, Figs. 3-4), 5.1-5.4, 6.4, 6.5, 7.1, 7.5, 7.6; code: Cargo.toml features, build.rs 281-380, src/hazmat.rs 1-80, 180-220, 286-380]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: [bao-2025]
---
**Problem and contract.** A cryptographic hash (128-bit security, 256-bit default output,
extendable output) built as a binary Merkle tree over 1 KiB chunks (§2.1). The output is a
pure function of the input bytes and mode; there are no variants (§1).

**How it works.** Chunks of 1,024 bytes are leaves; left subtrees are complete and hold a
power-of-two number of chunks >= the right sibling (§2.1). Each chunk is compressed with
its chunk index as counter (§2.4, §7.5), so equal chunks at different positions get
different chaining values (CVs). Parent node = one compression of the two child CVs
(§2.5). Flags separate chunks, parents and root (Table 3, §7.7). An incremental hasher
keeps a stack of at most 54 CVs, 1,728 bytes (§5.4). Multi-threading splits the input
recursively at the largest power-of-two chunk count (§5.2).
Verified streaming (§6.4): to verify one chunk, fetch the parent nodes on its path from
the root (64 bytes each) and check each CV against the parent above. Parents in pre-order
next to the chunks cost "two CVs per chunk, or 6.25%". A reader that seeks must first
verify the final chunk to trust the length. Incremental update (§6.5): rewriting bytes in
place re-hashes only the changed chunks and their ancestors; insertions shift everything.

**Results, with their conditions.** Single thread, AWS c5.metal (Cascade Lake-SP,
AVX-512): peak 4x BLAKE2b, 8x SHA-512, 12x SHA-256 (abstract, Fig. 3); throughput is stable
from 16 KiB of input (§3). 1 KiB chunks reach at least 90% of the peak of a 64 KiB chunk
size (§7.1). Multi-threaded scaling on 48 cores in Fig. 4. These are the authors' numbers
with their assembly kernels, not the pure-Rust build.

**Limits.** Ours, from the code: on x86_64 the default build uses assembly and a C
compiler for SSE4.1/AVX2/AVX-512; on aarch64 NEON is C intrinsics (build.rs 335-370). The
`pure` feature, which Everygraph already sets (`crates/everygraph-format/Cargo.toml:17`,
`crates/everygraph-determinism/Cargo.toml:16`), keeps Rust intrinsics for SSE2/SSE4.1/AVX2,
drops AVX-512, and on aarch64 drops NEON entirely (portable code only). wasm32 SIMD is
pure Rust (`wasm32_simd` feature, build.rs 296-301). The `hazmat` module (subtree CVs,
`set_input_offset`, `merge_subtrees_*`) is marked hazardous and needs careful testing
against `blake3::hash` (hazmat.rs 1-30).

**Takeaways for Everygraph.**
(a) Container. The `.eg` section hash is "BLAKE3 of the section's length bytes"
(`docs/spec/eg-container.md` § 4). That value already is the root of a BLAKE3 tree over the
section. So the section can be verified piecewise, without any change to header, TOC or
existing hashes: store the CVs of the tree down to some granularity G as an extra derived
section (an "outboard"), and a reader of one range fetches the range plus the
log2(section/G) parent nodes on its path. Today a section is checked only when it is used
for something that must be right, never on open (`eg-container.md` § 7), so point queries,
the block cache (m2-23) and HTTP range reads (m9-01) consume unverified bytes. Size of the
outboard, by arithmetic: about 64 bytes per leaf of size G, so 6.25% at 1 KiB (Bao's
default), 1.56% at 4 KiB, 0.39% at 16 KiB, 0.1% at 64 KiB. Sections start on 4 KiB
boundaries, and subtrees of 2^k KiB start at multiples of 2^k KiB from the section start,
so G = 4 KiB or 64 KiB leaves line up with the file's pages and with the block cache's
4 KiB-aligned spans. The outboard bytes are a deterministic function of the section and
G. Building it costs no second pass if done while the section is hashed (`hazmat`
`finalize_non_root` per subtree, then merges). (b) Columns: says nothing. (c) Segments:
§6.5 says nothing new for append-only runs; each new section gets its own tree.
Where: an ADR amendment to 0007 or a new issue next to m9-01 ("verified range reads");
`docs/spec/eg-container.md` § 5 would need a kind for "hash tree of section X".
Risks: hazmat misuse (wrong offsets give garbage CVs); the 2 GiB allocation rule is not at
risk (CVs are tiny). Alternatives: a plain per-4 KiB-page hash list (simpler, 32 B per page
= 0.78%, but a second hash per page and not tied to the section hash); CRC per page (no
authenticity). Cheapest falsifiable test: build CVs at G = 4, 16, 64 KiB for every section
of the lj `.eg` with `hazmat`, check that merging them reproduces each TOC hash, and
measure bytes added and hashing time against plain `blake3::hash` (interleaved A/B).

**Safe claims and do-not-claim.** Safe: "BLAKE3 is a binary tree hash over 1 KiB chunks;
any chunk can be verified against the root with the parent nodes on its path, at a
6.25% space cost for a full tree at 1 KiB (O'Connor et al., spec §6.4)". Do not claim the
spec's speed numbers for the `pure` build or for wasm; they were measured with assembly on
AVX-512. Do not claim the spec defines coarser outboards; that is Bao/`hazmat` usage built
on §2.1.

**Citation leads.** Bao (bao-2025); the `bao-tree` crate used by iroh (chunk groups;
not read); KangarooTwelve (contrast, infinite fanout, §7.6); Tree Hash Exchange format and
BitTorrent BEP 30 (§6.4); Sufficient conditions for sound tree hashing (Bertoni et al.,
ePrint 2009/210).

**Decision proposed.** experiment: a verified-range-read outboard built on the existing
section hashes (see takeaways). Keep `pure`; note that aarch64 then hashes without SIMD.
