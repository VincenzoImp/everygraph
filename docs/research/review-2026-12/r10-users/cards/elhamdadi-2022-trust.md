---
id: elhamdadi-2022-trust
title: How do we measure trust in visual data communication?
authors: Hamza Elhamdadi, Aimen Gaba, Yea-Seul Kim, Cindy Xiong
year: 2022
venue: BELIV 2022 (IEEE VIS workshop)
arxiv: 2209.14276
record: arxiv:2209.14276
fulltext: https://arxiv.org/pdf/2209.14276
local: /home/tux/graphlab/papers/r10-users/2022-elhamdadi-trust.pdf sha256:12dc19c45c3740f899169c4259f073befa7e85a71cf96c679277545c97c385f0
read: full
read_parts: [§1–7, Table 1, Figs. 1–4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** A position paper surveying how trust is measured in social science,
behavioural economics and perception research, and how those methods could be used for
visualizations. Goal: "calibrated trust" — neither blind acceptance nor blanket rejection
(Fig. 1).

**How it works.** Review and proposals; no new study.

**Results, with their conditions.**
- Visualization studies mostly use single Likert items with varying scales and no validation
  (§3); a 12-item human–automation trust scale used in 179 papers was later shown to be
  order-biased (§2, citing Gutzwiller et al.).
- In Xiong et al.'s map study, rated trust and the map people actually chose did not agree (§3.1).
- Proposals: adapt a validated interpersonal-trust scale (Table 1 items such as "Depicts
  balanced data", "Provides complete data"); trust games with money; perceptual fluency as a
  proxy (fluent, uncluttered charts rated more trustworthy, citing the authors' own work, §6);
  belief updating (how much a reader moves toward what the chart shows, Fig. 4).

**Limits.** No data of its own; the fluency claim rests on cited, partly unpublished work.

**Takeaways for Everygraph.**
- *Measure trust by what people do.* If m5-12 or m8-08 ever evaluates the honest-map features,
  use a behavioural measure: e.g., before/after belief about "are regions A and B related?"
  against the coupling matrix, or a choice task, not "do you trust this map?" Cost: part of a
  5–10 person session already planned in m8-08. Test design: belief updating with and without
  caption.
- *Fluency raises trust regardless of correctness.* A clean, dark, uncluttered map is fluent.
  That is a reason to put the limits (weak levels, artefact regions) into the picture itself,
  where fluency acts, not only into a panel.

**Safe claims and do-not-claim.** Safe: "trust in visualizations is usually measured by
unvalidated self-report; behavioural measures exist". Do not cite it for effect sizes.

**Citation leads.** Xiong et al. 2019 TrustVis (map trust); "Vistrust: a multidimensional framework
and empirical study of trust in data visualizations" (TVCG 2024, DOI 10.1109/TVCG.2023.3326579;
seen in search results only); Gutzwiller 2019 (scale bias); Pandey 2023 (read, pandey-2023-trust).

**Decision proposed.** adopt (instrument choice for any evaluation of m5-12).
