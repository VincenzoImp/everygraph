---
id: wang-2019-graphprotector
title: "GraphProtector: a visual interface for employing and assessing multiple privacy preserving graph algorithms"
authors: Xumeng Wang, Wei Chen, Jia-Kai Chou, Chris Bryan, Huihua Guan, Wenlong Chen, Rusheng Pan, Kwan-Liu Ma
year: 2019
venue: IEEE TVCG 25(1):193–203 (VIS 2018)
doi: 10.1109/TVCG.2018.2865021
record: crossref:10.1109/tvcg.2018.2865021
fulltext: https://chrisbryan.github.io/assets/pdf/graphprotector_tvcg2019.pdf (co-author's page)
local: /home/tux/graphlab/papers/r10-users/2019-wang-graphprotector.pdf sha256:678c8bf230409a989496026fbc9c8bdf0219dda709b4bfafc87db2a36a3a5d3e
read: partial
read_parts: [§1–4 (related work, task requirements TR1–TR4, privacy model, workflow), §5 views (degree, hub fingerprint, subgraph protectors), §6 case studies (text), §7 expert interviews, §8 discussion; appendix not read]
retrieved: 2026-11-30
area: r10-users
cites: [hay-2008-resisting, liu-2008-identity, ji-2017-survey]
cited_by: [bhattacharjee-2020-ppvis]
---
**Problem and contract.** A data owner must pick and combine graph anonymization schemes and see
the utility cost. Closed-world k-anonymity against three structural attacks from Hay 2008: degree,
hub fingerprint, subgraph. Simple graphs only.

**How it works.** Linked views: node-link graph, utility metrics, node priority (lock important
nodes), "protectors" per attack type that find leaking nodes and fix them **only by adding
edges**, previews, and a provenance view of utility change per step.

**Results, with their conditions.** Two case studies (an email graph of 1,133 users / 5,451
contacts; a face-to-face contact graph), one collaborating expert during design and **4**
interviewed privacy experts after a ~30-minute demo. Experts liked on-the-fly utility; some did
not use provenance. No controlled study, no measure of residual risk beyond the three attacks.

**Limits.** Small graphs; queries are costly (the authors cite θ(N^3.5) for some feature queries);
edits the data; protection only against the three modelled attacks (Ji et al.'s critique applies).

**Takeaways for Everygraph.** Reject as a mechanism (edits data, small scale, conflicts with exact
numbers). One idea is worth a line in m5-15: an **export preview** that lists what a summary
would merge or flag (regions under k, degenerate blocks, dominated volumes) before writing,
like the degree protector's red-bordered bins. Cost small (text report from the same pass as the
reconstruction test).

**Safe claims and do-not-claim.** Safe: "visual tools exist to tune graph k-anonymity on small
graphs". Do not cite it as evidence of usability (n = 4 interviews).

**Citation leads.** Chou et al. (event-sequence and ontology privacy vis); Dasgupta & Kosara 2011;
Zou et al. k-automorphism; Cheng et al. k-isomorphism.

**Decision proposed.** reject (mechanism); adopt the preview idea in m5-15.
