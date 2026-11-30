---
id: ladisa-2023-supply-chain
title: "SoK: Taxonomy of Attacks on Open-Source Software Supply Chains"
authors: Piergiorgio Ladisa, Henrik Plate, Matias Martinez, Olivier Barais
year: 2023
venue: IEEE S&P 2023
doi: 10.1109/SP46215.2023.10179304
arxiv: 2204.04008
record: arxiv:2204.04008 (v2)
fulltext: https://arxiv.org/pdf/2204.04008
local: /home/tux/graphlab/papers/r7-trust/2023-ladisa-sok-supply-chain.pdf sha256:d7860eb239914621d49c69f6cac2c76fbdc97777ec65fcc8fd64434678a45033
read: partial
read_parts: [abstract, §I–III (method), §IV taxonomy overview, §V safeguards and the expert/developer surveys (Table I discussion), §VI ecosystems]
retrieved: 2026-11-30
area: r7-trust
cites: [ohm-2020-backstabber, lamb-2022-reproducible]
cited_by: []
---
**Problem and contract.** How do attackers get malicious code into open-source artefacts
that others run, and which safeguards address which vectors at what cost?

**How it works.** A literature review plus 94 real incidents give an attack tree of 107
vectors (contributions, VCS, build, distribution, dependency resolution, accounts), mapped
to 33 safeguards. 17 experts rated utility and cost; 134 developers reported awareness and
use.

**Results, with their conditions.** Best utility-to-cost (expert ratings): protect the
production branch, remove unused dependencies, version pinning (§ V-B). Worst: build
dependencies from sources. Merge-request review had the highest mean utility (4.6).
Reproducible builds: utility 5 from 10 of 17 experts, cost 4–5 from 12 of 17. The three
safeguards developers use most: removing unused dependencies, version pinning,
vulnerability scanners in CI. Cargo and Go were not hit by dependency confusion; Maven,
npm, pip, NuGet and Composer were (§ VI).

**Limits.** Ratings are opinions of small samples; no measured incident reduction.

**Takeaways for Everygraph.** Our state (checked 2026-11-30): pinning **level**
(`Cargo.lock` with `--locked`; every action pinned by SHA); scanner **level** (`cargo deny`
with RustSec advisories); bans and licences **ahead** of most projects (`deny.toml`).
Gaps, cheapest first:
1. **Unused dependencies**: no check in CI. `cargo machete` (fast, heuristic) or
   `cargo udeps` (nightly, exact) in the weekly job. Cost: one job; risk: false positives
   from macros.
2. **Branch protection and required review on `main`** is an owner setting (GitHub). It
   needs the owner's hands; the agents commit through pull requests already.
3. **Build-time code**: 216 third-party packages; 50 have build scripts and 13 are
   procedural macros (`cargo metadata --offline`, all features, 2026-11-30). They run on
   every developer machine and CI runner. Audits (cargo-vet with imported audits from
   Mozilla, Google and others) cover the most-used crates cheaply; a full audit is not
   proportionate for one maintainer.
4. Reproducible builds: high utility, high cost; for wheels and binaries only after 0.1.

**Safe claims and do-not-claim.** Safe: "experts rated pinning, pruning unused
dependencies and branch protection as the cheapest useful safeguards." Do not present the
ratings as measured effectiveness.

**Citation leads.** Ohm et al. 2020; SLSA framework; Zimmermann et al. USENIX Security 2019
(npm); Vu et al. (lastpymile, 2021); cargo-vet docs; Sigstore (CCS 2022); OpenSSF Scorecard.

**Decision proposed.** adopt 1 now; ask the owner for 2; defer 3–4 to the release plan.
