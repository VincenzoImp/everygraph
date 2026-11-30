---
id: zoghbi-2026-cargo-scan
title: Auditing Rust Crates Effectively
authors: Lydia Zoghbi, David Thien, Ranjit Jhala, Deian Stefan, Caleb Stanford
year: 2026
venue: arXiv preprint (v1, 6 Feb 2026)
arxiv: 2602.06466
record: arxiv:2602.06466
fulltext: https://arxiv.org/pdf/2602.06466
local: /home/tux/graphlab/papers/r7-trust/2026-zoghbi-cargo-scan.pdf sha256:c9f58a9968b1176d9a46badf69e95a7a65c68d49ab1fd4b3c06813ec0a8e62d8
read: partial
read_parts: [abstract, §1, §2 (manual auditing does not scale; cargo-vet critique), §3 overview of the effect model (incl. build scripts and procedural macros as effects)]
retrieved: 2026-11-30
area: r7-trust
cites: [ladisa-2023-supply-chain]
cited_by: []
---
**Problem and contract.** Auditing third-party Rust code for supply-chain risk without
reading every line. Cargo Scan finds "effects" (file system, network, process, FFI, unsafe
operations, build-time code such as procedural macros) and tracks them across crate and
module boundaries, so an auditor reads only flagged sites, with call-graph context.

**Results, with their conditions.** Auditing hyper and all its dependencies: a median of
0.2% of lines needed inspection compared with whole-crate review; 69.2% of flagged effects
could be decided locally; about 3.5K of the top 10K crates classified safe automatically;
dangerous effects concentrate in about 3% of the crates that need review (abstract).
cargo-vet records approvals with unstructured comments, so audited crates may still need a
look, and trust-based sharing "does not really simplify the review process" (§ 2).

**Limits.** Preprint; the authors' own tool; one deep case study (hyper).

**Takeaways for Everygraph.** Our 216 third-party packages (50 build scripts, 13
procedural macros; ladisa-2023-supply-chain) are a small audit if only flagged effects are
read. Before the first release: run an effect scan once over the lock file and record what
each crate with build-time code or I/O does; re-run on lock-file changes. Alternatives:
cargo-vet with imported audits (cheap, shallow), or nothing beyond `cargo deny` (today).
Cost: an afternoon per pass, by inference from the 0.2% figure; the tool's maturity is
unknown. Cheapest test: run it on `Cargo.lock` and count flagged sites.

**Safe claims and do-not-claim.** Safe: "an effect-based scan cut the audit of hyper's
dependency tree to a median of 0.2% of lines." Do not claim the scan proves safety.

**Citation leads.** cargo-vet (Mozilla); cargo-crev; Cargo Sherlock (2025, trust costs);
"A Closer Look at the Security Risks in the Rust Ecosystem" (TOSEM 2023).

**Decision proposed.** experiment once before the first release; monitor the tool.
