---
id: murphy-2018-designers
title: "API Designers in the Field: Design Practices and Challenges for Creating Usable APIs"
authors: Lauren Murphy, Mary Beth Kery, Oluwatosin Alliyu, Andrew Macvean, Brad A. Myers
year: 2018
venue: VL/HCC 2018, 249-258
doi: 10.1109/VLHCC.2018.8506523
fulltext: http://www.cs.cmu.edu/~NatProg/papers/p249-murphy.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2018-murphy-apidesigners.pdf sha256:e39d140f9d60308d742f0d7f070c6831ecda35ed6090ef10fc673550ad9e9013
read: partial
read_parts: [abstract, §I, §III method, §IV participants, §V.B guidelines, feedback paragraphs]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref (DOI to confirm in references.bib)
cites: []
cited_by: []
---
**Problem and contract.** How do professionals design APIs? Interviews with 24 API
designers from 7 companies (38 hours, thematic coding).

**Results, with their conditions.** API design is learned on the job and through design
reviews, best held at several stages. Company guidelines are used as a reference, often
not read in full, and too broad for specific decisions; teams add their own. Early user
feedback improves designs but is hard to get; quick informal user tests help. After
release, designers lack tools to aggregate feedback even though developers discuss the
API online.

**Limits.** Large companies, mostly web APIs; interviews only.

**Takeaways for Everygraph.**
- Everygraph has no telemetry by decision (D7), so post-release feedback is the
  m8-09 loop plus public discussion. The study says aggregation is the hard part: m8-09
  should name where feedback is collected (issue templates with the failing call and
  `everygraph doctor` output) and who reads it. Monitor.
- Reviews at several stages: the api-sketch had an independent review (2026-11-25) and
  the pre-launch review is planned (m8-08); one more review at the M6 dogfood pass, after
  the names are built and before they freeze, fits this practice. Cost: one agent pass.

**Safe claims and do-not-claim.** Safe: "API designers report that early user feedback
is valuable and hard to obtain (interviews, n = 24)". Do not use it as evidence about
open-source libraries.

**Citation leads.** Macvean et al. 2016 (API usability at Google); Murphy et al. PLATEAU
2017 (REST style guides).

**Decision proposed.** monitor.
