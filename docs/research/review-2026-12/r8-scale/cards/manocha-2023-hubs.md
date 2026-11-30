---
id: manocha-2023-hubs
title: "Architectural support for optimizing huge page selection within the OS"
authors: Aninda Manocha, Juan Luis Aragón, Margaret Martonosi and others
year: 2023
venue: MICRO 2023
doi: 10.1145/3613424.3614296
record: crossref:10.1145/3613424.3614296
fulltext: https://par.nsf.gov/servlets/purl/10578891 (NSF public-access copy)
local: /home/tux/graphlab/papers/r8-scale/2023-manocha-hugepagesel.pdf sha256:4a3e88000801b831b164e0f9b4d92c9e7a51ca7006d8ef9e3be3f6c353b30ed3
read: abstract
read_parts: [abstract]
retrieved: 2026-11-30
area: r8-scale
cites: [manocha-2022-pagesize]
cited_by: []
---
**Problem and contract.** Which regions to promote to huge pages when few are available.

**How it works (abstract).** A hardware "promotion candidate cache" ranks 2 MB-aligned
regions by page-table-walk frequency; the OS promotes only those ("HUBs").

**Results (abstract).** Promoting about 4% of the footprint achieves more than 75% of the
ideal huge-page benefit.

**Takeaways for Everygraph.** Hardware proposal; nothing to build. It confirms the 2022
finding that a small hot region gets most of the benefit, which an engine can approximate
in software for per-node state.

**Safe claims and do-not-claim.** Safe: the abstract's 4% / 75% as the authors' claim.

**Decision proposed.** monitor.
