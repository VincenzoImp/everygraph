---
id: liu-2014-latency
title: The Effects of Interactive Latency on Exploratory Visual Analysis
authors: Zhicheng Liu, Jeffrey Heer
year: 2014
venue: IEEE TVCG 20(12) (InfoVis 2014), 2122–2131
doi: 10.1109/TVCG.2014.2346452
record: crossref:10.1109/tvcg.2014.2346452
fulltext: https://idl.cs.washington.edu/files/2014-Latency-InfoVis.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2014-liu-latency.pdf sha256:5c57891f7dd75d3912fb420092d57fc1ef517222a4d696ecf51603798be612bd
read: full
read_parts: [abstract, §1–3 (time scales, imMens set-up, Table 2, study design), §4 log analysis (Fig. 2–3), §5 verbal analysis (skimmed), §6 discussion, conclusion]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [moritz-2019-falcon]
---
**Problem and contract.** Does an extra half second of latency per interaction change how
people explore data, and what they find?

**How it works.** imMens (binned plots, a zoomable geographic heatmap, brushing and
linking) on two datasets. 16 analysts (experienced with Excel, R, Tableau), two 30-minute
think-aloud sessions each, one with 500 ms injected per operation, order and dataset
counterbalanced. Event logs analysed with linear mixed-effects models (latency and order
fixed, subject and dataset random); verbal data coded with an extended insight-based
method (observations, generalizations, hypotheses).

**Results, with their conditions.**
- With +500 ms, users brushed and moved the mouse less and covered less of the data
  (fewer unique tiles fetched); session length did not change (§4.2).
- The rate of observations, generalizations and hypotheses fell; the loss came from
  insights that span several linked views, which need brushing (§5, §6.1).
- Zoom and pan rates were *not* significantly affected; brushing was the most sensitive
  operation (§6.1). Exposure to delay first lowered performance later in the fast session.
- 6 of 16 did not notice any difference in responsiveness; 15 of 16 thought the delay did
  not change their behaviour, though it did (§6.2).

**Limits.** n = 16; one system; delay injected only on data plotting, so map panning stayed
smooth; tabular check-in and flight data, not graphs.

**Takeaways for Everygraph.**
- m5-11 budgets frames per second for zoom and pan. This study says zoom and pan tolerate
  delay best; the interactions that break exploration are the fast, linked ones: hover,
  selection that updates the panel and highlights, brushing in the time strip and the
  Connections matrix. Add a response-time budget for those (input to visible update,
  target in the 100 ms "perceptual fusion" range the paper cites), measured in the same
  Playwright runs. Where: m5-11 acceptance. Cost: small. Test: scripted hover and select on
  lj under SwiftShader; report the 95th-percentile input-to-panel latency.
- People do not notice latency yet change behaviour: latency must be measured, not asked
  about. That also argues that agent sessions (which do not feel latency at all) cannot
  stand in for this check.

**Safe claims and do-not-claim.** Safe: "500 ms of added latency reduced brushing, data
coverage and insight rate in a 16-person study (Liu and Heer 2014); zoom and pan were less
affected". Do not generalize the 500 ms threshold to graphs or say lower latency always
helps.

**Citation leads.** Card, Robertson, Mackinlay 1991 (time scales); Zgraggen et al. 2017
(progressive visualizations, r4 area); Battle et al. 2020 latency follow-ups.

**Decision proposed.** adopt (a selection-latency budget in m5-11).
