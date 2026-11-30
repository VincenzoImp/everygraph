---
id: alkadi-2022-barriers
title: "Understanding barriers to network exploration with visualization: a report from the trenches"
authors: Mashael AlKadi, Vanessa Serrano, James Scott-Brown, Catherine Plaisant, Jean-Daniel Fekete, Uta Hinrichs, Benjamin Bach
year: 2022
venue: IEEE TVCG 29(1):907–917, 2023 (VIS 2022)
doi: 10.1109/TVCG.2022.3209487
record: openalex:W4291337679; pages from the HAL cover sheet
fulltext: owner download of the HAL author copy hal-03738500v1 (CC BY-NC 4.0), 2026-11-30
local: /home/tux/graphlab/papers/r10-users/2022-alkadi-barriers.pdf sha256:35164c58db29312bcedc08626a7133c32082048fe767b1f492824f0106b61daf
read: full
read_parts: [§1–§11, Figs. 1–2, the 8-step model, barriers B1–B8, implications]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [li-2023-networknarratives]
---
**Problem and contract.** Where people get stuck when they explore their own data as a
network with a visualization tool (the Vistorian: node-link, matrix, timeline, map,
coordinated views; node and link tables as input).

**How it works.**
- Study 1 (§4): anonymous interaction logs over 10 months, 534 sessions, plus workshops
  (about 25 and 55 participants).
- Study 2 (§5): a 6-week online course for analysts without a technical background; 36
  registered (18 with no network-visualization experience), 24 active, 14 per session on
  average; 36 pre- and 8 exit questionnaires, 13 interviews, course notes and Slack;
  thematic analysis by one coder, refined by three authors.

**Results, with their conditions.**
- Logs (§4): 55% (298/534) only used the demo or help; 13% (71) were "data strugglers"
  who never built a network from their own data; 17% (93) built one and left within 2
  minutes; 13% (72) explored over several sessions.
- Goals at entry (§6.1): 22% still collecting data, 50% had data but no questions, 28% had
  specific questions.
- Course (§9): nearly all 24 active participants built a network; 11 needed little help;
  5 met no barrier; others met 1–5. Barriers, with the number of participants:
  B1 missing goals (3), B2 preconceived mental images (5), B3 deciding the network
  structure (4), **B4 choosing the level of abstraction (6)** — intuitive mappings gave
  hairballs of more than 10,000 nodes or links; projection, aggregation and filtering
  helped —, B5 data format (2), B6 import and schema (2), B7 interpreting visual patterns
  (2), B8 trust (1: provenance of the decisions behind a network).
- An 8-step model from domain concepts to network, data, import, exploration,
  perception and interpretation (§8). Barriers are mostly *before* the tool (§10).
- Tool implications (§10): show a concept map of the data form; build networks
  incrementally; coordinated views; propose derived networks (aggregation, projection,
  filtering); explain visual patterns in the tool; recommend views.

**Limits.** One tool; self-selected course; small counts; one coder; those who failed
silently may be missing (§10). Novices, not expert analysts.

**Takeaways for Everygraph.**
- The barriers that block most are data shaping (13% of logged sessions never got a
  network) and abstraction (the most frequent course barrier). Our map hierarchy is an
  automatic abstraction for B4, a point in our favour; the missing piece is the step
  before ingest: tables to network, with projection of two-mode data. This raises the
  evidence for r10's W4 (projection / wrangling story) from "Origraph, no user study" to
  an observation study; W4 stays after 0.1 but becomes the first wrangling item.
- m5-12's "questions to ask of this map" (H10) rests on B1, which only 3 of 24 met; keep it,
  do not widen it.
- B8 (trust through provenance) supports showing how a map was made (r10 § 8, m5-15's
  "engine and parameters in full maps").
- Our likely users differ (Python users with data in hand); the 55% demo-only figure says
  a tutorial on the user's own data matters more than the demo (W9).

**Safe claims and do-not-claim.** Safe: "in 534 logged sessions of the Vistorian, 13% of
users never managed to build a network from their own data (AlKadi et al. 2022, §4)";
"choosing the level of abstraction was the most frequent barrier in their course (6 of 24
active participants)". Do not generalize to expert analysts.

**Citation leads.** Bigelow et al. Origraph; Shu et al. 2024 pattern explanation (in
queue); Bach et al. NetworkNarratives (read).

**Decision proposed.** adopt as evidence for W4 (rank it first among post-0.1 wrangling
items) and B8 provenance; m5-12 unchanged.
