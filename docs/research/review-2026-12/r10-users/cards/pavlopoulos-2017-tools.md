---
id: pavlopoulos-2017-tools
title: Empirical Comparison of Visualization Tools for Larger-Scale Network Analysis
authors: Georgios A. Pavlopoulos, David Paez-Espino, Nikos C. Kyrpides, Ioannis Iliopoulos
year: 2017
venue: Advances in Bioinformatics 2017, 1278932
doi: 10.1155/2017/1278932
record: crossref:10.1155/2017/1278932
fulltext: https://pmc.ncbi.nlm.nih.gov/articles/PMC5540468/ (HTML; the publisher PDF link returned HTML)
local: /home/tux/graphlab/papers/r10-users/2017-pavlopoulos-tools.html sha256:4c64fb72c8ba63f7e9819c80e0d8a7cbbf36ea04d71e661a9bccc7e1a0ae1c0c
read: full
read_parts: [whole article, Table 1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
A short review by bioinformaticians who tried Cytoscape, Gephi, Tulip and Pajek on large
biological networks. Despite the title, it has **no measurements**: Table 1 gives the
authors' one-to-four-star opinions on scalability, user friendliness, memory efficiency,
clustering, stability, documentation and others (Pajek strongest on scalability and
memory, weakest on friendliness; Cytoscape richest in plugins, weakest in memory). The one
finding worth keeping is in the conclusion: formats that should move a network between
tools often fail, and "even in the best cases ... node and edge attributes cannot be
transferred", so analysts combine tools and lose data on the way.

**Takeaway for Everygraph.** Interop with the tools analysts already use (GraphML/GEXF for
Gephi and Cytoscape, `to_networkx`) is part of the workflow, and attribute loss on
export is the known failure. A round-trip test (export, read back in Gephi's and
Cytoscape's formats, compare attributes) belongs with the export issues (area r12, #85).
Safe claim: "practitioners report attribute loss when moving networks between tools". Do
not cite its star ratings as measurements. Decision: monitor (weak source; the interop point
is consistent with r12's area).

**Safe claims and do-not-claim.** Safe: "practitioners report attribute loss when moving networks between tools". Do not cite the star ratings as measurements.

**Citation leads.** Bastian et al. 2009 (Gephi), Shannon et al. 2003 (Cytoscape) belong to r4 and r6.

**Decision proposed.** monitor.
