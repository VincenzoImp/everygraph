---
id: zhang-2018-bgs
title: "BGS: A Large-Scale Graph Visualization Tool (Big Graph Surfer)"
authors: Fangyan Zhang, Song Zhang, Christopher Lightsey, Sarah Harun, Pak Chung Wong
year: 2018
venue: IS&T Electronic Imaging 2018, Visualization and Data Analysis (VDA), 378-1–378-9
doi: 10.2352/ISSN.2470-1173.2018.01.VDA-378
record: crossref doi:10.2352/ISSN.2470-1173.2018.01.VDA-378
fulltext: closed to scripts — library.imaging.org (open access) and the Mississippi State thesis (scholarsjunction.msstate.edu/td/2923, viewcontent.cgi?article=3922) both answer with a Cloudflare challenge
local: none
code: none found
read: abstract
read_parts: [thesis landing-page abstract (Fangyan Zhang, Mississippi State); Crossref record]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** From the thesis abstract: a system that builds a hierarchy from
the original graph and lets the user expand and collapse clusters; Spark computes the
clustering and the views; "capable of visualizing a graph up to 1 billion nodes or edges
in real-time"; hierarchy view, navigation and search, graph view and search. The thesis
also benchmarks graph sampling methods and proposes distributed sampling on Spark.

**How it works / Results.** Not read: the PDFs are behind an anti-bot wall. The
"1 billion in real time" is an abstract claim without a stated machine or protocol.

**Limits.** Abstract only. The note in AREAS.md calls it a "seed"; nothing in the
abstract suggests a technique we lack (expand/collapse over a cluster hierarchy is
ASK-GraphView's, already studied).

**Takeaways for Everygraph.** None until read. The likely value is its comparison with
other tools on scalability and usability, and its sampling benchmark (sampling as an
alternative to aggregation for overviews).

**Safe claims and do-not-claim.** Do not cite "1 billion nodes in real time" as a result.

**Citation leads.** Its citers on expand/collapse navigation of hierarchies at scale;
PNNL work by P. C. Wong on extreme-scale graph visualization.

**Decision proposed.** monitor; in missing.md (owner download, medium-low priority).
