---
id: dietz-2012-overflow
title: Understanding Integer Overflow in C/C++
authors: Will Dietz, Peng Li, John Regehr, Vikram Adve
year: 2012
venue: ICSE 2012 (34th International Conference on Software Engineering), 760–770; extended in ACM TOSEM 25(1), 2015, doi 10.1145/2743019
doi: 10.1109/ICSE.2012.6227142
record: crossref:10.1109/ICSE.2012.6227142
fulltext: https://www.cs.utah.edu/~regehr/papers/overflow12.pdf (author copy)
local: /home/tux/graphlab/papers/r7-trust/2012-dietz-integer-overflow.pdf sha256:1938bb339678875ad55dd17a3c8a8d20e8db094c9d91f7d18d821fb8460d91cc
read: full
read_parts: [abstract, §I–III (IOC, Table I, Table II taxonomy, overhead §III-D), §IV-A–E (Table III, time bombs, Table IV, wild bugs), §VI conclusion]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** How common are integer overflows in real C/C++ code, which are
intended, and which are bugs? Dynamic checking (IOC, a Clang front-end pass) of signed and
unsigned overflow, shifts, division, lossy conversions.

**How it works.** IOC inserts precondition or CPU-flag checks at the AST level and logs
operator, types and values (§III). Taxonomy (Table II): intentional vs unintentional ×
undefined vs defined. Type 3 (unintentional, undefined) and Type 4 (unintentional,
defined — e.g. unsigned wraparound) are implementation errors; Type 1/3 can be "time
bombs" that a later optimizer exploits.

**Results, with their conditions.** SPEC CINT2000 "ref" inputs (§IV-C, Table III): 219
static overflow sites in 8 of 12 benchmarks; 148 unsigned, 71 signed; most common uses:
hashing 128, overflow checks needing -fwrapv 37, bit manipulation 25, RNG 6; "the vast
majority … were not bugs" — overflow by itself is not a good bug indicator. 254.gap loops
forever unless -fwrapv (§IV-C9). Time bombs: SafeInt's −INT_MIN broken by a newer G++;
CERT IntegerLib's own overflow check overflows (§IV-E2). Undefined overflows reported in
SQLite (13), PHP (30), Firefox (18), GCC (71), PostgreSQL (29), Python (28), and others;
only Kerberos, libpng and libjpeg were clean. Overhead: precondition checks −0.5% to
191%, mean 44% (§III-D).

**Limits.** C/C++ semantics; dynamic, so only executed paths; SPEC is not a parser corpus.

**Takeaways for Everygraph.** In Rust signed overflow is not undefined, but release
builds **wrap silently** unless `overflow-checks` is on. Our `[profile.release]`
(Cargo.toml l. 101–106) does not set it; dev, test and cargo-fuzz builds have it
(cargo-fuzz 0.13.2 adds `-Cdebug-assertions` unless `-O`; `tools/fuzz.sh` does not pass
`-O`). So fuzzing finds overflow as a panic, but the shipped binary turns the same input
into a wrapped size — a Type 4 error that then indexes or allocates wrongly. Clippy's
`cast_possible_truncation`/`cast_possible_wrap`/`cast_sign_loss` are on (Cargo.toml
l. 55–58) but `arithmetic_side_effects` is not.
Rule R-arith (readers): all arithmetic on values from the input uses `checked_*` (or
`u128`) and returns a typed error; never plain `+`/`*`. Cheapest proofs: (a) build the
fuzz replay once in release **without** overflow checks and compare outcomes with the
checked build (any difference = silent wrap reachable); (b) or set `overflow-checks =
true` for the reader crates in release and measure cost on the ingest benchmark (Dietz's
44% mean is for C everywhere, not for header parsing — expect far less). arrow-rs #11516
(RLE run length `* 8` unchecked; panics in debug, wraps in release) and #12099 (varint
of > 10 bytes wraps via `wrapping_shl`) are this class in the Parquet crate (2026).

**Safe claims and do-not-claim.** Safe: "intentional wraparound is common, so overflow
detection needs explicit intent (Dietz et al., 219 sites in SPEC CINT2000)". Do not
transfer C undefined-behaviour time bombs to safe Rust; the Rust risk is silent wrap.

**Citation leads.** TOSEM 2015 extended version; Brumley et al. RICH (NDSS 2007);
Wang et al. KINT (OSDI 2012); Rust RFC 560 (integer overflow); clippy
`arithmetic_side_effects`.

**Decision proposed.** adopt R-arith; experiment (a) this milestone; decide (b) from
its result.
