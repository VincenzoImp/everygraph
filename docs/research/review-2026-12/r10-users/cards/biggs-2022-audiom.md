---
id: biggs-2022-audiom
title: Evaluation of a Non-Visual Auditory Choropleth and Travel Map Viewer
authors: Brandon Biggs, Christopher Toth, Tony Stockman, James M. Coughlan, Bruce N. Walker
year: 2022
venue: Proceedings of the 27th International Conference on Auditory Display (ICAD 2022), pp. 82-90
doi: 10.21785/icad2022.027
record: crossref:10.21785/icad2022.027
fulltext: https://repository.gatech.edu/handle/1853/67387 (bitstream https://repository.gatech.edu/server/api/core/bitstreams/c2948a63-cb08-47a0-a279-2b753beeb70a/content), CC BY-NC 4.0
local: /home/tux/graphlab/papers/r10-users/2022-biggs-audiom.pdf sha256:b3296d5e79d8565be9fbab40458f514aa5c89073a6dde64e8d484b18bfefbc1b
read: full
read_parts: [abstract, §1-7, §8 funding, §10 conflict of interest, Table 1, Table 2, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** The paper evaluates Audiom, a web map viewer for blind and
visually impaired (BVI) users. Audiom shows two kinds of geographic map in audio: a
thematic choropleth (US state COVID-19 statistics) and a referential travel map
(OpenStreetMap features around an address). Two research questions (§1, §4): what makes
blind users want to use Audiom maps, and can they show basic spatial knowledge after use.
The frame is Siegel's landmark, route and survey knowledge, with questions after Brock et
al. 2015 (§1). The first author founded XR Navigation, a company that aims to sell Audiom
(§10). Some page headers say "ICAD 2021"; this is a template artefact, the DOI and Crossref
say ICAD 2022.

**How it works.** System (§3):
- Egocentric avatar, as in audio games. Arrow keys move the avatar a fixed, user-set
  distance: 2 m on the travel map, 50 km on the choropleth (§3). Up is north.
- Each object has a name. The screen reader speaks it as a spearcon, and it shows as text,
  when the avatar moves over it (§3). Output goes to the screen reader through ARIA live
  regions; semantic lists and grids are used only when "explicitly called for" (§6). The
  viewer can also speak by itself. It needs a keyboard.
- "m" opens a menu of all objects; "shift+m" a menu of nearby objects. Each item plays the
  object's short sound. Enter, then "Directions", gives speech such as "Joya is 35 meters,
  ahead and to the right"; "d" repeats it with updated values (§3).
- "Scan" lists nearby objects with name, distance and direction, like the "survey" command
  of text adventure games (§3).
- Travel map only: binaural looping auditory icons (dishes for a restaurant) placed at the
  nearest point of each polygon; footstep sounds by surface; "b" turns borders on, with a
  collision sound (§3). Data: a 1 km box from OpenStreetMap around a searched address.
- Choropleth only: a table view and a geographic view, linked, as in iSonic (Zhao et al.
  2008). Rows are states, columns are statistics. Each cell plays a pitch relative to the
  other cells of its column. Ctrl+Up/Down jump to the ends of a column; Enter on a header
  sorts. Enter on a cell moves the avatar to the centre of that state on the geographic
  view and selects that statistic. When the avatar enters a state, the viewer plays the
  state's pitch, then speaks the name, the number and the statistic (§3).
- No zoom is described. The choropleth has one level (states). There is no hierarchy.

Study (§4, Table 1): 14 BVI adults recruited by convenience sampling; 13 completed (P12 did
not). Ages 20-39: 6, 40-59: 4, over 60: 3. Vision: 2 low vision, 3 see shapes, 8 light
perception or totally blind. 7 had read visual maps. About one hour each, remote over Zoom,
$30 per hour, IRB approved. Four parts: demographic survey, semi-structured interview, use of
both maps with spatial questions, open feedback. Interviews coded by inductive thematic
analysis. P1-P4 were coded by two coders: initial agreement 54.26% to 80.43%, mean 67.01%,
then reconciled to 100%; the other nine were coded by one coder (§4). Bugs and small
features were fixed during the study, so later participants used a different system (§4).
P1-P4 used an address of their choice (often fewer than 100 features); later participants
used "Joya Palo Alto" (more than 1100 features) (§4).

Measures: interview codes and correctness on a few questions. No time, no error count, no
SUS or other standard scale, no comparison condition, no statistics.

**Results, with their conditions.**
- 58 code categories had agreement of two or more participants; 37 of them were feature
  requests (§5). Table 2 lists codes named by six or more participants: "I want more maps"
  13; "want city and/or county COVID data" 13; "I would use Audiom now or when bugs are
  fixed" 13; "want mobile app" 10; "I use travel apps to plan trips" 9; "add more/better
  sounds" 7; "want to place beacons" 6; "want to jump between features" 6; "filter
  features" 6; "more features in the data" 6; "the map provides access to info I did not
  have before" 6.
- The "jump between features" request was, in words, "jump to bordering states with one
  click" (§5). Six asked to view nearby places sorted by category (§5).
- Choropleth question "Which state bordering California has the highest COVID cases per
  one million?": all 13 answered correctly (§5, §6). The result of the second question
  ("top three states", a table task) is not reported.
- Travel map clock-face question: asked of 4 participants; 3 (P10, P13, P14) answered; P9
  did not respond (§5). Correctness of the "which pair is farther" question is not
  reported. The authors call the travel map "less effective" (§6) with no number.
- All participants asked for a finer level (county, city). The authors state as an open
  problem "how to represent hierarchy, e.g., a city that's in a county that's in a state",
  and how to present almost 20,000 cities (§6).
- Earlier Audiom study (Biggs et al. 2019, secondary, §3): 10 BVI users, a custom map of
  about 50 features; 90% gave an accurate overview, 70% followed a curved path.

**Limits.**
- n = 13, convenience sample, no control condition, system changed during the study.
- The "100% versus 20%" claim (abstract, §1, §6) is a cross-study comparison: one question
  here against Zhao et al. 2008 (7 participants, different questions and tasks, a plain
  Excel table). It does not show that an auditory map beats a table.
- "All participants answered correctly" rests on one question with a small answer set
  (states bordering California). Chance level is not stated.
- Preference data come from open questions to people who were shown a new tool by its
  developer, who has a commercial interest (§10). Demand effects are likely.
- Single-coder analysis for 9 of 13 interviews; initial agreement was low (mean 67.01%).
- Geographic maps only, with a few dozen to about 1100 features. No zoom, no hierarchy.

**Takeaways for Everygraph.**
1. Linked table and map, with the table as the entry point (supports m5-16 "children as a
   table" and the synced canvas highlight). In Audiom and iSonic, Enter on a row moves
   the focus to that region on the map. Where: `plan/issues/m5-16-nonvisual-navigation.md`
   scope. Cost: small, the table already exists in the plan. Test: in the agent session,
   check that Enter on a table row moves tree focus and canvas highlight to the same
   region.
2. Relative pitch per value is cheap and was well received, but it is untested here as a
   separate factor. A short tone for a region's size rank among its siblings could join the
   description. Where: a new issue (sonification), not m5-16. Risk: noise for users who do
   not want it; must be off by default or toggled. Cheapest test: none possible with
   agents; needs BVI users. Decision: defer.
3. "Jump to bordering states" (6 of 13, Table 2) maps to a move from a region to its most
   connected sibling or neighbour. m5-16 already speaks the strongest connection; a key to
   jump there is a small addition. Where: the keyboard model row of `design/DECISIONS.md`.
4. The avatar, distance steps, clock-face directions and spatial audio do not transfer.
   On the Everygraph map, position and distance are layout artefacts ("distance is not a
   measurement", caption strip, `design/preview/README.md` V12). Spatial audio would encode
   meaningless geometry. Reject for the structure layer.
5. The hierarchy problem the authors leave open (§6) is the problem m5-16 addresses. This
   paper gives no evidence on how to solve it.

**Safe claims and do-not-claim.**
- Safe: "In a qualitative study, all 13 BVI participants asked for more maps and for a
  finer, county-level view (Biggs et al. 2022, Table 2)." "Audiom links a table view and a
  map view, as iSonic did."
- Safe: "The authors name hierarchical presentation (city in county in state) as an open
  problem (§6)."
- Do not claim that auditory maps are "100% effective" or five times better than tables.
- Do not cite it as evidence that spatial audio, sonification or egocentric navigation
  improve accuracy: there is no comparison.
- Do not cite it as evidence for any zoom or hierarchy design.

**Citation leads.** Zhao et al. 2008 iSonic (TOCHI, 10.1145/1352782.1352786), already a
lead; Brock et al. 2015 (10.1080/07370024.2014.924412) for the spatial-knowledge
questions; Biggs, Coughlan, Coppin ICAD 2019 (first Audiom study); Biggs, Yusim, Coppin
ICAD 2018 (audio game map conventions); Walker et al. 2013 spearcons
(10.1177/0018720812450587); Hennig et al. 2017 accessible web maps recommendations.
Forward: later Audiom papers (search "Audiom" after 2022).

**Decision proposed.** monitor. It supports the linked table in m5-16 in direction only.
Its spatial-audio design does not transfer to an abstract network map, and its evidence is
too weak to change a decision.
