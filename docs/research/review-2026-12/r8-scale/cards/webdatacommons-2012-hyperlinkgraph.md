---
id: webdatacommons-2012-hyperlinkgraph
title: "Web Data Commons — Hyperlink Graphs, 2012-08 release: download page"
authors: Web Data Commons (University of Mannheim)
year: 2012
venue: dataset page https://webdatacommons.org/hyperlinkgraph/2012-08/download.html
doi: none
record: web page, read 2026-11-30
fulltext: https://webdatacommons.org/hyperlinkgraph/2012-08/download.html
local: none
read: full
read_parts: [download page: graphs, formats, sizes, terms]
retrieved: 2026-11-30
area: r8-scale
cites: [meusel-2015-webstructure]
cited_by: []
---
**What it offers.** Page graph (3.5 B pages, 128 B links), subdomain/host, first
subdomain, and PLD graphs, as gzip index + arc files. Sizes: page graph index 45 GB,
arcs 331 GB; host 832 MB + 9.2 GB; first subdomain 757 MB + 8.7 GB; PLD 297 MB + 2.8 GB.
The page graph also comes in WebGraph BV form: `network.graph` 52 GB, `.offsets` 4 GB.
Ranking files (harmonic centrality, in-degree, Katz, PageRank) for hosts.

**Terms.** The data is under the Common Crawl terms of use; the extraction framework is
Apache-licensed.

**Takeaways for Everygraph.** For m9-14: the BV form (56 GB) is the cheapest download and
needs the webgraph-rs feature to convert; the arc files (376 GB gz) need our text ingest
at 128.7 B rows. The host-graph ranking files give an external check for our host-graph
PageRank and harmonic centrality (different semantics must be checked first).

**Safe claims and do-not-claim.** Safe: the sizes as listed. Do not claim the ranking
files use our PageRank definition.

**Citation leads.** Common Crawl host and domain graphs of later years (data pages).

**Decision proposed.** adopt (as the m9-14 data source; host graph first).
