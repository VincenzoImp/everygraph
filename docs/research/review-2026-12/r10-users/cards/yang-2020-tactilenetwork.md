---
id: yang-2020-tactilenetwork
title: "Tactile Presentation of Network Data: Text, Matrix or Diagram?"
authors: Yalong Yang, Kim Marriott, Matthew Butler, Cagatay Goncu, Leona Holloway
year: 2020
venue: CHI 2020 (Proceedings of the 2020 CHI Conference on Human Factors in Computing Systems, pp. 1-12)
doi: 10.1145/3313831.3376367
arxiv: 2003.14274
record: crossref:10.1145/3313831.3376367
fulltext: https://arxiv.org/pdf/2003.14274 (v1, 31 Mar 2020)
local: /home/tux/graphlab/papers/r10-users/2020-yang-tactilenetwork.pdf sha256:c3b6543b4a9fe5ba12c5a7e7f66e6f44f350769cdc2d6a81c62df028451faeb1
read: full
read_parts: [Abstract, Introduction, Related work, User study (medium, data, representations, tasks T1-T6, participants, procedure), Results (data analysis, T1-T6, overall preference), Discussion and conclusion, Tables 1-17, Fig. 1-4 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [zhao-2024-tada]
---
**Problem and contract.** What is the best tactile form of a network for blind and
low-vision (BLV) touch readers? The paper compares four forms printed on A4 swell paper:
a braille list of neighbours ("text"), an adjacency matrix, an organic node-link diagram
and a grid node-link diagram (Fig. 1). The text form is the baseline: "X is friends with
U V ...", one row per node, rows in the same optimal-leaf order as the matrix
(§ Representations). The setting is a social network for teaching material. It is a
paper (tactile) study, not a screen-reader study.

**How it works.** 8 participants (5 female, 3 male), recruited by email lists and personal
contacts; 6 totally blind, 2 legally blind; all experienced braille readers; 6 rated
themselves expert with tactile diagrams; 3 had used networks before (§ Participants).
Within-participant design, Latin-square order, one hour forty minutes per session on
average. Graphs from a stochastic block model: small (10 nodes, 1 or 2 clusters) and large
(20 nodes, 2 or 3 clusters); 8 trial data sets plus 1 for training (§ Network data).
Tasks (§ Experiment): T1 estimate the number of links; T2 count clusters; T3 are two marked
nodes adjacent; T4 degree of three marked nodes; T5 common neighbours of two nodes; T6 find
a path between two nodes. T1 and T2 were done on both sizes; T3-T6 only on the 20-node
graph. Target nodes were marked with sticky plasticine and the experimenter said where to
find them ("in the top left corner"). Node-link diagrams had no braille labels; text and
matrix had them (an acknowledged confound). Measures: time (log-normal; linear mixed
models, Tukey post-hoc), error for T1-T2 (Friedman), difficulty on a 9-point scale,
agreement with S1 (understandable) and S2 (imaginable) on 5 points, rankings R1
(intuitive) and R2 (easiest).

**Results, with their conditions.**
- Local adjacency tasks, all answered correctly with every form (T3, T4); one error in T5
  (matrix). Time (Tables 6, 8, 10, averages; the tables do not print the unit):
  T3 text 25.1, matrix 32.3, organic 6.3, grid 6.3; T4 text 35.8, matrix 52.6, organic
  41.8, grid 42.4; T5 text 27.3, matrix 64.3, organic 25.6, grid 35.5. Text was faster
  than matrix in T4 (p = 0.0445); in T3 (p = 0.0727) and T5 (p = 0.0642) the text-matrix
  difference was not significant. Node-link beat text in T3 (p = 0.0004 grid,
  p = 0.0002 organic). In T4 node-link and text did not differ.
- Path (T6, Table 12): text 115.8, matrix 157.3, organic 18.1, grid 26.2; mixed model
  χ²(3) = 46.8, p < .0001; both node-link forms faster than text and matrix (p < 0.0001).
  P7 gave up with text, P1 and P6 with matrix. Difficulty (Table 13): organic and grid
  100% "easy"; text 62.5% "hard".
- Clusters (T2): error (Table 3) small graph text 1.00, matrix 1.63, organic 0.13, grid
  0.13; Friedman χ²(3) = 11.9, p = .0076 (small), χ²(3) = 8.9, p = .0302 (large). The
  post-hoc tests reported are only node-link versus matrix; no text-versus-node-link test
  on error is reported. Exploration plus T1 plus T2 time (Table 5): small text 117.5,
  matrix 65.4, organic 56.5, grid 55.8; large text 154.8, matrix 111.8, organic 52.6,
  grid 67.3; χ²(3) = 30.6, p < .0001; all three graphic forms faster than text.
- Link count (T1, Table 1): error was high for every form and showed no significant
  difference. Node-link readers underestimated (links not noticed by touch).
- Preference (Tables 14-17): node-link forms rated more understandable (S1 χ²(3) = 14.8,
  p = .0020) and more imaginable (S2 χ²(3) = 15.3, p = .0015) and ranked more intuitive
  (R1 χ²(3) = 19.4, p = .0002). For R1, text and matrix were ranked 3rd or 4th by all 8
  (Table 16).
- Working memory: with text, P4 ("too many people, can't get into my head") and P6
  ("overwhelming") reported overload at 20 nodes (§ T1, § T2). Participants with network
  experience were faster with text in T3 (M = 6.8 s, SD = 2.1) than those without
  (M = 36.1 s, SD = 30.5) (§ T3): 3 versus 5 people.
- The matrix failed mostly because touch readers did not perceive its symmetry when they
  explored serially, and counted links twice (§ Discussion).
- The authors' summary (§ Discussion): text is as good as a graphic for local facts
  (immediate connections), and worse for global reasoning (clusters, paths).

**Limits.** Authors: small sample; little variety of graphs; graphs not large or dense;
labels only on text and matrix. Mine:
- Scale. 10 and 20 nodes. An Everygraph region list has up to 64 children; overload
  already appeared at 20. Nothing here says how a list behaves at 64 rows.
- Modality. Touch on paper gives two hands and random access to a whole sheet. A screen
  reader gives one serial cursor. The node-link advantage rests on two-handed spatial
  search (Fig. 4: P3 follows links "towards" the target). It does not transfer to an ARIA
  tree or to speech. The text result may transfer better, but braille reading also lets
  the eye-equivalent skim back, which speech does not.
- Search cost removed. Targets were marked with plasticine and announced by position.
  In a real tool, finding the node is often the larger cost.
- Statistics. n = 8; Friedman and mixed models on 8 people; several post-hoc results
  presented as findings have p between 0.05 and 0.10 (e.g. T3 grid vs matrix difficulty
  p = 0.0901, R2 p = 0.0572). No correction across the six tasks. T3-T5 at ceiling, so
  only time separates forms. No effect sizes.
- Each representation was seen with different networks per participant; only 1 trial per
  task and size, so variance between graphs and between forms is confounded.

**Takeaways for Everygraph.**
1. A text list fits local questions, not global ones (§ Discussion, Tables 6, 8, 10 vs
   Tables 5, 12). Where: `plan/issues/m5-16-nonvisual-navigation.md`, "children as a
   table" and any "connections of this region" list. Use the list for "what is inside,
   how big, connected to what with which weight". Do not expect a user to find clusters
   or paths by reading it. Everygraph already computes clusters (the hierarchy) and paths
   (path search); the non-visual route should state those results, not ask the user to
   derive them from rows. Cost: none beyond the plan. Test: in the agent session, include
   one local task (strongest connection of a region) and one global task (is there a
   path between A and B); the global task should go through path search, not the table.
2. Do not offer an adjacency matrix of siblings as the non-visual connection view. Its
   symmetry was not perceived by serial exploration (§ Discussion). If siblings'
   connections are listed, list each pair once, with its weight, sorted by weight.
3. Keep lists short and sorted. Overload came at 20 rows. With fan-out up to 64, the
   table should open sorted (by size or weight), with the count announced, so the user
   can stop early. Cheapest test: count rows read before answer in the agent session.
4. Nothing here supports or refutes the ARIA tree itself: no hierarchy, no zoom, no
   screen reader.

**Safe claims and do-not-claim.**
- Safe: "In a tactile study with 8 blind touch readers and 10- to 20-node graphs, a
  braille neighbour list was about as fast as node-link diagrams for degree and
  common-neighbour questions and faster than a matrix for degree, but much slower for
  finding paths and clusters (Yang et al. 2020, Tables 5, 8, 10, 12)."
- Do not claim: that a text or table view of a network is adequate for blind users in
  general; that results hold for screen readers; that they hold for graphs of 64+ nodes;
  that node-link diagrams are better for BLV users of software (the advantage is tactile).

**Citation leads.** Watanabe and Mizukami 2018 (tactile scatter plot vs table vs text,
[40]); Goncu, Marriott, Hurst 2010 (tactile table vs bar chart, [19]); Balik et al. 2014
(GSK, keyboard and audio graph creation by blind users, [5]); Horstmann et al. 2004 (TeDub,
[22]); forward: TADA (zhao-2024-tada) cites this work.

**Decision proposed.** adopt (as a constraint): the "children as a table" and connection
lists answer local questions; global structure is given by the tree and by computed
results. Low confidence in transfer to screen readers; a check in the agent session.
