---
id: lamb-2022-reproducible
title: "Reproducible Builds: Increasing the Integrity of Software Supply Chains"
authors: Chris Lamb, Stefano Zacchiroli
year: 2022
venue: IEEE Software 39(2)
doi: 10.1109/MS.2021.3073045
arxiv: 2104.06020
record: arxiv:2104.06020
fulltext: https://arxiv.org/pdf/2104.06020
local: /home/tux/graphlab/papers/r7-trust/2022-lamb-reproducible-builds.pdf sha256:eb185aea7b52f91376ae67c05be36e2f3910398bba95cfdb16857e383c175dc0
read: full
read_parts: [all (short magazine article)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ladisa-2023-supply-chain]
---
**Problem and contract.** A user can review source but runs binaries. A build is
reproducible when anyone can rebuild bit-for-bit identical artefacts from the same source,
environment and instructions (Definition 1), so independent rebuilders can vouch for a
binary.

**How it works.** Remove sources of variation: timestamps (`SOURCE_DATE_EPOCH`), build
paths, file order, locale, hash-map iteration order (Listing 3), uninitialized memory;
record the build environment; compare with independent rebuilds.

**Results, with their conditions.** Debian, the project's main case, reached over 95% of
its 30,000+ source packages reproducible in its test framework (text, about seven years of
work).

**Limits.** Experience report; reproducibility does not prove the source is benign.

**Takeaways for Everygraph.** Our determinism rules (fixed hashers, no clock in results,
sorted outputs) are the same discipline for results; extending it to artefacts is cheap
for Rust binaries and wheels: build twice in CI in different paths and compare hashes
(with `--remap-path-prefix` and `SOURCE_DATE_EPOCH`). Where: the release workflow (m8),
before the first binary release. Cost: one CI job; risk: non-reproducible inputs from
build scripts (see ladisa-2023-supply-chain). Cheapest test: build `everygraph-cli` twice
in two directories on one runner and diff the binaries.

**Safe claims and do-not-claim.** Safe: "reproducible builds let third parties verify
that a binary matches its source." Do not claim they prevent a malicious source change.

**Citation leads.** Thompson "Reflections on trusting trust" (1984); Wheeler diverse
double-compiling (2005); reproducible-builds.org; Sigstore.

**Decision proposed.** defer to the first binary release; then adopt the double-build check.
