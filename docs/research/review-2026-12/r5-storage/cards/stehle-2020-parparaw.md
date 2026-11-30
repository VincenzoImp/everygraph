---
id: stehle-2020-parparaw
title: "ParPaRaw: Massively Parallel Parsing of Delimiter-Separated Raw Data"
authors: Elias Stehle, Hans-Arno Jacobsen
year: 2020
venue: PVLDB 13(5), pp. 616–628
doi: 10.14778/3377369.3377372
arxiv: 1905.13415
record: crossref:10.14778/3377369.3377372
fulltext: https://arxiv.org/abs/1905.13415 (v2, 15 Apr 2020)
local: /home/tux/graphlab/papers/ingest-query/2020-stehle-parparaw.pdf sha256:aa2577df4cc38e754bb5ecc79a0dc6b3bd6df604d90b3e45bc0c194fc2e4dcb4
code: none linked in the paper; GitHub search not run (API rate limit, 2026-11-30)
read: full
read_parts: [§1–6, Tables 1–2, Figs. 1–13 (Figs. 10, 12, 13 read as plots only), refs]
retrieved: 2026-11-30
area: r5-storage
cites: [muehlbauer-2013-instantloading, ge-2019-speculativecsv, langdale-2019-simdjson]
cited_by: [ellmann-2026-csveee]
---
**Problem and contract.** Exact parallel parsing of delimiter-separated text (CSV per RFC 4180,
logs) on a GPU, with no sequential pre-pass and no restriction on the input. Parsing rules are a
DFA. Output: Apache Arrow columns in record order, with type conversion, optional validation,
column/record skipping, and type inference for numbers (§4.3).

**How it works.** Input is cut into tiny chunks (31 bytes per thread by default, §5.1). Each
thread runs one DFA copy per possible start state and writes a state-transition vector: start
state → end state (§3.1, Fig. 2). Composition of these vectors is associative, so an exclusive
parallel scan (Merrill–Garland single-pass scan) gives every chunk its true start state. Each
thread then re-runs one DFA and writes three bitmaps (record delimiter, field delimiter, control
symbol). Record offsets come from a prefix sum of `popcnt`s; column offsets from a scan over
(relative|absolute, count) pairs (§3.2, Fig. 4). Symbols are then stably radix-sorted by column
tag, and each column's concatenated string is indexed and converted, with thread, block or device
collaboration for long fields (§3.3). UTF-8 continuation bytes at a chunk start are skipped
(§4.2). GPU details: a register-resident array (MFIRA) and SWAR symbol matching (§4.5).

**Results, with their conditions.** GPU: NVIDIA Titan X (Pascal), 3,584 cores, 12 GB; host
Xeon E5-1650 v4. CPU baselines on a 4-socket Xeon E5-4650 (32 cores), 512 GB (§5). DFA with 6
states for RFC 4180.
- On GPU, data resident: up to 14.2 GB/s (abstract); 10 MB of yelp in ~1 ms (9.75 GB/s); 1 MB
  inputs reach only 2.1–2.7 GB/s (Fig. 10 text). First 512 MB of each dataset.
- Prefix scan < 2% of time for reasonable chunk sizes (§5.1, Fig. 9). Type conversion is about
  one third of the time on NYC taxi (5.2 B per field), ~20% on yelp.
- End to end with PCIe transfers: yelp reviews 4.8 GB (all fields quoted, 721 B/record) in
  0.44 s (§5.2, Fig. 13). Instant Loading could not parse yelp in parallel "due to its
  incomplete handling of quoted strings"; on NYC taxi (9.1 GB, no quoted newlines) Instant
  Loading on 32 cores is ~4× slower than ParPaRaw (text; exact bar values not in the text).
What is counted: end-to-end includes reading from RAM and writing Arrow back to host memory.
Determinism: exact; the scan makes output independent of thread or chunk counts.
Memory: tagged mode writes a 4-byte record tag per symbol; inline-terminated and vector-delimited
CSS modes reduce this (§4.1, Fig. 6). Streaming uses double-buffered partitions; 128–256 MB was
best (Fig. 12).

**Limits.** GPU only; no CPU implementation was measured. The work per byte is |S| times a
sequential DFA in the first pass. Per-chunk overheads dominate on small inputs. CPU baselines are
old (MonetDB, Spark, pandas, Instant Loading 2013). No released code found.

**Takeaways for Everygraph.**
1. Exact chunk-start resolution is cheap when the DFA is small. For RFC 4180 with `""` escapes,
   in/out-of-quote collapses to quote-count parity, so the transition "vector" is one bit per
   chunk plus a count: a per-chunk quote count, an exclusive XOR scan, then the parse. This is
   exact, deterministic, thread-count independent (D14) and needs no speculation. It is the path
   to take if m2-05 ever accepts line breaks inside quoted fields; today the product reader
   rejects them (crates/everygraph-ingest/src/text/mod.rs:34-37), so nothing is needed now.
2. Cost: one extra read of each chunk (or a fused pre-scan in cache), versus csveee's
   speculation. With 4 MiB chunks the scan is negligible; the extra pass over text is the cost.
3. Line numbers: the same scan pattern (per-chunk newline count, exclusive prefix sum) gives
   absolute line numbers for error messages; our reader already does per-part line counts.
4. GPU path: out of scope (no GPU in the core).

**Safe claims and do-not-claim.** Safe: "ParPaRaw resolves parse context exactly with a
parallel scan over per-chunk DFA transition vectors, without a sequential pass"; "4.8 GB of
quoted CSV parsed end to end in 0.44 s on a Pascal GPU including PCIe". Do not claim CPU
throughput from this paper, or that it beats modern CPU parsers (no such comparison).

**Citation leads.** Merrill & Garland, single-pass prefix scan with decoupled look-back (NVIDIA
TR 2016; low). Hillis & Steele, data-parallel algorithms (1986) and Fischer's parallel FSM (1975;
low, background). Dziedzic et al., "DBMS data loading: an analysis on modern hardware" (ADMS 2016;
medium: loading is CPU-bound). RAPIDS cuDF CSV reader (low).

**Decision proposed.** defer — keep as the exact method for multi-line quoted fields if a user
story needs them; record it in m2-05 as the chosen design for that case.
