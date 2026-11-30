---
id: kuo-2018-countofcounts
title: Differentially private hierarchical count-of-counts histograms
authors: Yu-Hsuan Kuo, Cho-Chun Chiu, Daniel Kifer, Michael Hay, Ashwin Machanavajjhala
year: 2018
venue: PVLDB 11(11):1509–1521
doi: 10.14778/3236187.3236202
arxiv: 1804.00370
record: crossref:10.14778/3236187.3236202
fulltext: https://arxiv.org/abs/1804.00370
local: /home/tux/graphlab/papers/human-factors/2018-kuo-dp-hierarchical-count-of-counts.pdf sha256:a92c86d8814fd5cc9b9e76d6c2465fa585535dc17ea74cb130699539d0b23217
read: partial
read_parts: [§1–3 (problem, related work, definitions), §5 top-down consistency (Algorithm 1, matching idea), §6.1 datasets, §6.2 text, §7]
retrieved: 2026-11-30
area: r10-users
cites: [hay-2010-consistency]
cited_by: []
---
**Problem and contract.** Release, for every node of a public hierarchy (nation/state/county),
the histogram "how many groups have j members" (e.g. households of size j), under entity-level
DP, with children's histograms summing to the parent's. The 2010 Census truncated 33 such tables
because no formal method existed (§1).

**How it works.** Per node, estimate the count-of-counts by one of several DP methods (on the
histogram H, its cumulative form, or the unattributed sorted sizes with isotonic regression);
then a top-down consistency step matches the groups of a parent to those of its children
optimally (a matching on group sizes), rather than mean-consistency, which can produce negative
or fractional answers. Error metric: earth mover's distance.

**Results, with their conditions.** Data (§6.1): partially synthetic housing built on census
tables, race-specific subsets, NYC taxi 2013 (143,540,889 trips; taxis as groups). Top-down
consistency beats bottom-up aggregation at upper levels and weighted averaging beats plain
averaging (Figs. 4–6, read from text, no table).

**Limits.** Public hierarchy and functional dependency group → leaf. Results are in figures.
Not about graphs.

**Takeaways for Everygraph.** For m9-12: the **distribution of region sizes per parent** ("how many
children of each size") is a count-of-counts query; if a DP map ever shows the "+N smaller
communities" aggregate or size histograms, this is the method. Lower priority than the counts
and pair weights (boninsegna-2025-topdown).

**Safe claims and do-not-claim.** Safe: "hierarchical size distributions have a consistent DP
method". Nothing to claim for v0.1.

**Citation leads.** Hay et al. 2010; Qardaji et al. (fan-out); the 33 truncated Census 2010 tables (their ref. [9]).

**Decision proposed.** monitor.
