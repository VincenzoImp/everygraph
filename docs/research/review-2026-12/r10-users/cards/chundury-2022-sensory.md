---
id: chundury-2022-sensory
title: "Towards Understanding Sensory Substitution for Accessible Visualization: An Interview Study"
authors: Pramod Chundury, Biswaksen Patnaik, Yasmin Reyazuddin, Christine Tang, Jonathan Lazar, Niklas Elmqvist
year: 2022
venue: IEEE TVCG 28(1):1084-1094 (IEEE VIS 2021)
doi: 10.1109/TVCG.2021.3114829
record: crossref:10.1109/TVCG.2021.3114829 (also openalex:W3202733979, s2:ebabd6875b59c4da1ac11c3e9688b196a8941b1f, pmid:34587061)
fulltext: owner download (IEEE Xplore, 2026-11-30)
local: /home/tux/graphlab/papers/r10-users/2022-chundury-sensory.pdf sha256:e0778df7ae3a2c954de8c94ccbfe6686bdf244c58e12a0acd163e9605da37f33
read: full
read_parts: [§1–§6, Table 1, Insights 1–26, design implications D1–D11, §5.2 example]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** How blind people perceive space through sound and touch, and
what that means for accessible charts. Informants: orientation and mobility (O&M)
instructors, who teach blind people to travel.

**How it works.** Semi-structured interviews with 10 blind O&M instructors (Structured
Discovery Cane Travel model; ages 25–66; 6 months to more than 7 years of experience;
Table 1), recruited through the National Federation of the Blind; 10 h 38 min of audio;
thematic analysis, two coders on two transcripts, then one coder; 89 codes, 258 excerpts
(§3). Part of each interview discussed an idea for a chart-to-spatial-audio tool.

**Results.** 26 insights (§4). The ones that bear on design:
- Loudness reads as distance and size; pitch helps recognize and isolate objects; static
  sounds help locate; estimating positions varies greatly between people (Insights 4, 5, 11).
- Sound is sequential, so an overview needs sampling and interaction; touch gives an
  overview more like vision (Insights 7, 14; D3, D7).
- Non-speech sound suits comparison; speech suits exact quantities (Insight 16).
- Sound plus touch is best (Insight 17, D2); sensory and information overload is the main
  challenge (Insight 19); keep the visual structures blind users already know (D1).
- Distinguish interface feedback from data feedback (D4); allow calibration of the
  mappings (D5); layer information and always tell the user where they are when zooming
  (D9); do not create new barriers to collaboration with sighted colleagues (Insight 20).

**Limits.** 10 instructors of one training model; their students were not asked; no
system was built or tested; no task data.

**Takeaways for Everygraph** (m5-16). It supports the current design, not a new channel:
- speech for exact values and a structure to navigate match Insight 16 and D3;
- "where am I" on every zoom move (N1, N5 in r10's § 5) is D9;
- a distinct earcon or wording for interface events (focus moved, level changed) versus
  data (a value) is D4: add to m5-16 as a wording rule;
- one shared view state for blind and sighted users (Insight 20) matches the URL state.
Sonification stays deferred: the paper offers expert opinion, not evidence for maps.

**Safe claims and do-not-claim.** Safe: "In interviews with 10 blind O&M instructors,
speech was preferred for exact quantities and non-speech sound for comparison, and
knowing one's position while zooming was stressed (Chundury et al. 2022, Insight 16, D9)".
Do not claim tested effects.

**Citation leads.** Zhao et al. iSonic / AISP; Walker et al. (sound mappings by designers
beat by random ones less than expected); Geronazzo et al. (3D audio plus touch on maps).

**Decision proposed.** adopt D4 as an m5-16 wording rule; monitor sonification.
