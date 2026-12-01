---
title: Ingest reads the DIMACS shortest-path and METIS graph formats
milestone: F5 · Packages and v0.1 launch
labels: type:feature, area:ingest, P2, risk:low, size:S
---
**Why.** Two standard public graph formats cannot be ingested without a conversion step (found in {{#m1-10-graph-families}}):
- the 9th DIMACS challenge format of the road graphs with real weights (`usa-road-d-ny`, `usa-road-d-usa`): `c` comment lines, a `p sp n m` line, then `a u v w` per arc. The text reader takes `a` for the source column;
- METIS adjacency (`europe-osm` and the rest of DIMACS10): a header line `n m [fmt]`, then line `i` lists the neighbours of node `i`. It is not an edge list at all.

Today `datasets/to_edge_list.py` converts both. Production readers (NetworKit's `DimacsGraphReader` and `METISGraphReader`, igraph's `read_graph(format="dimacs")`) read them directly.

**Scope**
- [ ] `everygraph ingest --format dimacs|metis` (and detection by content where it is unambiguous), streaming like the text reader, with the weight of `a` lines as the edge weight
- [ ] The counts in the `p` line and in the METIS header are checked against the rows; a mismatch is an invalid input with its line number
- [ ] Tests on tiny files of both formats; `to_edge_list.py` loses its `dimacs-gr` and `metis` commands, and the registry's `to_edge_list` texts say to ingest the files directly
