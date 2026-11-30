---
id: ohm-2020-backstabber
title: "Backstabber's Knife Collection: A Review of Open Source Software Supply Chain Attacks"
authors: Marc Ohm, Henrik Plate, Arnold Sykosch, Michael Meier
year: 2020
venue: DIMVA 2020
doi: 10.1007/978-3-030-52683-2_2
arxiv: 2005.09535
record: arxiv:2005.09535
fulltext: https://arxiv.org/pdf/2005.09535
local: /home/tux/graphlab/papers/r7-trust/2020-ohm-backstabber.pdf sha256:a4e53919a17daaf96f456b13f66993f9913e9c7d45247fd5b0dafae4bf09b2fe
read: partial
read_parts: [abstract, §1, §3 (attack tree), §4 dataset, §5 findings (Fig. 5–7)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [ladisa-2023-supply-chain]
---
**Problem and contract.** What do real malicious packages do, and how are they injected?
174 malicious packages (npm, PyPI, RubyGems) used in real attacks, 2015–2019.

**Results, with their conditions.** On average a malicious package was available 209 days
before it was reported (median 67, max 1,216; Fig. 5). 56% trigger at install time
(install scripts), 43% at run time; RubyGems has no install hooks, so all of its cases run
at run time (Fig. 6). Typosquatting and account takeover are the common injections.

**Limits.** Interpreted ecosystems; no Cargo cases in the dataset.

**Takeaways for Everygraph.** Cargo's install-time equivalent is build scripts and
procedural macros, which run at build time; we have 50 and 13 of them among 216
third-party packages (see ladisa-2023-supply-chain). The months-long exposure supports
pinning with deliberate updates (our `Cargo.lock` and SHA-pinned actions) over
always-latest. Nothing new to build now.

**Safe claims and do-not-claim.** Safe: "in that dataset, most malicious packages acted at
install time and stayed available for months." Do not transfer the percentages to Cargo.

**Citation leads.** Ladisa et al. 2023; Zahan et al. (npm weak links, ICSE-SEIP 2022);
RustSec advisories of malicious crates (e.g. `rustdecimal`, 2022) — not read.

**Decision proposed.** monitor.
