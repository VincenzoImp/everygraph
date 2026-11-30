---
id: libdeflate-2026
title: libdeflate (and the Rust binding libdeflater)
authors: Eric Biggers (libdeflate); libdeflater maintainers
year: 2026
venue: software
record: none (software)
fulltext: https://github.com/ebiggers/libdeflate ; https://github.com/libdeflater/libdeflater
local: none (README read online)
code: https://github.com/ebiggers/libdeflate (MIT; commit not recorded); libdeflater 1.26.1 on crates.io, 2026-09-17
read: partial
read_parts: [libdeflate README (licence, performance claim, "no support for streaming"), crates.io metadata of libdeflater and libdeflate-sys]
retrieved: 2026-11-30
area: r5-storage
cites: []
cited_by: []
---
**Problem and contract.** Whole-buffer DEFLATE/zlib/gzip in C; "no support for
streaming" (README); the caller must know an output bound.

**How it works.** Not read beyond the README.

**Results, with their conditions.** README claims "significantly faster than zlib" with no
number. Third-party: 118 MB/s compressed input on a 2.3 GHz Xeon E5-2670 v3
(kerbiriou-2019-pugz, Table II).

**Limits.** C; whole-buffer only, so a 30 GB file needs chunked framing (BGZF-like) to
use it; libdeflater wraps the C library (`libdeflate-sys`), so it breaks the no-C rule.

**Takeaways for Everygraph.** Not usable in the core (C, no streaming). zlib-rs is already
within reach of zlib-ng and of ISA-L on one core (zlib-rs-2026, rapidgzip-core-2026), so
there is no single-thread case for a C inflate.

**Safe claims and do-not-claim.** Citable: whole-buffer only, "no support for
streaming" (README). Do not claim: any speed (the README gives none; 118 MB/s comes from
kerbiriou-2019-pugz, Table II).

**Citation leads.** None.

**Decision proposed.** reject — C dependency, no streaming.
