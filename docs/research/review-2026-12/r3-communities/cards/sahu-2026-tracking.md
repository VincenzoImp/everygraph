---
id: sahu-2026-tracking
title: Efficient Tracking of Communities on Evolving Graphs with Leiden Algorithm
authors: Subhajit Sahu
year: 2026
venue: HPDC 2026, pp. 498–508
doi: 10.1145/3806645.3807601
record: openalex W7168028199 (openalex (works?filter=authorships.author.orcid:0000-0001-5140-6578), oa_status hybrid, CC-BY)
fulltext: https://arxiv.org/abs/2410.15451 (v1, 2024, the preprint "Heuristic-based Dynamic Leiden Algorithm for Efficient Tracking of Communities on Evolving Graphs")
local: /home/tux/graphlab/sota-2026-11-26/papers/communities/2026-sahu-dynamic-leiden-hpdc.pdf sha256:7c70340a5ac491e1b4b65ee59d3ff5561d6960de26a08e67a1e539815adf93c0 (the arXiv v1 text, not the ACM version)
code: https://github.com/puzzlef/leiden-communities-openmp-heuristic-dynamic (not read)
read: secondary
read_parts: [arXiv v1 read by the earlier review (/home/tux/graphlab/sota-2026-11-26/communities.md § 1); arXiv abstract page re-read 2026-11-30; ACM version inaccessible (HTTP 403 anti-bot)]
retrieved: 2026-11-30
cites: [sahu-2024-gveleiden]
cited_by: []
area: r3-communities
---
**Problem and contract.** Dynamic Leiden on batch updates (Naive-dynamic, Delta-screening,
Dynamic Frontier), with community ids tracked across updates. Asynchronous, not
deterministic.

**How it works (from the preprint, per the earlier review).** GVE-Leiden warm-started from
the previous membership; ids tracked by majority overlap (a Boyer–Moore vote, both
directions). Heuristics limit how many communities are refined or split.

**Results, with their conditions.** Preprint abstract: 3.9×, 4.4×, 6.1× mean speed-up over
static Leiden (64-core EPYC 7742), scaling about 1.4–1.5× per thread doubling. Earlier
review: match with static Leiden after delete-and-reinsert 84% (batch 1e-7|E|) to 44%
(0.1|E|), "near zero" without tracking. The ACM numbers were not checked.

**Limits.** In RAM; not deterministic; batch updates only.

**Takeaways for Everygraph.** Not for the I/O question. For stable region ids across map
rebuilds (m4-06 "region ids are stable", r9-dynamic): majority-overlap id inheritance is
cheap and deterministic if ties break by id. Test: rebuild after a 1% edge change on lj,
share of nodes whose region id survives.

**Safe claims and do-not-claim.** Safe: "a dynamic Leiden with id tracking exists and is
peer-reviewed (HPDC 2026)". Do not claim the HPDC numbers: the ACM text was not read.

**Citation leads.** DF-Leiden (arXiv 2405.11658); HIT-Leiden; LD-Leiden v2 (bokov 2026).

**Decision proposed.** defer to r9-dynamic; ACM version in missing.md.
