---
id: ji-2017-survey
title: "Graph data anonymization, de-anonymization attacks, and de-anonymizability quantification: a survey"
authors: Shouling Ji, Prateek Mittal, Raheem Beyah
year: 2017
venue: IEEE Communications Surveys & Tutorials 19(2) (online 2016)
doi: 10.1109/COMST.2016.2633620
record: openalex:W2558896083
fulltext: https://nesa.zju.edu.cn/download/Graph%20Data%20Anonymization,%20De-anonymization%20Attacks,%20and%20De-anonymizability%20Quantification%20A%20Survey.pdf (first author's lab; accepted manuscript)
local: /home/tux/graphlab/papers/r10-users/2017-ji-survey.pdf sha256:7a945987d79b8d9b1930c32245cc7302bcafbc5d33c6caddb438f4c46f6713b9
read: partial
read_parts: [§III.C–D (anonymization schemes, utility metrics, Table II header), §IV.B (Nilizadeh paragraph), §IV.D with Table IV, §IV.E, §V, §VI.B]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore, narayanan-2009-deanonymizing, hay-2008-resisting, liu-2008-identity, nilizadeh-2014-community]
cited_by: [wang-2019-graphprotector]
---
**Problem and contract.** Survey of graph anonymization schemes (naive id removal, edge editing,
k-anonymity variants, aggregation/cluster, DP, random walk), structural de-anonymization attacks
(seed-based and seed-free), and theory on when a graph is de-anonymizable.

**How it works.** Literature classification plus the authors' analysis. Table II rates each
scheme on 15 graph utilities and 7 application utilities; Table IV rates each scheme as
vulnerable / conditionally vulnerable / resistant to each attack.

**Results, with their conditions.** Table IV and §IV.D: all modern schemes resist Backstrom's
active attack only because that attack assumes naive id removal; cluster-based schemes (Hay
2008; Thompson & Yao) are rated "conditionally vulnerable" to modern seed-based attacks, "as long
as some data utilities are preserved". DP and random-walk schemes protect links, not nodes, and
are rated vulnerable to node de-anonymization except Nilizadeh's community attack. §V: theory says
structure alone, even without seeds, suffices to de-anonymize large graphs. §VI.B: community
information makes de-anonymization stronger.

**Limits.** Table IV is the authors' analytic judgement, not experiments on the outputs of each
scheme. The argument for cluster schemes ("users indistinguishable by neighbourhoods can be
de-anonymized by other structural semantics") fits schemes that release a sampled or modified
graph; for Hay's generalized graph read as counts only, no node-level structure exists to match,
and the survey does not show an attack on it. I treat that rating as unsupported for count-only
summaries. Read partially (I skipped §II and most of §III.D utility details).

**Takeaways for Everygraph.**
- Useful as a map of attacks for m5-15's threat-model paragraph and for the docs page that
  explains `reveal=`: naive removal fails; link-DP does not hide people; community structure
  helps attackers (pointer to nilizadeh-2014-community).
- Do not cite it to say that summary maps are broken; it does not test count-only summaries.

**Safe claims and do-not-claim.** Safe: "graph anonymization that keeps node-level structure
remains vulnerable to structural de-anonymization; DP on edges protects relationships, not
identities". Do not claim "cluster-based release is proven vulnerable".

**Citation leads.** SecGraph (Ji et al.; venue not checked) — a uniform, open-source evaluation system that could
host m5-15's adversarial test ideas; Pedarsani & Grossglauser (seed-free bounds); Ji et
al. "relative de-anonymizability" (INFOCOM 2016); Sala et al. Pygmalion (dK-series DP).

**Decision proposed.** monitor (reference only).
