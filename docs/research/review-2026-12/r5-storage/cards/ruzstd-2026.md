---
id: ruzstd-2026
title: ruzstd (zstd-rs) — pure-Rust zstd decoder and encoder
authors: Moritz Borcherding (KillingSpark) and contributors
year: 2026
venue: software (crates.io ruzstd 0.9.1, 2026-10-11; MIT)
record: none (software)
fulltext: https://github.com/KillingSpark/zstd-rs
local: none
code: https://github.com/KillingSpark/zstd-rs (commit not recorded; MIT)
read: partial
read_parts: [README (speed, encoder status, fuzzing); crates/everygraph-ingest/Cargo.toml:19–21]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** zstd decoding (and a slower encoder) in Rust; used by Everygraph
(`ruzstd 0.9.1`, pinned past RUSTSEC-2026-0344).

**How it works.** Not read beyond the README.

**Results, with their conditions.** README: ~3.5× slower than libzstd on enwik9.zst, ~1.4×
slower on an Ubuntu ISO (low ratio). No machine given. Fuzzed on random input and a
decode corpus. Encoder "does not yet reach the speed, ratio or configurability" of zstd.

**Limits.** Speed gap to libzstd; README does not mention wasm or unsafe.

**Takeaways for Everygraph.** Per core, assume libzstd 0.82 GB/s (EPYC 7702, Table 4 of
knespel-2023-rapidgzip) / 1.4–3.5 → 0.23–0.59 GB/s on a 2 GHz core; on multi-frame input
and 16 Zen 4 cores, ~4–9 GB/s (agent's estimate). Then Friendster text (32.4 GB) decodes
in ~4–8 s, close to the parse rate: multi-frame zstd is the input format to recommend
to users who can choose. Single-frame zstd stays one core (~0.3–0.6 GB/s, ~55–110 s).
Test: decode-only throughput of a 4 MiB-frame Friendster `.zst` at 1 and 16 threads.

**Safe claims and do-not-claim.** Citable: the README reports about 3.5× slower than
libzstd on enwik9.zst and about 1.4× on an Ubuntu ISO, with no machine given. Do not claim:
the 4–9 GB/s multi-frame figure (our estimate) as measured.

**Citation leads.** None.

**Decision proposed.** adopt (already adopted) — keep; document "multi-frame zstd" as the
fast compressed input.
