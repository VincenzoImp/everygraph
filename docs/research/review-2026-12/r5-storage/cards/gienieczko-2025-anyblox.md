---
id: gienieczko-2025-anyblox
title: "AnyBlox: A Framework for Self-Decoding Datasets"
authors: Mateusz Gienieczko, Maximilian Kuschewski, Thomas Neumann, Viktor Leis, Jana Giceva
year: 2025
venue: Proceedings of the VLDB Endowment 18(11), 4017-4031
doi: 10.14778/3749646.3749672
record: crossref:10.14778/3749646.3749672
fulltext: https://www.vldb.org/pvldb/ (PVLDB open access; local copy read)
local: /home/tux/graphlab/papers/ingest-query/2025-gienieczko-anyblox.pdf sha256:f478a12bc150622f4211a1f1cf17dd4baf7fa7b3c326401bbcad50c601f16622
code: https://github.com/AnyBlox/vldb-2025 (artifact; not cloned)
read: full
read_parts: [§1-6 (pp. 4017-4027), Tables 1-2, Figs 1-9 captions and text, multithread table in §5.3; reference list skimmed]
retrieved: 2026-11-30
area: r5-storage
cites: [arrow-2026-format, parquet-2026-format]
cited_by: []
---
**Problem and contract.** The N x M problem: N systems each need code for M formats, so
new encodings are not adopted (§1, Fig. 1). AnyBlox bundles data with a WebAssembly
decoder that turns any encoding into Arrow record batches; a host links `libanyblox`
(Rust, Wasmtime/Cranelift) and asks for tuple ranges (§3). Read-only; projection
pushdown only, no predicate pushdown (§4.6).

**How it works.**
- Decoder API (§3.5): one function `decode_batch(data, data_length, start_tuple,
  tuple_count, state, projection_mask)`; all pointers are `i32` into linear memory. The
  decoder cannot make system calls, has no clock or randomness, gets a zeroed state page
  per job, and must be correct on the first call, so the same file and parameters give
  equivalent results (§3.5, p. 4022).
- Metadata (§3.3): schema, row count, decoded-size estimate, minimum batch size;
  optionally a decoder URI and a cryptographic checksum of the decoder, so a host may
  download it or swap in a native decoder for a well-known URI.
- Memory (§3.6): the dataset file descriptor is memory-mapped *into* the decoder's linear
  memory (read-only), after the module's initial pages; the decoder's allocations follow.
  Each thread keeps an 8 GiB guarded virtual reservation (Wasmtime's 32-bit software
  fault isolation) and reuses it across jobs. Remote files must be downloaded first.
- Embedding in Parquet (§4.4): a "decoder page" followed by opaque pages decoded by it,
  prototype in parquet-rs.

**Results, with their conditions.** 32-core Xeon Gold 6430, 256 GB; median after two
warm-up runs, so disk reads, compilation and thread start are excluded (§5).
- TPC-H SF20 lineitem in DataFusion, single thread: Vortex (native or in AnyBlox) has more
  than 2x lower scan latency than Parquet/Snappy with predicate pushdown off; AnyBlox vs
  native Vortex: +5 % scan latency, +1 % total (§5.2, Fig. 6).
- DuckDB, full TPC-H SF20 workload: native table 47.4 / 978.2 MT/s, AnyBlox (Vortex) 33.7 /
  593.2, Parquet (Snappy) 16.5 / 396.3 at 1 / 32 threads (§5.3 table).
- Decoder microbenchmarks (§5.5): run-end decoding native ~40 % faster than Wasm, scalar
  and SIMD (Wasm v128 vs SSE2); Wasm SIMD 2.5x faster than Wasm scalar; FSST in Wasm
  >43 % slower. Batch sizes 10^4-10^7 are stable. Decoders compile in ~2 ms, ~30 kB;
  first job per thread costs 3-10 ms to map 8 GiB.
- Integration cost: 461-1305 LoC and 2-15 person-days per host (Table 2).
- Left out: cold reads from disk; files over 4 GB (ClickBench was split into 4 files,
  §5.3.2); remote data; a host that is itself Wasm; write path; corruption or hostile
  inputs beyond the sandbox argument.

**Limits.** The authors state the 4 GB per-file limit of 32-bit Wasm (§3.7) and say
Wasm64 is incompatible with their 8 GiB guard trick (§5.5.2). Their explanation of the
FSST slowdown ("Wasm is 32-bit, which forces it to emulate one 8-byte read with two
4-byte reads", §5.5.2) is doubtful: wasm32 has native `i64.load`; only the address space
is 32-bit. Do not repeat it without checking the decoder code. Security rests on
Wasmtime/Cranelift correctness (§3.1.2). Whole-file mmap rules out positional reads over
HTTP.

**Takeaways for Everygraph.**
- (a) Container. Two points transfer. First, AnyBlox's per-file 4 GB cap comes from
  mapping the whole file into wasm32 linear memory; `.eg` avoids it by design (positional
  reads only, no allocation above 2 GiB, eg-container § 3), and this paper is evidence
  that the design choice matters for wasm32. Second, its decoder determinism argument (no
  syscalls, zeroed state, idempotent calls) is a cheap model for Everygraph's wasm32
  build: the same section bytes and parameters must give the same output. It says
  nothing on hashes, A/B commits or crash safety; the decoder checksum in §3.3 protects
  code, not data.
- (b) Property columns. AnyBlox chooses Arrow as the one output format (§3.2) for the
  same reasons Everygraph chose Arrow IPC for property columns: wide support and
  zero-copy hand-off (DataFusion zero-copy; DuckDB/Spark convert). It also shows the cost
  of the alternative: a better encoding (Vortex) wins over Parquet on scans even through
  Wasm, but loses 30-40 % against the engine's own native table (§5.3 table). For `.eg`
  this supports raw Arrow buffers for hot columns and does not argue for shipping
  decoders. Wasm SIMD numbers (v128 only, ~40 % behind SSE2 for RLE) are a useful prior
  for Everygraph's own wasm32 kernels and the Stream VByte wasm decoder.
- (c) Base plus segments: says nothing.
- Embedding decoders in `.eg`: reject, for the reasons in zeng-2025-f3 (closed format
  set, wasm host problem, attack surface, runtime size), plus AnyBlox's whole-file
  mapping.

**Safe claims and do-not-claim.** Safe: "self-decoding files with Wasm decoders reached
within 5 % of native scan latency for Vortex in DataFusion (Gienieczko et al. 2025,
§5.2), warm, single thread"; "AnyBlox limits each mapped file to 4 GB because of 32-bit
Wasm addressing (§3.7)". Do not claim: cold-cache or remote performance; that Wasm cannot
do 8-byte loads; that the sandbox is proven safe (it relies on the runtime).

**Citation leads.** Faasm (shared memory mapping for Wasm); Jangda et al. (Wasm vs
native, ATC 2019); Kuschewski et al., BtrBlocks (SIGMOD 2023); Vortex (code); Substrait
for portable predicates; DuckDB blog "Query engines: gatekeepers of the Parquet file
format" (2025) on writers avoiding new Parquet encodings. F3 (zeng-2025-f3) is the
parallel work; neither paper cites the other.

**Decision proposed.** reject (self-decoding files for `.eg`); monitor (as evidence for
Arrow as the hand-off format and for positional reads under wasm32).
