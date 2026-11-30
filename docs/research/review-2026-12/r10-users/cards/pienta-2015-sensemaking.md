---
id: pienta-2015-sensemaking
title: "Scalable graph exploration and visualization: sensemaking challenges and opportunities"
authors: Robert Pienta, James Abello, Minsuk Kahng, Duen Horng Chau
year: 2015
venue: BigComp 2015 (IEEE), 271–278
doi: 10.1109/35021BIGCOMP.2015.7072812
record: crossref:10.1109/35021bigcomp.2015.7072812
fulltext: https://poloclub.github.io/polochau/papers/15-bigcomp-sensemaking.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2015-pienta-sensemaking.pdf sha256:38c1ad5c7fe4c3707dacf06f2450b67f47681f8c0330cfc259bba6845ee75350
read: full
read_parts: [abstract, §I–IV, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2006-socialaction, vanham-2009-doi, chau-2011-apolo, lee-2006-graphtasks, pirolli-2005-sensemaking]
cited_by: [pienta-2018-vigor]
---
**Problem and contract.** A short survey that sorts large-graph exploration techniques by
role in sensemaking: global views (filtering, sampling, partitioning, clustering), local
views (free discovery = exploration; targeted discovery = navigation), subgraph mining
(pattern matching, motifs) and hybrids (Fig. 1).

**How it works.** Literature review, no stated search method, no corpus counts.

**Results, with their conditions.** No new data. Positions argued, with citations:
- There is no perfect overview: graph partitions of scale-free graphs can be poor, and
  people form different mental models (§I-A, citing Leskovec et al.).
- Large partitions are often precomputed and "cannot be rerun dynamically during
  interaction" (§II-A).
- Open questions for local views: where to start, how to predict the user's goal from
  interactions, and which of too many neighbours to show (§II-B).
- On scale-free graphs pure neighbour browsing fails because one hub's neighbours are a
  large part of the graph; degree-of-interest ranking is the general fix (§III).
- Research direction: approximate or iterative computation instead of precomputation
  (§IV).

**Limits.** Position paper; claims are as strong as the cited work. No user evidence of
its own.

**Takeaways for Everygraph.** Everygraph is a precomputed global view (hierarchy, layout,
tiles). This paper names its two standing risks: (1) one partition shown as *the*
structure, and (2) no local entry point. (1) is owned by m5-12 (honest map); (2) by m9-16
and the search-first path (see vanham-2009-doi, chau-2011-apolo). Nothing new to build
from this card alone.

**Safe claims and do-not-claim.** Safe: "Pienta et al. (2015) separate global overviews
from local, seed-driven exploration in large-graph sensemaking". Do not cite it as
evidence that either works better.

**Citation leads.** West and Leskovec 2012 (human wayfinding in Wikipedia); Abello et al.
modular DOI for dynamic networks; Fan et al. incremental graph pattern queries; TreePlus.

**Decision proposed.** defer (framing only).
