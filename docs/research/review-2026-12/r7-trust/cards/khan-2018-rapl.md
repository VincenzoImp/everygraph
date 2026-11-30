---
id: khan-2018-rapl
title: "RAPL in Action: Experiences in Using RAPL for Power Measurements"
authors: Kashif Nizam Khan, Mikael Hirki, Tapio Niemi, Jukka K. Nurminen, Zhonghong Ou
year: 2018
venue: ACM Transactions on Modeling and Performance Evaluation of Computing Systems (TOMPECS) 3(2), article 9, pp. 1–26
doi: 10.1145/3177754
record: crossref:10.1145/3177754 (doi.org content negotiation); s2:2d5692a9bb894ab34732bc71cfa82e967f3e1502
fulltext: none obtained
local: none
read: inaccessible
read_parts: []
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [dauner-2026-sampling]
---
**Access.** Unpaywall and Semantic Scholar list one green copy: http://hdl.handle.net/10138/321707
(University of Helsinki, HELDA). Tried:
- https://hdl.handle.net/10138/321707 → https://helda.helsinki.fi/handle/10138/321707: Anubis
  anti-bot page ("Making sure you're not a bot!"), curl and WebFetch both. Not bypassed.
- https://dl.acm.org/doi/pdf/10.1145/3177754: HTTP 403.
- https://paperity.org/p/376814695/rapl-in-action-experiences-in-using-rapl-for-power-measurements:
  HTTP 403, Cloudflare challenge.
- https://research.aalto.fi/en/publications/rapl-in-action-experiences-in-using-rapl-for-power-measurements/:
  record page only, links to the DOI and the HELDA handle.
- https://aaltodoc.aalto.fi/items/ed63c859-58f1-4e4e-84fb-162948c0e2dc (Khan's thesis, which
  may reprint the article): anti-bot page. Not bypassed.
- Semantic Scholar abstract field: elided by the publisher.
The owner can open the HELDA copy in a browser.

**What is known without reading it (secondary, do not cite as read).** Intel CPUs only
(Haswell, Skylake per secondary sources), external meters, microbenchmarks plus Stream,
Stress-ng, ParFullCMS; Taito cluster data and EC2. It predates AMD RAPL validation, so it
cannot answer the Zen 4 question.

**Takeaways for Everygraph.** None that rest on this work. Its role for m9-17 is already
covered by schone-2021-zen2 (AMD) and raffin-2024-rapl-software (reading mechanisms).

**Safe claims and do-not-claim.** Cite only as "an Intel RAPL validation"; quote no number.

**Citation leads.** Hackenberg et al. 2015 (Haswell RAPL); Desrochers et al. 2016 (DRAM RAPL).

**Decision proposed.** defer (inaccessible; not needed for the AMD question).
