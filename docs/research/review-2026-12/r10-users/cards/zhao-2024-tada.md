---
id: zhao-2024-tada
title: "TADA: Making Node-link Diagrams Accessible to Blind and Low-Vision People"
authors: Yichun Zhao, Miguel A. Nacenta, Mahadeo A. Sukhai, Sowmya Somanath
year: 2024
venue: CHI 2024 (Proceedings of the CHI Conference on Human Factors in Computing Systems, pp. 1-20)
doi: 10.1145/3613904.3642222
arxiv: 2311.04502
record: crossref:10.1145/3613904.3642222
fulltext: https://arxiv.org/pdf/2311.04502 (v4, 6 May 2024)
local: /home/tux/graphlab/papers/human-factors/2024-zhao-tada.pdf sha256:60fea78bfd489f8cb9017438ff6e20d50bcdd3f836261e28ea95eb5b54c04880
read: full
read_parts: [Abstract, §1-8, Table 1, Fig. 1-5, Appendix E (task blocks), Appendix D Table 3 (participants), reference list skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [zong-2022-screenreader, thompson-2023-chartreader, sharif-2022-voxlens, chundury-2022-sensory]
cited_by: []
---
**Problem and contract.** Node-link diagrams (social networks, family trees, mind maps,
flowcharts) are hard to access for blind and low-vision (BLV) people. The paper asks how BLV
people access diagrams today and builds TADA, a touch-and-audio tablet app that keeps the
diagram's spatial layout. Contract: small diagrams that fit a 10.6" tablet, undirected straight
links, GraphML input, no zoom and no pan by design, no regions or containment (§7.2).

**How it works.** Formative interviews: 15 legally blind adults, 50-90 min, 16 hours coded
into 124 codes by thematic analysis (§3). Result: a five-rung "ladder of diagram access" (L1 do
not know a diagram exists; L2 know only that it exists; L3 one static view such as alt text;
L4 multiple perspectives, often by asking sighted people; L5 effective and efficient access).
14 of 15 participants wanted more control over static descriptions (§3.4.1, L3).

Design (36 design sessions with a BLV co-author, §5.2). Speech for names and attributes;
non-speech sound for structure: node = French horn, higher pitch for more connections; link =
plucked string, higher pitch for shorter links; 150 Hz tone for proximity (§5.2.1). Seven
techniques (§5.3, Fig. 1): Single-finger Sweep (overview), Five-finger Dome (a looped sound
texture of nodes and links under the hand, a local summary), Dwell+Tap (name, then attributes),
Dwell+Circle (find the links of a node), Dwell+Radiate (follow a link to a neighbour), spoken
Search with verbal directions to the hit ("down, left"), spoken Filter (filtered-out elements
stay audible but faint with white noise). Alt text and an audio legend are on flick gestures.
The screen also shows the diagram for low-vision users and sighted helpers.

Evaluation (§6): 25 legally blind participants, aged 25-101 (mean 51.9); group 1 (20) could not
see the diagram, group 2 (5) could partly. Lenovo 10.6" tablet, 3D-printed bezel and a tactile
overlay for training. Six blocks, one per technique (Table 1): quadrant questions on most/least
connections and nodes, a detail lookup, "locate Bob", "how many friends does Bob have",
"navigate from Bob to a friend". Measures: correct / correct with assistance / incorrect,
comments, video, NASA-TLX on a 10-point scale. 45-90 minutes.

**Results, with their conditions.**
- 22 of 25 answered all questions correctly; 7 of 25 needed assistance on more than one
  question; three answers by three participants were wrong (§6.6.1, Fig. 3).
- Group 1 per question (Fig. 3a): Q1.2, Q1.3, Q1.5, Q3, Q4 20/20 correct; Q2.1 13 correct, 6
  with assistance, 1 wrong; Q5 (count Bob's friends) 16 correct, 4 with assistance.
- Errors came from confusing node density with link density; the authors clarified the
  question and participants then answered (§6.6.1). "Correct with assistance" therefore mixes
  in experimenter help.
- NASA-TLX means for group 1: mental 3.35, physical 2.15, effort 2.7; others below 2 on 10
  (§6.6.2, Fig. 4). No comparison condition.
- The Five-finger Dome summary was "overwhelming and difficult to process" for three
  participants; five confused one node's links with the whole quadrant in Q2.1 (§6.6.3).

**Limits.** No baseline (no screen reader, no table, no tactile graphic condition), so nothing
shows TADA is better than anything. Single session, experimenter assistance counted as
success, simple stimuli designed for clear answers (Fig. 2); the most complex diagram that
stayed usable is shown in Fig. 5a, without a node count. The authors say: tasks did not test
simultaneous gestures, no systematic video analysis, stimuli "relatively simple", and no zoom
or pan because they "would prevent users from constructing a useful spatial mental map"
(§7.1-7.2). Touch-only: results do not transfer to a desktop screen reader with keys. Region or
containment display is named as future work (§7.3), which is exactly Everygraph's map.

**Takeaways for Everygraph.**
1. Evidence base for networks is thin. TADA is the one BLV study of node-link diagrams found,
   and it studies small diagrams on a tablet. It gives no evidence for a keyboard tree over a
   million-node hierarchy. Keep m5-16's sentence "nobody has studied ..." (it is accurate).
2. Overview of connectivity is a real need: quadrant-level "where are the most connections"
   was the most-asked task. Everygraph's equivalent is a spoken summary of a region's children
   by size and by connection weight. That is the description template's job; add "densest
   child" and "most connected pair of children" as on-demand answers (m5-16; cost small).
3. Search with guidance, and filter that keeps filtered items faintly present, are two cheap
   ideas that transfer: m5-16's targeted moves already include search; a filter that keeps
   "N hidden" in the announcement matches "shown X of Y".
4. Sonification of structure (pitch = degree) is possible but costly to learn and to build
   in a browser; defer (no Everygraph issue). Cheapest test: none needed now.
5. The ladder L1-L2 maps to Everygraph's canvas: today the canvas exposes one `aria-label`,
   which is rung L2-L3. m5-16 aims at L4.

**Safe claims and do-not-claim.**
- Safe: "In a single-session study, 22 of 25 legally blind participants answered all
  questions about small node-link diagrams correctly with a touch-and-audio tablet app, some
  with help (Zhao et al. 2024, Fig. 3)."
- Do not claim TADA shows that audio access to networks works at scale, beats screen readers,
  or applies to zoomable maps. Do not cite it for keyboard navigation.

**Citation leads.** TeDUB and GSK (keyboard navigation of diagrams, relative position);
PLUMB (Calder et al. ASSETS 2006); Brock and Jouffrais 2015 interactive audio-tactile maps
(10.1145/2850440.2850441); Kim et al. natural-language queries of figures (Wizard of Oz);
TactualPlot (Chundury et al. TVCG 2024); Yairi et al. pitch guidance; A11yBoard.

**Decision proposed.** monitor. Use it to bound claims; take the "overview of connectivity"
task and the filter-keeps-presence idea into the m5-16 description; defer sonification.
