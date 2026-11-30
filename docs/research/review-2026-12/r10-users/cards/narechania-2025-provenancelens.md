---
id: narechania-2025-provenancelens
title: "Utilizing Provenance as an Attribute for Visual Data Analysis: A Design Probe With ProvenanceLens"
authors: Arpit Narechania, Shunan Guo, Eunyee Koh, Alex Endert, Jane Hoffswell
year: 2025
venue: IEEE TVCG 31(10):8452–8465
doi: 10.1109/TVCG.2025.3571708
arxiv: 2505.11784
record: crossref:10.1109/tvcg.2025.3571708
fulltext: https://arxiv.org/abs/2505.11784v1
local: /home/tux/graphlab/papers/r10-users/2025-narechania-provenancelens.pdf sha256:ab38a82422b802eca80da5035d21ea68f91e4e6e314c63d4f01f9e26786efa62
read: full
read_parts: [§I–VIII, Table I, Figs. 1–6]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, xu-2020-provenancesurvey, heer-2008-histories]
cited_by: []
---
**Problem and contract.** Make interaction provenance a data attribute (frequency and
recency of interaction per data attribute and record, scaled 0 to 1) that users can map
to encodings, sort and filter during analysis. A design probe on a movies table; not
graphs. arXiv v1 (17 May 2025) read; the TVCG version was not compared.

**How it works.** Interactions logged: inspecting an attribute, mapping it, filtering or
sorting by it, hovering a mark or table row (hovers under about 250 ms discarded, §V-E).
Aggregate marks spread 1/N to each record. Frequency = count / max count; recency = rank
of last interaction / total interactions (§III-B). Provenance attributes can go to 13
encodings plus sort and filter (Fig. 2). Modes: live tracking, view-only import, hybrid.
- Pilots: 4 PhD students, then 2 PhD students (§IV-C).
- Study: 16 participants from one US public university (1 bachelor, 11 master, 4 PhD; 15
  computing, 1 economics), all with at least one visualization class and self-rated
  visualization literacy at least 3 of 5; remote over Zoom on the experimenter's screen;
  75–90 min; $15 (§IV-D). Six tasks: T1 review "mom's" logged analysis, T2–T3 answer
  questions about it, T4 pick five movies, T5–T6 answer questions about one's own
  analysis. No baseline condition.

**Results, with their conditions.**
- The contrastive result: in pilot 1, users "did not utilize the provenance attributes to
  track their analysis process and only used them during the subsequent
  question-answering" (§IV-C). The authors added tasks on someone else's provenance to
  force use (§VI-I).
- In the main study's open analysis task (T4), 10 of 16 (P1, 2, 3, 5, 6, 7, 10, 11, 12, 16)
  did not use the provenance attributes or found them less useful; 6 found them useful
  (§V-C). Reasons given: short session, "my memory still works pretty well in the short
  time frame" (P12), longer or multi-session work might need it (P6).
- Accuracy on questions about provenance (Table I): T2 98.75%, T3 100%, T5 98.75%, T6 100%.
  These questions can only be answered with the tool, and there is no baseline, so they
  show usability, not benefit.
- Mean confidence 6.06–6.88 of 7 per question (Table I). Surprise on own analysis: T5 mean
  2.64, T6 mean 2.54 of 7 (§V-B). SUS 80.94 (§V-A). Mean about 56 min and 409
  interactions per participant (§V-B). 71 different strategies observed (§V-F).
- Requests: toggle own vs other's provenance (P6); "undo" an accidental interaction (P8)
  (§VI-A).
- Text inconsistency: "Three participants (P1,5,14,16)" lists four ids (§V-H).

**Limits.** Authors: no baseline; one session under 90 minutes; range customization
disabled; equal weights; hovers as a proxy for focus (§VII). Also: 16 students, a
low-stakes task, questions designed around the feature, self-reported confidence and
surprise, encodings counted only in the question tasks (Fig. 5).

**Takeaways for Everygraph.**
1. *Do not build live provenance encodings for 0.1* (visited-region shading, "recently
   seen" colour). In short sessions users remember and do not use them unless a task
   forces it (pilot 1; 10 of 16 in T4). Where: keep out of m5-06; note in
   `design/DECISIONS.md` if proposed.
2. *Undo is the request that came unprompted.* A short back stack over views (back and
   forward, or browser history fed by URL state) is the minimal history for the
   exploring user. Cost: low once m5-06's URL state exists. Risk: none for privacy, since
   it stays local.
3. *Provenance to review someone else's map* was used when asked (T1–T3). The cheap form
   for Everygraph is static: an "About this map" panel (made by Everygraph x.y.z, from
   which graph, algorithm and version, seed, date), not interaction logs. In a summary map
   the panel shows only fields that pass the summary rules (no paths, mtimes or graph
   identity by default; see soilandreyes-2022-rocrate).
Cheapest falsifiable test: in the m5-06 five-person session, log whether anyone uses Back
within 20 minutes of free exploration. If fewer than 2 of 5 do, keep only browser history;
if most do, add visible back/forward buttons.

**Safe claims and do-not-claim.** Safe: "In a design probe with 16 students, most did not
use provenance encodings during their own short analysis (10 of 16, §V-C); pilots showed
the same." Do not claim that provenance attributes improve analysis or accuracy: no
baseline. Do not generalize to long or multi-session work, which the authors flag as the
likely place of benefit.

**Citation leads.** Lumos (Narechania et al., TVCG 28(1) 2022) [3]; HindSight (Feng et al.,
TVCG 23(1) 2017) [4]; DataPilot (CHI 2023) [66]; KnowledgePearls (Stitz et al.) [8];
Madanagopal, Ragan, Benjamin on analytic provenance [15].

**Decision proposed.** reject live provenance encodings for 0.1; adopt a back stack via
URL state; adopt a static "About this map" panel with the summary-map filter.
