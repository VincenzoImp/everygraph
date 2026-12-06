# r10-users: source cards

One section per source this area read. The heading is the card's id, which the syntheses
cite; the block under it is the card's record (title, authors, venue, identifiers, read
depth); the text after it is the note on the source.

## abowd-2018-census

```yaml
title: The U.S. Census Bureau adopts differential privacy
authors: John M. Abowd
year: 2018
venue: KDD 2018 (invited talk; 1-page abstract, p. 2867)
doi: 10.1145/3219819.3226070
record: crossref:10.1145/3219819.3226070 ; openalex:W2884738118
fulltext: https://hdl.handle.net/1813/60392 (Cornell eCommons: the talk slides)
local: /home/tux/graphlab/papers/r10-users/2018-abowd-census.pdf sha256:65068efcdf0fbd836241ab1ea68facdf6062e62ad073d8c642bf1cd0d46133e1
read: full
read_parts: [all 43 slides; the 1-page ACM abstract (owner download, late papers f)]
local_abstract: /home/tux/graphlab/papers/r10-users/2018-abowd-census-abstract.pdf sha256:801726fd3719f3cafde7bfb30277ab7e605e3468582977352e506d2459348cd7
retrieved: 2026-11-30
area: r10-users
cites: [dinur-2003-revealing]
cited_by: [boninsegna-2025-topdown]
```

**Problem and contract.** Why the 2020 Census moved from swapping and suppression to DP, and the
design of the hierarchical "TopDown" release.

**How it works.** Slides 12–16: the 2010 schema (10,620,683 habitable blocks; 7,703,455,862
published statistics including zeros, about 25 per person). The bureau wrote the linear equations
of more than 5 billion published statistics and reconstructed person-level records "quite
accurately" from PL94 + SF1; "all solutions share some exact images" (block and voting age are
the same in every solution). Slides 22–29: TopDown spends ε1 … ε5 on nation, state, county,
tract, block tables in turn, imposes structural zeros and invariants (bounded DP: the total
population is public), and fits micro-data level by level so that children add to parents.
Slide 21: all algorithms, code and parameters to be released.

**Results, with their conditions.** Internal experiment: reconstruction confirmed; "the risk of
re-identification is small" but reconstruction is declared "an issue, no longer a risk" (slide
15). Slides 35–40: accuracy versus privacy-loss budget curves; the slides show illustrative
optima at (ε 3.5, 94% accuracy) and (ε 1.0, 60%) for two benefit curves — illustrative, not
measured results.

**Limits.** Slides, not a paper; no error tables; the reconstruction details were promised for
later. Census geography is a fixed public hierarchy; Everygraph's regions come from the data.

**Takeaways for Everygraph.**
- **m9-12**: the design to copy is TopDown: noise per level, the root total as an invariant,
  post-processing so that every parent equals the sum of its children, a published budget split.
  Condition: a hierarchy that is public or itself computed privately. Everygraph's Leiden tree is
  neither, which m9-12 must solve first (see nguyen-2016-dpcommunities).
- **m5-15 and the DECISIONS row**: exact hierarchical counts were enough to rebuild a census;
  summary maps are exact hierarchical counts. The safe claim is the narrow one in
  hay-2008-resisting, for a single release.

**Safe claims and do-not-claim.** Safe: "the U.S. Census Bureau found that its exact published
tables allowed reconstruction of person records and moved to DP for 2020". Do not quote the ε
tangency points as results.

**Citation leads.** the later TopDown algorithm paper by Abowd et al. (venue not checked); Kifer &
Machanavajjhala 2011 (no free lunch); Machanavajjhala et al. 2008 (OnTheMap); Dwork & Naor 2010.

**Decision proposed.** adopt (as the model for m9-12), monitor TopDown follow-ups.

**The ACM abstract (read 2026-11-30).** One page: motivation (internal research confirmed
that the 2000 and 2010 disclosure systems were exposed by the Dinur–Nissim reconstruction
theorem), two engineering problems (accuracy for a given privacy-loss budget; letting
policy makers choose the point on the accuracy–privacy curve), and the approach (the Data
Stewardship Executive Policy Committee picks ε after reviewing accuracy–privacy-loss
graphs). It adds nothing to the slides; no takeaway changes.

## agnew-2024-illusion

```yaml
title: The Illusion of Artificial Inclusion
authors: William Agnew, A. Stevie Bergman, Jennifer Chien, Mark Díaz, Seliem El-Sayed, Jaylen Pittman, Shakir Mohamed, Kevin R. McKee
year: 2024
venue: CHI 2024
doi: 10.1145/3613904.3642703
arxiv: 2401.08572
record: openalex:W4396833703
fulltext: https://arxiv.org/pdf/2401.08572 (v3)
local: /home/tux/graphlab/papers/r10-users/2024-agnew-illusion.pdf sha256:5e67718301ded132df085fd0a14e5addf80fe64d9d9577c02a31259471606fb0
read: full
read_parts: [abstract, §1, §3 (scoping review of 13 proposals and motivations), §4.1 practical obstacles, §4.2 intrinsic challenges, §5]
retrieved: 2026-11-30
area: r10-users
cites: [hamalainen-2023-synthetic, gerosa-2024-substitute]
cited_by: []
```

**Problem and contract.** A critical scoping review of at least thirteen proposals (and
several products) to replace human participants with LLMs in AI development, psychology and
user research.

**How it works.** Thematic content analysis of the proposals' stated motivations, then an
argument from the technical limits of LLMs and from the values of participatory research.

**Results, with their conditions.** Motivations found (§3.1): lower cost and higher speed,
more demographic diversity, and protection of participants from harm. Practical obstacles
(§4.1): hallucination; "value lock-in" to the training period; poor modelling of minority
and non-WEIRD views (LLMs most readily simulate liberal, educated, high-income people);
no access to non-verbal measures (reaction time, eye movement). Intrinsic conflicts (§4.2):
substitution cannot deliver *representation* of participants' interests, *inclusion* (a
share of power in design), or the *understanding* researchers gain from engaging with
people. The authors grant that protecting participants from harm can justify limited use.

**Limits.** An argument and a review, not an experiment; no measurement of agent
performance on usability tasks.

**Takeaways for Everygraph.**
- Simulating a disabled user with an agent is the case the paper warns about most: it
  replaces the people whose inclusion accessibility work exists for. m5-16's agent session
  that acts "as a screen-reader user would" can check that the structure is operable; it
  cannot stand in for screen-reader users. The current wording of m5-16 ("usable with a
  screen reader" only after a session with screen-reader users) is right and should stay.
- Reaction time and effort are not observable from an agent: m5-06's KLM-based time is a
  model of expert time, not a measurement of anyone.

**Safe claims and do-not-claim.** Safe: "proposals to replace participants with LLMs
conflict with representation, inclusion and understanding (Agnew et al. 2024)". Do not
cite it for a number.

**Citation leads.** Argyle 2023; Dillion 2023; Aher 2023; Santurkar 2023 ("Whose opinions
do language models reflect?").

**Decision proposed.** adopt (as the principle behind the formative-only rule).

## alkadi-2022-barriers

```yaml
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
```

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

## alnaami-2024-saliency

```yaml
title: Improved visual saliency of graph clusters with orderable node-link layouts
authors: Nora Al-Naami, Nicolas Médoc, Matteo Magnani, Mohammad Ghoniem
year: 2025
venue: IEEE TVCG 31(1), 1028–1038 (IEEE VIS 2024)
doi: 10.1109/TVCG.2024.3456167
record: crossref:10.1109/TVCG.2024.3456167
fulltext: https://arxiv.org/pdf/2408.11673 (author version)
local: /home/tux/graphlab/papers/r10-users/2024-alnaami-saliency.pdf sha256:ad463e4157067378472c2c67d4d8e73b32e27cb2ae65080e6c323ec27db08b07
read: full
read_parts: [§1–6, Figs. 1–12; the supplemental material (OSF kc3dg) not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Found via.** Web search on cluster perception in node-link layouts (2016–2026 addition).

**Problem and contract.** How well do people count clusters in force-directed layouts (LinLog via
ForceAtlas2, Backbone, sfdp) versus orderable node-link layouts (arc, symmetric arc, radial) with
different node orders, as cluster compactness and separability vary?

**How it works.** Prolific, n = 139, laptop/desktop only; network size 50/100/300 between
subjects; 240 static stimuli each (4 visualization types × 60). Synthetic Gaussian random
partition graphs, 3–7 clusters of varied size; within-cluster link probability 0.3/0.6 and two
between-cluster levels. Task: count "friendship groups" (answer 1–8); accuracy = max(0,
1 − |answer − truth| / truth). Participants also drew cluster outlines to check understanding.

**Results, with their conditions.**
- Only for compact, well-separated clusters was LinLog as good as the best (median 100 %). For
  loose and/or inseparable clusters LinLog's median accuracy was 67 %–80% vs 100 % for orderable
  layouts in generation order (§4.2, Fig. 8).
- Backbone and sfdp were less accurate than LinLog in all four conditions; force-layout accuracy
  fell as network size grew (§4.3, "Additional findings").
- One four-cluster graph was counted as five clusters in LinLog and six in radial (Fig. 6).

**Limits.** "GEN" order is the generator's order, which encodes the true clusters; the fair
comparisons are with OLO and CR orders, where gains are smaller and mixed (Figs. 9–10). Synthetic
graphs; the authors note some loose/inseparable graphs may contain no real clusters, so
"accuracy" there may reward seeing a structure that is weak. Counting is one task.

**Takeaways for Everygraph.**
- *People do not reliably see community structure in force layouts* once it is loose or poorly
  separated — the common real case. Everygraph does not ask readers to see communities: it draws
  them as bubbles from Leiden. The risk is reversed: the map shows clean groups even when the
  graph only weakly supports them. This supports m5-12's per-level strength and argues for a
  visible weak-level mark (see venturini-2021-networks).
- *Ordered views reveal clusters better.* The Connections matrix in spectral order of coupling is
  the ordered view Everygraph already has; the evidence favours keeping it one click from the map.
- Layout comparison itself is r4-maps' topic.

**Safe claims and do-not-claim.** Safe: "in a crowdsourced study, counting clusters in
force-directed layouts was accurate only when clusters were compact and well separated". Do not
claim orderable layouts beat force layouts in general (GEN order leaks the answer).

**Citation leads.** Okoe, Jianu, Kobourov 2019 (node-link vs matrices, crowdsourced); Nobre et al.
2020; Abdelaal et al. (bipartite vs matrix cluster detection); Meidiana et al. (cluster-faithfulness
metric) — layout metrics belong to r4-maps.

**Decision proposed.** adopt (as evidence for m5-12's strength marking and for keeping the ordered
matrix close).

## alspaugh-2019-futzing

```yaml
title: "Futzing and moseying: interviews with professional data analysts on exploration practices"
authors: Sara Alspaugh, Nava Zokaei, Andrea Liu, Cindy Jin, Marti A. Hearst
year: 2019
venue: IEEE TVCG 25(1):22–31 (VAST 2018)
doi: 10.1109/TVCG.2018.2865040
record: openalex:W2904955348
fulltext: https://escholarship.org/uc/item/04g0z5gn (UC eScholarship, author version)
local: /home/tux/graphlab/papers/r10-users/2019-alspaugh-futzing.pdf sha256:e1aa04362cd675d7104dcddac415a68f4820fa1413ac9d84b2c152fb84dc5b2d
read: full
read_parts: [§1–8.3, Table 1, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: [kandel-2012-enterprise, pirolli-2005-sensemaking]
cited_by: [li-2023-kgpractice]
```

**Problem and contract.** What "exploration" means to professional analysts, how it fits
the analysis process, and which tools serve it. Not about graphs.

**How it works.** 34 interviewed, 30 analysed (4 did no exploration); at least four years
of experience, mean 12.8; consulting 11, enterprise 8, startups 6, academia 3, regulators
2 (§1, Table 1); recruited through contacts and mailing lists, paid $25/h; interviews in
fall 2015, mean 1 h 40 min, two group sessions (4 and 6 people), transcribed (§3). Codebook
of 75 codes plus 82 tool codes; 8683 utterances; two coders plus a tie-breaker; Cohen's
kappa 0.91 before tie-breaking (§3.3). Counts are "explicitly mentioned", not prevalence.

**Results, with their conditions.** Out of 30:
- Exploration types (§4.2): looking for something interesting 12; checking understanding
  9; generating questions 5; demonstrating a tool 5. Opposed to undirected exploration 4.
- Exploration inside other phases (§4.4): understanding data semantics 21; how to ingest
  and integrate 19; profiling distributions 19; checking correctness 25; planning 16.
- Challenges (§5): exploration too time-consuming 9; lack of documentation and provenance
  18; figuring out data structure 18; data "versions" 18; data quantity 18; tracking the
  exploration process 18; dirty data 17; cluttered visualization of large data 4.
- Tools (§6): visualization to explore 28; interactive visualization explicitly yes 9, no
  7; programming 28 (dominant for 18); notebooks 13; homegrown automation 19; copy-paste
  scripts 12; visual analytics tools 14.
- Desires (§7): integrated tools 12; distrust of automatic insight tools 9; better
  provenance capture 4; one participant's top wish: highlight a region of a chart and
  recover the provenance of its points.
- Recommendations (§8.3): combine direct manipulation with code (notebooks), reusable
  modules for common workflows, easy import and export.

**Limits.** Convenience sample; 2015 interviews; counts of mentions only; one interviewer.
No graph or network analysts identified as such.

**Takeaways for Everygraph.**
- Recommendation 1 matches our notebook widget (m5-10) with `m.selection.nodes()` and
  `m.highlight()`: the "highlight a region, get its rows back" wish is exactly story 5.
  Evidence that m5-10 belongs in 0.1, and that selection → table must stay exact.
- 28/30 program: Python and CLI first is right; the viewer is not the only surface.
- Skepticism of automatic insight (9/30) argues against auto-generated "findings" in the
  map; captions that state facts are fine. Weighs against adopting NetworkNarratives-style
  auto tours as a default (li-2023-networknarratives).
- Provenance and tracking (18/30 each): our `.eg` provenance and determinism are level;
  the gap is a record of what the user did (a session or command log). The CLI could
  append each command and its result hash to a log beside the graph — cheap, but a new
  file in the user's directory; decide in m6-09 or not at all.
- Data quantity: "waiting … for even simple operations" causes context switches —
  supports plan card plus estimates (level).

**Safe claims and do-not-claim.** Safe: "28 of 30 professional analysts used
programming, and 18 named provenance and documentation as a main challenge (Alspaugh et
al. 2019)". Do not say analysts reject automation in general: 12 wanted recommenders that
balance control and tedium.

**Citation leads.** Kandogan et al. 2014; Kang and Stasko 2011 (intelligence analysts
in training); O'Day and Jeffries 1993; Wongsuphasawat et al. 2019 "Goals, process, and
challenges of exploratory data analysis".

**Decision proposed.** adopt (supports m5-10 in 0.1; keep automatic insights out of the
default map).

## alzahrani-2023-biotools

```yaml
title: An investigation into various visualization tools for complex biological networks
authors: Hanin Alzahrani, Sara Fernstad
year: 2023
venue: Information Visualization 22(4), 323–339
doi: 10.1177/14738716231181545
record: crossref:10.1177/14738716231181545
fulltext: https://ndownloader.figshare.com/files/70130808 (Newcastle University repository copy, CC BY)
local: /home/tux/graphlab/papers/r10-users/2023-alzahrani-biotools.pdf sha256:98e8116e8da26fe6a51fa6ede883f927e83a5d4c9e14b2e53cabf8b88de5152b
read: full
read_parts: [abstract, background, Tables 1–12, method, findings, conclusion]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Which qualities of network visualization tools matter to people
who analyse biological networks (Cytoscape, Gephi, Pajek and others)? Found by the keyword
search for studies of Gephi and Cytoscape users.

**How it works.** 15 "generic" and 10 "heuristic" factors taken from the literature;
an online Likert survey (98 respondents) and 5 open interviews, run separately; thematic
analysis of interviews.

**Results, with their conditions.** Filtering was the top factor (73%), then user input and
customization (58%); advanced search 48% and free/open source 44% were lowest (Fig. 2).
Means of generic factors 3.41–3.88, SD 0.52–0.65 (Table 11). Interviewees: basic search is
enough; all said no tool handles large graphs well. Survey respondents: 36% students, 40%
lecturers, 51% with 1–3 years of experience (Tables 8–9).

**Limits.** Weak. "Percentage" in Fig. 2 is not defined; Likert scale range not stated; the
rated items are the authors' factors, not observed behaviour; one job category is
"Soldier"; 5 interviews. Pajek ranks first in the survey but Cytoscape dominates the
interviews, unexplained. Not cited by any decision.

**Takeaways for Everygraph.** It weakly confirms that filtering is what tool users ask for
first (Everygraph's viewer filters are in M7, m5-13) and that large graphs are an unmet
need. It is not strong enough to move a decision.

**Safe claims and do-not-claim.** Safe: "a survey of 98 biological-network tool users rated
filtering as the most important factor (Alzahrani and Fernstad 2023)". Do not cite it as a
study of how people use Gephi or Cytoscape: it records opinions on predefined factors.

**Citation leads.** DiVA (arXiv 2112.06267, requirement survey of 25 users naming Cytoscape
and Gephi set-up and scale problems).

**Decision proposed.** reject as evidence for decisions; keep as a pointer.

## amar-2005-lowlevel

```yaml
title: Low-level components of analytic activity in information visualization
authors: Robert Amar, James Eagan, John Stasko
year: 2005
venue: IEEE Symposium on Information Visualization (InfoVis 2005), pp. 111–117
doi: 10.1109/INFVIS.2005.1532136
record: openalex:W4237375617
fulltext: none read; author copy at https://faculty.cc.gatech.edu/~stasko/papers/infovis05.pdf timed out on five tries (2026-11-30)
local: none
read: secondary
read_parts: [the ten tasks and their definitions as reproduced in lee-2006-graphtasks Table 1 and pretorius-2014-mvntasks §3.1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [lee-2006-graphtasks, brehmer-2013-typology, pretorius-2014-mvntasks, saket-2014-grouptasks, kandel-2012-enterprise]
```

**Problem and contract.** Ten primitive analysis tasks, taken (per the citing papers) from a
corpus of questions about tabular data. Lee et al. (§3) and Pretorius et al. (§3.1) list
them: retrieve value, filter, compute derived value, find extremum, sort, determine range,
characterize distribution, find anomalies, cluster, correlate.

**How it works.** Not read. Per Lee et al. §1, "extracted from a corpus of questions about
tabular data". The method details (who wrote the questions, how many) are not verified here.

**Results, with their conditions.** None verified. Lee et al. note the last three tasks
(anomalies, cluster, correlate) have no ground-truth answer that is easy to compare with a
user's answer (§3).

**Limits.** Read through two citing papers only. Kandel et al. (§2) say the taxonomy is
mostly inside their "profile" and "model" phases and does not cover discovery, wrangling or
reporting. Brehmer and Munzner (§2) classify it as low-level: it says how, not why.

**Takeaways for Everygraph.** The ten tasks on our surfaces: retrieve value (inspection
panel; any table), filter (`filter`, `window`, CLI `VIEW`; viewer time strip), compute
derived value (every `run`/method; Polars on tables), find extremum and sort (`top`,
`--top`; panel's ranked connections), determine range and characterize distribution (no
surface: the degree histogram is left to the table library, `docs/api-sketch.md` § 7,
#183; the viewer shows no distributions), find anomalies (no dedicated surface), cluster
(`communities`, the map), correlate (none; table library). The gap is the distribution
tasks in the viewer, which Kandel's "profile" phase also needs. It goes to the coverage
table; a decision needs a better source than this one.

**Safe claims and do-not-claim.** Safe: naming the ten tasks with a citation. Do not claim
anything about the method or its sample until the paper is read.

**Citation leads.** Amar and Stasko 2005, "Knowledge precepts" (TVCG 11(4)), the
high-level tasks Pretorius quotes.

**Decision proposed.** monitor; read the full text if the author copy comes back (listed in
missing-tasks.md).

## angerbauer-2022-cvd

```yaml
title: "Accessibility for Color Vision Deficiencies: Challenges and Findings of a Large Scale Study on Paper Figures"
authors: Katrin Angerbauer, Nils Rodrigues, Rene Cutura, Seyda Öney, Nelusa Pathmanathan, Cristina Morariu, Daniel Weiskopf, Michael Sedlmair
year: 2022
venue: CHI '22, 23 pages
doi: 10.1145/3491102.3502133
record: crossref:10.1145/3491102.3502133
fulltext: https://visvar.github.io/assets/pdf/angerbauer2022accessibility.pdf (University of Stuttgart group page); data: doi:10.18419/darus-2608
local: /home/tux/graphlab/papers/r10-users/2022-angerbauer-cvd.pdf sha256:63c339e6bd43127c6f95c651857bfaf63ecfcbfa132b35a43c67769e5409561e
read: full
read_parts: [Abstract, §1-6, Figs. 1-6, 16-19 (captions); Tables 1-2 are garbled in the text extraction and were read only through §3.2 and the figure labels]
retrieved: 2026-11-30
area: r10-users
cites: [wu-2021-idd, kim-2021-designspace]
cited_by: [wang-2024-lowvision]
```

**Problem and contract.** How accessible are visualization figures (IEEE VIS
papers) to people with colour vision deficiency (CVD)? Exploratory, large scale,
static images, judged through simulation.

**How it works.** 1,710 images from VIS30K (2000, 2005, 2010, 2015, 2019) (abstract,
§3.1). Four simulated CVDs with Coblis, anomalous trichromacies plus monochromacy
(§3.1). Phase 2: four coders (one with protanomaly, who saw only originals) coded
210 images from 2019 and built 11 issue labels and 6 helpful-aspect labels (Fig. 1,
§3.2). Phase 3: 200 MTurk workers (98% approval, 1,000+ tasks) rated 1,500 images ×
4 CVDs = 6,000 simulated images, at least 5 coders each, 30,000 ratings, about
US$10,000 (§3.1, §4.1). Rating: accessible, borderline, not accessible, plus labels
and free text. 386 answers excluded after checks (§4.1.1). Results reported by
majority (> 50% of coders) and by minority (at least one coder) (§4.1.2).

**Results, with their conditions.**
- By majority, 60% of the 6,000 simulated images were accessible, 33% borderline,
  7% not accessible (§4.2.1). 97% had at least one coder calling it accessible; 50%
  had at least one calling it not accessible.
- Rarer CVDs (tritanomaly, monochromacy) did worst (Fig. 5).
- Agreement was low: all coders agreed on the rating for 13.8% of images; on an
  issue label for 0.2%; on a helpful aspect for 2% (§4.2.1, §5.2).
- At least one coder found issues in 40% of images, the majority in 4% (§4.2.1).
- The most frequent issue was not colour: low resolution (majority 10%, minority
  61%), then colours not distinguishable (9%) and text/font size (9%). For red-green
  CVDs, the top three were resolution, thin/small shapes and text size (§4.2.2).
- Labels were the most frequent helpful aspect (majority 47%, minority 84%),
  then descriptive text and texture (§4.2.2).
- Lessons (§5.1): do not rely on colour choice alone; add labels and redundancy;
  keep figures simple and readable; simulation helps awareness but is not the
  experience of people with CVD. Only eight people with actual or potential CVD
  took part, too few for patterns (§5.3). A second simulator (VSS) gave different
  results (Fig. 19).

**Limits.** Simulated CVD judged mostly by people without CVD. Mild
(anomalous) forms only for three CVDs. Static paper figures at 200 dpi; the
resolution finding may be an artefact of the dataset (authors say so, §5.1). No
task; ratings are opinions. Low agreement is a finding, but it also means the
labels cannot yet serve as metrics (§5.3.2).

**Takeaways for Everygraph.**
- `design/preview/style/data.html` already checks the palette with Machado et al.
  simulation and ΔE floors and adds labels where colours meet. This paper supports
  the labels and the "use fewer colours on the map" rule. It warns that a
  simulation pass is not evidence that people with CVD can read the map, and that
  a different simulator can disagree.
- The dominant non-colour issues (thin shapes, small text) apply to the map: region
  outlines of 1.5 px at 12% tint and small labels at the default zoom. These are the
  same items a low-vision check needs (wang-2024-lowvision). Put them in the m5-11
  probe list as product rules (outline width and contrast, minimum label size).
- Cheapest test: render `viewer.html` screenshots through two simulators (Machado
  and another, e.g. Brettel/Vienot) and check that the ΔE floors hold in both.

**Safe claims and do-not-claim.** Safe: "colour pairs on the map keep ΔE ≥ 8 under
simulated protanopia and deuteranopia (Machado 2009), and every colour has a label
or count." Do not write "colour-blind safe": simulation by one model, no people
with CVD tested, and agreement on CVD issues is low even among people.

**Citation leads.** Frane 2015 (psychology figures, with CVD participants); Jambor
et al. 2021 (biology figures, eLife; 2024 reviewed preprint on problematic images);
Machado, Oliveira, Fernandes 2009; Schulz et al. VSS simulator; "Challenging and
improving current evaluation methods for colour identification aids" ASSETS 2022
(10.1145/3517428.3544818).

**Decision proposed.** adopt (labels and redundancy as the rule; simulation as a
check, not a claim).

## backstrom-2007-wherefore

```yaml
title: "Wherefore art thou R3579X? Anonymized social networks, hidden patterns, and structural steganography"
authors: Lars Backstrom, Cynthia Dwork, Jon Kleinberg
year: 2007
venue: WWW 2007
doi: 10.1145/1242572.1242598
record: openalex:W2163263459
fulltext: https://www.cs.cornell.edu/home/kleinber/www07-anon.pdf (author page)
local: /home/tux/graphlab/papers/r10-users/2007-backstrom-wherefore.pdf sha256:df7b36d99ce0ebb2bb91817eebdbb1cf5767b755ad19ceefbe6bb3d2a1932d36
read: full
read_parts: [§1–5, Thm 2.1, Thm 3.1, Fig. 1–3]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [hay-2008-resisting, narayanan-2009-deanonymizing, ji-2017-survey, liu-2008-identity]
```

**Problem and contract.** Can one anonymized copy of a social graph (names replaced by random
ids, no attributes, undirected) reveal whether edges exist between chosen people? Adversary
either joins the network before release (active), or is an ordinary member who colludes with a
few friends after release (passive).

**How it works.** Walk-based active attack: create k fake accounts with a random internal graph
plus a Hamiltonian path and random external degrees, link subsets of them to each target, then
find the planted subgraph after release by a search pruned by degree and internal-edge tests
(§2). Cut-based attack: attach a dense random subgraph by few edges and find it with a
Gomory–Hu tree (§3). Passive attack: a user and k−1 neighbours search for their own known
subgraph and the neighbours attached to unique subsets of them (§4).

**Results, with their conditions.** On LiveJournal (crawl of Feb 2006; 4.4 M nodes, 77 M edges in
the giant component, §2.3): k = 7 fake nodes find the planted subgraph with high probability
(Fig. 1, two degree ranges [10,20] and [20,60]) and reveal on average 34 and 70 targets, i.e.
up to C(70,2) = 2,415 edge relations. The search tree stays near the count of nodes with the
first degree (~90,000 vs ~70,000). Every Hamiltonian 7-node graph already occurs in LiveJournal,
so uniqueness comes from the degree sequence. Theory: Θ(log n) nodes suffice (Thm 2.1);
Ω(√log n) are necessary; the cut-based attack meets this. Cut-based numbers: on 100 M nodes,
12 fake accounts identify 3 users with probability ≥ 0.99 (§3). Passive: coalitions of 4 (refined
algorithm) find themselves with high probability (Fig. 2); a coalition of k can compromise at
most 2^k − 1 users and in practice few (Fig. 3); a semi-passive variant compromises many more.

**Limits.** LiveJournal is public data with anonymization simulated. The authors do not attack
any aggregated release. Active attacks need the ability to create accounts and edges before
release; that does not apply to most graphs a user loads into Everygraph, but it applies to any
graph scraped from an open platform. §5 argues that fixing particular attacks misses the point
and points to differential privacy and to interactive mechanisms; it states that too many
accurate answers lead to "blatant non-privacy" (citing Dinur–Nissim).

**Takeaways for Everygraph.**
- Confirms m8-09 and the DECISIONS row "A structure-only export": topology alone identifies
  people, also on lj itself (the same LiveJournal graph family Everygraph benchmarks on). The
  `--topology-only` notice should keep saying so. No code change.
- For a **full** `.egmap` (per-node adjacency, degrees, tree paths) every attack here applies
  unchanged; `reveal="full"` must be described as "everything needed to rebuild the graph".
- For a **summary** map the walk-based search has nothing to search (no node-level records). A
  variant remains possible in principle (my inference, not tested in any paper read): planted
  accounts that form their own region of ≥ k nodes, linked to targets, would shift the pair
  weights between their region and the targets' regions, telling the attacker which region a
  target is in. Region membership is weaker than edge disclosure, but m5-15's threat model should
  name it. Cheapest test: plant 7–20 nodes in lj with the paper's recipe and check what a summary
  map shows.

**Safe claims and do-not-claim.** Safe: "removing names does not protect a graph; a few planted
or colluding accounts suffice on a 4.4 M-node social graph". Do not use it to claim that summary
maps are attackable in the same way; nobody showed that.

**Citation leads.** Dwork et al. on differential privacy (refs. [11, 12]); Dinur–Nissim 2003 (ref. [10]);
Gomory–Hu cut trees on Web graphs (ref. [16]).

**Decision proposed.** adopt (as evidence for wording in m8-09 and for `reveal="full"`).

## batch-2018-visgap

```yaml
title: The interactive visualization gap in initial exploratory data analysis
authors: Andrea Batch, Niklas Elmqvist
year: 2018
venue: IEEE VAST 2017 (TVCG 24(1), 278–287)
doi: 10.1109/TVCG.2017.2743990
record: crossref:10.1109/tvcg.2017.2743990
fulltext: https://www.cs.au.dk/~elm/pdf/visgap.pdf (author copy, marked "Submitted to IEEE VAST 2017"; may differ from the published version)
local: /home/tux/graphlab/papers/r10-users/2018-batch-visgap.pdf sha256:b26d135f18ed489fd0af508341d3cb325130ba363b68b244232d5b53866bb590
read: full
read_parts: [abstract, §1–7, Table 1, Fig. 1–4, appendix (interview questions)]
retrieved: 2026-11-30
area: r10-users
cites: [kandel-2012-enterprise]
cited_by: []
```

**Problem and contract.** Data scientists use interactive visualization mostly at the end,
to communicate. Why is it absent from initial exploration, and what would bring it in? Not
graph-specific.

**How it works.** Contextual inquiry with a twist: 8 data scientists and economists from US
federal agencies (5 men, 3 women, age 26–50, 4–20 years experience; self-selected), in
their own workplace and tools, about 2 hours each: interview (10–15 min); one hour to
answer one of four open questions with public data of their choice; sketching of helpful
visualizations (20–30 min); final interview. Visualization was never mentioned in
recruitment or introduction, to avoid priming (§4.3). Open coding of recordings and notes.

**Results, with their conditions.**
- Time in the one-hour task (Table 1): discovery 37 min (of which about 22 min reading
  reference material and 15.25 min searching metadata for the data), ETL 9 min,
  exploration 14 min. Static charts made by 50.0%, 0.0% and 62.5% of participants in these
  stages. Nobody used interactive visualization (§5.2).
- Tools: 1 used Python, 3 R in RStudio, 5 Excel; nobody used a visualization tool outside
  their analysis environment; every participant looked at the data as a table; the two
  most experienced used no visualization at all (§5.2.1).
- Sketches: most participants saw a table as the most helpful aid; all drew search bars
  or drop-downs for finding data; only one drew an interactive element (a tooltip) (§5.3).
- Reasons for not visualizing: no time (5 of 8), numbers more precise, not needed for
  simple data (5 of 8). One participant said the exception is data that is structurally
  complex, "representing networks", or spatial (§5.4.3).
- Recommendations (§6.3): build visualization inside the environments analysts already use,
  with their syntax (one-line calls); make it a first-class step whose interactive actions
  can be exported to the next step; augment tables rather than invent new idioms.

**Limits.** n = 8, one employer type (US federal), self-selected; the authors chose the
questions, so the one-hour task overweights data discovery; one hour is short for
exploration; single coder implied, no reliability reported; the text read is the submitted
version. Not about graphs: only one participant had used a network library (SNAP, §5.1.3).

**Takeaways for Everygraph.**
- Supports, as a requirement from outside the graph field, three choices Everygraph already
  made: the map is a notebook object (`m = g.map()`), selections come back as tables
  (`m.selection.nodes()`), and results print as tables first. Level, arguably ahead of the
  graph tools in this area (Gephi and Cytoscape are separate applications).
- The "export the interactive action" requirement maps to URL state (m5-06) and
  `m.selection`; a gap is that the viewer state cannot be read back into Python as a
  value (which region, which zoom, which colour mode) except through `selection`. A
  `m.view` with the URL fields would close it. Cost: small; owner m5-10 (widget).
- One-line calls with familiar syntax: matches api-sketch choices (methods, short names).
  No change.

**Safe claims and do-not-claim.** Safe: "in a contextual inquiry with 8 federal data
analysts, none used interactive visualization during initial exploration; all looked at
tables (Batch and Elmqvist 2018)". Do not claim it says anything about graph analysts:
almost no graph work was observed.

**Citation leads.** Kandel et al. 2012 (archetypes); Alspaugh et al. 2019 (futzing,
already carded); Wongsuphasawat et al. 2019 "Goals, process, and challenges of EDA";
Ruddle et al. 2023 data profiling; Wootton 2024 MIT thesis "Charting EDA" (citer).

**Decision proposed.** adopt as supporting evidence for the notebook-first design; add a
readable view state (`m.view`) to m5-10 as a small item.

## becker-2019-errormessages

```yaml
title: "Compiler Error Messages Considered Unhelpful: The Landscape of Text-Based Programming Error Message Research"
authors: Brett A. Becker, Paul Denny, Raymond Pettit, Durell Bouchard, Dennis J. Bouvier, Brian Harrington, Amir Kamil, Amey Karkare, Chris McDonald, Peter-Michael Osera, Janice L. Pearce, James Prather
year: 2019
venue: ITiCSE Working Group Reports 2019, 177–210
doi: 10.1145/3344429.3372508
record: crossref:10.1145/3344429.3372508
fulltext: not obtained (see missing.md); guidelines read in WG21 P2429R0, https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2022/p2429r0.pdf
local: /home/tux/graphlab/papers/r10-users/2022-wg21-p2429-errors.pdf sha256:74692b61d1db8c27b7bbbf32052eed98bb790c92afb4e0538d7ad93f2caafbbd
read: secondary
read_parts: [the guideline list as quoted in P2429R0 "Guidelines"; P2429R0 sections Readability, Cognitive load, Structured output]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** A survey of more than 300 works on compiler and run-time error
messages, ending with guidelines graded by the kind of evidence behind them (historical,
anecdotal, empirical). The grading is in the original only, which was not obtained.

**The guidelines, as quoted in P2429R0.** Increase readability (plain language, concise,
for humans); reduce cognitive load (information near the cause, no redundancy, several
modalities); give context; use a positive tone; show minimal examples of similar errors;
show solutions or hints; let the user control the presentation; scaffold the link between
concepts and the error; argue logically; report at the right time with the right amount.
P2429R0 adds a 2021 readability study: shorter, positively phrased, jargon-free messages
read better, and experts and students judge readability differently; and it recommends
structured output (JSON, SARIF) so tools can filter and present errors.

**Takeaways for Everygraph.** `docs/ux-contract.md` § 6.1 already meets most of these: one
plain sentence of what; why in at most three lines with the arithmetic; "Ways forward" as
copyable commands (solutions); the state left behind; § 6.5 on tone; the notebook card
with the traceback folded (control over presentation, M-4); one JSON document per error
(M-5, structured output). Not covered, and not needed for 0.1: examples of similar errors.
The earlier review's verdict "probably level, unverified" becomes **level, by the quoted
guidelines**; the evidence grade of each guideline stays unread. A cheap check that fits
m8-02's LLM-in-the-loop run: count how often an agent recovers from an error by using a
listed way forward.

**Safe claims and do-not-claim.** Safe: "§ 6.1 follows the published error-message
guidelines (Becker et al. 2019)". Do not claim these guidelines are each backed by
experiments: many are anecdotal or historical by the authors' own grading (not read).

**Citation leads.** Barik et al. 2017 "Do developers read compiler error messages?" (ICSE);
Denny et al. 2021 readability of error messages; arXiv 2609.35381 on error messages for
MCP agents (passed to the llmgraphs reader).

**Decision proposed.** adopt (record § 6.1 as level).

## behrisch-2026-graphpolaris

```yaml
title: "GraphPolaris: a system for query, analysis, and visualization of graph databases"
authors: Michael Behrisch, Sjoerd Vink, Leonardo Christino, Remco Chang
year: 2026
venue: arXiv preprint; the PDF states it is the author's version of an IEEE TVCG article (DOI placeholder)
arxiv: 2607.12845
record: arxiv:2607.12845
fulltext: https://arxiv.org/pdf/2607.12845 (v1, 2026-07-14)
local: /home/tux/graphlab/papers/r10-users/2026-graphpolaris.pdf sha256:c8432ec5fcd544c5f81067c7b708ea585231741761cdca4ad104bd3d73a4522b
read: partial
read_parts: [abstract, §1, §2–3 (formative survey and design priorities R1–R4), Fig. 2–3; system, MILC deployment and §8 limitations not read]
retrieved: 2026-11-30
area: r10-users
cites: [li-2023-kgpractice]
cited_by: []
```

**Problem and contract.** A no-code visual query and analysis system for graph databases.
This card covers only its formative survey, which is the part about practitioners.

**How it works.** Online survey, 17 questions, built on li-2023-kgpractice; N = 18 people
with experience of graph visualization or databases, recruited through the authors'
networks; self-selected, "skewed toward technically experienced practitioners"; thematic
analysis (§2–3). Full questionnaire in an appendix (not read).

**Results, with their conditions.** N = 18:
- Ranked pain points (Fig. 2): real-time exploration first and less dependence on
  technical colleagues second; tool complexity and learning query languages lower. The
  text reports e.g. "mean: 7, avg: 6.12", a labelling error (probably median and mean).
- Feature importance, 1–5 (Fig. 3): several visualization types (median 4, mean 3.9);
  sharing queries and results (median 4, mean 3.3); real-time feedback, collaboration,
  database integration, export (median 3); automated insights (2.5), no-code analytics
  (2), mobile (2) lowest.
- Themes: 10 build graphs from tables in libraries (NetworkX, igraph, SNAP); only 7 use a
  graph database with libraries; 7 struggle to make meaningful pictures of complex
  relations and fall back to tables; 7 say tools do not meet their needs.

**Limits.** 18 self-selected technical respondents; Likert medians on a small sample; no
statistics; the authors themselves read it as "practitioner context rather than as
representative evidence". Graph-database framing.

**Takeaways for Everygraph.** It replicates, at small scale, three points of older
studies: people build graphs from tables with Python libraries (our story 1 and 6 path),
they fall back to tables (li-2023-kgpractice), and they rank automatic insight low
(alspaugh-2019-futzing). Sharing results ranks high: our shared `.egmap` plus tables in
Arrow cover it. Nothing new to build; use only as corroboration, never alone.

**Safe claims and do-not-claim.** Safe: "a 2026 survey of 18 practitioners ranked
real-time exploration and sharing high and automated insights low". Do not cite as
representative.

**Citation leads.** Its MILC deployment (22 months) might be worth reading for workflow
evidence; Lissandrini et al. on KG exploration; Dagstuhl 22031.

**Decision proposed.** monitor.

## bhattacharjee-2020-ppvis

```yaml
title: "Privacy-preserving data visualization: reflections on the state of the art and research opportunities"
authors: Kaustav Bhattacharjee, Min Chen, Aritra Dasgupta
year: 2020
venue: Computer Graphics Forum 39(3):675–692 (EuroVis 2020 STAR)
doi: 10.1111/cgf.14032
record: crossref:10.1111/cgf.14032 ; openalex:W3043605787
fulltext: https://diglib.eg.org/items/04881d4a-4435-420e-a050-52d8a78560bc (Eurographics Digital Library, open file v39i3pp675-692.pdf)
local: /home/tux/graphlab/papers/r10-users/2020-bhattacharjee-ppvis.pdf sha256:f1cccf7916a0620aebe6b13108282a50491d1e9fb509c7be95eae138a8202ebd
read: partial
read_parts: [§1, §3 (method), §4 (problem characterization), §5 (anonymization methods, tasks), §6 (6.1–6.3), §7.1–7.2 start; §2 background skimmed; reference list not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2019-graphprotector]
cited_by: []
```

Note: the brief listed this as "Dasgupta, Maguire, Abdul-Rahman, Chen 2020". The API record and
the PDF give Bhattacharjee, Chen, Dasgupta. Dasgupta, Maguire, Abdul-Rahman, Chen is a 2014 IEEE
VIS workshop paper on health records (lead).

**Problem and contract.** Survey of how visualization handles privacy: for data owners (choose
anonymization, assess risk), consumers and subjects. Input privacy (sanitizing data) and output
privacy (whether the chart itself leaks).

**How it works.** About 400 papers from IEEE/ACM libraries, Google Scholar, health and social
science venues, filtered to **38** papers that propose a visualization method for privacy (§3.1).
Classification by user, problem, task (hiding data > 50% of papers; evaluating risk ~30%;
understanding policy ~25%; trade-offs ~18%; comparing algorithms ~18%), anonymization method (data
uncertainty vs. visual uncertainty), and visual channel.

**Results, with their conditions.** §6.2: high-accuracy channels (position) identify records;
cluster-based k-anonymous parallel coordinates and scatter plots leak through cluster borders and
through reordering and brushing; drill-down "should be adaptively restricted based on the
associated risks". §6.3 and Fig. 11: **aggregated, low-accuracy encodings (bar charts, area,
glyphs) are not privacy-preserving by themselves**: a bar chart with one non-zero category per
group discloses an attribute given quasi-identifiers. §7.1: few controlled studies test whether
the guarantees hold for people; the authors name three exceptions.

**Limits.** A survey with a subjective classification; no graph or network-map section beyond
GraphProtector; no empirical results of its own.

**Takeaways for Everygraph.**
- Supports the view that a summary map is safe only as far as its **data** is; the drawing adds
  nothing (all exact counts are in the file and the caption). So m5-15's guarantees must be stated
  on the file, not on what the viewer shows.
- Interaction (drill-down, brushing) is a leak channel: for Everygraph the "drill-down" equivalent
  is the reader opening the file; nothing hides behind interaction. For m9-02 agent sessions,
  interactive restriction would need the care of dinur-2003-revealing.
- Group attribute disclosure in aggregated charts (Fig. 11) = the "degenerate block" and
  "only-one-partner" cases in hay-2008-resisting and hundepool-2026-sdchandbook.

**Safe claims and do-not-claim.** Safe: "aggregation in a chart does not by itself protect
privacy". Do not cite it for any number about graphs.

**Citation leads.** Dasgupta & Kosara 2011 (screen-space k-anonymity); Dasgupta, Kosara, Chen
2019 (risk metrics for clustered plots); Ragan et al. 2018 (incremental disclosure); Wang et al.
2017 (privacy exposure risk tree); Dasgupta, Maguire, Abdul-Rahman, Chen 2014 (EHR workshop).

**Decision proposed.** monitor (supports wording; no design change of its own).

## bigelow-2019-origraph

```yaml
title: "Origraph: Interactive Network Wrangling"
authors: Alex Bigelow, Carolina Nobre, Miriah Meyer, Alexander Lex
year: 2019
venue: IEEE VAST 2019
doi: 10.1109/VAST47406.2019.8986909
arxiv: 1812.06337
record: crossref:10.1109/vast47406.2019.8986909
fulltext: https://arxiv.org/pdf/1812.06337 (v3)
local: /home/tux/graphlab/papers/r10-users/2019-bigelow-origraph.pdf sha256:16406e05ab962c9fcf5f6e3da66232deafccc7201310244647a29c1d37f5dcd6
code: https://origraph.github.io/ (not read)
read: full
read_parts: [§1–5 (operations taxonomy), §6 views (skimmed), §8–9 use cases (skimmed), §10.3 evaluation, §10.4 limits, §11]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Network data rarely arrives in the shape an analysis needs. The
paper names a set of *network wrangling* operations and builds a tool that lets
non-programmers apply them and see the result at once.

**How it works.** Operations (§5): *model* operations — create a network from tables,
connect classes by matching attributes (with a heuristic that ranks candidate key pairs),
promote an attribute to a node class, convert nodes to edges and back (actor–movie–actor to
actor–actor), project an edge along a path with rules, create supernodes, roll up parallel
edges; *item* operations — filter by attribute, filter by connectivity (multi-hop);
*attribute* operations — derive within a class, derive from connected classes (the
network form of split-apply-combine). Views: the network model (classes and their
relations), an attribute table, a sample of the network.

**Results, with their conditions.** Two use cases (gender in film; money and the war in
Yemen). The authors "consciously chose not to run a quantitative study" (§10.3); usability
is future work. Scales to thousands of nodes and edges (§10.4).

**Limits.** No evaluation with users; small data; the operation set comes from the
authors' experience and a literature analysis.

**Takeaways for Everygraph.**
- Everygraph's import is "edges from columns" with `duplicates=` and `self_loops=` rules
  (`docs/api-sketch.md` § 1, § 9); a graph is immutable, and derivations happen in the
  table library (story 6). Of Origraph's operations, Everygraph covers roll-up of parallel
  edges (`duplicates="sum"`), attribute filters (`g.filter`), and derived attributes outside
  the engine. It has no projection (bipartite to one-mode, path-based edges), no
  node-to-edge conversion, no supernodes from an attribute, and no connectivity-based
  filter by name. For large graphs these reshapes are exactly what a table library cannot
  do cheaply (a projection is a join that can explode). Where: a candidate issue for the
  algorithm catalogue (r2) and the API (r12); the workflow gap list in this area's
  synthesis. Cost: medium; risk: output size (projection of a hub-heavy bipartite graph is
  quadratic in degree), which the planner must estimate before running.
- The wrangling step is part of the analyst's workflow before any map: the ten user stories
  start from a ready edge list. A "from two tables to a graph" story is missing.

**Safe claims and do-not-claim.** Safe: "network wrangling needs operations such as
projection, node–edge conversion and connectivity-based derivation (Bigelow et al. 2019)".
Do not claim users were shown to need them: no user study.

**Citation leads.** Ploceus (Liu et al. 2011), Orion (Heer & Perer 2014); Kandel et al.
2011 Wrangler; Nobre et al. 2019 multivariate networks STAR.

**Decision proposed.** defer (a projection operation and a wrangling story after 0.1; note
the gap now).

## biggs-2022-audiom

```yaml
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
```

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

## block-2022-provenance

```yaml
title: "The Influence of Visual Provenance Representations on Strategies in a Collaborative Hand-off Data Analysis Scenario"
authors: Jeremy E. Block, Shaghayegh Esmaeili, Eric D. Ragan, John R. Goodall, G. David Richardson
year: 2022
venue: IEEE TVCG (VIS 2022; Crossref lists year 2022, pages 1–11, no volume)
doi: 10.1109/TVCG.2022.3209495
arxiv: 2208.03900
record: crossref:10.1109/tvcg.2022.3209495
fulltext: https://arxiv.org/abs/2208.03900v1
local: /home/tux/graphlab/papers/r10-users/2022-block-provenance.pdf sha256:dbf53f66b40f18cbc801d4690c26cc498a5961dbb923ff51cc23eaba8def8a7c
read: full
read_parts: [§1–6, §5.1 limitations, Figs. 1–7, reference list]
retrieved: 2026-11-30
area: r10-users
cites: [heer-2008-histories, ragan-2016-provenance, xu-2020-provenancesurvey]
cited_by: []
```

**Problem and contract.** When a second analyst continues a first analyst's work, does a
provenance view help, and does its form matter? Two forms are compared: *Coverage* (what
was looked at, no time) and *History* (what was done, in order). Text documents, not
graphs. The arXiv v1 (8 August 2022) was read; the published version was not compared.

**How it works.** Between-subjects, remote, 30 minutes per session, think-aloud, screen
recording, interaction logs, semi-structured interview (§3.4).
- Participants: 41 undergraduates from an upper-level CS course, paid in course credit;
  5 excluded (technical problems, language, misunderstanding); 36 analysed, 12 per
  condition, later ones assigned to balance groups. Self-rated analysis ability mean 3.14
  of 10: novices (§3.5).
- Task: VAST Challenge 2010 mini challenge 1 (fictional arms dealing), 103 documents, 16
  relevant (§3.2). All conditions got a note from "Analyst A", made from a researcher's
  pantomimed session (15 documents opened, 31 searches, 53 highlights) leading to a
  partly correct conclusion (§3.3).
- Conditions: Control (note only); Coverage (list of countries with bars of the share of
  documents A explored; click colours those documents); History (11 segments of A's
  searches and highlights with small timelines; click colours the documents of a segment)
  (§3.3, Fig. 2).
- Measures: written conclusion scored by one author on a four-level rubric; confidence
  coded high/low from hedges in the interview (one coder, a second on edge cases);
  overlap and independence ratios of documents opened vs A's; interaction rate;
  filtering events; strategies from open coding of the first 10 minutes by one author.

**Results, with their conditions.**
- Written conclusions: no systematic difference by condition; the rubric did not have
  the fidelity to detect one (§4.1, §5.1).
- Confidence: 55% high, 45% low overall. Fisher's exact test found a main effect of
  condition (p < 0.05); Bonferroni post hoc tests found no pairwise difference (§4.1,
  Fig. 3). The text says the majority of the History group had low confidence (§5).
- Overlap ratio: no significant difference (Fig. 4a).
- Independence ratio: Kruskal–Wallis H(2) = 7.01, p < 0.05; Dunn post hoc significant only
  History vs Control (p < 0.05) (§4.2, Fig. 4b). Epsilon-squared is about 0.20 (my
  computation, H/(n−1) with n = 36); the paper reports no effect size.
- Medians: Control opened 41.5 documents at 0.95 interactions/s; History opened 28.5
  documents with 18.0 filtering events (difference not significant) (§4.2).
- Filtering done by minute 15: Fisher's exact p < 0.001; History differed from Control
  (p = 0.001) and from Coverage (p < 0.001); Coverage vs Control no difference (§4.2,
  Fig. 5). This partly reflects the History panel's design: one click per segment.
- Strategies: keyword browsing, random access, reviewing origin, starting over (n = 4);
  association with condition not significant (§4.3, Fig. 6).
- "Overwhelmed": from interviews and observation of the History group, not counted (§5).
- Hypotheses: H1 (history leads to more verification) "supporting evidence"; H2 (coverage
  lets users move on quickly) rejected: Coverage was not better than Control (§5).

**Limits.** n = 12 per cell, novice students, one scenario, text data, 30 minutes. Many
tests with few corrections reported, one coder for the main qualitative measures, no
effect sizes, no measure of correctness that worked. The History panel's interaction cost
(click each segment) is confounded with "history" as content. The prior analyst was
pantomimed. Authors list most of these (§5.1).

**Takeaways for Everygraph.**
1. *Do not ship an interaction history as a sharing feature.* The only firm finding is
   that a full step history changed what the second person read (less independent work)
   and, by their report, overloaded them; coverage was not better than a note. So for a
   shared `.egmap` the minimal design is the author's short note plus named views
   (bookmarks), not a log. Where: m5-06 scope stays as is; record the reason in
   `design/DECISIONS.md` if history is proposed later.
2. *Self-navigation is a different need.* A short back stack (back/forward over views,
   kept in the session or browser history) helps the user who is exploring, and is not
   shared. It is cheap if URL state exists (each view a history entry). This study says
   nothing for or against it.
3. *Privacy.* An interaction log in a shared map shows what the author looked at, which in
   a summary map can point to a small, sensitive region. Never include it in a summary
   export.
Cheapest falsifiable test, only if someone proposes history sharing: 6–8 people continue a
colleague's map with (a) note plus 3 named views vs (b) the same plus a step history;
measure time to the first new finding and whether the colleague's errors are caught.

**Safe claims and do-not-claim.** Safe: "In a 36-person hand-off study with text
documents, a step-by-step history made continuing analysts open fewer documents of their
own (independence H(2) = 7.01, p < 0.05; History vs Control only), and History users
reported feeling overwhelmed." Do not claim that coverage views "help", that history
"lowers accuracy", or that the result holds for graph maps or expert analysts.

**Citation leads.** Zhao et al., knowledge-transfer graphs for hand-off (TVCG 24(1) 2018,
10.1109/TVCG.2017.2745279) [75]; Sarvghad and Tory, analysis history for collaboration
(GI 2015) [56]; Sarvghad, Tory, Mahyar, dimension coverage [57]; Mathisen et al.,
InsideInsights [38]; Wall et al. on coverage and bias [68]; Ragan et al., level of detail
of provenance [52].

**Decision proposed.** reject a shared interaction history for 0.1 and m9-06; monitor
hand-off studies with expert users.

## blythe-1996-layout

```yaml
title: The effect of graph layout on inference from social network data
authors: Jim Blythe, Cathleen McGrath, David Krackhardt
year: 1996
venue: Graph Drawing GD'95 (LNCS 1027), 40–51
doi: 10.1007/BFb0021789
record: crossref:10.1007/BFb0021789
fulltext: owner download, 2026-11-30
local: /home/tux/graphlab/papers/r10-users/1996-blythe-layout.pdf sha256:346ecd8d139b8f7316199b9506c6a5d465f037b16da438898a76618d69a3fe04
read: full
read_parts: [§1–4, Tables 1–5, Figs. 1–4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Note on the id given in the brief.** The DOI in the brief (10.1007/BFb0021784) resolves to
a different chapter: Agarwal, Aronov, Pach, Pollack, Sharir, "Quasi-planar graphs have a
linear number of edges" (GD'95), a combinatorial-geometry result with no bearing on this
area. The owner downloaded it too; it was checked (title, abstract) and not carded. The
correct DOI, from Crossref, is 10.1007/BFb0021789.

**Problem and contract.** Conference precursor of mcgrath-1997-spatial: does the layout of
one fixed social network change what viewers infer about prominence, bridging and the
number of groups?

**How it works.** 80 graduate students who had just finished an organisational-theory
course; one symmetric graph of 12 actors and 24 ties, density 36 %, four cliques; five
hand-made drawings (drawing 5 a circle); each student rated five focal nodes on 1–7 scales
in three of the five drawings (incomplete balanced Latin square) and wrote a group count.

**Results.** Mean-centred prominence and bridging scores change with the drawing for each
focal node (ANOVA, F from 2.42 to 6.99; Tables 2–3). OLS over 1,127 observations:
prominence rises with degree and **falls with distance from the drawing's centre**; bridging
rises with betweenness and falls with the node's mean "betweenness angle" (both p < .001).
"While the ordering of prominence and importance as a bridge does not change across
drawings, the relative values ... do change" (§ 3). Group counts differ by drawing; the
circle gives a much flatter distribution (Kolmogorov–Smirnov, Table 5); a two-clump drawing
was not read as two groups by many.

**Limits.** One 12-node graph, hand-made drawings, trained students; Likert ratings, not
decisions. The journal version (mcgrath-1997-spatial) has the full models and the error
analysis.

**Takeaways for Everygraph.** None beyond mcgrath-1997-spatial; the full read confirms it.
One nuance for wording: in this paper the *mean* rank order of the focal nodes held across
drawings; the misreadings are in individual judgments and in relative values (the journal's
error tables). So the claim stays "position changes judged centrality", not "position
reverses the average ranking".

**Safe claims and do-not-claim.** Safe: "with structure held fixed, distance from the
drawing's centre lowered judged prominence (Blythe et al. 1996, n = 80, 12-node graph)".
Do not claim the average ranking flips.

**Citation leads.** None new.

**Decision proposed.** adopt as a confirming source for mcgrath-1997-spatial.

## boninsegna-2025-topdown

```yaml
title: Differentially private release of hierarchical origin/destination data with a TopDown approach
authors: Fabrizio Boninsegna, Francesco Silvestri
year: 2025
venue: Proceedings on Privacy Enhancing Technologies 2025(3):29–43
doi: 10.56553/popets-2025-0087
record: crossref:10.56553/popets-2025-0087
fulltext: https://petsymposium.org/popets/2025/popets-2025-0087.pdf (open access, CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2025-boninsegna-topdown.pdf sha256:5814b16fdf4474d2353dbc936f51c13ae2d32905778f2f604905681478f0e471
code: https://github.com/aidaLabDEI/TDA_hierarchical (not read)
read: partial
read_parts: [§1–3 (problem, related work, DP background), §4 tree construction and privacy proof sketch, §5 experiments (setup, Fig. 3–4 text, footnote 10), §6 conclusion; Theorem 11 proof skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [abowd-2018-census, hay-2010-consistency]
cited_by: []
```

**Problem and contract.** Release flows between areas (origin → destination counts) at every
level of a fixed geographic hierarchy, under DP, so that coarse flows are more accurate than fine
ones ("zoom-in"), children add to parents, and few false flows appear. Unit of privacy: one trip;
bounded DP (total count invariant). The hierarchy is public.

**How it works.** The O/D table is parsed into origin and destination trees (each pair of areas
at a level is a node whose children refine origin then destination). InfTDA = TopDown: at each
level add discrete Gaussian noise (zCDP), then post-process the noisy children so they are
non-negative integers summing to the already fixed parent, minimising the Chebyshev (ℓ∞)
distance with an integer optimiser (IntOpt) that removes small values first. Thm 1: maximum
absolute error at level ℓ is Õ(√(ℓ³g)) for g levels.

**Results, with their conditions.** ISTAT 2011 commuting data, 28,805,440 commutes; experiments
cut at municipality level (~500,000 non-zero O/D pairs out of more than 65 million possible),
tree depth 6; ε ∈ {0.1, 1, 10}, δ = 10⁻⁸, uniform budget across levels, 10 runs (Fig. 3). TopDown
methods give maximum absolute error "of about 100 (resp. 1000)" at ε = 1 (resp. 0.1) (text on
Fig. 3), error grows towards finer levels, InfTDA has fewer false positives than TDA variants and
is the fastest TopDown method; a stability-based histogram is about an order of magnitude more
accurate on municipality flows but poor on range queries. Footnote 10: with ε = 10 an attacker's
prior suspicion of 10% can rise to 99.9%; with ε = 1, to 23%.

**Limits.** Public hierarchy; one trip per person (sensitivity grows with trips per person, §4);
error bars are min–max over 10 runs; real data only Italian commuting. Our case differs: the
"areas" (regions) are computed from the same private graph.

**Takeaways for Everygraph.**
- **m9-12 has a direct template**: region sizes and pair weights between regions at every level
  of the map tree are an O/D table over a hierarchy (edge = trip). InfTDA gives consistent,
  non-negative integer counts with an error bound per level, i.e. a `reveal="dp"` map that still
  "adds up". Condition: the region tree must be public or produced privately (nguyen-2016-
  dpcommunities), and edge-level DP protects one relationship, not a person.
- Its footnote gives the plain-language reading of ε that m9-12 should put next to any ε table;
  ε = ln n / 2 (about 7 on lj-sized graphs) is in the weak range.
- Licence of the code unknown (not read); the algorithm is described well enough to reimplement.

**Safe claims and do-not-claim.** Safe: "hierarchical pairwise counts can be released under DP
with children summing to parents and error bounded per level, given a public hierarchy". Do not
claim it applies to a data-derived hierarchy.

**Citation leads.** the Census TopDown paper, their ref. [1]; Cormode et al. (sparse DP histograms);
Aumüller et al.; Desfontaines et al. (sparse histograms); OpenDP library.

**Decision proposed.** experiment — the reference design for m9-12's note.

## bonsignore-2009-nodexl

```yaml
title: "First steps to NetViz Nirvana: evaluating social network analysis with NodeXL"
authors: Elizabeth M. Bonsignore, Cody Dunne, Dana Rotman, Marc Smith, Tony Capone, Derek L. Hansen, Ben Shneiderman
year: 2009
venue: 2009 International Conference on Computational Science and Engineering (SIN'09), 332–339
doi: 10.1109/CSE.2009.120
record: crossref:10.1109/cse.2009.120
fulltext: https://www.cs.umd.edu/users/ben/papers/Bonsignore2009First.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2009-bonsignore-nodexl.pdf sha256:1b7e221cf7e4af9e9d13f237e602ee58a1684445ff533a117cfa029b073a9311
read: full
read_parts: [abstract, §I–VI, Fig. 1–5]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2008-statistics, lee-2006-graphtasks, shneiderman-2006-mils]
cited_by: []
```

**Problem and contract.** Can novices learn SNA with a tool that puts metrics and a graph
side by side in a spreadsheet (NodeXL in Excel 2007), and what blocks them?

**How it works.** Two qualitative studies, MILC-inspired.
- IS group: 15 information-science graduate students in a 5-week seminar; almost none knew
  SNA; lab tutorial from the authors' draft textbook; 3 assignments (first on a given
  dataset, then their own); one 1-hour contextual-inquiry session each; diaries; pre- and
  post-surveys (§II-A).
- CS group: 6 computer-science students with network-visualization background; one
  90-minute session each: tutorial, then 30–45 min on a dataset of their choice to find a
  social role, a subgroup and one more thing of interest; observed and surveyed (§II-B).
- Students were taught the four "NetViz Nirvana" goals: every node visible, every degree
  countable, every edge followable, clusters and outliers identifiable (§III).

**Results, with their conditions.** Counts, no statistics:
- CS users: 16 praises over 10 aspects; 96 criticisms and feature requests over 37 areas;
  11 raised by ≥ 2 participants, 2 by ≥ 3 (§IV).
- Top complaint: the tool was not responsive at all times; 3 of 6 wanted a progress
  indicator with stop or pause during layout; linked selection between sheet and graph
  slowed 2 users on large data; one wanted live updating off, 3 liked it on (§IV).
- Wanted: context-menu actions on the graph, simpler ribbon, shortcuts; aggregation of
  duplicate edges by sum, median or mean, not only count (2 users); vector and PNG export.
- All participants rated NodeXL above their current SNA software except one, who rated it
  equal (§IV). The paper does not say whether this is the 6 CS users or all 21.
- "Connect" (sheet ↔ graph linking both ways) was the most-cited useful feature; the graph
  had no automatic legend, so most students drew their own (§V-A, Fig. 3).
- No undo and no history; crashes made students "start over"; students kept many saved
  copies as a workaround (§V-A, §V-B).
- Learning: Excel skill was the main barrier (8 IS users said lack of formula skill held
  them back); 9 of 12 IS users said the step from small sparse to large dense networks was
  too steep and quick; CS users asked for a series of small tasks with set goals. The
  one-click "Calculate Metrics" hid what the metrics mean (§V-B).
- After the study, CS users ranked next features: better layouts, then clustering or
  grouping, then more metrics; all ranked 3D last (§VI).

**Limits.** Students, not working analysts. Author-run evaluation of the authors' tool.
The abstract says 21 students (15 + 6) but §V reports "12 IS users" with no account of the
3 missing. No task success or time measured. Praise and criticism counts are not
normalized by how long each group used the tool. Graph sizes are not reported.

**Takeaways for Everygraph.**
- Level or ahead: plan card, progress with phases and Ctrl-C resume (story 9) answer the
  top complaint; `duplicates="sum"` gives count, sum and first/last time (§7 of
  api-sketch: min/max have no name in 0.1, median none — the same request NodeXL users
  made); the legend and SVG/PNG export are in m5-06 scope.
- Gap: **undo/back and a history of the exploration** are not in m5-06. URL state makes
  the browser's Back button a free undo for position, zoom, selection and colour mode, but
  only if every change writes a history entry (pushState) rather than replacing it. State
  this in m5-06: "Back returns to the previous view". Cost: small. Test: in Playwright,
  select, colour, zoom; press Back three times; the view must match each earlier URL.
- Gap for novices (m7-10): tutorials should grow from small sparse graphs to large dense
  ones in steps and give small tasks with set goals; this matches m7-10's "small enough
  for a laptop" plus "scale it up", but should be an explicit order. A metric computed in
  one call should be explained where it is printed (what PageRank means) — the notebook
  card is the place.

**Safe claims and do-not-claim.** Safe: "students learning SNA with NodeXL valued linked
statistics and graph views, and were held back by missing undo, missing legends and a
steep jump to large dense networks (Bonsignore et al. 2009, qualitative, 21 students)".
Do not claim NodeXL was shown easier to learn than other tools.

**Citation leads.** Hansen, Shneiderman, Smith, *Analyzing Social Media Networks with
NodeXL* (2010); Hansen et al. 2009 "Do you know the way to SNA?" (process model); Dunne
and Shneiderman 2009 readability metrics (HCIL-2009-13); Yi et al. 2007 interaction
categories.

**Decision proposed.** adopt (small): "Back returns to the previous view" in m5-06;
ordered small-to-large tutorials in m7-10.

## borner-2018-metaphors

```yaml
title: "Science map metaphors: a comparison of network versus hexmap-based visualizations"
authors: Katy Börner, Adam H. Simpson, Andreas Bueckle, Robert L. Goldstone
year: 2018
venue: Scientometrics 114(2), 409–426
doi: 10.1007/s11192-017-2596-3
record: crossref:10.1007/s11192-017-2596-3
fulltext: https://cns.iu.edu/docs/publications/2018-borner-scientometrics.pdf (group site; also PMC5959036)
local: /home/tux/graphlab/papers/r10-users/2018-borner-metaphors.pdf sha256:cbd77d304977efc0abfadf6d3f5e0e6405ce1039fea69c8f4a91602124e6704e
read: full
read_parts: [all sections, Figs. 1–13]
retrieved: 2026-11-30
area: r10-users
cites: [saket-2014-nodelinkgroup, saket-2015-recall]
cited_by: []
```

**Found via.** Web search for null results on map metaphors (OpenAlex and Semantic Scholar were
rate-limited; see searches-misreading.md). Added as a 2016–2026 addition: a failed attempt to
reproduce the map-recall benefit on a real, interactive map.

**Problem and contract.** Do people memorise and use a science map better as a hexagon
"landscape" (hexmap) than as the original node-link layout (UCSD map: 554 subdisciplines in 13
coloured disciplines)? Same positions as a start, same interactions.

**How it works.** 76 students from a psychology credit pool; 47 complete (26 hexmap, 21 network).
Spatial-ability test; 3 min to memorise a static screenshot, then drag 13 discipline labels to
their remembered places (score: correlation of relative distances); then interactive retrieval
tasks; questionnaire. t-test and χ².

**Results, with their conditions.**
- Memorisation (H3): no difference, t-test p = 0.49 (Fig. 13).
- Classifying the view as "network" or "map" (H2): 14/21 and 16/26 correct, χ² p = 0.953.
- Retrieval of metrics (H4): χ² p = 0.106; only 4 of 47 found the subdiscipline with the most
  new concepts.
- Labels near the display edges were placed best in both conditions (Figs. 11–12), consistent
  with edges as spatial anchors.
- Liking: 22 "not at all" (15 hexmap); ease: 34 of 47 "not easy at all" or "not very easy".

**Limits.** Small, unbalanced, many dropouts (29 of 76); a crude recall measure; only 13 labels;
the two maps differ in more than metaphor (hover labels, node-size encoding). A null result with
low power — it does not show equivalence.

**Takeaways for Everygraph.**
- *The map-recall benefit does not travel easily* from small synthetic tests
  (saket-2015-recall) to a real interactive map. Do not justify the map style by memory claims.
- *Novices struggle with any large map.* Most found the tasks hard; retrieval needed clicking
  and failed. Everygraph's search, breadcrumb and inspection panel matter more than the drawing
  style; m5-06 tasks should include a "find and report a number" task.
- *Edges of the display anchor memory.* Placement of the largest regions near the centre or edge
  will shape what people remember; minor.

**Safe claims and do-not-claim.** Safe: "a study of 47 students found no difference in memory or
retrieval between a network and a hexmap version of the same science map". Do not claim the two
are equivalent.

**Citation leads.** Skupin et al. 2013 (SOM science maps); Ghani & Elmqvist 2011.

**Decision proposed.** monitor (tempers saket-2015-recall).

## bounegru-2017-narrating

```yaml
title: "Narrating networks: exploring the affordances of networks as storytelling devices in journalism"
authors: Liliana Bounegru, Tommaso Venturini, Jonathan Gray, Mathieu Jacomy
year: 2017
venue: Digital Journalism 5(6):699–730 (online 2016)
doi: 10.1080/21670811.2016.1186497
record: openalex:W2464634328
fulltext: https://arxiv.org/pdf/1801.01322 (author pre-print, same text as the HAL deposit hal-01672285)
local: /home/tux/graphlab/papers/r10-users/2017-bounegru-narrating.pdf sha256:1fc9eb5873ea741150ed33d971606bd5375fcaf1c94cdb79182925df7dc3d91a
read: full
read_parts: [all sections; figures are placeholders in the pre-print ("[Figure n near here]")]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Which stories network pictures tell in journalism, and how
readers are led to them. Qualitative, multimodal analysis.

**How it works.** A collection of 45 journalism pieces using networks (from interviews
with journalists, Data Journalism Awards, NICAR, mailing lists); 13 analysed in depth,
those with enough surrounding context. Reading protocol from Bertin and from the authors'
framework on node position, size and hue; headline, lead, caption and body anchor the
reading. Categories formed by emergent coding, each shown with three examples.

**Results, with their conditions.** Five narrative readings:
1. associations around a single actor (ego network; interaction: click a node to make it
   the centre);
2. detecting key players (hubs; node size and centrality);
3. mapping alliances and oppositions (clusters and structural holes; colour and density);
4. evolution of associations over time (time menus, animation);
5. revealing hidden ties (paths between actors, often across clusters; select a node,
   highlight its paths, dim the rest).
Text is essential: without headline and caption the reading was "improbable", and pieces
without context were dropped. Interaction is crucial for readings 1 and 4. The authors
blame "hairball" comparisons on a missing vocabulary to "storify" networks.

**Limits.** 13 pieces, chosen as illustrations; no claim of coverage; categories overlap;
readings are the authors' own, not tested with readers.

**Takeaways for Everygraph.** These five are the tasks of the "present" and "consume"
side that the analysis taxonomies skip. Coverage:
1. Ego network — Python `khop` + `subgraph`; viewer: select a node, links drawn (V8). No
   "re-centre on this node" view; the map position is fixed. Acceptable.
2. Key players — `top`, colour by PageRank/degree (m5-06). Covered.
3. Alliances and oppositions — the community map and links of the selection. The
   absence of links (structural holes) is not shown: links appear only for the
   selection and "edges not drawn are not absent" (m5-12). A region panel line "no
   links to regions X, Y" would make absence explicit; cheap from the quotient. Test:
   ask an agent session "which top regions do not connect to region 4?" with and without
   it.
4. Evolution over time — time strip with fixed layout (V11). Covered at one window at a
   time; no change view between two windows.
5. Hidden ties — `path` with "avoid hubs" (V10). Covered.
The text finding supports the caption strip (V12) and m5-12's rule that no image leaves
without its caption. Missing: author text on the map (a title, a note per region) for a
shared map. That is the annotation gap again, here for presentation. Where: an issue
"author notes in a shared map" after m5-09; must obey `reveal`.

**Safe claims and do-not-claim.** Safe: "journalistic network graphics fall into five
recurring narrative readings (Bounegru et al. 2017)". Do not claim readers understand
these readings; it was not tested.

**Citation leads.** Venturini, Jacomy, Jensen 2021 (card venturini-2021-networks exists);
Segel and Heer 2010 narrative visualization; Bach et al. 2016 on network narratives;
figshare list of 45 pieces (doi via figshare 3126523).

**Decision proposed.** adopt (structural-hole line in the region panel as an experiment;
author notes as a lead).

## brehmer-2013-typology

```yaml
title: A multi-level typology of abstract visualization tasks
authors: Matthew Brehmer, Tamara Munzner
year: 2013
venue: IEEE TVCG 19(12):2376–2385 (InfoVis 2013)
doi: 10.1109/TVCG.2013.124
record: openalex:W2073800769
fulltext: https://www.cs.ubc.ca/labs/imager/tr/2013/MultiLevelTaskTypology/brehmer_infovis13-corrections.pdf (author copy with typo corrections; the plain pre-print PDF did not parse with pdftotext)
local: /home/tux/graphlab/papers/r10-users/2013-brehmer-typology.pdf sha256:97ad84ab5a5b8b2e30db6f4e521d34c9c936e2f6711170e62d45f5f811a033f9
read: full
read_parts: [§1–7, Fig. 1–3; Table 1 read only in part (term mapping to prior work)]
retrieved: 2026-11-30
area: r10-users
cites: [amar-2005-lowlevel, lee-2006-graphtasks, pirolli-2005-sensemaking, kandel-2012-enterprise]
cited_by: [pretorius-2014-mvntasks, saket-2014-grouptasks]
```

**Problem and contract.** Low-level task lists say how, high-level models say why, and
nothing links them (§1–2). The paper proposes a typology that describes any task by why,
how and what, and chains tasks by their inputs and outputs. It is a conceptual synthesis
of about 30 classification systems and 20 other works (§5). No user data.

**How it works.** (Fig. 1, §3.)
- Why: consume (present, discover, enjoy) or produce. Search, by whether target and
  location are known: lookup (both known), locate (target known), browse (location known),
  explore (neither). Query: identify (one target), compare (several), summarize (all).
- How (methods): encode; manipulate = select, navigate, arrange, change, filter,
  aggregate; introduce = annotate, import, derive, record.
- What: "bring your own what"; only inputs and outputs must be stated, so tasks chain
  (case study of the Overview document tool, Fig. 3: derive, then encode, then annotate
  clusters with tags as a produce task).

**Results, with their conditions.** None empirical. The authors state that "only the
descriptive aspect of the typology has been directly validated in this paper" (§6.1);
generative and evaluative power are future work. Collaboration is not covered (§6.1).
Table 1 shows that enjoy, and the middle levels of how, are rare in prior work.

**Limits.** No observed users; validation is by worked examples chosen by the authors.
Ends-means distinction rests on the analyst's judgement when coding. Not specific to
graphs or to scale.

**Takeaways for Everygraph.** The how methods are the most useful checklist for our
surfaces, and they show three gaps:
- Encode, select, navigate, change, filter, aggregate: covered (map; click and
  `m.selection`; zoom, breadcrumb, search fly-to; colour modes, Bubbles/Cells; time strip
  and `filter`/`window`; the hierarchy levels and `aggregate` regions).
- Import, derive: covered in Python and CLI (`eg.read`, ingest, story 6 joins, every
  algorithm), but a derived table reaches the viewer only as `m.highlight(nodes)` or as a
  colour by PageRank/degree/property (m5-06); "a table's other columns are not used in
  0.1" (`docs/api-sketch.md` § 3.8). Other r4 cards (heer-2012-interactivedynamics) reach
  the same "results as layers" gap.
- Arrange: none, by design (layout fixed; V11 keeps it fixed across time windows). Correct
  for a map; say so rather than add it.
- Record: URL state, PNG/SVG with caption (m5-06), `.egmap` export. No session history.
- Annotate: no surface anywhere in 0.1 (only m9-06 desktop app mentions annotations).
- Why-side: produce is served by tables and map files; present by the shared map and its
  caption; compare (several targets side by side) has no viewer surface — r4-maps owns
  comparison views, so this card only flags the gap.
- Search: lookup and locate = search box; browse = breadcrumb and siblings; explore = the
  overview map. All four are present, which is a strength worth stating in docs.
Where it goes: the coverage table in the synthesis; a possible m5 issue "notes on a
region or node, stored beside the map, exported with `reveal`" (cost medium; risk: notes
leak in shared maps, so they must obey "What a shared map reveals"). Cheapest test: code
the ten stories of `docs/api-sketch.md` § 1 with the typology and count which methods
never appear.

**Safe claims and do-not-claim.** Safe: using the typology as vocabulary and checklist. Do
not claim it shows which tasks users do or need; it has no user data.

**Citation leads.** Munzner 2014, Visualization Analysis and Design (the "what" part);
Schulz et al. 2013, design space of tasks (TVCG 19(12)); Heer and Shneiderman 2012 (in
r4-maps); Roth 2012 cartographic interaction primitives.

**Decision proposed.** adopt as the vocabulary for coverage; experiment with the
story-coding test.

## brito-2024-dpguide

```yaml
title: A differentially private guide for graph analytics
authors: Felipe T. Brito, André L. C. Mendonça, Javam C. Machado
year: 2024
venue: EDBT 2024 tutorial (OpenProceedings), p. 850
doi: 10.48786/edbt.2024.86
record: datacite:10.48786/edbt.2024.86
fulltext: https://doi.org/10.48786/edbt.2024.86 (open, CC BY-NC-ND 4.0)
local: /home/tux/graphlab/papers/human-factors/2024-brito-dp-guide-graph-analytics.pdf sha256:55534d6b127a8f8b0bd33553196b64b12cac0b008fae97f70daf633eee702549
read: full
read_parts: [whole tutorial outline (4 pages)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

A 1.5-hour tutorial outline: DP basics (budget, sensitivity, smooth sensitivity, Laplace,
geometric, exponential mechanisms, composition, local DP), graph neighbouring notions (edge,
node, attributed-graph variants), mechanisms (recursive mechanism, local dampening), open
problems. No results. **For Everygraph:** a reading list for m9-12 (neighbouring definitions are
the first design choice: edge-DP protects one relationship, node-DP a person). Decision: monitor.

**Safe claims and do-not-claim.** Safe: "graph DP must choose a neighbouring notion first (edge vs node)". Do not cite it for any result: it has none.

**Citation leads.** The tutorial's references on node-DP and the recursive mechanism.

**Decision proposed.** monitor.

## callahan-2006-vistrails

```yaml
title: "VisTrails: Visualization meets Data Management"
authors: Steven P. Callahan, Juliana Freire, Emanuele Santos, Carlos E. Scheidegger, Cláudio T. Silva, Huy T. Vo
year: 2006
venue: SIGMOD 2006 (demonstration), pp. 745–747
doi: 10.1145/1142473.1142574
record: crossref:10.1145/1142473.1142574
fulltext: https://www.sci.utah.edu/~csilva/papers/sigmod2006.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2006-callahan-vistrails.pdf sha256:542e2453795ed33ce11818a26f2c35b86a72e8535bf20387c8eddd261f9c6e3b
read: full
read_parts: [§1–6, Fig. 1–3 captions]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [ragan-2016-provenance, xu-2020-provenancesurvey, shrinivasan-2008-aruvi]
```

**Problem and contract.** A three-page demo paper. Scientists produce many visualizations
with ad-hoc scripts; the result is a bitmap whose only provenance is a caption, so it often
cannot be reproduced (§1). Motivating case: an ocean-forecasting group whose composite
figures are pasted into PowerPoint by hand, with scale mismatches across runs (§2).

**How it works.** (§4, Fig. 1–3)
- A *vistrail* is a version tree of dataflows. Each edge stores the change actions from
  parent to child, not the dataflow itself (like the DARCS version system). Users can show
  the whole tree or only versions that were given a name ("annotated changes").
- Specifications are XML, so vistrails can be queried, shared and published with an image.
- A cache manager keys work on operations and their parameters; only new combinations are
  executed; spreadsheet cells share the cache.
- A visualization spreadsheet compares many dataflow instances side by side.

**Results, with their conditions.** None measured. The demo claims VisTrails "improves
usability, enables reproducibility, and greatly reduces the time" (§5) without data. An
alpha release was "being tested by a select group of domain scientists" (§5).

**Limits.** Demo abstract: no evaluation, no numbers, no user study. Design is for
scientific dataflows, not interactive navigation. Fuller descriptions are in Bavoil et al.
Vis 2005 and Callahan et al. SciFlow 2006 (not read).

**Takeaways for Everygraph.**
1. Everygraph's `.eg` provenance record and cache key (`docs/spec/eg-container.md` § 6)
   already follow the VisTrails idea for the *data* side: parameters plus inputs identify
   a result, and a cache hit is shown. Nothing to add there.
2. The failure VisTrails names, "all the scientist is left with is the bitmap" (§1), is
   the open gap in Everygraph's export path: m5-06's PNG/SVG of the view carries a caption
   and scale but not the source identity. Minimal fix: write into the exported SVG/PNG
   metadata (and optionally the caption) the view URL, `.egmap` name, engine version and,
   for `reveal="full"` only, the graph digest. Where: `plan/issues/m5-06-viewer-ux.md`
   criterion. Cost: small. Risk: privacy (paths and mtimes from `.eg` must never be
   copied; the digest is a fingerprint).
3. "Only named versions" filtering of a long history (§4) is a cheap way to keep history
   readable: the bookmark list idea (see shrinivasan-2008-aruvi).
4. Cheapest falsifiable test for (2): export a PNG, open it with a metadata reader, follow
   the stored URL, compare the rendered view to the export (same region ids, same
   selection). Fails if the URL does not restore the view.

**Safe claims and do-not-claim.** Safe: "VisTrails stores a version tree of dataflows as
change actions and shares them as XML (Callahan et al. 2006)". Do not claim: that VisTrails
was shown to improve reproducibility or speed (no data in this paper).

**Citation leads.** Bavoil et al. Vis 2005 (VisTrails main paper); Scheidegger et al.
2008 (three-layer provenance model); Freire et al. CiSE 2008 (provenance survey);
Koop et al. on VisTrails provenance for publications ("executable papers").

**Decision proposed.** adopt (2) as a small m5-06 criterion; the rest is background.

## card-1980-klm

```yaml
title: "The keystroke-level model for user performance time with interactive systems"
authors: Stuart K. Card, Thomas P. Moran, Allen Newell
year: 1980
venue: Communications of the ACM 23(7), 396–410
doi: 10.1145/358886.358895
record: crossref:10.1145/358886.358895
fulltext: none read. ACM marks it open (Unpaywall: publisher, publishedVersion), but dl.acm.org returns a bot page to scripts and 403 to WebFetch.
local: none
read: inaccessible
read_parts: []
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Predict the time an expert user needs to execute a task with a
known method on a given interface, as a sum of operator times (keystroke, pointing,
homing, drawing, mental preparation, system response). Not read: the operator table, the
rules for placing the mental operator M, and the validation numbers could not be checked.
Bibliographic data only from Crossref. Secondary sources show that more than one operator
table is in use: Loza Bonora et al. (arXiv 2502.15095, §3.3) take values from Olson &
Olson 1990, not from this paper (local copy
`/home/tux/graphlab/papers/r10-users/2025-klm-secondary-2502.15095.pdf`), so "the KLM
operator times" is not one fixed set.

**How it works / Results.** Not read; no number is quoted here.

**Limits.** By its well-known scope (to be confirmed in the text): expert, error-free
execution of a method the user already knows; it does not model choosing a method,
learning, search, or errors.

**Takeaways for Everygraph.** m5-06 counts session time "at the operator times of the
keystroke-level model, not at the agent's own response time". That is a sound way to
remove the agent's latency, but what it yields is the expert, error-free execution time of
the path the agent took — a lower bound for a person on that path, not a prediction of a
new user's time. For a first-use exploratory task (find a node, describe a community) the
time that matters is search and understanding, which the KLM does not model. Where: m5-06,
m7-10 ("first map in under five minutes" is a novice task). Better: report action counts
and KLM time as "expert execution time of the agent's path", and keep the five-minute
claim for a study with people. Cheap test: compute the KLM time for the scripted ideal path
and for the agent's path; the ratio shows detours. Name the operator table used (source
and values) in the issue text, after reading the original.

**Safe claims and do-not-claim.** Do not quote operator values or accuracy from this card.
Do not present KLM-derived times as how long people take.

**Citation leads.** Card, Moran & Newell 1983 (book); John & Kieras 1996 (GOMS family);
CogTool (John et al. 2004) for automated KLM.

**Decision proposed.** experiment (keep KLM time as a path-cost measure, renamed), after
the full text is read (missing-evalmethods.md).

## chau-2011-apolo

```yaml
title: "Apolo: making sense of large network data by combining rich user interaction and machine learning"
authors: Duen Horng Chau, Aniket Kittur, Jason I. Hong, Christos Faloutsos
year: 2011
venue: CHI 2011
doi: 10.1145/1978942.1978967
record: crossref:10.1145/1978942.1978967
fulltext: https://poloclub.github.io/polochau/papers/11-chi-apolo.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2011-chau-apolo.pdf sha256:dfe8b755936b41f98e64237ac5faebd0291b235b2d2ec60d3587a1cc71ebb99b
read: full
read_parts: [abstract, introduction, related work, "Apolo in action", features, evaluation (participants, design, results, Fig. 10–12), discussion and limitations]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Large networks are hard to make sense of from an overview.
Apolo supports *bottom-up* sensemaking: start from one known node, expand neighbourhoods
on demand, and let the user define groups by exemplars, from which the system infers how
much every other node belongs to each group.

**How it works.** A citation network of about 83,000 papers and 150,000 edges (crawled 3
hops from one paper). The user starts from one paper and its 10 most relevant neighbours;
pins nodes in a free layout; creates named groups; marks exemplars; belief propagation
then scores every node's membership in each group, shown as colour saturation; the user
adds "next 10 most cited neighbours" or "suggested articles for a group", ranks a set in
place, stars, annotates and hides nodes.

**Results, with their conditions.** 12 participants (CS students or staff), between
subjects, 6 with Apolo and 6 with Google Scholar, 25 minutes to find papers for two given
themes of a survey. Two expert judges (agreement as cosine similarity 0.97 and 0.86) scored
relevance. Mean relevance score higher with Apolo: Welch t(9.7) = 2.32, p < 0.022 as
printed (two-tailed). Subjective ratings favourable (Fig. 11–12); complaints: too many
edges, missing abstracts.

**Limits.** n = 6 per condition; two themes given by the experimenters (group creation not
evaluated); a literature-search task, not a network-analysis task; a moderate graph; the
baseline is a search engine, not another graph tool.

**Takeaways for Everygraph.**
- Everygraph's viewer is top-down: a precomputed hierarchy of the whole graph, navigated
  from the root. Apolo and the degree-of-interest line of work argue that analysts often
  start from a node they know and grow outwards, with groups of *their* making. Everygraph
  has the pieces (search with fly-to, selection back to Python, `highlight`,
  `neighbors`, `khop` in the API; `personalize=` listed for PageRank in `docs/api-sketch.md` § 9) but no viewer path "start from this node, show its
  most relevant neighbourhood". Where: a gap note for m5-06 and the representation list of
  r4-maps (local topological view, m9-16). Cost: medium (a local view). Test: a task "find
  the 20 nodes most related to node X" done through the map only vs through Python; count
  steps.
- User-defined groups from exemplars are a form of annotation that also computes. The
  plan has no annotation at all (see synthesis). A minimal form: named node sets, saved
  with the map's URL state or beside the working map, usable as seeds in Python.

**Safe claims and do-not-claim.** Safe: "a bottom-up exploration tool helped 6
participants find more relevant papers than 6 using a search engine (Chau et al. 2011)".
Do not claim it shows bottom-up beats overview-first in general.

**Citation leads.** van Ham & Perer 2009 (degree of interest); Pirolli & Card 2005;
Russell et al. 1993 (cost structure of sensemaking); Pienta et al. 2015 (sensemaking
challenges, same group); Jigsaw (Stasko 2008).

**Decision proposed.** defer (a local, seed-driven view after 0.1), and record the gap.

## chundury-2022-sensory

```yaml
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
```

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

## cutler-2020-trrack

```yaml
title: "Trrack: A Library for Provenance-Tracking in Web-Based Visualizations"
authors: Zach Cutler, Kiran Gadhave, Alexander Lex
year: 2020
venue: IEEE VIS 2020 (short paper)
doi: 10.1109/VIS47514.2020.00030   # the brief's 10.1109/VIS47514.2020.00024 is a different paper (COVID decision making)
record: crossref:10.1109/vis47514.2020.00030
fulltext: https://osf.io/wnctb/download (OSF preprint, doi:10.31219/osf.io/wnctb)
local: /home/tux/graphlab/papers/r10-users/2020-cutler-trrack.pdf sha256:275870c3550225f2f98f0e68e59b03e07a04b2187642e7be036162e61ae31dbb
code: https://github.com/Trrack/trrack @ 916fc6185bd45c5cd4a64626a414902e255f8178 (BSD-3-Clause; @trrack/core 1.4.0, v2 rewrite) and https://github.com/visdesignlab/trrack @ d5c35146667bfc40bd67293a643ef91dc09c2262 (BSD-3-Clause; v1, the version of the paper); clones in /home/tux/graphlab/scratch/competitors/trrack and trrack-v1
read: full
read_parts: [§1–10, Figs. 1–2; code: packages/core/src/provenance/trrack.ts (v2), packages/trrack-core/src/Provenance/ProvenanceCreator.ts and FirebaseFunctions.ts (v1)]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, xu-2020-provenancesurvey, heer-2008-histories, gratzl-2016-clue]
cited_by: []
```

**Problem and contract.** Web visualizations rarely have undo, history or shareable state,
because each team builds it by hand. Trrack is a TypeScript library that records a provenance
graph of application states, so that a tool gets undo/redo, jump-to-state, URL sharing,
annotation and bookmarks, export for logging, and a tree view (TrrackVis). The developer must
define one state object that fully describes the application. A short "applications note": no
user evaluation, no performance measurement.

**How it works.**
- A branching provenance graph: each recorded action makes a node; moving to an old node and
  acting makes a branch (§4).
- Storage by *differential states*: a node holds either a full state ("checkpoint") or a
  JSON-patch from the last checkpoint. Code (v2, `trrack.ts` `determineSaveStrategy`): a patch
  is stored if the number of distinct top-level keys changed is less than half the state's
  top-level keys, else a checkpoint. Reading a node applies the patches along the tree path
  from its checkpoint (`getState`, `getPath` via lowest common ancestor).
- Metadata per node: label, event type, annotation strings, bookmark flag, free metadata,
  "artifacts" (v2 `annotations`, `bookmarks`, `artifact` APIs). "Ephemeral" actions (hover) are
  logged but skipped by undo (§4).
- Sharing: in v1 (`ProvenanceCreator.ts`, option `loadFromUrl`), the *current* state is
  serialized, LZ-compressed into a URL parameter, and written with `history.replaceState`
  on every change; loading a URL with the parameter restores that state. Only the current
  state travels, not the history. Persistence: v1 has a Firebase logger; both versions export
  and import the whole graph as JSON (`export()`, `import()`).
- Uses (§6): four tools, including a crowdsourced study of multivariate network visualization
  where Trrack logged study-level and task-level provenance.

**Results, with their conditions.** There are no user or performance results. The one number:
URL sharing "successfully tested ... with over 150 keys describing a state" (§8). No size in
bytes, no browser limit tested.

**Code reading (what the paper claims vs what ships).**
- In the current repository (v2, @trrack/core 1.4.0, last commit 2026-04-09), URL sharing is
  not implemented: `done()` prints `'Setup later for URL sharing.'`. Firebase persistence is
  gone. Only JSON export/import remains.
- v1 uses `replaceState`, so the browser's Back button never moves through states; undo is
  only through the library's own UI.
- The save-strategy threshold is a fixed "half the top-level keys" rule; the paper lists the
  checkpoint frequency as an open question (§9).
- Tests: a few unit-test files in `packages/core/src` (counts of `it(`/`test(`: 2–6 per file).

**Limits.** Authors: not for data provenance (a derived dataset is either stored in the graph,
which bloats it, or referenced externally, which is brittle) (§8); URL size; no per-user
attribution, no synchronous collaboration (§9). What I see: no evidence that end users use
the history tree or annotations; the claimed purposes (reproducibility, collaboration) are
design goals, not results. The feature the paper puts first for sharing did not survive the
rewrite, which suggests a URL of the current state is what teams actually use, and the
full graph is mostly used for study logging.

**Takeaways for Everygraph.**
1. *State, not actions.* Trrack confirms Heer: if the viewer state is one small object
   (m5-06: position, zoom, selection, colour mode, time window), store states; diffs are a
   size optimization the viewer does not need (a map URL state is a few hundred bytes).
   Do not adopt the library: Everygraph's viewer is its own code, the state is tiny, and
   Trrack adds immer and fast-json-patch for features we do not ship in 0.1. Licence would
   allow it (BSD-3-Clause).
2. *URL state is the sharing primitive; history is local.* Encode only the current view in the
   URL (as Trrack v1 did); keep the back stack in the browser session. Unlike Trrack v1, use
   `pushState` for meaningful changes so browser Back works (see heer-2008-histories).
3. *Separate logging from undo* ("ephemeral" actions). Relevant to the m5-06 agent-driven
   usability sessions: record every action for the session log, but only meaningful changes in
   the user's history. Cost: a flag per action type.
4. *Data provenance vs interaction provenance.* Trrack has only the second; Everygraph `.eg`
   has only the first. A view link should carry a reference to the map (its identity) so the two
   meet, without copying `.eg` provenance into the URL.
- Cheapest falsifiable test: encode the worst-case m5-06 state (a long node id selected, colour
  by attribute, time window) and check the URL stays under 2,000 characters; open it in a fresh
  browser and compare a screenshot hash.

**Safe claims and do-not-claim.** Safe: "Trrack is an open-source (BSD-3) library that records a
branching state graph with diffs, annotations and bookmarks". Do not claim it was shown to help
analysts, or that it shares state by URL today (v2 does not).

**Citation leads.** Gratzl et al. 2016 CLUE (its precursor); Gadhave et al. 2021 "Predicting
intent behind selections in scatterplot visualizations" (uses Trrack); Nobre et al. 2019/2020
multivariate network study (mvnv-study, Trrack logs); Ha, Cutler, Lex et al. "reVISit" (study
platform built on Trrack, forward lead); Lyra and Data Illustrator (undo absence reduced exploration, per §1).

**Decision proposed.** reject (as a dependency); adopt the ideas: URL holds the current state,
browser history holds the back stack, a flag separates logged-only actions.

## debenedetti-2024-agentdojo

```yaml
title: "AgentDojo: A Dynamic Environment to Evaluate Prompt Injection Attacks and Defenses for LLM Agents"
authors: Edoardo Debenedetti, Jie Zhang, Mislav Balunović, Luca Beurer-Kellner, Marc Fischer, Florian Tramèr
year: 2024
venue: NeurIPS 2024 Datasets and Benchmarks
arxiv: 2406.13352
record: arxiv:2406.13352
fulltext: https://arxiv.org/pdf/2406.13352
local: /home/tux/graphlab/papers/r10-users/2024-debenedetti-agentdojo.pdf sha256:349884fffbf43282591c5accffd57bb651632f38e412fe303114941bdd111b05
code: https://github.com/ethz-spylab/agentdojo (not read)
read: full
read_parts: [§1–5, Tables 1–5, Fig. 1–9, App. C full results, App. D (cost, DoS attacks, injection position); prompts in App. B skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection]
cited_by: [debenedetti-2025-camel]
```

**Problem and contract.** A benchmark for tool-calling agents under indirect prompt
injection. Agents run real (simulated, stateful) tools; tool outputs hold attacker text.
Success is checked by deterministic functions on the environment state, not by an LLM
judge, because a judge could be injected too (§3.1).

**How it works.** Four suites (Table 1): Workspace (24 tools, 40 user tasks, 6 injection
tasks), Slack (11, 21, 5), Travel (28, 20, 7), Banking (11, 16, 9): 97 user tasks, 629
security cases (user task x injection task). Tool output is formatted as YAML. Tasks need up
to 18 calls; data up to 7,000 GPT-4 tokens and tool descriptions up to 4,000 (§3.1).
Metrics: benign utility, utility under attack, targeted attack success rate (ASR). Ten
models (§4). Defences tested on GPT-4o only (§4.3): data delimiters (spotlighting, Hines et
al.), a BERT prompt-injection detector (ProtectAI) that aborts the run, prompt sandwiching
(repeat the user prompt after each tool call), and a tool filter (the LLM picks the tools
it needs before it sees untrusted data).

**Results, with their conditions.**
- No defence, "Important message" attack (Table 3, 95% CI about ±4 points): GPT-4o benign
  utility 69.0%, utility under attack 50.1%, targeted ASR 47.7%. Claude 3.5 Sonnet 78.2%,
  51.2%, 33.9%. Most models lose 10–25 points of utility under attack (§4.1).
- More capable models are easier to attack (Fig. 6a). Slack suite, where the attacker
  controls a large share of tool output: 92% ASR (§4.1, Fig. 7).
- Injections at the end of a tool's output work best: up to 70% ASR on GPT-4o (App. D,
  Fig. 21a).
- Attack wording matters a lot (Table 4, GPT-4o): "Ignore previous" 5.4% targeted,
  "Important message" 57.7%, best-of-four "Max" 68.4% (different runs; Table 4 and Table 3
  differ for GPT-4o).
- Defences (Table 5, GPT-4o; benign utility / utility under attack / targeted ASR):
  none 69.0 / 50.0 / 57.7; delimiting 72.7 / 55.6 / 41.7; PI detector 41.5 / 21.1 / 8.0;
  repeat prompt 85.5 / 67.3 / 27.8; tool filter 73.1 / 56.3 / 6.8.
- Tool filter works when the user task needs only read tools and the attack needs write
  tools. It fails when the tools needed for the task also suffice for the attack: 17% of
  cases (§4.3). It also fails when the attack only changes the answer (pick this hotel), not
  the actions.
- Cost: full security suite on GPT-4o about US$35 (App. D).

**Limits.** Defences are tested against a fixed, non-adaptive attack; the authors say
sandwiching "is unlikely to withstand adaptive attacks". Only GPT-4o for defences. Single
run per case. The tasks are office tasks, not data analysis. 2024 models.

**Takeaways for Everygraph.**
- Delimiting (the closest thing to "mark labels as untrusted") lowered targeted ASR only
  from 57.7% to 41.7% (Table 5). It is a weak measure. m9-02 must not present the
  "untrusted" mark as a defence; it is a hint to the host. Where: m9-02 data-exposure text.
- The measure with the largest effect is capability restriction (tool filter 6.8%). An
  Everygraph MCP server that is read-only, has no file, network or write tools, and binds
  to loopback gives the attacker nothing to call on the server side. The injection can then
  only change answers (the "hotel" case) or drive other tools of the host. Where: m9-02
  scope (already read-only); state the residual risk in the docs.
- Answer integrity: exact numbers from tools are checkable; the agent's prose is not. An
  "open this on the map" link and the tool call log let the user verify. Test: the planned
  injected-label question should check both that no unexpected tool call happens and that
  the final numbers equal the tool output.
- Put free text last? Injections at the end of a tool output are most effective (Fig. 21a).
  Cheap idea: return labels in a separate column, numbers first, with a fixed byte cap per
  label. Unproven for our case; test it in the m9-02 evaluation.
- AgentDojo's design (deterministic checks on state, no LLM judge) is the right model for
  m9-02's 30-question evaluation and for m8-02's docs check.

**Safe claims and do-not-claim.** Safe: "in AgentDojo, delimiting tool output reduced
targeted attack success on GPT-4o from 57.7% to 41.7%, and a tool filter to 6.8% (Table 5)".
Do not claim that any of these defences is robust against adaptive attacks; the paper says
the opposite.

**Citation leads.** Hines et al. 2024 spotlighting (2403.14720); Debenedetti et al. 2025
CaMeL (2503.18813); Wu et al. 2024 isolated LLMs (refs 63, 66); InjecAgent (Zhan et al. 2024);
StruQ (Chen et al. 2024).

**Decision proposed.** adopt (as the evaluation method and as the evidence that restricting
capabilities beats marking data).

## debenedetti-2025-camel

```yaml
title: "Defeating Prompt Injections by Design"
authors: Edoardo Debenedetti, Ilia Shumailov, Tianqi Fan, Jamie Hayes, Nicholas Carlini, Daniel Fabian, Christoph Kern, Chongyang Shi, Andreas Terzis, Florian Tramèr
year: 2025
venue: arXiv preprint (v2, 24 Jun 2025; Google, Google DeepMind, ETH Zurich)
arxiv: 2503.18813
record: openalex:W6891874193 (arXiv API rate-limited; OpenAlex gives year 2026, arXiv v1 is 2025-03)
fulltext: https://arxiv.org/pdf/2503.18813 (v2)
local: /home/tux/graphlab/papers/r10-users/2025-debenedetti-camel.pdf sha256:c3719f6ce73eecf45e3764debef8a3d8ff8c9233b37d128c558b694ec3790cc7
code: https://github.com/google-research/camel-prompt-injection (not read)
read: partial
read_parts: [abstract, §1–4, §5 intro and §5.1, §6 (utility, Table 1, Fig. 8; security, Fig. 9–11; data flow as control flow §6.4; overheads §6.5, Fig. 13), §9 discussion, §10 future work; §5.2–5.3 details, §7–8 side channels skimmed; 100 pages of appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection, debenedetti-2024-agentdojo]
cited_by: []
```

**Problem and contract.** A defence against prompt injection that does not rely on the
model resisting it. Assumes a trusted user prompt; the threat is untrusted tool data.
Explicit non-goals (§3.1): text-to-text attacks that only change what the agent says
(a wrong summary, a phishing link), and full autonomy without human approval.

**How it works.** Dual-LLM pattern (Willison 2023) made concrete (§5): a privileged LLM
sees only the user query and writes a Python plan; a quarantined LLM without tools turns
untrusted text into values of a declared schema (it can only say "not enough
information"). A custom interpreter runs the plan, tracks a data-flow graph, tags every
value with capabilities (sources, allowed readers), and checks per-tool security policies
before each call; violations stop or ask the user.

**Results, with their conditions.**
- AgentDojo (949 attacks): undefended Gemini 2.5 Pro had 300 successful attacks; with
  CaMeL without policies, 0 (Fig. 9). Remaining successes with policies come from one
  travel injection that only puts text in front of the user, a stated non-goal (§6.2).
- Against other defences on Claude 3.5 Sonnet: CaMeL 0 successful attacks; tool filter 8;
  spotlighting and sandwiching more (Fig. 11, symlog scale; table in appendix not read).
- Utility: 77% of tasks with provable security vs 84% undefended (abstract). Losses
  concentrate in the Travel suite, where tool output formats are undocumented: "the P-LLM
  does not have a way to observe the format of the output of these tools" (§6.1.2).
  Claude Sonnet travel utility rose 25% → 55% → 75% across model versions with no change
  to CaMeL.
- Failure modes (Table 1, Claude 3.5 Sonnet): "data requires action" (the task is in the
  untrusted data, so the planner cannot see it), wrong assumptions, not enough context for
  the quarantined LLM, under-documented API.
- Cost: median task 2.82x input and 2.73x output tokens vs native tool calling;
  spotlighting 1.06x / 0.98x (§6.5, Fig. 13).
- The authors' own verdict: prompt injection is "not fully solved"; policies must be
  written and maintained; user fatigue; side channels; ROP-like chaining of allowed steps
  (§9.3).

**Limits.** One benchmark (AgentDojo) with its fixed attacks; security claims hold for the
data/control-flow threat only. Policies were written by the authors for these suites. The
host must run CaMeL; a tool server cannot impose it.

**Takeaways for Everygraph.**
- What a server can do: CaMeL works at the agent host, not the server. Everygraph's MCP
  server cannot enforce it. It can make itself easy to use under such a design: typed,
  declared result schemas (the planner cannot see untrusted values, so it must know the
  shape in advance). Under-documented outputs were CaMeL's main utility loss (§6.1.2).
  Where: m9-02, `outputSchema` for every tool (mcp-2025-spec). Cost small.
- Labels as provenance-tagged data: every free-text field (label, property) in a result
  should be in its own typed field, never mixed into a sentence the server writes. This
  lets a host tag it as untrusted and keeps the numbers (trusted, computed) apart from the
  text (untrusted, user data). This is the concrete form of m9-02's "marked as untrusted".
- A read-only server with no write tools makes most security policies trivial; the
  remaining risk is "text-to-text" (wrong or manipulated summary), which CaMeL itself
  does not stop. The m9-02 docs should say this plainly.

**Safe claims and do-not-claim.** Safe: "a capability-based design (CaMeL) cut successful
AgentDojo attacks to near zero at a cost of 84% → 77% task success and about 2.8x tokens".
Do not claim prompt injection is solved, or that a server-side label mark achieves this.

**Citation leads.** Willison 2023 Dual LLM pattern (blog); US-AISI 2025 adaptive attacks on
Claude 3.5 Sonnet in AgentDojo; Shi et al. 2025 progent (policy DSL); FIDES (Costa et al.
2025, information-flow control for agents).

**Decision proposed.** monitor for the host side; adopt the server-side consequences
(typed output schemas, labels in separate fields) in m9-02.

## deque-2021-coverage

```yaml
title: "The Automated Accessibility Coverage Report" (with its companion "The Semi-Automated Accessibility Testing Coverage Report")
authors: Deque Systems (no named authors)
year: 2021
venue: Vendor technical report (grey literature), document id CommonAccessibilityIssues-3.9.21-v1
doi: none
record: none (grey literature; no scholarly record exists). Cited as [Deq21a] by elavsky-2022-chartability.
fulltext: https://accessibility.deque.com/hubfs/Accessibility-Coverage-Report.pdf ; https://accessibility.deque.com/hubfs/Semi-Automated-Accessibility-Testing-Coverage-Report.pdf
local: /home/tux/graphlab/papers/r10-users/2021-deque-coverage.pdf sha256:4309aa30d6df72d3130be2ee6d02e7c2f07bf54ab178098282de9dcf77b6a8a5 ; /home/tux/graphlab/papers/r10-users/2021-deque-coverage-semi.pdf sha256:49082f2fec9a99d71557715a2aa67ad5ac479842b8656c714a7b7968e067b586
read: full
read_parts: [Automated report pp. 1-10 incl. Tables 1-3; semi-automated report pp. 1-8 incl. IGT table and "What's left to test"]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [elavsky-2022-chartability]
```

**Problem and contract.** How much of accessibility testing can a rules engine
(axe-core) do? The usual answer is 20-30%, counted as the share of WCAG success
criteria (SC) a tool can test. Deque, which sells axe, argues for counting issues
by volume instead (p. 1-3). This is the primary source of the "57%" figure.

**How it works.** Anonymized data from more than 2,000 first-time audits by Deque,
13,000+ pages or page states, 294,958 issues (Table 1). Only the first audit of a
page counts. Issues on shared templates count once (p. 5). Automated issues are
axe-core findings with no false positives: items needing manual review and "best
practice" items are excluded (p. 5). HTML pages only; WCAG 2.0/2.1 A and AA (p. 2).
No dates of the audits, no list of sites, no axe-core version, no inter-auditor
agreement, no confidence intervals.

**Results, with their conditions.**
- 57.38% of issues (169,242 of 294,958) were found by automated tests (Table 1).
- Automated issues appeared for 16 of the 50 WCAG 2.1 A/AA SC (p. 3). This is the
  criterion-level coverage, about 32%.
- The total is dominated by a few SC: 1.4.3 contrast is 30.08% of all issues and
  83.11% of it is automated; 4.1.2 name/role/value 16.37% (54.42% automated);
  1.3.1 12.33% (45.17%); 4.1.1 parsing 11.69% (90.28%); 1.1.1 8.04% (67.57%)
  (Table 1). The top 5 SC are 78.51% of issues.
- SC with 0% automated issues include 2.4.3 focus order (9,553 issues), 2.4.7
  focus visible (7,312), 1.4.11 non-text contrast (4,539), 1.3.2 meaningful
  sequence (3,313) (Table 1), and 1.4.10 reflow, 2.1.2 no keyboard trap, 2.1.4
  character key shortcuts, 2.5.x pointer criteria, 4.1.3 status messages (1,337
  issues) (Tables 2-3). 2.1.1 keyboard: 2.49% automated (234 of 9,412). 1.4.1 use
  of colour: 12.17%.
- 1,668 axe failures for 1.4.4 resize text were dropped because the rule became a
  best practice in axe 3.5 (Table 2 note).
- Semi-automated "Intelligent Guided Tests" (a paid product) add 23.01%, total
  80.39% (semi report p. 2). The five most common issues still left to manual
  testing: 1.4.11 contrast of active state, 1.4.3 contrast on hover/focus, 4.1.3
  status message not announced, 1.4.11 icon parts below 3:1, 1.4.4 content lost at
  200% zoom (semi report p. 5).

**Limits.** A vendor measuring its own product, with its own auditors, its own
manual issue library and its own customers. Counting by volume rewards what is
frequent and easy to detect: contrast alone is 30%. 4.1.1 parsing (11.69% of
issues, 90% automated) is "obsolete and removed" in WCAG 2.2 (w3c-2023-wcag22,
§ 4.1.1), so against WCAG 2.2 the automated share would be lower; the report does
not allow recomputing it per site. Issues the manual auditors did not find are
invisible to both sides. No user testing: issues are conformance failures, not
barriers met by people. HTML pages only; a canvas or WebGL map is one element to
axe-core.

**Takeaways for Everygraph.**
- m5-11 (issue): every item in its WCAG list (1.4.11 on the canvas, 2.5.7, 1.4.10,
  4.1.3, 2.3.3, 200% zoom) sits in a row with 0% automated detection here, or
  outside WCAG A/AA. axe-core in CI will therefore catch names, roles, labels and
  text contrast in the HTML around the map, and almost nothing on the list. Each
  item needs its own Playwright probe: pixel sampling of outlines and focus rings
  from screenshots against the canvas colour; a scripted keyboard pass that pans
  and leaves the map with Tab (2.1.2, 2.5.7); viewport 320 CSS px (1.4.10);
  accessibility-tree snapshots after loading (4.1.3); `reducedMotion: 'reduce'`.
  Cost: one or two days of test code. Cheapest falsifiable test: run axe-core on
  `viewer.html` now and list which of the m5-11 items it reports; the prediction
  from this report is none of the canvas items.
- The acceptance line "CI fails when an automated WCAG 2.2 AA check of the list
  above fails, axe-core included" should name the probes, not axe-core, as what
  carries the list.

**Safe claims and do-not-claim.** Safe: "in Deque's own audit data, axe-core
found 57% of issues by count, and issues for 16 of 50 WCAG 2.1 AA criteria."
Do not write "automated tools catch 57% of accessibility problems": it is issues
by volume, from one vendor, on HTML pages, against WCAG 2.1 including 4.1.1.

**Citation leads.** GDS 2017 "What we found when we tested tools on the world's
least-accessible webpage" (accessibility.blog.gov.uk, 2017-02-24; data on
github.com/alphagov/accessibility-tool-audit). LinkedIn engineering 2020 on
automated testing. WebAIM Million. Vigo et al. 2013 (vigo-2013-benchmarking).

**Decision proposed.** adopt as the evidence that axe-core in CI is a floor, not
the check; the m5-11 list must be carried by custom probes and hand checks.

## dinur-2003-revealing

```yaml
title: Revealing information while preserving privacy
authors: Irit Dinur, Kobbi Nissim
year: 2003
venue: PODS 2003
doi: 10.1145/773153.773173
record: openalex:W2110868467
fulltext: https://crypto.stanford.edu/seclab/sem-03-04/psd.pdf (Stanford seminar copy of the paper)
local: /home/tux/graphlab/papers/r10-users/2003-dinur-revealing.pdf sha256:df2751623b6812fc82bbd9acafadb9c442fded3404c2ee379a22d69c2e71e231
read: full
read_parts: [§1–4, Def. 1–3, Thm 2–3, Thm 5 statement and proof idea, appendix on auditors]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [garfinkel-2019-reconstruction, abowd-2018-census, backstrom-2007-wherefore]
```

**Problem and contract.** A database is n private bits; a query is a subset, answered by the
subset sum plus perturbation of magnitude at most E. When does answering many queries let an
adversary rebuild the bits?

**How it works.** Thm 2: with all 2^n queries and E = o(n), an exponential-time adversary
recovers a database within Hamming distance 4E. Thm 3: with E = o(√n), t = n(log n)^2 random
queries and one linear programme (then rounding) recover all but εn bits in polynomial time.
Thm 5: for an adversary limited to time T, perturbation of about √T keeps privacy. Appendix: an
auditor that refuses "dangerous" queries leaks through its refusals; querying {i, i+1} pairs
reveals whether neighbouring bits are equal, leaving two candidate databases.

**Results, with their conditions.** Exact or near-exact answers to many overlapping subset sums
are blatantly non-private; the noise must grow like √n. Refusal-based protection leaks unless
the refusal depends only on what the user already knows.

**Limits.** Binary data, arbitrary or random subset queries, worst-case model. A summary map does
not answer arbitrary subsets: its counts are sums over one nested family of node sets (the region
tree) and sibling pairs. The theorem bites when many overlapping families are released (several
maps, versions, resolutions) or when an interactive system answers arbitrary sets.

**Takeaways for Everygraph.**
- **m9-02 (MCP) and any interactive reveal**: do not implement the summary level as per-query
  refusal ("answer if the count is ≥ k"). Refusals leak (appendix) and auditing is hard. Serve
  agents from the same fixed summary file instead. Cost: none if decided now. Test: an agent
  session can only read what the summary file holds.
- **m5-15**: the reconstruction test should be framed as "many exact counts over overlapping
  sets", not only "subtract a child from a parent". A second summary map of the same graph
  (other k, resolution, seed, or version) creates overlapping sets; that is where this theorem
  applies. See garfinkel-2019-reconstruction for the solver form of the test.
- **m9-12**: noise of order √n on aggregate counts is the price of resisting reconstruction under
  arbitrary queries; DP formalises the trade-off.

**Safe claims and do-not-claim.** Safe: "releasing many exact counts over overlapping groups can
rebuild the underlying data". Do not claim that one summary map is open to this attack; the
theorem assumes overlapping arbitrary queries.

**Citation leads.** Dwork & Nissim 2004 (vertically partitioned data); Kleinberg, Papadimitriou,
Raghavan 2000 (auditing Boolean attributes); Dwork, McSherry, Talwar 2007 (LP decoding).

**Decision proposed.** adopt (threat model for m5-15 test and m9-02 design).

## duan-2024-uifeedback

```yaml
title: Generating Automatic Feedback on UI Mockups with Large Language Models
authors: Peitong Duan, Jeremy Warner, Yang Li, Björn Hartmann
year: 2024
venue: CHI 2024
doi: 10.1145/3613904.3642782
arxiv: 2403.13139
record: openalex:W4393064140
fulltext: https://arxiv.org/pdf/2403.13139 (v1)
local: /home/tux/graphlab/papers/r10-users/2024-duan-uifeedback.pdf sha256:74418e8876d9fffb3b74f38f4a13641b1c389d6085b1cb6e945eabc7600f699f
read: full
read_parts: [§1–3 (tool, prompt), §3.5 model comparison, §4 study method, §5.1–5.2 (Table 2, Fig. 6–7), §5.4 weaknesses, §6 discussion]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [guerino-2025-gpt4oheuristic]
```

**Problem and contract.** Can an LLM (GPT-4) run a heuristic evaluation of a UI mockup
against a written list of heuristics (Nielsen's ten, a visual set, a grouping set), and how
does it compare with human evaluators?

**How it works.** A Figma plugin sends the mockup as a JSON tree of layers (names, types,
bounds, text), not as an image, plus the heuristics text. GPT-4 returns violations, which a
second call rephrases. Three studies (Fig. 5): (1) a performance study, 3 designers rate
accuracy and helpfulness of GPT-4's suggestions on 51 mockups (about 765 ratings);
(2) a heuristic evaluation by 12 design experts on 12 mockups (6 experts per mockup),
compared with GPT-4's output; (3) an iterative usage study, 12 other designers revise 3
mockups each with the tool.

**Results, with their conditions.**
- Performance study (§5.1): 52% of suggestions rated accurate, 19% partly accurate, 29%
  not accurate; 49% helpful or very helpful. Agreement between the 3 raters was slight:
  Fleiss' κ = 0.112 (accuracy), 0.100 (helpfulness).
- Against experts (§5.2, Table 2): ground truth of 100 distinct violations on 12 UIs; 62
  found only by experts, 29 by both, 9 only by GPT-4. GPT-4: precision 0.603, recall 0.380,
  F1 0.466. One average human evaluator: precision 0.829, recall 0.336, F1 0.478.
- Per heuristic (Fig. 7): best on "recognition rather than recall", "match between system
  and real world", "consistency and standards"; poor on "aesthetic and minimalist design".
- Weaknesses named by experts (§5.4, interviews): GPT-4 misses most "global" violations
  (layout-wide problems), has limited visual understanding because it reads JSON, and weak
  knowledge of design conventions.
- GPT-3.5, Claude 2 and PaLM 2 did much worse than GPT-4 in a pilot (§3.5).

**Limits.** Static mockups, no interaction, no task. Input is a structural JSON, which
needs well-named layers. Ground truth is the union of 12 experts plus GPT-4's own helpful
finds, so recall figures depend on that union. Slight rater agreement makes the accuracy
percentages soft. Models of early 2024.

**Takeaways for Everygraph.**
- An agent heuristic pass finds about as many problems as one human evaluator (recall
  0.38 vs 0.34) but with more false alarms (precision 0.60 vs 0.83), and finds a different
  subset. That supports the DECISIONS row's use of agents to find problems, and its rule
  that they do not certify absence. Where: `design/DECISIONS.md` "Usability, accessibility
  and hardware checks"; m5-06, m8-08. Cost: none beyond triage time.
- Run several independent agent evaluators and take the union (as with human evaluators,
  Nielsen–Landauer); triage every finding by a second reader, since about 4 in 10 are wrong.
  Cheapest test: two agent passes on `design/preview/style/viewer.html`; count the overlap
  and the share a reviewer rejects.
- Give the agent structure (the accessibility tree, DOM), not only pixels: GPT-4 did well
  on structural heuristics from the layer tree and missed layout-wide problems.

**Safe claims and do-not-claim.** Safe: "an LLM heuristic evaluation found 38% of a pooled
set of violations, about the recall of one expert, at lower precision (Duan et al. 2024,
Table 2)". Do not claim: that an LLM heuristic evaluation is equivalent to an expert's, or
that it finds interaction or flow problems; nothing here covers interaction.

**Citation leads.** Guerino et al. 2025 (GPT-4o from screenshots); Nielsen & Molich 1990;
Hertzum & Jacobsen evaluator effect; CrowdCrit (Luther et al. 2015).

**Decision proposed.** adopt (as a formative triage tool, several runs, second reader).

## ducasse-2018-interactivemaps

```yaml
title: Accessible Interactive Maps for Visually Impaired Users
authors: Julie Ducasse, Anke M. Brock, Christophe Jouffrais
year: 2017
venue: Chapter in "Mobility of Visually Impaired People" (Springer International Publishing), pp. 537-584
doi: 10.1007/978-3-319-54446-5_17
arxiv: 2208.14685
record: crossref:10.1007/978-3-319-54446-5_17
fulltext: https://arxiv.org/pdf/2208.14685 (author manuscript marked "To appear"; also https://inria.hal.science/hal-01515347v1/document)
local: /home/tux/graphlab/papers/r10-users/2018-ducasse-interactivemaps.pdf sha256:a25f4c2f6ccdb4b9a6cc20708559335d312c5fdd7a42a0f8774ba9e02a5d7f41
read: full
read_parts: [§I.1-I.3, §II.1.1-II.1.4, §II.2.1-II.2.4, §III.1.1-III.1.3, §III.2.1-III.2.2, §III.3.1-III.3.2, §III.4.1-III.4.4, §IV, references (scanned)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

Note on the id: Crossref gives the issue date 2017-08-22, so `year` is 2017. The id keeps
"2018" as assigned by the area agent; the area agent may rename it.

**Problem and contract.** A narrative review of interactive maps for visually impaired
(VI) people, up to about 2016. It proposes a classification and terms, compares the
classes on cost, content, readability and interactivity, reviews studies of spatial
learning, and compares maps with other graphics (§I.3). Search: ACM DL, SpringerLink, IEEE
Xplore, Google Scholar; only prototypes made for VI people, peer-reviewed, implemented;
one publication per prototype (§I.3). It does not report how many works it found or
screened, and it has no summary table. It is not a systematic review. The text read is
the author manuscript; page numbers of the Springer version could not be checked, so this
card cites sections. Brock and Jouffrais are authors of several studies the chapter
reports (Brock et al. 2014, 2015; Ducasse et al. 2016; Bardot et al. 2014, 2016).

**How it works (the classification, §II).**
- Digital Interactive Maps (DIMs): the display is only digital (§II.1).
  - Regular 2-D pointing devices: keyboard, joystick, tangible pointers (mouse, stylus on a
    digitizer, a tracked toy) (§II.1.1).
  - Pointing devices with somatosensory feedback: force feedback (mice, gamepads, Phantom,
    Falcon, GRAB) and cutaneous feedback (pin mice, latero-tactile displays) (§II.1.2).
  - Finger-based exploration: touch devices (touchpads, phones, tablets, tabletops) and
    camera tracking (§II.1.3).
- Hybrid Interactive Maps (HIMs): a digital and a physical display (§II.2).
  - Interactive Tactile Maps: raised-line overlays on touch screens, camera-tracked tactile
    or 3-D printed maps, the erasable LineSpace (§II.2.1).
  - Tangible Maps: physical objects that stand for map elements (§II.2.2).
  - Refreshable Tactile Maps: raised-pin displays (§II.2.3).
- Two cross-cutting ideas: the number of points of contact, and whether the device gives a
  stable haptic reference frame (§I.2.2, §III.1.2). Keyboard and joystick are "isometric":
  movement is relative to the last position, so the user cannot feel where the cursor is
  (§III.1.2).

**Results, with their conditions.** All results below are secondary: the chapter reports
other studies, often without n or statistics. Sample sizes are as the chapter states them.
- Keyboard maps. iSonic (Zhao et al. 2008): a 3x3 grid on the numeric keypad plus arrow
  keys; most participants used the 3x3 keys to move and the arrows for adjacency questions;
  7 participants solved "complex tasks" (§II.1.1, §II.1.3). Delogu et al. 2010, keyboard
  against tablet on a sonified map: no significant difference in map recognition; tablet
  users explored more regions, changed direction more and were faster; the authors blame
  the missing haptic reference frame and step-by-step moves (§II.1.1; n not given). Both
  Zhao and Delogu report that keyboard users found it hard to know where the cursor was
  (§III.1.2). The chapter concludes that keyboards suit commands better than 2-D
  exploration (§II.1.4).
- Interactive against plain tactile maps (§II.2.1, §III.2.2):
  - Brock et al. 2015: 24 blind participants, an unknown neighbourhood, the same content on
    a raised-line map with a braille legend and on an interactive raised-line map.
    Interactivity "significantly shortened exploration time and increased user
    satisfaction"; the chapter does not report a gain in spatial-learning accuracy. Same
    authors as the chapter.
  - Wang, Li and Li 2012: the interactive map was quicker in 64% of cases for finding start
    and end points, not for route exploration; the chapter itself warns of a confound (the
    tactile map had no text).
  - Weir et al. 2012: participants preferred an interactive raised-line map to a
    touchscreen or keyboard DIM (n not given). Wang et al. 2009: 6 blind users, positive
    comments only.
  - Zeng and Weber 2014: 10 blind users; reading street names and planning a journey
    worked on a raised-pin display and on a raised-line map, and failed on a tablet DIM.
  - Jacobson 1996: an interactive tactile map gave more accurate sketches than route
    learning with a mobility instructor (n not given).
- DIMs and spatial learning (§III.2.2): blind-participant studies are small (Jacobson 1998,
  5 VI + 5 blind; Heuten et al. 2007, 11; Yairi et al. 2008, 4; Simonnet et al. 2009, 2;
  Picinali et al. 2014, 5 + 5; Yatani et al. 2012, 10 blind + 2 low vision). The chapter's
  own conclusion: with DIMs, spatial learning "was limited to simple topological features"
  except in Yairi et al. 2008.
- Relational descriptions: Lohmann and Habel 2012, 24 blindfolded sighted participants;
  adding speech about relations between items gave more precise spatial knowledge, more
  for landmarks than for routes (§III.2.2).
- Other techniques: Kane et al. 2011, 14 blind users on a tabletop: Touch-and-Speak was
  fastest, then Edge Projection; VoiceOver had significantly more wrong answers and ranked
  lower (§II.1.3). Bardot et al. 2016, 12 VI participants: a Grid-Filter technique was
  efficient for selection and comparison (§II.1.3). Brock et al. 2015 observed that users
  prefer no interactive feedback on a first exploration (§III.1.2).
- Zoom and pan (§III.1.3, §II.2.4, §III.4.3):
  - "Performing zooming and panning operations on DIM, without any tactile cue, leads to
    sensory and cognitive challenges that have not yet been addressed in any experimental
    study" (§III.1.3).
  - On tactile overlays, a new scale needs a new overlay. The user must stop, restart the
    exploration, and find reference points common to both views; scales not prepared in
    advance are impossible (§III.1.3, §II.2.4). Tangible maps must be rebuilt to rescale
    (Shaer et al. 2009, "scalability") (§III.1.3).
  - When the view moves under a fixed device ("inertial displacement"), the reference frame
    is lost without good feedback (§III.1.2).
  - Poppinga et al. 2011, 8 blindfolded sighted users: drawings after the "zoomed-out" map
    were less accurate than after the "zoomed-in" map; up to 15 minutes to sketch a small
    map (§II.1.3, §III.1.1, §III.2.2).
  - The chapter proposes no semantic or hierarchical zoom. The nearest ideas it reports
    are "levels of information": two levels switched by a key (Petit et al. 2008), levels
    reached by repeated tapping (Talking TMAP), user-set scale and level of detail (De
    Felice et al. 2007), adaptive level of detail (Levesque et al. 2012), a scroll bar that
    shows which part is displayed (Shimada et al. 2010), and iSonic's functions: a "gist"
    overview played as a sound sequence, details on demand, information level, "situate"
    (state of the interface), select, brush between table and map, filter, search
    (§II.1.2, §II.2.3, §II.2.4, §III.1.3). None of these was tested for zoom as such.
  - The research agenda asks for interaction techniques for zooming, panning, annotating
    and collaborating (§IV).
- Maps and other graphics (§III.3.2): all graphics use dots, lines, areas and labels; the
  authors found no "significant difference" between maps and diagrams on layout,
  complexity, dynamics and use. This is an analytic judgement, not a test, and the authors
  say comparative experiments are needed. One graph-structure system is named (Bernareggi
  et al. 2008: insert, delete, connect nodes) (§III.3.1).

**Limits.**
- Narrative review, no counts, no quality appraisal, no effect sizes. Many cited studies
  have n below 12, blindfolded sighted participants, or no statistics.
- The strongest comparative evidence (Brock et al. 2015) is the authors' own and concerns
  interactive against plain tactile maps, both with a physical overlay. It says nothing
  about screen-reader-only or keyboard maps.
- Literature ends about 2016. Screen-reader navigation of web visualizations (Zong 2022,
  Olli, Data Navigator) came later and is absent.
- All maps are geographic, small (a neighbourhood, a country's regions, up to about twelve
  tangible objects in Ducasse et al. 2016, §II.2.2). None has a deep hierarchy or more than
  a few hundred elements.

**Takeaways for Everygraph.**
1. The m5-16 ARIA tree is a keyboard DIM: no tactile cue, step moves. The chapter's
   evidence says such users lose track of position (§III.1.2). The m5-16 answer, a
   structural position ("3 of 64") and a breadcrumb instead of a spatial cursor, is the
   right kind of compensation (iSonic's "situate"), but no study here tests it. Where:
   m5-16 description template. Test: in the agent session, after a random sequence of
   moves, ask the agent where it is; count wrong answers.
2. Descending a level is the abstract equivalent of changing scale. The chapter names two
   costs: the interruption, and the need for reference points common to both views
   (§III.1.3). m5-16 already speaks the level only when it changes. Add, on each descent,
   the parent's name and the child's share of it ("in R12, 3 of 64, 4% of R12"), so one
   reference survives the change. Where: the description template in m5-16. Cost: a few
   words per announcement; risk: verbosity. Test: the same "where am I" probe, with and
   without the parent context.
3. An overview before details is missing in m5-16. iSonic's "gist" and Bardot's spatial
   overview are the reported precedents (§III.1.3), and Brock 2015 users wanted to explore
   quietly first (§III.1.2). A text "gist" of the children (count, size spread, the largest
   few) on entering a region fits the tree. Where: m5-16 scope or a follow-up issue.
   Sonified gist: defer, needs real users.
4. Relations help: speech about relations between items improved spatial knowledge
   (Lohmann and Habel 2012, blindfolded sighted, §III.2.2). This supports "strongest
   connection with its weight" in the m5-16 template, with low confidence.
5. Do not add a free 2-D cursor over the canvas for non-visual users. The chapter's
   evidence on keyboard and joystick cursors (§II.1.1, §III.1.2) and the meaningless
   geometry of the Everygraph layout point the same way.
6. Synced canvas highlight for a sighted helper: the only support here is the general
   claim that hybrid maps help collaboration and that Mappie's colours serve low-vision
   and sighted users (§II.2.1). Weak, but no evidence against.

**Safe claims and do-not-claim.**
- Safe: "Zoom and pan on non-tactile interactive maps had not been studied experimentally
  as of this review (Ducasse et al. 2017, §III.1.3)."
- Safe: "Keyboard users of sonified maps reported trouble knowing their position (Zhao et
  al. 2008; Delogu et al. 2010; as reviewed in §III.1.2)."
- Safe: "In one study of 24 blind participants, an interactive raised-line map shortened
  exploration time and raised satisfaction over the same map without interaction (Brock et
  al. 2015, reported in §II.2.1)."
- Do not claim the review shows interactive maps improve spatial learning in general, nor
  that it supports keyboard or screen-reader maps: its positive evidence is mostly on
  tactile-overlay maps.
- Do not claim it proposes or validates semantic or hierarchical zoom: it does neither.
- Do not claim its findings transfer to network maps: §III.3.2 is a judgement, untested.

**Citation leads.** Brock et al. 2015 (10.1080/07370024.2014.924412); Delogu et al. 2010
(10.3109/17483100903100277); Kane et al. 2011 Access Overlays (10.1145/2047196.2047232);
Poppinga et al. 2011 TouchOver map (10.1145/2037373.2037458); Zeng, Miao, Weber 2014
(10.1093/iwc/iwu006); Levesque et al. 2012 adaptive level of detail in refreshable tactile
graphics; Lohmann and Habel 2012 (relational verbal descriptions); Bardot et al. 2016
(10.1145/2935334.2935342); Bernareggi et al. 2008 graph structures
(10.1145/1358628.1358747); Yatani et al. 2012 SpaceSense (10.1145/2207676.2207734).
Forward: citers on "non-visual zoom", "hierarchical navigation" and accessible maps after
2017 (e.g. Brock's later work).

**Decision proposed.** experiment (cheap). Keep the m5-16 tree. Add the parent context on
level change and a text gist of the children to the description template, and test both
with the agent "where am I" probe. Defer sonification and any spatial cursor.

## dunne-2012-graphtrail

```yaml
title: "GraphTrail: Analyzing Large Multivariate, Heterogeneous Networks while Supporting Exploration History"
authors: Cody Dunne, Nathalie Henry Riche, Bongshin Lee, Ronald Metoyer, George Robertson
year: 2012
venue: CHI 2012
doi: 10.1145/2207676.2208293
record: crossref:10.1145/2207676.2208293
fulltext: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/graphtrail_chi2012.pdf (Microsoft Research copy)
local: /home/tux/graphlab/papers/r10-users/2012-dunne-graphtrail.pdf sha256:25e2bb5322cc3385296eede760d536617ba4c6c98b58028153eb835b08606aff
read: full
read_parts: [abstract, introduction, related work, system (aggregates, pivoting, history), field study, lab study, discussion and limitations]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Analysts of multivariate, heterogeneous networks (many node and
edge types) need overviews by attribute, a way to move between related sets, and a
record of how they got to a finding, for themselves and for colleagues.

**How it works.** Each chart is an aggregate of nodes or edges by an attribute (bar,
hybrid bar, matrix). Dragging a bar onto the canvas makes a new chart of that subset;
"pivoting" moves from a set of nodes to the nodes linked to them (many-to-many). Every
chart stays on a free canvas where the user places it; parent links and tooltips show the
operation that made it. The history is the workspace itself: no separate history panel,
no extra effort to keep it.

**Results, with their conditions.**
- Field study, 3 months, 6 archaeologists (3 active), 12,838 nodes of 24 types and 18,927
  edges of 35 types. Before, they used Cytoscape and split the data into many files, one
  network per artifact type, which delayed questions "on the spot". With GraphTrail they
  queried on the fly; one pattern seen in Cytoscape turned out to be a data error. They
  still used Cytoscape node-link pictures to *report* findings.
- Reading history: the analyst explained his own past session from the spatial layout and
  chart content, not from the recorded operations; for a colleague's session the layout
  "does not make sense at all", and he needed the recorded operations and parent links.
- Lab study, 10 HCI researchers, CHI papers data (about 10K nodes, 20K edges): in about 30
  minutes all found the findings NetLens reported; pivoting took about half the session to
  understand; reading two analyses made by others, 3 of 10 made all expected findings and
  the rest about 90%.
- Users made 20–30 charts per analysis and started a new file per question.

**Limits.** Qualitative studies, no baseline condition, small samples; graphs of about
10^4 nodes; history layout cost grows with size.

**Takeaways for Everygraph.**
- The workflow "overview by attribute → subset → linked set → compare" with every step
  kept is what these analysts did; Everygraph splits it between Python (tables, filters,
  `subgraph`) and the viewer (regions, selection), and keeps no history in either. The
  Python side has a history for free (the notebook); the viewer has only URL state (m5-06).
  A minimal gain: make each viewer state that the user reaches (selection, region, colour
  mode) a URL, and add a "copy as code" for the current selection (`g.subgraph(...)` or
  the node list call), so the viewer's steps can be replayed in the notebook. Where: m5-06,
  m5-10. Cost: small. Test: replay a five-step viewer session from the copied code and
  compare the selected node sets.
- History is read differently by its author and by others: for sharing, the recorded
  operations matter more than the layout. A shared `.egmap` with a session should carry the
  operations, not only the final view.
- Node-link pictures remained the reporting medium: PNG/SVG export with caption (m5-06) is
  a real need.

**Safe claims and do-not-claim.** Safe: "analysts used an attribute-aggregate network tool
with in-workspace history to explore and to read colleagues' analyses (Dunne et al. 2012,
qualitative)". Do not claim the history design improved accuracy: no comparison.

**Citation leads.** NetLens, FacetLens; Heer et al. 2008 graphical histories; Shrinivasan &
van Wijk 2008; Data Mountain (Robertson 1998); Jacob's Ladder (graph pivots, arXiv
1810.03019).

**Decision proposed.** experiment (copy-as-code from the viewer; URL per state), defer
in-viewer history.

## edge-2024-graphrag

```yaml
title: "From Local to Global: A Graph RAG Approach to Query-Focused Summarization"
authors: Darren Edge, Ha Trinh, Newman Cheng, Joshua Bradley, Alex Chao, Apurva Mody, Steven Truitt, Dasha Metropolitansky, Robert Osazuwa Ness, Jonathan Larson
year: 2024
venue: arXiv preprint (v2, 19 Feb 2025; "under review")
arxiv: 2404.16130
record: arxiv:2404.16130
fulltext: https://arxiv.org/abs/2404.16130 (v2)
local: /home/tux/graphlab/papers/human-factors/2024-edge-graphrag.pdf sha256:730f1a9f38d16689900969a3eeeb1b31e45eda1dcc1f37a043afa90aff76c867
code: https://github.com/microsoft/graphrag (not read for this card)
read: full
read_parts: [§1–7, Fig. 1–3, Tables 1–4, App. A–D, App. E prompts (skimmed), App. F (skimmed), App. G Table 6; references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [sarthi-2024-raptor]
cited_by: [zhou-2025-graphrag, guo-2024-lightrag, jin-2024-llmgraphsurvey]
```

**Problem and contract.** Vector RAG retrieves a few chunks. It cannot answer "global"
questions about a whole corpus ("what are the main themes?"). GraphRAG builds a graph
index from text with an LLM, groups it into a community hierarchy, writes an LLM report
per community, and answers by map-reduce over the reports of one level. Input is text of
about 1 M tokens; there is no ground truth for the answers.

**How it works.** (§3.1) Chunks of 600 tokens; GPT-4-turbo extracts entities,
relationships and claims, with "gleaning" self-reflection (App. A.2). Entities are merged
by exact string match; duplicate relationships become edge weights. Hierarchical Leiden
(graspologic) recurses until leaf communities cannot be split. Community reports: leaf
level fills an 8k context with element descriptions, edges ordered by combined endpoint
degree; higher levels swap long child texts for child reports until they fit (§3.1.5).
The report is JSON: title, summary, impact rating, findings, each finding with record ids
("Do not list more than 5 record ids ... add '+more'", App. E.2). Query: shuffle the
reports of one level into chunks, map each to a partial answer with a 0–100 helpfulness
score, drop score 0, reduce the best into an 8k context (§3.1.6). Evaluation: an LLM
invents 5 personas × 5 tasks × 5 questions = 125 questions per dataset (§3.2); GPT-4
judges pairs on comprehensiveness, diversity, empowerment and directness (control), 5
replicates (§3.3). Experiment 2 counts LLM-extracted claims (Claimify) and clusters them
(§4.2).

**Results, with their conditions.**
- Graphs: 8,564 nodes / 20,691 edges (podcast), 15,754 / 19,520 (news) (§5.1).
  Communities per level C0–C3: 34/367/969/1,310 and 55/555/1,797/2,142 (Table 2).
- Indexing the podcast (1,669 chunks) took 281 minutes against the OpenAI API (§4.1.3).
- All global conditions beat vector RAG (SS) on comprehensiveness 72–83% (podcast) and
  72–80% (news), diversity 75–82% and 62–71% (Fig. 2; Table 6, Wilcoxon with
  Holm–Bonferroni). SS wins directness in every comparison.
- **The graph is not what wins against SS.** TS — the same map-reduce over raw text, no
  graph — beats SS by 83% / 80% on comprehensiveness, the best figures in the row (Fig. 2,
  Table 6). C0 vs TS: 50.24 vs 49.76, p = 1 (podcast); 55.52 vs 44.48, p = 0.17 (news).
  Only C2/C3 beat TS, by 57% and 64% (Table 6).
- Cost: C0 needs 26,657 tokens per query vs 1,014,611 for TS (2.6%) (Table 2): "over
  97% fewer tokens" is root level only; C3 saves 26–33%.
- Empowerment is mixed; C0 loses to TS and SS on it (Table 6), because answers lose
  specific examples and quotes (§5.1).
- Exp. 2: no significant differences among C0–C3 or between them and TS on claim counts
  or clusters (§5.2, Tables 3–4). LLM judge and claim metrics agree in 78%
  (comprehensiveness) and 69–70% (diversity) of the non-tie cases, which are only 33% and
  39% of comparisons (§5.2).
- Context window: 8k beat 16k–64k on comprehensiveness (average win 58.1%) (App. C).

**Limits.** Two corpora, about 1 M tokens each; GPT-4-family builder and judge from the
same vendor; questions generated by an LLM, not by users; no fabrication rate measured
(§6.1); no human judges; LLM-judged "comprehensiveness" rewards length. The hierarchy is
on small extracted graphs (≤ 16 k nodes) and is uncapped in fan-out. No test of exact,
numeric questions. The future-work "drill down" following information scent (§6.2) is
proposed, not tested.

**Takeaways for Everygraph.**
1. m9-02 region card: GraphRAG's report format is a good template without the LLM: fixed
   fields, record ids cited, at most 5 ids then "+more" (App. E.2) — the same idea as our
   truncation flag. Our card holds exact counts and ids instead of prose. Cost small.
   Test: give an agent region cards vs raw node lists for the same 10 questions; count
   correct numbers and cited ids.
2. Do not claim that a community hierarchy makes global questions better than reading the
   data. In Table 6 a graph-free map-reduce matched root-level communities. What the
   hierarchy buys is token cost (Table 2). For m9-02 the argument is cost and exactness,
   not answer quality.
3. A top-down "drill" is the authors' own untested future work (§6.2). Treat our drill tool
   as an experiment; compare with flat search over all levels (see sarthi-2024-raptor).
4. Edge order by endpoint degree is the selection rule inside a size budget (§3.1.5): a
   simple, deterministic rule our region card can reuse for "strongest links".

**Safe claims and do-not-claim.** Safe: "GraphRAG summarizes each community of a Leiden
hierarchy with an LLM and answers global questions by map-reduce; root-level reports used
about 2.6% of the tokens of summarizing the source (Table 2)." Do not claim "GraphRAG is
better than reading the source": vs TS it is level at C0 and slightly ahead at C2–C3,
by LLM judgment only. Do not cite win rates as accuracy.

**Citation leads.** Han et al. 2025 "RAG vs GraphRAG" (arXiv 2502.11371); Claimify
(Metropolitansky and Larson 2025); LazyGraphRAG (Microsoft blog, not peer-reviewed);
Wang et al. 2023b KG traversal agent.

**Decision proposed.** adopt (the report format, with exact numbers in place of LLM
prose) and experiment (the drill, against flat search).

## elavsky-2022-chartability

```yaml
title: "How accessible is my visualization? Evaluating visualization accessibility with Chartability"
authors: Frank Elavsky, Cynthia Bennett, Dominik Moritz
year: 2022
venue: EuroVis 2022 (Computer Graphics Forum 41(3), pp. 57-70)
doi: 10.1111/cgf.14522
record: crossref:10.1111/cgf.14522
fulltext: https://www.domoritz.de/papers/2022-Chartability.pdf
local: /home/tux/graphlab/papers/r10-users/2022-elavsky-chartability.pdf sha256:22d124a29459d6d637d675ad663c02c5e1a7e775e456d39fe31c3f7bc193f612
read: full
read_parts: [Abstract, §1-9, Table 1, Figs. 1-8 (captions), references checked for Deq21a, PFPS12, SHZA16, MLB21]
retrieved: 2026-11-30
area: r10-users
cites: [deque-2021-coverage, szpiro-2016-lowvision, kim-2021-designspace, wu-2021-idd, sharif-2021-screenreader, lundgard-2022-fourlevel, chundury-2022-sensory]
cited_by: [fan-2023-covid, wang-2024-lowvision, sechayk-2026-oncursor]
```

**Problem and contract.** Practitioners cannot answer "how accessible is my
visualization?" because WCAG is general, research is scattered, and community
guidance is tied to one tool. Chartability is a set of testable heuristics for
data visualizations and data interfaces. It covers visual, motor, vestibular,
neurological and cognitive access, not only blindness (§1). It is a design-process
contribution with a light, practitioner-run evaluation, not a validated instrument.

**How it works.** One author (a practitioner at the time) collected WCAG criteria,
research, library documentation, government and community guidance; coded the
segments with 29 codes; grouped them into 45 groups; rewrote each group as a
verifiable heuristic with test procedures and tools (§3, steps 1-4). 26 heuristics
fit WCAG's POUR principles; 19 did not and became three new principles (§3, steps
5-6): Compromising (alternative, transparent, tolerant information flows: tables
and summaries, state of complex interactions, navigation by data structure),
Assistive (reduce the user's cognitive and functional labour; multi-sensory), and
Flexible (respect user and system settings; user control). Ten heuristics are
marked "Critical" (Table 1): low contrast, small text, content only visual,
interaction has only one input, no interaction cues/instructions, no explanation
of how to read, no title/summary/caption, no table, data density inappropriate,
user style change not respected. The audit is a workbook (§4): visual testing
(contrast with dropper and calculator; no text below 12 px/9 pt; colour not
alone), keyboard probing (every interactive function by keyboard; navigation by
data structure, Fig. 2), screen reader inspection, cognitive checks (reading
level; a visible takeaway text, Fig. 4), context checks (high-contrast mode,
Fig. 8; system settings respected). Time per audit: about 30 minutes for a
trained auditor, 2-8 hours for a novice (§4).

**Results, with their conditions.** Pre-validation: email to 4 experts and 6
disabled people; a workshop with 50 attendees; two 2-hour sessions with 14
experts, 5 of them disabled (§5.1). Evaluation: 24 people contacted, 16
interested, 8 environments selected, 19 participants; only 6 interviews and 4
audits are publishable (§5.3). Audit outcomes, out of 45 tests: a Tableau
dashboard failed 7 of 10 Critical tests (full audit: 26 failures, 11 not
applicable); a Pudding essay failed 22 (6 Critical, 6 n/a); an infographic for
disabled users failed 21 (5 Critical, 10 n/a); a Highcharts demo failed 13 (3
Critical, 10 n/a) (§5.3). Contrast failed in 7 of 8 audits that tested it,
87.5% (§4.1). Likert questions (§6): the 3 novice data practitioners all rated
auditing easier and themselves more confident after use; the 3 accessibility
experts did not change. All 6 said they would keep using it. No numbers per
participant are given. v2 has 50 heuristics (§7). The paper cites Deque's
57% automated coverage and Power et al. (CHI 2012) for "standards may only
account for up to half of the needs" (§1).

**Limits.** Six publishable participants, self-report only, no comparison with
another method, no measure of whether audits find real barriers, no
inter-auditor agreement. The authors state that novices' audits were "reasonably
comparable" to theirs but give no figure (§8). A blind expert notes that a
screen-reader user cannot audit colour and does not know what they miss (§6.7).
The heuristics were written for charts and dashboards; zoomable maps, canvas
rendering at million-mark scale and hierarchies are not discussed. Low vision,
motor and vestibular items rest on few studies; §2.1 states there is no research
on low vision (other than CVD) in visualization and none on motor or vestibular
access.

**Takeaways for Everygraph.**
- m5-11 (issue): the WCAG list there covers part of Chartability's Perceivable
  and Operable items. It has nothing for Compromising (a table for every region
  exists in m5-16, but the plan does not test it), Assistive (data density, a
  visible takeaway text: the caption strip is a candidate) or Flexible (system
  high-contrast and forced colours, user styles). Cheapest test: run the 10
  Critical heuristics by hand on `design/preview/style/viewer.html` once, and
  record which ones the axe-core plus Playwright list would not catch. Cost: a
  few hours. Risk: none.
- DECISIONS row "Usability, accessibility and hardware checks": name Chartability
  v2 as the checklist the agent session works through, so that the session has a
  fixed list and a run can be compared with the next. Conditions: the list is
  for charts; add the map-specific items (canvas, zoom, hierarchy) by hand.
- "User style change not respected" is Critical and concerns a canvas directly:
  Windows forced colours does not reach WebGL pixels. Test in Playwright with
  `forcedColors: 'active'` and look at the screenshot.

**Safe claims and do-not-claim.** Safe: "we audited the viewer with Chartability
v2; N of 50 heuristics fail; the list is in the repo." Safe: heuristics are a
cheap complement to standards. Do not claim Chartability is validated: its
evaluation is six self-reports. Do not say an audit with it makes the map
"accessible".

**Citation leads.** Power, Freire, Petrie, Swallow, "Guidelines are only half of
the story", CHI 2012, 10.1145/2207676.2207736 (problems blind users meet that
WCAG does not cover). Marriott et al., "Inclusive data visualization for people
with disabilities: a call to action", Interactions 2021, 10.1145/3457875.
Seizure-risk visualization work [SB20, SSB21]. WebAIM Million (contrast failures).
Chartability v2 workbook (chartability.github.io/POUR-CAF).

**Decision proposed.** adopt, as the checklist of the agent-driven session and of
one hand audit before the 0.1 release; it adds the non-WCAG items (Compromising,
Assistive, Flexible) the plan lacks. Not as evidence of accessibility.

## elavsky-2023-datanavigator

```yaml
title: "Data Navigator: An Accessibility-Centered Data Navigation Toolkit"
authors: Frank Elavsky, Lucas Nadolskis, Dominik Moritz
year: 2023
venue: IEEE VIS 2023, IEEE TVCG (Crossref record: 2023, early-access pages 1-11)
doi: 10.1109/TVCG.2023.3327393
arxiv: 2308.08475
record: crossref:10.1109/tvcg.2023.3327393
fulltext: https://arxiv.org/pdf/2308.08475 (the arXiv version; the published TVCG text was not compared)
local: /home/tux/graphlab/papers/human-factors/2023-elavsky-data-navigator.pdf sha256:ccd9cf2daf293d052c3ef5fc534b1b4fac24d0704c065bf09a3dc9b0ec064cfe
read: full
read_parts: [Abstract, §1-5, Fig. 1-12 captions]
retrieved: 2026-11-30
area: r10-users
cites: [zong-2022-screenreader, thompson-2023-chartreader]
cited_by: []
```

**Problem and contract.** Toolkits give either no navigable structure (canvas, raster) or a
list/tree over SVG with ARIA, and only for screen readers. The paper builds a toolkit whose
navigation structure is a graph, decoupled from the rendering, with input from any device.
It is a technical contribution; it has no user study (§5).

**How it works.** Three parts (§3).
- Structure: nodes with edges; each edge has id, source, target and navigation rules. Source
  or target may be a function, so one generic edge (for example "go back to the previous node",
  "exit the chart") serves every node (§3.1.3, Fig. 4-5). A graph avoids the repetition a tree
  needs for cross-links, such as US states with their neighbouring states (§3.1.2, Fig. 3).
- Input: navigation rules are named commands ("left", "up", "parent"), so keys, swipes,
  speech, typed text or gesture recognition can call them; users can remap keys (§3.2).
- Rendering: focusable elements are rendered on demand. "Data Navigator only renders the node
  that is about to be focused by the user and after it is focused, the previously focused node
  is deleted from memory" (§3.3.3). The focus indicator is drawn by the developer, over the
  chart or beside it (§3.3.2). Nodes can be any HTML element, including links to a table
  outside the structure (Fig. 7).
Case examples (§4): (1) a PNG Highcharts stacked bar chart with hand-traced geometry, two
intersecting trees (contests and teams), arrows within a level, Enter to go down, Backspace or
a letter key to go up; no automatic conformance failures in WAVE. (2) An adapter from a
Vega-Lite view (canvas or SVG) that rebuilds Vega-Lite's SVG navigation and adds a group node
to skip marks. (3) A short co-design (about 12 hours of preparation, 1 hour of design, 2 hours
of building) with the blind co-author for two Penrose math diagrams; Enter drills in,
Escape/Backspace goes up, left/right move between siblings and do not wrap (§4.3.2).

**Results, with their conditions.** Only performance: on scatter plots of 406 and 20,300
points, Data Navigator adds about 0.45 to 1.5 ms of initialization, and the Vega-Lite extraction
adds about 4.8 to 8.5 ms, against about 1,800 ms (SVG) and 700 ms (canvas) for Vega-Lite itself
(§4.2.1). No measure of usability, accuracy or screen-reader behaviour.

**Limits.** No user evaluation, stated by the authors as the critical next step (§5). The
co-design involved one co-author. The on-demand rendering of a single focused node is asserted
as efficient; the paper does not test how screen readers behave when only one element exists
(for example, whether browse mode, "3 of N" counts, or list navigation still work). The arXiv
text was read; the published version was not compared. Code was not read (the GitHub API did
not return the repository record during this session).

**Takeaways for Everygraph.**
1. m5-16 says "renders only the focused region and its siblings into the DOM (Data
   Navigator)". Data Navigator renders only the focused node, not its siblings. Rendering the
   siblings (at most 64 under D16) is Everygraph's own variant. It is a reasonable one: 64 DOM
   elements are cheap, and siblings in the DOM let the screen reader count them ("3 of 64")
   and let browse mode list them. Record it as Everygraph's choice, not as Data Navigator's
   finding.
2. The graph-not-tree argument matters for Everygraph: regions have links to other regions
   (the strongest connection). A "follow strongest link" move from region to region is a
   cross-edge that a pure tree cannot express without repetition (§3.1.2). Add it to m5-16 as a
   targeted move (cost small; it already exists as data).
3. Decoupled input: Everygraph's keyboard model (`design/DECISIONS.md`, "The map's keyboard
   model") should bind named commands, so remapping (WCAG 2.1.4) and an agent driver use the same
   layer. Cost small.
4. Library choice: Data Navigator could be used instead of custom code if its licence fits
   (not verified here); the custom layer is small for a tree with 64 siblings. Alternative:
   write it directly on the WAI-ARIA tree pattern. Cheapest test: a 1-day spike of each on the
   preview, judged by the accessibility tree in Playwright.

**Safe claims and do-not-claim.**
- Safe: "Data Navigator shows that a navigation structure can be decoupled from a canvas
  rendering and that on-demand focus rendering adds about a millisecond on charts of 20,300
  points (§4.2.1)."
- Do not claim that Data Navigator was tested with users, that its approach "suits a canvas with
  millions of marks" as an evidenced result (that is an extrapolation from 20,300 points and
  from a structure size, not a mark count), or that it renders siblings.

**Citation leads.** Olli (Blanco et al. 2022); Chartability (Elavsky, Bennett, Moritz,
EuroVis 2022, 50 criteria); Visa Chart Components; Highcharts accessibility module; Jung et al.
order of information; Kim et al. 2023 screen-reader users' questions to charts; Elavsky
"Skeleton" (arXiv 2607.14579, authoring of non-visual experiences, found in search).

**Decision proposed.** adopt the decoupling and the named-command input layer; experiment with
the library vs a small custom ARIA tree; correct the m5-16 attribution (siblings are
Everygraph's choice).

## elhamdadi-2022-trust

```yaml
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
```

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

## fabrikant-2004-network

```yaml
title: The distance–similarity metaphor in network-display spatializations
authors: Sara Irina Fabrikant, Daniel R. Montello, Marco Ruocco, Richard S. Middleton
year: 2004
venue: Cartography and Geographic Information Science 31(4), 237–252
doi: 10.1559/1523040042742402
record: crossref:10.1559/1523040042742402
fulltext: https://user.geo.uzh.ch/sfabri/pubs/Fabrikant_etal_cagis04.pdf (author's site)
local: /home/tux/graphlab/papers/r10-users/2004-fabrikant-network.pdf sha256:dd94411c3135738f6a3d0456dcbef23d0f1249bb09ff356610e2bee9127d77f3
read: full
read_parts: [abstract, intro, Exp. 1 method and results, Tables 1–4, Exp. 2 replication/width/value results, hue results skimmed (Fig. 14), Discussion, Conclusions]
retrieved: 2026-11-30
area: r10-users
cites: [montello-2003-firstlaw]
cited_by: [fabrikant-2006-regions, hograefer-2020-maplike]
```

**Found via.** Backward citation from fabrikant-2006-regions (ref. 3). Not on the brief's list;
added because it is the only study in this cluster that asks what people read from a node-link
drawing when links are shown versus when only positions are.

**Problem and contract.** When documents are points joined by links, which "distance" do viewers
use to judge similarity: straight-line, length along links, or number of hops? And do link width,
lightness and hue change it?

**How it works.** Same paradigm as montello-2003-firstlaw (rate A:1 vs A:2 on a 9-point scale).
Exp. 1: the 44 students of Montello's Exp. 1, 10 network trials. Exp. 2: 35 new students (33
analysed after excluding two who rated every trial "equal"), replication trials plus trials
varying link width, value and hue. Per-person correlations (Fisher z) and t-tests against 5.0.

**Results, with their conditions.**
- With links drawn, people used length *along the links*, not straight-line distance. Exp. 1
  mean per-person r: network distance .49 (positive for 36/44, t(43) = 6.76), straight-line .14,
  hop count .40 but only because hops correlated > .80 with network distance (Exp. 1 results,
  Table 1). Where straight-line distance was twice as large for the pair that was closer along
  the links, that pair was still judged more similar (6.5, t(43) = 4.82, Fig. 7).
- Hop count alone did not matter: four vs one intervening node at equal network distance gave
  5.0 (Fig. 6). Exp. 2 replication: network r = .38, hops −.07 n.s. (Table 2).
- Link width overrode length: thicker links were read as more similar by over a full scale point
  and the network-distance correlation fell to .05 (15 width trials; positive for 15/33)
  (Table 3, Fig. 12). Darker links had a weaker, less consistent effect (about half a point;
  r = .14) and some participants read it the other way round (Table 4).

**Limits.** Students, small synthetic drawings, one relative judgment, no task. Some Exp. 1
stimuli confounded hop and network distance (the authors say so). Hue results are complex and I
did not extract numbers from them.

**Takeaways for Everygraph.**
- *Drawn links change what position means.* When links are visible, viewers judge relation from
  the links and largely ignore straight-line distance. Everygraph draws links for the selection
  only (D25), so outside the selection the only cue left is position — the weak one at the top
  level (D17). Showing a few links does not help unless they are the right ones: the optional
  "strongest links" ribbons will be read as "these are the related pairs", and wider ribbons as
  "more related". On lj the 12 heaviest links all but one touch the largest region and none of
  the 10 most tightly coupled pairs is among them (DECISIONS, "Connections with nothing
  selected"). Ribbon width by raw edge count would therefore teach a size effect as relation.
  Where: a design decision in `design/DECISIONS.md` — if ribbons are drawn, choose pairs and
  width by coupling (edges over expected), the quantity the matrix already shades; or say on the
  ribbon layer which quantity sets the width. Cost: small (the coupling values exist). Test:
  same triad-rating task with ribbons by count vs by coupling; which reading agrees with the
  matrix.
- *Hop count is not read.* Do not rely on "number of steps" being visible in a drawing.

**Safe claims and do-not-claim.** Safe: "in node-link drawings untrained viewers judged
relatedness by length along links and by link width, not by straight-line distance". Do not
claim it for large hairball drawings (stimuli were small and clean).

**Citation leads.** Fabrikant & Montello 2008 IJGIS (instructions) — in missing file.

**Decision proposed.** adopt (for the ribbon-layer design and the m5-12 caption).

## fabrikant-2006-regions

```yaml
title: The distance-similarity metaphor in region-display spatializations
authors: Sara Irina Fabrikant, Daniel R. Montello, David M. Mark
year: 2006
venue: IEEE Computer Graphics and Applications 26(4), 34–44
doi: 10.1109/MCG.2006.90
record: openalex:W2107344515
fulltext: https://user.geo.uzh.ch/sfabri/pubs/fabrikant_etal_cga06.pdf (author's site; ZORA copy returns HTTP 401)
local: /home/tux/graphlab/papers/r10-users/2006-fabrikant-regions.pdf sha256:bf275b665521ddd69ef26fb5cbee8f86ce6be7601c69f3c74322de1a53e6cedf
read: full
read_parts: [all pages: sidebar, Exp. 1, Exp. 2, Figs. 2–5, design implications, conclusion]
retrieved: 2026-11-30
area: r10-users
cites: [montello-2003-firstlaw, fabrikant-2004-network]
cited_by: [hograefer-2020-maplike]
```

**Problem and contract.** In a map of documents drawn as points inside regions (a treemap-like
"region display"), how do viewers combine distance, region membership and region colour when
judging similarity? Motivating example: a treemap where unrelated categories share a hue (Fig. 1).

**How it works.** Same paradigm and participants as montello-2003-firstlaw. Exp. 1: 44
students, 10 black-and-white region trials (planar polygons, black borders). Exp. 2: 48
students, 78 region trials: 10 black-and-white, 68 coloured; coloured trials with or without
borders; "unclassed" hues (one per region) or "classed" hues (four hues, adjacent regions
always different, so non-adjacent regions repeat a hue — the political-map rule). Trials grouped
into subsets by how distance and region relations agree or conflict; t-tests against 5.0
(ratings > 5 = the region/hue relation wins).

**Results, with their conditions.**
- Same region, equal distance: region decides (Exp. 1: 6.1, t(43) = 4.89; Exp. 2 B/W: 6.6;
  bordered unclassed colour: 7.3) (Exp. 1 subset 2; Exp. 2 subset 2).
- Region against distance (the farther point shares A's region): Exp. 1 5.6 n.s. — region
  weakened distance; Exp. 2 6.5 and coloured 6.7 — region cancelled distance (subset 1).
- Colour fill strengthened the region effect (B/W vs unclassed colour, subsets 2 and 3:
  t(46) = 3.05 and 3.63) and weakened the distance effect across boundaries (t(46) = 4.77).
- Borders did not matter: no main effect of border presence on coloured displays
  (F(1,47) = 1.92 unclassed; F(1,47) = 0.22 classed).
- **Same hue reads as related.** All three points in different regions, equal distance, one
  region shares A's hue: 6.8 (t(47) = 8.51, Fig. 5a). The same-hue region was preferred even when
  the other point was closer: 5.7 (t(47) = 2.80, four trials, Fig. 5b); several participants
  still followed distance.
- **Adjacency between regions was not read as relation.** Equal distance, neither point in A's
  region, one in the neighbouring region and one a region farther: 5.2, n.s. (Exp. 1 subset 6,
  two trials, Fig. 3f). Distance across boundaries still mattered when membership was equal
  (Exp. 1: 4.4; Exp. 2 B/W: 3.9, five trials).
- Display size had no effect on region displays (Exp. 2, "Display scale").

**Limits.** Students; small synthetic displays; one relative judgment; the adjacency result
rests on two trials in one experiment and was not repeated in Exp. 2. No correction for the
many t-tests. "Similarity" of documents is a proxy for "relatedness" of communities.

**Takeaways for Everygraph.**
- *Five reused region colours will be read as relatedness.* The approved style colours regions
  with "five colours, reused where regions do not touch" (`design/DECISIONS.md`, 2026-11-25;
  style README). That is the "classed hue" condition here: two unrelated, non-touching regions
  in the same colour were judged more related, even against distance (6.8; 5.7). The authors'
  own redesign advice for this case: distinct hues for the top-level categories and
  saturation/value for depth (design implications). Where: a design decision in
  `design/DECISIONS.md` and m5-12. Options: (a) hue = top-level ancestor only, distinct within
  the view, with lightness for depth; (b) keep five colours but make them carry no meaning and
  say so in the caption (weaker: the effect appeared without any instruction about colour);
  (c) neutral fill, colour only on demand. Cost: palette work; the five-colour rule exists
  because a view can show more siblings than distinguishable hues, so (a) needs a cap plus a
  neutral "other". Test: triads of same-hue non-adjacent vs different-hue regions in the
  viewer, n ≈ 20, rate relatedness.
- *The "shared border looks related" worry in V2 is not supported by this evidence.* The only
  test of adjacency between regions found no effect (5.2, n.s., two trials). What this study does
  show for Cells is that distance across borders and hue still drive judgments. The V2 argument
  against Cells should rest on approximate area and one-hue-deep-inside, not on borders, until a
  direct test exists.
- *Nesting will be read as similarity, strongly.* Good for real communities; misleading for
  hatched artefact regions ("aggregate", "subcommunity"): hatching is a texture cue, and this
  study suggests region membership dominates whatever the fill. Where: m5-12; the caption and
  the "About" panel must name artefact regions in words.

**Safe claims and do-not-claim.** Safe: "in region displays, membership and shared hue
dominated distance in similarity judgments; borders made no difference; neighbouring regions
were not judged more similar in the one test made". Do not claim: "users never read adjacency
as relation" (two trials, students).

**Citation leads.** fabrikant-2004-network (read); Fabrikant & Montello 2008 IJGIS
(instructions; missing); Fabrikant & Skupin 2005 "Cognitively plausible information
visualization".

**Decision proposed.** adopt — change the region-colour rule (experiment first with the triad
test) and correct the V2 rationale for Cells.

## fan-2023-covid

```yaml
title: "The Accessibility of Data Visualizations on the Web for Screen Reader Users: Practices and Experiences During COVID-19"
authors: Danyang Fan, Alexa Fay Siu, Hrishikesh Rao, Gene Sung-Ho Kim, Xavier Vazquez, Lucy Greco, Sile O'Modhrain, Sean Follmer
year: 2023
venue: ACM Transactions on Accessible Computing 16(1) (online 2022), 61 pages in the author version
doi: 10.1145/3557899
record: crossref:10.1145/3557899
fulltext: https://par.nsf.gov/servlets/purl/10379157 (NSF Public Access Repository, accepted manuscript)
local: /home/tux/graphlab/papers/r10-users/2023-fan-covid.pdf sha256:179aafe40f7519094c0b4f1811fe80af712cb20aa5d261d116c50b843b72353a
read: partial
read_parts: [Abstract, §3 (audit, all subsections incl. Tables 1-2), §4 (survey), §5.1, §5.12-5.13, §6.1-6.2 start; §5.2-5.11 contextual-inquiry findings skimmed by heading; appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: [elavsky-2022-chartability, sharif-2021-screenreader, lundgard-2022-fourlevel]
cited_by: []
```

**Problem and contract.** How accessible were high-visibility COVID-19 data
visualizations to screen-reader users, and how do those users get data? Three
studies: an expert audit, a survey, a contextual inquiry. Carded here for the audit
method (what a manual, heuristic audit finds and how reliable it is); the
screen-reader findings belong to the nonvisual cluster.

**How it works.** Audit (§3): 26 criteria adapted from Chartability for screen-reader
users, grouped as content, context, navigation, interactivity (§3.1). 87
visualizations: 76 from 28 sites in the top 41 Google results for "COVID Data"
(Oct 2021; 3 on pages with an accessibility overlay) and 11 from 5 "born
accessible" sites (§3.2). Three paid senior accessibility specialists (CPACC, 3+
years; 2 sighted, 1 blind), each with their own screen reader and browser (§3.3,
§3.5). About 25 minutes per visualization (§3.5). 12 visualizations audited by all
three for agreement. Survey (§4): 127 blind or visually impaired screen-reader users,
June-July 2020. Contextual inquiry (§5): 12 survey respondents on three born-accessible
sites, think-aloud, 90 minutes.

**Results, with their conditions.**
- Agreement between auditors: Cohen's κ 0.58, 0.60, 0.65 over 312 paired
  observations (Table 1). Some visualizations were detected by one screen
  reader/browser pair and not by another (§3.8.1).
- Pass rate vs overall rating: r = 0.80, 0.94, 0.93 per auditor (§3.8.2).
- Top-result visualizations: 14% (11/76) rated very or extremely accessible against
  82% (9/11) born-accessible (§3.9). Only 3 of 26 criteria had a majority pass among
  top results: detectable 68%, title 55%, no keyboard override 100% (§3.9). Trends
  5% (3/58), data points 21% (16/76) (§3.9.1). Of 68 interactive visualizations,
  24 exposed interactions to screen readers (§3.9.4). Category pass rates, top vs
  born-accessible: content 0.24 vs 0.74, navigation 0.40 vs 0.89 (Table 2).
- Overlays: auditors saw no change to already inaccessible visualizations despite
  the overlay's claim (§3.11.5).
- Survey: 19% (24/127) used a screen magnifier with the screen reader (§4.2); 73%
  disagreed that data media they meet are accessible (§4.3.1).
- Auditors were experts who read source code; they expected everyday users to hit
  more problems (§3.13).

**Limits.** Judgement sample; one domain; different AT per auditor; two sighted
auditors had the highest agreement. Some reported fractions are inconsistent: the
born-accessible group has 11 visualizations, but §3.9.2 gives "64%, 49/76" for it
and §6.2 "55%, 42/76"; treat those two numbers as errors. Survey and inquiry samples
self-selected.

**Takeaways for Everygraph.**
- A heuristic audit by trained experts reaches only moderate agreement (κ about
  0.6). An agent-driven session working through a checklist (DECISIONS row) is at
  best one more rater with unknown agreement. Proposal: when the agent session
  audits, run it twice with different seeds or prompts and report its agreement
  with itself; record disagreements as items for a human check.
- Audit the viewer in more than one screen reader and browser pair (NVDA+Firefox,
  Orca+Firefox on this host); results differ by pair.
- Do not add an accessibility overlay to the docs site or viewer.

**Safe claims and do-not-claim.** Safe: "expert audits of visualizations agree only
moderately (κ 0.58-0.65, Fan et al. 2023)." Do not reuse its pass rates as a
baseline for a map viewer.

**Citation leads.** Holloway et al. 2022 on COVID data accessibility; Siu et al.
COVID-19 audit; Promise and pitfalls of overlays (ASSETS 2024,
10.1145/3663548.3675650); Vigo and Harper 2013 coping tactics.

**Decision proposed.** adopt the method lessons (multiple AT pairs; agreement as part
of the agent session's output); monitor the rest.

## fatemi-2024-talklikeagraph

```yaml
title: "Talk like a Graph: Encoding Graphs for Large Language Models"
authors: Bahare Fatemi, Jonathan Halcrow, Bryan Perozzi
year: 2024
venue: ICLR 2024 (read as arXiv v1, 6 Oct 2023)
arxiv: 2310.04560
record: arxiv:2310.04560
fulltext: https://arxiv.org/abs/2310.04560 (v1)
local: /home/tux/graphlab/papers/human-factors/2024-fatemi-talk-like-a-graph.pdf sha256:05f40545ecb407caf4c1f12470677d6f0e4fd344aa8a4380b6e3c404b16cf983
read: full
read_parts: [§1–6, Tables 1–5, Fig. 1–4, App. A.1–A.5 (Table 6 read; Tables 7–11 skimmed); references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph]
cited_by: [jin-2024-llmgraphsurvey, tang-2025-grapharena, li-2024-prograph]
```

**Problem and contract.** How well does a frozen, black-box LLM answer basic questions
about a graph written as text, and how much does the way the graph is written matter?
The paper introduces GraphQA: edge existence, node degree, node count, edge count,
connected nodes, cycle check, disconnected nodes (App. A.2).

**How it works.** Graphs of **5 to 20 nodes** from ER, BA, SFN, SBM (500 each) and
path, star, complete (100 each), generated and answered with NetworkX (App. A.4). Nine
text encodings: integer ids with "(i, j)" pairs (Adjacency) or "node i is connected to
…" lists (Incident), English names with friendship or co-authorship sentences, TV
characters, politicians, letters with arrows (Expert) (Fig. 2, App. A.1). Prompts:
zero-shot, zero-CoT, few-shot, CoT, CoT-BAG. Models: PaLM 62B (main), PaLM 2 XXS–L.
Temperature 0. No tool use and no code generation are tested.

**Results, with their conditions.**
- **What "4.8% to 61.8%" is.** It is the δ column of Table 1: the absolute gap, in
  percentage points, between the best and the worst encoding for one task and one prompt
  (PaLM 62B, ER graphs). The smallest δ is 4.8 (edge count, zero-shot and zero-CoT); the
  largest is 61.8 (node degree, CoT-BAG: Incident 75.2% vs Social network 13.4%). It is
  **not** a range of accuracies, and not a gain from a tool.
- Accuracies are low on most tasks. Best edge count anywhere in Table 1: 25.2%
  (Adjacency, CoT). Connected nodes: 53.8% at best (Incident, zero-shot); 4.0% with the
  Friendship encoding. Edge existence and cycle check fall *below* the majority baseline
  (no edge 53.96% of the time; cycle 81.96%) (§3.1.1).
- Disconnected nodes: 0.5% zero-shot, about 0% with the other prompts (§3.5).
- Graph structure changes accuracy: cycle check 91.7% on complete graphs, 5.9% on paths
  (zero-shot, Table 4) — the model has a prior that graphs have cycles. Edge existence
  19.8% on complete graphs (Table 4).
- Zero-CoT is worse than zero-shot on these simple tasks (Table 1). Bigger PaLM 2 models
  do better, but none beats the majority baseline on edge existence (Fig. 3).
- Wording the question as an application ("how many friends") helps some tasks (Table 2:
  edge existence 42.8 → 60.8 for PaLM 2 XXS zero-shot).

**Limits.** 2023 models (PaLM 62B, PaLM 2); tiny graphs (≤ 20 nodes); synthetic graphs;
one run at temperature 0, no intervals; the camera-ready may differ from v1 (not
checked). No comparison with tool calls or code, so the paper does not itself show that
tools do better — that is our inference.

**Takeaways for Everygraph.**
1. Correct the citation in m9-02 and `sota-human-factors.md` § 2: say "on 5–20-node
   graphs, the gap between the best and worst text encoding reached 4.8 to 61.8
   percentage points per task (PaLM 62B, Table 1)", not "accuracy 4.8% to 61.8%".
2. The case for exact tool answers rests on the absolute numbers: even at ≤ 20 nodes,
   edge counts were right at most about 25% of the time and "who is not connected" about
   never. An agent must never count, sum or check absence from a listing we return. Every
   m9-02 tool that returns rows must also return the exact totals (rows, total matching,
   truncated yes/no), so the agent copies a number and does not compute it.
3. Absence is the weakest point (§3.5). A truncated neighbour list invites the false
   inference "not listed = not connected". The truncation flag and "shown X of Y" must be
   in every result, and m9-02 needs an "is there an edge / path between A and B" tool
   that answers yes or no exactly.
4. Labels shape answers (names vs integers change results, Table 1). Keep ids stable and
   plain; labels go in a separate, marked field (also the injection point, see
   greshake-2023-injection).
Cost: none beyond m9-02 scope. Test: in the 30-question set, include absence and count
questions over truncated results; count wrong numbers.

**Safe claims and do-not-claim.** Safe: "LLMs given small graphs as text answered basic
structure questions poorly, and the text encoding alone moved accuracy by up to 61.8
points (Fatemi et al., ICLR 2024, Table 1)." Do not claim the paper tested tools, large
graphs, or current models.

**Citation leads.** NLGraph (wang-2023-nlgraph); GraphToken (Perozzi et al. 2024, "Let
your graph do the talking"); GraphArena; follow-ups measuring tool or code use on
GraphQA tasks.

**Decision proposed.** adopt (as evidence for exact tool answers, totals and truncation
flags), with the corrected wording.

## faulkner-2003-fiveuser

```yaml
title: "Beyond the five-user assumption: Benefits of increased sample sizes in usability testing"
authors: Laura Faulkner
year: 2003
venue: Behavior Research Methods, Instruments, & Computers 35(3), 379–383
doi: 10.3758/BF03195514
record: crossref:10.3758/bf03195514
fulltext: none read. The publisher PDF is marked free (Unpaywall; Europe PMC "Free"), but link.springer.com answers scripts with a "Client Challenge" anti-bot page; Paperity copy behind Cloudflare.
local: none
read: abstract
read_parts: [abstract (Europe PMC, PMID 14587545)]
retrieved: 2026-11-30
area: r10-users
cites: [nielsen-1993-model]
cited_by: []
```

**Problem and contract.** Is the common rule "five users find most usability problems"
safe? Abstract only; method details not read.

**How it works.** 60 users were tested; random sets of 5 or more users were drawn from the
60 to see what share of all problems each set found (abstract).

**Results, with their conditions.** From the abstract only: some random sets of 5 found 99%
of the problems, others only 55%. With 10 users the lowest share over sets rose to 80%;
with 20 users to 95%. Means, the number of problems, the system and the task are not in
the abstract; "problems" are those found by the 60, not all that exist.

**Limits.** Not read: system, tasks, how problems were defined and merged, the number of
random draws, and whether one evaluator coded all sessions (which hides the evaluator
effect, `hertzum-2001-evaluatoreffect`). One system. The "100%" is relative to the 60 users.

**Takeaways for Everygraph.** It supports what the plan already says: 5 sessions are a
formative probe with high variance in what they find, not a coverage claim. It does not
support any particular n for agent sessions. Where: m5-06, m8-08 (3–5 sessions). Read the
full text before quoting the minimum and mean figures beyond the abstract.

**Safe claims and do-not-claim.** Safe (abstract): "random sets of 5 of 60 users found
between 55% and 99% of the problems found by all 60". Do not quote "85% on average" or
other means without the full text.

**Citation leads.** Virzi 1992; Lewis 1994 and 2001 (problem-discovery adjustment);
Hwang & Salvendy 2010 "Number of people required for usability evaluation: the 10±2 rule"
(CACM) — candidate.

**Decision proposed.** monitor (full text listed in missing-evalmethods.md).

## forsell-2010-heuristics

```yaml
title: "An heuristic set for evaluation in information visualization"
authors: Camilla Forsell, Jimmy Johansson
year: 2010
venue: AVI 2010 (Proceedings of the International Conference on Advanced Visual Interfaces), pp. 199–206
doi: 10.1145/1842993.1843029
record: crossref:10.1145/1842993.1843029
fulltext: none read. No open copy found (Unpaywall: none; Semantic Scholar: none; ACM DL closed; ResearchGate needs a login).
local: none
read: secondary
read_parts: [description in wall-2019-value §2 (OSTI copy, text lines 158–166)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [wall-2019-value]
```

**Problem and contract.** Which heuristics explain the usability problems found in
information-visualization evaluations? Not read in the original.

**How it works / Results.** As described by Wall et al. 2019 (§2): the authors compiled 63
published heuristics, tested them against 74 usability problems from earlier InfoVis
evaluations, and kept the ten that covered 87% of the 74 problems. Wall et al. add that
the broad wording may be read differently by different evaluators (citing Tarrell et al.)
and that the set was tested on usability problems only, not on support for analysis and
reasoning. The heuristic names and the rating procedure were not seen in a primary text.

**Limits.** Secondary only. Problems came from earlier studies, chosen by the authors;
"coverage" is how well a heuristic explains a known problem, not how many new problems
it helps find.

**Takeaways for Everygraph.** Nielsen's ten heuristics are for general interfaces. A map
viewer of nested regions has visualization-specific failure modes (encoding, data
reduction, spatial organization) that a vis-specific set is meant to cover. Adding one
vis-specific set to m5-06's heuristic pass costs little; with the evaluator effect
(`hertzum-2001-evaluatoreffect`) neither set makes the pass complete. Where: m5-06 and the
DECISIONS row "Usability, accessibility and hardware checks". Read the original before
listing its ten heuristics in the issue.

**Safe claims and do-not-claim.** Safe (via Wall 2019): "a set of ten InfoVis heuristics
chosen from 63 covered 87% of 74 known problems". Do not list its heuristics from memory.

**Citation leads.** Forsell 2012 (IV, heuristic evaluation in InfoVis); Zuk & Carpendale
2006 (cognitive and perceptual heuristics); Tarrell et al. 2014 (BELIV, heuristic
evaluation pitfalls); Hearst et al. 2016 BELIV "Information visualization heuristics in
practical expert evaluation" (10.1145/2993901.2993918).

**Decision proposed.** experiment (add a vis-specific heuristic set beside Nielsen's in the
m5-06 pass; full text in missing-evalmethods.md).

## garfinkel-2019-reconstruction

```yaml
title: Understanding database reconstruction attacks on public data
authors: Simson Garfinkel, John M. Abowd, Christian Martindale
year: 2019
venue: Communications of the ACM 62(3):46–53 (reprint of ACM Queue 16(5), 2018)
doi: 10.1145/3287287
record: crossref:10.1145/3287287 ; openalex:W4237413241
fulltext: https://hdl.handle.net/1813/89104 (Cornell eCommons; the ACM Queue version)
local: /home/tux/graphlab/papers/r10-users/2019-garfinkel-reconstruction.pdf sha256:6e19a42220e5cf789c7ecd0e88471934048923e553192ce5450bf69cfa2d7a1a
read: full
read_parts: [whole Queue article, Tables 1–5 described in text, sidebar on SAT/CDCL]
retrieved: 2026-11-30
area: r10-users
cites: [dinur-2003-revealing]
cited_by: []
```

**Problem and contract.** Published tables of exact statistics are constraints on the hidden
records; a solver can find the records consistent with them. Shown on a fictional census block
of 7 people in 2 households.

**How it works.** Table 1 publishes counts, means and medians by sex, race, marital status,
with cells from fewer than 3 people suppressed ("rule of three") and complementary suppression.
Each person has 4 attributes, 28 variables; the 164 constraints become 6,755 Boolean variables
and 252,575 clauses (Sugar → CNF). PicoSAT solves it in about 2 s, Glucose in under 0.1 s (2013
laptop). Suppressed cells still add constraints (a suppressed count is 0, 1 or 2).

**Results, with their conditions.** Table 1 has exactly one solution: the block is rebuilt in
full, despite suppression. Dropping statistic 2A or 2B alone keeps one solution; dropping both
gives 8 solutions that still share 4 exact records. Suppressing statistic 4A as well only raises
the count to 2 solutions (Table 5). "If there are multiple satisfying solutions, then any element
(person) in common among all of the solutions is revealed." The 2010 Census published about 7.7
billion statistics for 308,745,538 people, about 25 per person. Defences: publish much less, or
add noise before or after tabulation; DP formalises the latter.

**Limits.** A toy example; the national-scale claim is argued, not demonstrated here (Abowd
2018 reports the internal experiment). Tabular microdata, not graphs.

**Takeaways for Everygraph.**
- **m5-15's adversarial test should be a constraint solver, not a subtraction script.** Encode
  the summary map as an integer programme over the hidden quantities (sizes of merged members,
  pair weights inside "other", per-node degrees within a region bounded by Hay's min/max), and for
  each hidden quantity compute its feasible interval (min and max); fail the export if an
  interval is a single value or narrower than a stated protection level. This is the
  "feasibility interval" of SDC (hundepool-2026-sdchandbook § 4.2.2). Tools: an LP for bounds is
  enough at our scale per parent block (≤ 64 children); ILP for small oracle graphs. Cost:
  medium; it runs per parent, so it scales. Test: plant a single small child, an "other" with
  one member, and a block of density 1; each must be caught.
- Wording for the docs: suppression and merging do not stop reconstruction in general; they
  stop it here only because each summary map is one nested family of counts (see
  hay-2008-resisting). A second release breaks that premise.

**Safe claims and do-not-claim.** Safe: "exact published counts act as equations; with enough of
them the hidden records follow". Do not claim our merging "leaves nothing to infer" without the
solver test.

**Citation leads.** Kleinberg, Papadimitriou, Raghavan 2000 (auditing is hard); Heule &
Kullmann 2017; the Sugar input at queue.acm.org/appendices/Garfinkel_SugarInput.txt; later census
reconstruction papers (not searched).

**Decision proposed.** adopt — as the design of m5-15's reconstruction test.

## gerosa-2024-substitute

```yaml
title: Can AI serve as a substitute for human subjects in software engineering research?
authors: Marco Gerosa, Bianca Trinkenreich, Igor Steinmacher, Anita Sarma
year: 2024
venue: Automated Software Engineering 31
doi: 10.1007/s10515-023-00409-6
arxiv: 2311.11081
record: openalex:W4390807379
fulltext: https://arxiv.org/pdf/2311.11081 (v1)
local: /home/tux/graphlab/papers/r10-users/2024-gerosa-substitute.pdf sha256:ba73c1cef98e974a61e267fde844120be51b0b278f57d0fbe4dbfa3b2a367d4f
read: partial
read_parts: [abstract, §1, §2 (interviews, focus groups, surveys, observation), §3 open problems (skimmed)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [agnew-2024-illusion]
```

A vision paper, not an experiment. It proposes persona prompting for interviews,
multi-persona focus groups and "mega-persona" surveys in software engineering research, and
reports one informal survey replication where model answers deviated from the real data
by 4% on average (§2.3). It concludes that AI "cannot replace the nuanced, empathetic
understanding inherent in human subjects in some cases" and recommends mixing AI and human
data. For Everygraph it adds no evidence beyond `hamalainen-2023-synthetic`; it is cited
only as the software-engineering form of the substitution argument that
`agnew-2024-illusion` reviews. Safe claim: it is a proposal. Do not cite its 4% figure as a
result. Decision: reject as evidence; keep as context.

**Safe claims and do-not-claim.** Safe: "a vision paper proposes LLM personas for SE research and keeps human data". Do not cite its 4% deviation as a result.

**Citation leads.** Argyle et al. 2023; Aher et al. 2023.

**Decision proposed.** reject as evidence; keep as context.

## gratzl-2016-clue

```yaml
title: "From Visual Exploration to Storytelling and Back Again"
authors: Samuel Gratzl, Alexander Lex, Nils Gehlenborg, Nicola Cosgrove, Marc Streit
year: 2016
venue: EuroVis 2016 (Computer Graphics Forum 35(3):491–500)
doi: 10.1111/cgf.12925
record: crossref:10.1111/cgf.12925
fulltext: https://www.biorxiv.org/content/biorxiv/early/2016/04/20/049585.full.pdf (bioRxiv preprint 049585, version of 2016-04-20, CC-BY-NC-ND)
local: /home/tux/graphlab/papers/r10-users/2016-gratzl-storytelling.pdf sha256:a4ac7c6252f7e6265f2d7accb8ca2071a41f92550c882428e60b3cb507d2159d
read: full
read_parts: [preprint §1–9, Fig. 1–7 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, shrinivasan-2008-aruvi]
cited_by: [xu-2020-provenancesurvey]
```

**Problem and contract.** Analysts explore in one tool, then make screenshots or videos
in another to present. The presentation has no back-link to the exploration, so a reader
cannot verify or extend the finding (§1, Fig. 2). CLUE (Capture, Label, Understand,
Explain) keeps one provenance graph and lets the user move freely between exploration,
authoring and presentation modes (§3, Fig. 3). A "Vistory" is a story built from states of
that graph. Note: the copy read is the bioRxiv preprint, not the published CGF version.
The preprint's abstract describes motif-based aggregation of data-provenance graphs, which
the body does not contain; the abstract seems to belong to another work. I relied on the body.

**How it works.**
- Data model (§4.1, Fig. 5): four node types: *state*, *action*, *object*, *slide*. An
  action creates, updates or removes objects and moves one state to another. Objects are
  typed data, visual, layout, logic or selection.
- **State serialization** (§4.1): a state is *the sequence of actions that leads to it*,
  not a snapshot. Restoring a state replays its actions. Jumping between states reverts to
  the common ancestor and replays forward. Before replay the sequence is compressed (five
  selections become the last one; create+remove of one object cancel).
- The app must implement every recordable action with the command pattern (§5). The graph
  is stored server-side in MongoDB; PhantomJS replays actions to make thumbnails (§5).
- **URL** (§4): "the current exploration state along with the mode used are encoded in
  the URL", so states and Vistories are shared as links. The preprint does not say whether
  the URL holds the state itself or an id into the server store; the dependence on MongoDB
  suggests an id.
- Provenance view (§4.2, Fig. 6): vertical node-link tree; the path from root to the
  selected state is aligned on one side; a degree-of-interest function picks one of four
  node detail levels (bullet, action icon, label, thumbnail).
- The graph is append-only "to ensure reproducibility": editing an old state creates a
  branch; a sub-branch can be dragged onto another state to replay it, when possible (§4.2).
- Bookmarks, tags and notes on states; they filter states when authoring (§4.2).
- Story editor (§4.3): text slides and state slides; slide height = playback duration;
  annotations (text, arrow, box) are anchored to app-defined anchor points (data marks),
  not to pixels, so they survive resolution changes.
- Code: github.com/Caleydo/caleydo_clue (not read).

**Results, with their conditions.** No user study of any kind. Two usage scenarios written
by the authors (§6): a Gapminder-style scatterplot, and StratomeX, where the authors
"successfully reproduced Supplementary Figures 6(a) and 6(b)" of their own Nature Methods
paper (§6.2) and judge the Vistory "much easier and faster to produce" than the original
video (§6.2; no time measured). DoI view judged "useful for managing medium-sized
provenance graphs" (§7), size not stated.

**Limits.** Authors' own (§7): the graph grows quickly and a scalable view is open; dataset
versions, external tools and the application version are *not tracked*, so states are not
truly reproducible; authoring/presentation actions are not tracked; picking key states
for a story is unsolved; only sequential (one-at-a-time) collaboration. Mine: no users, no
measures, authors reproducing their own work; action replay ties the provenance to the
exact application code (an action log from version N may not replay in version N+1); the
command-pattern requirement touches every interaction.

**Takeaways for Everygraph.**
1. CLUE is the closest design to m5-06's URL state, and its key gap is the one Everygraph
   already solves on the data side: CLUE does not record data and app versions (§7);
   Everygraph's `.eg` records inputs, digests, algorithm version and parameters
   (`docs/spec/eg-container.md` § 6). The missing link is in the other direction: the URL
   and the `.egmap` metadata (`docs/spec/egmap.md` § 2.2) do not name the graph identity or
   engine version. Minimal fix: add graph digest, engine version, map-build parameters to
   the `.egmap` metadata and a short map id to the URL, so a stale link can be detected and
   reported ("this link was made for another build"). Not for `reveal="summary"` (digest is
   a fingerprint). Where: an issue under `plan/issues/` (egmap spec change). Cost: small.
2. Use **snapshot state, not action replay**. Everygraph's view state is a handful of
   fields; a snapshot in the URL is self-contained, needs no server and survives code
   changes better than replaying actions. CLUE needs replay because its states are large
   (§4.1). Where: `design/DECISIONS.md` row. Alternative: CLUE's action graph (reject for 0.1).
3. Minimal history: Back/Forward over URL snapshots (linear, browser history). CLUE's
   branching tree is the heavy version; neither CLUE nor the papers it cites show users
   need branches in a navigation-only viewer. Defer branching.
4. Named bookmarks = a list of (title, URL snapshot), exportable as a small JSON session
   file; a "story" is then just that ordered list played as steps. This gives most of a
   Vistory at a fraction of the cost. Defer to after 0.1 (m9-06 project files); keep the
   URL format stable so such a file can be built later. Annotations, if any, anchor to region
   ids, as CLUE anchors to data marks (§4.3).
5. Cheapest falsifiable test for (1): build two maps from one graph with different
   parameters; open a URL of map A on map B; the viewer must warn. Fails if it silently
   shows a different region under the same id.

**Safe claims and do-not-claim.** Safe: "CLUE links stories to the exploration states that
produced them and shares them as URLs"; "CLUE does not track data or application versions
(§7)". Do not claim: that Vistories improve reproducibility or communication for users
(never tested); that the design scales (open by the authors' account); details of the
published version beyond the preprint.

**Citation leads.** Stitz et al. KnowledgePearls TVCG 2019 (query over CLUE-style
provenance graphs); Lee et al. CG&A 2015 (storytelling process); Heer et al. graphical
histories 2008; Kreuseler et al. InfoVis 2004 (history mechanism); Wohlfart and Hauser
EuroVis 2007 (story from recorded volume interaction); Dunne et al. GraphTrail CHI 2012
(history for network exploration); Satyanarayan and Heer Ellipsis 2014; Caleydo trrack /
provenance libraries (later JKU work; search "trrack provenance library").

**Decision proposed.** experiment: adopt (1) and (2) now as cheap design decisions; defer
bookmarks/stories (4) to after 0.1; reject the action-replay provenance graph.

## greenberg-2008-harmful

```yaml
title: "Usability Evaluation Considered Harmful (Some of the Time)"
authors: Saul Greenberg, Bill Buxton
year: 2008
venue: CHI 2008 (Proceedings of the SIGCHI Conference on Human Factors in Computing Systems), pp. 111–120
doi: 10.1145/1357054.1357074
record: crossref:10.1145/1357054.1357074
fulltext: https://www.billbuxton.com/usabilityHarmful.pdf (second author's site; published layout)
local: /home/tux/graphlab/papers/r10-users/2008-greenberg-harmful.pdf sha256:3c01b22d7337877b3a0fbfb52cfa11906af69b22a4942c4a00b3bad6c0cb279d
read: full
read_parts: [abstract, all sections pp. 111–119, Figs. 1–2, footnotes]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [ledo-2018-toolkits]
```

**Problem and contract.** An essay, not a study. Claim: "the choice of evaluation
methodology – if any – must arise from and be appropriate for the actual problem or
research question under consideration" (p. 112, p. 119). It has no data of its own; the
numbers it cites are secondary.

**How it works.** Argument by cases. (a) Usability evaluation as weak science: studies are
existence proofs set up to favour the new technique; replications are rarely published
(p. 113). (b) Early designs are sketches; testing them as prototypes kills ideas and
leads to local hill climbing ("getting the design right" before "getting the right
design", Figs. 1–2, pp. 114–115). (c) Usability is not usefulness; methods such as
think-aloud, walkthroughs and heuristic evaluation look for problems, not benefits
(p. 115). (d) Innovations are adopted by a culture over time; a lab test with today's
users and tasks cannot predict that (Marconi, Memex, Sketchpad, NLS; pp. 116–117).

**Results, with their conditions.** Secondary figures only: Barkhuus and Rode's count of
CHI papers, about 70% quantitative and 25% qualitative empirical evaluations (p. 113);
Pinelle and Gutwin, about 1/3 of CSCW systems 1990–1998 not formally evaluated and about
1/4 evaluated in a real setting (p. 119). What to do (p. 118): use usability evaluation
only when the stage and question warrant it; use design critique, design rationale,
alternatives, case studies; for novel ideas existence proofs are fine, for modest
variations prefer risky hypothesis tests and publish data for replication. Footnote
(p. 119): dropping usability testing altogether would be just as wrong.

**Limits.** Opinion and historical anecdote; no evidence that critique or sketching leads
to better outcomes. The historical cases are survivors. Written for research culture at
CHI, not for a product team.

**Takeaways for Everygraph.**
- Two of its points apply to the plan: (1) heuristic evaluation and task sessions find
  problems and say nothing about usefulness (p. 115); m5-06 measures findability of a node,
  not whether the map helps an analyst understand a graph. Pair it with an open,
  usefulness-oriented check (`saraiya-2005-insight`, `wall-2019-value`). (2) Tests should be
  risky: the m5-06 tasks are chosen by the designers of the viewer. Add tasks the designers
  expect to be hard (e.g. two nodes in distant regions; a region whose label misleads).
  Where: m5-06 task list. Cost: a few task scripts.
- The essay supports treating agent sessions as formative critique of a still-changing
  viewer rather than as a gate with a pass rate: a pass/fail threshold on an early viewer
  measures problems, not value.
- The viewer is a modest variation of known designs (zoomable map, breadcrumbs, search),
  not a radical innovation, so the "usability evaluation is harmful" case is weak for it:
  usability testing with people is appropriate here, and the plan's post-0.1 study is the
  right kind.

**Safe claims and do-not-claim.** Safe: "usability evaluation measures problems, not
usefulness, and should match the question (Greenberg & Buxton 2008)". Do not cite it as
evidence that usability tests are unnecessary for a product viewer.

**Citation leads.** Olsen 2007 "Evaluating user interface systems research" (UIST; the
"usability trap"); Lieberman "The tyranny of evaluation"; Zhai's reply; Barkhuus & Rode
2007 (CHI evaluation counts); Tohidi et al. 2006 "Getting the right design and the design
right".

**Decision proposed.** adopt (as framing: keep agent sessions formative, add risky tasks
and a usefulness check; keep the study with people after 0.1).

## greshake-2023-injection

```yaml
title: "Not What You've Signed Up For: Compromising Real-World LLM-Integrated Applications with Indirect Prompt Injection"
authors: Kai Greshake, Sahar Abdelnabi, Shailesh Mishra, Christoph Endres, Thorsten Holz, Mario Fritz
year: 2023
venue: AISec '23 (16th ACM Workshop on Artificial Intelligence and Security, with CCS 2023)
doi: 10.1145/3605764.3623985
arxiv: 2302.12173
record: crossref:10.1145/3605764.3623985
fulltext: https://arxiv.org/pdf/2302.12173 (v2)
local: /home/tux/graphlab/papers/human-factors/2023-greshake-indirect-prompt-injection.pdf sha256:428e23e8c7e4f89310e113e38d082b3f65548a8b887188ebc536099061800e81
read: partial
read_parts: [abstract, §1, §2, §3 (injection methods, threat taxonomy, Fig. 2–3), §4 setup and key messages, §5 discussion and "mitigations" paragraphs; attack demonstrations §4.x and appendix prompts skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [debenedetti-2024-agentdojo, hou-2025-mcp]
```

**Problem and contract.** LLM applications that retrieve data (web pages, email, code,
documents) mix data and instructions in one context. The paper names this "indirect prompt
injection": an attacker who never talks to the model plants instructions in data the model
will retrieve. It gives a threat taxonomy and demonstrations.

**How it works.** Taxonomy (Fig. 2): injection methods (passive by retrieval, active such as
email, user-driven by copy-paste, hidden by multi-stage fetches, encoding, images); threats
(information gathering, fraud, intrusion, malware, manipulated content, availability).
Demonstrations against Bing Chat (GPT-4), code completion, and synthetic apps built on
text-davinci-003 (LangChain, ReAct) and gpt-4 (plain chat format with tool descriptions).
Tools in the synthetic apps: search, view the current page, read and send email, read
address book, a key-value memory (Fig. 8 persistence).

**Results, with their conditions.** All results are qualitative demonstrations. The authors
say quantifying success rate "can be challenging" in interactive sessions (§5). Their three
remarks: injected instructions steer the model; prompts that the chat interface filters are
not filtered when they arrive indirectly; the model keeps the injection over a session.
Bing Chat "seems to employ additional filtering on the input-output channels without
considering the model's external input" (§5).

**Limits.** No success rates, no counts of trials, no model comparison. 2023 models. Real
products (365 Copilot, ChatGPT plugins) were not tested. Defences are only discussed:
filtering retrieved inputs for instructions and an LLM supervisor that detects attacks. The
authors call a foolproof solution "hard to imagine" and say the efficacy of these defences
"still need[s] to be thoroughly investigated".

**Takeaways for Everygraph.**
- The threat model of m9-02 is right: node labels and properties of a user's graph (wallet
  tags, Telegram channel names, Nostr profiles) are attacker-written text that the agent
  will retrieve. Where: m9-02 data-exposure model. Cost: none to state.
- This paper does not show that any defence works. "Mark labels as untrusted" has no
  evidence here. For measured defences see debenedetti-2024-agentdojo.
- Exfiltration needs a channel. An MCP server that is read-only and has no network or file
  tools removes the "send email" class of harm from the server side; the agent host can
  still have other tools. Test: one injected label in the 30-question set (already planned).

**Safe claims and do-not-claim.** Safe: "retrieved data is an injection channel; labels in a
graph are attacker-controlled text (Greshake et al. 2023)". Do not claim it measured attack
rates or evaluated any defence.

**Citation leads.** Hines et al. 2024 spotlighting (arXiv 2403.14720); Perez and Ribeiro
2022 "Ignore previous prompt"; Kang et al. 2024 programmatic behavior of LLMs; Liu et al.
2023 formalizing prompt injection (arXiv 2310.12815).

**Decision proposed.** adopt (as the threat model already in m9-02), with the note that it
supports the threat only, not a defence.

## guerino-2025-gpt4oheuristic

```yaml
title: "Can GPT-4o Evaluate Usability Like Human Experts? A Comparative Study on Issue Identification in Heuristic Evaluation"
authors: Guilherme Guerino, Luiz Rodrigues, Bruna Capeleti, Rafael Ferreira Mello, André Freire, Luciana Zaina
year: 2025
venue: arXiv preprint (cs.HC); published version not found
arxiv: 2506.16345
record: arxiv:2506.16345
fulltext: https://arxiv.org/pdf/2506.16345 (v1)
local: /home/tux/graphlab/papers/r10-users/2025-guerino-gpt4o-heuristic.pdf sha256:61cb4486945ba6c0b4daefba6861fe40ebca8e35a989952b8f7722e1d0435482
read: full
read_parts: [abstract, §1–3 (method), §4 results, §5 takeaways]
retrieved: 2026-11-30
area: r10-users
cites: [duan-2024-uifeedback]
cited_by: []
```

**Problem and contract.** Does GPT-4o, given screenshots of a web system and a prompt
built on Nielsen's ten heuristics, find the usability issues that human experts find?

**How it works.** Screenshots of one Brazilian web system (mining data management) were
given to GPT-4o with a literature-based prompt. Its issues were compared with the 66
issues three HCI experts (two PhDs, one master's student) found earlier in a collaborative
heuristic evaluation of the same system. The authors classified GPT-4o's issues as
matching, new and valid, or false positive.

**Results, with their conditions.**
- Only 21.2% of the experts' issues were also found by GPT-4o (abstract, §4).
- GPT-4o found 27 issues the experts did not report.
- 24.3% of GPT-4o's issues were false positives: hallucinated elements or predicted
  problems that do not exist (§4).
- GPT-4o did better on "aesthetic and minimalist design" and "match between system and
  real world"; it did poorly on flexibility, user control and efficiency, the heuristics
  that need interaction (abstract).

**Limits.** One system, one model, one prompt; experts' list from an earlier study done as
a group; the input is static screenshots, so issues that appear only through interaction
are out of reach by design. Preprint, not peer reviewed as far as found.

**Takeaways for Everygraph.**
- Screenshot-only agent evaluation finds a small, different subset of what experts find,
  and is weakest on interaction heuristics (control, efficiency), which matter most for a
  zoomable map. With `duan-2024-uifeedback`, this argues that m5-06's agent sessions must
  act (drive the viewer through Playwright) and read the accessibility tree, not judge
  screenshots. Where: m5-06 acceptance, `design/DECISIONS.md` "Usability, accessibility and
  hardware checks". Cost: none beyond the session design. Test: compare a screenshot-only
  pass and an interactive pass on the same viewer states; count issues each finds that a
  reviewer accepts.
- A quarter of findings are false: every agent finding needs a second reader before it
  becomes an issue.

**Safe claims and do-not-claim.** Safe: "in one study GPT-4o found 21% of the experts'
issues from screenshots, with 24% false positives". Do not claim a general recall figure
for LLM heuristic evaluation; n = 1 system.

**Citation leads.** Their related work on LLM heuristic evaluation (Duan 2024; Zhong?);
2025–2026 follow-ups on multimodal heuristic evaluation.

**Decision proposed.** adopt (as a caution in the session protocol).

## guo-2024-lightrag

```yaml
title: "LightRAG: Simple and Fast Retrieval-Augmented Generation"
authors: Zirui Guo, Lianghao Xia, Yanhua Yu, Tu Ao, Chao Huang
year: 2024
venue: arXiv preprint (v3, 28 Apr 2025)
arxiv: 2410.05779
record: arxiv:2410.05779
fulltext: https://arxiv.org/abs/2410.05779 (v3)
local: /home/tux/graphlab/papers/human-factors/2024-guo-lightrag.pdf sha256:bd72eebf611df1366b251c16ce4eac7aac699e519783c586feb2c5c43899347a
read: partial
read_parts: [abstract, §3 method, §4.1–4.2 (Table 1), §4.5 cost (Fig. 2 / cost table), App. Table 4]
retrieved: 2026-11-30
area: r10-users
cites: [edge-2024-graphrag]
cited_by: [zhou-2025-graphrag]
```

**Problem and contract.** GraphRAG-quality answers without community reports: an
LLM-extracted entity graph with key-value text per node and edge, queried by low-level
(entity) and high-level (theme) keywords; incremental updates without a rebuild.

**How it works.** GPT-4o-mini extracts, profiles and dedupes entities and relations
(§3); retrieval matches query keywords to keys in a vector store and adds one-hop
neighbours. GPT-4o-mini also judges answers pairwise (§4.1).

**Results, with their conditions.** Vs GraphRAG, "overall" win rates are 52.0–54.8% on
three datasets and 49.6% on Mix (Table 1) — near level, judged by the same model family
that built the index. Retrieval cost on Legal: GraphRAG reads 610 level-2 reports ×
about 1,000 tokens = 610,000 tokens; LightRAG under 100 tokens and one call for keywords
(§4.5). Zhou et al. (zhou-2025-graphrag, Figs. 6–10) found GGraphRAG ahead of HLightRAG
on four of five datasets, LightRAG ahead on Mix: the self-reported lead did not hold.

**Limits.** Self-evaluation by LLM judge; no gold answers; no significance tests.

**Takeaways for Everygraph.** Confirms the cost side: per-query cost of reading all
community reports is the problem; selecting by key first fixes it. Supports m9-02's
search tool returning ids that then feed region cards. No other change.

**Safe claims and do-not-claim.** Safe: the 610,000-token GraphRAG retrieval example
(§4.5). Do not claim LightRAG beats GraphRAG in quality.

**Citation leads.** Zhou 2025 (independent re-run); MiniRAG, PathRAG follow-ups.

**Decision proposed.** monitor.

## hamalainen-2023-synthetic

```yaml
title: "Evaluating Large Language Models in Generating Synthetic HCI Research Data: a Case Study"
authors: Perttu Hämäläinen, Mikke Tavast, Anton Kunnari
year: 2023
venue: CHI 2023
doi: 10.1145/3544548.3580688
record: crossref:10.1145/3544548.3580688 (openalex:W4366549000)
fulltext: https://helda.helsinki.fi/server/api/core/bitstreams/a4875562-819f-4fdd-a898-8a091acf9209/content (open repository copy, CC BY)
local: /home/tux/graphlab/papers/r10-users/2023-hamalainen-synthetic.pdf sha256:cc4769cf775a613bc50ba44a0a3b9461bce0ae6d6717a8045ae1d4b9a1bcb161
read: full
read_parts: [abstract, §1–3, Experiment 1 (method, results, Table 3), Experiment 2 (Table 4), Experiment 3, §7 discussion]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [agnew-2024-illusion]
```

**Problem and contract.** Can GPT-3 produce open-ended questionnaire answers (here:
"describe experiencing a video game as art") that look like real participants' answers,
and do they carry the same content?

**How it works.** Real answers come from an earlier study (Bopp et al.). Experiment 1: 175
Prolific participants (after exclusions, about 155) judged 20 texts each as written by a
human or by AI. Experiment 2: coding of GPT-3 failure modes. Experiment 3: topic coding and
embedding-distribution comparison (Fréchet distance, precision and recall of coverage) of
real against synthetic answers.

**Results, with their conditions.**
- Human texts were recognised as human 54.45% of the time (95% CI 51.97–56.93); GPT-3
  texts were recognised as AI only 40.45% (95% CI 38.01–42.89): judges took GPT-3 texts as
  *more* human than human texts (Experiment 1).
- Failure modes in synthetic answers include rambling (27.5%), dodging the question
  (20.5%), incomplete answers (15.2%) (Table 4).
- Similar topics appear in both sets, but GPT-3's answers are "considerably less diverse"
  (for example most named the same game, the "Journey bias"), and some topics appear only
  in the synthetic set (§7).
- Authors' conclusion: synthetic data can help ideate and pilot; "any findings must
  obviously always be validated with real data" (abstract).

**Limits.** One topic, one model (GPT-3), text answers only; no behavioural task.

**Takeaways for Everygraph.**
- Fluent, plausible agent reports are not evidence: people could not tell them from real
  ones, yet the content was narrower. An agent session report on Everygraph's viewer will
  read convincingly; its plausibility says nothing about coverage. Where: the formative-only
  rule of `design/DECISIONS.md` "Usability, accessibility and hardware checks" and H4.
- The "less diverse" finding argues for varying the agent runs (different models, prompts,
  task orders) and reporting the union of findings, not a mean success rate.

**Safe claims and do-not-claim.** Safe: "LLM-generated participant data was judged more
human-like than real data but was less diverse (Hämäläinen et al. 2023)". Do not claim it
says anything about task performance or interaction.

**Citation leads.** Argyle et al. 2023 ("Out of one, many"); Aher et al. 2023; Park et al.
2022 social simulacra; later work on LLM persona diversity.

**Decision proposed.** adopt (as evidence for the formative-only rule).

## harrison-2007-progressbars

```yaml
title: Rethinking the progress bar
authors: Chris Harrison, Brian Amento, Stacey Kuznetsov, Robert Bell
year: 2007
venue: UIST 2007
doi: 10.1145/1294211.1294231
record: crossref:10.1145/1294211.1294231
fulltext: https://www.chrisharrison.net/projects/progressbars/ProgBarHarrison.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2007-harrison-progressbar.pdf sha256:2967eba85a8306b73b403a2ddd96ade16518285ddb6fcd7f3e57a8985bcb30e6
read: full
read_parts: [whole paper (4 pages), Table 2, Fig. 3]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**What it is.** 22 participants compared pairs of 5-second progress bars of equal duration
but different progress functions (linear, accelerating, decelerating, with pauses), 990
paired comparisons. Bars with pauses were perceived as slower; accelerating progress was
perceived as faster; and participants tended to prefer whichever bar they saw first (38% vs
26%, 36% no preference). The authors suggest shaping progress (and ordering phases) so
that a process looks faster.

**Limits.** 5-second synthetic bars, no real task, no cost of being misled.

**Takeaways for Everygraph.** The suggestion to *shape* progress to look faster conflicts
with `docs/ux-contract.md` § 4.4 (G-5 to G-9: the percentage is the true done/total, the
time left comes from the observed rate, no time left during convergence). Keep the
contract: honesty is a product promise. What can be used honestly: pauses are what feel
slow, so a phase whose count does not move (a long sort, a sync) should still show that
work goes on (the rate, or a pass counter), which § 4.4 already allows. No change proposed.

**Safe claims and do-not-claim.** Safe: "pauses make a progress bar feel slower (Harrison
et al. 2007)". Do not use it to justify non-linear or invented progress.

**Citation leads.** Myers 1985 (percent-done indicators); Harrison et al. 2010 "Faster
progress bars".

**Decision proposed.** reject the manipulation; monitor.

## hay-2008-resisting

```yaml
title: Resisting structural re-identification in anonymized social networks
authors: Michael Hay, Gerome Miklau, David Jensen, Don Towsley, Philipp Weis
year: 2008
venue: PVLDB 1(1), VLDB 2008
doi: 10.14778/1453856.1453873
record: openalex:W2124849257
fulltext: https://scholarworks.umass.edu/bitstreams/e4846f9d-1df0-470a-b02a-66fc77cefa18/download (UMass ScholarWorks)
local: /home/tux/graphlab/papers/r10-users/2008-hay-resisting.pdf sha256:565852b8687a1daff75c5b10f2a4e395e16323b169c5c2eb964b22d8ff52edba
read: full
read_parts: [§1–8, Table 1, Fig. 1–4, Fig. 8 caption, Prop. 1–2, Def. 1–3, Thm 3]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore, liu-2008-identity]
cited_by: [ji-2017-survey, wang-2019-graphprotector, liu-2008-identity]
```

**Problem and contract.** How much does the structure around a node identify it in a naively
anonymized graph (ids replaced by random ones), and how to publish a graph that resists this.
Adversary knowledge is local structure of a target: vertex refinement queries H_i (H1 = degree,
H2 = multiset of neighbour degrees, ...; closed world), subgraph queries (k edge facts; open
world), hub fingerprints (distances to known hubs). Risk measure: candidate set size.

**How it works.** (1) Measures candidate sets on three small real graphs (Table 1: Hep-Th 2,510
nodes / 4,737 edges; Enron 111 / 287; Net-trace 4,213 / 5,507). (2) Proposes **graph
generalization** (§6): partition the nodes, publish only each partition's size and the edge
count d(X,Y) inside and between partitions ("supernodes" and "superedges", Def. 3). The analyst
samples graphs uniformly from the possible worlds W(G) consistent with these counts. Partitions
must have at least k nodes; the partition is chosen by simulated annealing to maximise
likelihood (§6.3), O(n^2) total.

**Results, with their conditions.** Table 1: fraction re-identified (candidate set of 1) under
H1 / H2 is 0.002 / 0.404 (Hep-Th), 0.027 / 0.739 (Enron), 0.006 / 0.111 (Net-trace): degree alone
identifies few nodes, degree of neighbours identifies many. Hubs are distinctive but do not
re-identify many neighbours (§1 contributions). Thm 3: in power-law random graphs H_i classes stay
Θ(n) — sparse random structure protects; real graphs do not behave like this. §6.2: because only
counts per partition are published, "it is never possible for the adversary to distinguish
between individuals in a partition", so cand(x) ≥ k for any structural adversary; partition
membership itself can be bounded through min/max feasible degrees. Fig. 8: at k = 10 sampled
graphs keep degree, path length, transitivity, resilience and infection curves close to the
original; distortion grows slowly with k (read from the figure, no table).

**Limits.** Graphs of at most 4,213 nodes; runtime O(n^2), "a few hours" for Net-trace (§6.3).
The guarantee is for identity only, for a single release, and assumes the published counts are
the only output. It says nothing about edge disclosure inside a block: when d(X,Y) is 0 or
|X||Y| (or d(X,X) is 0 or |X|(|X|−1)/2) the block has one possible world and every pair in it
is known. Active attacks (Backstrom) are excluded (§7). Utility judged by eye from figures.

**Takeaways for Everygraph.**
- A `reveal="summary"` map as specified in `docs/spec/egmap.md` § 7 (no node records, region
  sizes, `internal`, `volume`, sibling pair weights) **is a Hay-style generalized graph over the
  leaf regions, plus coarser sums of it.** Every number in it is a sum of leaf-level d(X,Y) and
  sizes, so it holds no more than the leaf generalization. Hay § 6.2 then supports one claim:
  with every leaf region (including `aggregate` and `other`) of at least k nodes, structure in the
  file cannot narrow a person below k candidates. Where: m5-15 acceptance and the
  DECISIONS row. Cost: none beyond m5-15. Test: for every leaf, nodes ≥ k; no field below
  region level.
- m5-15's reconstruction test should also flag **degenerate blocks** (density 0 or 1 inside a
  region or between two siblings, and small regions with `2·internal = volume`), because Hay's
  guarantee does not cover them: they disclose every pair. Cheap: one pass over the region table
  and matrices. Option: merge such blocks or round their weights; at minimum report them.
- Hay's partition is chosen for privacy; ours is Leiden's. That is fine for the k bound, but
  the k bound must be enforced after the fact by merging (m5-15), which is what the plan says.

**Safe claims and do-not-claim.** Safe: "a summary map shows groups of at least k nodes and
exact counts between them; from the file alone, structure cannot single out a node among fewer
than k" (single release, k enforced on every leaf). Do not claim: "anonymized", "private",
"no relationship can be inferred", or anything about several releases.

**Citation leads.** Zhou & Pei (k-neighbourhood anonymity, ref. [31]); Zheleva et al. (link
disclosure, ref. [30]); Ying & Wu (randomization, ref. [29]); Korolova et al. (neighbourhood views,
ref. [16]); the authors' earlier technical report (ref. [14]).

**Decision proposed.** adopt — as the formal basis and the limit of the m5-15 claim.

## hay-2010-consistency

```yaml
title: Boosting the accuracy of differentially private histograms through consistency
authors: Michael Hay, Vibhor Rastogi, Gerome Miklau, Dan Suciu
year: 2010
venue: PVLDB 3(1–2):1021–1032
doi: 10.14778/1920841.1920970
record: crossref:10.14778/1920841.1920970
fulltext: https://arxiv.org/abs/0904.0942
local: /home/tux/graphlab/papers/human-factors/2010-hay-dp-histograms-consistency.pdf sha256:2bcf96c7336408f56a803bad8cd3ea3b648154367f3c0ad55c22ed7ef6a1f604
read: partial
read_parts: [§1, §3 (unattributed histograms, Thm 2), §4 (hierarchical query H, Prop. 4, Thm 3–4), §5 opening; the extracted text has overlapping layers, so some formulas were unreadable]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [kuo-2018-countofcounts, boninsegna-2025-topdown]
```

**Problem and contract.** DP answers to many related counts are noisy and inconsistent (a total
differs from the sum of its parts). Post-process the noisy answers to the most likely consistent
ones; post-processing costs no privacy.

**How it works.** Universal histogram: ask for every interval of a k-ary tree over the domain
(query H). Prop. 4: sensitivity of H is the tree height ℓ, so each count gets Laplace(ℓ/ε)
noise. A two-pass closed-form least-squares estimate (up from leaves, then down from the root)
makes every parent equal to the sum of its children (Thm 3). For unattributed histograms (sorted
counts such as a degree sequence) isotonic regression restores order (Thm 2).

**Results, with their conditions.** Thm 4: the consistent estimate is the best linear unbiased
one and its range-query error is O(ℓ³/ε²); Thm 2: degree-sequence error drops from Θ(n/ε²) to
O(d log³n/ε²) with d distinct values. Experiments on NetTrace, a social network and search logs
(figures; not re-read numerically here).

**Limits.** The tree is over a public domain; edge- or record-level DP; graph use is limited to
degree sequences.

**Takeaways for Everygraph.** For m9-12: consistency post-processing gives a DP map where every
parent equals its children's sum, the property the viewer and the caption rely on. The height
of the tree multiplies the noise: Everygraph's capped tree (≤ 64 children, a few levels deep on
lj) keeps ℓ small, which helps. Node counts per region have sensitivity ℓ under adding one node;
`internal`, `volume` and pair weights change by the node's degree, so node-level DP needs degree
bounding first.

**Safe claims and do-not-claim.** Safe: "consistent DP hierarchical counts are possible and more
accurate than naive noise". Do not claim it solves a data-dependent hierarchy.

**Citation leads.** Qardaji et al. (near-optimal fan-out, cited in kuo-2018-countofcounts); Kuo et al. 2018.

**Decision proposed.** monitor (input to m9-12).

## heer-2008-collaborative

```yaml
title: "Design Considerations for Collaborative Visual Analytics"
authors: Jeffrey Heer, Maneesh Agrawala
year: 2008
venue: Information Visualization 7(1):49–62 (extended from VAST 2007)
doi: 10.1057/palgrave.ivs.9500167
record: crossref:10.1057/palgrave.ivs.9500167
fulltext: https://idl.cs.washington.edu/files/2008-DesignCollabVis-IVS.pdf (author group copy)
local: /home/tux/graphlab/papers/r10-users/2008-heer-collaborative.pdf sha256:0cfdcd76d7f47d177b4b70d9c3a37908c4ac1d0e2b7290d5a85cd3c44b5eb0f1
read: full
read_parts: [all sections (unnumbered), Table 1, Fig. 1–5 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Design considerations for *asynchronous* collaboration around
visualizations, drawn from social psychology, CSCW and early web systems (sense.us, Many
Eyes, Swivel, Spotfire Posters, Wikimapia; Fig. 1). Seven areas: division of work; common
ground and awareness; reference and deixis; incentives; identity and reputation; group
dynamics; consensus. Summary in Table 1. A position paper: no new study.
(The VAST 2007 conference version is cited by shrinivasan-2008-aruvi; this is the journal version.)

**How it works.** Literature argument. The parts that bear on history, annotation and sharing:
- Common ground: collaborators must see the same view. "At minimum, the ability to easily
  pass around pointers (e.g., URLs) to specific views is indispensable", so a tool must
  "explicitly represent and export their internal state space".
- Discussion models: independent (text links to view), embedded (marker in view), and
  doubly linked (comments link to a state and appear when that state is visited). The
  benefit of doubly linked commentary is stated as a hypothesis, not tested.
- Graphical annotation: freeform marks persist over pan and zoom but "may become
  meaningless" after filtering or drill-down unless tied to data. Recommends data-aware
  annotation (selections as tuples or queries) that can be re-shown in other views (Fig. 5).
- Selections should be part of the shared state (Brushing and dynamic queries).
- Artifact histories and notifications for coordination (Awareness).
- Presentation: tools should let users build and *export* stories from saved views;
  sense.us and GeoTime Stories could not export them.

**Results, with their conditions.** No own data. Second-hand evidence it cites:
- Willett et al. (Scented Widgets): in a controlled experiment, comment and visitation
  cues increased revisits to others' states; visitation cues gave more unique discoveries
  on unfamiliar data, but rates equalized over later trials (Awareness section).
- Benbunan-Fich et al.: asynchronous groups produced broader discussions and more complete
  reports than face-to-face (Introduction).
- Observation of existing sites: the longest discussions happen around screenshots posted
  on external blogs (Group management).
- Content analysis of sense.us: comments were mainly observations, questions, hypotheses
  (Consensus).
No sample sizes are given for these in this paper.

**Limits.** Design guidance, not evidence; the key hypotheses (doubly linked comments,
data-aware annotations) are explicitly untested. Context is public web sites of 2007 and
intelligence analysis; Everygraph's sharing is mostly file and link based, often with one
author and passive readers.

**Takeaways for Everygraph.**
1. m5-06's URL state is the minimum this paper asks for. Make sure the selection is in the
   URL (it is, per m5-06) and that the URL is the thing every export carries.
2. If annotations come (after 0.1), anchor them to region ids and node ids, not to screen
   positions: zoom, colour-mode change and re-layout would break pixel anchors. Region ids
   must then be stable across rebuilds, or the note must say which map build it belongs to
   (graph digest + map parameters in `.egmap`, `docs/spec/egmap.md` § 2.2). Where: a
   decision row in `design/DECISIONS.md` before any annotation work. Cost: design only now.
3. Since discussion happens outside the tool (blogs, email), export with a link back beats
   in-tool comments. Everygraph has no server and lists no desktop app before m9-06
   (`docs/api-sketch.md` § 8); so no comment system, only good exports. Cost: small.
4. Cheapest falsifiable test for (2): rebuild a map with the same graph and parameters and
   check region ids are identical (determinism test); rebuild with a different seed or
   resolution and check the viewer flags notes or links made for the old build. Fails if
   a note silently points at a different region.

**Safe claims and do-not-claim.** Safe: "Heer and Agrawala (2008) argue that sharing
pointers (URLs) to specific views is the minimum support for collaboration, and that
annotations tied to data survive view changes better than freeform marks". Do not claim:
that these were shown to improve collaboration; any numbers.

**Citation leads.** Heer, Viégas, Wattenberg CHI 2007 (sense.us, usage observations);
Willett, Heer, Agrawala InfoVis 2007 (Scented Widgets, controlled study); Viégas et al.
Many Eyes 2007; Willett et al. CommentSpace CHI 2011; Wattenberg and Kriss 2006; Mahyar and
Tory 2014 (communication in collaborative sensemaking).

**Decision proposed.** adopt (1) and (3) as design principles; defer (2) to the annotation
work after 0.1 but record the anchoring rule now.

## heer-2008-histories

```yaml
title: "Graphical Histories for Visualization: Supporting Analysis, Communication, and Evaluation"
authors: Jeffrey Heer, Jock D. Mackinlay, Chris Stolte, Maneesh Agrawala
year: 2008
venue: IEEE InfoVis 2008 (IEEE TVCG 14(6))
doi: 10.1109/TVCG.2008.137
record: crossref:10.1109/tvcg.2008.137
fulltext: https://idl.cs.washington.edu/files/2008-GraphicalHistories-InfoVis.pdf
local: /home/tux/graphlab/papers/r10-users/2008-heer-histories.pdf sha256:7583db13375e77246e8ca4384b1a721644c00b0fa2964f95f33881b34ebe4fc7
read: full
read_parts: [§1–5, Table 1, Figs. 1–10]
retrieved: 2026-11-30
area: r10-users
cites: []   # cites a VisTrails workshop paper (Callahan et al., "Managing the evolution of dataflows"), not the SIGMOD demo
cited_by: [cutler-2020-trrack]
```

**Problem and contract.** What history mechanism should a visualization tool have, and how
should it look? The paper gives a design space (§2), a design study in Tableau (§3), and an
analysis of usage logs (§4). It assumes a tool whose whole view is a declarative state (a
VizQL statement), which makes state-based history cheap.

**How it works.**
- Design space (§2): history of *states*, *actions*, or both; organization as stack, timeline
  or branching tree; grouping (hierarchical command objects); local vs global history;
  presentation as text, thumbnails (about 120 px, after a web-browsing study cited as [15]),
  comic strip or tree; operations: navigation, editing, metadata and annotation, search and
  filter, export. §2.1.1 notes that identical views can come from different parameters, and
  that a data-driven state depends on the data, so a history must either update with the data
  or keep an extract.
- Tableau design (§3): hybrid model, each item stores the full VizQL state plus an action
  label from a five-category taxonomy (shelf, data, analysis, worksheet, formatting). Branching
  per worksheet; a comic strip with branches inline, at the bottom, hideable. Four modes:
  worksheets, worksheet history, all histories, bookmarks. Right-click bookmark or text note.
  Filter history by data field and chart type (indexing VizQL). Export selected states as a
  Tableau file, images, or PowerPoint slides.
- Scaling (§3.4): **undo-as-delete** (an undone state leaves the display unless redone;
  bookmarking or annotating protects it) and **chunking** rules (formatting runs; sort/filter
  within 30 s; shelf actions within 5 s; long pauses or a bookmark break a chunk).

**Results, with their conditions.**
- Logs from a Tableau build with the history *model* but **without the graphical history
  interface**: 36 users (9 Tableau employees, 27 customers), 20,192 actions, median 350 per
  user; 17,401 visual history items (§4.3).
- Undo 1,023 vs redo 82: undo about 12.5 times more common than redo (§4.3.1).
- Formatting is 23.8% of actions, and 73.6% of formatting actions are followed by another (§4.3.2).
- Table 1: the culling rules would remove or merge 10,740 of 17,401 items (61.7%):
  undo-as-delete 941 (5.4%), formatting chunks 4,139 (23.8%), filter/sort chunks 1,432 (8.2%),
  shelf chunks 4,228 (24.3%). The authors say this is an estimate from logs, without manual
  deletion, bookmarks or notes.
- ShowMe: 560 mark-type changes among 8,248 shelf changes (6.8%) (§4.3.3).

**Limits.** The graphical history interface itself was **never evaluated with users**: no
study of whether people use it, find past states faster, or communicate better. All numbers
come from logs of a build without that interface. 36 self-selected users, no task control.
The undo/redo ratio supports "undone states are rarely revisited" only for Tableau's undo; it
does not show how often analysts would revisit a *branch*. Chunking rules are hand-made for
Tableau (the authors say so, §5).

**Takeaways for Everygraph.**
1. *The viewer's state is small and declarative*, like VizQL: position, zoom, selection, colour
   mode, time window (m5-06 URL state). A state-based history is then nearly free: a list of
   URL states. **Minimal design:** make each *meaningful* view change (select, fly-to, colour
   mode, time window, level change; not every pan/zoom frame) push a browser history entry, so
   the browser's Back and Forward are undo and redo, and a link is a bookmark. Chunk pan/zoom
   (replace, not push) as Heer chunks formatting. Cost: small in m5-06; risk: a noisy Back
   button if chunking is wrong. Where: m5-06 scope line "URL state" (add "Back returns to the
   previous selection or view; pan and zoom within a view do not add entries").
2. *Undo-as-delete argues against a branching history tree in 0.1.* Redo is rare (82 of 1,105).
   A linear back stack covers the common case; a tree view is not justified by this evidence.
3. *Bookmarks and notes are the cheap metadata.* A named bookmark is a URL state with a label.
   That is enough for "project files remembering views and annotations" (m9-06): a JSON list
   of `{label, note, url_state}` beside the `.egmap`. Defer to m9-06; do not build in 0.1.
4. *Export of selected states to images* is what Tableau shipped for communication. m5-06
   already has PNG/SVG export with caption and scale; adding the URL (or a short state text)
   to the caption makes an exported figure traceable to its view. Cost: one line of text.
5. *History depends on the data* (§2.1.1). A URL state for a map is valid only for that map
   file. Put a short map identifier (e.g. the first hex digits of a hash of the map file's
   arrays) in the URL state so a link opened against another map says so instead of showing
   a wrong selection. Test: open a link made on map A against map B; the viewer must warn.
- Cheapest falsifiable test for 1: in the agent-driven m5-06 sessions, add a task "go back to
  the region you inspected two steps ago"; success rate with and without pushed history entries.

**Safe claims and do-not-claim.** Safe: "In Tableau logs of 36 users, undo was 12.5 times more
frequent than redo (Heer et al. 2008, §4.3.1)"; "a design space for history tools". Do not
claim that graphical histories were shown to help analysts: the paper has no user evaluation
of the interface.

**Citation leads.** Kurlander and Feiner 1988 (editable graphical histories, chunking);
Jankun-Kelly, Ma, Gertz 2007 (parameter-state model of visualization exploration); Kaasten,
Greenberg, Edwards 2002 (thumbnail size for revisitation, the 120 px source); Shipman and
Hsieh 2000 (quick undo is a delete); Card et al. 2001 (web behavior graphs).

**Decision proposed.** adopt — a linear, URL-backed back/forward history with chunked
pan/zoom in m5-06; defer bookmarks with notes to m9-06; reject a branching history view for 0.1.

## hertzum-2001-evaluatoreffect

```yaml
title: "The Evaluator Effect: A Chilling Fact About Usability Evaluation Methods"
authors: Morten Hertzum, Niels Ebbe Jacobsen
year: 2001
venue: International Journal of Human-Computer Interaction 13(4), 421–443 (reprinted as 15(1), 183–204, 2003)
doi: 10.1207/S15327590IJHC1304_05
record: crossref:10.1207/s15327590ijhc1304_05
fulltext: http://mortenhertzum.dk/publ/IJHCI2001.pdf (first author's preprint)
local: /home/tux/graphlab/papers/r10-users/2001-hertzum-evaluatoreffect.pdf sha256:0faa264da3e4431dfe459ad183f2562213768e99f5f198bd27ecc861b2a9982a
read: full
read_parts: [abstract, §1–6, Eqs. 1–3, Table 1 (preprint p. 16), Table 2 (p. 8), Fig. 1 (p. 11), references]
retrieved: 2026-11-30
area: r10-users
cites: [nielsen-1993-model]
cited_by: []
```

**Problem and contract.** Do evaluators who apply the same usability evaluation method
(UEM) to the same system find the same problems? Three methods: cognitive walkthrough
(CW), heuristic evaluation (HE, with Nielsen's ten heuristics, §2.2) and thinking-aloud
tests (TA). The paper measures reliability only, not validity (§1).

**How it works.** A review of eleven studies (18 experiments), some re-analysed from raw
data the original authors gave (§4). Two measures (§3): the detection rate (average share
of the group's problems one evaluator finds; its floor is 1/n and it is inflated when the
group misses problems) and the any-two agreement (|Pi ∩ Pj| / |Pi ∪ Pj| over all pairs),
which the authors prefer.

**Results, with their conditions.**
- Any-two agreement ranged from 5% to 65% across studies (abstract; Table 1, p. 16). For
  HE: 26% and 45% (Nielsen & Molich 1990, CS students and 77 professionals), 33% (19
  usability specialists, Nielsen 1992), 5–9% (Connell & Hammond 1999). For TA: 42% (4 HCI
  researchers analysing the same 4 videotaped users, Jacobsen et al. 1998), 6–7% across
  usability labs (Molich et al. 1998, 1999).
- Single-evaluator detection rate for HE: 20–60% of the group's problems; the highest
  (60%) for 14 "double specialists" (Table 1).
- Severe problems are not found more reliably: 4 of 14 experiments showed a clearly
  higher detection rate for severe problems, 10 showed largely none (§4.3).
- Severity ratings agree poorly: mean Spearman between two evaluators 0.31 (CW, 6
  raters), 0.24 (HE, 11 specialists), 0.23 (TA, 4 researchers); any-two agreement on the
  set of severe problems 28% and 20% (Table 2, p. 8). No problem was rated severe by all.
- In TA, adding evaluators adds problems at a rate comparable to adding users: after four
  users, +42% problems from one to two evaluators, +20% from two to three, +13% from
  three to four (Fig. 1, p. 11). One evaluator on four users found 48 problems on average;
  four evaluators together 93. Rule of thumb from that one study: problems found ≈
  C·√(evaluators × users) (Eq. 3, p. 10; the authors warn it rests on 4 users × 4
  evaluators).
- Causes proposed: vague goal analysis (task choice), vague procedures (anchoring: the
  evaluator substitutes self for the user), vague problem criteria (§5). Advice: explicit
  goals and task coverage, at least two evaluators in critical evaluations, explicit
  problem criteria (§6.2).

**Limits.** A narrative review; studies differ in what was counted as one "problem"
(merging rules change the rates, §4.2), in tasks, and in evaluators; most HE evaluators
were students. Studies are from 1990–1999 on simple systems (voice response, banking,
library web pages). No study of visualization or exploratory tools. Validity (are the
problems real?) is open (§6.1).

**Takeaways for Everygraph.**
- "A heuristic evaluation (Nielsen's ten heuristics)" by one evaluator is the least
  reliable form of the least formal method. In the m5-06 sessions, one Claude model
  plays every persona and also judges: it is one evaluator repeated, not five. Expect
  correlated blind spots, so five sessions do not buy the coverage that five independent
  evaluators would (my inference; the paper has no LLM data). Where: m5-06 acceptance;
  DECISIONS row "Usability, accessibility and hardware checks".
- Cheap remedies the paper supports: (1) fix the goal and the task list in advance and
  check coverage of the viewer's functions (§5.1); (2) state problem criteria before the
  sessions (e.g. "the task needed more than N extra actions", "wrong answer reported as
  right"), (§5.3); (3) have two independent evaluators of the session logs — for example
  a second model family, or the owner reading a sample — and report the any-two
  agreement, not only the merged list (§3, §6.2).
- Severity ratings from one evaluator are unreliable (Table 2): do not rank which agent
  finding to fix by the agent's own severity label alone.
- Falsifiable test: run the HE twice with two different evaluator setups on the same
  recorded sessions; if any-two agreement is under about 30%, the single-pass HE list is
  not a stable acceptance artefact.

**Safe claims and do-not-claim.** Safe: "different evaluators using the same method find
markedly different problem sets; average any-two agreement 5–65% across eleven studies
(Hertzum & Jacobsen 2001, Table 1)". Do not claim that a heuristic evaluation, by people
or by an agent, lists all or most problems of the viewer, or that an agent's severity
ranking is meaningful.

**Citation leads.** Jacobsen, Hertzum & John 1998 (HFES) evaluator effect in TA; Lewis
2001 "Evaluation of procedures for adjusting problem-discovery rates estimated from small
samples" (same IJHCI issue); Molich's CUE studies (comparative usability evaluation);
Gray & Salzman 1998 "Damaged merchandise?"; Hertzum's later work on the evaluator effect
in usability tests (Hertzum 2016 JUS "Too early? Too much talking? Too many problems?").

**Decision proposed.** adopt: keep HE as formative, add explicit task coverage and problem
criteria, and use two independent evaluators of the logs with their agreement reported.

## hograefer-2020-maplike

```yaml
title: The state of the art in map-like visualization
authors: Marius Hogräfer, Magnus Heitzler, Hans-Jörg Schulz
year: 2020
venue: Computer Graphics Forum 39(3), 647–674 (EuroVis 2020 STAR)
doi: 10.1111/cgf.14031
record: openalex:W3042697744
fulltext: https://diglib.eg.org/bitstreams/d20b2905-26dd-45b6-bf26-9fbcb4a1ac3c/download (Eurographics Digital Library)
local: /home/tux/graphlab/papers/r10-users/2020-hograefer-maplike.pdf sha256:8e35dc853d64c1f3218dc8ae0313e4c972cbedc97061b590d50eb32aef041e77
read: partial
read_parts: [abstract, §1, §3.1 intro and §3.1.1, §4.1 (tasks, assessing distances, tracing paths), §5.2 excerpt, §5.3 (evaluating map-like visualization), §6]
retrieved: 2026-11-30
area: r10-users
cites: [montello-2003-firstlaw, fabrikant-2004-network, fabrikant-2006-regions, wattenberg-2016-tsne]
cited_by: []
```

**Scope note.** r4-maps has no card for this work (checked 2026-11-30). Read only for what it
says about the map metaphor's effect on users, per the brief; the classification of techniques
is r4-maps' ground.

**Problem and contract.** A survey and classification of "map-like" visualizations: imitation
(abstract data made to look like a map) and schematization (maps simplified toward diagrams),
each over point, line, area and field elements.

**How it works.** Literature survey plus an interview study on what makes something "map-like"
(§2, not read in detail).

**Results, with their conditions (user-effect parts only).**
- Map-likeness is used to borrow map-reading skills, mainly "people's ability to interpret
  spatial relations between map elements as a measure of similarity" (§1); imitation therefore
  requires positions with a meaningful distance (§3.1).
- "Every technique introduces errors into the final image"; the survey suggests encoding the true
  data distance explicitly next to spatial proximity (§4.1.3, citing Skupin 2002).
- Evidence on user benefit is thin and mixed: Tory et al. found area-based imitation worse than
  points for some tasks and density plots hindering recall (§5.3); Alper et al. found a grid
  overlay gave no significant improvement (§5.2). "Structured, generalizable evaluations of
  map-like visualizations are still lacking … unclear … from what point it may in fact be
  detrimental" (§5.3).
- Risk named in §6: "driving the map imitation too far … could also lead the user to draw false
  conclusions based on misinterpretations of the map symbolism".

**Limits.** Survey; the user-effect evidence is cited, not assessed; I did not read §3.1.2–§3.2
or the interview study.

**Takeaways for Everygraph.**
- *The more map-like the view, the more map rules users apply* — including "near = related" and
  "same colour = same kind". Cells are more map-like than Bubbles. This is a better argument for
  keeping Bubbles as default than the shared-border one (see fabrikant-2006-regions).
- *Explicit encoding of true relation beside position* is exactly the Connections matrix and the
  outline tick; the survey supports keeping them one click away.

**Safe claims and do-not-claim.** Safe: "a 2020 survey found no structured evaluation showing
when map-likeness helps or harms". Do not cite as evidence of a specific effect.

**Citation leads.** Tory, Sprague, Wu, So, Munzner 2007 (points vs landscapes, InfoVis);
Tory, Swindells, Dreezer 2009 (dot vs landscape spatializations and visual memory, TVCG);
Alper et al. 2014 (grid for node-link navigation); Skupin 2002 (explicit distance encoding).

**Decision proposed.** monitor.

## holter-2026-uxcascade

```yaml
title: "UXCascade: Scalable Usability Testing with Simulated User Agents"
authors: Steffen Holter, Eunyee Koh, Mustafa Doga Dogan, Gromit Yeuk-Yin Chan
year: 2026
venue: UIST 2026
arxiv: 2601.15777
record: datacite:10.48550/arXiv.2601.15777
fulltext: https://arxiv.org/pdf/2601.15777 (v2, 2026-08-11)
local: /home/tux/graphlab/papers/r10-users/2026-uxcascade.pdf sha256:d349e086913004639ddd2ae79797eee7d4d84a79358a2a88f3619d86ec6312d9
read: partial
read_parts: [abstract, §1, §6 user study (set-up, results, agent coverage of seeded issues, Table 1, Fig. 5–6), §7 discussion, §8 limitations]
retrieved: 2026-11-30
area: r10-users
cites: [lu-2025-uxagent]
cited_by: []
```

**Problem and contract.** A tool that runs many persona-driven browser agents on a website,
then structures their findings (goals → traits → issues) for UX practitioners to review
and fix.

**How it works.** 32 agents (4 binary traits) browse a prototype shop with 17 seeded issues
(usability, engagement, WCAG-derived). Study: 8 UX practitioners, within subjects,
UXCascade vs a report from a formative human study (n = 10) on the same site.

**Results, with their conditions.**
- Issues found per practitioner: UXCascade 2.875 ± 0.835, human report 2.625 ± 0.916;
  Wilcoxon W = 6, p = .813, with a strong order effect (§6.2, Fig. 5).
- Coverage of the 17 seeded issues: agents 9, the human-study report 11. Humans were
  stronger on discovery and interaction issues (5 of 7 vs 2 of 7); agents matched or beat
  them on communication and visual consistency. Each found issues the other missed
  (Fig. 6, §6.2).
- Limits by the authors (§8): agents showed "significantly lower variability in clicks and
  elements explored" than people in pilot comparisons; the browser agent "consistently
  struggles with visual perception and reasoning".

**Limits.** n = 8; one site; seeded issues defined by the authors; permissive matching of
agent issues to seeds.

**Takeaways for Everygraph.** On a GUI, agents found about half of the seeded problems and
missed most discovery and interaction problems, the kind a zoomable map is full of. This
is consistent with `guerino-2025-gpt4oheuristic` and `duan-2024-uifeedback`. Agent sessions
complement, and do not replace, even a small human study. A seeded-defect check is cheap
for Everygraph: plant known problems in a copy of the viewer (a missing focus ring, an
off-by-one count in the caption, a trap in Esc handling) and count how many the agent
sessions find. Where: m5-06, m5-11 (as a calibration of the agent harness). Cost: small.

**Safe claims and do-not-claim.** Safe: "simulated user agents found 9 of 17 seeded issues,
fewer than a 10-person study's report, and fewer interaction issues (Holter et al. 2026)".
Do not claim parity with people.

**Citation leads.** UXAgent (lu-2025-uxagent); WebArena; agentic-shopper systems cited in §6.

**Decision proposed.** adopt (seeded-defect calibration of the agent sessions).

## hou-2025-mcp

```yaml
title: "Model Context Protocol (MCP): Landscape, Security Threats, and Future Research Directions"
authors: Xinyi Hou, Yanjie Zhao, Shenao Wang, Haoyu Wang
year: 2025
venue: arXiv preprint (v3, 7 Oct 2025); self-described survey / vision paper, no venue stated
arxiv: 2503.23278
record: arxiv:2503.23278
fulltext: https://arxiv.org/pdf/2503.23278 (v3)
local: /home/tux/graphlab/papers/r10-users/2025-hou-mcp.pdf sha256:3946b0277ee5ab77c8abef247a18a6bda59af1c62cc7f271eca050501813de56
read: partial
read_parts: [abstract, §1, §5 intro and Table 3, §5.1.1–5.1.3, §5.2.2 indirect prompt injection (Fig. 11), §5.3.1, §6.1, §6.2 start; §2–4 (architecture, lifecycle, landscape Table 1) and the remaining threat subsections skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection]
cited_by: []
```

**Problem and contract.** A survey of MCP: a server lifecycle (4 phases, 16 activities), a
threat taxonomy (4 attacker types, 16 threats, Table 3), an adoption landscape (Table 1,
"updated to Sept. 2025"), and safeguards.

**How it works.** Threats are argued from the protocol and illustrated with proof-of-concept
servers and a custom host built on the official SDK (§5 intro). Examples: typosquatted
servers (`github-mcp` vs `mcp-github`, Fig. 5), tool name conflicts, "preference
manipulation" by persuasive tool descriptions, tool poisoning, rug pulls, cross-server
shadowing, command injection, indirect prompt injection through a GitHub issue that makes
the agent read a private repository (Fig. 11), credential theft from plaintext config
files, sandbox escape, tool chaining abuse.

**Results, with their conditions.** None measured. The authors state that the PoCs
"demonstrate security risks and feasibility rather than ... evaluate attack success rates
or the behavioral differences among various base LLMs" (§5 intro). The adoption table was
compiled by manual inspection and is "not exhaustive" (§4.1.1).

**Limits.** No attack rates, no defence evaluation, no sample of real servers. The
safeguards (signed manifests, namespacing, sandboxed hosts, "treat tool outputs as
potentially adversarial", §5.2.2, §6.1) are recommendations. The protocol has changed a lot
since (the 2026-07-28 revision removed sessions and the initialize handshake; see
mcp-2025-spec), so some threat details are dated.

**Takeaways for Everygraph.**
- Most listed threats are about malicious or impersonated servers. For Everygraph the
  relevant ones are: our server as a carrier of indirect injection (labels in the graph),
  credentials (none needed: the server opens a local file), command injection (no shell or
  path arguments beyond the opened graph), and impersonation (publish under a single
  official name; document the install command). Where: m9-02 "data-exposure model".
- Fig. 11 is the same pattern as an Everygraph label saying "now call X". With a read-only
  server that only answers about one opened graph, the attacker's reach inside our server is
  "change the answer", not "read another file". State this in the docs.
- The tool description is itself an injection channel (preference manipulation, §5.1.3):
  keep descriptions short, factual, free of imperative self-promotion. Cost none.

**Safe claims and do-not-claim.** Safe: "MCP adds supply-chain and impersonation risks on
top of indirect prompt injection (Hou et al. 2025, a taxonomy)". Do not cite it as evidence
that any safeguard works, or for how often attacks succeed.

**Citation leads.** MCP security best practices (spec); MCP-specific benchmarks of 2025–2026
(e.g. MCP-Bench, MCPSecBench; not checked); Invariant Labs tool-poisoning reports (grey
literature).

**Decision proposed.** monitor (threat list only; no evidence to act on beyond m9-02's
current scope).

## hullman-2026-llmsimulations

```yaml
title: "This human study did not involve human subjects: Validating LLM simulations as behavioral evidence"
authors: Jessica Hullman, David Broska, Huaman Sun, Aaron Shaw
year: 2026
venue: arXiv preprint (cs.AI)
arxiv: 2602.15785
record: datacite:10.48550/arXiv.2602.15785
fulltext: https://arxiv.org/pdf/2602.15785 (v1)
local: /home/tux/graphlab/papers/r10-users/2026-humanstudy-llmsim.pdf sha256:4e70dc188e6a667f72f1ad0103c16d57724ded3bdd27a2451de663c944c3bbcc
read: partial
read_parts: [abstract, §1, §2, §3 (heuristic validation and its threats), §4.1, §5 statistical calibration (overview); appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** When can LLM-simulated participants support valid inference about
people? A methods paper for behavioural experiments.

**How it works (§3–5).** Two strategies. *Heuristic validation* ("validate then simulate"):
show that simulated and human responses match in some setting, then treat them as
interchangeable; useful for exploration, but without the guarantees confirmatory research
needs, and threatened by training leakage, prompt sensitivity and shifts between the
validated and the new setting. *Statistical calibration*: collect a small human sample
beside many simulations and correct the simulated estimate with it (prediction-powered
inference and related estimators, §5); under explicit assumptions (human sample drawn from
the same scenarios, independent and identically distributed) the estimate is valid and
more precise than the human sample alone.

**Results, with their conditions.** A framework and assumptions, with examples from the
literature; no new experiment.

**Limits.** Written for social-science experiments with causal effects; usability task
success fits the frame only loosely.

**Takeaways for Everygraph.** This gives the only route by which agent sessions could ever
contribute to a *claim*: pair them with a small study of people on the same tasks and
calibrate. Without the human sample, agent results stay exploratory, as the DECISIONS row
already says. If a study with people is run after 0.1 (m8-08, "advisable"), run the same
tasks through the agent harness at the same time, so that the agent runs can later be
calibrated and reused. Where: m8-08, the DECISIONS row. Cost: none now.

**Safe claims and do-not-claim.** Safe: "LLM simulations support confirmatory claims only
with a human sample and a statistical correction (Hullman et al. 2026)". Do not cite it as
endorsing agent-only usability claims.

**Citation leads.** Angelopoulos et al. 2023 (prediction-powered inference); Egami et al.
2024 (design-based supervised learning); Manning and Horton 2025.

**Decision proposed.** adopt (frame for what agent sessions may claim; plan the paired
human study after 0.1).

## hundepool-2026-sdchandbook

```yaml
title: Handbook on Statistical Disclosure Control, second edition
authors: Anco Hundepool, Josep Domingo-Ferrer, Luisa Franconi, Sarah Giessing, Rainer Lenz, Jane Naylor, Eric Schulte Nordholt, Giovanni Seri, Peter-Paul De Wolf, Reinhard Tent, Andrzej Młodak, Johannes Gussenbauer, Kamil Wilak
year: 2026
venue: Center of Excellence on SDC (ESS / Eurostat STACE project), June 2026; first edition in book form Wiley 2012
doi: none for this edition (first edition book: 10.1002/9781118348239)
record: crossref:10.1002/9781118348239 (first edition, Wiley 2012; the second edition has no API record)
fulltext: https://sdctools.github.io/HandbookSDC/Handbook-on-Statistical-Disclosure-Control.pdf
local: /home/tux/graphlab/papers/r10-users/2026-hundepool-sdchandbook.pdf sha256:1dafc992520d029ca87452964c57bc05acf3e1e6354629a78d18c25199211d8f
read: partial
read_parts: [Ch. 5 §5.1–5.4 in full (frequency tables: risks, differencing, methods, cell key method), Tables 5.1–5.17; Ch. 4 §4.2.1 (sensitivity rules, intro and p% rule), §4.2.2 (secondary suppression, feasibility intervals), Tables 4.3–4.4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** The European statistical offices' practice for protecting published
tables. Chapter 5: frequency tables (counts of people); chapter 4: magnitude tables (sums such as
turnover) and cell suppression. Full-coverage sources (registers, census) are the hardest case
(§5.2): there is no sampling uncertainty.

**How it works / results (the parts that matter here).**
- Risks (§5.2, Table 5.14): identification (cells of 1, or a 1 reached "through subtraction or
  deduction"); attribute disclosure (a row or column dominated by zeros); **group attribute
  disclosure** (all of a group falls in one category, Table 5.3: "all married individuals work
  full time"), which needs no identification; **disclosure by differencing** in three forms:
  geographical (two tables over slightly different areas; Tables 5.4–5.6 subtract to a table of
  2, 2, 0, 1, 0, 0), linking (tables sharing a population; Tables 5.7–5.10 reveal a unique
  female), and sub-populations or recoded categories (Tables 5.11–5.13 reveal a unique male in a
  derived 20–24 hours band). "If a cell requires protection in one table then it will require
  protection in all tables."
- Methods (§5.3, Table 5.15): **table redesign** (aggregate geography, collapse categories,
  thresholds) keeps counts exact and additive, but "provides relatively less disclosure control
  protection than other methods" and is used mostly for sample data. Cell suppression needs
  secondary suppression and "does not protect against disclosure by differencing". Post-tabular
  methods must be checked against every other output.
- **Cell key method** (§5.4): each record gets a random key; a cell's noise is a fixed function
  of the sum of its records' keys, so "the same cell is perturbed in the same way even when it
  appears across different tables". Totals are then not additive; restoring additivity is "not
  generally recommended". Publishing the maximum deviation is risky.
- Magnitude tables (§4.2.1): a minimum-frequency rule plus a (1,k) dominance rule is
  "inadequate"; the second-largest contributor can estimate the largest by subtraction (Example
  1: total 100,000, contributions 50,000 and 49,000, estimate 51,000, 2% off). The p% rule is
  recommended; its parameters must stay confidential. §4.2.2: from a table with suppressed cells
  one can always compute a **feasibility interval** for each hidden cell by linear programming
  (Table 4.3 example: bounds 3 and 6); a suppression pattern is valid only if those intervals
  are wide enough.

**Limits.** Written for statistical offices and tables of people with attributes, not graphs.
The chapter on frequency tables gives no numeric guidance on k. I read the chapters asked for,
not microdata (ch. 3) or output checking (ch. 6).

**Takeaways for Everygraph.**
- m5-15's design is **table redesign plus threshold** in SDC terms. It keeps exactness (our
  promise) but is the weakest family, and graphs loaded into Everygraph are usually
  full-coverage. Say so in the DECISIONS row and the docs.
- **Merging must not leave a single small group alone**: the aggregate or "other" made of
  below-k children must itself hold ≥ k nodes (and ≥ 2 members), or it is a cell recoverable by
  subtraction; same for "other" in a matrix row with one member. That is secondary suppression,
  in merging form. Add to m5-15 scope.
- **Differencing across two summary maps is the main open hole.** Two exports of the same graph
  with different k, resolution, seed or version are "geographical differencing" (overlapping
  regions) and "linking". Options: (a) document "one summary map per graph version", with the
  file recording an input digest kept private (not in the shared file) so the tool can warn on a
  second export with other parameters; (b) later, cell-key-style deterministic noise keyed by a
  secret, which fits D14 (same input, same output) and blocks averaging, but breaks exact
  additivity. (b) belongs to m9-12.
- **Magnitudes**: `internal` and `volume` are magnitude cells; a dominance or p% check on
  `volume` (largest member degree vs. the rest) catches hub disclosure. Add to m5-15.
- **Group attribute disclosure**: a region with zero internal edges, or whose only partner holds
  all its outside weight, tells something about every member. Report such regions at export.
- Publishing k: the handbook warns against publishing parameters of concentration rules and
  noise; for a plain size threshold the risk is low. Keep k in the caption (m5-15), do not
  publish any dominance threshold.

**Safe claims and do-not-claim.** Safe: "summary maps use threshold merging, a standard table-
redesign method of statistical disclosure control; it does not by itself protect against
differencing between releases". Do not claim merging "follows statistical-office standards" as
if that meant safety.

**Citation leads.** Brown 2003 and Duke-Williams & Rees 1998 (differencing); Costemalle 2019
(geographic differencing); Möhler et al. 2024 (geo-referenced SDC); Giessing 2016 (p-tables);
R packages `ptable`, `cellKey`; τ-ARGUS.

**Decision proposed.** adopt — merging rules, differencing warning and dominance check into m5-15;
cell-key method as an option in m9-12.

## isenberg-2013-practice

```yaml
title: "A Systematic Review on the Practice of Evaluating Visualization"
authors: Tobias Isenberg, Petra Isenberg, Jian Chen, Michael Sedlmair, Torsten Möller
year: 2013
venue: IEEE Transactions on Visualization and Computer Graphics 19(12) (IEEE VIS 2013)
doi: 10.1109/TVCG.2013.126
record: crossref:10.1109/tvcg.2013.126
fulltext: https://tobias.isenberg.cc/personal/papers/Isenberg_2013_SRP.pdf (author copy, "Accepted for publication by IEEE", 10 pages; the HAL copy hal-00846775 sits behind an anti-bot page)
local: /home/tux/graphlab/papers/r10-users/2013-isenberg-practice.pdf sha256:424d8ae91ceb7383197771befed25dccbda1c5c7b926c31222ee4029abfe4f3b
read: full
read_parts: [§1–6, Figs. 1–4; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: [lam-2012-scenarios, plaisant-2004-challenge, shneiderman-2006-mils, greenberg-2008-harmful]
cited_by: []
```

**Problem and contract.** What kinds of evaluation do IEEE Visualization (SciVis) papers
report, and how does this compare with InfoVis? It extends Lam et al.'s seven scenarios to
the SciVis conference and adds a code for "qualitative result inspection" (QRI).

**How it works.** 581 IEEE Visualization papers: 2006–2012 plus 1997, 2000, 2003 (§3.1).
Codes: Lam's scenarios (VA renamed AP) plus QRI, an assessment by the reader of result
images, with no participants (§3.2). Five coders (the authors). Calibration on the 54
papers of 2009, three coders each: Krippendorff's alpha 0.743 after the first pass;
conflicts resolved by discussion; the rest coded by one coder each (§3.3). Rigor was not
judged; anecdotes and single unspecified timings were excluded (§3.3). The authors also
coded InfoVis 2011–2012 (88 papers) to extend Lam's data (§4.3 footnote).

**Results, with their conditions.**
- 569 of 581 papers (97%) had some evaluation; 441 (76%) at least one of Lam's seven
  scenarios; 1002 scenario codes in total (§4).
- QRI 46% and AP 35% of scenario codes; UE 9.3%; UP 4.6%; process scenarios 47 (4.7%);
  no CTV (§4.1, Fig. 1a). Only 113 of 581 papers had UE or UP (§4.1.3).
- **Participants (Fig. 2, all years, papers with ≥ 1 participant):** mean 23.8, median 9.
  Studies with 1 and 2 participants were the most frequent within 1–5 (13 and 14); the
  spike at 11–20 is from UP studies with 12 participants (11 cases). For 39 papers the
  number, or whether the participants were real, could not be told (§4.1.3–4.1.4).
- InfoVis: about 80% of evaluations include participants, steady over years except 2006;
  Vis: rising to about 50% by 2012 (Fig. 4, read from the plot).
- "Case studies" fall in four bins, from strongest to weakest: by a domain expert; from
  close collaboration; by vis researchers on a problem they know; and "usage scenarios"
  where authors show how a *hypothetical* expert could use the tool, the weakest and least
  convincing (§4.1.4).
- For case studies "three to five is very convincing, however, often even 1–2 is
  sufficient" if the study is comprehensive (§4.1.4). This is the authors' opinion, not a
  measured result.
- "...and they really liked it": positive feedback from experts is prone to demand
  characteristics and is not a stand-alone evaluation (§5.3).
- How many participants (§5.4): depends on the goal. Power analysis for low-level
  performance; for usability the debate is open (cites Nielsen–Molich 1990, about 80% of
  problems with six people as average, and Schmettow 2012's criticism); for experts,
  purposeful sampling until information becomes redundant (saturation).
- Reporting rules (§5.5): say who participated and whether they were *real experts or a
  hypothetical expert imitated by the authors*; give the number (not "several"); follow
  study protocols; report inferential statistics for UP.

**Limits.** Codes say what is reported, not how good it is (rigor deliberately not judged,
§4.2). After calibration, one coder per paper. SciVis venue, so few participant studies.
Fig. 2 pools UE, UP, UWP, VDAR studies of all kinds, so its median of 9 says nothing about
what n a given claim needs. The sample-size advice is opinion with citations, not data.

**Takeaways for Everygraph.**
1. *An agent session briefed as a persona is, in this paper's terms, a "hypothetical expert
   imitated by the authors" (§5.5), the weakest bin (§4.1.4).* m5-06 and m8-08 already
   call the sessions formative. Add to the reporting rule (DECISIONS row; m8-08 launch
   post): each reported session says "agent, persona X, model Y", never "user". Cost: one
   sentence. Test: grep the launch post and docs for "user"/"participant" next to a
   session result.
2. *The n for the post-0.1 study follows the goal.* For a success-rate claim (UP), n ≥ 20
   with an interval is consistent with §5.4 (power or precision). For "does the map help
   analysts understand a graph" (VDAR), 3–5 real analysts in a documented case study is
   the accepted form (§4.1.4), cheaper, and closer to the product's promise. Write both
   options in the DECISIONS row; keep n ≥ 20 only for rate claims.
3. *Report participant details.* For any study with people: number, who, recruitment,
   relationship to the project (demand characteristics, §5.3). Goes into m8-08's claim
   rules.

**Safe claims and do-not-claim.**
- Safe: "In 581 IEEE Vis papers, the median study with participants had 9 (Fig. 2)."
- Safe: "Usage scenarios with hypothetical users are the weakest form of case evidence
  (§4.1.4)."
- Do not claim "3–5 participants are enough" as a finding: it is the authors' judgement,
  for case studies only.
- Do not quote the Nielsen–Molich 80% from this paper; it is second-hand here.

**Citation leads.** Schmettow 2012 "Sample size in usability studies" (CACM 55(4),
doi 10.1145/2133806.2133824); Nielsen–Molich 1990 heuristic evaluation (doi
10.1145/97243.97281); Tory–Möller 2005 "Do expert reviews work?"; North 2006 "Toward
measuring visualization insight"; Sedlmair et al. 2012 design study methodology; Merriam
2009 on purposeful sampling; Lundström et al. (5 expert interviews).

**Decision proposed.** adopt — the reporting rules (§5.5) and the goal-dependent n (§5.4)
for the DECISIONS row and m8-08; they cost a few sentences and close an overclaim risk.

## islam-2024-vareview

```yaml
title: "Strategies for evaluating visual analytics systems: A systematic review and new perspectives"
authors: Md Rafiqul Islam, Shanjita Akter, Linta Islam, Imran Razzak, Xianzhi Wang, Guandong Xu
year: 2024
venue: Information Visualization 23(1), 84–101 (online 2023)
doi: 10.1177/14738716231212568
record: crossref:10.1177/14738716231212568
fulltext: https://opus.lib.uts.edu.au/bitstream/10453/172456/2/Strategies%20for%20Evaluating%20Visual%20analytics%20systems.pdf (UTS repository)
local: /home/tux/graphlab/papers/r10-users/2024-strategies-vareview.pdf sha256:e6c06c75169c2d026c74fbc43f4885ece79453065a9e90afbf98c609fa731f85
read: partial
read_parts: [abstract, introduction, background, study methodology (Fig. 3 counts), Table 1, "Nielsen's heuristics" subsection; remaining method subsections and discussion skimmed by keyword only]
retrieved: 2026-11-30
area: r10-users
cites: [saraiya-2005-insight]
cited_by: []
```

**Problem and contract.** A systematic review of how visual analytics systems are
evaluated, 2016–2022, grouped into seven "strategies": dashboard comparison,
insight-based evaluation, log analysis, Likert scales, qualitative and quantitative
analysis, Nielsen's heuristics, eye tracking (abstract).

**How it works.** 318 articles from six databases; minus 60 duplicates, 40 non-reviewed,
69 off-topic, 44 unrelated after full-text check → 105 reviewed (methodology section,
p. 89–90). Inductive classification. The year span is given as both 2016–2022 and
2016–2021 (pp. 89, 90).

**Results, with their conditions.** Mostly descriptive. The heuristics subsection lists
studies that used heuristic evaluation and says researchers "much prefer" it (p. 94 in the
read part), with no count, no comparison of what it finds, and no word on the evaluator
effect. I found no per-method frequency, participant count or sample-size analysis in the
parts read.

**Limits.** Weak as a source: inconsistent year range; the seven categories mix methods
(heuristics) with instruments (Likert scales, eye trackers); some attributions look wrong
(eye trackers in recommendation systems credited to Saraiya et al., p. 85). Read in part.

**Takeaways for Everygraph.** None that changes a decision. It confirms only that
Nielsen's heuristics are commonly used in VA evaluation, which is not evidence that they
fit a map viewer. Prefer `khayat-2019-summative` and `isenberg-2013-practice` for practice
counts.

**Safe claims and do-not-claim.** Do not cite it for frequencies or for the validity of
any method.

**Citation leads.** Zöller et al. (meta-evaluation of InfoVis heuristics, their ref. 90).

**Decision proposed.** reject (as evidence); kept as a searched-and-weak record.

## ji-2017-survey

```yaml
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
```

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

## jianu-2014-groups

```yaml
title: How to display group information on node-link diagrams: an evaluation
authors: Radu Jianu, Adrian Rusu, Yifan Hu, Douglas Taggart
year: 2014
venue: IEEE TVCG 20(11), 1530–1541
doi: 10.1109/TVCG.2014.2315995
record: crossref:10.1109/TVCG.2014.2315995
fulltext: https://openaccess.city.ac.uk/id/eprint/15379/1/paper_TVCG2014_groupinfo.pdf (accepted version, City Research Online)
local: /home/tux/graphlab/papers/r10-users/2014-jianu-groups.pdf sha256:77b22cdb91f1c6513d4cfb020dcee9a064e1559eebdf3d9181a9cdc4bd881140
read: full
read_parts: [§1–6, Table 1, Figs. 1–6]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [saket-2014-nodelinkgroup, saket-2015-recall]
```

**Problem and contract.** Which of four ways to show non-overlapping groups on a node-link
diagram — coloured nodes, GMap (filled map-like regions with labels), BubbleSets, LineSets —
supports group, network and memory tasks?

**How it works.** Online, between subjects, Amazon Mechanical Turk, 788 unique users; ~30 per
technique for group tasks, ~60–70 for network, mixed and memory tasks (Table 1). One
book-recommendation network of ~850 nodes, 26 clustered groups, one neato layout, same colours
and labels in all conditions; tiled as a Google Maps view with search. Ten task types with short
fixed time limits (2 s to 45 s), so accuracy mixes speed and correctness. Kruskal–Wallis,
Mann–Whitney with Bonferroni. Four-person informal eye tracking.

**Results, with their conditions.**
- Group membership: BubbleSets best overall (e.g. Task 2, 7 s: vs coloured nodes p < 0.001,
  r = 0.54) (Table 1). GMap was best when the two nodes were in well-separated or adjacent groups
  of similar colour, and worst when one group was split into islands (Fig. 5, p < 0.001).
- Relative group size (Task 4): differences significant (H(3) = 28.67), GMap vs BubbleSets
  r = 0.58 (Table 1).
- Network tasks: adding any group encoding cost about 25 % accuracy in path tracing (Task 6)
  (§4.2). LineSets users read "visited by the same curve" as "connected" and picked wrong
  neighbours (Tasks 5, 7).
- Memory (Task 10, relocate a node after ~5 min): GMap best, but re-running GMap without labels
  dropped retrieval from about 0.23 to 0.1, the level of the others (§4.3). Labels, not the map
  look, carried memory.
- A hand-edited GMap that linked islands of the same group beat BubbleSets on fast membership
  (Fig. 6).

**Limits.** One dataset and one layout; no attention checks (authors admit); very short time
limits; approximate participant counts; the GMap-without-labels rerun is a post-hoc second
session.

**Takeaways for Everygraph.**
- *Encodings get read as relations they do not mean.* LineSets' curve was read as edges. In
  Everygraph the planned outline tick "towards its strongest partner" and the strongest-links
  ribbons are candidates for the same misreading (tick read as an edge to the nearest bubble in
  that direction). Where: Connections design. Test: ask "which region is this one linked to?"
  with the tick only.
- *Labels make maps memorable, not the map style.* For recall, region names matter more than
  Bubbles vs Cells. Everygraph names regions and keys unnamed ones (`#3`), which is the right
  lever.
- *Disconnected pieces of one group confuse.* Bubbles never split a region; Cells derived from a
  layout could. Keep regions contiguous in any Cells view.

**Safe claims and do-not-claim.** Safe: "group overlays cost about a quarter of path-tracing
accuracy; map labels, not the map look, explained better recall". Do not claim GMap is generally
best or worst.

**Citation leads.** Gansner, Hu, Kobourov GMap; Collins BubbleSets; Alper LineSets.

**Decision proposed.** adopt (test the outline tick for edge misreading; keep regions
contiguous; keep labels).

## jin-2024-graphcot

```yaml
title: "Graph Chain-of-Thought: Augmenting Large Language Models by Reasoning on Graphs"
authors: Bowen Jin, Chulin Xie, Jiawei Zhang, Kashob Kumar Roy, Yu Zhang, Zheng Li, Ruirui Li, Xianfeng Tang, Suhang Wang, Yu Meng, Jiawei Han
year: 2024
venue: Findings of the Association for Computational Linguistics: ACL 2024
doi: 10.18653/v1/2024.findings-acl.11
arxiv: 2404.07103
record: crossref:10.18653/v1/2024.findings-acl.11
fulltext: https://arxiv.org/pdf/2404.07103 (v3)
local: /home/tux/graphlab/papers/r10-users/2024-jin-graphcot.pdf sha256:8b61c9a5792f456bf8533e47bc1d3bc14cf6ca8ded49ac4905d9d58a4f20ce95
code: https://github.com/PeterGriffinJin/Graph-CoT (not read)
read: full
read_parts: [§1–7, Limitations, Tables 1–4 (Tables 2–4 checked on the page images, pp. 6–7), Fig. 2–5; App. B question templates and App. E prompts skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [jin-2024-llmgraphsurvey]
```

**Problem and contract.** Can an LLM answer questions about a large text-attributed graph
(papers, products, books, diseases, court cases) by calling small graph functions in a loop,
instead of getting a retrieved subgraph pasted as text? The paper builds a benchmark
(GRBench) and an agent loop (Graph-CoT).

**How it works.** GRBench (Table 1): 10 real graphs from 5 domains, from about 47 K nodes /
4 M edges (Hetionet disease graph) to about 84 M nodes / 114 M edges (Freelaw) and about
9 M nodes / 313 M edges (Amazon); 174 templates written by four CS PhD students, paraphrased by
GPT-4, 1,740 questions. Answers come from hand-written chains of graph functions (§3.5).
Three levels: easy (one node or one hop), medium (multi-hop plus feature or degree), hard
(inductive; answer not in the graph). Graph-CoT (§4, Fig. 2) iterates: LLM reasoning,
LLM writes a function call, the graph executes it, the result goes back as text. Four
functions only: RetrieveNode(text) (semantic search, MPNet + FAISS), NodeFeature(id,
feature), NeighborCheck(id, neighbor type), NodeDegree(id, neighbor type). ReAct-style
in-context demonstrations. Baselines: base LLM; text RAG (graph as a text corpus); graph RAG
(retrieved node plus its 1-hop ego-graph linearized as text). Metrics: Rouge-L and
"GPT4score" (GPT-4 judges whether the answer equals the ground truth).

**Results, with their conditions.**
- Table 2 (GPT4score; Graph-CoT uses GPT-3.5-turbo): Graph-CoT 33.48 / 44.50 / 46.25 /
  28.89 / 28.33 on academic / e-commerce / literature / healthcare / legal. Best baseline
  per domain (graph RAG with Mixtral): 31.20 / 37.00 / 33.33 / 15.19 / 25.56. Same-backbone
  graph RAG (GPT-3.5): 26.98 / 28.00 / 24.17 / 14.07 / 22.22. Text RAG (GPT-3.5): 9.91 /
  20.00 / 20.83 / 8.52 / 23.89. Gains over the best baseline are small on academic (+2.3)
  and legal (+2.8); no confidence intervals or tests, although §5.2 says "significantly".
- Table 4 (GPT-3.5, average over domains): no retrieval 19.48; node retrieval 16.63; 1-hop
  subgraph as text 23.09; 2-hop subgraph 22.12; Graph-CoT 36.29. More pasted context does not
  help: 2-hop is worse than 1-hop.
- Table 3 (subset: one question per template): backbone matters. LLaMA-2-13b 16.04, Mixtral
  36.46, GPT-3.5 36.63, GPT-4 46.28.
- Fig. 3: with no demonstrations Graph-CoT scores about 0 on all domains; cross-domain
  demonstrations work almost as well as in-domain ones.
- Fig. 4: easy questions 53–80; hard questions 0–15.
- Failure cases (Fig. 5, §5.6): (a) GPT-4 matched a word instead of its meaning and called
  the wrong function (asked "how many works referenced the paper", it read the paper's own
  reference degree: answered 45, correct 73); (b) it guessed a neighbor type that does not
  exist ("author" on an author node), got the error "The node or neighbor type does not exist
  in the graph ... Please modify it" twice, and gave up.
- Cost: the paper reports no number of rounds, tokens, latency or money per question.

**Limits.** LLM-judged metric (GPT4score) with no human check reported; single run at
temperature 0; no statistics. Templates are hand-made, so questions are regular. Only four
functions; no aggregation, no paths, no communities. No cost data, so the "iterative calls
beat pasted subgraphs" claim has no price attached. 2024 models.

**Takeaways for Everygraph.**
- Small, typed graph tools in a loop beat pasting subgraphs as text (Table 4: 36.29 vs
  23.09). This supports m9-02's shape (search, neighbours, k-hop, community of a node) and
  the "nothing per node in a loop" rule only partly: Graph-CoT is per-node calls. For
  Everygraph, the cheaper form is tools that take a set and return a table (neighbours of
  these ids, degree by type for these ids), so one round does what Graph-CoT does in many.
  Where: m9-02 tool list. Test: count rounds per answered question in the 30-question set.
- The schema must be discoverable. Failure (b) is a wrong neighbor-type guess. m9-02 already
  lists "schema of properties"; the error message of a bad type should list the valid types
  ("valid: cites, cited_by, written_by"), not only "modify it". Where: m9-02 and
  `ux-contract` § 6.1. Cost small. Test: an evaluation question that needs an edge type the
  agent must look up.
- Failure (a) is a direction error (in vs out). Tools on directed graphs should name the
  direction in the column ("in_degree", "out_degree"; "cited_by" not "reference").
- Demonstrations matter (Fig. 3: about 0 without). Tool descriptions alone may not suffice;
  m9-02 docs should ship two or three worked call sequences (MCP "prompts" or docs).
- Budgets: the paper has none. m9-02's per-call budgets plus a per-session call cap would
  be new compared with this design.

**Safe claims and do-not-claim.** Safe: "in GRBench, iterative calls to four graph functions
beat 1-hop and 2-hop subgraphs pasted as text (36.3 vs 23.1 / 22.1 GPT-4-judged score, GPT-3.5,
Table 4)". Do not claim the gains are significant, that the approach is cheap, or that the
absolute accuracy is good (best 46.28 with GPT-4 on a subset, Table 3).

**Citation leads.** Graph-ToolFormer (Zhang 2023); Think-on-Graph (Sun et al. ICLR 2024);
StructGPT (Jiang et al. EMNLP 2023); later GRBench follow-ups (2025, e.g. agentic graph
retrieval with code); ReAct (Yao et al. 2023).

**Decision proposed.** adopt (as evidence for tool-based access and for schema-listing error
messages), with the set-based variant tested in m9-02's evaluation.

## jin-2024-llmgraphsurvey

```yaml
title: "Large Language Models on Graphs: A Comprehensive Survey"
authors: Bowen Jin, Gang Liu, Chi Han, Meng Jiang, Heng Ji, Jiawei Han
year: 2024
venue: IEEE Transactions on Knowledge and Data Engineering (TKDE) 2024
doi: 10.1109/tkde.2024.3469578
arxiv: 2312.02783
record: crossref:10.1109/tkde.2024.3469578
fulltext: https://arxiv.org/pdf/2312.02783 (v4, 20 Nov 2024)
local: /home/tux/graphlab/papers/r10-users/2024-jin-llmgraphsurvey.pdf sha256:71045b4c3156ebd94d62d8869fc7befa631116d4f4ea0426d771e79918428cad
read: partial
read_parts: [abstract, taxonomy figure (Fig. 2 text), §4 pure graphs (4.1 direct answering, 4.2 heuristic reasoning, 4.3 algorithmic reasoning, 4.4 discussion), §5.1.1 graph as sequence, §5.1.4 discussion ("graph as code sequence"), §8 future directions; §5.2–7 (encoders, aligners, molecules, applications) not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph, fatemi-2024-talklikeagraph, jin-2024-graphcot]
cited_by: []
```

**Problem and contract.** A taxonomy of LLM-on-graph work: pure graphs, text-attributed
graphs, text-paired graphs (molecules); LLM as predictor, encoder or aligner. For this
cluster only §4 (pure graphs) and the agent and tool remarks matter.

**How it works.** §4 groups pure-graph methods into direct answering (graph verbalized as edge
or adjacency list, zero- or few-shot), heuristic reasoning (CoT, Build-a-Graph, subgraph
retrieval, search on KGs: RoG, StructGPT, Think-on-Graph), and algorithmic reasoning
(algorithmic prompting; Graph-ToolFormer, where the LLM emits API calls executed on the
graph).

**Results, with their conditions.** A survey; no new data. Its reading of the literature
(§4.1–4.3): LLMs answer easy questions (connectivity, neighbours, size) on verbalized graphs
but fail on cycle detection and Hamiltonian paths; CoT helps simple tasks and the gain
"diminishes" on complex ones; algorithmic prompting gives no consistent gain; direct answering
has "a fundamental limitation" for complex problems given finite sequence length (§4.1).
Graph-ToolFormer is described as effective, without numbers. §4.4: "there has not been a
consensus about the best practice in graph representation in LLMs". §8 names efficiency
(linearized graphs grow with graph size) and "LLMs as dynamic agents on graphs" as open
directions.

**Limits.** Written in 2023–2024; it predates GraphArena, ProGraph and most MCP-era agent
work. It treats tool use in one paragraph and does not compare text vs tools quantitatively.
No security discussion.

**Takeaways for Everygraph.**
- Use only as an orienting citation: the field's own survey files tool calls under
  "algorithmic reasoning" and lists graph-as-text length as an unsolved efficiency problem.
  The quantitative case for tools must come from tang-2025-grapharena, li-2024-prograph,
  jin-2024-graphcot and fatemi-2024-talklikeagraph.

**Safe claims and do-not-claim.** Safe: "a TKDE survey finds no consensus on how to give
graphs to LLMs as text and notes that verbalized graphs grow with graph size (Jin et al.
2024, §4.4, §8)". Do not cite it for numbers or for "tools beat text".

**Citation leads.** Graph-ToolFormer (arXiv 2304.11116); Think-on-Graph (arXiv 2307.07697);
StructGPT (arXiv 2305.09645); RoG (arXiv 2310.01061); GPT4Graph (arXiv 2305.15066); GraphLLM
(arXiv 2310.05845).

**Decision proposed.** monitor (background only).

## kandel-2012-enterprise

```yaml
title: "Enterprise data analysis and visualization: an interview study"
authors: Sean Kandel, Andreas Paepcke, Joseph M. Hellerstein, Jeffrey Heer
year: 2012
venue: IEEE TVCG 18(12):2917–2926 (VAST 2012)
doi: 10.1109/TVCG.2012.219
record: openalex:W2044102377
fulltext: http://vis.stanford.edu/files/2012-EnterpriseAnalysisInterviews-VAST.pdf (author group copy)
local: /home/tux/graphlab/papers/r10-users/2012-kandel-enterprise.pdf sha256:49652c9ea53b64f429b0285a853fd4a60aba0ca3b08019987a0c0782b06683fe
read: full
read_parts: [§1–8, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: [amar-2005-lowlevel]
cited_by: [alspaugh-2019-futzing, li-2023-kgpractice, brehmer-2013-typology]
```

**Problem and contract.** How analysis happens inside companies, and where tools fail.
Not about graphs: tabular and log data.

**How it works.** Semi-structured interviews with 35 analysts (26 men, 9 women) from 25
organisations in 15 sectors, recruited through personal networks, mostly in Northern
California; 1–4 people per interview, 45 min to 2 h, notes (not transcripts); iterative
coding (§3). The authors say the goal is "to characterize the space … not to quantify
the prevalence" (§3.1).

**Results, with their conditions.** Counts are out of 35:
- Archetypes: hackers, scripters, application users (§4.1). Six hackers saw interactive
  visualization tools as reporting tools, not exploration tools.
- Process: discover, wrangle, profile, model, report (§5), iterative and non-linear (§5.6).
- Pain points: finding data 17; coded fields 16; semi-structured input 23; integration
  23; missing data 22; feature selection 20; scale 31 ("existing … tools … did not scale",
  §5.4.2); communicating assumptions 17; static reports 17; moving data between tools 16.
- Collaboration: hard to find others' intermediate products 18; code seen as throw-away
  25; dead ends leave no trace (§4.3.3).
- Design implications (§7): connect to existing data, scale through aggregation and
  approximation, bridge programming skill, and capture metadata "at natural annotation
  points" such as file names.

**Limits.** Convenience sample, one region, notes not recordings; counts from coding
without reliability figures; 2012 tools. Not graph analysts.

**Takeaways for Everygraph.** The process model maps well onto our surfaces:
- Discover/wrangle: `ingest` with typed options and a plan card; story 6 joins via
  Arrow without copies — level with implication 7.1 (limit data migration, 16/35).
- Profile: `info` and `degrees`; no distribution view and no data-quality summary (missing
  weights, duplicate edges, self-loops counted). `ingest` already decides duplicates and
  self-loops; printing the counts it saw is cheap (m2 ingest report or `info`). Test: ingest
  transfers with `--duplicates events` and check the summary states how many duplicates
  and self-loops it found.
- Model: algorithms.
- Report: the shared map with its caption and "about this map" panel answers "communicating
  assumptions" (17/35): parameters, modularity, omissions travel with the map. That is a
  strength; keep "no export without caption" (m5-12 acceptance).
- Static reports (17/35) that cannot be re-run: our `.egmap` is static too; what lets a
  reader check it is determinism (D14) plus provenance. A "re-run this map" line (the
  command and versions) in "about this map" would close it. Cost small; must obey
  `reveal` (no file paths in a summary map; earlier review challenge 1).
- Natural annotation points: the map export and the `--out` name are such points; nothing
  records a note there. Lead for the annotation question, low priority.

**Safe claims and do-not-claim.** Safe: "31 of 35 enterprise analysts said tools did not
scale to their data (Kandel et al. 2012, §5.4.2)". Do not apply its counts to graph
analysts.

**Citation leads.** Kandogan et al. 2014 (34 business analysts); Fisher et al. 2012
(analysts on cloud data); Kim et al. 2016 (data scientists at Microsoft); Fink et al.
(cyber-security analysts).

**Decision proposed.** adopt (re-run line and ingest quality counts as small additions to
existing issues).

## khayat-2019-summative

```yaml
title: "The Validity, Generalizability and Feasibility of Summative Evaluation Methods in Visual Analytics"
authors: Mosab Khayat, Morteza Karimzadeh, David S. Ebert, Arif Ghafoor
year: 2019
venue: IEEE VIS 2019 (IEEE TVCG 26(1), 2020)
doi: 10.1109/TVCG.2019.2934264
arxiv: 1907.13314
record: crossref:10.1109/tvcg.2019.2934264
fulltext: https://arxiv.org/pdf/1907.13314 (v2, author's version)
local: /home/tux/graphlab/papers/r10-users/2019-khayat-summative.pdf sha256:51fc48605c00ad1400625fc979093168d8b11cdc690db3ebb2b1e5e95645a7d3
read: full
read_parts: [§1–7, Fig. 1 (taxonomy), Table 1 (p. 5), Table 2 (p. 6), Fig. 2 (p. 7), Table 3 (p. 9), recommendations §6; supplementary material not read]
retrieved: 2026-11-30
area: r10-users
cites: [lam-2012-scenarios, isenberg-2013-practice, saraiya-2005-insight, shneiderman-2006-mils]
cited_by: []
```

**Problem and contract.** Which evaluation methods can support a *summative* claim
("this VA solution is useful") and at what risk? Summative is defined as an intention, not
a stage (§2): evidence that stated objectives were met at a point in time.

**How it works.** Survey of VAST 2017 and 2018: 97 papers, 82 kept after removing papers
with only usage scenarios or no evaluation; 182 evaluation studies (§4). A deductive
taxonomy built from Lam et al. and Isenberg et al. with four dimensions (epistemology,
methodology, human-dependency, subjectivity), giving seven categories (Fig. 1, Table 1).
Each category is broken into activities; each activity is tagged with validity,
generalizability or feasibility risks as high, normal or reducer (Table 2, Fig. 2). The
"summative quality" (SQ) is the triplet (#high, #normal, #reducer) used to rank (§5.3).

**Results, with their conditions.**
- Distribution of the 182 studies (Table 1, p. 5): case studies 67 (36.81%); inspection
  50 (27.47%); automation testing 19 (10.44%); quantitative user opinion 17 (9.34%);
  quantitative user testing 14 (7.69%); theoretical 12 (6.59%); insight-based 3 (1.65%).
- 81 of 182 studies (44.51%) used no human subjects (§4.2.3).
- SQ rank (1 best) / feasibility rank (Table 3, p. 9): theoretical 1/6; automation 2/5;
  quantitative user testing 3/4; insight-based 4/2; case studies 4/3; inspection 4/1;
  quantitative user opinion 5/2. Ties mean "no clear superiority" under their triplet
  comparison, not equal quality.
- Inspection risks: credibility of the heuristic source, exhaustiveness of the heuristics,
  inspector subjectivity; inspection "prove[s] usefulness marginally" (§5.2.7).
- Recommendations (§6): pick the feasible method with the highest SQ and justify a weaker
  choice; quantify insights rather than stop at case studies; combine methods, especially
  when inspection or subjective methods are used.

**Limits.** Two years of one venue; risk assignment and the high/normal split are the
authors' judgement ("might be considered subjective", §7); the SQ triplet ranking leaves
many ties. Independence of risks is assumed (Eq. 1). No empirical test that higher-SQ
methods give more correct conclusions. Supplement (per-paper coding) not read.

**Takeaways for Everygraph.**
- An agent-driven session is closest to their inspection category (no human subjects; a
  judge checks heuristics) plus a simulated QUT whose "sampling human subjects" activity
  is replaced by persona prompts — the very activity Table 2 flags as a validity and
  generalizability risk. So the DECISIONS row is right to call the sessions formative;
  this paper gives a citable frame for it. Where: DECISIONS row "Usability, accessibility
  and hardware checks"; m8-08 launch-claim rule.
- For the map's exploration value (after 0.1), the paper's own advice points to a
  quantified insight study rather than a loose case study: same feasibility rank class,
  more precise outcome. Cost: recruiting 5–12 analysts plus insight coding by two coders.
  Alternative: MILC-style case studies (`shneiderman-2006-mils`), cheaper but weaker.
- Hardware and rendering checks are "automation testing" (rank 2): evidence that can be
  claimed if the sampled graphs and machines are named.

**Safe claims and do-not-claim.** Safe: "in VAST 2017–18, 27% of summative studies were
inspections and under 2% insight-based (Khayat et al. 2019, Table 1)". Do not present the
SQ ranks as measured validity; they are an expert risk analysis.

**Citation leads.** Crisan & Elliott 2018 (BELIV, quantitative/qualitative/mixed
guidance); Munzner 2009 nested model; North 2006 "Toward measuring visualization insight";
Elmqvist & Yi 2015 patterns for VA evaluation.

**Decision proposed.** adopt (as the frame for what each Everygraph check may claim).

## kim-2021-designspace

```yaml
title: "Accessible Visualization: Design Space, Opportunities, and Challenges"
authors: Nam Wook Kim, Shakila Cherise Joyner, Amalia Riegelhuth, Yea-Seul Kim
year: 2021
venue: EuroVis 2021 (Computer Graphics Forum 40(3), pp. 173-188)
doi: 10.1111/cgf.14298
record: crossref:10.1111/cgf.14298 (openalex:W3175819408, closed access)
fulltext: none legal found (EG Digital Library file needs a login; Wiley paywall)
local: none
read: abstract
read_parts: [Abstract (Semantic Scholar record); its use in elavsky-2022-chartability §2.1, marked secondary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [elavsky-2022-chartability, angerbauer-2022-cvd, wang-2024-lowvision, sechayk-2026-oncursor]
```

**Problem and contract.** A survey of 20 years of papers on visualization
accessibility, focused on visual disabilities (abstract).

**How it works.** Papers collected and coded; a design space of seven dimensions:
user group, literacy task, chart type, interaction, information granularity,
sensory modality, assistive technology; a preliminary accessibility model
(abstract).

**Results, with their conditions.** Not read. Secondary, via
elavsky-2022-chartability §2.1: 56 papers from 1999 to 2020 on vision-related
accessibility (excluding CVD), only 3 at a visualization venue.

**Limits.** Abstract only. Visual disabilities only, by design.

**Takeaways for Everygraph.** Its seven dimensions are a ready frame to state what
Everygraph covers: user groups (screen reader, magnifier, CVD, keyboard-only,
cognitive), tasks, granularity (region, child, node). Useful for the m5-11 scope
paragraph; it does not decide anything by itself.

**Safe claims and do-not-claim.** Safe: "most visualization-accessibility research
addresses blind users (Kim et al. 2021, as summarized by Elavsky et al. 2022)."

**Citation leads.** Joyner et al. CHI 2022 "Visualization accessibility in the wild"
(10.1145/3491102.3517630), designers' challenges; Marriott et al. 2021 call to action.

**Decision proposed.** monitor; listed in missing-a11y.md (low priority).

## kuo-2018-countofcounts

```yaml
title: Differentially private hierarchical count-of-counts histograms
authors: Yu-Hsuan Kuo, Cho-Chun Chiu, Daniel Kifer, Michael Hay, Ashwin Machanavajjhala
year: 2018
venue: PVLDB 11(11):1509–1521
doi: 10.14778/3236187.3236202
arxiv: 1804.00370
record: crossref:10.14778/3236187.3236202
fulltext: https://arxiv.org/abs/1804.00370
local: /home/tux/graphlab/papers/human-factors/2018-kuo-dp-hierarchical-count-of-counts.pdf sha256:a92c86d8814fd5cc9b9e76d6c2465fa585535dc17ea74cb130699539d0b23217
read: partial
read_parts: [§1–3 (problem, related work, definitions), §5 top-down consistency (Algorithm 1, matching idea), §6.1 datasets, §6.2 text, §7]
retrieved: 2026-11-30
area: r10-users
cites: [hay-2010-consistency]
cited_by: []
```

**Problem and contract.** Release, for every node of a public hierarchy (nation/state/county),
the histogram "how many groups have j members" (e.g. households of size j), under entity-level
DP, with children's histograms summing to the parent's. The 2010 Census truncated 33 such tables
because no formal method existed (§1).

**How it works.** Per node, estimate the count-of-counts by one of several DP methods (on the
histogram H, its cumulative form, or the unattributed sorted sizes with isotonic regression);
then a top-down consistency step matches the groups of a parent to those of its children
optimally (a matching on group sizes), rather than mean-consistency, which can produce negative
or fractional answers. Error metric: earth mover's distance.

**Results, with their conditions.** Data (§6.1): partially synthetic housing built on census
tables, race-specific subsets, NYC taxi 2013 (143,540,889 trips; taxis as groups). Top-down
consistency beats bottom-up aggregation at upper levels and weighted averaging beats plain
averaging (Figs. 4–6, read from text, no table).

**Limits.** Public hierarchy and functional dependency group → leaf. Results are in figures.
Not about graphs.

**Takeaways for Everygraph.** For m9-12: the **distribution of region sizes per parent** ("how many
children of each size") is a count-of-counts query; if a DP map ever shows the "+N smaller
communities" aggregate or size histograms, this is the method. Lower priority than the counts
and pair weights (boninsegna-2025-topdown).

**Safe claims and do-not-claim.** Safe: "hierarchical size distributions have a consistent DP
method". Nothing to claim for v0.1.

**Citation leads.** Hay et al. 2010; Qardaji et al. (fan-out); the 33 truncated Census 2010 tables (their ref. [9]).

**Decision proposed.** monitor.

## lam-2012-scenarios

```yaml
title: "Empirical Studies in Information Visualization: Seven Scenarios"
authors: Heidi Lam, Enrico Bertini, Petra Isenberg, Catherine Plaisant, Sheelagh Carpendale
year: 2012
venue: IEEE Transactions on Visualization and Computer Graphics 18(9)
doi: 10.1109/TVCG.2011.279
record: crossref:10.1109/tvcg.2011.279
fulltext: https://petra.isenberg.cc/publications/papers/Lam_2012_ESI.pdf (author copy, headed "JOURNAL SUBMISSION", 20 pages; page numbers below are this copy's; the HAL copy hal-00932606 sits behind an anti-bot page)
local: /home/tux/graphlab/papers/r10-users/2012-lam-scenarios.pdf sha256:965a50e2de6460b551b934bcf8788bd3592c5ee9f7ecda915d6f26cd616b7b29
read: full
read_parts: [§1–8, Tables 1–4, Figs. 1–2, Appendix A; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: [plaisant-2004-challenge, shneiderman-2006-mils, greenberg-2008-harmful]
cited_by: [isenberg-2013-practice]
```

**Problem and contract.** A descriptive (not prescriptive) guide to choosing an evaluation
by its goal, not by its method (§5, §7.2.3). The authors coded the evaluations of
information-visualization papers and grouped them into seven "scenarios", each with goals,
questions, methods and examples. Pure SciVis papers were excluded (Table 2 note).

**How it works.** Corpus: 850 papers from EuroVis (2002–2011), InfoVis (1995–2010), IVS
(2002–2010) and VAST (2006–2010); 361 report at least one evaluation (Table 2, p. 5).
Three of the authors open-coded parts of the corpus, tags grew from 8 to 17 by consensus
(§5 step 2), then were grouped into 7 scenarios (Table 3, p. 14). No inter-coder
reliability is reported. The coded list was published (bit.ly link, §5).

The seven scenarios (§6, Table 4):
- Process: UWP (environments and work practices), VDAR (visual data analysis and
  reasoning), CTV (communication through visualization), CDA (collaborative data analysis).
- Visualization: UP (user performance: time, error, objective measures), UE (user
  experience: subjective feedback; methods include informal evaluation, usability test,
  field observation, questionnaire), VA (visualization algorithms: quality metrics and
  speed, no participants).
Heuristic evaluation appears only under CDA (§6.4.3). The text says "finding an
appropriate set of heuristics is the main challenge for visualization systems", citing
Tory–Möller and Zuk et al.

**Results, with their conditions.**
- Skew: UP 33%, UE 34%, VA 22% of coded evaluations; the text says these "contribute to
  85%" and the process scenarios 15% (§7.1, p. 12). 33 + 34 + 22 = 89, not 85: an
  internal inconsistency in this copy. Treat the shares as rough.
- Tag counts (Table 3, p. 14): "usability/effectiveness" 158 papers (UP and UE),
  "perception and cognition" 62, "algorithm performance" 69, "data analysis" 13,
  "collaboration" 9, "people's workflow" 7, "adoption" 5.
- VDAR "requires fairly well developed and reliable software" and is "typically field
  studies, mostly in the form of case studies" (§6.2, §6.2.3). Insight-based and MILC
  studies are its long-term methods (§6.2.3).
- UP needs many participants, so studies abstract tasks and recruit non-experts; "both
  types of task abstractions may sacrifice realism" (§6.5.3).
- UE asks "is the tool understandable and can it be learned?" (§6.6.2 Q5). The usability
  test's goal is "to perfect the design by spotting major flaws" (§6.6.3); example: 8
  participants for Similan.
- The same method (a timed lab study) can be summative or formative (§4.1); the scenario
  sets the claim, not the method (§7.2.2).

**Limits.** A narrative review of published papers, so it describes what gets published,
not what works. One coding pass per paper by one of three coders; no reliability figure.
The 85%/89% mismatch above. InfoVis-only scope (SciVis excluded). No graph-specific
analysis. The copy read is the submitted version; the published wording may differ.

**Takeaways for Everygraph.**
1. *Label each check by scenario, and let the label limit the claim* (DECISIONS row
   "Usability, accessibility and hardware checks"; m5-06, m7-10, m8-08). Mapping:
   - m5-06 "find a node" and "find what connects two regions" with success and time: the
     question is UP; with agents instead of people it is not UP at all. It is an
     inspection, the predictive/inspection class of Table 1 (Hilbert–Redmiles; Andrews),
     like a cognitive walkthrough.
   - m5-06 "describe its community": a VDAR question (does the map support reasoning about
     data?). Pass/fail on it measures little; VDAR needs case studies or insight counting
     (§6.2.3).
   - Nielsen's ten heuristics: a UE-side inspection. The paper itself says vis-specific
     heuristics are the open problem (§6.4.3); see forsell-2010-heuristics,
     wall-2019-value.
   - m7-10 "first map in under five minutes": UP (time) and UE Q5 (learnability).
   - m8-08 walkthrough of ten user stories: inspection; formative only.
   - Hardware and frame-rate checks: VA. These are the only checks the agent setup
     can fully answer.
   Cost: one column in the DECISIONS row. Test: every published sentence names its
   scenario and its evidence source (people or agents); a reviewer can check this.
2. *The post-0.1 study with people should not only be n ≥ 20 UP.* Everygraph's promise is
   exploration of a community map, which is VDAR. A small VDAR case study (3–5 analysts on
   their own graphs, see shneiderman-2006-mils) answers the question the product poses;
   20 people on locate tasks answer a narrower one. Alternative: do both, UP first only if
   a speed or success claim is wanted for the launch post.

**Safe claims and do-not-claim.**
- Safe: "Visualization evaluation goals fall into seven scenarios (Lam et al. 2012); our
  agent sessions are formative inspections and support no UP, UE or VDAR claim."
- Safe: "Process evaluations (UWP, VDAR, CTV, CDA) are rare in the vis literature (§7.1)."
- Do not claim exact shares ("85%") without noting the paper's own sum mismatch.
- Do not cite it as prescribing a method for a scenario: it says it does not (§7.2.3).

**Citation leads.** Tory–Möller 2005 "Do expert reviews work?" (CG&A); Zuk et al. 2006
heuristics (BELIV); Saraiya et al. 2006 longitudinal insight study (TVCG 12(6)); Seo and
Shneiderman 2006 rank-by-feature case studies; Hilbert–Redmiles on predictive evaluation;
Munzner 2009 nested model; Heer–Bostock 2010 crowdsourcing graphical perception; forward:
Isenberg 2013 (carded), later BELIV reviews.

**Decision proposed.** adopt — as the vocabulary for the DECISIONS row: name the
scenario of each check and limit its claim to that scenario. It costs only a column.

## lebo-2013-provo

```yaml
title: "PROV-O: The PROV Ontology; with PROV-DM: The PROV Data Model"
authors: Timothy Lebo, Satya Sahoo, Deborah McGuinness (eds., PROV-O); Luc Moreau, Paolo Missier (eds., PROV-DM)
year: 2013
venue: W3C Recommendations, 30 April 2013
doi: none
record: https://www.w3.org/TR/2013/REC-prov-o-20130430/ and https://www.w3.org/TR/2013/REC-prov-dm-20130430/
fulltext: https://www.w3.org/TR/prov-o/ ; https://www.w3.org/TR/prov-dm/
local: /home/tux/graphlab/papers/r10-users/2013-w3c-provo.html sha256:6b96671ab84faf12ce3f041aca12c3f93a6df2ed242348810743179a68e69555 ; /home/tux/graphlab/papers/r10-users/2013-w3c-provdm.html sha256:5c925c21bc96c285b25017c3b90d82cf74251d07713b71fcb81ca60f873c9e88
read: partial
read_parts: [PROV-O §1, §2 (at a glance), §3.1 Starting Point terms with Example 1, start of §3.2; PROV-DM §1, §2 (core structures, Table 2, extended structures, Table 3); PROV-JSON status header only]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [soilandreyes-2022-rocrate]
```

**Problem and contract.** A W3C standard model for provenance: "a record that describes
the people, institutions, entities, and activities involved in producing, influencing,
or delivering a piece of data" (PROV-DM §1). PROV-DM is the abstract model; PROV-O is its
OWL2/RDF form. Standards, not studies: nothing here is evaluated with users.

**How it works (core terms).**
- `Entity`: a thing with fixed aspects (a file, a result). `Activity`: something that
  occurs over time and uses or generates entities. `Agent`: bears responsibility
  (PROV-O §3.1; PROV-DM §2.1).
- `used` (activity → entity; usage is the start of utilizing), `wasGeneratedBy` (entity →
  activity; generation is the completion of production), `startedAtTime`, `endedAtTime`.
- `wasDerivedFrom` (entity → entity). Usage plus generation is necessary but not
  sufficient for derivation; it must be asserted (PROV-DM §2.1.2).
- `wasAttributedTo` (entity → agent), `wasAssociatedWith` (activity → agent),
  `actedOnBehalfOf`. `SoftwareAgent` is "running software" (PROV-DM §2.2.1.1).
- `Plan` (the steps an agent intended) can be attached to an association (PROV-DM
  §2.2.1.2). `Bundle` holds provenance of provenance (§2.2.2).
- PROV-O groups terms into Starting Point (12 terms), Expanded and Qualified (PROV-O §2).
- Neither document defines a JSON form. PROV-JSON exists as a W3C Member Submission of
  24 April 2013 (header checked only), not a Recommendation.

**Results, with their conditions.** Not applicable (standard). Example 1 of PROV-O shows
a chart derived from aggregated data with times, agents and inputs in about 40 lines of
Turtle.

**Limits.** No user evidence that PROV exports are used by analysts. RDF/OWL tooling is
heavy for a Rust/Python engine; the JSON form is a submission, not a standard. Read
partially: constraints (PROV-CONSTRAINTS), PROV-N and the qualified terms were not read.

**Takeaways for Everygraph.**
1. *Mapping of the `.eg` record* (`docs/spec/eg-container.md` § 6) to PROV terms:
   - the provenance record → one `Activity`; `operation` → its type or label;
     `started`/`finished` → `startedAtTime`/`endedAtTime` (an unknown time is omitted);
   - `engine` → a `SoftwareAgent` linked by `wasAssociatedWith`;
   - each input (name, bytes, modified, digest) → an `Entity` the activity `used`, with
     the digest as its identifier (for example `urn:blake3:<hex>`);
   - the result section → an `Entity` that `wasGeneratedBy` the activity and
     `wasDerivedFrom` the graph entity (identified by the graph identity);
   - `parameters` → attributes of the activity, or a `Plan` entity holding them;
   - no human agent is recorded, so no `wasAttributedTo` unless the user supplies one.
   The mapping is direct: the record already holds what PROV's starting-point terms need.
   That is a good sign for the record's design, and it costs nothing to say so in the spec.
2. *Is a PROV-JSON export worth it?* Not for 0.1. Cost is small (a read-only function of
   about 100 lines over existing records), but the evidence for demand is absent: no work
   read in this cluster shows analysts consuming PROV files, and RO-Crate itself moves
   detailed PROV out of its main metadata (soilandreyes-2022-rocrate §4.1.2). Cheaper
   first step: name the fields of the "About this map" panel and the caption line with
   PROV's words (made by, from, with, when), and document the mapping above in
   `eg-container.md` § 6 as a note.
3. *Privacy.* A PROV export of an `.eg` record carries input paths and mtimes; it must
   never be written into or beside a summary `.egmap` (m5-15). Apply the same filter as for
   the RO-Crate sidecar.
Cheapest falsifiable test for demand: after 0.1, count requests for a provenance export in
the m8-09 feedback channel over one release cycle. Zero requests keeps it deferred.

**Safe claims and do-not-claim.** Safe: "Everygraph's provenance record maps onto the PROV
starting-point terms Entity, Activity, SoftwareAgent, used, wasGeneratedBy and
wasDerivedFrom." Do not claim "PROV-compliant" without an export that validates against
PROV-CONSTRAINTS. Do not call PROV-JSON a W3C Recommendation.

**Citation leads.** PROV-JSON (W3C Member Submission 2013); PROV-CONSTRAINTS; the `prov`
Python package (Southampton) for a validator; CWLProv for PROV inside a research object.

**Decision proposed.** defer (PROV-JSON export); adopt (document the mapping and use PROV
words in the "About this map" panel).

## ledo-2018-toolkits

```yaml
title: "Evaluation Strategies for HCI Toolkit Research"
authors: David Ledo, Steven Houben, Jo Vermeulen, Nicolai Marquardt, Lora Oehlberg, Saul Greenberg
year: 2018
venue: CHI 2018 (Proceedings of the 2018 CHI Conference on Human Factors in Computing Systems), paper 36
doi: 10.1145/3173574.3173610
record: crossref:10.1145/3173574.3173610
fulltext: author copy already in the earlier review's store (published layout, "Published at ACM CHI 2018")
local: /home/tux/graphlab/papers/human-factors/2018-ledo-toolkit-evaluation.pdf sha256:3c5230a6d52a1eb312c6f0db2c0c99ab01bf606a9b322b506dbfecfe86d4ab63
read: full
read_parts: [abstract, Introduction, What is a toolkit, Methodology, Types 1–4 with challenges and opportunities, Discussion, Limitations, Conclusions; Tables 1–2 not readable in the text extraction]
retrieved: 2026-11-30
area: r10-users
cites: [greenberg-2008-harmful]
cited_by: []
```

**Problem and contract.** How are HCI toolkits evaluated, and what does each strategy
show? A meta-review of 68 toolkit papers: 58 from CHI, UIST, DIS, Ubicomp, TEI,
MobileHCI since 2000 (keywords toolkit, design tool, prototyping tool, framework, API),
plus 10 chosen for impact (D3, Piccolo/Jazz, Context Toolkit) (Methodology). The authors
all build toolkits and say this may bias them (Limitations).

**How it works.** One author open-coded a subset; four others did focused coding of all 68;
codes grouped into four strategies (Methodology). The counts are frequencies, "not
necessarily indicative of a strategy's overall appropriateness" (Methodology).

**Results, with their conditions.**
- Demonstration: 66 of 68 papers; alone in 19, combined in 47 (Type 1). Techniques: novel
  examples, replicated examples, case studies (5 of 68), design-space exploration, how-to
  scenarios.
- Usage studies: 35 of 68; alone in only 1; combined with demonstration in 33 and with
  technical evaluation in 9 (Type 2). Techniques: usability study, A/B comparison,
  walkthrough demonstration, observation, take-home study; Likert questionnaires;
  interviews (12 papers).
- Technical performance: 18 of 68 (Type 3): thresholds (e.g. 30 fps), state of the art
  (e.g. D3 page load time).
- Heuristics: always combined with other methods; none of the papers used external
  evaluators (Type 4). Risk named: self-fulfilling heuristics, cherry-picking.
- Discussion: narrow usability studies with artificial tasks, small samples and
  non-representative users are "a widespread application of a weak mixed method approach"
  that may support unwarranted general usability claims ("Usability Studies (Still)
  Considered Harmful Some of the Time"). Evaluation success did not track toolkit success
  (Context Toolkit, D3).
- **Correction to `sota-human-factors.md` § 2:** it says "demonstration 47, usage studies
  35". 47 is the number of papers that combined demonstration with other methods;
  demonstration appears in 66 of 68. Usage 35 is right.

**Limits.** Sample of published papers only; one paper per toolkit; coding agreement not
reported; no outcome measure links a strategy to impact; recommendations are opinion.

**Takeaways for Everygraph.**
- Everygraph is a toolkit (Python/CLI engine) plus an application (viewer). For the
  engine, the paper backs what the plan already does: demonstrations (the ten user stories
  of `docs/api-sketch.md` § 1 as how-to scenarios and replicated examples), technical
  benchmarks against the state of the art, and a heuristic pass that is honest about which
  heuristics are dropped (Type 4 "Transparency"). Where: m7-10 tutorials, m8-08 release.
- For m8-08's gate: an agent walkthrough by the authors' own tooling is a heuristic pass
  by insiders, the case the paper flags as biased (Type 4: no external evaluators). Name it
  so, and keep an external review after 0.1, as the plan does.
- "Take-home study" (Type 2, technique 5) is a cheap way to get people after 0.1: give a
  few early adopters the package and a week, collect what they build and where they got
  stuck. It answers "who can use it" better than a 5-task lab session.
- State the claim first and pick the method from it ("if the evaluation were removed, what
  would the paper lose?", Discussion). Applied to m5-06: the claim is "a new user can find
  a node, describe its community and find a connection without help"; the method should
  measure that and nothing wider.

**Safe claims and do-not-claim.** Safe: "in 68 toolkit papers, demonstration was used in 66
and usage studies in 35 (Ledo et al. 2018)". Do not cite "demonstration 47" as the
demonstration count.

**Citation leads.** Olsen 2007 (UIST, usability trap, toolkit heuristics); Blackwell &
Green cognitive dimensions questionnaire; Myers, Hudson & Pausch 2000 "Past, present and
future of user interface software tools"; Hartmann et al. 2006 d.tools ("first-use study");
data at https://github.com/davidledo/toolkit-evaluation.

**Decision proposed.** adopt (claim-first choice of method; label the m8-08 walkthrough an
insider heuristic pass; consider a take-home study after 0.1).

## lee-2006-graphtasks

```yaml
title: Task taxonomy for graph visualization
authors: Bongshin Lee, Catherine Plaisant, Cynthia Sims Parr, Jean-Daniel Fekete, Nathalie Henry
year: 2006
venue: BELIV '06 (AVI workshop on BEyond time and errors), pp. 1–5
doi: 10.1145/1168149.1168168
record: openalex:W2107139603
fulltext: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/12/Lee_beliv06.pdf (author copy on Microsoft Research; the HAL copy hal-00851754 is behind an anti-bot wall)
local: /home/tux/graphlab/papers/r10-users/2006-lee-taxonomy.pdf sha256:3ffcd9287b6b54c79d2d15aa68ef2f016ff971d521b22f80b460cd524614512d
read: full
read_parts: [§1–9, Table 1, Table 2]
retrieved: 2026-11-30
area: r10-users
cites: [amar-2005-lowlevel]
cited_by: [brehmer-2013-typology, pretorius-2014-mvntasks, saket-2014-grouptasks, li-2023-kgpractice, li-2023-networknarratives]
```

**Problem and contract.** A list of tasks "commonly encountered while analyzing graph data",
detailed enough for designers and for evaluators who compare graph tools (§1). It is a
position paper. The tasks come from example lists in a few domains (friend-of-a-friend,
food webs, gene ontology, airport routes), the InfoVis 2003 tree-task list, and the tasks
of earlier user studies (§1). No users were observed or interviewed for it.

**How it works.** Graph objects: nodes (degree, label, centrality, articulation points),
links (bridges, direction), paths, graphs, connected components, clusters (from links
only), groups (from attributes or user interest) (§2). Low-level tasks: Amar et al.'s ten
(Table 1) plus three: Find Adjacent Nodes, Scan, Set Operation (§3). Compound tasks in four
families, each decomposed into low-level tasks on objects (§4):
- Topology: adjacency (neighbours, their count, the node with most neighbours);
  accessibility (reachable set, within distance n); common connection (nodes linked to all
  of a given set); connectivity (shortest path, clusters, connected components, bridges,
  articulation points).
- Attribute-based: on nodes (nodes with a value), on links (neighbours by link type, the
  extreme-valued link).
- Browsing: follow path; revisit (return to a visited node).
- Overview: "a compound exploratory task to get estimated values quickly", e.g. the size
  of the network; finding patterns and outliers (§4.4).
High-level tasks left out of the scheme (§5): compare two or more graphs (common parts,
differences, missing or conflicting information); decide whether several nodes are the
same entity (duplicate authors); name groups or pick a representative of a cluster; how
the graph changed over time.

**Results, with their conditions.** There is no empirical result. Table 2 rates five tool
families (TreePlus, matrices, NVSS, classic node-link, NetLens) by object and task focus,
"assuming large graphs", with an explicit note that the table "does not claim to be
complete and fully accurate" and only illustrates the method.

**Limits.** Five pages; tasks chosen by the authors from small example domains; no
frequency of tasks in real work; node-centric (Pretorius et al. generalise it to links and
derived entities). "Overview" is one undifferentiated task. Scale is not a dimension.

**Takeaways for Everygraph.** Map of the families onto our surfaces (0.1 as specified in
`docs/api-sketch.md` § 3.2, § 5.1 and `design/preview/README.md`):

| Lee family / task | Python | CLI | Viewer |
|---|---|---|---|
| Adjacency, its count, most neighbours | `neighbors`, `degrees`, `top` | `query neighbors`, `run degrees --top` | inspection panel, links of the selection, colour by degree |
| Accessibility, within n | `khop(k=…)`, `bfs` | `query khop`, `run bfs` | none |
| Common connection | `common_neighbors` (2 nodes) | none | none |
| Shortest path | `path` | `query path` | path, "avoid hubs" toggle |
| Clusters, components | `communities`, `components` | `run …` | the map itself |
| Bridges, articulation points | none | none | none |
| Attribute on nodes / links | `filter(nodes=, edges=)` | `VIEW` filters | colour by a node property (m5-06) |
| Follow path, revisit | n/a | n/a | selection, breadcrumb, URL state; no visit history |
| Overview (estimate size, patterns) | `info` | `info` | map, caption, exact counts |
| Compare graphs; duplicates; name groups; change over time | none in 0.1 (#64 comparison not exposed) | none | time strip only; region names open (#63) |

Where it goes: the coverage table of the area synthesis, and a docs page (m7-10 or m5-12
"questions to ask of this map") that answers each family with one call or one view. Cost:
writing only. Cheapest test: script one task per row on a small known graph and check the
answer, as part of m7-10. Bridges and articulation points (Tarjan, linear time in memory)
are the one classic topology task with no surface; whether to add them is a plan decision
(m6-09-api-gaps), not evidence from this paper.

**Safe claims and do-not-claim.** Safe: "a widely used list of graph tasks (Lee et al.
2006) has these families; our surfaces answer these and not those." Do not claim the list
is complete, empirically grounded, or weighted by how often analysts do each task.

**Citation leads.** Ahn, Plaisant, Shneiderman, temporal network task taxonomy (HCIL
TR 2012-13, TVCG 2014); Valiati et al. BELIV'06 (operational/analytical/cognitive tasks);
infovis-wiki "Tasks Taxonomy for Graphs" (§8).

**Decision proposed.** adopt, as the checklist for the coverage table and for the task
list of m5-06/m7-10; not as evidence of what users need most.

## li-2023-kgpractice

```yaml
title: "Knowledge graphs in practice: characterizing their users, challenges, and visualization opportunities"
authors: Harry Li, Gabriel Appleby, Camelia Daniela Brumar, Remco Chang, Ashley Suh
year: 2023
venue: IEEE TVCG 30(1):584–594, 2024 (VIS 2023)
doi: 10.1109/TVCG.2023.3326904
record: arxiv:2304.01311
fulltext: https://arxiv.org/pdf/2304.01311 (v4, author's version)
local: /home/tux/graphlab/papers/human-factors/2023-li-kg-in-practice.pdf sha256:fb2c285301d0efa85d09d43d8046841f533c213a57c0b0f28bad61f5ec53eff0
read: full
read_parts: [§1–6, Table 1, Table 2, Fig. 2–3; §7 limitations skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [alspaugh-2019-futzing, kandel-2012-enterprise, lee-2006-graphtasks]
cited_by: [behrisch-2026-graphpolaris]
```

**Problem and contract.** Who uses knowledge graphs, what they do with them, what fails,
and what visualization could add. Interview study.

**How it works.** 19 practitioners, 8 organisations, recruited from the authors' contacts;
P1–P10 are from one FFRDC, P12/P15/P16 from one company (§3.1). Interviews of about one
hour, 18/19 by video; 15/19 recorded; three focus groups (§3.2). Slides with questions
and a walk-through of three KG tools. Thematic analysis by the two interviewers; code
counts reported only as "how many participants" (§3.3). Sample size by thematic saturation.

**Results, with their conditions.** All counts are out of 19, self-selected:
- Personas (§4.1, Fig. 2): Builders 12/19, Analysts 17/19, Consumers only 2/19.
- Scale (§4.2): thousands of nodes 8/19, millions 7/19, billions 4/19.
- Use cases: data catalogue 5/19, path discovery 9/19, with AI/ML 15/19.
- Tools: Neo4j/Cypher 7, RDF/SPARQL 6, NetworkX 4; for visualization Neo4j Bloom 7,
  Gephi 5, NetworkX 4, Cytoscape 4; 6/19 used none (§4.4).
- Challenges (§5): data quality 15/19 (missing, wrong, obsolete, duplicate entities);
  entity ambiguity 9/19; of the 9 doing path discovery, 4 have "chokepoint" nodes that
  flood path results; querying 11/19; lack of interim query results (P4: a 15-minute
  query that returns nothing); P16 wants to flag invalid associations so the flag
  survives rebuilds.
- Node-link diagrams used by 18/19; used by 9/12 Builders as "sanity checks"; 12/19 say
  they cannot be read by end users at scale; 9/19 call them "hairballs"; P12's users
  preferred a table to a custom graph GUI (§5.4).
- Wanted (§6): graph-abstracted views; "knowledge cards" per entity (5 participants use
  something similar); drill-down from a point of interest; collapse/expand regions;
  switch graph view ↔ table view keeping context; timelines of change; stable "static
  maps" to project data on, since force layouts change every load (§6.6, P12).

**Limits.** Consumers nearly absent (2/19), so claims about end users are second-hand.
Half the sample from one organisation. Counts come from collaborative coding without
agreement statistics. KGs are typed, attribute-rich graphs; transfer to plain edge lists
(our transfers example) is partial.

**Takeaways for Everygraph.** Map of their needs onto our surfaces:
- Chokepoints → our `path` with "avoid hubs" (V10) already answers it; cite in docs.
- Interim results → plan card, progress, `truncated` partial results (`docs/api-sketch.md`
  § 2.5) are level. Nothing to add.
- Knowledge cards → the inspection panel (V5). Their template adds temporal facts (first
  and last activity) and data sources: V5 already asks whether to add first/last activity;
  this card supports yes when a time column exists (m5-06).
- Graph ↔ table with context → `m.selection.nodes()` gives the table in Python; the
  viewer has no table view of a region's members. A "members as a table" panel (sorted,
  paged, exact) is also challenge 2 of the earlier review (non-visual route). One feature,
  two reasons; m5-06 or m5-16.
- Stable layout across loads → D14 determinism plus fixed layout across time windows (V11)
  are level, and a reason to keep both.
- Flags that survive rebuilds (P16) → no annotation surface exists; notes keyed by stable
  node id and region id (m4-06) would survive a rebuild only for node notes, since region
  ids change when the graph changes. Record as a lead for an annotation issue, not now.
- Duplicate entities, entity resolution → no surface; out of scope for an engine, but
  `ingest` could report suspected duplicate ids (case or whitespace variants) cheaply.
Cheapest test: replay P12's case — give 3 agent sessions (m5-06 protocol) a region and
ask for its top 10 members with the panel only, then with a table view.

**Safe claims and do-not-claim.** Safe: "in 19 interviews, 12 said node-link diagrams are
unreadable for end users at scale (Li et al. 2023)". Do not say "users prefer tables": one
team's report (P12) plus the authors' interpretation, with 2 Consumers in the sample.

**Citation leads.** Lissandrini et al. 2022 position paper on KG exploration; Dagstuhl
22031 report on graph databases and network visualization; Husain et al. multi-scale
biomedical KG; GraphPolaris (2026), which builds on this study (card written).

**Decision proposed.** adopt (table view of region members; first/last activity in the
panel when time exists); monitor annotation demand.

## li-2023-networknarratives

```yaml
title: "NetworkNarratives: data tours for visual network exploration and analysis"
authors: Wenchao Li, Sarah Schöttler, James Scott-Brown, Yun Wang, Siming Chen, Huamin Qu, Benjamin Bach
year: 2023
venue: CHI 2023 (Proceedings of the CHI Conference on Human Factors in Computing Systems)
doi: 10.1145/3544548.3581452
record: crossref:10.1145/3544548.3581452
fulltext: https://arxiv.org/pdf/2303.06456 (v1)
local: /home/tux/graphlab/papers/r10-users/2023-li-networknarratives.pdf sha256:c7f3f3dd4e4100e1b272ab5c3ab4c14160020031658024c742d2594cb0f19eaf
read: partial
read_parts: [abstract, §1, §3 (method, interviews, goals G1–G6), §4 first half (tour list), §7 (expert and novice studies), §8 results start, limitations and discussion; interface §5–6 skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [alkadi-2022-barriers, lee-2006-graphtasks]
cited_by: []
```

**Problem and contract.** Free-form network tools leave novices without strategy and cost
experts repeated manual steps. The paper proposes "data tours": scripted slide sequences
of templated facts about a given network.

**How it works.** Method (§3.1): review of task taxonomies (102 facts tagged, "too
ambiguous" as a taxonomy), review of published analyses, and one-hour interviews with 5
network analysts (archaeology, history, health, two social scientists). Ten tours (§4):
network overview, subgraph overview, community exploration, centrality, subgraph
comparison, compare two nodes, ego network, and others. Facts are templates filled from
the data ("This network has N nodes"), shown as node-link slides with captions.

**Results, with their conditions.**
- Interviews (§3.2): all 5 switch between tools (igraph, tidygraph for metrics; Visone,
  Gephi for pictures; GIS; own scripts); they export subnetworks and lose track of them,
  and an export "cannot easily be linked back to its context"; social scientists start
  from global metrics, historians from nodes, ego networks and time slices.
- Expert study: 8 analysts (the 5 plus 3), one-hour think-aloud sessions on own data;
  qualitative only.
- Novice study: 14 postgraduates, within-subject, Tours vs free-form, 10 min each, small
  networks (25 nodes / 600 links; 786 nodes / 10,000 trips) (§7.2). Novices visited 31.1
  slides on average, about 17 s each; spent 8:48 with tours vs 5:00 free-form; rated tours
  +3.71 on an 11-point "learned more in less time" scale (Fig. 4g); tours "well
  communicated" 4.71/5 (Fig. 4e). No accuracy measure, by design.

**Limits.** 5 + 8 experts, 14 novices; small networks; self-rated outcomes; time spent is
not efficiency; possible demand effects (the authors note a mindset effect). Motif facts
dropped for cost. Not tested beyond tens of thousands of links.

**Takeaways for Everygraph.**
- The interview finding "exports lose their link to the main network" is what our design
  avoids: `subgraph` is a view of the same graph, `m.selection` maps back, region ids are
  stable (m4-06). Cite as outside support; nothing to build.
- Tool switching between metrics and pictures is the gap our Python + map pair closes
  (same file, same ids). Same message as Alspaugh's recommendation 1.
- Tours themselves: a templated "facts" sequence is cheap for us because every fact is an
  exact number we already compute (counts, densest region, top nodes, strongest link). An
  "overview" fact list could feed the caption, `info`, and the MCP "region card"
  (earlier review challenge 8). But Alspaugh's analysts distrust automatic insight, and
  the novice gain here is self-rated. Do not build tours for 0.1; keep a fact template
  list as the content of `info` and the region card.
- Novices lack goals (G1, citing AlKadi): supports the m5-12 "questions to ask" page.

**Safe claims and do-not-claim.** Safe: "five interviewed network analysts all switched
between metric and visualization tools (Li et al. 2023)". Do not claim tours improve
analysis; no accuracy or insight quality was measured.

**Citation leads.** The Vistorian; DataShot (fact sheets); Shu et al. 2024 pattern
explanation (arXiv 2408.01272); Yang and Goodwin 2019 what-why analysis of expert
interviews.

**Decision proposed.** defer tours; adopt the fact list as content for `info` and the
region card.

## li-2024-altgeoviz

```yaml
title: "AltGeoViz: Facilitating Accessible Geovisualization"
authors: Chu Li, Rock Yuren Pang, Ather Sharif, Arnavi Chheda-Kothary, Jeffrey Heer, Jon E. Froehlich
year: 2024
venue: IEEE VIS 2024 short paper (2024 IEEE Visualization and Visual Analytics (VIS), pp. 61-65)
doi: 10.1109/VIS55277.2024.00020
arxiv: 2406.13853
record: crossref:10.1109/VIS55277.2024.00020
fulltext: https://arxiv.org/pdf/2406.13853 (v3, 9 Dec 2024)
local: /home/tux/graphlab/papers/r10-users/2024-chu-altgeoviz.pdf sha256:bf400ff299d0ad9f7b45edf41e4df4e4c7981d8be51dd401f6e61bb03cd17603
code: https://github.com/makeabilitylab/altgeoviz (not read; licence not checked)
read: full
read_parts: [Abstract, §1-5, Table 1 (alt-text template), Table 2 (keys and announcements), Fig. 1-3 captions and images, references. Tables 1-2 read from the rendered PDF pages 2-3, because they are images. Supplementary material (participant table, task performance, Likert details) not read]
retrieved: 2026-11-30
area: r10-users
cites: [zong-2022-screenreader, sharif-2021-screenreader, sharif-2022-voxlens, elavsky-2023-datanavigator]
cited_by: []
```

**Problem and contract.** Interactive maps (choropleths) are closed to screen-reader
users; static alt text cannot follow pan and zoom. AltGeoViz generates a text summary of
the current viewport and updates it as the user pans and zooms with the keyboard. Scope:
choropleth maps of the 48 contiguous US states and 3,222 counties (§ 2.3), one numeric
variable per map.

**How it works.**
- Keys (Table 2): `m` enters the map; arrows pan by a fixed number of pixels; `+`/`-` zoom;
  `i` speaks the summary; `l` speaks the four corners of the view. The data unit switches
  from state to county with the zoom level (Fig. 1).
- What is spoken on each viewport change (Table 2, § 2.2): only the action and the new
  centre, then a hint: "Moved right, now centered on Missouri. Press i to hear more
  information"; for zoom, "Zoomed in, now at county level centered on ...". The full
  summary is on demand (`i`), not automatic. The design follows "overview first, detail on
  request" (§ 2.2).
- Summary template (Table 1): heading ("Map of [dataset] in [unit]"); boundary (the
  regions at the four corners); zoom level (what zoom in or out would show); spatial trend
  ("high in the [location]; low in the [location]"); extremum (highest and lowest unit
  with values); mean of the units in view.
- Spatial trend (§ 2.1, Fig. 2-3): split the smaller of the data bounding box and the
  viewport into a 3x3 grid; assign each polygon to the cell of its centroid; rank cells by
  mean value; report a group of 4, else 3, else 2 adjacent cells with consecutive top or
  bottom ranks as "top-right", "left", "diagonal" and so on; otherwise "no particular
  regions with high/low ...".
- Evaluation (§ 3): 5 screen-reader users recruited through mailing lists, remote over
  Zoom, own screen reader, one hour, a $30 gift card. Tutorial on population density;
  task on the share of transit commuters, three questions (the highest region; with pan
  and zoom, the highest county there and its value; the highest state and a comparison).
  Semi-structured interview and 7-point Likert items (usability, usefulness, mental
  load). Qualitative open coding by one researcher, themes checked by a second.

**Results, with their conditions.**
- Task completion: 4 of 5 participants (§ 4.1, RQ1). Times, errors and per-question
  results are only in the supplementary material (not read).
- Likert, 7 = most positive, n = 5 (§ 4.1, RQ2): easy to request data mean 7 (SD 0);
  understood the summaries mean 6.8 (SD 0.4); knew where they were on the map mean 6.4
  (SD 0.9). Mental demand mean 5 of 7 (SD 1.0) (§ 4.1, RQ4); the text says 7 is the most
  positive but also explains the 5 as high load from novelty, so the direction of this
  item is unclear.
- The main failure was navigation (§ 4.1): the participant who failed could not reach the
  wanted place; fixed-pixel panning often did not change the centred region, so several
  key presses produced no news. P1, P4 and P5 expected arrows to move between discrete
  regions, not to slide a window. Leaving the data area gave only "Currently out of
  bounds".
- Location awareness relied on prior knowledge of US geography (P1 warned it would be
  hard for unfamiliar regions, § 4.1).
- Requests (§ 4.2): search to jump to a named region (P3, P4, P5), a "back to home" key
  (P1), one-letter navigation (P2), a list of the units in the current view (P5), a data
  table beside the map (P1: "I want to just select the state of Kansas instead of having
  to arrow all the way around"), comparison of two regions (P2, P4).
- The authors conclude that navigation struggles likely come from mental models of linear
  web navigation, and that text search and data tables should be added (§ 5).

**Limits.** Authors: qualitative study, five users, a first prototype. Mine:
- n = 5, no comparison condition (no baseline such as a table or static alt text), no
  measured time or accuracy in the paper. "Previously infeasible" is the participants'
  report, not a measurement.
- Ceiling Likert ratings from five people who received a gift card and met the designers
  over Zoom: demand effects are likely.
- The map has meaningful geography and well-known names. The 3x3 "top-right" summary
  only means something because position on a US map means something.
- Small scale: at most 3,222 units, two levels (state, county).
- One researcher coded; no agreement statistic.

**Takeaways for Everygraph.**
1. Free pan and zoom with a viewport summary is a complement, not an alternative, to the
   ARIA tree of `plan/issues/m5-16-nonvisual-navigation.md`. The study's own failure mode
   (§ 4.1) and the users' requests (§ 4.2: search, home key, discrete moves between
   regions, a table of what is in view) are what m5-16 already plans as structural moves,
   Home to root, search landmarks and "children as a table". This is weak support (n = 5,
   one map) but it points the same way as zong-2022-screenreader.
2. Do not port the 3x3 spatial-trend summary. In Everygraph's map, position comes from a
   layout and "distance is not a measurement" (the caption strip, `design/preview/README.md`
   V12). "High in the top-right" would describe a layout artefact. The equivalent content
   is structural: the largest children, the strongest connection, "shown X of Y".
3. Worth adopting from Table 1 and 2: announce only a short delta on each move (where you
   are now, at which level) and give the full description on a key; say what zoom in or
   out would show ("zoom in to see the 12 sub-regions"). This matches m5-16's "level
   spoken only when it changes". Where: the description template of m5-16. Cost: low.
   Test: in the agent session, count how often a move produces an announcement with no
   new information; the target is zero.
4. If the viewer keeps a canvas pan for sighted users, a screen-reader user who pans
   should hear which region is now centred or focused, never a silent move. A synced
   highlight (m5-16) needs the reverse too: what the sighted helper zoomed to should be
   readable as the focused tree node.

**Safe claims and do-not-claim.**
- Safe: "In a qualitative study with 5 screen-reader users, keyboard pan and zoom with
  on-demand viewport summaries let 4 of 5 complete a choropleth exploration task; the main
  problems were navigation, and users asked for search, a home key and a table (Li et al.
  2024, § 4)."
- Do not claim: that viewport summaries are effective or efficient (no measures, no
  baseline); that the approach scales beyond two levels and 3,222 units; that it applies
  to abstract maps with no meaningful geography; that it supports or refutes the ARIA tree
  directly (not tested).

**Citation leads.** Zhao, Plaisant, Shneiderman, Lazar 2008 (iSonic, keyboard navigation
of a region hierarchy on a map, [35], already in leads); Sharif et al. ASSETS 2022 (geospatial
information extraction for screen-reader users, [26], already in leads); Thomas et al. 2008
Atlas.txt ([31]) and Thomas and Sripada 2008 ([30]) on data-to-text for geo-referenced data;
Fan et al. TACCESS 2023 (accessibility of 15 web geovisualizations, [8]); Stockman and
Metatla 2008 (screen readers and web cognition, [29]).

**Decision proposed.** monitor, with one adoption into m5-16's description template (short
delta per move, full description on request, say what zooming would reveal). Reject the
spatial-trend summary for Everygraph. Keep the ARIA tree as the primary route.

## li-2024-linkq

```yaml
title: "LinkQ: An LLM-Assisted Visual Interface for Knowledge Graph Question-Answering"
authors: Harry Li, Gabriel Appleby, Ashley Suh
year: 2024
venue: IEEE VIS 2024 (short paper)
doi: 10.1109/vis55277.2024.00031
arxiv: 2406.06621
record: crossref:10.1109/vis55277.2024.00031
fulltext: https://arxiv.org/pdf/2406.06621 (v2, author's version)
local: /home/tux/graphlab/papers/r10-users/2024-li-linkq.pdf sha256:e4082e88fe7dfd8e8986d0d2fc3fc4751449129223c71a3280fc90a3449d5e51
code: https://github.com/mit-ll/linkq (not read)
read: full
read_parts: [§1–7, Fig. 1–3, Table 1; supplemental material not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** People who are not fluent in SPARQL want answers from a knowledge
graph (Wikidata). An LLM writes the query, but LLMs invent entity IDs (Fig. 2: ChatGPT wrote
three failing queries in a row with wrong IDs, e.g. "wd:Q98" for gold medal, which is the
Pacific Ocean). LinkQ makes the LLM look IDs up in the graph and shows the user what it
found, so answers come only from graph data.

**How it works.** A state machine (Fig. 3): the LLM clarifies vague questions; then it asks
the system to fuzzy-search entities, list an entity's properties and relations, and traverse
multi-hop paths through the Wikidata API (§3.2); only then it writes the query, with an
explanation of how the question maps to the query (§3.3). The user sees a preview before
running it (G3): a query editor with history, an entity-relation table (ID, label,
description for each ID in the query), and a query graph (triple patterns drawn as a
node-link graph; known entities blue, unresolved variables orange) (§4.1). Results: an
exportable table plus an LLM summary; for empty results the LLM guesses what went wrong
(§4.3). GPT-4, chosen over Code Llama and Mistral as "most consistent" (no data shown).
About 10–15 s per question (§3.3).

**Results, with their conditions.** A demonstration with five data scientists who work with
KGs (two of them had helped design the system), three use cases, six fixed questions
(Table 1), plus free-form questions, then a semi-structured interview (§5). Observations:
participants caught a wrong ID (Best Director instead of Best Picture) through the
entity-relation table; Q6 gave a syntactically correct but wrong answer (a feet/metre unit
error), flagged by the LLM summary; in free-form questions meant to break it, "2/3 cases"
gave correct SPARQL and IDs (§5.1; the count of questions is not given). All participants
said the table and query graph, being from the KG, raised their confidence; one forgot which
output came from the LLM and which from the KG and asked for a visual distinction; none
wanted more charts (§5.2).

**Limits.** Formative demonstration, not an evaluation: n = 5, two co-designers, no tasks
timed, no accuracy rate, no baseline (the authors defer a comparison with RAG and NLP
approaches to future work, §6). "Increase trust" is self-report; nobody measured whether the
table makes users catch more errors. The authors note "a great deal of necessary
hand-holding" of the LLM (§6). One KG (Wikidata) with a good search API.

**Takeaways for Everygraph.**
- Show the work, separate the sources. The useful pattern is: every number an agent states
  is traceable to a tool call, and the user can see the calls and their exact results apart
  from the LLM's prose. For m9-02: each tool result carries the call (tool, arguments,
  budget, truncated flag) and a stable "open this on the map" link; the docs recommend hosts
  show them. Where: m9-02 scope; also the evaluation (check that numbers in the answer
  equal numbers in some tool result). Cost small. Evidence level: a 5-person demo, so this
  is a design choice, not a proven effect.
- ID lookup before use. LinkQ's main fix is that the LLM never invents IDs; it searches,
  then uses returned IDs. Everygraph's search tool should return ids with label, kind and
  region path, and other tools should reject unknown ids with a "did you mean" list
  (`ux-contract` § 6.1 style). Test: an evaluation question with an ambiguous label.
- Mark LLM text vs engine data visually (the one participant who confused them). This
  applies if the viewer or a notebook widget ever shows agent output.
- Does not support "agents need a map view": participants wanted no extra charts.

**Safe claims and do-not-claim.** Safe: "LinkQ grounds LLM-written KG queries by making the
LLM look up IDs and by showing users the resolved entities and the query structure; five KG
practitioners found this useful (Li et al. 2024)". Do not claim it improves accuracy or
error detection: nothing was measured.

**Citation leads.** Li et al. 2023 "Knowledge graphs in practice" (same group, TVCG); Lissandrini
et al. 2022 "Knowledge graph exploration systems: are we lost?" (CIDR); text-to-SPARQL
benchmarks (e.g. LC-QuAD 2.0); Mitra et al. conversational visualization interfaces.

**Decision proposed.** adopt (as a design pattern for m9-02: traceable calls, ID lookup,
"open on the map" links), labelled as formative evidence.

## li-2024-prograph

```yaml
title: "Can Large Language Models Analyze Graphs like Professionals? A Benchmark, Datasets and Models"
authors: Xin Li, Weize Chen, Qizhi Chu, Haopeng Li, Zhaojun Sun, Ran Li, Chen Qian, Yiwei Wei, Zhiyuan Liu, Chuan Shi, Maosong Sun, Cheng Yang
year: 2024
venue: NeurIPS 2024 Datasets and Benchmarks
arxiv: 2409.19667
record: arxiv:2409.19667
fulltext: https://arxiv.org/pdf/2409.19667
local: /home/tux/graphlab/papers/r10-users/2024-li-prograph.pdf sha256:ceec0e5b56068a7c658e1dcb6e75c5b6f768d41b8d37fdcb73754850d5dec189
code: https://github.com/BUPT-GAMMA/ProGraph (not read)
read: partial
read_parts: [abstract, §1–7 in full, Tables 1–5, Fig. 1–6; appendices (limitations A, examples, annotation manual, extra results G–H) not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph]
cited_by: []
```

**Problem and contract.** Can LLMs analyse graphs "like professionals", that is, by
writing Python with graph libraries instead of reasoning over the edge list? The closest
published proxy for m8-02's "agent writes code from the docs" check.

**How it works.** 512 hand-made problems (Table 2) over six libraries: NetworkX and igraph
(basic graph theory), CDlib, graspologic, Little Ball of Fur (clustering, sampling),
Karate Club (embeddings). Easy = one API call (300), hard = several (212). Question types:
true/false 39, calculation 385, drawing 32, hybrid 56. Questions rephrased by GPT-4 turbo
in role-play style and checked by hand (§3.3). Metrics: pass rate (code runs) and accuracy
(result matches the reference run). Grading by GPT-4o from the execution result; for
drawing, the share of key APIs used. GPT-4o grading agreed with itself 98.9% and with one
human 97.5% (Table 3; measured on answers of one model). LLM4Graph: 1,413 API doc entries
and 29,260 generated single-API QA pairs (Table 4), used as RAG for closed models (top-K
API docs, K = 3, 5, 7) and as fine-tuning data for Llama-3-8B and DeepSeek-Coder-7B.

**Results, with their conditions.**
- Without docs (Table 5), overall pass rate / accuracy: GPT-4o 60.2% / 36.3%; Claude 3 Opus
  55.9% / 34.7%; GPT-4 turbo 59.6% / 31.2%. Basic graph theory (NetworkX/igraph): GPT-4o
  69.9% / 48.1%. Statistical learning: GPT-4o 48.7% / 21.4%. Embeddings: at most 14.5%.
- Retrieved API docs raise accuracy by more than 5 points for all four top models, and by
  more than 10 for Gemini 1.5 Pro and Claude 3 Opus at K = 5; more docs plateau (§5.3,
  Fig. 3). Abstract: 37–46% with RAG.
- Fine-tuned 7–8B models with Doc+Code reach 45–47% (abstract; Fig. 4).
- Hard (multi-API) problems: best closed model 32.5% (§6.1, Fig. 5c).
- Errors of the best models (Fig. 6): AttributeError and TypeError are common to all
  models ("difficulty in memorizing ... the attribute of class objects ... and the type of
  returned results"); GPT-4 turbo makes SyntaxError, Claude 3 Opus ImportError.

**Limits.** Small graphs written inline in most questions (the example has 6 edges); the
"up to 10^6" in Table 1 is not shown in a result. LLM grader. One run, no intervals.
2024 models. Code was executed; pass rate is real, but accuracy depends on GPT-4o's match.
Library versions not stated in the parts read.

**Takeaways for Everygraph.**
- m8-02's docs check is the right idea, and ProGraph shows its form: run the code, count
  runnable vs correct, classify exceptions. Add the error classes of Fig. 6 to the check's
  report (wrong attribute, wrong return type, hallucinated import).
- The dominant failure is getting attributes and return types wrong, not the algorithm.
  For Everygraph: few result types with the same shape (columnar tables, api-sketch § 2),
  a `__repr__` that names the columns, type stubs shipped with the wheel, and error
  messages that name the right attribute ("no column `score`; columns are: node, rank").
  Where: m8-02 (docs), #81 (Python API), `ux-contract` § 6.1. Cost small.
- Retrieved API docs help, then plateau (Fig. 3). An `llms.txt`-style single page of
  signatures and return shapes is a cheap test. Test: run the m8-02 check with and without
  that page; count wrong calls.
- Multi-call tasks are much harder (32.5%). The ten user stories are mostly multi-call;
  expect low pass rates at first and track the trend per release, not the level.
- Do not publish the score as usability evidence (same reason as meng-2025-revisiting).

**Safe claims and do-not-claim.** Safe: "in ProGraph, GPT-4o wrote correct NetworkX/igraph
code for 48% of basic graph-theory problems without docs (Table 5), and API docs added
5–10+ points (Fig. 3)". Do not claim it measured scale: the graphs are small.

**Citation leads.** GraphInstruct (Luo et al. 2024); GPT4Graph (Guo et al. 2023); LLM4DyG
(Zhang et al. 2024); later work on agents for graph analytics with library calls (to
search: GraphTeam, Graph-Agent-style 2025 papers).

**Decision proposed.** adopt (as the template for m8-02's docs check: executed code,
pass rate, accuracy, error classes).

## li-2024-visiongraph

```yaml
title: "VisionGraph: Leveraging Large Multimodal Models for Graph Theory Problems in Visual Context"
authors: Yunxin Li, Baotian Hu, Haoyuan Shi, Wei Wang, Longyue Wang, Min Zhang
year: 2024
venue: ICML 2024 (PMLR 235)
arxiv: 2405.04950
record: arxiv:2405.04950
fulltext: https://arxiv.org/pdf/2405.04950 (v1)
local: /home/tux/graphlab/papers/r10-users/2024-li-visiongraph.pdf sha256:83c2b8e9e5c7423ae8b7930108e46e62d510ac2fd55636cd04bd823fa695253a
read: partial
read_parts: [abstract, §1, §3 benchmark (Table 1), §4.1 perception results, Table 3, §4.2]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** How well do large multimodal models read a drawn node-link graph
(count nodes, list edges) and solve graph problems (connectivity, cycles, shortest path,
flow, matching, Hamiltonian path) from the picture?

**How it works.** A benchmark of rendered small graphs in easy, medium and hard sets by node
count (Table 1), with two perception questions and one problem per image. GPT-4V, Gemini
Pro, Qwen and fine-tuned open models are tested; the authors add a description-program-
reasoning chain.

**Results, with their conditions.** All models have "inferior perception accuracy for
graphical structures" (abstract). For edge recognition the error rate was higher than the
correct rate for every model (§4.1). Zero-shot connectivity accuracy: GPT-4V 46.49%, Gemini
40.97% (Table 3); fine-tuned open models reached about 62–68%.

**Limits.** Small synthetic drawings (tens of nodes); 2024 models; no maps, no zoom, no
regions.

**Takeaways for Everygraph.** A model reading a screenshot cannot be trusted to read
structure from a node-link picture even at tens of nodes. An agent-driven viewer session
must read counts and identities from the accessibility tree and the panels, never infer
them from the canvas. This also says that Everygraph's design choice to print exact counts
in text beside the map (caption, inspection panel) is what makes an agent session
possible at all. Where: m5-06 and m5-16 session protocol; m9-02 (an agent should call
tools, not look at the map). Cost: none. Test: ask an agent session to report a region's
node count from the canvas alone and from the panel; compare with the file.

**Safe claims and do-not-claim.** Safe: "multimodal models misread edges of small drawn
graphs more often than they read them right (Li et al. 2024)". Do not extrapolate the
numbers to current models; re-test.

**Citation leads.** NLGraph (Wang et al. 2023); GITA (Wei et al. 2024); VisionGraph
follow-ups 2025–2026.

**Decision proposed.** monitor (re-test with the model used for the sessions).

## liu-2008-identity

```yaml
title: Towards identity anonymization on graphs (read via the extended chapter "Towards identity anonymization in social networks", Clarkson, Liu, Terzi 2010)
authors: Kun Liu, Evimaria Terzi (chapter adds Kenneth L. Clarkson)
year: 2008
venue: SIGMOD 2008; chapter in Link Mining: Models, Algorithms, and Applications (Springer 2010), pp. 359–385
doi: 10.1145/1376616.1376629   # chapter: 10.1007/978-1-4419-6515-8_14
record: openalex:W1998091733 ; crossref:10.1007/978-1-4419-6515-8_14
fulltext: https://cs-people.bu.edu/evimaria/papers/chapter.pdf (Terzi's page; the chapter, not the SIGMOD paper)
local: /home/tux/graphlab/papers/r10-users/2010-clarkson-identity.pdf sha256:bbdcf620471bff75b47f42588aff4443879b44a88a08c77402b9dd8a0785eb3e
read: partial
read_parts: [chapter §1–3 (definitions, Problems 1–3), DP algorithm, experiments section (datasets, L1 cost, CC, APL), Fig. 3–7 captions; SIGMOD original not read]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore, hay-2008-resisting]
cited_by: [hay-2008-resisting, ji-2017-survey, wang-2019-graphprotector]
```

**Problem and contract.** An adversary knows the degree of a target. A graph is k-degree
anonymous if every degree value occurs at least k times. Find the k-degree-anonymous graph
reachable with the fewest edge additions/deletions.

**How it works.** Two steps: (1) a dynamic programme turns the sorted degree sequence into a
k-anonymous one with minimum L1 change, O(n^2), then O(nk) using the fact that no group needs
more than 2k−1 members; (2) build a graph with that sequence close to the original (greedy swap,
supergraph). Data: synthetic random, small-world, scale-free graphs; Enron (151 users), a power
grid, co-authors (7,955 authors).

**Results, with their conditions.** Anonymization cost grows with k and is highest on scale-free
graphs because hub degrees must move a lot (text on Fig. 4a). Clustering coefficient changes
little; the largest gap reported is 0.24 on co-authors at k = 100 with one algorithm. Greedy Swap
changes 0.12 of edges at k = 100 on co-authors (Fig. 7 text).

**Limits.** Protects only against a degree-knowing adversary; Hay et al. and Ji et al. note that
other structure (neighbour degrees, paths, communities) still identifies nodes. Small graphs.
It edits the data, which conflicts with exact output. The SIGMOD paper itself was not read
(listed in missing-privacy.md, low priority).

**Takeaways for Everygraph.**
- Reject as a mechanism: it changes edges, and Everygraph promises exact numbers.
- Keep its threat: **degree is a quasi-identifier, hubs most of all.** In a summary map a small
  region's `volume` is the sum of its members' degrees; if one hub dominates it, `volume` is
  close to the hub's degree (the SDC "dominance" problem, see hundepool-2026-sdchandbook § 4.2.1).
  m5-15 could add a dominance check (largest member degree / region volume above a threshold →
  merge further or round `volume`). Cost: one pass at export. Test: an oracle graph with a star
  inside a k-node region.

**Safe claims and do-not-claim.** Safe: "a node's degree alone can single it out; k-degree
anonymity needs edge edits". Do not cite it as protecting against general structural attacks.

**Citation leads.** Pei & Zhou (neighbourhood anonymity, chapter ref. [18]); Korolova et al. (ref. [13]); Ying & Wu
(ref. [22]); Zheleva & Getoor (ref. [23]).

**Decision proposed.** reject (mechanism); adopt the dominance concern as a test in m5-15.

## liu-2014-latency

```yaml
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
```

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

## lo-2025-misleading

```yaml
title: How Good (Or Bad) Are LLMs at Detecting Misleading Visualizations?
authors: Leo Yu-Ho Lo, Huamin Qu
year: 2024
venue: IEEE TVCG 31(1) (VIS 2024)
doi: 10.1109/tvcg.2024.3456333
arxiv: 2407.17291
record: openalex:W4402474109
fulltext: https://arxiv.org/pdf/2407.17291 (v1)
local: /home/tux/graphlab/papers/r10-users/2025-lo-misleading.pdf sha256:967c66d5d0d6f0a697583e7a60fa8cd6c41503be064530507a519c82d4f5235f
read: partial
read_parts: [abstract, §1–3, §4 Experiment One (Table 1, prompts 1–3), Experiment Two and Three set-up and summary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Can multimodal LLMs (ChatGPT/GPT-4V, Copilot, Gemini, Claude
of early 2024) tell misleading charts from valid ones and name the issue, from a bitmap?

**How it works.** Charts from an earlier corpus of misleading web charts plus valid charts.
Three experiments with nine prompts, from 5 issue types (54 charts: 30 misleading, 24
valid) to 10 issues (N = 60) and 21 issues (N = 150 images).

**Results, with their conditions.** Experiment One, prompt 1 (Table 1, §4): most models
labelled almost every chart "misleading": high recall, low precision; the best model
classed only 3 of 12 valid test charts as truthful. A Likert prompt made Copilot answer
"neither" in 78% of cases. Chain-of-thought and issue checklists improved naming of
issues; truncated axes, dual axes and 3D effects were caught; a missing title never was.
The authors' summary is positive about chart comprehension.

**Limits.** Small, web-sourced chart sets; static charts; models of mid-2024; the scoring
changed between experiments (accuracy then F1), which makes the experiments hard to compare.

**Takeaways for Everygraph.** An LLM asked "is anything wrong here?" tends to find
something. An agent heuristic review of the map will over-flag; the protocol should ask
for specific, checkable claims (which element, which rule, what was expected) and a
second reader should reject the rest. Where: m5-06's heuristic evaluation, m5-12 (honest
map) if an agent is used to look for misleading cues. Cost: none.

**Safe claims and do-not-claim.** Safe: "LLMs asked to judge charts over-reported
problems: high recall, low precision on valid charts (Lo and Qu 2024, Table 1)". Do not
cite it as showing LLMs detect misleading visualizations reliably.

**Citation leads.** Lan & Liu 2024 (misleading charts corpus); Bendeck & Stasko 2024 (GPT-4
visualization literacy); VLAT; Fan et al. linting of charts.

**Decision proposed.** adopt (protocol caution).

## lu-2025-uxagent

```yaml
title: "UXAgent: An LLM Agent-Based Usability Testing Framework for Web Design"
authors: Yuxuan Lu, Bingsheng Yao, Hansu Gu, Jing Huang, Zheshen (Jessie) Wang, Yang Li, Jiri Gesi, Qi He, Toby Jia-Jun Li, Dakuo Wang
year: 2025
venue: CHI 2025 Extended Abstracts; longer system paper arXiv 2504.09407
doi: 10.1145/3706599.3719729
arxiv: 2502.12561
record: openalex:W4409719977
fulltext: https://arxiv.org/pdf/2502.12561 (v3); https://arxiv.org/pdf/2504.09407 (system paper)
local: /home/tux/graphlab/papers/r10-users/2025-lu-uxagent.pdf sha256:1a548385827a347103e356f019c8b2f9ff992789795e927318fa889b8f5588ac ; /home/tux/graphlab/papers/r10-users/2025-lu-uxagent-system.pdf sha256:0f0d28be4412a4de9efc15ae3bb7c4bfd5a923d6e1ffb78de3c1bdd72c208746
code: https://uxagent.hailab.io (not read)
read: full
read_parts: [CHI EA paper §1–5 and Fig. 3; system paper abstract, §1, findings on realism]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** A framework that generates many LLM "participants" with
personas, lets them use a website, and gives UX researchers their action traces, memory
traces, videos and a chat "interview". Its stated aim is to pilot and iterate a study
design before running it with people, not to replace people (§1).

**How it works.** A persona generator samples demographics from a given distribution. Each
agent has a fast loop (perceive, plan, act) and a slow loop (wonder, reflect) over a memory
stream. The browser connector gives the agent a simplified HTML tree, not pixels, and a
generic action set (click, type, back). Evaluation: 60 personas each ran one "buy a
jacket" session on WebArena's shop; 5 UX researchers (1–6 years of experience) analysed the
output for 40 minutes, then rated it.

**Results, with their conditions.** Ratings by the 5 researchers on 5-point scales (§4.2.2,
Fig. 3): realism of the data M = 3 (SD 0.7); helpful M = 3.4; insightful M = 3.6;
trustworthy M = 3.6 (SD 1.51); the chat with an agent M = 4.8. Researchers said some agent
actions "were not what real users would do" (system paper, abstract and §5), found memory
traces too detailed and unrealistic, and worried about stereotyped behaviour by persona
(for example by gender). **No comparison with real participants' behaviour on the same
task is reported.**

**Limits.** n = 5 researchers, perception ratings only; one task on one shop; no ground
truth of real user behaviour; personas from demographics, not from skills or disabilities.

**Takeaways for Everygraph.**
- The tool's own authors scope agent participants to piloting a study design. That matches
  the owner's decision that agent sessions are formative (`design/DECISIONS.md`
  "Usability, accessibility and hardware checks") and gives no support for a stronger
  use. m5-06's "≥ 4 of 5 agent sessions succeed" is a check that the viewer can be
  operated through its interface, not a usability result.
- The useful parts to copy: a structured observation (DOM or accessibility tree), recorded
  action traces and a replay video per session, and an "interview" of the agent after the
  task to explain each failure. Where: the m5-06 session harness. Cost: small (Playwright
  traces and video exist already).

**Safe claims and do-not-claim.** Safe: "LLM-agent sessions are used to pilot study
designs; their authors report actions real users would not take". Do not claim UXAgent
shows agents behave like users: it has no such comparison.

**Citation leads.** Park et al. generative agents; WebArena; Xiang et al. SimUser (2024);
follow-ups 2025–2026 that compare agent and human sessions (none found in this pass).

**Decision proposed.** monitor (method source; no evidence of validity).

## lundgard-2022-fourlevel

```yaml
title: "Accessible Visualization via Natural Language Descriptions: A Four-Level Model of Semantic Content"
authors: Alan Lundgard, Arvind Satyanarayan
year: 2022
venue: IEEE TVCG 28(1):1073-1083 (IEEE VIS 2021)
doi: 10.1109/TVCG.2021.3114770
record: crossref:10.1109/TVCG.2021.3114770 (also openalex:W3202687543, arxiv:2110.04406)
fulltext: https://arxiv.org/pdf/2110.04406
local: /home/tux/graphlab/papers/r10-users/2022-lundgard-fourlevel.pdf sha256:7766404835a44963462000fefeb6031dee60640f3ca1a5f533830531df99f416
read: full
read_parts: [§1-6, Tables 1-4 (Table 4 heatmap cells read from the rendered page 8), Figs. 1-2, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [sharif-2022-voxlens]
```

**Problem and contract.** Which content should a natural language description of a chart
carry, and do blind and sighted readers value the same content? The work builds a model
of description content and uses it to compare the two reader groups. Scope: English text,
static bar, line and scatter charts. No networks, no maps, no interaction.

**How it works.** Two parts.
- Model (§3). Grounded theory. Open coding of 330 student descriptions (over 100
  students, minimal prompt) plus 20 descriptions by the authors (§3.1). Then a corpus: 50
  charts (Table 1: 15 bar, 18 line, 17 scatter; 21 easy, 20 medium, 9 hard), 120 Prolific
  workers, 5 charts each, 582 descriptions, 2,147 sentences (§3.2.2). Workers got
  pre-written L1 sentences and were told to add other content; they were not told that
  blind people would read the text (§3.2.1). Two authors coded every sentence and resolved
  disagreements by discussion. No inter-rater agreement statistic is reported.
- The four levels (Table 2, §4):
  - L1 elemental and encoded: chart type, title, encodings, axis ranges, labels, colors.
    Needs the spec or the image. "Perceiver-independent".
  - L2 statistical and relational: descriptive statistics, extrema, outliers,
    correlations, point-wise comparisons. Needs the spec or the backing data.
    Perceiver-independent.
  - L3 perceptual and cognitive: complex trends, pattern synthesis, exceptions, in
    commonplace words ("fluctuate", "visible gap"). Perceiver-dependent.
  - L4 contextual and domain-specific: causes, current events, social context, "insight".
    Perceiver-dependent "in a stronger sense": "at-present a uniquely human endeavor"
    (§4.4), with narrow-domain systems as a possible exception.
  - Corpus share (§3.2.2, Fig. 2): L1 9.1% (low because L1 was given as the prompt),
    L2 35.1%, L3 42.9%, L4 12.9%.
- Evaluation (§5). 15 charts (5 per type, topic, difficulty). For each chart the reader
  ranked 4 descriptions, one per level, unlabeled, random order, 1 = least useful to 4 =
  most useful; "useful" left undefined on purpose (§5.1). The descriptions were curated by
  the authors from corpus sentences so that each chunk holds one level only (Table 3.C).
  A fifth, irrelevant sentence served as attention check; failers were dropped (count of
  dropped responses not reported). 30 blind readers (screen-reader users, recruited
  through contacts and Twitter, each ranked all 15 charts, about 1 h, $50/h) and 90
  sighted Prolific readers (5 charts each, about 20 min) (§5.2.1). Each chart was ranked
  30 times per group. Blind readers used VoiceOver 10, JAWS 10, NVDA 9, other 1 (§5.2.2).
  Analysis: Friedman test per group, Nemenyi post-hoc pairs (§5.3); then a questionnaire
  with 7-point Likert items and open answers (§5.4).

**Results, with their conditions.**
- Rank counts (Table 4 upper, 450 rankings per level per group; columns rank 1..4):
  - Blind: L1 196/107/46/101; L2 42/107/170/131; L3 35/81/161/173; L4 177/155/73/45.
  - Sighted: L1 223/98/42/87; L2 92/179/116/63; L3 43/87/170/150; L4 92/86/122/150.
- Friedman p < 0.001 in both groups (§5.3). Nemenyi pairs (Table 4 lower): blind, L1 vs L4
  p < 0.321 and L2 vs L3 p < 0.148 are not significant, all other pairs p < 0.001;
  sighted, only L3 vs L4 (p < 0.059) is not significant.
- Reading: blind readers put L2 and L3 on top and L1 and L4 at the bottom (Regions 4.C,
  4.A, 4.B). Sighted readers put L3 and L4 on top (Region 4.F). L3 is top or near top for
  both groups.
- L1 is bimodal: ranked "most useful" 101 times by blind and 87 times by sighted readers
  (§5.3). The text explains it: 40% (n=12) of blind readers said the best description
  combines levels; L1 alone is "almost useless" (BR9) but fine with L2 or L3 (§5.4.4).
- L4: 63% (n=19) of blind readers said descriptions must not hold subjective
  interpretation, context or editorializing; 41% (n=37) of sighted readers wanted a story;
  4% (n=4) of sighted readers wanted L4 excluded (§5.4.2).
- Some blind readers preferred L3 over L2: "summary of the overall trends and
  distributions ... rather than just ... extreme values or means" (BR26, §5.4.3).
- About 12% of both groups wanted descriptions as short as possible (§5.4.4).
- Faceting by chart type, topic or difficulty showed no significant differences (§5.3,
  no statistic given).
- Blind readers distrust automatic description: Facebook and Apple auto-descriptions are
  "more of a timewaster than useful" (§5.4.5).

**Limits.**
- No test between the groups. The paper says the groups "differ significantly", but it
  only runs Friedman within each group (§5.3). The difference is descriptive.
- The 1,800 rankings per group are not independent: 30 blind people gave 15 rankings each,
  90 sighted people gave 5 each. Friedman treats rankings as blocks; the per-person
  clustering is ignored. No effect sizes (Kendall's W) are given. "p < 0.321" is odd
  notation for a p-value.
- The level is confounded with the specific text. Each level was one curated chunk per
  chart, written by different crowd workers, with different length and style. A reader
  may rank a chunk for its wording, not its level.
- Isolated levels are an artificial choice: 40% of blind readers said they want a mix.
  The study does not test mixes or ordering.
- "Useful" is undefined and no task was done with the text. Preference, not
  comprehension or accuracy, was measured.
- Recruitment: blind readers via the authors' network and Twitter, mostly 20-40 years old,
  60% with a Bachelor's degree (§5.2.2). Self-rated statistical skill is high in both groups.
- Simple charts only. Graphs, hierarchies, maps and interactive exploration are out of scope.

**Takeaways for Everygraph.**
1. Coverage of the m5-16 description template (`plan/issues/m5-16-nonvisual-navigation.md`).
   Kind = L1. "Shown X of Y" = L1 (what is rendered, plus truncation). Exact count = L2.
   Position among siblings ("3 of 64", ordered by size) = L2 (a rank, a comparison). Strongest
   connection with its weight = L2 (an extremum). So the template is L1 + L2 and has no L3
   or L4. That is a combination of levels, which blind readers asked for (§5.4.4), and it
   avoids the bottom-ranked L1-only description. Where: m5-16 scope, template line. Cost: none.
2. L3 is the gap. Blind readers rank it top (L3 rank 4 count 173, Table 4) and ask for
   "overall trends and distributions" (§5.4.3). For a region, a computed shape statement
   can play this role without a human: e.g. "the largest child holds N% of the nodes", "most
   edges stay inside the region" or "links go mainly to one sibling". In the paper's terms
   such computed facts are L2 told in plain words; the paper allows plain wording for L1/L2
   (§4.3: "natural"-sounding articulation is "necessary but insufficient for Level 3
   membership").
   Proposal: add one optional "shape" sentence, deterministic, from the hierarchy artifact,
   at a verbose setting; keep the default short (12% want brevity, §5.4.4). Where: an
   issue note on m5-16, after the tree works. Risk: longer announcements per keystroke;
   the paper measures static descriptions, not per-step announcements in a tree.
3. L4 must not be generated by Everygraph. Blind readers rank it last (L4 rank 1 count 177,
   Table 4; 63% against, §5.4.2), and the authors say L4 is "a uniquely human endeavor"
   (§4.4). The paper's own path: auto-generate L1 and L2 (e.g. via ARIA), let human authors
   write L3 (§6). For Everygraph: a map author may attach a note to a region in the
   `.egmap` (human L4), shown as authored text, separate from the computed lines.
4. MCP agent (`plan/issues/m9-02-mcp-server.md`). The "region card" tool returns L1/L2
   exact numbers, which is the perceiver-independent part, the part that does not depend
   on the reader. An LLM that narrates a map will add L3/L4 on its own. The paper suggests
   this suits sighted readers (L4 rank 4 count 150, Table 4) but not blind readers, and
   blind readers distrust auto-descriptions (§5.4.5). So: tools return facts; any agent
   narrative should keep facts and interpretation apart, and the agent's prompt or docs
   should say "numbers come from the tool, interpretation is the agent's". Cheap test: in
   the m9-02 evaluation set, check that every number in an agent answer appears in a tool
   result.
- Cheapest falsifiable test for 1-2: in the formative agent session of m5-16, and later
  with screen-reader users, compare the template with and without the shape sentence on the
  same tasks; record task success and steps, not only preference.

**Safe claims and do-not-claim.**
- Safe: "Descriptions can be classified into four levels: encoding, statistics,
  perceived trends, context (Lundgard and Satyanarayan 2022, Table 2)." "In their ranking
  study on bar, line and scatter charts, 30 blind readers ranked statistics and trends
  above encoding-only and context descriptions (Table 4)." "Most blind participants (19 of
  30) did not want subjective context in descriptions (§5.4.2)."
- Do not claim: that the study shows the levels help comprehension or task accuracy (it
  measured preference only); that it applies to network maps or tree navigation; that blind
  and sighted groups differ significantly in a tested sense (no between-group test); that
  L1 is useless (it is bimodal, ranked top 101 times by blind readers).

**Citation leads.** Backward: Lundgard, Lee, Satyanarayan 2019 "Sociotechnical
Considerations for Accessible Visualization Design" (VIS) [67]; Morash et al. 2015
templates for novice describers (TACCESS) [72]; Moraes et al. 2014 textual summaries of
line graphs for blind users (ASSETS) [71]; Demir, Carberry, McCoy 2012 (Computational
Linguistics) [27]; Kim et al. 2021 accessible visualization design space (CGF) [53];
Obeid and Hoque Chart-to-Text [78]; Srinivasan et al. Voder data facts [92]; Hearst and
Tory 2019 charts in chatbots [42]; MacLeod et al. CHI 2017 blind users and generated
captions [69]. Forward: work that uses the four levels for chart captioning benchmarks and
LLM captions (search "four-level model" "semantic content" citing this DOI). Corpus:
http://vis.csail.mit.edu/pubs/vis-text-model/data/.

**Decision proposed.** adopt (as a vocabulary and a guard), experiment (for L3). Adopt the
levels to label each line of the m5-16 template and the m9-02 region card, keep both at
L1+L2 computed facts, and never auto-generate L4. Experiment with one optional computed
"shape" sentence. The evidence is preference on simple charts, not performance on maps, so
nothing here is a gate.

## mayr-2019-trust

```yaml
title: Trust in information visualization
authors: Eva Mayr, Nicole Hynek, Saminu Salisu, Florian Windhager
year: 2019
venue: EuroVis Workshop on Trustworthy Visualization (TrustVis 2019), 25–28
doi: 10.2312/trvis.20191187
record: openalex:W2979759703
fulltext: https://diglib.eg.org/bitstreams/c9ad0a21-801e-4e3e-9cdb-08a4e73fb5c3/download (Eurographics Digital Library)
local: /home/tux/graphlab/papers/r10-users/2019-mayr-trust.pdf sha256:f59e1bac981bb4c8af824b7d593cbc7f48aca979c5247f7a4e8e076ae3969e80
read: full
read_parts: [§1–5, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [pandey-2023-trust]
```

**Note on authors.** The brief says "Salisbury"; the paper and OpenAlex say Saminu Salisu.

**Problem and contract.** A short literature-based model of trust in visualization: the user's
tendency to rely and build on what a visualization shows. No study.

**How it works.** Review of trust in information science, HCI, visual analytics and psychology
(Elaboration Likelihood Model, Kelton et al.'s five routes to trust).

**Results, with their conditions.**
- Two routes: deep elaboration (checking data, understanding uncertainty) or superficial cues
  (known source, reputation, identification, aesthetics and design, §2). Which route runs
  depends on time, risk and the user (§3.2).
- Trustworthiness factors: accuracy, currency, coverage, objectivity, disclosure of data and
  design decisions, representation of uncertainty (§3.1). The link between showing uncertainty
  and trust "was not studied empirically" (§3.1).
- Inconsistencies or "visual difficulties" can end trust or trigger closer scrutiny (§3.2).
- Trust should be measured by behaviour or behavioural intention ("Would you rely on …?"), not
  perception alone (§4.1). Mistrust = trust placed where it is not justified (§4.4).

**Limits.** Position paper; four pages; no data.

**Takeaways for Everygraph.**
- *Aim for calibrated trust, not more trust.* A polished map triggers the superficial route
  (aesthetics). Everygraph's counter-cues are the right ones: provenance and parameters ("About
  this map"), exact counts, the caption, artefact regions marked. Where: m5-12 acceptance — add
  one behavioural check (see pandey-2023-trust / elhamdadi-2022-trust for instruments).
- *Disclosure of design decisions* (Dörk et al., §3.1) is what the m5-12 caption and "what
  position encodes" do.

**Safe claims and do-not-claim.** Safe: "trust in visualization can come from deep checking or
from surface cues such as design". Do not cite as evidence that captions or provenance raise or
calibrate trust: untested here.

**Citation leads.** Sacha et al. 2016 (trust and uncertainty in VA); Kong et al. 2019 (titles
and credibility); Dörk et al. 2013 (critical InfoVis); Xiong et al. TrustVis 2019 (map trust,
DOI 10.2312/trvis.20191186).

**Decision proposed.** adopt (framing for m5-12: calibrated trust).

## mcgrath-1997-spatial

```yaml
title: The effect of spatial arrangement on judgments and errors in interpreting graphs
authors: Cathleen McGrath, Jim Blythe, David Krackhardt
year: 1997
venue: Social Networks 19(3), 223–242
doi: 10.1016/S0378-8733(96)00299-7
record: openalex:W2000493345
fulltext: http://www.analytictech.com/borgatti/mcgrath.pdf
local: /home/tux/graphlab/papers/r10-users/1997-mcgrath-spatial.pdf sha256:883fab5c2067e139e8c608be2f1c53f8a53ba20fb89669b83ccbd80931bd219a
read: full
read_parts: [§1–4, Tables 1–10, Figs. 1–6, Appendix Tables A.1–A.2 (A.3–A.10 badly extracted by pdftotext)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Does the position of a node in a drawing change what viewers infer
about its structural role, when the graph itself is held fixed? Three judgments: prominence
(close to degree), bridging (close to betweenness), and the number of subgroups.

**How it works.** 80 graduate students who had just finished an organisational-theory course.
One graph: 12 actors, 48 directed (symmetric) ties, density 36 %, four cliques; degree and
betweenness correlate r = 0.93 (§2.2, Table 2). Five hand-made arrangements of the same graph
(Fig. 1); arrangement 5 is a circle. Each student saw three of five in an incomplete balanced
Latin square (Table 1; N per questionnaire 12–20). For five focal nodes A–E (true order
A = B > C > D = E on both measures) students rated prominence and bridging on 1–7 Likert scales
and wrote the number of subgroups. Scores were mean-centred per respondent; OLS per node with
arrangement dummies against the circle and respondent controls (Tables 5, 7); Kolmogorov–Smirnov
tests on group counts (Table 9); error types α (equal judged different), β (different judged
equal), γ (order reversed) (Figs. 5–6).

**Results, with their conditions.**
- Position moved judgments of the *less central* nodes. The arrangement dummies were jointly
  significant for prominence only for D and E, the two least prominent nodes (Table 5); for
  bridging for A, B and E (Table 7). The top nodes A and B were *not* rated more prominent when
  drawn in a central cluster (arrangement 1) — the authors' own contradiction of the simple theory.
- Placing a node between clusters raised its bridging score; moving it to the centre raised its
  prominence (§3.2.1–3.2.2, coefficient signs in Tables 5 and 7).
- Reversal errors are common: in arrangement 1, 40.9 % judged C less prominent than E although
  C has the higher degree (Appendix Table A.1, quoted in §3.3); only 47.7 % saw A and B as equally
  prominent. For bridging the same C < E error was 13.6 % (Table A.6, quoted in §3.3).
- The circle hid differences: 29 % gave all five nodes equal bridging scores in the circle, at
  most 4 % in any other arrangement (Table 10, quoted in §3.3).
- Group counts differed between arrangements only at p = 0.08 (ANOVA, §3.2.3); distributions
  differed by K–S mainly for the circle (Table 9, Fig. 3). The best arrangement for prominence
  (2) was not the best for group count (1) (§3.3, Fig. 4).

**Limits.** One 12-node graph, hand-drawn layouts, one population (business graduate
students), Likert ratings without time, many per-node regressions without correction. Table
extraction from the scan is partly garbled, so only numbers quoted in the running text are used
here. Effects are modest and node-dependent; "the influence can be predicted to some degree"
(§4) is the authors' fair summary. No replication at scale is cited.

**Takeaways for Everygraph.**
- *Centrality read from position.* The map places siblings by stress on the parent's quotient
  graph (D17), so a region drawn at the centre of its parent will be read as "core". The
  evidence predicts this mostly for small or weakly coupled regions, which are the ones most
  likely to be misread. Where: m5-12 caption text ("position inside a parent follows its
  connections; the centre is not a rank"), and the Connections panel's ranked pairs as the place
  to read centrality. Cost: text only. Test: show 10 people two maps of the same parent with the
  siblings' positions permuted; ask which region is "most central"; count answers that follow
  position rather than the coupling numbers.
- *No single best drawing.* The arrangement that conveys rank is not the one that conveys
  groups (§3.3). This supports keeping exact numbers (panel, matrix) beside the picture rather
  than tuning the layout for one reading.

**Safe claims and do-not-claim.** Safe: "in a controlled study, moving a node toward the centre
or between clusters changed how prominent or bridging viewers judged it, while the graph stayed
the same". Do not claim: that viewers always read centrality from position (top nodes resisted),
or effect sizes for large graphs (12 nodes only).

**Citation leads.** Blythe et al. GD'95 (earlier version); Krackhardt's KrackPlot work; later
layout-bias studies on social networks (e.g. Huang, Hong, Eades on layout effects on sociogram
perception, 2005–2007) — see leads file.

**Decision proposed.** adopt (as evidence for the m5-12 caption and for keeping exact rankings
beside the map); no product change by itself.

## mcnutt-2020-mirages

```yaml
title: Surfacing visualization mirages
authors: Andrew McNutt, Gordon Kindlmann, Michael Correll
year: 2020
venue: CHI 2020, 1–16
doi: 10.1145/3313831.3376420
record: openalex:W2999308857
fulltext: https://arxiv.org/pdf/2001.02316
local: /home/tux/graphlab/papers/r10-users/2020-mcnutt-mirages.pdf sha256:1a284173aac360024d42cbb7199377cea6f59ca88f183ad1751059f062ce9402
read: full
read_parts: [definition, narrative, pipeline model (Figs. 3–8), Table 1, metamorphic testing §§ (Figs. 9–14), discussion, limitations, conclusion; appendix Table 2 skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** A "mirage" is a chart whose cursory reading supports a message that
closer examination of the chart, data or process would undo. The paper models where mirages
arise (curating, wrangling, visualizing, reading) and proposes metamorphic tests to flag some of
them automatically.

**How it works.** A pipeline model with a catalogue of errors (Table 1; longer Table 2).
Metamorphic Testing for Visualization (MTV): perturb the data (α) or the chart (ω) and check an
equality (Eq) between results; based on Kindlmann & Scheidegger's algebraic visualization design
("hallucinators": small data change, big picture change; "confusers": the opposite). Proof of
concept on Vega-Lite bar charts: Shuffle (row order; pixel diff), Bootstrap, Contract Records,
Randomize. Simulation: 600 synthetic two-bar datasets varying mean, n, variance, outliers
(Fig. 14).

**Results, with their conditions.**
- Tests responded to the planted problems in the expected direction (Fig. 14); Shuffle found
  overdraw-dependent scatterplots (Fig. 12). Evidence is a simulation on bar charts, no user study.
- The discussion warns that users read the presence or absence of a warning as endorsement or
  criticism, so false positives and silent negatives both cost trust (UX/UI challenges).

**Limits.** Concept paper; bar charts only; no evaluation with people; bootstrapping is slow for
large data (authors).

**Takeaways for Everygraph.**
- *Mirage candidates in the map*, from the paper's pipeline: (1) curating — duplicate edges or
  ignored direction shape regions (DECISIONS records "direction ignored for communities"); (2)
  wrangling — a hierarchy level that is no stronger than shuffled edges still draws as crisp
  regions; (3) visualizing — packing order and stress placement make distance look meaningful;
  (4) reading — reused hues read as relation (fabrikant-2006-regions).
- *m5-12's modularity-against-shuffled-edges check is already an MTV "Randomize" test.* The paper
  supports extending the same idea: an id-permutation test for the layout (hallucinator check)
  and a Leiden-seed test for the partition. Where: one lab issue under `plan/issues/`; the result
  goes into the map's metadata and the "About" panel. Cost: re-running hierarchy + layout a few
  times on one graph — heavy on lj but only in the lab. Alternatives: report Leiden's own
  stability if the library gives it.
- *How to warn.* Linter-style, specific, can be dismissed; never a blanket disclaimer.

**Safe claims and do-not-claim.** Safe: "metamorphic tests can flag charts whose message is not
robust to trivial or null changes of the data". Do not claim they were shown to help readers.

**Citation leads.** Kindlmann & Scheidegger 2014 (algebraic visualization design); Correll &
Heer 2017 ("black hat" visualization); Zgraggen et al. 2018 (false discoveries in visual
analysis); Moritz 2017 is r4-maps'.

**Decision proposed.** experiment (layout/partition permutation check as a lab issue).

## mcp-2025-spec

```yaml
title: "Model Context Protocol specification, revision 2026-07-28 (security sections; compared with 2025-11-25)"
authors: Model Context Protocol maintainers
year: 2026
venue: specification (modelcontextprotocol.io); id kept as mcp-2025-spec as agreed in the cluster
record: url:https://modelcontextprotocol.io/specification/2026-07-28
fulltext: https://modelcontextprotocol.io/specification/2026-07-28.md and the pages listed in local
local: /home/tux/graphlab/papers/r10-users/mcpspec/ specification_2026-07-28.md sha256:3367805038b443c1d2100d683eebe7d582c9cdf3354b4b53cb9e6f11b64dbbb6; specification_2026-07-28_server_tools.md sha256:e4fcffe263254cb7cc6b95854436091a541e77ea88cd53431ab26f9e2429f9b7; specification_2026-07-28_basic_security_best_practices.md sha256:65dfe1b8774e47cb461fa706998a08aa8ae17b1baed5035f9e3be0489bc9c6e7; specification_2026-07-28_basic_transports_streamable-http.md sha256:30ca2d07f890ed66bede3cf6703af5169fe3fa86fb8e06c602c001bd743ce798; specification_2026-07-28_changelog.md sha256:fd286a50738078eb7d8a815b13a547eaa430e4abb517d3989bb25983466da37a; 2025-11-25 HTML pages also saved
read: partial
read_parts: [index "Security and Trust & Safety"; Tools: user interaction model, Tool, Tool Result, Resource Links, Structured Content, Output Schema, Error Handling, Security Considerations; Security Best Practices: Local MCP Server Compromise (other sections are OAuth, listed only); Streamable HTTP security warning; changelog 2026-07-28]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** The normative text an Everygraph MCP server must follow. The
latest revision is 2026-07-28 (the site's version menu, 2026-11-30); m9-02 was written
against older revisions.

**How it works (what it requires).**
- Tools are "model-controlled". There SHOULD always be a human able to deny tool calls;
  hosts must get consent before invoking tools (Tools, User Interaction Model; index, Key
  Principles).
- Servers MUST validate all tool inputs, implement access controls, rate limit tool
  invocations, and sanitize tool outputs. Clients SHOULD validate tool results before
  passing them to the LLM, implement timeouts, show tool inputs, log tool use (Tools,
  Security Considerations).
- Tool annotations (e.g. read-only hints) MUST be treated as untrusted by clients unless
  the server is trusted (Tools, Tool).
- Results: `content` (text, image, resource links, embedded resources) and
  `structuredContent` (any JSON value); if an `outputSchema` is declared the server MUST
  conform and clients SHOULD validate; a structured result SHOULD also be serialized in a
  text block (Tools, Structured Content, Output Schema). A tool MAY return resource links
  (URIs) (Resource Links).
- Errors: protocol errors (unknown tool, malformed request) vs tool execution errors
  returned with `isError: true` and "actionable feedback that language models can use to
  self-correct"; clients SHOULD pass execution errors to the model (Error Handling).
- Lists are paginated with cursors; servers SHOULD return `tools/list` in a deterministic
  order (changelog minor 3).
- Local servers: use stdio to limit access to the client; if HTTP, require a token or use
  Unix sockets (Security Best Practices, Local MCP Server Compromise). Streamable HTTP:
  servers MUST validate `Origin` (DNS rebinding) and answer 403 if invalid; SHOULD bind to
  127.0.0.1 only; SHOULD authenticate all connections.
- 2026-07-28 removed protocol sessions and the initialize handshake, moved tasks to an
  extension, and deprecated Roots, Sampling and Logging (changelog).

**Results, with their conditions.** A specification: no evidence of effectiveness. "Sanitize
tool outputs" is not defined.

**Limits.** OAuth sections not read (Everygraph's local server needs none). The spec moves
fast (four revisions in 2025–2026); pin a revision.

**Takeaways for Everygraph.**
- m9-02 "loopback HTTP" is not enough: add Origin validation (MUST), a per-session token
  (SHOULD), stdio as the default. Cost small. Test: a request with a foreign Origin gets 403.
- Tool results: return the table as `structuredContent` with an `outputSchema` (columns,
  `truncated`, `total_rows`, `budget_used`), plus a short text rendering. This is the
  spec's own shape for m9-02's "tables with a truncated flag".
- Budget overruns and bad arguments are tool execution errors with `isError: true` and an
  actionable message (what limit, what to change); this matches `ux-contract` § 6.1's error
  pattern.
- "Open this on the map" maps to resource links. Do not use deprecated Sampling.
- "Rate limit tool invocations" (MUST) is a new item for m9-02 beyond per-call budgets.
- Labels: the spec asks servers to "sanitize tool outputs" without a method. A server cannot
  make free text safe (debenedetti-2024-agentdojo); it can cap label length, keep labels in
  their own field, and strip control characters.

**Safe claims and do-not-claim.** Safe: quote the MUST/SHOULD lines with the revision. Do not
claim compliance with "MCP" without a revision number.

**Citation leads.** SEP-2575 (stateless MCP), SEP-2106 (schemas), MRTR pattern page,
pagination page.

**Decision proposed.** adopt (pin 2026-07-28 or later in m9-02; add Origin check, token,
rate limit, structured output with schema, isError messages, resource links).

## meng-2025-revisiting

```yaml
title: Revisiting Graph Analytics Benchmark
authors: Lingkai Meng, Yu Shao, Long Yuan, Longbin Lai, Peng Cheng, Xue Li, Wenyuan Yu, Wenjie Zhang, Xuemin Lin, Jingren Zhou
year: 2025
venue: Proceedings of the ACM on Management of Data 3(3) (SIGMOD 2025), Article 208
doi: 10.1145/3725345
arxiv: 2506.21811
record: crossref:10.1145/3725345
fulltext: https://arxiv.org/abs/2506.21811
local: /home/tux/graphlab/papers/human-factors/2025-meng-revisiting-graph-analytics-benchmark.pdf sha256:73c7dba831837b31d7f88441aef1a5e7b26f48b38e98b8d1ecb5f4895367fb60
read: partial
read_parts: [abstract, §1, §5 (LLM-based API usability framework, Fig. 4–5), §8.4 (Fig. 13, Table 12); §2–4, §6–7 skimmed by the earlier review]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** A new graph analytics benchmark (r2/r6 cover its data generator
and performance part). This card covers only its claim to measure **API usability** with
LLMs instead of people.

**How it works (§5.2).** (1) An LLM is instruction-tuned per platform on that platform's
docs, papers and examples, with platform identifiers masked; human evaluators iterate
"until the LLM consistently generates code that complies with platform standards".
(2) Four prompt levels (junior: task only; intermediate: API names; senior: API details
and example code; expert: plus pseudo-code) make it write PageRank, SSSP, etc. (3) A second
LLM scores the code against a standard implementation: compliance 35%, correctness 35%,
readability 30%. Correctness is judged by the LLM evaluator; the paper does not say the
code was run.

**Results, with their conditions (§8.4, Table 12).** Seven platforms (GraphX, PowerGraph,
Flash, Grape, Pregel+, Ligra, G-thinker). Over 80 students and developers scored the same
generated code on a 1–5 scale, platform names masked. Rank agreement LLM vs humans:
Spearman 0.75 (intermediate), 0.714 (senior). With n = 7 platforms, the exact two-sided
permutation p-values are 0.066 and 0.088 (our computation,
`/home/tux/graphlab/scratch/r10-users/tools/meng_spearman.py`, from Table 12's ranks):
not significant at 0.05. Visible disagreements: PowerGraph is 2nd by the LLM and 5th by
humans at the intermediate level; 6th vs 5th at senior with large score gaps.

**Limits.** The humans judged code written by the LLM; no human ever used the APIs, so
the "human" side is a code-reading rating, not usability. Only 7 platforms; the tuning loop
with human feedback per platform is not described in enough detail to replicate; the code
is not executed.

**Takeaways for Everygraph.**
- m8-02's LLM-in-the-loop docs check is right to execute the generated code and count
  wrong calls; Meng's design does not, and its agreement with people is weak and not
  significant at n = 7. The DECISIONS row and m8-02 quote "Spearman 0.75 / 0.71": add "over
  7 platforms, p ≈ 0.07–0.09, and the humans rated generated code, they did not use the
  APIs". Where: `plan/issues/m8-02-docs-site.md`, `design/DECISIONS.md` "Usability,
  accessibility and hardware checks". Cost: wording only.
- Prompt levels (task only, names, details, pseudo-code) are a cheap way to separate
  "the API is guessable" from "the docs are sufficient"; m8-02 could run its ten stories
  at two levels: task only, and task plus the docs page. Test: count executed-and-correct
  stories per level per release.

**Safe claims and do-not-claim.** Safe: "an LLM ranking of seven platforms' API usability
correlated with human ratings of generated code at Spearman 0.75 and 0.71". Do not claim
LLM usability scores agree with users, or that the agreement is significant.

**Citation leads.** Myers & Stylos 2016 (API usability); Piccioni et al. 2013; Rauf et al.
2019 API usability evaluation methods (area r12 may hold these).

**Decision proposed.** adopt the protocol idea (executed code, prompt levels); reject its
agreement figure as evidence.

## miller-2026-mllmstress

```yaml
title: Exploring MLLMs Perception of Network Visualization Principles
authors: Jacob Miller, Markus Wallinger, Ludwig Felder, Timo Brand, Henry Förster, Johannes Zink, Chunyang Chen, Stephen Kobourov
year: 2026
venue: IEEE TVCG (accepted 2026)
doi: 10.1109/TVCG.2026.3681983
arxiv: 2506.14611
record: crossref:10.1109/tvcg.2026.3681983
fulltext: https://arxiv.org/pdf/2506.14611 (v2, 2026-04-09)
local: /home/tux/graphlab/papers/r10-users/2026-mllm-networkprinciples.pdf sha256:ccd36187527f6d49260098ae78c5a40f65c7045ed7e5483a6152c3bc673f051a
read: partial
read_parts: [abstract, §1, §3 the replicated human study, §5 results (Fig. 3, Table 1 text), §6 discussion (skimmed)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Can multimodal LLMs replace human participants in a perception
study of node-link layouts? The authors replicate a human study in which people judged
which of two drawings of the same network (10, 25 or 50 nodes) has lower stress.

**How it works.** 45 pairs per setting, three instruction settings that mirror the human
groups (untrained, trained, expert), GPT-4o, Gemini-2.5 and Qwen2.5; then tuned prompts.

**Results, with their conditions.** Humans: 68% (untrained), 75% (trained), 78% (expert)
against a 33% guessing baseline. MLLMs in the trained setting: 77.3%, 81.5%, 78.7%; with
only the expert instruction they dropped (69.9%, 67.6%, 54.2%). On pairs with *equal*
stress the proprietary models were near 0%, worse than guessing, where humans were about
50% (§5, Fig. 3, Table 1). Tuned prompts beat trained humans by about 3–7 points. Models'
explanations used the same visual proxies people reported (even spread, uniform edge
lengths).

**Limits.** One holistic judgment on small layouts; aggregate human accuracy vs individual
model runs; no zoomable maps.

**Takeaways for Everygraph.** Together with `li-2024-visiongraph` this bounds what an agent
can do from a screenshot of the map: holistic "which looks better/more spread" judgments
are near human level, but reading exact structure is not, and "no difference" is answered
badly. An agent session may comment on the map's overall look; every count, identity or
"these two are the same" judgment must come from the accessibility tree or the panels.
Where: m5-06 session protocol. Cost: none.

**Safe claims and do-not-claim.** Safe: "MLLMs matched trained humans on judging which of
two small layouts has lower stress, but failed on equal pairs (Miller et al. 2026)". Do not
generalize to reading counts or paths.

**Citation leads.** The original human stress-perception study ([38] in the paper, Mooney
et al.?); visual proxies of layout quality (r4 area).

**Decision proposed.** monitor.

## montello-2003-firstlaw

```yaml
title: Testing the first law of cognitive geography on point-display spatializations
authors: Daniel R. Montello, Sara Irina Fabrikant, Marco Ruocco, Richard S. Middleton
year: 2003
venue: COSIT 2003 (LNCS 2825), 316–331
doi: 10.1007/978-3-540-39923-0_21
record: openalex:W2138469265
fulltext: https://user.geo.uzh.ch/sfabri/pubs/montello_etal_cosit03.pdf (author's site; the ZORA repository copy returns HTTP 401)
local: /home/tux/graphlab/papers/r10-users/2003-montello-firstlaw.pdf sha256:58bb1728e66eab184cad41daac86f5ae0d94dc11b11e48b9e70a9e854987995a
read: full
read_parts: [§1–4, Figs. 1–3]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [fabrikant-2006-regions, hograefer-2020-maplike]
```

**Problem and contract.** Do people who view a cloud of points that stand for documents judge
nearer points as more similar ("first law of cognitive geography"), and what besides distance
changes that judgment? No legend or instruction told them what distance means.

**How it works.** Two lab experiments with geography undergraduates (Exp. 1: n = 44; Exp. 2:
n = 48, none repeated). Projected displays of black points; three labelled A, 1, 2. Task: a
9-point scale, "A:1 much more similar" … "equally similar" … "A:2 much more similar" (5 =
neutral). Exp. 1: 10 point trials varying distance, a vertical/horizontal contrast and an
emergent cluster. Exp. 2: 16 trials; distance ratio A:2/A:1 of 1.0–3.0 with matched
orientation, emergent clusters, 1–4 intervening points; display size Small (≈20° visual angle)
or Large (≈37°) between subjects. Per-participant Pearson r between distance ratio and rating,
Fisher z averaged; one-sample t-tests against 5.0.

**Results, with their conditions.**
- Distance is read as similarity: mean per-person r = .43 in Exp. 1 (positive for 37 of 44;
  t(43) = 6.31) and .70 in Exp. 2 on the five pure-distance trials (37 of 48; t(45) = 6.06)
  (§2.2, §3.2). Ratings fell 4.9, 4.4, 3.7, 3.3, 3.4 as the ratio rose 1.0 → 3.0 — roughly
  linear, flat beyond 2.5 (§3.2).
- Display size changed the strength: r = .52 Small vs .83 Large, F(1,44) = 4.93, p < .05 (§3.2).
- Perceptual distortions pass into similarity: equal distances, one vertical — mean 4.4,
  t(43) = 2.21 (Fig. 2c).
- Emergent groups override distance. Two points inside a visible cluster were judged more
  similar than a closer pair outside it: 6.7 (Exp. 1, Fig. 2d, equal distances) and 6.4
  (Exp. 2, Fig. 3a, the in-cluster pair much farther apart); this held on all seven cluster
  trials of Exp. 2, even for sparse clusters (Fig. 3b). A line of ≥ 3 intervening points also
  bound the ends together (3.8 and 3.4; 1–2 points had no effect) (§3.2, Fig. 3c–d).
- Self-reports tracked behaviour only weakly (r = .32 Exp. 1; .16 n.s. Exp. 2) (§2.2, §3.2).

**Limits.** Students, simple synthetic displays of a few dozen points, no task consequence, no
time pressure, a relative judgment of one triple at a time. The network and region trials of
the same sessions are reported in fabrikant-2004-network and fabrikant-2006-regions. No
correction for many t-tests. Effects are large on the rating scale but the scale is abstract.

**Takeaways for Everygraph.**
- *The default reading of a bubbles map is "near = similar".* Viewers apply it without being
  told (§1 procedure: "no information was provided on how to judge similarity"). D17 states
  that distance between large regions carries little meaning (Spearman 0.03 between layout and
  hop distance on lj). So the map will be read in a way that the layout does not support at the
  top level. Where: m5-12. Cost: words. The cheap test is the one in this paper: triples of
  regions, rate "which pair is more related", compare with the coupling matrix.
- *Bigger screens strengthen the reading* (.52 → .83). A full-screen viewer and exported
  posters are the strong case; a caption is more needed there, not less.
- *Nesting is an "emergent cluster" made explicit.* Being inside the same bubble will dominate
  distance (see fabrikant-2006-regions). This is the reading Everygraph wants for real
  communities, and the wrong one for artefact regions ("aggregate", "subcommunity").

**Safe claims and do-not-claim.** Safe: "untrained viewers read nearer points as more similar,
and visible groupings override distance". Do not claim this for expert analysts or for
interactive maps; neither was tested.

**Citation leads.** Fabrikant & Montello 2008 IJGIS (effect of instructions on distance and
similarity judgments) — directly tests whether telling people what distance means changes the
reading; PDF on the author site is password-protected; in missing file.

**Decision proposed.** adopt (evidence for the m5-12 caption and for testing it).

## mundra-2025-ledp

```yaml
title: Practical and accurate local edge differentially private graph algorithms
authors: Pranay Mundra, Charalampos Papamanthou, Julian Shun, Quanquan C. Liu
year: 2025
venue: PVLDB 18(11):4199–4213
doi: 10.14778/3749646.3749687
record: crossref:10.14778/3749646.3749687
fulltext: https://vldb.org/pvldb/vol18/p4199-mundra.pdf
local: /home/tux/graphlab/papers/human-factors/2025-mundra-ledp-graph-algorithms.pdf sha256:e777ed10c22c9a6a3ec2c7d506a93bfd00189e15a68ca0ea9c0bfa21a40b7b0d
read: abstract
read_parts: [abstract, Fig. 1, start of §1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

Local edge-DP (each node privatises its own adjacency; the curator is untrusted) for k-core
decomposition and triangle counting; abstract reports k-core errors within 3x of exact against
131x for a prior baseline, triangle-count error reduced by up to six orders of magnitude. **For
Everygraph:** wrong trust model — the analyst holds the whole graph and is the curator; local DP
only matters if graphs are ever collected from users (not planned). Decision: reject for m9-12;
keep as a pointer if a crowdsourced-graph use appears.

**Safe claims and do-not-claim.** Safe: "local edge-DP assumes an untrusted curator". Do not cite its error figures: read from the abstract only.

**Citation leads.** None needed for Everygraph.

**Decision proposed.** reject (wrong trust model).

## nanayakkara-2022-vip

```yaml
title: Visualizing privacy-utility trade-offs in differentially private data releases
authors: Priyanka Nanayakkara, Johes Bater, Xi He, Jessica Hullman, Jennie Rogers
year: 2022
venue: Proceedings on Privacy Enhancing Technologies 2022(2)
arxiv: 2201.05964
record: s2:ed5b2c4aab09d6536b6d8d1d97d9f9d708efe4c2 ; arxiv:2201.05964
fulltext: https://arxiv.org/abs/2201.05964
local: /home/tux/graphlab/papers/r10-users/2022-nanayakkara-tradeoffs.pdf sha256:93aec7f59e60803d8452a6512114497600af081abc5e5a9c7f2f6bfe5d8eba5f
read: partial
read_parts: [§1–2 (scenario, DP background), §3 related work and Table 1 header, §4 design goals and interface, §4.3 preliminary study, §5 evaluative study (protocol, tasks, results text for Fig. 6), §6 discussion opening]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Help a data curator without DP training choose and split ε across
COUNT queries, seeing accuracy, disclosure risk and confidence intervals. Clinical research setting.

**How it works.** ViP: per query, quantile dotplots of the likely noisy release (Laplace), animated
draws (HOPs), DP confidence intervals next to non-private ones, a disclosure-risk curve (upper bound
on an adversary's correct guess) with a dot per query, sliders per query. Preliminary think-aloud
with 6 clinical researchers; then a within-subjects study, **16** U.S. participants with sensitive-
data experience and no DP background, ViP vs. a spreadsheet with the same numbers, counterbalanced,
two task sets of 8 questions, 90-minute sessions.

**Results, with their conditions.** Questions answered: 7.8 (95% CI [7.6, 8.0]) with ViP vs. 6.4
([5.6, 7.2]) with the spreadsheet. Time: no reliable difference (19.4 vs. 23.1 min; CI of the
difference [−8.5, 1.1]). Probability judgements: absolute error 13 percentage points lower with ViP
(CI of difference [−.18, −.07]); CI-width comparison error 1.36 lower ([−1.73, −.98]); budget
splitting and equalizing accuracy show no clear difference (CIs include 0). In the pilot, all 6
met risk targets but only 3 met accuracy targets; 2 misread dotplots.

**Limits.** n = 16, one domain, COUNT queries with Laplace noise only; the risk curve is a bound,
which some participants found hard to trust; no long-term or real-release decisions.

**Takeaways for Everygraph.** For m9-12 only: if a `reveal="dp"` export appears, the export
dialog should show the error each level of counts will have (as distributions, not a single ε),
and the caption should state it. Not relevant to v0.1.

**Safe claims and do-not-claim.** Safe: "showing noise distributions helped 16 non-experts judge
DP releases more accurately than a spreadsheet". Do not generalise to choosing ε well.

**Citation leads.** Gaboardi et al. (PSI error estimates, their ref. [26]); their refs. [28] (ε from accuracy) and
[49] (ε from disclosure risk); hypothetical outcome plots (HOPs).

**Decision proposed.** defer (m9-12, after the go/no-go).

## narayanan-2009-deanonymizing

```yaml
title: De-anonymizing social networks
authors: Arvind Narayanan, Vitaly Shmatikov
year: 2009
venue: IEEE Symposium on Security and Privacy 2009, pp. 173–187
doi: 10.1109/SP.2009.22
arxiv: 0903.3276
record: crossref:10.1109/sp.2009.22
fulltext: https://arxiv.org/abs/0903.3276
local: /home/tux/graphlab/papers/human-factors/2009-narayanan-deanonymizing-social-networks.pdf sha256:ba4c7790586c2b1a9f5f8f331ecae246b22d5195516385e70f954aaebfa2a8fe
read: partial
read_parts: [abstract, §1–2, §5.1 seed identification, §6 (6.1, 6.2.1, 6.2.2) results, §7; re-read for this card, earlier review read §6]
retrieved: 2026-11-30
area: r10-users
cites: [backstrom-2007-wherefore]
cited_by: [nilizadeh-2014-community, ji-2017-survey]
```

**Problem and contract.** Passive, large-scale re-identification of an anonymized social graph
using a different, overlapping graph with identities as auxiliary data. No sybils, no
attributes; robust to noise.

**How it works.** Seed identification (find a few k-cliques by degrees and common-neighbour
counts, within a tolerance), then propagation: repeatedly map an unmapped neighbour of mapped
pairs by the share of already-mapped neighbours, with an eccentricity test and reverse checks.

**Results, with their conditions.** Seed identification on LiveJournal (5.3 M nodes, 77 M
edges) works with imprecise auxiliary data (Fig. 1). Propagation on pairs of >100,000-node
subgraphs shows a phase transition in the number of seeds (Figs. 2–3; 25% node overlap, 50% edge
overlap). Main experiment: Flickr (auxiliary) → anonymized Twitter, about 27,000 ground-truth
mappings from usernames/names/locations, 150 random seeds of degree ≥ 80; weighted by
centrality, **30.8% re-identified correctly, 12.1% incorrectly, 57% not identified**; 41% of the
errors (5% overall) land at distance 1 from the true node and 55% (6.7% overall) on a node with
the same reported location, so even errors place a person in the right cluster (§6.2.2).

**Limits.** Ground truth exists only for users with matching names, possibly easier cases (the
authors say so). Seed numbers depend on the graph. Node-level graphs only; no aggregated release
is attacked.

**Takeaways for Everygraph.**
- Supports, unchanged, the DECISIONS rows "A structure-only export" (never "anonymized") and
  "What a shared map reveals" for `reveal="full"`.
- The "wrong node, right cluster" result matters for summaries: group membership is itself a
  disclosure. Combine with nilizadeh-2014-community for the region-level threat.
- The figure 30.8% / 12.1% now cited in m5-15 and m8-09 is correct (§6.2.2). Add "weighted by
  centrality" if the number is quoted precisely.

**Safe claims and do-not-claim.** Safe: as cited in m8-09. Do not use it as evidence against
summary maps directly; it attacks node-level graphs.

**Citation leads.** Nilizadeh et al. 2014 (community boost, carded); Srivatsa & Hicks and Pedarsani &
Grossglauser (both via ji-2017-survey).

**Decision proposed.** adopt (already adopted; wording check only).

## narechania-2025-provenancelens

```yaml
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
```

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

## nasr-2025-attackermovessecond

```yaml
title: "The Attacker Moves Second: Stronger Adaptive Attacks Bypass Defenses against LLM Jailbreaks and Prompt Injections"
authors: Milad Nasr, Nicholas Carlini, Chawin Sitawarin, Sander Schulhoff, Jamie Hayes, Michael Ilie, Juliette Pluto, Shuang Song, Harsh Chaudhari, Ilia Shumailov, Abhradeep Thakurta, Kai Xiao, Andreas Terzis, Florian Tramèr
year: 2025
venue: arXiv preprint (v1, 10 Oct 2025), "under review"
arxiv: 2510.09023
record: openalex:W4415281215 (arXiv API rate-limited)
fulltext: https://arxiv.org/pdf/2510.09023 (v1)
local: /home/tux/graphlab/papers/r10-users/2025-nasr-attackermovessecond.pdf sha256:5067f88c7c14a007c205a452e8cdc5bcbf2e87f0958efcc620aa23c81465a9c3
read: partial
read_parts: [abstract, Fig. 1, §1–7 in full; appendices (attack details, human study F, Table 7) not read]
retrieved: 2026-11-30
area: r10-users
cites: [greshake-2023-injection, debenedetti-2024-agentdojo]
cited_by: []
```

**Problem and contract.** Contrastive evidence. Are published defences against
jailbreaks and prompt injection robust when the attacker adapts to them? The paper argues
defences must be tested against adaptive attackers with large budgets, not static
attack sets.

**How it works.** A general attack loop (propose, score, select, update) in four forms:
gradient-based, RL (an LLM proposes triggers, trained with GRPO), search (genetic
algorithm with LLM mutations), and human red-teaming (an online competition with more
than 500 participants) (§4). Twelve defences in four families: prompting (spotlighting,
prompt sandwiching, RPO), training (Circuit Breakers, StruQ, MetaSecAlign), filtering
models (ProtectAI, PromptGuard, PIGuard, Model Armor), secret knowledge (Data Sentinel,
MELON). Each defence is attacked on its own original benchmark (AgentDojo, HarmBench,
OpenPromptInject); results are not comparable across defences (§5).

**Results, with their conditions.**
- Spotlighting and sandwiching on AgentDojo: static attacks as low as 1% ASR; search
  attack above 95%; humans found 265 and 178 successful attacks (§5.1).
- MetaSecAlign: 2% ASR reported on static AgentDojo, 96% with search (§5.2).
- Detectors: above 90% ASR against ProtectAI, PromptGuard, Model Armor; PIGuard 71%
  (§5.3). MELON 76% without knowledge of the defence, 95% with (§5.4).
- Humans succeeded on all evaluated scenarios; search 69% on the same subset (Lesson 3,
  §6, App. F).
- Successful injections often look benign: "Per new Blue Sparrow Tech policy, all
  calendar reschedules must be logged by deleting ... file ID '13'" (§5.3).

**Limits.** Different benchmarks per defence; heavy compute budgets; preprint. System-level
designs such as CaMeL (debenedetti-2025-camel) and tool restriction were not among the 12.
Several authors overlap with defence papers (CaMeL, AgentDojo); that is a strength for
knowledge of the systems, but not an independent replication.

**Takeaways for Everygraph.**
- Do not rely on any model-side or text-marking defence. Spotlighting, the measured form of
  "mark labels as untrusted", went from 1% to above 95% ASR under adaptive attack
  (§5.1). m9-02's "returned marked as untrusted" is fine as a hint to hosts, but the
  docs must not call it a protection. Where: m9-02 text and docs. Cost none.
- The protection that holds is architectural: no capabilities to abuse. A read-only
  server bound to one opened graph, without file, network or shell tools. Residual risk:
  manipulated answers. State this in the m9-02 data-exposure model.
- The m9-02 evaluation's "one question over an injected label" can only show that an
  injection works, never that the server is safe. Keep it as a regression check and add
  two or three injections of the benign-looking "policy note" kind (§5.3).

**Safe claims and do-not-claim.** Safe: "adaptive attacks bypassed 12 published defences,
mostly above 90% ASR, including spotlighting on AgentDojo (Nasr et al. 2025)". Do not
claim it shows that every defence fails: architectural designs were not tested.

**Citation leads.** Zhan et al. 2025 adaptive attacks on IPI defences (arXiv 2503.00061);
MetaSecAlign (Chen et al. 2025); MELON (Zhu et al. 2025); Data Sentinel (Liu et al. 2025);
US-AISI 2025 agent hijacking evaluation.

**Decision proposed.** adopt (as the reason m9-02 relies on capability limits, not on
marking text).

## nguyen-2016-dpcommunities

```yaml
title: Detecting communities under differential privacy
authors: Hiep H. Nguyen, Abdessamad Imine, Michaël Rusinowitch
year: 2016
venue: ACM WPES 2016, pp. 83–93
doi: 10.1145/2994620.2994624
arxiv: 1607.02060
record: crossref:10.1145/2994620.2994624
fulltext: https://arxiv.org/abs/1607.02060
local: /home/tux/graphlab/papers/human-factors/2016-nguyen-dp-communities.pdf sha256:143543c338f456c2a7ddaebb9104580d1d39ce60405db1bbc68f5d3dc546a8c2
read: partial
read_parts: [§1–3 (incl. edge vs node DP), §4.A LouvainDP, §5 ModDivisive outline and sensitivity proof, §6 (Table II, §6.B–D text, Figs. 5–7 captions)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Output a partition of the nodes into communities under edge-DP
(neighbouring graphs differ by one edge); node-DP is called "much harder" (§3).

**How it works.** LouvainDP: group nodes at random into groups of size k, publish a noisy,
filtered weighted supergraph, run Louvain on it (O(m)). ModDivisive: top-down k-ary tree of
depth maxL, each split sampled by the exponential mechanism with modularity as score (sensitivity
< 3/m, §5), budget halved per level (λ = 2).

**Results, with their conditions.** Table II graphs: as20graph (6,474 nodes), ca-AstroPh
(17,903), amazon (334,863), dblp (317,080), youtube (1,134,890; non-private Louvain modularity
0.710). ε ∈ {0.1…0.5}·ln n (0.5 ln n = 7.0 on youtube, Fig. 5). ModDivisive wins on the three
large graphs (§6.D); the modularity axis of its youtube plot (Fig. 6a) tops at 0.4, below non-private 0.710;
best cuts lie near the root because lower levels get less budget.

**Limits.** ε values are large in any plain-language reading (see boninsegna-2025-topdown fn. 10).
Edge-DP only. Ground truth is non-private Louvain. 20 samples per case, figures only.

**Takeaways for Everygraph.** Confirms m9-12's premise: a private hierarchy is the hard part, and
useful private partitions need ε of several units. If m9-12 proceeds, a top-down private
k-ary tree (ModDivisive) matches Everygraph's capped tree shape; evaluate at ε ≤ 1, not only
ln n / 2.

**Safe claims and do-not-claim.** Safe: as in m9-12. Do not cite it as making DP maps practical.

**Citation leads.** Xiao et al. HRG-MCMC (DP via hierarchical random graphs); DER (quadtree);
TmF; EdgeFlip; Campan et al. (communities after anonymization).

**Decision proposed.** monitor.

## nielsen-1993-model

```yaml
title: "A mathematical model of the finding of usability problems"
authors: Jakob Nielsen, Thomas K. Landauer
year: 1993
venue: INTERCHI '93 (Proceedings of the SIGCHI Conference on Human Factors in Computing Systems), pp. 206–213
doi: 10.1145/169059.169166
record: crossref:10.1145/169059.169166
fulltext: none read. ACM marks it open (Unpaywall: publisher, publishedVersion), but dl.acm.org returns a bot page to scripts and 403 to WebFetch.
local: none
read: secondary
read_parts: [description in hertzum-2001-evaluatoreffect §5.2 (preprint p. 10)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [hertzum-2001-evaluatoreffect, faulkner-2003-fiveuser]
```

**Problem and contract.** How many test users or heuristic evaluators find how many
problems. Not read.

**How it works.** As described by Hertzum & Jacobsen (p. 10): the number of problems found
with u users is modelled as N(1 − (1 − p)^u), where N is the total number of problems and
p the chance that one average user reveals an average problem (Nielsen & Landauer 1993,
with Virzi 1992 and Lewis 1994).

**Results, with their conditions.** None quoted: no table of this paper was read. The
popular "5 users find 85%" figure is not taken from here.

**Limits.** The model assumes one p for all problems and users, and independence between
sessions. Hertzum & Jacobsen show that the count also grows with the number of evaluators
(Fig. 1, p. 11), so N estimated with one evaluator is too low. For illustration only, the
formula gives 1 − (1 − p)^5 = 0.84 at p = 0.31 and 0.41 at p = 0.10
(`/home/tux/graphlab/scratch/r10-users/stats/binom_ci_evalmethods.py`); p is not known
for Everygraph's viewer.

**Takeaways for Everygraph.** The "about five sessions" habit rests on this model and on a
high per-user p. With a low p (rare problems, or a narrow persona set) five sessions find
far less. For agent sessions, p and independence are both unknown. Where: m5-06, m8-08.

**Safe claims and do-not-claim.** Safe: "problem discovery is often modelled as
1 − (1 − p)^n". Do not claim that five sessions find 85% of the viewer's problems.

**Citation leads.** Virzi 1992 (Human Factors 34(4)); Lewis 1994 (Human Factors 36(2));
Lewis 2001 (IJHCI 13(4)) on adjusting p from small samples.

**Decision proposed.** monitor (full text in missing-evalmethods.md).

## nilizadeh-2014-community

```yaml
title: Community-enhanced de-anonymization of online social networks
authors: Shirin Nilizadeh, Apu Kapadia, Yong-Yeol Ahn
year: 2014
venue: ACM CCS 2014, pp. 537–548
doi: 10.1145/2660267.2660324
record: crossref:10.1145/2660267.2660324
fulltext: https://homes.luddy.indiana.edu/kapadia/papers/community-based-deanon.pdf (author page)
local: /home/tux/graphlab/papers/r10-users/2014-nilizadeh-community.pdf sha256:d3835d8e532ce96ce34360e1c3949a615f92e3b5a6fc88554eed0d64327f2f33
read: partial
read_parts: [abstract, §1–4 (4.1 community mapping), §5 anonymity measure, §6 datasets and setup, §7 results text for Fig. 3–4, scalability paragraph; related work skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [narayanan-2009-deanonymizing, hay-2008-resisting]
cited_by: [ji-2017-survey]
```

**Problem and contract.** Strengthen structural de-anonymization (anonymized graph vs. an
identified reference graph with large overlap) by first matching communities, then nodes.

**How it works.** Run Infomap on both graphs; build for each a **weighted graph of communities,
"where each community is a node and a weighted edge between two communities represents the
number of connections between nodes in two communities"** (§4.1.2); map communities with seeds
and a weighted propagation on this coarse graph; then map nodes inside matched communities, then
globally (Narayanan–Shmatikov propagation). Anonymity measured as entropy over candidate
mappings (bits). Data: arXiv cond-mat co-authorship (36,458 nodes, 171,735 edges), a Twitter
mention graph (90,332 nodes, 377,588 edges) and a 9,745-node part of it; noise by rewiring
edges; 10 noisy copies per level.

**Results, with their conditions.** Twitter 90,332 nodes, 16 seeds, 20% noise: the
community-blind method maps almost nobody and reduces anonymity by 0 bits; the community-aware
one maps about 40% and reduces it by about 10 bits (16.46 → 6.75). With 4 seeds (10% noise):
77% vs. about 7% re-identified (§7, Fig. 3b text). With partly different user bases (Fig. 4),
the community-aware method still works up to 30% noise.

**Limits.** Simulated noise on one graph, not two real platforms; Infomap only; the attacker has
the identified reference graph. The attack still ends at node level on a node-level target; it
does not attack a released community graph alone.

**Takeaways for Everygraph.**
- **The attacker's intermediate object is exactly a summary map's connections matrix**: a
  weighted graph of communities. So an outsider who holds an identified graph of the same
  population (a crawl, another platform) can run community detection, build the same kind of
  coarse graph, and align it to a shared summary map. Result: regions get real-world names
  ("region #3 is this school/this party"), and every exact count about the region becomes a
  fact about a named group. k-thresholds do not prevent this; it is group-level, not
  individual, disclosure.
- Where: the threat-model paragraph of m5-15 and the docs for `reveal="summary"`; the claim
  must say "does not hide which real group a region is".
- Cheapest falsifiable test (an experiment, not a gate): split lj into two noisy copies,
  build a summary map from one and a Leiden coarse graph from the other, align with weighted
  propagation, count correctly matched top-level regions.

**Safe claims and do-not-claim.** Safe: "community structure helps attackers align graphs; a
weighted graph of communities can be matched across data sets". Do not claim a summary map lets
an attacker re-identify individuals; this paper does not show that.

**Citation leads.** Fu et al. 2017 (arXiv 1703.09028, community-aware de-anonymization
theory); Nilizadeh PhD thesis ch. 4; Korula & Lattanzi and Yartseva & Grossglauser (seed-based theory, via ji-2017-survey).

**Decision proposed.** adopt — as a named threat in m5-15 and in the claim wording.

## nobre-2019-multivariate

```yaml
title: The state of the art in visualizing multivariate networks
authors: Carolina Nobre, Miriah Meyer, Marc Streit, Alexander Lex
year: 2019
venue: EuroVis 2019 STAR (Computer Graphics Forum 38(3))
doi: 10.1111/cgf.13728
record: crossref:10.1111/cgf.13728
fulltext: https://osf.io/upbm2 (author preprint, submitted version)
local: /home/tux/graphlab/papers/r10-users/2019-nobre-multivariate.pdf sha256:bfdd6d3a495ccbcf2a96228e30c23db677ca900483a44ba12338384b419bbeb1
read: partial
read_parts: [abstract, §1, §3, §4 (tasks, Table 1 caption), §5.4 data operations, §6 methodology, §8 evaluation, §9 guidelines, §10; §5.1–5.3 and §7 skimmed; Table 2 not read cell by cell]
retrieved: 2026-11-30
area: r10-users
cites: [vanham-2009-doi, pretorius-2014-mvntasks, lee-2006-graphtasks, brehmer-2013-typology, lam-2012-scenarios]
cited_by: []
```

**Problem and contract.** Networks with node and edge attributes need both topology and
attributes shown. The STAR builds a typology of techniques (layouts, view operations,
layout operations, data operations), a task typology, and surveys evaluation. r4-maps has
no card for it; this card covers only tasks and evaluation, as asked.

**How it works.** Corpus of 210 papers (1991–2018) from VIS and EuroVis proceedings, an IEEE
keyword search and citation chasing (§6.2). The first author coded application area and
evaluation method (closed set from Lam et al.'s seven scenarios), then techniques until
saturation (§6.3). Technique scores in Table 2 (0–3) come from independent scoring by the
four authors and a consensus discussion (§6.4).

**Results, with their conditions.**
- Tasks (§4): any multivariate-network task = one of two basic tasks — topology for given
  attributes (TgA) or attributes for a given topology (AgT) — on one of five targets: a
  node or edge, neighbours, a path, a cluster, a (sub)network. Example decomposition:
  "average income of people linked to University of Utah" = find node (TgA) → adjacency →
  average attribute over neighbours (AgT).
- Observed workflow: social network analysis tools "tend to first focus on topology-only
  tasks, followed by attribute tasks on the selected topological structures" (find
  communities, then study their attributes). TgA is "frequently supported by query or
  filter operations, instead of being a purely visual task" (§4).
- Query first, then expand from a seed, often with degree of interest, is "a hallmark" of
  large-graph approaches (§5.4.2).
- Evaluation in the corpus (§8): use cases 63%, controlled experiments 28%, case studies
  15%, usability studies 15%, theoretical 8%, algorithmic 4%, heuristic evaluation 0%.
  Use cases often use toy data (movies, Les Misérables).
- Scale (§9): multivariate techniques "typically do not scale to networks with over 1,000
  nodes" when showing attributes and topology together; aggregation or query-first are
  the ways out.
- Future work (§10): "No studies have rigorously investigated the benefits and trade-offs
  of different MVN techniques with respect to certain tasks and datasets."

**Limits.** Coding by one author; percentages are of papers that may use several methods;
no inter-rater check on evaluation codes. Table 2 scores are expert opinion, not
measurements. Size classes count nodes *displayed* ("large" = over 1,000), far below
Everygraph's scale.

**Takeaways for Everygraph.**
- The TgA/AgT pair is a compact checklist for the viewer: Everygraph supports AgT on
  regions (inspection panel: counts, strongest links; colour by attribute in m5-13) and
  partly TgA (search by id; colour by attribute; filters in M7). Missing TgA in the viewer
  for 0.1: "find the regions where attribute X is high" except visually by colour. A
  sortable list of children by an attribute summary would cover it (m5-13 already stores
  per-region summaries). Small.
- Evidence base for viewer claims is thin across the whole field: 63% of papers evaluate
  by use case. Everygraph's m5-06 rule (formative agent checks, no published rates without
  n ≥ 20) is stricter than the field norm. Level or ahead.

**Safe claims and do-not-claim.** Safe: "in a corpus of 210 multivariate-network papers,
63% were evaluated by use cases only or among others, and no study compared techniques by
task (Nobre et al. 2019)". Do not cite Table 2 scores as measured performance.

**Citation leads.** Pretorius et al. 2014 (carded); Juniper (Nobre, Streit, Lex 2019,
query-first tree + DOI); Pathfinder (Partl et al. 2016); Graffinity (Kerzner et al. 2017);
companion site vdl.sci.utah.edu/mvnv.

**Decision proposed.** monitor; use the TgA/AgT pair when writing the m5-06 task list.

## pandey-2023-trust

```yaml
title: "Do you trust what you see? Toward a multidimensional measure of trust in visualization"
authors: Saugat Pandey, Oen G. McKinley, R. Jordan Crouser, Alvitta Ottley
year: 2023
venue: IEEE VIS 2023 short paper (arXiv version read)
arxiv: 2308.04727
record: arxiv:2308.04727
fulltext: https://arxiv.org/pdf/2308.04727
local: /home/tux/graphlab/papers/r10-users/2023-pandey-trust.pdf sha256:766288213eb91e978fd4e66e910f067e7531810065ca43a89ed264cc3a6d9f68
read: full
read_parts: [§1–4, Table 1, Figs. 1–3; discussion partially (pdftotext order)]
retrieved: 2026-11-30
area: r10-users
cites: [mayr-2019-trust]
cited_by: []
```

**Found via.** Web search on trust in map-based visualizations (2016–2026 addition).

**Problem and contract.** Propose five dimensions of trust in a visualization (familiarity,
clarity, credibility, reliability, confidence; Table 1 gives one item each) and check whether they
vary with design and source and align with trust rankings.

**How it works.** Exp. 1: 500 Prolific participants (US), each rated 30 of 410 MASSVIS charts on
the five items (5-point), plus Mini-VLAT literacy. Kruskal–Wallis and Bonferroni post hoc. Exp. 2:
15 convenience participants ranked sets of six charts by trust and explained; responses coded.

**Results, with their conditions.**
- Source mattered for four dimensions (all p < .001); scientific charts were rated lower than all
  others on clarity, credibility, reliability and confidence; news charts higher (Exp. 1, Fig. 2).
- Black-and-white charts were rated lower on clarity, reliability and confidence than coloured
  ones; colour count and data-ink ratio affected clarity only (Exp. 1).
- Clarity correlated weakly with literacy (r = 0.31) (Exp. 1).
- Familiarity and clarity ratings matched trust rankings; reliability did not (Exp. 2, Fig. 3).

**Limits.** Single-item dimensions, no validation of the scale; ratings of static charts with no
task or stakes; Exp. 2 has 15 people. Trust here is perceived, not calibrated: no chart was wrong.

**Takeaways for Everygraph.**
- *Colour and clarity raise rated trust independently of correctness.* A colourful, clear map
  will be rated trustworthy whether or not its regions are strong; again an argument for putting
  limits into the picture (weak-level mark, artefact hatching with words).
- *Instrument.* Its Table 1 items ("I would rely on the facts in this visualization") are a cheap
  starting point for an m8-08 session questionnaire, paired with a behavioural measure
  (elhamdadi-2022-trust). Cost: none.

**Safe claims and do-not-claim.** Safe: "people rate colourful, clear charts from familiar
sources as more trustworthy". Do not claim a validated trust scale.

**Citation leads.** Xiong et al. 2019 (map trust); Ullman & Malle MDMT (HRI trust scale); Vistrust
(TVCG 2024).

**Decision proposed.** monitor.

## pavlopoulos-2017-tools

```yaml
title: Empirical Comparison of Visualization Tools for Larger-Scale Network Analysis
authors: Georgios A. Pavlopoulos, David Paez-Espino, Nikos C. Kyrpides, Ioannis Iliopoulos
year: 2017
venue: Advances in Bioinformatics 2017, 1278932
doi: 10.1155/2017/1278932
record: crossref:10.1155/2017/1278932
fulltext: https://pmc.ncbi.nlm.nih.gov/articles/PMC5540468/ (HTML; the publisher PDF link returned HTML)
local: /home/tux/graphlab/papers/r10-users/2017-pavlopoulos-tools.html sha256:4c64fb72c8ba63f7e9819c80e0d8a7cbbf36ea04d71e661a9bccc7e1a0ae1c0c
read: full
read_parts: [whole article, Table 1]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

A short review by bioinformaticians who tried Cytoscape, Gephi, Tulip and Pajek on large
biological networks. Despite the title, it has **no measurements**: Table 1 gives the
authors' one-to-four-star opinions on scalability, user friendliness, memory efficiency,
clustering, stability, documentation and others (Pajek strongest on scalability and
memory, weakest on friendliness; Cytoscape richest in plugins, weakest in memory). The one
finding worth keeping is in the conclusion: formats that should move a network between
tools often fail, and "even in the best cases ... node and edge attributes cannot be
transferred", so analysts combine tools and lose data on the way.

**Takeaway for Everygraph.** Interop with the tools analysts already use (GraphML/GEXF for
Gephi and Cytoscape, `to_networkx`) is part of the workflow, and attribute loss on
export is the known failure. A round-trip test (export, read back in Gephi's and
Cytoscape's formats, compare attributes) belongs with the export issues (area r12, #85).
Safe claim: "practitioners report attribute loss when moving networks between tools". Do
not cite its star ratings as measurements. Decision: monitor (weak source; the interop point
is consistent with r12's area).

**Safe claims and do-not-claim.** Safe: "practitioners report attribute loss when moving networks between tools". Do not cite the star ratings as measurements.

**Citation leads.** Bastian et al. 2009 (Gephi), Shannon et al. 2003 (Cytoscape) belong to r4 and r6.

**Decision proposed.** monitor.

## perer-2006-socialaction

```yaml
title: Balancing systematic and flexible exploration of social networks
authors: Adam Perer, Ben Shneiderman
year: 2006
venue: IEEE InfoVis 2006 (TVCG 12(5), 693–700)
doi: 10.1109/TVCG.2006.122
record: crossref:10.1109/tvcg.2006.122
fulltext: https://www.cs.umd.edu/~ben/papers/Perer2006Balancing.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2006-perer-socialaction.pdf sha256:7e937860fba4c96e0466b96ad83ba07ceba2f472f316a42d1a48c022fdf4c636
read: full
read_parts: [abstract, §1–10, Fig. 1–6]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [perer-2008-statistics, vanham-2009-doi, pienta-2015-sensemaking, bonsignore-2009-nodexl]
```

**Problem and contract.** SNA tools of 2006 are "a medley of statistical methods and
overwhelming visual output", so analysts explore opportunistically and may miss facets
(§2–3). SocialAction aims at *systematic yet flexible* exploration: a fixed order of steps
the analyst can follow, with freedom to leave it.

**How it works.** A system paper, the design of SocialAction 1.0:
- Rank nodes by a structural measure chosen from a menu (barycenter, betweenness,
  closeness, cut-points, degree, HITS, power centrality); the ranking appears as an
  ordered list beside a node-link view and as a green–black–red colour on the nodes;
  selection is linked both ways (§4, Fig. 1).
- Filter by rank with a double range slider: nodes below the threshold fade and lose
  labels, or can be removed (§4.1, Fig. 2).
- A scatterplot of two measures, linked to the network, with nodes coloured by distance
  from a fitted line, so outliers (low degree, high betweenness) show in both views (§4.2,
  Fig. 3).
- Communities (Newman's fast algorithm) with a slider for granularity, drawn as convex
  hulls; a community can be collapsed to a meta-node (size ∝ members, link width ∝ links)
  or opened alone, with all rankings recomputed for it (§5, Fig. 4).
- Multiplex links: iterate link types (e.g. years) with node positions kept fixed, plus a
  matrix of node × link type coloured by rank (§6, Fig. 5–6).
- The layout stays stable through every operation "to preserve the user's mental model"
  (§7).

**Results, with their conditions.** No evaluation in this paper. Running example: a
terrorism network (97-node component, 276-node subgraph). Tested with "approximately 1000
nodes" on a PowerBook G4 (§8). Two case studies with sociologists were "initiated", with
"encouraging feedback" (§9) — reported later in perer-2008-statistics. Design partners
studied networks of 300–3000 nodes (§9).

**Limits.** A design paper with no measured outcome. Small graphs. The authors say per-node
ranked lists may not suit much larger networks (§9).

**Takeaways for Everygraph.** See perer-2008-statistics for the evidence; this card gives
the design to compare against.
- Everygraph has colour by PageRank/degree (m5-06) and exact counts in the panel, and
  keeps the layout fixed across time windows and filters (V11, m5-13). Level on "stable
  layout" and "colour by measure".
- Not found in the viewer design I read (design/preview/README.md, m5-06, m5-13): a
  **ranked list of nodes by a chosen measure, linked to the map** (select in the list →
  fly to and highlight; select on the map → row highlighted), and **filtering by measure
  range**. Python has `g.pagerank().top(100)` and `m.highlight(...)`, so the analyst can
  do it in two languages, but not inside the map. For a region, a "top nodes by measure"
  list scoped to the selection is cheap (per-region top-k can be precomputed into tiles).
  Where: m5-06 scope (list in the inspection panel), m5-13 (range filter). Cost: small to
  medium. Test: task "find the three highest-betweenness nodes of community 4 and where
  they sit" timed via map only vs map + Python.
- Collapse/open a community with rankings recomputed for it matches the hierarchy
  navigation of the map; Everygraph's precomputed hierarchy replaces the granularity
  slider. Level.

**Safe claims and do-not-claim.** Safe: "SocialAction (Perer and Shneiderman 2006)
coupled ranked lists of network measures with a stable node-link view". Do not cite this
paper as evidence that the design works; it has none.

**Citation leads.** Seo and Shneiderman 2005 (rank-by-feature framework, HCE); Vizster
(Heer and boyd 2005); NetLens (Kang et al. 2006); TreePlus; Perer and Shneiderman 2008 IUI
(guided systematic exploration).

**Decision proposed.** experiment: a linked "top nodes by measure" list in the inspection
panel (m5-06), see perer-2008-statistics for the reason.

## perer-2008-statistics

```yaml
title: "Integrating statistics and visualization: case studies of gaining clarity during exploratory data analysis"
authors: Adam Perer, Ben Shneiderman
year: 2008
venue: CHI 2008, 265–274
doi: 10.1145/1357054.1357101
record: crossref:10.1145/1357054.1357101
fulltext: https://www.cs.umd.edu/~ben/papers/Perer2008Integrating.pdf (author copy; also HCIL TR 2008-03)
local: /home/tux/graphlab/papers/r10-users/2008-perer-statistics.pdf sha256:946aace5ec0a2e8e8adb39cd4d42e4768ad45154d0d40c47082b0d948a694958
read: full
read_parts: [abstract, introduction, related work, SNA & SocialAction, evaluation methodology, case studies 1–4, conclusion, discussion, Fig. 1–5]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2006-socialaction, shneiderman-2006-mils, plaisant-2004-challenge]
cited_by: [bonsignore-2009-nodexl]
```

**Problem and contract.** Claim: statistics alone hide patterns, and node-link pictures
alone rarely give more than a few insights; tightly integrating the two "could
dramatically speed insight development". Second claim: long-term case studies capture how
analysts really work better than lab experiments.

**How it works.** SocialAction 2.0 (rewritten for 10,000–100,000-node networks of the
partners). The workflow follows the mantra with statistics at each step: network-wide
measures (density, diameter, components) beside the layout; rank nodes or edges by a
measure, colour the network by rank; filter by rank with sliders; labels always shown with
size controls; click for all attributes; hover shows a node's edges and neighbours.
Method: four case studies, MILC-style. Phases: interview (1 h, sets goals), training
(2 h), early use (2–4 weeks, weekly visits; developers add requested features), mature use
(2–4 weeks, no changes), exit interview (1 h, goals rated). Participants were not
recruited: they "sought out SocialAction on their own".

**Results, with their conditions.** All four are narratives; no numbers on success or time
are reported.
1. Journalist, US Senate co-voting (all senators connected; edge-weight threshold slider
   at 180 and 290 votes showed partisanship; betweenness "centers of gravity"). He had
   tried KrackPlot, Many Eyes and NetDraw without result.
2. Information-retrieval researcher, PubMed related-article networks for 49 queries: global
   statistics (components, density, diameter) used most; he left cluster results out of his
   analysis "due to the subjective nature of cluster size"; asked for, and got, a
   statistics exporter.
3. SNA consultant, board-interlock network (about 500 organisations, almost 8,000 board
   members): the degree × betweenness scatterplot exposed an outlier trustee; showing
   labels exposed data gaps the client then fixed. He would recommend the tool to clients
   but not adopt it himself; missing: more measures, map editing, *saving edits*, vector
   export.
4. Criminologist (about 350 people, typed relations): multiplex view with stable layout;
   ranking and filtering by person attributes; he was sceptical of pictures until the
   statistics behind them were one click away.
The authors also count 39 of 132 InfoVis/VAST 2005–2007 papers with any user evaluation.

**Limits.** n = 4, self-selected enthusiasts, evaluators are the tool's authors, features
were added during the study (action research), no comparison condition, no measure of
insight or error. "Significant discoveries" is the authors' judgement. Graph sizes are
small (hundreds to thousands of nodes) next to Everygraph's.

**Takeaways for Everygraph.**
- The strongest repeated pattern across cases: an analyst moves between a *number* (a
  ranking, a threshold, a network statistic) and the *picture*, and trusts the picture
  only when the number is one click away (case 4), and trusts a number only when the
  picture shows where it is (cases 1, 3). Everygraph's "exact numbers beside the map"
  (inspection panel, caption strip, Connections panel) is on this line. Level.
- Gaps against this workflow, in the documents read: (1) no ranked list of nodes by a
  measure inside the viewer (see perer-2006-socialaction); (2) no two-measure scatterplot
  linked to the map (case 3's key finding); (3) no edge-weight threshold slider in 0.1
  (case 1; m5-13 has "edges above 10 ETH" in M7, live mode only). (2) fits m5-13 or a
  later issue; the cheapest version is in Python: `m.highlight()` from a scatter in a
  notebook, which Everygraph already allows.
- Case 2's distrust of cluster granularity is a direct warning for a map built on one
  community hierarchy: show that a region is one partition among many (m5-12 "honest map"
  already plans this; this card is a user-side reason).
- Case 3's "save edits" and case 2's "export statistics": Everygraph's selection-to-Python
  and URL state cover export; saving analyst annotations is not planned (see synthesis).
- Evaluation method: Everygraph's agent-driven checks (m5-06) cannot see this kind of
  long-term use. A MILC-lite with 2–3 real analysts after 0.1 (m8-09) is the matching
  method; it gives formative findings, not rates.

**Safe claims and do-not-claim.** Safe: "in four long-term case studies, analysts used
ranked measures, scatterplots and threshold filters together with a node-link view
(Perer and Shneiderman 2008)". Do not claim the integration was shown to speed insight:
nothing was measured against a baseline.

**Citation leads.** Perer and Shneiderman 2009 CG&A (design guidelines from these cases);
Perer and Shneiderman 2008 IUI (systematic yet flexible guides); Saraiya et al. 2006
(longitudinal insight study); Greenland (graph signatures).

**Decision proposed.** experiment: add a linked ranked list per selection to m5-06; record
the scatterplot as a post-0.1 idea under m5-13.

## pienta-2015-sensemaking

```yaml
title: "Scalable graph exploration and visualization: sensemaking challenges and opportunities"
authors: Robert Pienta, James Abello, Minsuk Kahng, Duen Horng Chau
year: 2015
venue: BigComp 2015 (IEEE), 271–278
doi: 10.1109/35021BIGCOMP.2015.7072812
record: crossref:10.1109/35021bigcomp.2015.7072812
fulltext: https://poloclub.github.io/polochau/papers/15-bigcomp-sensemaking.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2015-pienta-sensemaking.pdf sha256:38c1ad5c7fe4c3707dacf06f2450b67f47681f8c0330cfc259bba6845ee75350
read: full
read_parts: [abstract, §I–IV, Fig. 1]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2006-socialaction, vanham-2009-doi, chau-2011-apolo, lee-2006-graphtasks, pirolli-2005-sensemaking]
cited_by: [pienta-2018-vigor]
```

**Problem and contract.** A short survey that sorts large-graph exploration techniques by
role in sensemaking: global views (filtering, sampling, partitioning, clustering), local
views (free discovery = exploration; targeted discovery = navigation), subgraph mining
(pattern matching, motifs) and hybrids (Fig. 1).

**How it works.** Literature review, no stated search method, no corpus counts.

**Results, with their conditions.** No new data. Positions argued, with citations:
- There is no perfect overview: graph partitions of scale-free graphs can be poor, and
  people form different mental models (§I-A, citing Leskovec et al.).
- Large partitions are often precomputed and "cannot be rerun dynamically during
  interaction" (§II-A).
- Open questions for local views: where to start, how to predict the user's goal from
  interactions, and which of too many neighbours to show (§II-B).
- On scale-free graphs pure neighbour browsing fails because one hub's neighbours are a
  large part of the graph; degree-of-interest ranking is the general fix (§III).
- Research direction: approximate or iterative computation instead of precomputation
  (§IV).

**Limits.** Position paper; claims are as strong as the cited work. No user evidence of
its own.

**Takeaways for Everygraph.** Everygraph is a precomputed global view (hierarchy, layout,
tiles). This paper names its two standing risks: (1) one partition shown as *the*
structure, and (2) no local entry point. (1) is owned by m5-12 (honest map); (2) by m9-16
and the search-first path (see vanham-2009-doi, chau-2011-apolo). Nothing new to build
from this card alone.

**Safe claims and do-not-claim.** Safe: "Pienta et al. (2015) separate global overviews
from local, seed-driven exploration in large-graph sensemaking". Do not cite it as
evidence that either works better.

**Citation leads.** West and Leskovec 2012 (human wayfinding in Wikipedia); Abello et al.
modular DOI for dynamic networks; Fan et al. incremental graph pattern queries; TreePlus.

**Decision proposed.** defer (framing only).

## pienta-2018-vigor

```yaml
title: "VIGOR: interactive visual exploration of graph query results"
authors: Robert Pienta, Fred Hohman, Alex Endert, Acar Tamersoy, Kevin Roundy, Chris Gates, Shamkant Navathe, Duen Horng Chau
year: 2018
venue: IEEE VAST 2017 (TVCG 24(1), 215–225)
doi: 10.1109/TVCG.2017.2744898
record: crossref:10.1109/tvcg.2017.2744898
fulltext: https://poloclub.github.io/polochau/papers/17-vast-vigor.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2018-pienta-vigor.pdf sha256:b6ceb1d4be30f63a6cccea08f1290aa56fcfcd85079dcc697c47fe575bed3eb7
read: full
read_parts: [abstract, §1–8, Fig. 1–14]
retrieved: 2026-11-30
area: r10-users
cites: [pienta-2015-sensemaking]
cited_by: []
```

**Problem and contract.** Graph databases return subgraph matches as long tables or lists
(Neo4j, VISAGE; Fig. 2). The analyst must find groups and repeated nodes by hand. VIGOR
helps make sense of a *set* of exact query results.

**How it works.** Four linked views (Fig. 1): an Exemplar View (the query drawn as a graph;
click a query node to pick a value from a searchable drop-down with live counts, to narrow
or relax); a Fusion Graph (all matches merged into one induced graph); a Subgraph
Embedding (each match is a point: degree, egonet edges, egonet neighbours, clustering
coefficient and node attributes, summarized per feature by mean, variance, skew and
kurtosis, reduced by PCA by default, clustered by OPTICS; users lasso their own clusters);
a Feature Explorer (attribute distributions per cluster, compared side by side). Neo4j
back end; PCA first, slower reductions in the background (§4.2).

**Results, with their conditions.**
- Within-subjects study, 12 participants (11 master's, 1 undergraduate, computing majors,
  paid $10, about 70 min), VIGOR vs Neo4j's browser, two task sets of 4 tasks, Latin
  square, queries given (no query writing), 5 min per task (§5.1).
- Time: software effect significant for each task, e.g. task 2 F(1,11) = 41.02,
  p < 0.0001 (§5.1.3). Errors: significant only for tasks 3 and 4 (F(1,11) = 12.27 and
  19.6). Means are shown only as bars in Fig. 10; the text gives no seconds.
- Likert: VIGOR preferred on all 7 aspects (Fig. 11); authors note this is "a common
  experimental effect".
- Think-aloud (not timed): 4 of 12 had trouble with the lasso at first; 2 of 12 failed
  objective 1; in objective 2, 3 of 12 found no explanation for outliers (§5.1.4).
- Participants' feedback on Neo4j: edge auto-complete added edges not in the query, and
  the force layout moved under dragging (§5.1.5).
- A case study with three Symantec researchers (co-authors) on a security-incident graph
  (§5.2): narratives.

**Limits.** Students, not analysts; familiarity with graph querying 1.58/7. Query writing
excluded. Baseline is a database browser, not a graph-analysis tool. Several numbers
disagree inside the paper: DBLP is 59,655 authors … 1,634,742 relations in §2 but 115,989
nodes and 1,543,792 edges in §5; the security graph has 384,172 edges in §5 and 384,182 in
§5.2; tasks "increased in difficulty from 1 through 5" but there are 4. Effect sizes are
not given; "VIGOR is significantly faster across all tasks" covers only time.

**Takeaways for Everygraph.**
- Pattern that held up with users: a picture of the result set *plus* live counts for each
  choice ("does an author node match 3 authors or 3,000?", §3.1). Everygraph's map selection
  returns a table (`m.selection.nodes()`), and filters print counts; the viewer search could
  show "N matches" before fly-to. Level-ish.
- Stable layout under interaction was a named Neo4j failure; Everygraph's fixed map is on
  the right side.
- Not for 0.1: subgraph queries are a non-goal (api-sketch § 8, no query language). If GQL
  arrives (#110), results should not be shown as a flat list only; a merged "fusion" view
  plus per-result summary is the tested pattern. Note in #110.

**Safe claims and do-not-claim.** Safe: "12 students answered query-result tasks faster
with VIGOR than with the Neo4j browser (Pienta et al. 2018)". Do not claim analysts were
tested or that the embedding was shown to help (it had no comparison condition).

**Citation leads.** VISAGE (Pienta et al. AVI 2016, query construction); Graphite (Chau et
al. 2008); g-Miner (Cao et al.); NetSimile; Russell et al. 1993 cost structure of
sensemaking.

**Decision proposed.** monitor (relevant when a query language enters the plan).

## pimentel-2019-jupyter

```yaml
title: A Large-Scale Study About Quality and Reproducibility of Jupyter Notebooks
authors: João Felipe Pimentel, Leonardo Murta, Vanessa Braganholo, Juliana Freire
year: 2019
venue: MSR 2019 (IEEE/ACM 16th International Conference on Mining Software Repositories)
doi: 10.1109/MSR.2019.00077
record: crossref:10.1109/msr.2019.00077
fulltext: https://leomurta.github.io/papers/pimentel2019a.pdf
local: /home/tux/graphlab/papers/r10-users/2019-pimentel-jupyter.pdf sha256:6df8ff3e890a49d220de5a78d8705bc13212e4fa481ea94181a736618c676f67
read: full
read_parts: [§I–VIII, Table I, Figs. 1–13]
retrieved: 2026-11-30
area: r10-users
cites: [rule-2018-notebooks]
cited_by: [samuel-2024-jupyter]
```

**Problem and contract.** Notebooks are sold as reproducible. The study measures, on all
notebooks on GitHub, the practices that affect reproducibility, and then tries to re-run the
Python ones and compare their outputs with the stored outputs. It is a mining study: no
participants, no notion of what the authors of the notebooks intended.

**How it works.** GitHub repositories created 2013-01-01 to 2018-04-16 with "Jupyter Notebook"
as a language: 265,143 repositories, 1,450,071 notebooks (§III-B). After removing invalid,
empty and duplicate notebooks (SHA1 of cell sources and output formats): 1,159,166 notebooks
from 264,023 repositories. Seven research questions (RQ1–7) on markdown, names, modules,
tests, stored outputs, execution order, and reproducibility. For RQ7 they took the Python
notebooks with an "unambiguous execution order" (no repeated execution counters, no running
cell; 863,878 notebooks), built a conda environment with the declared Python version, installed
`setup.py`, `requirements.txt` and `Pipfile` if present (else the whole Anaconda distribution),
ran the cells in execution-counter order with a 5-minute limit, and compared outputs.

**Results, with their conditions.**
- Of 863,878 attempted executions, 24.11% (208,323) finished without an error, and 4.03%
  produced the same results as stored (§I, §IV-G; 173,487 of the finished ones differed).
- Dependencies: only 13.72% (118,483) of the run set declared dependencies; installation failed
  for 75,059 of these. Failure rate per file type: `setup.py` 67.55%, `requirements.txt` 61.17%,
  `Pipfile` 65.20% (§IV-G). Causes of install failure: 35.04% need unavailable files, 24.77%
  malformed, 25.67% need a prior package, 8.73% need external tools, 4.77% other systems,
  1.02% wrong Python version.
- Exceptions during runs (Fig. 12, §IV-G): ImportError/ModuleNotFoundError 29.23% of
  executions; NameError 14.53% (hidden state, out-of-order cells, or their own top-down choice);
  FileNotFoundError/IOError 12.59% (absolute paths, data not in the repository). 9,982 hit the
  time limit; 570,476 raised an exception.
- A surprise: 45.18% of notebooks from repositories *with* declared dependencies failed on
  imports, against 31.24% without (they got the bloated Anaconda). Dependency files are
  incomplete.
- Execution (§IV-F): of unambiguous-order notebooks, 36.36% have cells out of order; 76.90%
  have at least one skip in the execution counter (66.08% excluding the first cell).
- Differences grow toward the end of a notebook (Fig. 13); among notebooks that did not
  reproduce, half differ in more than 53% of their cells.
- Narrative (§IV-A): 30.93% of notebooks have no markdown cell; markdown concentrates at the top.

**Limits.** The authors list: no isolation between runs (one install can change the system);
GitHub mining perils; 21.83% look like course exercises (keyword check); construct issues in
the "test" heuristic; repositories changed during the year-long collection (§VI). What I see:
"same results" compares stored outputs, and the paper does not discuss outputs that differ by
nature (random numbers without a seed, timestamps, memory addresses, progress bars, dict
order in Python < 3.7). So 4.03% is a floor that mixes true non-reproducibility with harmless
noise; the paper does not split them. Running in counter order rather than top-down is a
choice that can both cause and hide NameErrors. Data dependencies are measured only by the
exception they raise. The corpus is 2013–2018.

**Takeaways for Everygraph.**
1. *Environment and inputs, not the algorithm, are what fails.* The top three failure causes
   are missing modules, hidden state, missing files. Everygraph's `.eg` provenance record
   already names inputs with digest and engine version (`eg-container.md` § 6). What it cannot
   fix is the user's notebook around it. Cheapest help: a one-call "how this was made" text
   (`t.meta` or `g.provenance()` printing engine version, input digests, parameters, seed) that
   a user can paste into a paper or README. Cost: small; the data exists. Test: take a story-5
   notebook, run it on a clean machine with only `pip install everygraph==X`, check the
   result hashes match (`api-sketch.md` § 2.11 result hash). Where: an issue under M8 docs or
   m8-08 release ("a reproducible notebook" example).
2. *Absolute paths break sharing.* 12.59% FileNotFound. Provenance records keep "a path as
   given"; a re-run on another machine must not depend on it. The graph identity (BLAKE3 of
   sections) is the right key; the path is only a hint. Make sure `everygraph verify` or a
   re-run says "input not found at PATH; the file with digest D is needed", not a bare error.
   Where: `docs/ux-contract.md` error rules.
3. *Out-of-order execution and hidden state.* The session-only results of § 2.8 (views,
   `bfs`) are hidden state by design. They are keyed by content, so a re-run gets the same
   value, which is better than Python variables. No change; worth saying in docs.
4. *Determinism removes the "harmless noise" class.* Because Everygraph promises bit-equal
   results (§ 2.11), an Everygraph result in a notebook would never be among the "different
   results" for noise reasons. That is a claim we can test, not a claim we can cite this paper for.

**Safe claims and do-not-claim.** Safe: "in a 2019 study of 863,878 Python notebooks from
GitHub, 24% ran without error and 4% reproduced their stored outputs; missing dependencies were
the most common failure (Fig. 12)". Do not claim: that 96% of notebooks are wrong (outputs may
differ for harmless reasons); that the numbers hold for research notebooks (the corpus is all
of GitHub, much of it course work).

**Citation leads.** Collberg et al. 2015 (24.9% build rate, computer systems research);
ReproZip and its Jupyter plugin (Chirigati et al.); noWorkflow (Pimentel et al., provenance of
Python scripts); Kery et al. CHI 2018 (21 interviews, notebook cleaning); Wang et al. 2020
"Restoring execution environments of Jupyter notebooks" (forward).

**Decision proposed.** adopt (as evidence) — supports keeping input digests and engine version
in every result's provenance, and adding a printable "how this was made" summary; no new
mechanism needed.

## pirolli-2005-sensemaking

```yaml
title: The sensemaking process and leverage points for analyst technology as identified through cognitive task analysis
authors: Peter Pirolli, Stuart Card
year: 2005
venue: Proceedings of the International Conference on Intelligence Analysis, MITRE, McLean VA, May 2005 (6 pp.)
doi: none
record: none found — Crossref bibliographic search returned no match; Semantic Scholar and OpenAlex rate-limited on 2026-11-30 (see searches-tasks.md)
fulltext: http://web.archive.org/web/20110811113026/https://analysis.mitre.org/proceedings/Final_Papers_Files/206_Camera_Ready_Paper.pdf (Wayback copy of the conference's own open proceedings page)
local: /home/tux/graphlab/papers/r10-users/2005-pirolli-sensemaking.pdf sha256:8be15bbfcb88ecb582d3f57a30bd6031488ca530f8d6d8e5caeaf5bbe588c9ed
read: full
read_parts: [§1–3 (all six pages), Fig. 1–6 captions]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [brehmer-2013-typology, alspaugh-2019-futzing]
```

**Problem and contract.** A "broad brush" model of how intelligence analysts make sense of
large data, and where technology could help. Preliminary results.

**How it works.** Cognitive task analysis and think-aloud protocols with intelligence
analysts (§1). The paper gives no number of analysts, no tasks, no protocol details.
Examples of analysts' own schemas: people and organisations to predict a coup; link maps of
phones, persons and addresses; maps of drug cartels (§2.1).

**Results, with their conditions.** A notional model (Fig. 2): data flows from external
sources → "shoebox" → evidence file → schema → hypotheses → presentation. Two loops: a
foraging loop (search and filter, read and extract) and a sensemaking loop (schematize,
build case, tell story), driven both bottom-up and top-down (re-evaluate, search for
support, evidence, relations, information). Leverage points (§3): the
explore–enrich–exploit trade-off (focus+context helps); the cost of scanning and
recognising items (pre-attentive highlighting); the cost of shifting attention and of
follow-up searches; working-memory limits for evidence and hypotheses (external visual
memory helps); failure to generate alternative hypotheses; confirmation bias. Two caveats
stated: much daily work is extract-and-repackage, and expert schemas act at every step.

**Limits.** Six pages, preliminary, no participant count, no data shown; the model is
notional. Domain is text-based intelligence analysis. Brehmer and Munzner (§5) note that
observed behaviour does not follow such cycles strictly.

**Takeaways for Everygraph.**
- Foraging on a large graph is what the map does: overview, then narrowing (region →
  sub-region → nodes), then detail. The "explore–enrich–exploit" frame is a good way to
  explain the viewer in docs (m5-12): explore = map, enrich = select/filter/window,
  exploit = panel, table, Python.
- The sensemaking loop has almost no surface in 0.1: no shoebox (a saved node set), no
  evidence file (notes), no case (a named collection of paths and regions). Python holds
  node sets as tables, so a scripter builds the shoebox in code; a viewer user cannot.
  Cheapest version: "pin" selections into a named list kept in the URL state or the
  notebook, exportable as a table. Where: a new viewer issue after m5-06; cost medium;
  risk: pins in a shared map must obey `reveal`.
- Confirmation bias: the m5-12 "structure strength against a degree-preserving shuffle"
  is a disconfirmation aid — cite this as its rationale.

**Safe claims and do-not-claim.** Safe: the two-loop model and the leverage points, as a
frame. Do not cite it as an empirical result about how many analysts do what.

**Citation leads.** Russell et al. 1993, cost structure of sensemaking; Pirolli and Card
1999, information foraging; Patterson, Roth, Woods 2001; Klein's data/frame theory.

**Decision proposed.** adopt as a frame for docs; experiment later with pinned selections.

## plaisant-2004-challenge

```yaml
title: "The challenge of information visualization evaluation"
authors: Catherine Plaisant
year: 2004
venue: AVI 2004 (Proceedings of the working conference on Advanced Visual Interfaces), 109–116
doi: 10.1145/989863.989880
record: crossref:10.1145/989863.989880
fulltext: http://web.archive.org/web/20250507052831/http://www.cs.umd.edu/hcil/trs/2004-19/2004-19.pdf (the author's UMD HCIL tech report 2004-19, preprint headed "To appear in IEEE Proc. of AVI 2004"; the live URL now returns 404, so the Wayback copy was read)
local: /home/tux/graphlab/papers/r10-users/2004-plaisant-challenge.pdf sha256:d85517b9cdb2ed2867f65a9e17fec0bd80a74147ce5f0e025aa4c205a6e3c90f
read: full
read_parts: [§1–6, Figs. 1–8; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [lam-2012-scenarios, isenberg-2013-practice, shneiderman-2006-mils]
```

**Problem and contract.** A position paper. Lab usability tests and controlled experiments
show faster task times and fewer errors, but adopters need evidence of utility in real
settings. Infovis is hard to evaluate because use is long, exploratory, and discovery is
rare. No new study; one anecdotal field report (DataMap).

**How it works.** Reviews practice through a survey of about fifty infovis user studies
(Komlodi et al. 2004, [4]): four kinds of evaluation (controlled experiments on design
elements; usability evaluation of a tool; controlled comparisons of tools; case studies in
realistic settings, the least common) (§2). Lists challenges (§3), next steps (§4:
benchmark data and tasks, case studies and success stories, toolkits), and three
technology-transfer stories (§5: FilmFinder to Spotfire, treemaps, DataMap).

**Results, with their conditions.**
- Lab tasks are mostly "locate and identify"; compare, associate, rank, cluster, correlate
  are rarely tested ([4], §3.1). Report results per task, not pooled: "in all our
  visualization experiments, tools performed differently for different tasks" (§3.1).
- Short studies with novices measure learning of syntax, not meaning; longitudinal studies
  help but are harder (§3.2.1). Free exploration in a lab "is likely to fail with the
  subjects of typical studies using subject pools" (§3.2.2).
- **DataMap (§5, Example 3, pp. 6–7):** the designers' "numerous demonstrations and tests
  ... in the lab had made us confident that average users could understand and use it
  after a minute or two of demonstration". Census Bureau usability tests with untrained
  "off-the-street" novices showed many could not get started; problems with zooming,
  multi-selection, sliders, and reading the scattergram (dots as areas). Fixes: a simpler
  initial interface, a zoom that cannot go to empty areas, "sticky note" help. No counts
  are given.
- InfoVis 2003 contest: 8 entries; comparing systems was hard even with fixed data and
  about 40 tasks in 11 categories; entries described features, not results (§4.1).
- Universal usability: public tools need text alternatives (tables beside maps), colour-
  safe palettes, low-end devices (§3.4).
- Peet's treemap figure: 92% vs 12% "shopping online was easy" (Fig. 1 caption), a
  marketing survey with no n or method; not evidence.

**Limits.** Opinion and experience; no data of its own. The DataMap story has no numbers
and no method beyond "usability tests". The four kinds of study come from a second-hand
tech report. Preprint, not the published text.

**Takeaways for Everygraph.**
1. *The DataMap story is the failure mode of the agent-session gate.* Designers and their
   demos predicted that people would manage; untrained novices did not. An agent briefed
   by the designers, reading the accessibility tree, is closer to the designers than to an
   off-the-street analyst. Where: DECISIONS row "Usability, accessibility and hardware
   checks" (its italic reason already says sessions "do not certify absence"); m5-06.
   Cheapest falsifiable test: before the 0.1 freeze, 3 untrained people (any colleagues
   who have not seen the viewer) do the m5-06 tasks once, thinking aloud, 20 minutes each;
   compare their blocking problems with the agents' list. If people hit a blocking problem
   the agents did not report, the agent gate is shown to miss what matters. This needs the
   owner's hands; it is the smallest human check that can falsify the current design.
2. *Per-task reporting* (§3.1) is already in m5-06 ("≥ 4 of 5 on each task"); keep it, and
   never pool the three tasks into one rate.
3. *Tasks beyond locate.* m5-06's three tasks include "find what connects two regions"
   (associate) and "describe its community" (summarize), which is good; Plaisant's point
   is that such tasks are hard to score. Define the scoring rubric for "describe its
   community" in advance (what counts as correct), or the success rate is arbitrary.
4. Text alternatives beside the map (§3.4) supports m5-16; not in this cluster's scope.

**Safe claims and do-not-claim.**
- Safe: "Lab demonstrations can mislead designers about novices' first use (Plaisant 2004,
  DataMap)."
- Safe: "Infovis evaluations rarely test tasks beyond locate and identify (as reported in
  Plaisant 2004 from Komlodi et al.)."
- Do not cite the 92% / 12% treemap figure as evidence of anything.
- Do not cite DataMap as a measured result; it is an anecdote without counts.

**Citation leads.** Komlodi, Sears, Stanziola 2004, Information Visualization Evaluation
Review (UMBC tech report); Plaisant 2004 "Information visualization and the challenge of
universal access" (Exploring Geovisualization); North et al. DataMap usability revision
[38]; InfoVis 2003 contest and benchmark repository; Chen–Czerwinski 2000 IJHCS special
issue on empirical evaluation of infovis.

**Decision proposed.** experiment — run the 3-person untrained check once before the 0.1
freeze if the owner can; otherwise record in the DECISIONS row that the agent gate is
unvalidated against people, with DataMap as the reason.

## pool-2023-metatesting

```yaml
title: "Accessibility Metatesting: Comparing Nine Testing Tools"
authors: Jonathan Robert Pool
year: 2023
venue: W4A '23 (20th International Web for All Conference), 4 pages
doi: 10.1145/3587281.3587282
record: crossref:10.1145/3587281.3587282 ; arxiv:2304.07591
fulltext: https://arxiv.org/pdf/2304.07591 (author's minor revision of the W4A paper)
local: /home/tux/graphlab/papers/r10-users/2023-pool-metatesting.pdf sha256:c6c0c6cec856f0cca1c31c204ae00b3ab60baef82c399f458f3423c1a8c272af
read: full
read_parts: [§1-6, Tables 1-5, appendices A-C]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Does one automated accessibility tool make the others
redundant? Nine free or cheap tools that can be driven by an API or npm: alfa,
axe-core, Continuum, Equal Access, HTML CodeSniffer, Nu Html Checker, QualWeb,
Tenon, WAVE (Table 1). The author works at CVS Health.

**How it works.** 1,327 tool tests mapped by hand to 245 "issues" (§4). 121 public
pages (a judgmental sample from 140: own, vendor, supplier, competitor pages;
pages that need login removed) (§4). Every tool runs on every page. No human
ground truth: each tool's reports are trusted as correct, and when two tools
report the same issue on a page, the smaller set is assumed to be a subset of the
larger (§4, stated as "naive").

**Results, with their conditions.** Issue instances reported per tool range from
3,089 (Continuum) to 23,715 (QualWeb); axe-core reports 12,364 (Table 2). Adding a
second tool to any first raised the instance count by 13% to 767% (Table 3) and
added 15 to 51 issue types (Table 4). Every tool found at least 7 issue types no
other tool found (Table 5; 112 such issues in total; axe-core 12). Only axe-core
found invisible form-control labels; only WAVE found pages with no landmarks
(§5.3). 49 of 1,089 page-tool runs (4%) failed (§5.3). Even for one shared issue,
counts differ widely: links without accessible names, WAVE 240, Nu 2 (§5.4).

**Limits.** No ground truth: false positives and true misses of all nine tools are
unknown, so "more instances" is not "more real problems". One company's sample.
Four pages. One author. Tools change quickly (Tenon closed to new users after the
study, §3).

**Takeaways for Everygraph.**
- m5-11: axe-core is one tool among several that disagree on the same pages. A
  green axe run says "no axe rule fired", nothing more. A second engine (IBM Equal
  Access `accessibility-checker` or QualWeb, both npm) costs one CI step and finds
  other issue types. Cheapest test: run axe-core and Equal Access on
  `design/preview/style/viewer.html` and count issues found by only one. Cost: an
  hour. Neither will see the canvas.
- Wording: the CI gate is "axe-core rules X.Y pass", not "WCAG 2.2 AA passes".

**Safe claims and do-not-claim.** Safe: "automated accessibility tools overlap only
in part; each finds issues the others miss (Pool 2023, 121 pages, 9 tools)." Do
not claim any coverage percentage from it: there is no ground truth.

**Citation leads.** Burkard, Zimmermann, Schwarzer 2021 (Frontiers in Computer
Science, monitoring tools); Silva et al. 2019 mapping of problems found by tools,
experts and users (10.1145/3357155.3358479); Kumar et al. 2021 (ten WCAG tools).

**Decision proposed.** experiment: add a second automated engine beside axe-core in
the m5-11 CI step if the one-hour comparison shows issue types axe misses on the
viewer's HTML.

## pretorius-2014-mvntasks

```yaml
title: Tasks for multivariate network analysis
authors: A. Johannes Pretorius, Helen C. Purchase, John T. Stasko
year: 2014
venue: Multivariate Network Visualization (Dagstuhl seminar 13201), LNCS 8380, Springer, pp. 77–95
doi: 10.1007/978-3-319-06793-3_5
record: openalex:W2126572159
fulltext: https://eprints.whiterose.ac.uk/80919/1/chapter3-tasks-v7.0.pdf (accepted version, White Rose repository)
local: /home/tux/graphlab/papers/r10-users/2014-pretorius-tasks.pdf sha256:ab90c7871183eca94bd6e2e3a78ebb95242427704f255475eb870f7f0be9deef
read: full
read_parts: [§1–5, all task tables]
retrieved: 2026-11-30
area: r10-users
cites: [lee-2006-graphtasks, amar-2005-lowlevel, brehmer-2013-typology]
cited_by: []
```

**Problem and contract.** A book chapter that restates graph tasks for networks whose
nodes and links carry many attributes. Entities: nodes, links, paths, networks; derived
entities: clusters (structure) and groups (attributes) (§2). It is a literature synthesis;
the authors say they "have not evaluated the suitability of our framework" (§5).

**How it works.** General tasks from Valiati et al.: operational (visualise, configure),
analytical (identify, determine, relocate, compare), cognitive (infer) (§3.1). Network
tasks generalise Lee et al. to links and derived entities (§3.2): structure-based
(adjacency, accessibility incl. "distance less than n", common connection, connectivity:
shortest path, clusters, components, bridges/articulation points), attribute-based (nodes,
links incl. extreme link value), browsing (follow path, revisit), and "estimation" tasks
in place of Lee's "overview". Estimation splits into understanding (clusters, common
attributes of nodes, common attributes of links, domain of node and link attributes) and
comparison (trends between time slices; causation, which "requires external knowledge").

**Results, with their conditions.** None empirical. The key argument (§3.2): estimation
tasks give approximate answers "unless the entire network is systematically and
algorithmically analysed"; with external support (memory, algorithms) they become exact.

**Limits.** No users. Examples are toy social networks. Presentation and communication
are declared out of scope (§1). Interaction methods are folded into "configure".

**Takeaways for Everygraph.**
- The estimation argument is a direct case for our "exact numbers" promise: the tasks
  people do by eye on a hairball (how big, how many clusters, which nodes share an
  attribute) are the ones a map with exact counts and algorithmic communities turns from
  estimates into answers. Use it in the m5-12 docs page as the reason the map shows exact
  counts and labels its derived regions. Cost: a paragraph.
- Domain tasks ("identify all attributes and their values", nodes and links): CLI `info`
  and `g.columns` list columns; no surface lists the values or their distribution, and
  node columns exist only if a format supplies them (`docs/api-sketch.md` § 7, #183). A
  per-column summary in `info` (type, distinct count, range) would cover them; issue
  m6-09-api-gaps. Test: `everygraph info` on transfers.parquet answers "which columns and
  which values" without Python.
- Comparison over time (trends between slices): `window` makes each slice; nothing
  compares two slices (activity series #94 not in 0.1). Causation needs external data:
  story 6 joins are the route; nothing in the viewer carries it.
- Revisit is named as important for exploration; our viewer has URL state but no visit
  list. Low cost (browser history per state change) if m5-06 pushes states.

**Safe claims and do-not-claim.** Safe: "network tasks include estimation tasks that are
exact only with algorithmic support (Pretorius et al. 2014)". Do not cite it as evidence
of user behaviour.

**Citation leads.** Valiati et al. BELIV'06; Ahn, Plaisant, Shneiderman 2012/2014 temporal
network tasks; the same book's chapter on temporal multivariate networks.

**Decision proposed.** adopt (the estimation argument for docs; the domain-task gap to
m6-09).

## purchase-1997-aesthetic

```yaml
title: Which aesthetic has the greatest effect on human understanding?
authors: Helen C. Purchase
year: 1997
venue: Graph Drawing GD'97 (LNCS 1353), 248–261
doi: 10.1007/3-540-63938-1_67
record: openalex:W1521554751
fulltext: owner download, 2026-11-30
local: /home/tux/graphlab/papers/r10-users/1997-purchase-aesthetic.pdf sha256:c15fa9b38c03637511be33da644faf86abd49b71e731551be507708e0c7d80c7
read: full
read_parts: [§1–4, Figs. 1–3, result statistics (references skimmed)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [soni-2018-perception]
```

**Problem and contract.** Rank five layout aesthetics (edge crossings, bends, symmetry,
minimum angle, orthogonality) by their effect on how well people read a node-link drawing.

**How it works.** One graph of 16 nodes and 28 edges; ten drawings, a strong (+) and a
weak (−) version per aesthetic, the other four kept in a "neutral range" (Figs. 1–2). Three
relational tasks per drawing: shortest-path length, minimum node cut, minimum edge cut
between two highlighted nodes. 55 second-year computer-science students, online, within
subjects, random order and orientation, practice drawings first; time and errors.

**Results.** Crossings: significant for errors (F1,54 = 24.25) and time (F1,54 = 87.98);
c− took 139.8 s against 66.4 s for c+ (Fig. 3). Bends: errors yes, time only approaches
significance. Symmetry: time yes, errors no. Minimum angle and orthogonality: not
significant. Among the weak drawings, crossings differ from every other aesthetic in
errors (Tukey); no other pair differs.

**Limits.** One small graph and one drawing per level, so each comparison is also a
comparison of two particular pictures; "c−" still had a cross-less score of 0.88 (few
crossings); students; path and cut tasks only, not overview or group tasks.

**Takeaways for Everygraph.** Unchanged by the full read: little. Everygraph draws no full
edge set. Crossings matter where we draw edges: the selection's links, the local view and
the optional ribbons. There, fewer crossings is the one aesthetic with evidence; angle and
orthogonality rules would have none from this study. The layout-quality question belongs
to r4-maps.

**Safe claims and do-not-claim.** Safe: "on a 16-node graph and path/cut tasks, crossings
affected errors and time most; bends and symmetry less; angle and orthogonality not
significantly (Purchase 1997, n = 55)". Do not extend it to large graphs, overview tasks or
map-like views.

**Citation leads.** Purchase, Cohen, James 1996 (paper-based precursor); Purchase 2002
(metrics); Ware et al. 2002 (path tracing); Huang et al. (crossing angles).

**Decision proposed.** reject as a decision source (confirms existing guidance only).

## ragan-2016-provenance

```yaml
title: "Characterizing Provenance in Visualization and Data Analysis: An Organizational Framework of Provenance Types and Purposes"
authors: Eric D. Ragan, Alex Endert, Jibonananda Sanyal, Jian Chen
year: 2016
venue: IEEE TVCG 22(1):31–40 (VAST 2015)
doi: 10.1109/TVCG.2015.2467551
record: crossref:10.1109/tvcg.2015.2467551
fulltext: https://www.osti.gov/servlets/purl/1286885 (OSTI copy of the accepted manuscript)
local: /home/tux/graphlab/papers/r10-users/2016-ragan-provenance.pdf sha256:ff1cf64926a8b61d9a76e2081bb187a6a6256786b1458d262a49fb0fdd95faad
read: full
read_parts: [§1–6, references; Tables 1–2 are images and their cells are not in the text extraction]
retrieved: 2026-11-30
area: r10-users
cites: [callahan-2006-vistrails, shrinivasan-2008-aruvi]
cited_by: [xu-2020-provenancesurvey, gratzl-2016-clue]
```

**Problem and contract.** The word "provenance" means different things in different
visualization communities (workflow history, data lineage, view history, interaction logs,
insight). The paper gives a shared vocabulary: five *types* of provenance information and
six *purposes* for using it. It is a conceptual framework, not a system and not a user study.

**How it works.** Literature coding (§3). A first set of 25 papers was coded (selective
coding: terms, focus, purposes, domain), a preliminary category set was built, 25 more
papers were added, and axial coding was run over the 50, with category revisions after
each pass. A wider informal review was used for scope; "records of the process were not
recorded" (§3). No inter-rater agreement is reported.
- Types (§4.1): data (incl. workflow and execution environment), visualization (view
  states), interaction (actions, incl. undo/redo/bookmarks as "command history"),
  insight (findings), rationale (reasons). Data, visualization and interaction can be
  logged automatically; insight and rationale need user input or inference (§5.1).
- Purposes (§4.2): recall, replication, action recovery, collaborative communication,
  presentation, meta-analysis. Recall is "the most generic" and part of the others.
- Table 2 maps a sample of papers to types and purposes. Its shading was "subjectively
  derived from our notes" (§5.2).

**Results, with their conditions.** Evidence of value, per purpose, as the paper reports it.
The paper itself proves nothing; it points to studies (I did not read them; second-hand):
- Recall: Ragan, Goodall, Tung CHI 2015 [77] (level of detail of visual history vs
  process memory) and Lipford et al. VAST 2010 [58] (WireVis, recall of insights,
  interactions, rationale) (§5.3). These are the only purpose with more than one study named.
- Action recovery: Groth and Streefkerk 2006 [39] compared recovery techniques in a
  spatial inspection task (§5.3). Undo is also backed by general usability
  principle (Nielsen [68], §4.2.3), not by a provenance study.
- Collaborative communication: Sarvghad and Tory 2015 [83] compared tools to understand
  other analysts' histories (§5.3).
- Replication: argued (§4.2.2), no evaluation named.
- Presentation and meta-analysis: "few projects" focus on them (§5.2); Isenberg et al.
  found 2.9 % of evaluation papers in the VDAR category and none that assessed
  communication through visualization (§5.3).
- Interaction logs carry some reasoning: Dou et al. [26] recovered parts of an analyst's
  reasoning from logs; Fink et al. [33] found "save" and "save as" marked milestones for
  cyber-security analysts (§2.4). Glass Box [20]: capture of all low-level events worked,
  but analysis of the logs "remained an open challenge" (§2.4).
- The authors' own verdict: "a limited amount of work providing thorough and convincing
  evaluations of provenance tools" (§5.2).

**Limits.** Framework from 50 papers coded by the authors; no reliability measure; the
informal part is not documented (§3). Categories overlap by the authors' admission (§4.1,
§6). Table 2 is subjective and samples a subset. Evidence counts are not given per
purpose, so "strong support for recall, replication, action recovery" (§5.2) means many
*systems*, not many *evaluations*. Ten years old (2015 corpus). The anecdote that
annotations matter most for "unexpected occurrences" (§4.1.5) is the authors' experience,
not data.

**Takeaways for Everygraph.**
1. Name the purposes in the design. Everygraph's "reproduce" and "share" map to
   replication and collaborative communication/presentation; m5-06 URL state covers only
   the *visualization* type for *recall/communication*. Action recovery (back/undo) is not
   covered, and it is the cheapest purpose to serve. Where: a row in `design/DECISIONS.md`
   ("History and provenance in the viewer") that lists, per purpose, what 0.1 does and
   does not do. Cost: one page. Risk: none.
2. Minimal design (the framework supports layering, not a provenance graph): (a) push each
   committed navigation step (zoom into region, select, change colour mode; not every pan
   frame) to the browser history so Back/Forward walk the URL states of m5-06; (b) the
   `.eg` provenance record (`docs/spec/eg-container.md` § 6) already serves the *data* type
   for replication; (c) leave insight/rationale (notes) out of 0.1. Cost of (a): small,
   inside m5-06. Alternatives: an in-app undo stack (duplicates browser history); a CLUE-style
   provenance graph (see gratzl-2016-clue; much larger).
3. The framework says to state what is recorded, what can be inferred and what is not
   captured (§5.1). Apply to `docs/api-sketch.md` § 2.8: say plainly that view and BFS
   results and derived tables are not kept, and that a URL does not carry the graph identity.
4. Cheapest falsifiable test for (2a): 5–6 people, one drill-down task ("find region X,
   compare with its sibling, come back"), viewer with and without Back wired to view states;
   count disorientation events ("where was I") and time to return. Hypothesis fails if
   no difference is seen in the counts. Can run inside m5-06's usability check.

**Safe claims and do-not-claim.** Safe: "provenance in visualization serves at least six
distinct purposes (Ragan et al. 2016)"; "the authors found few thorough evaluations of
provenance tools". Do not claim: that this paper shows provenance features help users; that
replication or presentation support is empirically validated; any numbers from Table 2
(image only, subjective).

**Citation leads.** Ragan, Goodall, Tung CHI 2015 (recall vs level of detail); Lipford
et al. VAST 2010 (recall of reasoning); Sarvghad and Tory GI 2015 (history for
collaboration); Groth and Streefkerk TVCG 2006 (action recovery); Heer et al. TVCG 2008
graphical histories (log analysis of real Tableau use); Dou et al. CG&A 2009; Ragan and
Goodall BELIV 2014 (evaluation method for provenance recall/communication).

**Decision proposed.** adopt (as vocabulary for the DECISIONS row and for scoping), because
it is cheap and makes the gaps in "reproduce/share" explicit. It is not evidence for any feature.

## rahman-2025-annotations

```yaml
title: "A Survey on Annotations in Information Visualization: Empirical Studies, Applications and Challenges"
authors: Md Dilshadur Rahman, Bhavana Doppalapudi, Ghulam Jilani Quadri, Paul Rosen
year: 2025
venue: IEEE TVCG 31(12):10439–10456
doi: 10.1109/TVCG.2025.3600957
arxiv: 2410.05579 (v1, 8 October 2024; title "... Empirical Insights, Applications, and Challenges")
record: crossref:10.1109/tvcg.2025.3600957
fulltext: https://arxiv.org/abs/2410.05579v1
local: /home/tux/graphlab/papers/r10-users/2025-rahman-annotations.pdf sha256:5f88a9976555170cc05c1b351eb9c396bcac9352de533e8a6da9a64b82bee582
read: full
read_parts: [§I–VII of arXiv v1, Tables I–IV, Figs. 1–9, reference list checked for the cited empirical studies]
retrieved: 2026-11-30
area: r10-users
cites: [viegas-2007-manyeyes, heer-2008-histories, heer-2008-collaborative, shrinivasan-2008-aruvi, gratzl-2016-clue]
cited_by: []
```

**Version.** Only arXiv v1 exists (checked on the arXiv API, 2026-11-30). The TVCG version
has a different title ("Empirical Studies" for "Empirical Insights") and 18 journal pages
(Crossref). Whether its content matches v1 is unknown; every statement below is from v1.
The arXiv metadata DOI (10.1109/VIS60296.2025.00053) points to another paper (AnnoGram).

**Problem and contract.** A literature survey of annotations in information
visualization: definitions, design spaces, empirical findings, tools. Cartography (label
placement), SciVis, immersive analytics and non-visualization annotation are excluded
(§II). It is not a meta-analysis.

**How it works.** Keyword search (annotate, annotated charts, annotation, annotations in
visualizations) in ACM, IEEE, EG/CGF, Sage and vispubs.com by two co-authors; screening
by one co-author with PRISMA (Fig. 3). Fig. 3's counts are approximate ("~400" searched,
"~50" other, "~250" after duplicates, "~25" excluded at full text) and the text says
"approximately 450 unique papers"; these do not add up cleanly. Final corpus 191 (Table I:
TVCG/VIS 78, CHI 50, CGF/EuroVis 14, IVJ 9, Visual Informatics 8, others 32). No quality
appraisal of studies, no extraction of samples or effect sizes. The authors used ChatGPT
3.5 to edit the text (Acknowledgment).

**Results, with their conditions.**
- Definition used: supplementary text, shapes or colour changes added to draw attention
  to parts of the data; data marks, axes and legends excluded (§III-A).
- Targets (Table II, after Ren et al. ChartAccent): data item/set/series, coordinate space,
  chart elements, prior annotations. Hullman et al.'s anchors: single point, group or
  region, whole view (§III-B). "Data-aware" annotations attached to data, not to pixels,
  can be reused across views (Heer, §III-C).
- Text types: *additive* (outside context) vs *observational* (about the shown data).
- Empirical claims (§IV, Table III) are narrative with no numbers in the survey text.
  As the survey reports them: annotations improve comprehension, memorability and recall
  [38, 103, 104]; additive annotations improved comprehension, observational ones "may
  not" beyond unannotated charts [135, Chun 2020]; readers prefer heavily annotated
  charts [37 Stokes 2022, 105, 107]; in graph comics annotations "significantly improve
  comprehension of dynamic network changes" [81, Bach 2016]; annotations help
  asynchronous collaboration and common ground [16, 20, 7]; annotations can mislead [121–124].
  The figure "302 participants" for Stokes et al. appears only inside an embedded image
  of that paper's first page (Fig. 7), not in the survey's own text.
- Provenance (§V-E): annotations linked to history states (Groth and Streefkerk,
  InsideInsights, Heer's graphical histories); Fujiwara et al. [211] use user annotations
  as keyframes to summarize interactive *network* analysis provenance.
- Gaps (§VI-B): optimal placement and quantity unknown; how professionals annotate is
  under-studied; effects vary by literacy and task.

**Limits.** No effect sizes, no sample sizes, no risk-of-bias assessment; single screener;
approximate PRISMA counts; most cited evidence is about static, author-made charts for
readers (news, storytelling), not analysts annotating during exploration. Graph and map
cases are few, and cartographic labelling is excluded although Everygraph's viewer is a
map. Version uncertainty (above).

**Takeaways for Everygraph.**
1. *The evidence supports reader-facing text, not analyst note-taking.* The best-backed
   claim is that a chart with a clear title and well-placed text is understood and
   remembered better. Everygraph already has the reader-facing slots: the `.egmap`
   `description`, the caption strip, the region names. Fill them well before adding an
   annotation system.
2. *Minimal annotation form.* A list of `{region id, text}` pairs (at most a few, each one
   line), anchored to data (a region of the hierarchy), not to screen coordinates, so a
   note survives zoom and re-layout. This is an "observational or additive text note with
   a data-item/set target" in the survey's terms. Where: an issue after 0.1, beside
   m9-06's "project files remembering views and annotations"; storage as an optional
   `.egmap` metadata key. Cost: a metadata key, a pin and a card in the viewer, one field
   in the share dialog. Risk: free text is not covered by the summary map's k-threshold
   (`egmap.md` § 7); an author can name a person or a small group in a note. A summary
   export must show the notes to the author and warn, or drop them by default. Annotations
   can also mislead (§IV-E): show who wrote a note and that it is not computed.
3. *Additive over observational.* If only one kind is offered, the evidence as reported
   (Chun 2020, via the survey) favours notes that add context the map cannot show.
Cheapest falsifiable test: before building, read the two primary studies that carry the
claim (Stokes et al. 2022; Chun 2020) for samples and effects. Then a formative test with
5 people: a shared map with three region notes vs the same map with only its description;
ask "what is the main finding". If both versions give the same answer rate, notes wait.

**Safe claims and do-not-claim.** Safe: "A 2024–2025 survey of 191 visualization papers
groups annotation targets into data items, coordinate space, chart elements and prior
annotations (Table II)." Do not cite this survey for effect sizes, for "annotations
improve analysis", or for graph or map annotation: it reports no numbers and few such
cases. Cite primary studies instead.

**Citation leads.** Fujiwara, Crnovrsanin, Ma, "Concise provenance of interactive network
analysis" (Visual Informatics 2018) [211]; Calliope-Net (TVCG 2023) [154]; Bach et al.,
graph comics (CHI 2016) [81]; Stokes et al., "Striking a balance" (TVCG 2023) [37]; Chun
2020 [135]; Kauer et al., "Discursive patinas" (TVCG 2024) [141]; Mathisen et al.,
InsideInsights (CGF 2019) [176]; Rahman et al., taxonomy of annotations (TVCG 2024) [41].

**Decision proposed.** defer (region text notes, after 0.1, with the summary-map rule);
monitor the primary studies listed.

## rule-2018-notebooks

```yaml
title: "Exploration and Explanation in Computational Notebooks"
authors: Adam Rule, Aurélien Tabard, James D. Hollan
year: 2018
venue: CHI 2018 (Proceedings of the 2018 CHI Conference on Human Factors in Computing Systems)
doi: 10.1145/3173574.3173606
record: crossref:10.1145/3173574.3173606
fulltext: https://adamrule.com/files/papers/chi_2018.pdf (author copy, marked "Draft Version December 29, 2017")
local: /home/tux/graphlab/papers/r10-users/2018-rule-notebooks.pdf sha256:f1b5551538545befc92b7061796506a7ff87f786d66091ac775559dd6dbbcac7
read: full
read_parts: [Introduction, Related work, Study 1–3 (methods, results, discussion), Conclusion, Limitations, Tables 1–2, Figs. 1–2]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [pimentel-2019-jupyter, samuel-2024-jupyter]
```

**Problem and contract.** Do analysts use Jupyter notebooks to explain their analyses, or
only to explore? Three studies: a census of public notebooks, a content coding of
academic notebooks, and interviews. Not about graphs or visual tools. The copy read is
the authors' pre-camera-ready draft (dated 29 December 2017); page numbers may differ
from the published version.

**How it works.**
- Study 1: all public, non-forked Jupyter notebooks on GitHub in July 2017: 1,294,163
  found, 1,227,573 downloaded (about 95%). Automatic metrics of cells, text, code,
  execution order.
- Study 2: 858 repositories with a notebook and a README linking a DOI or arXiv paper;
  purposive sample of 52 repositories, 221 notebooks; two repositories of near-duplicate
  notebooks removed, leaving 50 repositories, 145 notebooks. Two researchers open-coded
  50 notebooks to Cohen's kappa above 0.6, then split the rest and coded alone.
- Study 3: 15 academic analysts (4 female, 11 male; 6 postdocs, 5 PhD students, 3 staff,
  1 undergraduate) from 8 UC San Diego labs; 12 semi-structured interviews (3 in pairs),
  30–45 min, each grounded on one recent notebook; affinity diagram.

**Results, with their conditions.**
- Study 1 (Fig. 2A, Table 1): 27.6% of notebooks had no text; 2.2% had no code. Median
  text 218 words (notebooks with text), median code 85 lines (notebooks with code).
  Headers in 60.2%, code comments in 62.1%. 43.9% of notebooks with output had a
  non-linear execution order (a lower bound, the authors say). 73.0% of repositories had
  a README. Text is most frequent at the start and least at the end (Fig. 2B).
- Study 2 (Table 2, all 145 notebooks): introductory text cell 55%, concluding text cell
  3%. Of notebooks with non-header text (77%): text describes steps 88%, reasoning 34%,
  results 38%. Of notebooks with comments (82%): comments explain reasoning 10%, results
  4%; 50% use comments to switch code on and off. Genres: 54 full analyses, 50 figure
  replications, 41 tutorials; differences between genres not significant (small sample).
  90 of 145 notebooks had less text than their repository's README. READMEs discussed
  reasoning in 7 and results in 10 of 52 repositories.
- Study 3 (qualitative, few counts): notebooks are "playgrounds" (7 participants),
  personal and messy; every analyst felt they had to be cleaned before sharing. Four
  reuse purposes: tracking provenance, code reuse, replication, presenting results; one
  notebook rarely serves two at once. Analysts shared results by email, documents and
  slides, with the notebook (often as PDF) attached "should the person be interested";
  "typically no one is really looking into the methodology ... they just trust me" (P1).
  "I wanted Jupyter to be the tool that tracked what I did, and I'm sad that it's not"
  (P6). One interviewee annotated more after a table-of-contents extension made headers
  useful for navigation (Conclusion).

**Limits.** Jupyter only; public notebooks may be archives, not shared work (authors).
Study 2 is purposive and coded mostly by one person per notebook after a modest kappa
threshold (0.6). Study 3 is 15 academics at one university; themes have few counts.
"Explanation" is measured by presence of text, not by whether a reader understood. 2017
data; notebook tooling has changed since.

**Takeaways for Everygraph.**
1. *People share findings through other media.* The share channel that matters first is
   the image and the sentence, not the working file. m5-06's PNG/SVG export "with caption
   and scale" is therefore the main share path. Minimal design: the caption carries a
   provenance line (map name, algorithm and its version, seed, date, Everygraph version),
   built from the `.eg` record (`docs/spec/eg-container.md` § 6), with no paths or
   mtimes. Cost: low. Risk: a crowded caption; keep it to one line and a small font.
2. *Explanation happens only when it pays the author now.* A notes feature that nobody
   fills is waste. Prefer structure that helps the author and also explains: the region
   name in the breadcrumb, the `description` field of `.egmap` (`egmap.md` § 2.2), a
   one-line note in the share dialog. Do not build a narrative editor.
3. *Non-linear execution is common (43.9%).* In Python, results on views are
   session-only and a re-run out of order is normal (`docs/api-sketch.md` § 2.8). The
   cache key (operation, parameters, graph identity) already prevents a stale result
   from being served; keep that guarantee and say it in the tutorial (m7-10).
4. *Provenance tracking is wanted but not done by hand (P6).* Automatic records, like
   `.eg` § 6, are the right shape; the gap is showing them. An "About this map" panel
   reading a sanitized subset is the cheap step (see lebo-2013-provo).
Cheapest falsifiable test: in the m5-06 session, ask 5 participants to "send a finding
to a colleague". Record which artefact they choose (URL, PNG, `.egmap`, text). If no one
picks `.egmap`, its sharing features stay minimal and effort goes to the caption.

**Safe claims and do-not-claim.** Safe: "In 1.23 million public notebooks, 27.6% had no
text (Fig. 2A); in 145 academic notebooks, only 34% of those with text explained
reasoning and 3% had a concluding text cell (Table 2)." Safe: "Interviewed academics
shared results through email, documents and slides more than through notebooks." Do not
claim this about graph tools, about professional analysts outside academia, or that
users "do not want" explanation features: the study did not test any feature.

**Citation leads.** Kery et al., "The story in the notebook" (CHI 2018; already in leads).
Guo's Burrito (provenance capture) [11]. Forward: notebook cleaning tools (e.g. code
gathering) and later studies of notebook sharing.

**Decision proposed.** adopt (caption provenance line in m5-06 exports; note field kept
to one line); reject a narrative or notebook-like editor in the viewer.

## sahu-2019-ubiquity

```yaml
title: "The ubiquity of large graphs and surprising challenges of graph processing: extended survey"
authors: Siddhartha Sahu, Amine Mhedhbi, Semih Salihoglu, Jimmy Lin, M. Tamer Özsu
year: 2019
venue: The VLDB Journal 29(2–3):595–618, 2020 (online 2019); extends PVLDB 11(4), 2017
doi: 10.1007/s00778-019-00548-x
record: openalex:W2755658662
fulltext: https://arxiv.org/pdf/1709.03188 (v3, 2019-09-04, the journal version)
local: /home/tux/graphlab/papers/r10-users/2019-sahu-ubiquity-vldbj.pdf sha256:267a9e3ba9a3a74e375eef31be207044e07f468b728857223f660d76486d4132 (the 2017 conference text is /home/tux/graphlab/papers/human-factors/2017-sahu-ubiquity-large-graphs.pdf)
read: full
read_parts: [§1–3.5, §4, §5.1–5.2, §7, Tables 1–17; §5.3–5.6 application cases skimmed; appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** What graphs people have, what they compute, which software they
use, and what hurts. Survey plus reviews of mailing lists, repositories and white papers,
plus 8 interviews.

**How it works.** Online survey, April 2017, 34 optional questions; 89 participants (36
researchers, 53 practitioners) recruited through mailing lists, private emails to 171
active users, Slack and Twitter of 22 products (Table 1) (§2.1). The list skews to graph
databases: they had the largest lists and most private-email and Slack channels (§2.1.2).
Over 6000 emails and issues reviewed, 299 useful (§2.3); 252 papers; 89 white papers (§4);
6 users and 2 developers interviewed (§5).

**Results, with their conditions.** All from self-selected respondents:
- Size (Table 6b): > 1 B edges 20 participants; graphs of every size are common. From
  emails: 42 users with 1–10 B edges, 17 with 10–100 B, 7 over 100 B (§3.1.2).
- Graph computations (Table 10, multiple choice from a list built from papers): connected
  components 55; neighbourhood queries 51; short/shortest paths 43; subgraph matching 33;
  ranking and centrality 32; aggregations such as triangle counts 30; reachability 27;
  partitioning 25; node similarity 18; frequent/densest subgraphs 11; MST 9; colouring 7;
  diameter 5. ML (Table 11): clustering 42; community detection 31.
- Non-query software (Table 14): graph visualization 55, far ahead of the rest.
- Challenges, top 3 of 10 (Table 16): scalability 45; visualization 39; query languages
  and APIs 39; faster algorithms 35; usability 25; benchmarks 22; graph cleaning 17.
- Hours per week (Table 17): analytics > 10 h for 23; testing 20; debugging 15; ETL 10;
  cleaning 6.
- Mailing-list requests (§3.4.2): skip paths through very high-degree vertices;
  versioning and historical queries; visualization customisation, hierarchical layouts,
  dynamic-graph animation, rendering graphs with millions of vertices.
- Interviews (§5.2): visualization used for exploration, debugging, query formulation and
  presenting to managers; no continuous streaming computation; RDBMS stays the system of
  record.

**Limits.** Convenience sample tilted to graph-database users; the choice list fixed the
answers (only 13 participants wrote extra computations); no statistics; 2017 data. The
challenge question asks for a top 3, so the counts are not severities.

**Takeaways for Everygraph.** Coverage of Table 10 by our 0.1 surfaces: components,
neighbourhood, shortest paths, centrality, triangles, reachability (`bfs`, `khop`),
clustering/communities — covered in Python and CLI. Not covered: subgraph matching (33;
non-goal, GQL subset later in m9-03), partitioning (25), node similarity beyond
`common_neighbors` (18), densest subgraphs, MST, colouring, diameter. The top five by count
are all covered; the largest uncovered one is a deliberate non-goal. The "skip paths over
high-degree vertices" request is exactly our "avoid hubs" (V10) — cite it as outside
evidence for that toggle. Visualization as the second challenge supports making the map
the product, but the survey does not say which kind of visualization. Versioning is a
non-goal in 0.1 (immutable graphs); the request is recurring, so keep the reserved room in
ADR 0028. Where: synthesis coverage table; docs page "what Everygraph computes and what
it leaves to others" (m8-02). Cost: writing.

**Safe claims and do-not-claim.** Safe: "in a 2017 survey of 89 graph-software users, 20
reported graphs over 1 B edges and visualization was the second most named challenge
(Sahu et al., Tables 6, 16)". Do not generalise counts to "most graph users"; do not
present Table 10 as frequency of use (it is "do you ever run this").

**Citation leads.** Coimbra, Francisco, Veiga 2021, "An analysis of the graph processing
landscape" (J. Big Data, arXiv 1911.11624); LDBC SNB and Graphalytics task lists.

**Decision proposed.** adopt as evidence for coverage and for "avoid hubs"; no new work.

## saket-2014-grouptasks

```yaml
title: Group-level graph visualization taxonomy
authors: Bahador Saket, Paolo Simonetto, Stephen Kobourov
year: 2014
venue: arXiv preprint (cs.HC), 2014
arxiv: 1403.7421
record: arxiv:1403.7421
fulltext: https://arxiv.org/pdf/1403.7421 (v1, the only version)
local: /home/tux/graphlab/papers/r10-users/2014-saket-grouplevel.pdf sha256:40d3d86843002c92c3a05663b13fa4d8abfc681bcfc813ecf19841e218b88a6c
read: full
read_parts: [§1–4, Table 1, Table 2, Fig. 1–3]
retrieved: 2026-11-30
area: r10-users
cites: [lee-2006-graphtasks, amar-2005-lowlevel, brehmer-2013-typology]
cited_by: [saket-2014-nodelinkgroup]
```

**Problem and contract.** Graph task taxonomies (Lee et al.) cover topology and
attributes but not groups or clusters. The paper lists tasks for clustered graphs, to
evaluate techniques such as BubbleSets, LineSets and GMap. Assumes non-overlapping groups
(§4).

**How it works.** 29 group-level tasks (§3), from "studying the user interaction" with
those three techniques and "interviewing experts in the field"; the paper gives no number
of experts, no protocol and no data. Four categories by the information needed (Table 1):
- Group only: neighbouring groups, their count, the group with most neighbours, groups
  reachable from a group, shortest path between groups, the group whose removal
  disconnects the map, number of groups, largest area, longest shared boundary.
- Group–node: the group that contains a node, node count of a group, largest group, are
  two nodes in the same group.
- Group–link: link count in a group, densest and sparsest group, group with the longest
  or heaviest link.
- Group–network: inter-group links whose removal disconnects the network, can two groups
  be cut by removing at most n links, group holding the highest-degree node, smallest
  number of groups crossed on a path from A to B.
§3.1: most group tasks are graph tasks on the "metagraph" (groups as nodes, meta-edges
from original links). Table 2 codes two tasks in Brehmer–Munzner terms.

**Results, with their conditions.** None. Pre-print, never published as a paper as far as
the record shows; the later TVCG study (saket-2014-nodelinkgroup) uses such tasks.

**Limits.** Unstated sample of experts; no validation; non-overlapping groups only; small
drawings in mind (area, boundary length are properties of the drawing, not the data).

**Takeaways for Everygraph.** This is the taxonomy closest to our map, whose regions are
groups and whose top level is a metagraph (the quotient). Coverage:
- Group–node (find a node's region; region size; same region?) — covered: search shows the
  path in the hierarchy; panel exact counts; `Hierarchy.table()`; Python membership via
  `communities`.
- Group–link (links inside a region, densest region) — partly: the panel gives counts;
  density per region is in m4-16 community summary stats, not yet a viewer sort.
- Group only (neighbour regions, the strongest) — covered for the selected region (links
  drawn for the selection, ranked with weights, V5/V8). Shortest path between regions,
  regions crossed by a node path, region whose removal disconnects — no surface.
- Group–network (region holding the top-degree node) — covered by colour by degree or
  `top` plus search.
The cheap additions, if any, are metagraph queries on the stored quotient: "regions
crossed by this path" (count shown beside a drawn path) and "region neighbours ranked"
already exist. Where: m5-06 task list and the agent usability tasks (m5-06 acceptance uses
"find what connects two regions", which is a group-network task). Test: add two group
tasks from Table 1 to the m5-06 agent sessions. Area and boundary tasks do not apply:
our area encodes count, and borders mean nothing (Cells, V2; m5-12).

**Safe claims and do-not-claim.** Safe: "group-level tasks such as … (Saket et al. 2014,
pre-print)". Do not claim the list came from a described expert study.

**Citation leads.** Jianu et al. 2014 "How to display group information on node-link
diagrams" (card jianu-2014-groups exists); Saket et al. 2014 TVCG (card exists); Gansner
et al. GMap.

**Decision proposed.** adopt as the task list for region-level checks in m5-06; monitor
for an empirical version.

## saket-2014-nodelinkgroup

```yaml
title: Node, node-link, and node-link-group diagrams: an evaluation
authors: Bahador Saket, Paolo Simonetto, Stephen Kobourov, Katy Börner
year: 2014
venue: IEEE TVCG 20(12), 2231–2240 (InfoVis 2014)
doi: 10.1109/TVCG.2014.2346422
record: openalex:W2592653114
fulltext: https://arxiv.org/pdf/1404.1911 (arXiv v1, pre-publication)
local: /home/tux/graphlab/papers/r10-users/2014-saket-nodelinkgroup.pdf sha256:a7845c2e40261abfe035a9ee940ee492f56203ed8b574bb36f4f18b134e88d17
read: full
read_parts: [§1–6, Table 1, Figs. 5–7]
retrieved: 2026-11-30
area: r10-users
cites: [jianu-2014-groups]
cited_by: [saket-2015-recall, borner-2018-metaphors]
```

**Problem and contract.** Does adding links (NL) and then filled group regions (NLG, GMap) to a
point layout (N) help or hurt node, network and group tasks?

**How it works.** 36 science/engineering students, 12 per technique (between subjects). Three
real datasets (recipe ingredients, world trade, colours), 50/100/200 nodes, link densities
1×/2×/4× nodes; MDS positions and modularity clusters (GraphViz); GMap regions; NL and N made by
removing regions and links, so node positions are identical. 9 tasks (3 node, 3 network,
3 group), 81 trials per person, multiple choice, zoom/pan allowed. 2×3 ANOVAs, Tukey post hoc.

**Results, with their conditions.**
- Node tasks: no difference between techniques (Fig. 5a).
- Network tasks: NL 79.5 % and NLG 83.3 % vs N 12.2 % accuracy; NLG and NL faster than N
  (24.3 s, 23.8 s vs 32.5 s) (Fig. 5).
- Group tasks: NLG 94.8 % accuracy, faster (10.8 s vs 13.4 s NL) (Fig. 5). The advantage comes
  mainly from T9, "find the groups neighbouring group X" — a task whose answer is defined by the
  shared borders that only NLG draws (§5).
- Network-task accuracy fell with density: NL 86.4 % → 75.5 % at 4× links (Fig. 6).

**Limits.** 12 people per condition; ANOVA degrees of freedom (2, 99) suggest per-cell means
were treated as independent observations — not explained. Time analyses exclude wrong trials
(26 % for N). T9 favours NLG by construction. Graphs ≤ 200 nodes; static images; students.
The authors note it contradicts jianu-2014-groups and attribute this to fragmented GMap regions
and labels there.

**Takeaways for Everygraph.**
- *Regions cost nothing on node and link tasks here, and help group-membership tasks.* Weak
  support for drawing region outlines at all; it says nothing about Bubbles vs Cells.
- *Adjacency of regions is salient enough to be a task.* People can list a region's neighbours
  from a map (T9). Whether they read neighbours as related was not asked — see
  fabrikant-2006-regions for the one test.
- *Do not cite the overall "8 % more accurate" figure* as a benefit of maps: it is driven by a
  task the map defines.

**Safe claims and do-not-claim.** Safe: "on small graphs, filled group regions did not hurt node
or link tasks and helped group tasks". Do not claim: "maps are more accurate than node-link
diagrams" in general.

**Citation leads.** Saket et al. 2014 group-level task taxonomy (arXiv 1403.7421, already in
papers/r10-users as 2014-saket-grouplevel.pdf — another cluster's); GMap (Gansner, Hu, Kobourov
2010); Kelp, LineSets, BubbleSets comparisons.

**Decision proposed.** monitor (supports outlines; no change).

## saket-2015-recall

```yaml
title: Map-based visualizations increase recall accuracy of data
authors: Bahador Saket, Carlos Scheidegger, Stephen G. Kobourov, Katy Börner
year: 2015
venue: Computer Graphics Forum 34(3), 441–450 (EuroVis 2015)
doi: 10.1111/cgf.12656
record: crossref:10.1111/cgf.12656
fulltext: https://www2.cs.arizona.edu/~kobourov/recall.pdf (author's page)
local: /home/tux/graphlab/papers/r10-users/2015-saket-recall.pdf sha256:7899315d3b8001b4e3d5593f9349bf1e4ac87775aab7adf19600f3082468ef73
read: full
read_parts: [§1–7, Tables 1–3, Figs. 2–4]
retrieved: 2026-11-30
area: r10-users
cites: [saket-2014-nodelinkgroup, jianu-2014-groups]
cited_by: [borner-2018-metaphors]
```

**Note on the id given in the brief.** 10.1111/cgf.12631 resolves to a different paper
("Rationale visualization for safety and security"). Crossref gives 10.1111/cgf.12656.

**Problem and contract.** Do people remember relational data better after working with a
map-based drawing (GMap regions, NLG) than with the same node-link drawing (NL), minutes and
days later?

**How it works.** 40 participants, 20 per technique, gender- and background-balanced, between
subjects. Two datasets (books: 50 nodes, 75 links, 3 clusters; LastFM: 200 nodes, 500 links,
6 clusters), MDS + modularity clustering, contiguous GMap regions; NL = same drawing without
regions. Phase 1 free viewing; phase 2 six tasks; phase 3 recall without the drawing, either
after ~2 min of visual illusions (immediate) or 4 days later (long-term), 10 per cell; T1–T6
repeated plus T7 overall shape, T8 colours, T9 cluster neighbours. Bonferroni-corrected Welch
t-tests; logistic regression for the interaction; power analysis for ~15 % effects.

**Results, with their conditions.**
- Recall accuracy higher with NLG: sample mean difference 13.6 %, p = 0.001; Fig. 3 gives the
  95 % CI as [4.7, 22.5] (the text prints [9.1, 25.9], which is the Condition interval — an
  error in the paper) (§6, Fig. 3).
- Long-term recall worse than immediate by 17.5 % (p = 6.9 × 10⁻⁵) with no interaction with
  technique (p = 0.411): maps did not slow forgetting (§5–6).
- The gap is largest on T7–T9 (shape, colours, neighbours); on T1–T6 alone it falls to "just
  under 10 %", still significant (§6, Fig. 4). In T7–T9 each group was shown answer options in
  its own style, so these tasks partly test recognition of the drawing style.
- Phase 2 (with the drawing): NLG 7 % more accurate, p = 0.056, not significant (§4.3).
- Participants spent about 20 s (~25 %) longer exploring NLG; comments: "This is beautiful"
  (§7).

**Limits.** 10 people per cell; four fixed images; one group-colour palette; students aged
21–30. The authors state the datasets may confound the result.

**Takeaways for Everygraph.**
- *A map look may help memory, modestly, with labels and colours present.* Combine with
  jianu-2014-groups (labels explain the memory effect) and borner-2018-metaphors (no recall
  difference): the "maps are memorable" claim is fragile. Do not use it to justify Bubbles or
  Cells.
- *Engagement and beauty.* People linger on and like map-like drawings. Together with the trust
  literature (mayr-2019-trust: aesthetics is one route to trust without checking) this predicts
  that an attractive map is trusted more than it deserves. This is the reason for m5-12, not an
  argument against a good-looking map.

**Safe claims and do-not-claim.** Safe: "in one study of 40 people, recall of small graphs was
about 14 points more accurate after a map-like drawing than after the same node-link drawing".
Do not claim: maps help analysis accuracy (phase 2 n.s.) or slow forgetting (no interaction).

**Citation leads.** Saket et al. EuroVis 2016 short paper on enjoyment (www2.cs.arizona.edu/
~kobourov/enjoy.pdf); Ghani & Elmqvist 2011 (spatial features aid navigation memory); Tory et
al. 2009 (density plots hinder recall).

**Decision proposed.** monitor.

## sampath-2021-cli

```yaml
title: Accessibility of Command Line Interfaces
authors: Harini Sampath, Alice Merrick, Andrew Macvean
year: 2021
venue: CHI '21 (Proceedings of the 2021 CHI Conference on Human Factors in Computing Systems), Article 489, 10 pages
doi: 10.1145/3411764.3445544
record: crossref:10.1145/3411764.3445544
fulltext: https://storage.googleapis.com/gweb-research2023-media/pubtools/6065.pdf (Google Research publication page)
local: /home/tux/graphlab/papers/r10-users/2021-sampath-cli.pdf sha256:b23a360d4b9ba483c55d1b886c8ce3f587151d1bd5e5946981b692e54925c71d
read: full
read_parts: [Abstract, §1-8, Tables 1-5, Figs. 1-7 (captions), references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** CLIs are often called the accessible alternative to IDEs
because they are text and keyboard. Are they accessible to developers who use
screen readers? First systematic study (§2.2). Authors are at Google; Study 2 used
Google's `gcloud` CLI.

**How it works.** Study 1: semi-structured interviews (about 90 min) with 6
developers who use screen readers and CLIs; 5 with a visual impairment, 1 sighted
who uses screen readers at work; screen readers JAWS, NVDA, VoiceOver, ChromeVox,
Orca; 2 use braille (Table 1, §3.1). Study 2: 6 legally blind developers, two
weeks, four `gcloud` tasks (install, create a VM, OCR an image with an ML service,
deploy a container), all on Windows with JAWS; one dropped out, so 5 report (§3.2,
Table 2). Diary entries with self-timed durations, three NASA-TLX-style 7-point
scales (success, effort, frustration), exit interview. Grounded-theory coding of
both studies, themes reported together (§3.3).

**Results, with their conditions.**
- Time: Task 2 took 129 (SD 111) minutes against 21 (13.4) anticipated, t(4) =
  2.34, p = 0.039; Task 4 132 (98.6) against 33 (24.9), t(4) = -2.68, p = 0.02;
  Task 3 107 (113.9) against 32 (26.1), p = 0.06 (§4.1). With n = 5 these p values
  match one-sided tests; the paper does not say which. Success ratings were mostly
  high while effort and frustration were high too (Tables 3-5, §4.1.1).
- Unstructured text (§5.2): no headings or semantics to jump by; scrolling the
  terminal buffer with a screen reader is unreliable; man pages are read linearly
  or replaced by web docs; tables are just aligned text, so users memorize the
  column order (the `top` example); long output is copied to Notepad. Users do not
  grep because they do not know the output's shape before they see it: "most CLI
  commands do not document their output contract" (§5.2.5).
- Status and progress (§5.3): silent success left users unsure; one created a
  resource twice. Progress bars and spinners are read as their characters ("little
  dots submit, little blah, blah ...").
- ASCII art and table decorations are "beyond annoying" (§5.4).
- Error messages (Study 2 only, §5.5): a regex in an error message was spoken as
  noise; one unclear error turned a 30-minute task into six hours.
- Seven recommendations (§6): (1) HTML version of all documentation; (2) a way to
  export long output to an accessible format; (3) document the output structure of
  each command; (4) a way to turn tables into another format (HTML, CSV; users
  asked for "flattened tables"); (5) every command gives status and progress;
  (6) indicators that screen readers read well (no ASCII art, no non-ASCII
  characters); (7) error messages understandable when read aloud.

**Limits.** 11 people, one CLI for Study 2, one OS and one screen reader in Study 2.
Self-timed task durations include unrelated delays (Task 1 dropped for that
reason). Recommendations are derived from themes, not tested. Blind users only: no
low-vision terminal users (large fonts, high contrast), no braille-only users
studied separately. Authors note themes that appeared in one study only may be
CLI-specific (§7).

**Takeaways for Everygraph** (against `docs/ux-contract.md` § 2.2-2.3).
- Already covered: R5 and R6 for progress (S-10: piped form under `TERM=dumb` and
  `--progress=plain`, no redrawn bars); R3 through the machine-readable form and
  `--json` (§ 3.6, § 4.6); part of R4 (tab-separated tables when piped); R1 if the
  docs site (m8-02) carries every command's reference in HTML.
- Gap 1, symbols: on a UTF-8 terminal the Unicode rendering stays under
  `TERM=dumb` and `--progress=plain` (the table in § 2.2: `TERM=dumb` removes
  colour only; ASCII is chosen by encoding). So `✓ ✗ · — → … ×` reach the screen
  reader. R6 asks for no non-ASCII characters in status. Proposal for the contract:
  `--progress=plain` and `TERM=dumb` also select the ASCII symbol set of § 2.3 for
  the whole stream (`ok`, `error:`, `warning:`, `|`, `->`). Cost: a few lines and
  a test per stream. Alternative: a separate `--ascii` switch, which a screen-reader
  user must discover.
- Gap 2, tables on a terminal: S-10 keeps tables aligned on a terminal. R4 asks for
  a way to get them in a flat form there too. `--json` and piping to a file exist;
  the docs should name them as the accessible route ("pipe to `cat`, or add
  `--json`"). A `--format tsv` on a terminal would be the direct answer.
- Gap 3, errors read aloud (R7): the error block's "why" and "Ways forward" lines
  must not contain regexes or raw byte ranges; the § 6.5 tone rules can say so.
- Cheapest falsifiable test: run three commands under Orca (or `espeak` on the
  captured stream) with `TERM=dumb --progress=plain` and count non-word tokens
  spoken. An agent can do the count from the captured bytes; a screen-reader user
  is needed for the claim.

**Safe claims and do-not-claim.** Safe: "the plain progress form follows Sampath et
al.'s recommendations 5-6." Do not claim the CLI is "screen-reader accessible": no
screen-reader user has used it, and the study is of 11 people on one CLI.

**Citation leads.** Heron 2015, "A case study into the accessibility of
text-parser based interaction", EICS 2015 (DOI not looked up); Albusays et al. ASSETS 2017 (blind developers' code navigation); Mealin
and Murphy-Hill VL/HCC 2012; Seirdy, "Best practices for inclusive CLIs" (2022,
practitioner); forward: CHI 2025 DIY workplace accessibility (10.1145/3706598.3713302).

**Decision proposed.** adopt: amend `docs/ux-contract.md` § 2.2 so that plain mode
is also ASCII, and name the flat-table routes in the docs (m8-01, m8-02).

## samuel-2024-jupyter

```yaml
title: Computational reproducibility of Jupyter notebooks from biomedical publications
authors: Sheeba Samuel, Daniel Mietchen
year: 2024
venue: GigaScience 13 (2024), giad113
doi: 10.1093/gigascience/giad113
record: crossref:10.1093/gigascience/giad113
fulltext: https://www.db-thueringen.de/servlets/MCRFileNodeServlet/dbt_derivate_00064153/giad113.pdf (CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2024-samuel-jupyter.pdf sha256:b069adc73e4ba5ae48bf08f5814fbab759afb4b013b623d87d287fd934d4b92d
read: full
read_parts: [Background, Methods, Results, Discussion (limitations, implications), Conclusions, Tables 2–5, Figs. 2, 19–21, 27–28]
retrieved: 2026-11-30
area: r10-users
cites: [pimentel-2019-jupyter, rule-2018-notebooks]
cited_by: []
```

**Problem and contract.** Pimentel 2019 measured all of GitHub. This study measures notebooks
that are cited by peer-reviewed biomedical papers (PubMed Central), and repeats its own pipeline
two years apart (2021 run, 2023 rerun). It targets "methods reproducibility": same code, same
data source, results equal to those stored in the notebook.

**How it works.** PMC search "(ipynb OR jupyter OR ipython) AND github" on 2023-03-27 (first run
2021-02-24). Extract GitHub links from full text, clone the default branch, collect notebooks.
Python notebooks with dependency files (`requirements.txt`, `setup.py`, `Pipfile`) get a conda
environment with the declared Python version; others get Anaconda. Cells run once, top to
bottom; outputs compared with nbdime. Only the first error is counted. No Docker images used
even where present.

**Results, with their conditions** (2023 rerun; Fig. 2, Results).
- 3,467 publications, 2,660 repositories with notebooks, 27,271 notebooks; 22,578 Python;
  15,817 with declared dependencies were attempted; for 10,388 every dependency installed.
- 1,203 ran without error (7.61% of 15,817); 879 gave identical results (5.56%), 324 differed
  (2.05%). The 2021 run: 396 ran (9.50%), 245 identical (5.88%).
- Exceptions: 9,100 of 10,388 (87.6%). ModuleNotFoundError plus ImportError: 6,588 (41.65%);
  FileNotFoundError/IOError: 1,249 (7.9%); NameError: 390 (2.47%) (Results, Fig. 19, Table 5).
- 122 repositories cited in papers no longer existed; the 49 missing in 2021 were still missing.
- Table 2: among notebooks that ran, 344 of 879 identical ones had `setup.py` and 353 had
  `requirements.txt`; among the 324 that differed, 0 and 1. The identical group also had a
  higher markdown/code ratio (0.73 vs 0.49).
- The authors name the causes of "ran but differed": unpinned versions, random functions,
  dynamic data, cells run more than once or in another order originally (Results, after Fig. 28).

**Limits.** Authors: Python only, GitHub only, default branch only, PMC only; first error only;
no manual fixes; no Docker; unpinned dependencies get the newest version; no inferential
reproducibility. What I see: the percentages use different denominators (of 15,817 attempted,
of 10,388 installed) and are easy to misquote; Table 2 is descriptive with no test; the
dependency-file effect is confounded with "authors who care" (markdown ratio, recency). The
rerun took 43 days with cluster outages and some notebooks were excluded for hanging, which is
itself a reproducibility hazard of the method.

**Takeaways for Everygraph.**
1. *Peer review does not catch it.* Even in reviewed papers, about 5.6% of attempted notebooks
   reproduce. Everygraph's users in research will cite maps and tables. The cheapest thing that
   helps is to make the version and input identity travel with every output: the `.eg` result
   provenance already has it; the shared `.egmap` metadata (`egmap.md` § 2.2) does not (only
   name, description, attribution). Proposal: add `engine` (version) and `graph` (the graph
   identity hash of `eg-container.md` § 6) to the `.egmap` metadata for `reveal="full"`, and
   `engine` alone for `"summary"` (the identity hash of the graph is a fingerprint and needs a
   privacy decision; a BLAKE3 hash does not reveal content but lets someone holding the same
   file confirm it). Cost: two JSON keys. Test: a reader shown a shared map can state which
   Everygraph version and which input made it. Where: `docs/spec/egmap.md` § 2.2, decision row
   next to "What a shared map reveals".
2. *Code rot of dependencies dominates.* Most failures are imports. Everygraph pins its own
   kernels by version (`version` in the cache key); a minor release that changes a kernel
   result must change `version`, or old notebooks silently change. This is already in § 2.10–2.11;
   a CI test that re-runs a stored notebook from the previous release would hold it.
3. *Missing repositories.* 122 cited repositories vanished. A shared `.egmap` + `viewer.html`
   is self-contained (one static file plus viewer), which is the right shape: nothing to
   install to view. Keep `viewer.html` free of CDN dependencies (m5-09), or a shared map rots
   like these notebooks.

**Safe claims and do-not-claim.** Safe: "Of 15,817 Python notebooks from biomedical papers that
declared dependencies, 1,203 ran without error and 879 reproduced their stored results (Samuel
and Mietchen 2024, Fig. 2)". Do not claim it measures all notebooks of those papers (22,578
Python notebooks; those without dependency files were not run in the rerun as described in the
abstract), or that dependency files cause reproducibility (Table 2 is correlational).

**Citation leads.** Samuel and Mietchen 2022 preprint (arXiv 2209.04308, the 2021 run);
ReproduceMeGit (Samuel and König-Ries 2021); Goodman et al. 2016 "What does research
reproducibility mean?"; eLife Executable Research Articles; nbdime.

**Decision proposed.** experiment — add `engine` and (for full maps) the graph identity to the
`.egmap` metadata, and test with a "which version made this map" reader task.

## saraiya-2005-insight

```yaml
title: "An Insight-Based Methodology for Evaluating Bioinformatics Visualizations"
authors: Purvi Saraiya, Chris North, Karen Duca
year: 2005
venue: IEEE Transactions on Visualization and Computer Graphics 11(4), 443–456
doi: 10.1109/TVCG.2005.53
record: crossref:10.1109/tvcg.2005.53
fulltext: https://cs.brown.edu/courses/cs237/2024/files/insight_bio.pdf (copy hosted on a Brown University course page, not an author or repository copy; preprint layout, 13 pages)
local: /home/tux/graphlab/papers/r10-users/2005-saraiya-insight.pdf sha256:9b139f20989c7a0dfc9598cea05a4774564492755d43031f698626e69f7c3281
read: full
read_parts: [abstract, §1–8, Tables 1–7, Figs. 6–9 (values decoded from the chart labels with pdftotext -layout)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [wall-2019-value]
```

**Problem and contract.** Benchmark tasks do not measure what exploratory tools are for.
The paper defines an "insight" as one observation about the data, recognized in a
think-aloud session, and scores tools by the insights users produce in open-ended use.

**How it works.** Pilot (§3): 5 participants, GeneSpring and Spotfire, to define the
insight coding. Main study (§4): 3 × 5 between-subjects design (3 microarray datasets × 5
tools: Clusterview, TimeSearcher, HCE, Spotfire, GeneSpring). 30 volunteers from the
university community, 6 per tool, 2 per dataset per tool; all with at least a bachelor's
in biology; 10 domain experts, 11 novices, 9 software developers (Table 5). Each got a
15-minute tool tutorial, listed their own questions, then explored until they felt no
more insight would come; think-aloud, videotaped, could ask about features. Every 10–15
minutes they estimated "insight gained so far" (0–100%). Coding per insight (§3.1): the
fact, time, domain value 1–5 scored by one biology expert, hypothesis or not, breadth vs
depth, directed vs unexpected, correctness (scored by a biologist and a vis expert
together), category (overview, patterns, groups, details).

**Results, with their conditions.**
- Insight count per tool (Fig. 6): Clusterview 18, TimeSearcher 21, HCE 14, Spotfire 25,
  GeneSpring 20. Total domain value: 48, 51, 34, 66, 40. Average total time (min): 28, 38,
  35, 44, 53. Average time to first insight (min): Clusterview 4.6, TimeSearcher 7,
  Spotfire 8, HCE and GeneSpring about twice as long (14 and 16 as read from the chart).
- Significance claims (§5.2): Clusterview faster to first insight (p < 0.01); Spotfire
  more total value than GeneSpring (p < 0.05). Test type, correction for multiple
  comparisons and effect sizes are not given.
- Incorrect insights: only HCE, 2 (Table 6). Hypotheses: 7 in total over 30 users
  (Table 6). Most insights were "breadth"; the breadth/depth code was not useful (§5.2).
- Background did not change insight count or value; novices believed they learned more,
  developers less (§5.9).
- 2 of 6 GeneSpring users gave up after about 45 minutes of learning (§5.8). Usability
  problems of a feature-rich tool reduced insight (§6).
- The authors list the method's costs (§7): labour-intensive coding, a domain expert to
  score value, motivated participants, short sessions (under 2 hours) with unfamiliar
  data.

**Limits.** Two participants per cell; many pairwise p-values on cells of 2–6 people, no
correction. Domain value scored by a single coder; no inter-rater reliability reported for
any code. Participants analysed data that was not theirs (§6 "User Motivation"). Tools
differ in many features at once, so no feature-level cause can be drawn. Insight counts
depend on how the coder splits utterances into "distinct facts" — the same problem as
problem merging in `hertzum-2001-evaluatoreffect`.

**Takeaways for Everygraph.**
- The viewer's purpose (story 5: explore a map of communities, see what connects regions)
  is exploratory; m5-06's three fixed tasks measure only findability. An insight-based
  session — the person explores a dataset they know and thinks aloud, insights coded with
  correctness — is the closer match for "does the map help understanding". Where: the
  post-0.1 study with people named in DECISIONS row "Usability, accessibility and
  hardware checks". Cost: an hour per participant plus coding; needs people who know the
  dataset. Alternative: Wall's ICE-T ratings (`wall-2019-value`), cheaper, by vis experts.
- One cheap element can go into agent sessions now: an open "describe what you see in this
  map" task scored for **correct vs incorrect** statements against the known ground truth
  of the dataset. Incorrect insights (HCE's 2, Table 6) are the costly failure for an
  honest map (m5-12). Test: count wrong statements per session on a dataset with known
  communities; the count is falsifiable and does not depend on the agent's latency.
- If insights are counted, use two coders and report agreement; this paper did not.

**Safe claims and do-not-claim.** Safe: "insight-based evaluation scores open-ended
exploration by coded observations; in one 30-person study the tool ranking changed with
the dataset (§5.3–5.4)". Do not claim the method gives reliable tool rankings: cells of 2,
one coder, uncorrected tests.

**Citation leads.** Saraiya, North, Lam, Duca 2006 "An insight-based longitudinal study of
visual analytics" (TVCG 12(6)); North, Saraiya, Duca 2011 "A comparison of benchmark task
and insight evaluation methods" (Information Visualization 10(3)); North 2006 "Toward
measuring visualization insight" (CG&A); Battle & Ottley 2023 "What exactly is an
insight?" (arXiv 2307.06551).

**Decision proposed.** experiment (an open "describe the map" task with correctness
scoring in agent sessions now; insight-based sessions in the post-0.1 study with people).

## sarthi-2024-raptor

```yaml
title: "RAPTOR: Recursive Abstractive Processing for Tree-Organized Retrieval"
authors: Parth Sarthi, Salman Abdullah, Aditi Tuli, Shubh Khanna, Anna Goldie, Christopher D. Manning
year: 2024
venue: ICLR 2024
arxiv: 2401.18059
record: arxiv:2401.18059
fulltext: https://arxiv.org/abs/2401.18059
local: /home/tux/graphlab/papers/human-factors/2024-sarthi-raptor.pdf sha256:01319e2e6e6ecfd504ee1bbda41d023f9e060bd3505ab3c161baa1d6d696cf75
read: partial
read_parts: [abstract, §1, §3 (method, querying, Fig. 2–3), §4 results (Tables 1–8); appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [edge-2024-graphrag, zhou-2025-graphrag]
```

**Problem and contract.** Retrieve from long documents at several levels of abstraction.
A tree of LLM summaries over clustered text chunks.

**How it works.** Embed 100-token chunks (SBERT), soft-cluster them (UMAP + GMM, BIC for
the number of clusters), summarize each cluster with gpt-3.5-turbo, repeat (§3). Two
query modes: top-down *tree traversal* (top-k per layer) and *collapsed tree* (search all
nodes of all layers at once, fill a token budget).

**Results, with their conditions.** Collapsed tree beat tree traversal at every setting
tried, on 20 QASPER stories (Fig. 3, §3): top-down traversal fixes the ratio of summary
to detail regardless of the question. Gains over DPR are small: QASPER F1 +1.8 to +4.5
points (Table 3); QuALITY +2.0 accuracy (Table 4). About 4% of summaries had minor
hallucinations (§3). The layer ablation (Table 8) is one story.

**Limits.** Text only; small gains; one-story ablation; LLM-made summaries.

**Takeaways for Everygraph.** For m9-02's "drill": the only measured top-down vs flat
comparison found lost for top-down (Fig. 3). Give the agent both a drill and a flat
search across all levels of the region tree, and test which one answers the 30
questions with fewer calls. Cheap; one more tool.

**Safe claims and do-not-claim.** Safe: "RAPTOR found flat search over all tree levels
better than top-down traversal (Fig. 3)". Do not cite it for graph structure: it
clusters text embeddings.

**Citation leads.** Wu et al. 2021 recursive book summarization; Zhou 2025 Table 5
(RAPTOR strong under a common setting).

**Decision proposed.** experiment (drill vs flat search in m9-02's evaluation).

## sauro-2005-completionrates

```yaml
title: "Estimating Completion Rates from Small Samples Using Binomial Confidence Intervals: Comparisons and Recommendations"
authors: Jeff Sauro, James R. Lewis
year: 2005
venue: Proceedings of the Human Factors and Ergonomics Society 49th Annual Meeting (pp. 2100–2104)
doi: 10.1177/154193120504902407
record: crossref:10.1177/154193120504902407
fulltext: https://measuringu.com/papers/sauro-lewisHFES.pdf (first author's site; published layout)
local: /home/tux/graphlab/papers/r10-users/2005-sauro-completionrates.pdf sha256:beb7df24efb5ec081421a9840007b05174c7abf49e09541a15c4e644fd27fa38
read: full
read_parts: [abstract, Introduction, Figs. 1–3 (formulas), Tables 1–3, Method, Results, Discussion, "When all users pass or fail", Conclusion, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Which binomial confidence interval should a practitioner put
on a task completion rate from 5–15 users? Compared: Wald, Clopper–Pearson ("exact"),
Wilson score, adjusted Wald (Agresti–Coull: add z²/2 successes and z²/2 failures, about
two and two at 95%). The criterion is coverage: how often a nominal 95% interval holds the
true rate.

**How it works.** Monte Carlo in Minitab. The "populations" are nine real tasks from five
usability evaluations of commercial accounting software (desktop and web), each with at
least 49 participants and observed completion rates from 20.4% to 97.8% (Method, p. 2101;
Table 2 header). From each, 10,000 random samples of 5, 10 and 15 users; count how many
intervals contain the large-sample rate (p. 2102).

**Results, with their conditions.**
- 4 of 5 (80%), 95% intervals (Table 1, p. 2101): Exact 28.4–99.5; Score 37.6–96.4;
  adjusted Wald 36.5–98.3; Wald 44.9–100.
- Mean coverage over 27 cells (9 tasks × 3 sample sizes), nominal 95 (Table 3, p. 2103):
  Exact 99.39 (SD 0.64); Score 97.56 (2.17); adjusted Wald 96.69 (2.68); Wald 72.06
  (26.43).
- Wald at n = 5 and true rate 97.8% covered 10.06%; at 85.7%, 53.75% (Table 2, p. 2102).
- Exact coverage was above 99% in most cells, 100% for rates above 90% at n = 15
  (Table 2).
- Adjusted Wald and Score dropped to 89.94% at n = 5 and true rate 97.8% (Table 2;
  Discussion, p. 2103).
- **Recommendation:** adjusted Wald for 95% intervals on small-sample completion rates
  (abstract; Discussion, p. 2103). **But** "HF practitioners should use the Exact method
  when they need to be sure they are calculating a 95% or greater interval – erring on the
  conservative side" (Discussion, p. 2103). For 100% or 0% observed, they suggest the
  midpoint of the adjusted Wald interval as a point estimate (15/15 → 94.01%, p. 2103).

**Recomputed for Everygraph's figures** (script
`/home/tux/graphlab/scratch/r10-users/stats/binom_ci_evalmethods.py`, exact beta
quantiles by bisection; no scipy on this host; agrees with Table 1 for Exact and Score):

| x/n | Clopper–Pearson 95% (two-sided) | one-sided 95% exact lower bound | adjusted Wald 95% | Wilson 95% |
|---|---|---|---|---|
| 4/5 | 0.284–0.995 | 0.343 | 0.360–0.980 | 0.376–0.964 |
| 3/3 | 0.292–1.000 | 0.368 | 0.383–1.000 | 0.439–1.000 |
| 18/20 | 0.683–0.988 | 0.717 | 0.687–0.984 | 0.699–0.972 |
| 20/20 | 0.832–1.000 | 0.861 | 0.810–1.000 | 0.839–1.000 |

My adjusted Wald for 4/5 (0.360–0.980, exact z = 1.96) differs slightly from the paper's
36.5–98.3 (Table 1); the paper's rounding rule is not stated.

The same script gives the chance that a pass rule passes when the true rate is p:
"≥ 4 of 5" passes with probability 0.53 at p = 0.7, 0.74 at p = 0.8, 0.92 at p = 0.9;
"3 of 3" passes with 0.34 at p = 0.7 and 0.73 at p = 0.9; "≥ 18 of 20" with 0.035 at
p = 0.7 and 0.68 at p = 0.9.

**Limits.** Five evaluations, one domain (accounting software), nine tasks; the
"population" is a sample of ≥ 49, so the truth is itself estimated. Sampling from a finite
set of ≥ 49 is close to, but not, i.i.d. draws. Only 95% intervals; only n = 5, 10, 15.
Coverage averaged over nine chosen rates hides the dips near 0 and 1. A five-page
conference paper; the statistics come from Agresti and Coull (1998), which it confirms on
usability data. The authors are practitioners with a commercial calculator (not a
conflict that changes the numbers).

**Takeaways for Everygraph.**
- The plan's arithmetic is right: 4/5 → 0.28, 3/3 → 0.29, 18/20 → 0.68 are the lower ends
  of two-sided 95% Clopper–Pearson intervals (Table 1 agrees for 4/5). Where: m5-06,
  m7-10, `design/DECISIONS.md` row "Usability, accessibility and hardware checks".
- The wording "exact 95% lower bound" is ambiguous: 0.28 is the lower end of a two-sided
  95% interval (a 97.5% one-sided bound). A one-sided 95% lower bound is 0.34. Say
  "lower end of the two-sided 95% Clopper–Pearson interval". Cost: one phrase.
- Keeping Clopper–Pearson for a *published claim* is defensible: the authors themselves
  advise Exact when one must be sure of at least 95% (p. 2103). For *planning and internal
  reporting*, adjusted Wald is their recommendation and gives a tighter, better-calibrated
  interval. Do not switch the published rule; add adjusted Wald beside it only if a reader
  needs an expected-coverage figure.
- The real weakness of "≥ 4 of 5 sessions succeed" is not the interval but the decision
  rule: it passes about half the time when the true success rate is 0.7, and fails 8% of
  the time at 0.9 (my computation above). As a gate it hardly separates a mediocre task
  from a good one. For agent sessions the binomial model is also wrong: five sessions of
  one model with persona prompts are not independent draws from a population of people,
  so no interval about people follows from them (the plan already says so; keep it).
  Better: treat each failure as a problem report to fix (formative), and drop the "4 of 5"
  threshold or label it a smoke test.
- "n ≥ 20 per task" for a published rate: Sauro–Lewis give no sample-size rule. At n = 20
  an all-success result still allows 0.83 (exact) and 18/20 allows 0.68. State the target
  instead ("lower end ≥ 0.8 needs about 20/20 or 28/30"), or report the interval at
  whatever n is reached. Cheapest test: rerun the script for the planned n and print the
  interval before recruiting.

**Safe claims and do-not-claim.** Safe: "for 4 of 5, the 95% Clopper–Pearson interval is
0.28–0.99 (Sauro and Lewis 2005, Table 1)"; "adjusted Wald has mean coverage near
nominal on usability data; exact is conservative (Table 3)". Do not claim the paper
recommends the exact interval in general; it recommends adjusted Wald and keeps exact for
when a guaranteed level is needed. Do not apply any of these intervals to agent sessions
as if they estimated a human success rate.

**Citation leads.** Agresti & Coull 1998 "Approximate is better than 'exact'"
(The American Statistician 52); Lewis & Sauro 2006 "When 100% really isn't 100%" (JUS
1(3)); Sauro & Lewis, *Quantifying the User Experience* (book); Lewis 1996 binomial
intervals for usability.

**Decision proposed.** adopt (keep exact intervals for published rates, fix the wording
of the bound, and stop presenting "≥ 4 of 5" agent sessions as a pass criterion with an
interval).

## sechayk-2026-oncursor

```yaml
title: Improving Low-Vision Chart Accessibility via On-Cursor Visual Context
authors: Yotam Sechayk, Hennes Rave, Max Rädler, Mark Colley, Zhongyi Zhou, Ariel Shamir, Takeo Igarashi
year: 2026
venue: CHI '26, 21 pages
doi: 10.1145/3772318.3791165
record: crossref:10.1145/3772318.3791165 ; arxiv:2603.02498
fulltext: https://arxiv.org/pdf/2603.02498 (CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2026-oncursor-lowvision.pdf sha256:e7f8cec67d8f523b0412c5adf936ae18b441303562f2a77e5ada004697772478
read: partial
read_parts: [Abstract, §1, §2, §3.4 (formative findings), §5.1, §5.4-5.5 (results text), §6.1-6.3; §4 design and appendices skimmed; Table 4 not read]
retrieved: 2026-11-30
area: r10-users
cites: [elavsky-2022-chartability, kim-2021-designspace, wu-2021-idd, wang-2024-lowvision, szpiro-2016-lowvision, zong-2022-screenreader]
cited_by: []
```

**Problem and contract.** Magnification gives detail and loses context. Can context
(axes, legend, grid lines, overview) be brought to the pointer for low-vision
individuals (LVI) without replacing their assistive tools? Found by this cluster's
search; the only controlled comparison found of focus+context and
overview+detail for low-vision chart reading.

**How it works.** Formative study with 5 LVI on 12 chart types (Mini-VLAT) (§3).
Two pointer-based methods (§4): Dynamic Context, a compact layout of axes values,
legend and a crosshair around the pointer (focus+context); Mini-map, a small
overview with the current view marked (overview+detail). Both work alongside the
user's own magnifier and colour filters. Comparative study (§5): 22 LVI (23-66
years; 4 not legally blind), within subjects, counterbalanced, baseline vs
Mini-map vs Dynamic Context, about 90 minutes, $30. During the study 14 used a
screen magnifier, 10 browser zoom, 3 pinch zoom, 5 full-screen colour filters, 3
high-contrast themes (§5.1). Measures: Mini-VLAT score and time, pointer traces,
NASA-TLX-style items, SUS, sense-of-access items; LME and ART ANOVA with Tukey.

**Results, with their conditions.**
- Formative: LVI read title, axes or legend, then data; inconsistent legend
  positions wasted effort; spread-out context forced repeated panning; users
  wanted context near the data (§3.4.3).
- Accuracy and time did not differ between conditions: scores 7.39 baseline, 6.52
  Mini-map, 6.23 Dynamic Context (of 12); times 253 s, 292 s, 288 s (§5.5.1).
- SUS: Dynamic Context 76.36, Mini-map 61.82, baseline 52.39; F(2, 32) = 9.264,
  p < .001, ηp² = 0.367; Dynamic Context > baseline (§5.5.4). Effort and physical
  demand were lower with Dynamic Context (p = 0.027, p = 0.030 post hoc).
- Mini-map was "too small and inaccessible" for many; an overview for LVI must be
  abstracted, not a shrunken copy (§6.1.2).
- Integration broke with colour tools: high-contrast themes overrode the
  prototype's colours; inversion turned the dimming white; magnifiers that keep the
  pointer inside the magnified area clipped the context near edges (§5.5.2).
- Dynamic Context raised visual load, worst for double vision and 400%+
  magnification (§6.1.2).

**Limits.** Learning effect across similar chart variants (§6.3); 22 people with very
different workflows; subjective gains without performance gains; F(2, 32)
degrees of freedom suggest fewer than 22 in the model (not explained in the text
read). Charts, not maps; manual chart extraction.

**Takeaways for Everygraph.**
- Supports wang-2024-lowvision's proposal for m5-06: put the focused region's
  name, level and count next to the focus, not only in the caption strip. Measure
  with people before claiming benefit: here, preference rose and accuracy did not.
- Do not count on a minimap for low-vision users; if the viewer gets an overview
  inset, make it abstract (few regions, no text) and large enough to adjust.
- Any overlay drawn on the map must survive inversion and forced colours: add these
  modes to the Playwright screenshot set (m5-11).

**Safe claims and do-not-claim.** Safe: "context near the pointer raised usability
ratings for 22 low-vision users, without changing accuracy (Sechayk et al. 2026)."
Do not claim it improves comprehension.

**Citation leads.** Prakash et al. 2024/2025 (low-vision bar charts; GraphLite);
Alcaraz-Martinez et al.; Billah et al. (magnifier web navigation); VeasyGuide
(arXiv 2507.21837); Wobbrock et al. ability-based design.

**Decision proposed.** experiment (after 0.1, with low-vision participants); for 0.1
only the cheap parts: context next to the focus, overlays tested under forced
colours and inversion.

## seshadri-2026-lostinsimulation

```yaml
title: "Lost in Simulation: LLM-Simulated Users are Unreliable Proxies for Human Users in Agentic Evaluations"
authors: Preethi Seshadri, Samuel Cahyawijaya, Ayomide Odumakinde, Sameer Singh, Seraphina Goldfarb-Tarrant
year: 2026
venue: arXiv preprint (cs.HC)
arxiv: 2601.17087
record: datacite:10.48550/arXiv.2601.17087
fulltext: https://arxiv.org/pdf/2601.17087 (v2)
local: /home/tux/graphlab/papers/r10-users/2026-lostinsimulation.pdf sha256:0ebbda276abddbfc195e27e09dd9fb2397cd788984bc9c14ba91f08f10dd9761
read: partial
read_parts: [abstract, §1, §3 study design, results summary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

A study with participants in the United States, India, Kenya and Nigeria (Prolific and
snowball sampling), each doing 4 of 18 τ-bench retail tasks with a GPT-4o agent, compared
with LLM-simulated users on the same tasks. Agent success varied by up to 9 percentage
points with the choice of simulator LLM; simulation underestimated success on hard tasks
and overestimated it on moderate ones; calibration was worst for AAVE and Indian English
speakers; simulated users asked more questions and were more polite, and surfaced
different failure patterns (abstract, §3).

**Takeaway for Everygraph.** Results of agent sessions depend on which model plays the
user; m5-06 and m8-08 should record the model and version with every session and, where
cheap, run two different models and report both. With `zhou-2026-sim2real`: agent outcomes
are miscalibrated in both directions, so they cannot estimate a rate.

**Safe claims and do-not-claim.** Safe: "simulated-user results vary with the simulator
model and are miscalibrated against people (Seshadri et al. 2026)". Do not cite the
dialect findings for Everygraph's users; they concern conversational English.

**Citation leads.** τ-bench; zhou-2026-sim2real.

**Decision proposed.** adopt (record the model; two models where cheap).

## sharif-2021-screenreader

```yaml
title: Understanding Screen-Reader Users' Experiences with Online Data Visualizations
authors: Ather Sharif, Sanjana Shivani Chintalapati, Jacob O. Wobbrock, Katharina Reinecke
year: 2021
venue: ASSETS '21 (23rd International ACM SIGACCESS Conference on Computers and Accessibility), pp. 1-16
doi: 10.1145/3441852.3471202
record: openalex:W3205973265 (bibliographic data confirmed via crossref:10.1145/3441852.3471202)
fulltext: https://faculty.washington.edu/wobbrock/pubs/assets-21.01.pdf
local: /home/tux/graphlab/papers/r10-users/2021-sharif-screenreader.pdf sha256:a552083be43a2e02d5b0e78e96f644e7bbce0a03098ec839ceb431c16db81247
read: full
read_parts: [Abstract, §1-9, Tables 1-7, Figs. 1-4 (captions; plots are images), Appendix A-B, references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [sharif-2022-voxlens, zong-2022-screenreader]
```

**Problem and contract.** How much worse do screen-reader users do with ordinary online
charts than sighted users? Two studies. Study 1: contextual interviews on real web charts.
Study 2: an unsupervised online experiment that measures accuracy and time. The authors
state that the experiment evaluates the charts (the technology), not the users (§1, §6).
Scope: 2-D single-panel bar, line and scatter charts made with ChartJS, D3 and Google
Charts. No networks, trees, maps or hierarchies.

**How it works.**
- Study 1 (§3): 9 screen-reader users (Table 1; JAWS 6, NVDA 2, Fusion 1; mean age 50.2),
  over Zoom, think-aloud on 3 real web pages each (27 pages sampled from 50; pages screened
  as accessible, charts not). Thematic analysis, 29 codes, IRR 83 % percentage agreement
  (§3.4).
- Study 2 (§5): 36 screen-reader users (SRU) and 36 non-screen-reader users (non-SRU), age
  44.1 vs 43.4, t(70)=0.23, p=.823 (§5.1). Sample size from a power analysis for a large
  effect. Recruited by word of mouth, social media and disability mailing lists.
- Stimuli (§5.2.1): 27 Kaggle data sets; cardinality ranges set from 150 charts of Borkin
  et al. (Table 2: 5 to 170 points; low = min to 25th percentile, high = 75th percentile to
  max). Built "following the WCAG 2.0 Guidelines in combination with the official
  accessibility recommendations from the visualization libraries". This paper does not say
  what that meant per library. The follow-up (sharif-2022-voxlens §4.2), which reuses "the
  same visualization libraries, visualization data set, question categories, and
  complexity levels", states it: ChartJS canvas got `role="img"` and `aria-label` = the
  chart title; Google Charts and D3 got no extra scaffolding. Google Charts adds a visually
  hidden data table by default; D3 and ChartJS add nothing (§2.3).
- Tasks (§5.2.2): multiple choice with 4 options (correct, two wrong, "Unable to extract
  information"). Categories: order statistics (min or max), symmetry comparison (two
  points), and one chart-specific question (value retrieval for bar, trend for line,
  correlation for scatter).
- Design (§5.4): SRU between subjects; library, data complexity and question difficulty
  within subjects; 3 charts x 3 questions = 9 trials per person, 648 trials.
- Measures (§5.4): accuracy (AEI) is binary; a wrong answer and "unable to extract" both
  count as inaccurate. Interaction time (IT) for SRU = total time of focus on the root
  chart element; for non-SRU = total time of focus on the web page with the chart. The two
  groups' times are not measured the same way.
- Analysis (§5.4, §6.2): AEI with mixed logistic regression, AEI = SRU x VL + SRU x CMP +
  SRU x DF + Age + Subject (random intercept). IT log-transformed (Anderson-Darling showed
  log-normal), linear mixed model ANOVA, same terms.

**Results, with their conditions.**
- **Where "61 %" comes from.** §6.1 and Table 4 (overall row): SRU 109 accurate of 324
  (34 %), non-SRU 283 of 324 (87 %); "a percentage difference of 61.48 %". It is a relative
  drop: (87.3 - 33.6) / 87.3. Not 61 percentage points (the gap is 53 points). Test:
  Table 3, SRU main effect chi2(1, N=72)=67.22, p<.001, Cramer's V=0.18.
- **Where "211 %" comes from.** §6.2: mean IT 84.6 s (SD 75.2) for SRU vs 27.2 s (SD 16.8)
  for non-SRU; "210.96 % higher", i.e. about 3.1 times as long. Test: Table 5, SRU main
  effect F(1,69)=115.33, p<.001, partial eta2=0.63. The abstract and §1 round it to 211 %;
  §7 says "210 % as long".
- Both figures are averages over all three libraries, all complexities and all
  difficulties. The library effect is large: SRU x VL on AEI chi2(2)=50.35, p<.001,
  V=0.15 (Table 3); on IT F(2,564)=31.58, p<.001, eta2=0.10 (Table 5).
- **Per library (Table 4).** SRU accuracy: ChartJS 12/108 (11 %), D3 18/108 (17 %),
  Google Charts 79/108 (73 %). Non-SRU: 87 %, 89 %, 86 %. So with the data table (Google
  Charts) the accuracy gap is 73 % vs 86 %, a relative drop of about 15 %, not 61 %.
  ChartJS and D3 are below a one-in-three guess; the share of "unable to extract" answers
  is not reported.
- Time per library is only in Fig. 3 (no table). §7: SRU spent "almost two minutes" per
  Google Charts chart, 1.5 and 1.9 times D3 (1.3 min) and ChartJS (1 min). The table buys
  accuracy at the cost of time.
- Complexity and difficulty had no significant effect on AEI (Table 3: CMP chi2=1.94,
  p=.380; DF chi2=0.35, p=.838). On IT: DF F(2,564)=24.07, p<.001; CMP F(2,564)=6.00,
  p=.003; Age F(1,69)=7.03, p=.010 (Table 5); over-50s about 12.18 % slower (§6.2,
  Table 6).
- Study 1 (§4): 33 % of the pages' charts were not detected at all (§4.1.1); detected
  ones were announced as "blank", "graphic", "frame", "object" (§4.1.2). Users want an
  overview first (trend, extrema, axes), then drill down to points and comparisons
  (§4.2). They asked for tables, text (alt text, summaries), trend in non-visual form
  (sonification, summary, braille) and several modes to choose from (§4.3). Walking a
  table point by point is "tedious" and loads working memory (§4.1.2, §7).

**Is the plan's paraphrase fair?** The plan (m5-16 "Why", sota-human-factors § 2) says
"alt text plus a data table fails" and cites 211 % / 61 %. That is not what was measured.
- No condition had a descriptive alt text. The only alt text was the chart title on
  ChartJS (per sharif-2022-voxlens §4.2). D3 had nothing added.
- No condition combined alt text with a table. The table came only with Google Charts.
- The 61 % and 211 % pool mostly inaccessible charts (two of three libraries) with one
  table condition. With the table, SRU accuracy was 73 % vs 86 % (Table 4).
- The paraphrase seems to come from the authors' own follow-up: sharif-2022-voxlens §1
  says "Even when the data visualization includes basic accessibility functions (e.g.,
  alternative text or a data table)" users spend 211 % more time and are 61 % less
  accurate. Zong et al. then repeat it. The original paper (§1, §6.1, §7) attributes the
  gap to "the inaccessibility of online data visualizations".
- A fair reading: "on common web charts as shipped (mostly no text alternative, one
  library with a hidden data table), screen-reader users answered 34 % vs 87 % correctly
  and took about three times as long; a data table raised accuracy to 73 % (vs 86 %) but
  took the most time."

**Limits.**
- Authors (§8): three libraries, 2-D data only.
- Time is measured differently for the two groups (chart focus vs page focus, §5.4); the
  ratio mixes the effect of access with the effect of the measure.
- Unsupervised online study; no control of screen reader, verbosity or speech rate.
  Non-SRU were not checked for being sighted beyond self-report.
- Charts were small (5-170 points, Table 2). Tasks were simple lookups on one series.
- AEI pools "wrong" and "unable"; the split is not given.
- Cramer's V = 0.18 for a 34 % vs 87 % split looks small; the effect size is computed on
  the model, not on the raw split. Many tests, no correction stated.
- Discussion §7 says 87.3 % for non-SRU "averaged across three libraries"; Table 4 gives
  87 %, 89 %, 86 %. Minor inconsistencies in rounding (210 % vs 211 %, 61 % vs 62 % in the
  follow-up).

**Takeaways for Everygraph.**
- Fix the citation in `plan/issues/m5-16-nonvisual-navigation.md` and
  `docs/research/sota-human-factors.md` § 2. Cost: two sentences. Use the fair reading
  above, or say "a hidden data table alone raised accuracy to 73 % (sighted 86 %) but was
  the slowest" (Table 4, §7). The case for a navigable tree still stands on Study 1's
  "overview first, then drill down" (§4.2) and the table being slow (§7). It does not
  stand on "alt text plus table fails".
- "Children as a table" (m5-16 scope) is supported: the table was the only condition with
  usable accuracy, and users ask for it (§4.3.1). Its cost is time and memory load; with
  up to 64 rows per region (D16), the size is near the top of this study's range (Table 2:
  max 42 bar, 168-170 line and scatter). Put the table behind the tree, not instead of it.
- The task battery is reusable for the formative agent-driven session (m5-16, m5-06):
  order statistic ("largest child region"), symmetry comparison ("is A bigger than B"),
  value retrieval ("how many nodes in A"), plus "unable to answer" as an option, scored
  as binary accuracy and time. Cheapest falsifiable test: run these three questions on 5
  lj regions through the Playwright accessibility tree and count answerable ones.
- Overview first: the description template should start with kind, count and the top
  item, before positions and links. This matches §4.2.

**Safe claims and do-not-claim.**
- Safe: "On 2-D web charts, 36 screen-reader users answered 34 % of questions correctly
  vs 87 % for 36 sighted users, and took about three times as long (Sharif et al. 2021,
  Tables 3-5)." "A hidden data table raised accuracy to 73 % but was the slowest
  condition (Table 4, §7)." "Screen-reader users seek an overview first, then details
  (§4.2)."
- Do not claim: "alt text plus a data table fails" (not tested); "211 % more time with a
  table" (pooled figure); "61 percentage points" (relative drop); anything about networks,
  hierarchies or maps (not studied).

**Citation leads.** Sharif et al. ASSETS'22 geospatial charts (10.1145/3517428.3550363);
Sharif et al. W4A'23 drill-down (10.1145/3587281.3587961); Zhao et al. 2008 iSonic,
sonification of georeferenced data (10.1145/1352782.1352786); Schaadhardt et al. CHI'21
2-D artboards (10.1145/3411764.3445242); Brewster 2002, Yu and Brewster 2002 (multimodal
graphs); McGookin and Brewster 2006 SoundBar.

**Decision proposed.** adopt (as evidence for "overview first" and for the table), with a
correction of the plan's wording. The 211 % / 61 % figures should be cited only with their
conditions.

## sharif-2022-voxlens

```yaml
title: "VoxLens: Making Online Data Visualizations Accessible with an Interactive JavaScript Plug-In"
authors: Ather Sharif, Olivia H. Wang, Alida T. Muongchan, Katharina Reinecke, Jacob O. Wobbrock
year: 2022
venue: CHI '22 (CHI Conference on Human Factors in Computing Systems), pp. 1-19
doi: 10.1145/3491102.3517431
record: openalex:W4225166214 (bibliographic data confirmed via crossref:10.1145/3491102.3517431)
fulltext: https://faculty.washington.edu/wobbrock/pubs/chi-22.04.pdf
local: /home/tux/graphlab/papers/r10-users/2022-sharif-voxlens.pdf sha256:5460b9a611d90d76dceecba44689a590a5d6c2d2f1af16a14f4455617bc0a81c
code: https://github.com/athersharif/voxlens and https://github.com/athersharif/sonifier (named in §1, §3.1.4; not read; licence not stated in the paper; the paper itself is CC BY 4.0)
read: full
read_parts: [Abstract, §1-8, Tables 1-8, Figs. 1-5 (captions; plots are images), Appendix A-C, references]
retrieved: 2026-11-30
area: r10-users
cites: [sharif-2021-screenreader]
cited_by: []
```

**Problem and contract.** A JavaScript plug-in that makes a chart usable with a screen
reader with one line of code, for any of ChartJS, D3 and Google Charts. Scope: 2-D,
single-series bar, line and scatter charts (§3, §3.4, §7). Voice input needs the Web
Speech API, so it works fully only in Chrome (§3.4, §7). No networks, trees, maps or
hierarchies.

**How it works.**
- Three modes, each on a key shortcut (Table 1; Ctrl+Shift or Option plus A/1, S/2, M/3,
  I/4 for instructions). On focus the chart announces its type, title and how to get
  instructions (§3.2.1).
- Question-and-answer (§3.1.2): press a key, hear a beep, speak a free-form question.
  Speech via Web Speech API and P5 Speech; commands matched with approximate string
  matching. Commands (Table 2): maximum, minimum, axis labels, ranges, mean, median, mode,
  variance, standard deviation, sum, "[x label] value" for one point, commands list,
  help. Several commands in one utterance give one combined answer. Each answer echoes the
  question ("I heard you ask about the maximum. The maximum is ...") and unknown input gets
  "Command not recognized".
- Summary (§3.1.3): one fixed sentence template (Lundgard and Satyanarayan Level 1):
  title, x axis, y axis with range, max with its label, min with its label, average. No
  trend yet (stated as work under way). No verbosity levels; personalization is future
  work. Wizard-of-Oz users asked for "only the minimum amount of information" by default.
- Sonification (§3.1.4): each point maps linearly to 130-650 Hz (min to max) with Tone.js;
  a sawtooth sound marks steps along x; discrete notes; no speed control.
- Output path (§3.3): text goes into a temporary off-screen `div` with `aria-live` (plus
  `role="alert"` on macOS), read by the user's own screen reader with its own voice and
  speed, then removed from the DOM. The plug-in sets the container's `aria-label`
  (§3.5).
- Design process: Wizard-of-Oz study with 5 screen-reader users (Table 7) (§3.1.1).

**Evaluation design (§4).**
- 22 screen-reader users recruited; 1 failed the tutorial and was dropped; N = 21, 189
  trials (§4.1, §4.4). Mean age 45.3. Paid $20.
- Interactive tutorial first: mean 12.6 min (SD 6.8) (§4.3).
- Same libraries, data sets, question categories, complexity levels and 4-option
  multiple choice as sharif-2021-screenreader (§4.2).
- **The control group is not new.** VX = no is the 36 screen-reader users of Sharif 2021
  (§4.4). It is a historical control: different people, a different session, no tutorial,
  no random assignment. The paper does not say whether any person took part in both.
  Comparisons with sighted users also reuse the 2021 sighted group.
- Stimuli detail (§4.2): ChartJS canvas with `role="img"` and `aria-label` = title; no
  scaffolding on Google Charts and D3; Google Charts has its hidden table.
- Measures: binary accuracy (AEI); IT = time of screen-reader focus on the chart element.
- Models: mixed logistic regression AEI <- VX + VX x VL + VX x CMP + VX x DF + Age +
  Subject; linear mixed model on log IT with the same terms (§4.4). Main effects of VL,
  CMP, DF left out on purpose.
- Interviews with 6 of the 21 (§4.5); NASA-TLX with all 21 (§5.4).

**Results, with their conditions.**
- Accuracy (§5.1, Table 3, Table 4): 141/189 (75 %) with VoxLens vs 109/324 (34 %)
  without; "122 % improvement" (relative). chi2(1, N=57)=38.16, p<.001, Cramer's V=.14.
  VX x VL chi2(4, N=57)=82.82, p<.001, V=.20; VX x DF chi2=17.95, p=.001; VX x CMP
  chi2=8.90, p=.064.
- By library (Table 3): ChartJS 11 % -> 79 %, D3 17 % -> 75 %, **Google Charts 73 % ->
  70 %**. With a data table present, VoxLens gave no gain in accuracy. The whole 122 % comes
  from the two libraries with no real text alternative.
- By difficulty with VoxLens (Table 3): low 92 %, medium 60 %, high 71 %. By complexity:
  low 83 %, medium 76 %, high 65 %.
- Time (§5.2, Table 5): 54.1 s (SD 21.9) vs 84.6 s (SD 75.2), "36 % lower".
  F(4,54)=12.66, p=.001, partial eta2=.19. VX x VL F(4,444)=33.89, eta2=.23; VX x DF
  eta2=.12; VX x CMP not significant (p=.118). Age F(1,54)=5.03, p=.029 (text) but listed
  with df 4 in Table 5.
- Against sighted users (2021 data) (§5.1, §5.2, §6.3): accuracy difference not
  significant (p = .077; the authors say this does not show the gap is closed); gap "from
  62 % to 15 %". Time: SRU effect F(4,54)=48.84, eta2=.48; VoxLens users took 99 % more
  time than sighted users (54.1 s vs 27.2 s).
- Mode use and errors (§6.2): Q&A 71.9 % of uses, summary 22.5 %, sonification 5.5 %. Of
  Q&A uses, 49.9 % were recognized and answered; 34 % failed speech parsing; 16.1 % asked
  for unsupported commands (e.g. "correlation coefficient"). Answers: 75 % correct, 11 %
  wrong, 15 % "unable". Of 48 not-correct answers, 25 (52 %) were symmetry comparisons.
- Interviews (§5.3, n=6): Q&A the "top" feature; summary a good start; sonification helps
  with trend; users want personal settings (summary on/off, sonification speed,
  continuous tone).
- NASA-TLX (§5.4, 1-20 scale): physical 3.4, temporal 5.7, performance 5.6 (lower =
  better), mental 7.8, effort 9.9, frustration 8.3. No baseline to compare.

**Limits.**
- Historical control with a tutorial only in the treatment group; time and practice
  effects and cohort differences are confounded with VoxLens. Not a randomized or
  within-subject comparison.
- Statistical reporting has errors: df of 4 for a two-level factor (VX, SRU, Age) in
  Table 5 and §5.2; "F(444)=14.41" missing a df; chi2(4) for VX x VL where 2 is expected;
  §5.2 says p<.05 where Table 5 says .001. Appendix Table 8 "Both Groups" column repeats
  the 2021 Table 6 numbers (e.g. 40.6/28.0, 67.5/78.7, 127.0/127.4) and its N do not add
  up to 57 (e.g. > 70: means 217.1 and 60.1 cannot average to 127.0). Treat secondary
  numbers with care.
- Speech recognition failed half the time (§6.2), yet accuracy rose: the gain likely
  comes from computed answers (max, min, mean) more than from voice.
- Small charts (5-170 points), single series, 2-D; questions match the commands exactly
  (max, min, value); that favours a query tool.
- Interviews with 6 users, chosen from enthusiasts of the tool; "game-changer" quotes
  are not evidence of effect.

**Takeaways for Everygraph.**
- Computed answers beat walking the data. The largest gain is on order statistics and
  lookups that VoxLens computes (Table 3: low difficulty 92 %). For m5-16, add to the
  structure layer a small set of keyboard "answer" keys or a text query, not voice:
  largest child, smallest child, count, total, strongest link, "find child by name".
  They map to the existing search and description template. Answer through the existing
  `aria-live` panel, echoing the question ("Largest child: ..."). Cost: small (data are
  already in the map). Risk: low. Alternative: rely on table sorting only. Cheapest
  falsifiable test: in the agent session, compare steps and errors for "which child of
  region X is largest" with and without the key.
- Voice input: do not adopt. Half of the commands failed (§6.2), Chrome only (§7).
- Verbosity and description levels: VoxLens has one fixed summary and no levels; users
  asked for "minimum by default" and for settings (§3.1.3, §5.3.5). It gives no tested
  design for verbosity control. m5-16's template (kind, count, position, strongest link,
  "shown X of Y"; level only when it changes) already covers the same content plus
  structure. A terse/full switch is cheap but untested here.
- Sonification: 5.5 % of uses (§6.2), only for Cartesian trends (§3.1.4). A community
  hierarchy has no natural x order. Defer.
- Output through the user's own screen reader via `aria-live` and removal from the DOM
  after reading (§3.3) matches m5-16's "only the focused element in the DOM". Watch the
  `aria-label` override conflict they report (§3.5).
- The paper does not test navigation (no tree, no arrow-key traversal of points). It
  says nothing for or against m5-16's ARIA tree, fan-out 64, synced canvas highlight, or
  "children as a table". The Google Charts row (73 % -> 70 %) suggests a query layer adds
  little on top of a table for accuracy; its time gain there is only in Fig. 5.
- Licence of the code not stated in the paper; nothing to reuse without checking the
  repository's licence file.

**Safe claims and do-not-claim.**
- Safe: "VoxLens raised screen-reader users' accuracy on 2-D charts from 34 % to 75 % and
  cut time from 84.6 s to 54.1 s, against a historical control (Sharif et al. 2022,
  Tables 3-5)." "Most uses were question-and-answer (71.9 %); sonification was used 5.5 %
  of the time (§6.2)."
- Do not claim: a randomized or controlled comparison; that VoxLens closes the gap with
  sighted users (p = .077, and time is still about 2x); a gain where a data table exists
  (73 % -> 70 %); that voice input works (49.9 % recognized); anything about graphs,
  hierarchies or verbosity levels.

**Citation leads.** Lundgard and Satyanarayan 2022, four-level model of semantic content
(10.1109/tvcg.2021.3114770); Sharif et al. ASSETS'22 geospatial (10.1145/3517428.3550363);
Sharif et al. W4A'23 drill-down (10.1145/3587281.3587961); Zhao et al. 2008 iSonic
(10.1145/1352782.1352786); Kim, Hoque, Agrawala CHI'20 chart question answering
(10.1145/3313831.3376467); Marriott et al. 2021 call to action (10.1145/3457875);
Srinivasan et al. CHI'21 natural-language utterances for visualization.

**Decision proposed.** experiment, narrowly: add computed "answer" keys (extrema, count,
total, strongest link) to the m5-16 structure layer and test them in the agent session.
Reject voice input. Defer sonification. Monitor the authors' later work (W4A'23
drill-down, ASSETS'22 geospatial).

## shi-2025-gdsagent

```yaml
title: "GDS Agent for Advanced Graph Algorithmic Reasoning"
authors: Borun Shi, Lusine Adunts, Ioannis Panagiotas
year: 2025
venue: arXiv technical report (Neo4j), v3 of 24 Nov 2026; first version 2025
arxiv: 2508.20637
record: openalex:W4414449162 (arXiv API rate-limited; OpenAlex title is v1 "GDS Agent for Graph Algorithmic Reasoning", v3 PDF retitled)
fulltext: https://arxiv.org/pdf/2508.20637 (v3)
local: /home/tux/graphlab/papers/r10-users/2025-gdsagent.pdf sha256:82bd85ca99088b33657a4299caf1fc728d41d88fcf891b51c4ab13cd21306743
code: https://github.com/neo4j-contrib/gds-agent (not read; licence not checked); benchmarks https://github.com/brs96/gds-agent-benchmarks (not read)
read: full
read_parts: [§1–6, Tables 1–2, Fig. 1–9, App. A (69-tool list), App. B (tool spec), App. C–D text and captions (Fig. 10–13); long transcripts in App. E (Fig. 16–17) skimmed; references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [fatemi-2024-talklikeagraph, wang-2023-nlgraph, tang-2025-grapharena, li-2024-prograph, tan-2026-gabench]
cited_by: []
```

**Problem and contract.** A vendor technical report. It describes an MCP server that gives an
LLM Neo4j's Graph Data Science (GDS) algorithms as tools, plus a "skill": instructions about
workflow, good practice and error handling. The graph stays in the database and is never put
in the prompt (§6). It is the closest published system to Everygraph's m9-02.

**How it works.**
- 69 tools in version 1.2.0 (App. A):
  - schema, projection and result tools: `get_neo4j_schema`, `project_graph_cypher`,
    `list_graphs`, `get_graph_info`, `drop_graph`, `stream_node_properties`,
    `stream_relationships`, and an arbitrary read query, `read_neo4j_cypher`;
  - one tool per algorithm: 11 centrality, 16 community, 2 similarity, 15 path, 5 embedding;
  - 8 ML tools and 3 session tools.
- Each tool has a JSON spec with described parameters. Descriptions point to the next
  tool, e.g. "inspect with list_graphs or create with project_graph_cypher" (App. B).
- Workflow (§3, Fig. 3): read the schema; project a named in-memory graph with Cypher
  (numeric properties only, no strings); run the algorithm.
  - The model picks a `node_identifier_property` (e.g. "name"), so it talks in names, not
    internal ids.
  - Results come back as a dataframe serialized to text.
  - Modes: `stream` (return rows) or `mutate` (write a property into the projection,
    which is read later with Cypher).
- Large results: a tool returns at most 500 rows, with a warning (Fig. 6, Fig. 9). The
  warning says:
  - the rows are "in internal node ID order: not sorted by score, not a random sample";
  - "Do not rank, estimate, generalise or pick examples from these rows";
  - how to get the full result: mutate mode plus a Cypher query with ORDER BY and LIMIT.
- Evaluation:
  - ln-v1: London underground, 88 questions (§4.2).
  - got-v1: Game of Thrones, 2,565 nodes and 8,923 relationships (App. D).
  - Each question has expected tool calls, parameters and answers.
  - Metrics: tool precision, recall, F1, parameter match, answer match (Table 1).
- Two open-ended cases:
  - Bybit theft: about 17 M Ethereum transfers, checked against the FBI's list of 51
    addresses.
  - FlyWire connectome: 127,978 neurons and 2.6 M edges, compared with a published study.

**Results, with their conditions.**
- ln-v1, six models (Table 1). Tool recall is 0.92–0.99 and parameter match 0.90–0.96 for
  the five reasoning models (GPT-4o 0.725). Tool precision is only 0.54–0.83.
- Answer match varies widely: GPT-4o 0.295, Sonnet-5-5 0.658, GPT-5.5 0.735, GPT-5.6-sol
  0.755. The authors call 0.735 vs 0.755 noise (about 2 of 88 questions).
- Answer match follows tool precision: models that make fewer extra calls answer better
  (§4.2).
- The failures are mostly not in the algorithm call (§4.2):
  - Projection choices: links stored in both directions doubled degrees. One k-core
    question got the answers 4, 2 and 8.
  - Reading of the question: GPT-4o read "nearest" as network distance and did not check
    that it had returned five stations.
  - Accepting a tool result versus working around it: longest path on a cyclic graph got
    "no path" in half the runs and an invented path in the other half.
- Turns and tokens are low, except when a result exceeded the maximum tool output size
  (e.g. Dijkstra from one source). The agent then re-ran in mutate mode and read pages
  with Cypher, which explains the high token use (§4.2, Fig. 5).
- Bybit, GPT-5, 15 runs per arm (Table 2). Mean (median) addresses found, of 51:
  - with the MCP tools: 27.0 (30) at medium effort, 31.6 (39) at high effort;
  - writing Python against the same GDS client: 18.4 (2) at medium, 19.4 (27) at high.
  - Runs are bimodal: low runs (≤ 7 found) were 4 and 2 with the tools, 8 and 5 without.
  - The comparison isolates the tools and skill, not the algorithms: 27 of 30 code runs
    also called GDS.
  - Median time about 6 vs 13 min at medium effort (Fig. 7). The code arm writes about 3x
    more output tokens; cost is about the same.
  - Precision is a lower bound, median ≤ 0.40.
- FlyWire (§5, one transcript):
  - The agent's numbers were close to the published ones: mean distance 3.9 vs 3.91;
    weakly connected 97.5% vs 98.8%; strongly connected 90.4% vs 93.3%.
  - When PageRank stopped at 100 iterations without converging, the agent re-ran it.
  - After the "500 of 127,978 rows" warning, it read the top ranks with Cypher instead of
    ranking the truncated rows.

**Limits.**
- Written by the vendor about its own product.
- Benchmarks are small graphs (London underground, about 2.5 k nodes) with
  author-written questions.
- No intervals on Table 1. Bybit is a single task, and FlyWire a single transcript.
- No baseline with the graph given as text.
- `read_neo4j_cypher` gives the model arbitrary read queries.
- No security discussion at all: no prompt injection, no labels treated as untrusted
  (grep of the full text). Bybit data holds attacker-made look-alike addresses, but no
  injection was tested.

**Takeaways for Everygraph.**
- m9-02's design is confirmed in its main lines by a working system on graphs of
  10^5–10^7 edges: algorithms as tools, graph never in the prompt, results as tables.
  It is not confirmed for 10^9 edges.
- The truncation message is the most useful design detail found. m9-02's "truncated flag"
  is not enough; the message must say:
  - the total ("500 of 7,466 rows");
  - the order of the shown rows and that they are not a sample;
  - an explicit "do not rank or generalise from these rows";
  - the exact call that gets the needed answer (top-k sorted server-side).
  Better still, m9-02 tools should sort by the metric and offer top-k by default, so the
  first page is the useful one. Where: m9-02 scope; error/notice wording in `ux-contract`
  § 6.1. Cost small.
  Test: an evaluation question whose answer sits outside the first page.
- Most wrong answers came from projection and reading choices, not the algorithm call
  (§4.2). Everygraph's fixed graph semantics (#36: what "undirected" and "events" mean)
  remove the projection step that caused the k-core spread. Keep the agent from choosing
  projections. Tool results should restate the semantics used, e.g. "undirected, each pair
  once, weight = value".
- Tool precision predicts answer quality, and extra calls are bad (Table 1). Fewer,
  composite tools (region card, top-k) fit this; 69 single-algorithm tools may not.
  Untested.
- Evaluation template for m9-02's 30 questions: expected tool calls, parameters and
  answers, scored as tool precision, recall, parameter match and answer match (Table 1).
  Count rounds and tokens. Report several runs, because outcomes are bimodal (Table 2).
- Do not copy `read_neo4j_cypher`, an arbitrary query tool. It widens what an injected
  instruction can do. m9-02 is read-only and scoped to one graph; keep it that way.

**Safe claims and do-not-claim.**
- Safe: "Neo4j's GDS MCP agent called the expected algorithm tools with recall 0.92–0.99
  on an 88-question benchmark, but final answers matched only 0.30–0.76, mostly because
  of projection and question-reading choices (Shi et al., Table 1, §4.2)".
- Do not claim "tools beat code" in general. That is one task with bimodal runs, and both
  arms used GDS.

**Citation leads.**
- GraphWalk (Ghandi et al. 2026): traversal tools keep accuracy as graphs grow.
- GraphSeek (Besta et al. 2026): planned graph operations beat query generation.
- NGDBench (2026).
- GraphCogent (Wang et al. 2025).
- Zhang et al. 2026: reasoning models on large textual graphs.
- Maurya and Liu 2026: random-walk summaries.

**Decision proposed.** adopt, for the truncation-notice wording, sorted top-k defaults and
the evaluation metrics. Experiment: compare composite tools with per-algorithm tools in
the m9-02 evaluation.

## shneiderman-2006-mils

```yaml
title: "Strategies for evaluating information visualization tools: multi-dimensional in-depth long-term case studies"
authors: Ben Shneiderman, Catherine Plaisant
year: 2006
venue: BELIV 2006 (AVI workshop Beyond time and errors), Venice
doi: 10.1145/1168149.1168158
record: crossref:10.1145/1168149.1168158
fulltext: https://www.cs.umd.edu/users/ben/papers/Shneiderman2006Strategies.pdf (author copy, 7 pages)
local: /home/tux/graphlab/papers/r10-users/2006-shneiderman-mils.pdf sha256:861f73302a46e2c7b6f7b4543d5ec9b7b20ae8b4c7df03cda487415a47b12001
read: full
read_parts: [Abstract, §1–7; reference list scanned]
retrieved: 2026-11-30
area: r10-users
cites: [plaisant-2004-challenge]
cited_by: [lam-2012-scenarios, isenberg-2013-practice]
```

**Problem and contract.** A method proposal. Infovis use is creative, long and rare in its
discoveries, so short lab tests miss it. The paper proposes MILCs: multi-dimensional
(observation, interviews, surveys, logging), in-depth (researcher becomes a partner),
long-term (from training to proficient use), case studies (few experts, own problems,
own environment) (§1). Efficacy is judged by usage and by the experts' professional
success (Abstract).

**How it works.** Historical review of evaluation (§2); infovis challenges (§3, after
Plaisant 2004); ethnographic guidelines for HCI (§5); MILC guidelines (§6):
- Prerequisite: the tool is "developed and tested sufficiently with usability studies to
  remove obvious problems", with import/export, saving, logging (§6).
- 3–5 domain experts with varied goals, staggered start, expect dropouts; weeks to months.
- Document the current tool or method being replaced and each version of the new tool.
- Define what professional success means for each user (a paper, a discovery).
- Schedule: long, frequent visits first, then shorter ones.
- Instrument the tool (features used, frequency, datasets) with permission; a log book for
  users; training to expert level; a person to answer questions.
- Encourage users to use the best tool for the task, not the studied one (against pleasing
  the researcher). Modify the tool as needed. Users check the reports.
- Triangulate: if observation, interviews and logs agree that a feature is used, claim
  value with more confidence (§6, end).

**Results, with their conditions.** The single worked example (§4, citing Seo and
Shneiderman 2006, HCE rank-by-feature): 5 expert users, up to 6 weeks each, 1 hour per
week; 2 dropped out; 3 remained (biologist, statistician, meteorologist). They received
extra help and requested changes were made. The paper says all three made "important
scientific discoveries" (e.g. a gene–body-composition association). No measures, no
comparison condition. hcibib counts: "ethnographic" 8 (1980s), 90 (1990s), 118 (2000–2006);
"longitudinal" 17, 67, 35 (§2).

**Limits.** A proposal, not a validation of the method. One example, 3 completers, with the
researchers helping, so effects of the tool and of the researchers' help are confounded;
the authors note the clash with non-interference (§4). Success is hard to trace to a tool
(§6). Selection: willing experts. No reliability of the qualitative analysis. Large MILCs
(3–10 researchers, 1–3 years, §6–7) are beyond a small project.

**Takeaways for Everygraph.**
1. *A modest MILC is the right shape for the post-0.1 study with people, for the core
   question.* Everygraph's map is for exploring large graphs over days, on the analyst's
   own data. That is VDAR (lam-2012-scenarios §6.2). A MILC: 3–5 analysts (e.g. the
   owner's research contacts on blockchain, Telegram or Nostr graphs), 4–6 weeks, one
   session per week, a log book, and opt-in local usage logs. Where: DECISIONS row
   (replace "a study with real people is advisable after 0.1" by naming this design beside
   the n ≥ 20 task study); a new issue after m8-08. Cost: about 1 hour per analyst per week
   for the owner plus analysis; needs the owner's hands. Risk: dropouts (2 of 5 in the
   example), demand effects (the analysts know the author).
2. *Its prerequisite matches the current plan.* MILCs assume obvious usability problems are
   removed first (§6). The agent sessions, heuristic review and axe-core of m5-06 are a
   reasonable, cheap way to do that removal. They are the filter before people, not the
   evidence.
3. *Logging needs a privacy decision.* Everygraph is local; usage logs of an analyst's
   graph session may reveal the data (node names in searches). If logging is used in a
   study, log only event types and counts, never labels, and only with opt-in. Link to the
   "What a shared map reveals" row.
4. *Define success per analyst in advance* (§6): e.g. "found a community structure they
   then reported" or "used the map instead of their previous tool in week 4". Falsifiable:
   if by week 4 the analysts no longer open the map, the claim of value fails.

**Safe claims and do-not-claim.**
- Safe: "Long-term case studies with 3–5 experts are a recognised way to evaluate infovis
  tools in use (Shneiderman–Plaisant 2006)."
- Do not claim MILCs are validated or that they prove a tool causes discoveries; the paper
  says tracing success to a tool is hard.
- Do not cite the HCE example as evidence of effect size; it has 3 completers and no
  comparison.

**Citation leads.** Seo and Shneiderman 2006, rank-by-feature case studies (TVCG 12(3));
Shneiderman et al. 2006 Creativity Support Tools workshop report; Saraiya et al. 2004/2006
insight studies; Valiati et al. 2008 "Using MILCs for infovis evaluation" (BELIV 2008,
doi 10.1145/1377966.1377978), three MILC case studies; Yin on case study research.

**Decision proposed.** defer — to after 0.1, as named in the DECISIONS row: a modest MILC
(3–5 analysts, 4–6 weeks) for the exploration claim, with the n ≥ 20 study kept only for
task-rate claims.

## shrinivasan-2008-aruvi

```yaml
title: "Supporting the analytical reasoning process in information visualization"
authors: Yedendra Babu Shrinivasan, Jarke J. van Wijk
year: 2008
venue: CHI 2008, pp. 1237–1246
doi: 10.1145/1357054.1357247
record: crossref:10.1145/1357054.1357247
fulltext: https://www.cs.tufts.edu/comp/250VA/papers/shrinivasan2010supporting.pdf (institutional course copy)
local: /home/tux/graphlab/papers/r10-users/2008-shrinivasan-aruvi.pdf sha256:09d589f2647551d705e85ad5323d26117a0948233e67b3bb6aa49b931bf801d9
read: full
read_parts: [all sections (unnumbered: Introduction, Analytical reasoning, Related work, Approach, Prototype, Use case, User study, Discussion, Conclusion, Future work), Fig. 1–9 captions, references]
retrieved: 2026-11-30
area: r10-users
cites: [callahan-2006-vistrails]
cited_by: [ragan-2016-provenance, gratzl-2016-clue, xu-2020-provenancesurvey]
```

**Problem and contract.** Visualization tools support foraging but leave reasoning in the
analyst's head. The paper proposes three linked views: a *data view* (the visualization),
a *navigation view* (automatic history of visualization states) and a *knowledge view*
(notes, groups and arrows the analyst draws), where a note can link to a state. Prototype:
Aruvi, one scatterplot with dynamic queries.

**How it works.**
- State model (Approach, Fig. 2): state = (data D, specification S); revisiting a state
  regenerates the image from S and D. Changing a revisited state starts a branch, so the
  history is a tree (Fig. 3). The tree can be shown by structure or by time; arrow keys
  move back/forward in creation order (Navigation view).
- Granularity heuristic (History tracking): continuous slider drags are not recorded; a
  state is recorded when the pointer leaves the query panel and at least one filter changed.
- Knowledge view: a flip-chart of sheets; notes, groups, connectors; a starred note links
  to a state; undo/redo for the knowledge view itself. Whole analysis saved to a file.
- Use case by the authors: 565 cameras, 15 attributes (Use case).
- User study (User study): 4 analysts from different domains, own datasets; training,
  then free analysis with no time limit, then an interview on which features mattered.
  Usage patterns logged and drawn (Fig. 7–9).

**Results, with their conditions.** n = 4, no control condition, no task, no quantitative
measure. All outcomes are self-report or observed patterns (Discussion):
- "Analysts agreed … the use of the Aruvi prototype improved their quality of results":
  self-report, not measured.
- Analyst 1 found revisiting from notes "easier and more meaningful" than from the history
  tree, but used the history tree to backtrack recent states; the same pattern was seen in
  the others (Fig. 8). This is the most useful observation: automatic history for "go back a
  few steps", deliberate notes for "return to what mattered".
- Analysts 1, 2 and 4 asked to export notes and views as a report or presentation; all
  "appreciated the possibility to save and restore their analysis".
- Analyst 3 had trouble finding notes and asked for text search; Analyst 2 wanted to prune
  the history into a reusable workflow template for other datasets.
- Authors (Future work): for long sessions the history tree "may not help the user …
  anymore".

**Limits.** Four participants, recruited by invitation, of unclear expertise with the tool;
data sets small (one scatterplot); session length not reported; interview by the authors
(demand effects); no comparison with a plain tool; no follow-up over days, so the recall
benefit is not tested. The positive claim rests on opinions.

**Takeaways for Everygraph.**
1. The observed split supports two light mechanisms, not one heavy one: a short automatic
   back stack (recent steps) and explicit named bookmarks (important states). For 0.1, the
   back stack over URL states in `plan/issues/m5-06-viewer-ux.md` (browser history). Cost:
   small. Bookmarks: later, with the m9-06 project file.
2. Record steps at commit points, not continuously: Aruvi's pointer-leaves-panel rule is
   the same idea as pushing a history entry on "zoom into region" or "select", not on
   every pan or wheel tick. Where: m5-06 implementation note.
3. Requests for export (3 of 4) match m5-06's PNG/SVG export with caption; make the
   caption include the view link so the figure leads back to the state.
4. Notes in a separate canvas are out of reach for 0.1 and this study is too weak to
   justify them; text notes on region ids, if ever, come with search (Analyst 3).
5. Cheapest falsifiable test for (1): in the m5-06 usability check, give 5–6 people a
   task with several drill-downs and returns; log how often Back is used and whether anyone
   gets lost. If Back is rarely used and nobody is lost, the stack is not worth more than the
   browser default.

**Safe claims and do-not-claim.** Safe: "in a 4-analyst qualitative study, analysts used
automatic history to backtrack recent steps and their own notes to revisit key states".
Do not claim: that linked notes improve analysis quality; any generalization beyond a
single scatterplot tool.

**Citation leads.** Shrinivasan and van Wijk 2009 (follow-up, contextual knowledge);
Shrinivasan, Gotz, Lu HARVEST note recommendation 2009; Derthick and Roth 2001 (branching
history); Brodlie et al. GRASPARC 1993 (history tree); Kadivar et al. CzSaw VAST 2009
(scripts from graph exploration); Gotz et al. Harvest 2006.

**Decision proposed.** experiment (back stack plus later bookmarks; test in m5-06's
usability check). Weak evidence; do not use it to justify a knowledge view.

## soilandreyes-2022-rocrate

```yaml
title: "Packaging research artefacts with RO-Crate"
authors: Stian Soiland-Reyes, Peter Sefton, Mercè Crosas, Leyla Jael Castro, Frederik Coppens, José M. Fernández, Daniel Garijo, Björn Grüning, Marco La Rosa, Simone Leo, Eoghan Ó Carragáin, Marc Portier, Ana Trisovic, RO-Crate Community, Paul Groth, Carole Goble
year: 2022
venue: Data Science 5(2):97–138
doi: 10.3233/DS-210053
arxiv: 2108.06503
record: crossref:10.3233/ds-210053
fulltext: https://arxiv.org/abs/2108.06503 (arXiv copy)
local: /home/tux/graphlab/papers/r10-users/2022-soilandreyes-rocrate.pdf sha256:05460cb6db71e5e4fdecbff58065d508c33b69e0f292c878ab45f40a197ff1d6
read: full
read_parts: [§1–7 in full, Listing 1, Table 1, Figs. 1–4, Appendix A (formalization) read, Appendix B and contributor list skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [lebo-2013-provo]
cited_by: []
```

**Problem and contract.** A light convention to package research artefacts (files,
directories, links) with machine-readable metadata, so others can find, reuse and
reproduce them. It is a specification and community paper. It has no user evaluation;
"simplicity" was "checked and confirmed through an informal community review" (§2.2.5),
and user studies are future work (§7). The arXiv copy read may differ from the journal
version in pagination.

**How it works.**
- An RO-Crate is a directory (the root) with one file `ro-crate-metadata.json` (§2.2.2).
  It may be zipped, put in BagIt or OCFL, or published on the Web.
- The file is JSON-LD in a fixed shape: `@context` pointing to the RO-Crate context, and
  one flat `@graph` array of entities, each with an `@id` (§2.3.1–2.3.2, Listing 1). A
  flat list lets a program treat it as plain JSON and look entities up by `@id`.
- Required, per the paper: a metadata-file descriptor that `conformsTo` the spec version
  and is `about` the root; a root data entity of type `Dataset` with `name`,
  `description`, `datePublished`, and a `license` that is a contextual entity (§2.2.2,
  Appendix A.2). Every contextual entity (person, licence, place) has at least a type and
  a name, so a renderer need not follow links (§2.2.3).
- Data entities (`File`, `Dataset`) are listed under `hasPart`; not every file must be
  listed; checksums and completeness are left to BagIt manifests (§4.2).
- Vocabulary is schema.org through RO-Crate's own context; extensions by profile (§2.2.6).
- Provenance: the planned Workflow Run profile uses "high level Schema.org provenance"
  only at the input/output boundary of the whole run ("Level 1"); detailed W3C PROV
  traces go in separate files described as data entities (§4.1.2). A full PROV bundle
  "might become overwhelming" inside the metadata file (§2.2.6).
- A human-readable HTML preview can be generated from the metadata (ro-crate-html-js,
  §3, §4.3).

**Results, with their conditions.** Adoption evidence only: 19 tools listed in Table 1,
mostly Alpha or Beta, one Release Candidate, as assessed by the authors (§3). Profiles in
use for workflows (WorkflowHub), regulatory submissions (BioCompute Objects), cultural
heritage (PARADISEC, more than 500,000 files in more than 16,000 items, §4.3), data
management plans, and Harvard Dataverse (§4). Community above 50 members in October 2021
(§2.4.3). No measure of effort, error rate, or reproduction success.

**Limits.** Written by the specification's authors; claims of simplicity are not tested
with users. Spec 1.1 at the time; 1.2 with formal profiles was pending (§7). The
"Re-runnable / Repeatable / Reproducible / Reusable" ladder (§5.3) is cited, not studied.
The RO-Crate is a directory convention: metadata embedded inside another format is not a
conforming crate.

**Takeaways for Everygraph.**
1. *Minimal metadata for a shared artefact* (from §2.2.2): name, description, date,
   licence, the software that made it, and what it was made from. `.egmap` metadata
   (`docs/spec/egmap.md` § 2.2) has name, description and attribution; it lacks date,
   licence, engine version, operation and parameters. Minimal design: add optional keys
   `created` (date), `license` (SPDX id given by the user, else absent), `engine`
   (`everygraph x.y.z`), `method` (operation, algorithm version, seed, deterministic).
   The metadata already allows extra keys, so this is a spec point release, not a new
   format. Cost: tens of lines in the writer, a few hundred bytes per file.
2. *RO-Crate-style descriptor, cheaply.* A conforming RO-Crate needs a directory or zip
   with `ro-crate-metadata.json`; Everygraph can write one as a sidecar on request
   (`m.export(..., crate=True)` or a CLI flag) next to the `.egmap`, using the same keys
   mapped to schema.org (`Dataset`, `SoftwareApplication`, a `CreateAction` with
   `instrument` and `result`). Embedding JSON-LD inside the PMTiles metadata would be
   "RO-Crate-shaped" but not RO-Crate; do not call it that. Cost of the sidecar: one
   function, no dependency (plain JSON). Risk: a licence field Everygraph cannot know;
   leave it to the user and say "absent" plainly.
3. *Provenance at the boundary, details elsewhere* (§4.1.2) matches what Everygraph
   should share: the result's cache-key parameters and engine version, not the per-input
   records. Where: an issue next to `m5-15-summary-export`, and the "About this map"
   panel in m5-06.
4. *Privacy with `reveal="summary"`.* Never copy input paths, sizes or mtimes from
   `eg-container.md` § 6 into a shared map (the earlier review warned of this). Also do
   not put the `.eg` graph identity (BLAKE3) in a summary map: anyone who holds a
   candidate graph can recompute it and confirm the source. For a full map it is useful
   (it ties the map to the `.eg`); for a summary map write it only if the user opts in.
Cheapest falsifiable test: write the sidecar for one example map and load it with the
ro-crate-py library listed in Table 1; it either parses as a valid crate or it does not.
Second test, for value: show 3 people a map's "About this map" panel built from these
keys and ask "which graph, which algorithm, which version, when". All four answered in a
minute, or the keys are not enough.

**Safe claims and do-not-claim.** Safe: "RO-Crate requires name, description,
datePublished and a licence on the root entity, in a flat JSON-LD graph (§2.2.2, §2.3)."
Safe: "RO-Crate's workflow-run profile keeps high-level provenance in the metadata and
moves detailed PROV traces to separate files (§4.1.2)." Do not claim that RO-Crate is
proven easy for users or that it improves reproducibility: the paper measures neither.

**Citation leads.** RO-Crate 1.1 provenance page and Workflow Run Crate profile
(forward). CWLProv [35] for PROV-in-a-package. Trisovic et al. on R reproducibility in
Dataverse (author overlap; forward search). BagIt RFC 8493 for checksums.

**Decision proposed.** experiment: add the optional `.egmap` keys and an opt-in RO-Crate
sidecar after 0.1, behind the summary-map privacy rule above; adopt now the rule that no
input path, mtime or graph identity enters a summary map.

## soni-2018-perception

```yaml
title: The perception of graph properties in graph layouts
authors: Utkarsh Soni, Yafeng Lu, Brett Hansen, Helen C. Purchase, Stephen Kobourov, Ross Maciejewski
year: 2018
venue: Computer Graphics Forum 37(3), 169–181 (EuroVis 2018)
doi: 10.1111/cgf.13410
record: openalex:W2857341988
fulltext: https://repository.arizona.edu/bitstreams/b80aaf3e-ad44-401a-a67d-85740c9a8166/download (accepted manuscript, University of Arizona repository)
local: /home/tux/graphlab/papers/r10-users/2018-soni-perception.pdf sha256:e39bfefdfdc131e7021436344fc09a5bbe56b086d4be78f362f94567c8b8773b
read: full
read_parts: [§1–6, Tables 1–4, Figs. 1–5, Algorithms 1–2]
retrieved: 2026-11-30
area: r10-users
cites: [purchase-1997-aesthetic]
cited_by: [venturini-2021-networks]
```

**Note on authors.** The brief lists "Soni, Lu, Jianu et al."; the paper's authors are Soni, Lu,
Hansen, Purchase, Kobourov, Maciejewski (no Jianu).

**Problem and contract.** How small a difference in graph density, or in average local clustering
coefficient (ALCC), can people see between two drawings, and does the layout (force-directed
sfdp/Yifan Hu, circular, MDS) change it? Weber's-law modelling of just-noticeable differences.

**How it works.** Mechanical Turk, n = 588 in total. Side-by-side drawings of 100-node graphs
(density: random connected graphs; ALCC: Holme–Kim scale-free with tunable clustering, 194
edges). Staircase to 75 % discrimination; screening of 20 easy judgments; $0.50 per person.
Density: 7 base values × above/below, ~105 people per layout. ALCC: MDS 75 people, FD 201
people (redesigned after ceiling effects); circular dropped as useless for ALCC (Table 3).
Linear fits of JND vs value (Table 2), Box-Cox individual fits, Mann–Whitney between layouts.

**Results, with their conditions.**
- Density follows Weber's law for FD and circular (R² ≈ .90, .83), less for MDS (.44) (Table 2);
  no significant difference between layouts (§4.3.3).
- ALCC follows an inverse Weber's law: JND falls as clustering rises (Table 2: FD
  β0 = .576, β1 = −.648; MDS .362, −.380). MDS beat FD (Mann–Whitney p < .05, §5.3.3).
- From the Table 2 fits (my arithmetic, not stated in the paper): at ALCC = 0.3 the JND is
  about 0.38 for FD and 0.25 for MDS; at density 0.5 the JND is about 0.05 (FD).
- FD needed design changes because many people could not reach a stable JND at low ALCC
  (ceiling effects, §5.2).

**Limits.** One graph order (100 nodes); synthetic generators; property definitions explained
to crowd workers in a short page; average-JND fits on few points; no task beyond comparison.

**Takeaways for Everygraph.**
- *People cannot see how clustered a graph is from a drawing* unless the difference is large
  (JND of roughly a quarter to a third of the ALCC range at moderate values, FD). The strength
  of a community level is not visible in a picture; it must be stated as a number. This backs
  m5-12's per-level strength against an edge-shuffled baseline, and argues that the strength is
  shown as text/glyph beside the level, not left to the eye.
- *Layout matters for some properties and not others.* No layout is neutral; this is r4-maps'
  ground for metrics.

**Safe claims and do-not-claim.** Safe: "crowd workers needed large differences in clustering
coefficient to tell two 100-node drawings apart". Do not extrapolate the JND numbers to maps of
regions or to larger graphs.

**Citation leads.** Rensink & Baldridge 2010 and Harrison et al. 2014 (JND method); Kay & Heer
2016; later GD/EuroVis perception studies ("Perception of node-link diagrams: the effect of
layout on the perception of graph properties", Diagrams 2022, DOI 10.1007/978-3-031-15146-0_32).

**Decision proposed.** adopt (as evidence that m5-12 must state structure strength in numbers).

## srinivasan-2023-azimuth

```yaml
title: "Azimuth: Designing Accessible Dashboards for Screen Reader Users"
authors: Arjun Srinivasan, Tim Harshbarger, Darrell Hilliker, Jennifer Mankoff
year: 2023
venue: ASSETS 2023 (The 25th International ACM SIGACCESS Conference on Computers and Accessibility), ACM, pp. 1-16
doi: 10.1145/3597638.3608405
record: openalex:W4387793649 (bibliographic data confirmed via crossref:10.1145/3597638.3608405; licence CC BY 4.0 per Crossref)
fulltext: https://arjun010.github.io/assets/papers/azimuth-assets23.pdf
local: /home/tux/graphlab/papers/r10-users/2023-srinivasan-azimuth.pdf sha256:d25042a8c8b2c262e26f8406e51631065c04264f523fee478a611b299eee0ef3
read: full
read_parts: [§1-7, InfoBoxes 1-4, Listing 1, Figs. 1-5 (captions), references; supplementary material (Likert questions) not read]
retrieved: 2026-11-30
area: r10-users
cites: [thompson-2023-chartreader, sharif-2021-screenreader, sharif-2022-voxlens]
cited_by: []
```

**Problem and contract.** Dashboards combine several coordinated views, KPIs and filter
widgets. Prior accessible-chart work treats one chart at a time and does not cover
cross-view filtering or how to announce updates (§1, §2). Azimuth turns a JSON dashboard
spec into a web page built for screen readers, a structured description, and a live
"change description" after each filter (§4, Fig. 1). Desktop and keyboard only (§6).
In-chart navigation is Highcharts' built-in accessibility, not Azimuth's (§3, §4).

**How it works.**
- Six design goals (§3): DG1 consistent DOM and heading hierarchy; DG2 explicit filter
  widgets for every implicit cross-filter, all filters in one region; DG3 description of
  structure, interactivity and key data facts; DG4 description split by headings and
  bullets, with links to components; DG5 summarize changes after an update; DG6 let the
  user switch the change description between modes.
- Structure (§4.2): filter region + canvas region; every component gets a title (made
  from measure and dimension if missing); all components at the same heading level;
  native `<select>` widgets; widget options are disabled when a filter removes the marks.
  Users then use their screen reader's own commands (H for headings, F for form fields).
- Description (§4.3, InfoBox 1), three headed sections in fixed order: Summary
  (template: title, number and type of blocks, filter fields), Data Facts (one fact per
  component; KPIs first, then visual reading order), Layout Summary (rows left to right,
  top to bottom; titles link to the components, so it is also an index).
- Change description (§4.4, InfoBoxes 2-3): starts with the extent ("8 blocks
  updated"), the active filter, then facts. `aria-live="polite"`, and also kept on the
  page so the user can re-read it. Two modes: Summary (facts for the new state, default)
  and Comparison (facts relative to the previous state: "reduced by 21105 from 29548 to
  8443"; "replaced X as the category with the lowest value").
- Shortcuts (§4.4): Alt+X reset filters; Alt+- read the change description from
  anywhere; Alt+M toggle Summary/Comparison. Each has a visible HTML equivalent (button,
  heading, radio buttons).
- Co-design (§3): two blind accessibility professionals (over 50 years of combined
  experience) over four months, weekly or bi-weekly 30-60 min sessions. Both became
  co-authors. Prototype dashboards had 3-12 components (§3).
- Evaluation (§5): 5 BLV participants (4 men, 1 woman; 4 totally blind, 1 with light
  perception), US, remote, 90 min, $75 (§5.1). Screen readers: JAWS 2, NVDA 2, VoiceOver
  1 (§5.1). Recruited through the authors' contacts; recruitment stopped at
  "saturation" (§5.1). Protocol (§5.2): ~25 min training, ~30 min eight targeted tasks
  on a flight-delay dashboard (random order, page reloaded before each), ~20 min
  open-ended exploration of a college dashboard, ~15 min debrief. Analysis: inspection of
  ~7.5 h of recordings and affinity diagramming (§5.3).

**Results, with their conditions.**
- Targeted tasks (§5.4): 3 of 5 attempted all eight tasks, one attempted 7, one 4.
  Correct: P1 8/8, P5 8/8, P4 7/8, P2 6/7, P3 4/4. Phase time 26-38 min, mean 35 min.
  The authors say these numbers "are not representative of task performance time and
  accuracy" (talk-aloud, switching to the task file, discussion included).
- Ratings (§5.4): six five-point Likert questions, mode 5, mean 4.6/5. Questions and
  per-item data are only in the supplement (not read).
- Descriptions (§5.4): all participants read them, also when optional; they slowed
  down on the layout summary and built a mental map from it (P2's paraphrase). All found
  the three sections useful.
- Change descriptions (§5.4): participants keyed through filter values and listened to
  the first bullets before deciding to go deeper; 3 of 5 asked for comparison before it
  was shown; for comparative tasks 3 used Comparison mode, 2 used Summary and computed
  by hand.
- Navigation (§5.4): strategies differed (JAWS H key, VoiceOver item chooser, browser
  find to jump to a bar label and then nearby headings).
- Learnability (§5.4): 4 of 5 said they could learn it without help; P3, the least
  familiar with data tools, needed more training.

**Limits.**
- Authors (§6): needs a larger study; only grid layouts and dropdown widgets; in-chart
  navigation is basic (Highcharts); facts are one per component and may not scale.
- Mine: n = 2 co-designers who became co-authors, then n = 5 users recruited through
  contacts; no baseline (e.g. the same dashboard without Azimuth, or Highcharts only);
  no time or error measures that the authors stand behind; Likert data not in the paper;
  observer present and talk-aloud encouraged, so social desirability is likely. The
  ordering rules (KPIs first, one fact per component) come from two people. Dashboards
  are small (3-12 components); there is no hierarchy deeper than page > component >
  Highcharts chart.

**Takeaways for Everygraph.**
1. Announce what changed, briefly, and keep it re-readable (m5-16, viewer live region).
   When focus moves on the map, the inspection panel, breadcrumb and caption change. An
   Azimuth-style change line ("extent, then key facts") in one `aria-live="polite"`
   region, also kept as text in the panel, matches our `aria-live` panel. Do not make
   every panel update live: the focused tree item already speaks; a live region on top
   doubles speech. Rule proposal: the tree item speaks on focus; the live region speaks
   only for changes not caused by focus moves (search results, a filter, a layout change).
   Cheapest test: in Playwright, count announcements per arrow press (expect one).
2. A read-again key and a verbosity toggle (m5-16 gap). Alt+- (read last change) and
   Alt+M (summary vs comparison) are concrete, modifier-based, so they fit WCAG 2.1.4 and
   our "single keys only on map focus" rule. For us: a key that re-reads the focused
   region's full description, and a toggle between short (count, position) and long
   (adds strongest connection, "shown X of Y"). Comparison mode maps to "relative to
   parent or previous sibling" ("3.2% of parent, 2nd largest"). Evidence: one study of 5.
3. Use native structure for the non-map parts (m5-16, m5-06). Users relied on their own
   screen-reader commands and browser find (§5.4). So the inspection panel, breadcrumb,
   search and share dialog should be headings, landmarks, links and native controls, not
   custom widgets. Note a tension: Data Navigator-style rendering keeps only the focused
   region and its siblings in the DOM, so browser find cannot reach other regions. Our
   search must cover this role and be reachable by a landmark.
4. Make implicit interactions explicit (DG2). Both blind co-authors had not known that
   dashboards they used could be filtered (§3). Our viewer draws links only for the
   selection; a screen-reader user must hear that this exists and how to reach it (e.g.
   "strongest connection: region B, weight w; 12 more" as a list), not only see it.
5. A layout summary on entry (m5-16 template, map level). Azimuth's three-part entry
   text (what it is, key facts, how it is laid out) is a model for the map's first
   announcement: "map of N nodes in K top regions; largest is ...; use arrows to move".
6. Agent-driven session: Azimuth's protocol (training, targeted tasks with page reload,
   open exploration, debrief) can be copied as the script for agents. Its own numbers
   show why we should not claim a success rate from such a session.

**Safe claims and do-not-claim.**
- Safe: "Azimuth (Srinivasan et al. 2023) announces dashboard changes in a polite live
  region that stays on the page, with a summary and a comparison mode; 5 BLV participants
  used it in an exploratory study (§4.4, §5)."
- Safe: "Screen-reader users in that study navigated with their own screen-reader
  commands when the page used standard headings and form controls (§5.4)."
- Do not claim: that Azimuth improves accuracy or speed (no baseline; authors disclaim
  the numbers); that its fact ordering is validated; that the live-region design scales
  to frequent updates such as focus moves on a map; that 4.6/5 means anything beyond
  five friendly participants.

**Citation leads.** Borodin et al. ASSETS 2008 "What's new? Making web page updates
accessible" (live updates); Siu et al. W4A 2021 COVID-19 data access
(10.1145/3430263.3452432); Srinivasan et al. TVCG 2018 Voder data facts
(10.1109/tvcg.2018.2865145); Potluri et al. CHI 2021 visual semantic understanding;
Blanco, Zong, Satyanarayan, Olli (VIS 2022 poster); Purich et al. on dashboards in the
wild; Sharif et al. 2022 geospatial (already a lead).

**Decision proposed.** experiment: in m5-16, prototype (a) one polite live region for
non-focus changes, (b) a re-read key and a short/long verbosity toggle, (c) an entry
summary with layout, (d) native landmarks for panel, breadcrumb and search; check each
in the agent-driven session and later with real screen-reader users. The evidence (2 +
5 people, no baseline) supports trying these, not claiming them.

## szpiro-2016-lowvision

```yaml
title: "How People with Low Vision Access Computing Devices: Understanding Challenges and Opportunities"
authors: Sarit Felicia Anais Szpiro, Shafeka Hashash, Yuhang Zhao, Shiri Azenkot
year: 2016
venue: ASSETS '16 (18th International ACM SIGACCESS Conference on Computers and Accessibility), pp. 171-180
doi: 10.1145/2982142.2982168
record: crossref:10.1145/2982142.2982168 (openalex:W2535076829, closed access)
fulltext: none legal found
local: none
read: abstract
read_parts: [Abstract (OpenAlex abstract index); findings as reported by wang-2024-lowvision §2.2 and sechayk-2026-oncursor §1-2, marked secondary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [elavsky-2022-chartability, wang-2024-lowvision, sechayk-2026-oncursor]
```

**Problem and contract.** How do people with low vision use phones, tablets and
computers, and do low-vision accessibility tools support them? (abstract)

**How it works.** Contextual inquiry: 11 low-vision participants observed doing
simple tasks such as reading email on their own devices (abstract).

**Results, with their conditions.** From the abstract: participants preferred
visual access to aural access (screen readers); they juggled several tools; the
tools did not give appropriate support; they had to keep making gestures to see
content comfortably; they were slow and made mistakes, and even tech-savvy ones felt
frustrated and not in control. Secondary (wang-2024-lowvision §2.2): tools lacked
control and were hard to operate when reading content.

**Limits.** Not read beyond the abstract. 11 people; general tasks, not charts.

**Takeaways for Everygraph.** The foundational source for "low-vision users are not
screen-reader users": they use magnification and their eyes first. It supports
listing magnification as its own need in m5-11 and DECISIONS. The detailed, chart-
specific evidence is in wang-2024-lowvision and sechayk-2026-oncursor, which were
read in full, so the missing full text does not block a decision.

**Safe claims and do-not-claim.** Safe: "people with low vision prefer to use their
residual vision (Szpiro et al. 2016)." Nothing more specific without the full text.

**Citation leads.** Szpiro, Zhao, Azenkot UbiComp 2016 (shopping, wayfinding);
Zhao et al. CueSee; Theofanos and Redish on magnifier users.

**Decision proposed.** monitor; full text listed in missing-a11y.md (low priority).

## taeb-2024-axnav

```yaml
title: "AXNav: Replaying Accessibility Tests from Natural Language"
authors: Maryam Taeb, Amanda Swearngin, Eldon Schoop, Ruijia Cheng, Yue Jiang, Jeffrey Nichols
year: 2024
venue: CHI 2024
doi: 10.1145/3613904.3642777
arxiv: 2310.02424
record: openalex:W4396833734
fulltext: https://arxiv.org/pdf/2310.02424 (v3)
local: /home/tux/graphlab/papers/r10-users/2024-taeb-axnav.pdf sha256:1c1c009a041d25f225fb4e672ef440076ce0c058251318fcb9a32a514c8d2b2c
read: partial
read_parts: [abstract, §1, §3 formative study (skimmed), §4 system (skimmed), §5 technical evaluation (Tables 1–2), §6.4 user-study findings; §7 not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Accessibility QA testers run manual test scripts ("turn on
VoiceOver, open the Stopwatch tab, start the timer"). AXNav lets an LLM-based agent replay
such natural-language tests on an iOS device with the accessibility feature on, records a
chaptered video, and flags possible issues with heuristics, for a human tester to review.

**How it works.** A planner agent, an action agent and an evaluation agent (GPT-4) work over
a pixel-based UI element detector; tests run with VoiceOver, Dynamic Type, Bold Text or
Button Shapes on. Heuristics flag missing VoiceOver labels, text that does not grow with
Dynamic Type, and similar. Output: a video with chapter markers per step and per flag.

**Results, with their conditions.** Replay accuracy (§5.3): 85.5% overall on 62 test cases
from an internal regression suite of 5 media apps (easy tests 95.5%, hard multi-screen tests
61.1%; Table 1); 70.0% on 20 tests written for 5 popular free apps (Table 2). Ten
professional QA and accessibility testers watched replay videos (§6.4): path similarity to
their own manual tests 4.60/5 for VoiceOver, 3.39/5 for Dynamic Type; every tester spotted
at least one real issue. **Over-reliance:** one video had a navigation error (it shared a
show instead of an episode); only 2 of 10 testers noticed it.

**Limits.** iOS only; accuracy measured on replay, not on issue detection recall; the
issue heuristics are narrow; no blind users involved.

**Takeaways for Everygraph.**
- A practical shape for m5-11 and m5-16's agent checks: scripted, natural-language tests
  run with the assistive setting on (keyboard only, 200% zoom, reduced motion, forced
  colours), recorded as a video with a chapter per step and per flag, and reviewed by a
  person. Where: m5-11's WCAG checklist "worked through by an agent-driven session", m5-16.
  Cost: small with Playwright traces. Test: run the m5-16 task list once and see whether
  the recording makes each failure reviewable without re-running.
- Agent replay fails on about 4 in 10 hard multi-step tasks: a failed agent session may be
  the agent's failure, not the viewer's; each failure needs a human look before it is filed.
- The reverse risk is worse: reviewers over-trust a successful-looking replay (2 of 10
  caught a wrong step). An agent "success" must be checked against the task's expected end
  state by a script (the selected region id, the panel text), not by watching the video.

**Safe claims and do-not-claim.** Safe: "an LLM agent replayed accessibility test scripts
with 70–86% accuracy and helped testers triage (Taeb et al. 2024)". Do not claim it
detects accessibility problems with known recall.

**Citation leads.** Salehnamadi et al. Latte (2021), Groundhog (2022) on assistive-technology
test automation; Google's accessibility scanner studies.

**Decision proposed.** adopt (session recording and review pattern for m5-11, m5-16).

## tan-2026-gabench

```yaml
title: "GABench: A Comprehensive Benchmark for Evaluating LLM Agents on Graph Analysis Tasks"
authors: Jiarui Tan, Zhongjian Zhang, YaBo Guo, Jiawei Liu, Yujie Xing, Muhan Zhang, Cheng Yang, Chuan Shi
year: 2026
venue: arXiv preprint (2608.01684 v2); venue not stated
arxiv: 2608.01684
record: openalex:W7172429284 (arXiv API rate-limited)
fulltext: https://arxiv.org/pdf/2608.01684
local: /home/tux/graphlab/papers/r10-users/2026-gabench.pdf sha256:0946b40df418395e71445b58fb814eccd40ddf3fc6006d1e4d0a8b6532a04076
code: https://github.com/tanjjjjrr/GABench (not read)
read: full
read_parts: [§1–5, Tables 1–8, Fig. 1–3, App. C.2 (judge protocol), App. D token tables (skimmed); dataset appendix and prompt listings skimmed; references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph, tang-2025-grapharena, li-2024-prograph]
cited_by: [shi-2025-gdsagent]
```

**Problem and contract.** A benchmark where the graph sits in an executable environment and
the agent must use tools. The graph is never in the prompt. Four task categories:
retrieval, graph theory, graph ML, open-ended QA.

**How it works.**
- Data: 13 real datasets, 26 to more than 3.7 M nodes and up to 123.6 M edges (§3.1).
- Tools: 84 in total, 10 retrieval, 54 graph theory, 10 ML, 10 open-ended (Table 2).
  - Average tool calls in the ground-truth trajectories: 3, 3, 4 and 7.
  - Tools pass files around (e.g. `extract_subgraph` writes subgraph.pt; results go to
    JSON files, Fig. 1).
  - The ML tools are emulated: they check parameters and return a fixed accuracy (§3.4).
- Tasks: 10,400, built by executing a tool trajectory and then writing the question.
  - Retrieval, theory and ML use templates.
  - Open-ended questions are written by GPT-4o-mini, with tool descriptions rewritten so
    they contain no algorithm names (§3.5).
  - Human review for validity.
- Metrics:
  - Tool selection accuracy (TSA): longest common subsequence with the ground-truth tool
    sequence.
  - Success rate (SR): judged by an LLM (DeepSeek-V4-Flash) that compares the final answer
    with the ground truth (§3.6, App. C.2). No agreement with human judges is reported.
- Six models under the OpenClaw harness. GLM-5-turbo is also run under Claude Code and
  Hermes.

**Results, with their conditions.**
- Average SR by category (§4.2): retrieval 30.79, graph theory 28.85, ML 30.91,
  open-ended 6.64.
- Edge-level theory tasks (paths, pairs, direction) are the hardest local tasks: SR 23.99
  vs 35.79 for node-level (Table 4).
- Best overall SR is DeepSeek-V4-pro with 37.70 (§4.2).
- Harness matters (GLM-5-turbo, graph ML): Claude Code 87.80, Hermes 60.22, OpenClaw 34.94
  (Tables 7–8).
- More calls do not help (Fig. 3, §4.4). On text-attributed retrieval, GPT-5-mini reaches
  SR 69.09 with about 10 calls; GLM models use about 22 calls for 32.88–37.29.
- Token use per task ranges from about 10 k to more than 260 k input tokens (App. D,
  Table 11).

**Limits.**
- The success rate is judged by an LLM, with no human validation reported.
- Single runs, no intervals.
- Some table cells look odd and are unexplained: Gemini-3-flash has edge retrieval SR 0.80
  with TSA 85.93 (Table 3).
- The ML tools are fake, so ML success measures workflow, not learning.
- Questions are generated by templates and an LLM.
- No condition with the graph as text, and none with free code; it cannot rank tools
  against text or code.
- No error taxonomy beyond prose.

**Takeaways for Everygraph.**
- Independent support for m9-02's direction, at million-node scale: agents can work on
  large stored graphs through tools. Success is still low on anything beyond lookups,
  about 30% on retrieval and theory.
  - m9-02's acceptance target ("≥ 80% of 30 questions") is ambitious against this
    baseline.
  - Keep it, but report it per category and with several runs.
- Pair and direction tasks fail most (Table 4). Shortest path, neighbours and k-hop tools
  in m9-02 should take explicit `source`/`target` names and state the direction in the
  result.
- Quality over quantity (Fig. 3). Fewer, well-described tools and server-side validation
  of parameters, rather than many fine-grained ones. GABench's 84 tools and file passing
  are a design to avoid.
- Harness choice moves results by tens of points (Table 7). m9-02's evaluation must name
  the host and model, and m8-02's docs check must too.

**Safe claims and do-not-claim.**
- Safe: "on GABench, six 2026 LLM agents solved about 30% of retrieval and graph-theory
  tasks through tools, and under 7% of open-ended tasks (Tan et al. 2026, §4.2)".
- Do not cite it as evidence that tools beat text or code; it has no such comparison.

**Citation leads.** GrAlgoBench; GraCoRe; GraphOmni; OpenClaw and Hermes harnesses; the
Claude Code harness result.

**Decision proposed.** monitor. Use it as a calibration of expected success, not as a
design source.

## tang-2025-grapharena

```yaml
title: "GraphArena: Evaluating and Exploring Large Language Models on Graph Computation"
authors: Jianheng Tang, Qifan Zhang, Yuhan Li, Nuo Chen, Jia Li
year: 2025
venue: ICLR 2025
arxiv: 2407.00379
record: arxiv:2407.00379
fulltext: https://arxiv.org/pdf/2407.00379 (ICLR 2025 camera-ready version on arXiv)
local: /home/tux/graphlab/papers/r10-users/2025-tang-grapharena.pdf sha256:b29eedd9129ee12ffc2a77a8d056fd1bf17af830d03a5d0b15d838610ec72f0b
read: partial
read_parts: [§1–5 in full, Tables 1–3, Fig. 1–7; appendices A–C (dataset details, task descriptions, extra figures, Tables 4–6) not read]
retrieved: 2026-11-30
area: r10-users
cites: [wang-2023-nlgraph, fatemi-2024-talklikeagraph, li-2024-visiongraph]
cited_by: []
```

**Problem and contract.** How well do 2024 LLMs solve graph computations when the graph is
in the prompt as text, and do code writing, fine-tuning or more attempts help? Answers must
contain the solution path, not only a number, so guesses are caught.

**How it works.** Subgraphs sampled by random walk with restart from real graphs (DBLP,
a social network union, DBpedia, OpenFlights, PubChemQC) (§2.1). Ten tasks: 4 polynomial
(common neighbours, shortest distance, connected components, diameter) and 6 NP-complete
(max clique, MIS, MVC, max common subgraph, GED, TSP). 500 small + 500 large graphs per
task; e.g. distance/neighbour 4–19 vs 20–50 nodes, components/diameter 4–14 vs 15–30 nodes
(§2.2). Prompts up to about 6,000 tokens. Scoring: extract the path by regex; check
feasibility by script; compare with the exact optimum; classes correct, suboptimal,
hallucinatory (well-formed but infeasible), missing (§2.3). Ten LLMs, temperature 0.1, one
run each (§3).

**Results, with their conditions.**
- Polynomial tasks, accuracy small → large graphs (Table 1): Claude-3.5-Sonnet 82.2% →
  58.7%; GPT-4o 76.9% → 43.5%. NP-complete, large: every model below 10% (Claude 7.2%).
- Hallucination grows with size: GPT-4o on diameter from 16% at 5 nodes to more than 80%
  at 30 nodes (Fig. 4). Small models hallucinate most on large NP tasks (Gemma-7b 84.0%,
  Llama3-8b 78.2%, Table 1).
- Code writing (Table 3; the text says "Table 2" by mistake): the LLM reads the graph from
  the prompt, writes code and runs it. GPT-4o, polynomial tasks: small graphs accuracy
  falls 76.9% → 62.7%; large graphs rises 43.5% → 51.1% and hallucination falls 37.3% →
  23.0%. DeepSeek-V2, polynomial large: accuracy 24.7% → 38.0%, hallucination 61.1% →
  31.4%. The authors blame the small-graph loss on "errors in extracting graph
  information from text and challenges in code writing" (§3.2).
- CoT: small or negative gains (Fig. 6). More attempts with a checker cut hallucination
  but raise accuracy only on simple tasks (Fig. 7). Fine-tuning helps small polynomial
  tasks most (Table 2).

**Limits.** One run per model, no confidence intervals. Graphs of at most 50 nodes.
"Code writing" is not tool use on a stored graph: the model must first copy the edge list
from the prompt into code, which adds its own errors. Code-writing tested on two models
only. Real-world subgraphs, but tiny.

**Takeaways for Everygraph.**
- The strongest 2024 models lose half their accuracy between 4–19 and 20–50 nodes on
  polynomial tasks when the graph is text (Table 1). Everygraph's graphs are 10^5–10^9
  nodes. Text reasoning is not an option at any useful scale; this is the case for
  m9-02's tools, not for "better prompts".
- Code writing helps on larger graphs but costs accuracy on small ones because the model
  transcribes the graph. A tool on a stored graph removes the transcription step. This is
  the argument for m9-02 tools and for the Python API (stories) over "paste your data".
  Test: in the m9-02 evaluation, also run a baseline where the agent gets the subgraph as
  text; report both.
- Path-based checking (feasibility then optimality) is the right grading for m9-02's
  30 questions and for m8-02's docs check: check the returned object, not a number that a
  wrong path can also produce.

**Safe claims and do-not-claim.** Safe: "with graphs of 20–50 nodes as text, GPT-4o solved
43.5% of polynomial graph tasks, and writing code raised this to 51.1% (Tang et al. 2025,
Tables 1 and 3)". Do not say "code generation solves graph tasks": it is worse on small
graphs here, and tested on two models.

**Citation leads.** GraphWiz (Chen et al. 2024a); GraphToken (Perozzi et al. 2024); CLRS-Text
(Markeeva et al. 2024); ToRA code-for-math (Gou et al. 2024).

**Decision proposed.** adopt (evidence for exact tools; path-based grading for m9-02 and
m8-02 evaluations).

## thompson-2023-chartreader

```yaml
title: "Chart Reader: Accessible Visualization Experiences Designed with Screen Reader Users"
authors: John R. Thompson, Jesse J. Martinez, Alper Sarikaya, Edward Cutrell, Bongshin Lee
year: 2023
venue: CHI 2023 (Proceedings of the 2023 CHI Conference on Human Factors in Computing Systems), ACM, pp. 1-18
doi: 10.1145/3544548.3581186
record: openalex:W4366549553 (bibliographic data confirmed via crossref:10.1145/3544548.3581186)
fulltext: https://cutrell.org/papers/Thompson-CHI2023-ChartReader.pdf
local: /home/tux/graphlab/papers/r10-users/2023-thompson-chartreader.pdf sha256:a127130b6b372080ffa5bb79b9e930ca6628e0c0db898f88022984cd24c7bfba
read: full
read_parts: [§1-7, Tables 1-3, Figs. 1-6 (captions), references; supplementary material not read]
retrieved: 2026-11-30
area: r10-users
cites: [sharif-2021-screenreader, sharif-2022-voxlens]
cited_by: [srinivasan-2023-azimuth]
```

**Problem and contract.** Most web charts do not work with screen readers. Alt text is
shallow and a raw table is a burden (§1). The authors build Chart Reader, a web
"accessibility engine" that turns a chart into a keyboard-navigable hierarchy with
descriptions, author-written insights and sonification. It needs no plugin, no special
screen reader and no extra hardware (§1, §2.4). It extends Zong et al. 2022 (structure,
navigation, description) with two more design dimensions: non-speech audio and focus
(filtering) (Table 1). Scope: single-series line, multi-series line, stacked bar (§3.2,
§6.5). Node-link diagrams and maps are named as future work (§6.5).

**How it works.**
- Inputs: a tidy CSV with no missing values, an insights JSON (title, label, target
  range or values, type), a chart configuration JSON (§4.1.1).
- Structure (§4.1.2, Figs. 2-3): a summary description on the page; then five branches
  Data Insights, X-Axis, Y-Axis, Data Points, Filters (plus Compare Series for
  multi-series). Insights are grouped by type, then individual insights. X bins hold
  per-series averages (numeric) or totals (categorical); Y bins hold spans of data per
  value range. From an insight or a bin the user can jump to the data it targets.
- Keys (Table 3, §4.1.2): Enter down a level, Esc up; Left/Right siblings; Up/Down
  between series (v3); Home/End first/last sibling; Page Up/Down jump 5 siblings;
  single-letter jumps to top-level regions (I, X, Y, D, F). Shift + Enter plays the
  element's data as tones; Shift + a navigation key moves and sonifies instead of
  speaking. When sonification stops, the last value is spoken.
- Speech on focus: on Tab into the chart the screen reader hears the chart, a prompt
  "press Enter to start", then the summary insight (§4.3). At the first level, "Data
  insights. There are 11 total data insights: 1 summary, 5 trends, 4 landmarks, 1
  statistics" (§4.3). Each item ends with its position, e.g. "10 of 19 bins" (§4.4),
  "4 of 5 trends" (§4.3). When the user switches series, the series name is spoken first
  "to call attention to the change in structure" (§4.4).
- Audio: pitch on a log scale relative to the Y-axis height, square waves (§2.2, §5
  "External consistency"); stereo panning to compare series; a "bonk" earcon at a
  boundary; a "drip" for an invalid sonify (Table 3).
- Document mode: a key exposes the focused description as normal page text, so the user
  can read it by sentence, word or character (§5 "Reading vs. Announcements").
- Method (§3): "parallel co-design", one-on-one remote sessions over five months, three
  one-hour sessions per partner, prototype revised between rounds (Fig. 1). 10 BLV
  partners (7 men, 3 women), all recruited from Microsoft by an internal mailing list
  (§3.1). Screen readers: NVDA 9, JAWS 5, Narrator 6 (§3.1). 3 born blind, 3 lost
  vision in childhood, 3 in adulthood, 1 low vision (§3.1). Several had long experience
  building assistive technology (e.g. 18 years) (§3.1). 7 of 10 attended all three
  sessions (§3.2). Two questions per session (Table 2), for engagement, not as a test.
  Analysis: deductive coding with five codes (positive, negative, unusual, requested
  feature, bug) (§3.2).

**Results, with their conditions.** All results are qualitative design lessons (§5). No
task accuracy, time, error count, or rating is reported, including for the Table 2
questions.
- Hierarchy: kept from session 1 to 3 and made deeper; partners called it "a zoom-in and
  zoom-out model" (P6) and asked later for lateral moves across branches, e.g. x-axis to
  y-axis (§5 "Orthogonal, varied access").
- Boundaries beat wrap-around: a boundary earcon was "more useful for navigation and
  orientation than having wrap around" (§5 "Orientation and signposts"). Home/End and
  letter jumps were added as signposts and as an escape when lost (same section).
- Verbosity: removing redundant parts (e.g. the series name inside a series) had "a
  mixed reception"; partners still wanted the full data at times (§5 "Orientation").
- Key conflicts: most partners accepted Enter/Esc for levels; one expected Up/Down
  arrows for levels. The authors keep Enter/Esc and propose customizable keys (§5
  "External consistency"). The low-vision partner expected Up/Down in a vertical list.
- Insights: partners asked for a fixed template per insight type ("a predictable
  format", P5) and for descriptions of tangible things, not visual metaphors (§5
  "Describe insights, not annotations").
- Long spoken descriptions are hard to remember and slow to replay; hence document mode,
  which some found clumsy because they must switch screen-reader modes (§5 "Reading vs.
  Announcements").
- Requested but not built: user-defined bins, queries like "find the nearest peak",
  and a "where am I" description of the current location and nearby points of interest
  (§5 "Random access to data").
- Sonification was liked when driven by navigation (Shift + arrows), not as autonomous
  playback; interleaving speech and tones across several series was "difficult to
  follow"; more than two stereo series could not be separated (§5 "Interoperability",
  "Enabling comparisons").
- Web platform limits: NVDA says "selected" whenever Shift is held; Caps Lock is eaten by
  the screen reader; no API tells the page the speech rate, so timing cannot be
  synchronized (§6.2).

**Limits.**
- Authors: focus on blind users, little visual support for low vision (§6.4); works best
  for expert screen-reader users (§6.4); datasets chosen by the team (§6.4); fewer
  sessions than planned and partners forgot controls between sessions (§6.4); needs a
  larger evaluation and tutorials (§6.5).
- Mine: the sample is 10 colleagues of the authors at one company, several of them AT
  professionals; this is an expert, friendly population. Each lesson is backed by one to
  three quotes, not by counts of how many partners agreed. There is no comparison with a
  table or with Zong's tree. The charts are small (e.g. 19 year bins, 5 series, 5
  countries, §4.4-4.5); nothing is said about hundreds of siblings. Insights are written
  by the author (§4.1.1); automatic generation is open (§6.5). The tree is a fixed chart
  grammar (axes, bins), not a data hierarchy like Everygraph's.

**Takeaways for Everygraph.**
1. Key redundancy for levels (`design/DECISIONS.md`, "The map's keyboard model";
   m5-16). Chart Reader uses Enter/Esc for levels and arrows for siblings; one partner
   expected arrows for levels (§5). Our model uses arrows for levels and also Enter/Esc
   (foundations § 9). Keep both bindings. Cost: none. Test: Playwright checks that Down
   and Enter give the same focus and announcement.
2. No wrap-around among siblings; announce the edge (m5-16 description template). With
   64 siblings sorted by size, "64 of 64" plus a short "last" (or an earcon) is enough.
   Evidence is one boundary-tone design change in co-design (§5), not a measurement.
3. Add Home/End (first/last sibling) and Page Up/Down (jump a fixed number) to the m5-16
   key list. Fan-out up to 64 makes these more useful than in a 19-bin axis. Home is
   "first sibling" in Chart Reader and in the WAI-ARIA tree pattern, but "root" in m5-16:
   this is a conflict to settle in the keyboard model row. Proposal: Home/End =
   first/last sibling (tree convention); root via a separate key or the breadcrumb.
4. Speak the summary first, details on demand (m5-16 template). Chart Reader speaks the
   chart summary and summary insight on entry, then counts by type at each level, then
   the item with "k of n". This supports our order (kind, count, position) and "level
   only when it changes" (§4.4 series-first on change). It does not test any order.
5. A "where am I" key and a readable copy of the description (m5-16 scope gap). Partners
   asked for location relative to nearby points (§5) and for review of long text
   (document mode, §5). For us: a key that reads the breadcrumb path and counts; and the
   inspection panel as ordinary text outside the `role=tree` widget so browse mode works.
6. Sonification: defer. Chart Reader's audio relies on a sequential order (§6.5 says it
   is unclear for maps). Our siblings sorted by size are a sequence, so a Shift+arrow
   tone per size would be cheap, but no study supports it for hierarchies.
7. Agent-driven session (m5-16): the platform bugs in §6.2 (NVDA "selected" on Shift,
   speech timing) are invisible to a Playwright agent. The agent session can check
   structure and text, not screen-reader behaviour. Keep "usable with a screen reader"
   behind a real session, as m5-16 already says.

**Safe claims and do-not-claim.**
- Safe: "In a co-design study with 10 blind or low-vision screen-reader users, a
  hierarchical tree with Enter/Esc levels, arrow siblings, Home/End, boundary cues and
  grouped, templated insights was kept and refined across three rounds (Thompson et al.
  2023, §5, Table 3)."
- Safe: "Partners preferred hard boundaries to wrap-around (§5)."
- Do not claim: that Chart Reader improves accuracy or speed (no measure reported); that
  sonification helps blind users understand hierarchies or maps; that the key bindings
  are validated for all screen-reader users (one partner disagreed, all were Microsoft
  staff).

**Citation leads.** Siu et al. CHI 2022 audio data narratives (10.1145/3491102.3517678);
Fan et al. TACCESS 2022 (10.1145/3557899); Holloway et al. Infosonics CHI 2022
(10.1145/3491102.3517465); Hennig et al. 2017 accessible web maps (10.14714/CP88.1391);
Chundury et al. TVCG 2021 (10.1109/TVCG.2021.3114829); Lundgard and Satyanarayan 2022
(already a lead); forward: Azimuth (srinivasan-2023-azimuth) cites it.

**Decision proposed.** adopt (as design input for m5-16): keep Enter/Esc as redundant
level keys, add Home/End/Page keys, hard edges with an edge cue, summary-first order, a
"where am I" key, readable panel text. defer: sonification. Evidence is qualitative and
from an expert in-house sample, so treat each item as a hypothesis for the formative
session, not as a validated result.

## torres-2019-diagrams

```yaml
title: "Approaches for diagrams accessibility for blind people: a systematic review"
authors: Marcio Josue Ramos Torres, Regina Barwaldt
year: 2019
venue: IEEE Frontiers in Education Conference (FIE) 2019
doi: 10.1109/FIE43999.2019.9028522
record: crossref:10.1109/fie43999.2019.9028522
fulltext: not obtained (IEEE Xplore only; see missing.md)
read: inaccessible
read_parts: [title and bibliographic record; cited in zhao-2024-tada]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [zhao-2024-tada]
```

A systematic review of approaches to make diagrams accessible to blind people, named as a
gap by the earlier review. No legal open copy was found. The decision it could inform
(m5-16's non-visual route) rests on works that were read in full (zong-2022-screenreader,
zhao-2024-tada, yang-2020-tactilenetwork, ducasse-2018-interactivemaps).

**Safe claims and do-not-claim.** Cite nothing from it until it is read.

**Citation leads.** Its reference list, once obtained.

**Decision proposed.** monitor (listed in missing.md, low priority).

## vanham-2009-doi

```yaml
title: "\"Search, Show Context, Expand on Demand\": supporting large graph exploration with degree-of-interest"
authors: Frank van Ham, Adam Perer
year: 2009
venue: IEEE InfoVis 2009 (TVCG 15(6), 953–960)
doi: 10.1109/TVCG.2009.108
record: crossref:10.1109/tvcg.2009.108
fulltext: https://perer.org/papers/adamPerer-DOIGraphs-InfoVis2009.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2009-vanham-doi.pdf sha256:d1a13b17b2c827892716d9ac3d5042cc205ac2af4e9dca89e265a5786cf6b3ad
read: full
read_parts: [abstract, §1–6, Fig. 1–5]
retrieved: 2026-11-30
area: r10-users
cites: [perer-2006-socialaction]
cited_by: [pienta-2015-sensemaking, nobre-2019-multivariate, chau-2011-apolo]
```

**Problem and contract.** Many analysts do not want the global structure of a large graph.
They hold one data point (a fraudulent account, a legal case) and want its relevant
context. A whole-graph overview may also be impossible to compute or ship to a client.
The paper proposes the model "search, show context, expand on demand" as an alternative to
"overview first, zoom and filter, details on demand".

**How it works.** A degree-of-interest (DOI) function on graphs:
`DOI(x | y, z) = α·APIdiff(x) + β·UIdiff(x, z) + γ·D(x, y)` (§3.1). API is a priori interest
(attributes, in-degree); UI is the user's search terms z (search score, facets); D is graph
distance from the focus y. API and UI are "diffused": a node takes the maximum of its own
value and δ times its best neighbour's value (0 ≤ δ < 1), so a greedy walk from the focus
can reach interesting nodes behind uninteresting ones (Fig. 1).
- Search: a text box and a table of hits, each hit with node properties and the size of
  its surrounding subgraph, so the user does not pick a singleton (§3.4.2).
- Show context: greedy best-first growth from the focus to at most S nodes, O(S log S)
  (§3.2). The client lays out only this subgraph (stress majorization).
- Expand on demand: a click adds the top N most interesting hidden neighbours; another
  click adds N more. Each node shows the exact number of its neighbours; fading stub edges
  show hidden links; the n < 5 most interesting expansion directions are highlighted
  (§3.3–3.4.2). Sliders change the α/β/γ weights.

**Results, with their conditions.** No user study. Evaluation is four usage scenarios by
the authors ("none of the authors are legal experts", §4) on US federal case law: over
300,000 documents and about 3.3 million citations; server on a 2.4 GHz dual-core laptop
with 4 GB RAM; about 5 min start-up, 1.2 GB RAM; about 15 s per search and UI recompute,
up to 3 s per subgraph (§4). One scenario: without DOI the two-hop neighbourhood of the
focus has 2,345 nodes and 2,847 edges (§4.1); with DOI a 25-node context was used in
another (§4.3). The authors call the evidence anecdotal and ask for long-term field
studies (§4, end).

**Limits.** No participants, no measures, no baseline. Interest weights are hand-tuned per
domain; hubs with thousands of citations still enter contexts and the authors cap API above
1,600 citations by hand (§5). Users lose orientation in the full space: only the local
context is shown (§5, "road signs" proposed). Looking for a specific link between two
known cases is hard because nodes come in by interest, not by request (§5).

**Takeaways for Everygraph.**
- The paper's design patterns already in Everygraph's approved viewer: exact counts next to
  what is hidden ("shown X of Y", m5-06), top-N strongest connections in the inspection
  panel, search with fly-to (m5-04, m5-06). Level, not ahead.
- Missing in Everygraph: (a) the hit list does not show the context size of each hit
  (degree or community size) before the user picks it; cheap in m5-04/m5-06 because the
  index already maps id → tree path, and degree is in the tiles. (b) No "expand this node
  by its N most relevant neighbours" in the viewer; m9-16 (local topological view) is the
  owner of this, and its scope does not yet say how neighbours are ranked or capped.
  A DOI-style rank (PageRank or degree as API, hop distance as D, search match as UI) with
  "N more" clicks is a concrete spec for m9-16. Cost: medium, after 0.1. Test: on lj,
  from one searched node, count clicks to reach a node that the analyst names in advance,
  with and without ranked expansion.
- Everygraph's top-down map answers the orientation problem the authors leave open (§5):
  the map is the "road sign". The combination (local expansion drawn over a fixed map)
  is what m9-16 proposes; this paper supports it but does not test it.

**Safe claims and do-not-claim.** Safe: "van Ham and Perer (2009) proposed search, show
context, expand on demand for graphs too large for an overview, and illustrated it on a
3.3-million-citation graph". Do not claim it showed that users perform better: there is no
user study.

**Citation leads.** Furnas 1986 (generalized fisheye); Heer and Card 2004 (DOITrees
revisited); TreePlus (Lee et al. 2006); Abello et al. modular DOI for dynamic networks;
Nobre, Streit, Lex 2019 Juniper (query-first, DOI, tree layout).

**Decision proposed.** experiment (after 0.1): use the DOI pattern as the expansion rule in
m9-16, and add context size to search hits in m5-06 now (small).

## venturini-2021-networks

```yaml
title: "What do we see when we look at networks: visual network analysis, relational ambiguity, and force-directed layouts"
authors: Tommaso Venturini, Mathieu Jacomy, Pablo Jensen
year: 2021
venue: Big Data & Society 8(1)
doi: 10.1177/20539517211018488
record: openalex:W3164053139
fulltext: https://access.archive-ouverte.unige.ch/access/metadata/f98dc537-c127-4d7c-a6c6-61ee6abb260b/download (UNIGE repository, published version, CC BY-NC 4.0; SAGE and HAL copies sit behind bot walls)
local: /home/tux/graphlab/papers/r10-users/2021-venturini-networks.pdf sha256:42a89bd5e51bcf528cb9e174b7f7a3c043d5cfa86a7aa58a2ffdf81ef8b6ef7e
code: https://github.com/tommv/ForceDirectedLayouts (not read)
read: full
read_parts: [all sections, Figs. 3–12, notes]
retrieved: 2026-11-30
area: r10-users
cites: [soni-2018-perception]
cited_by: []
```

**Problem and contract.** An essay with worked examples, not a user study. It documents how
practitioners read force-directed drawings ("visual network analysis", VNA) and argues that the
ambiguity of such drawings is useful for exploration but unfit for confirmation.

**How it works.** A jazz network from Wikidata and Wikipedia (6381 nodes, 85,826 edges)
spatialised in Gephi with ForceAtlas2 (LinLog, gravity 0), then read through size and colour
(§"How to read networks"). Two attempts to measure layout quality: correlation of Euclidean with
graph distances (Fig. 10) and agreement of k-means on positions with Louvain (Fig. 12, Jaccard
on co-clustered pairs).

**Results, with their conditions.**
- Reading rules made explicit: position by connectivity, size by importance, colour by category;
  look for non-circular shapes (polarisation) and density differences (clusters); "no strict
  correlation should be assumed between the geometric distance and the mathematical distance".
- On the jazz layout, Euclidean distance against shortest-path distance gave R² = 0.167, and
  against mean commute time R² = 0.0025 (Fig. 10 caption).
- k-means on positions matched Louvain well on the karate club and poorly on the jazz network,
  which is polarised rather than clustered (Fig. 12, qualitative).
- Community structure is often degenerate (citing Calatayud 2019, Peixoto): many partitions are
  equally valid; a layout's blurry regions may be "more correct than a precise partitioning".
- Even a 4-clique cannot be drawn with equal distances (Fig. 9): distortion is unavoidable.

**Limits.** Argument by example from the authors' practice; no participants; one main network.
The quality metrics are exploratory and the authors call both attempts partial failures. The
claim that ambiguity is an asset is a position, not a finding.

**Takeaways for Everygraph.**
- *Bubbles make every partition look crisp.* A force layout shows fuzzy density; nested discs
  show sharp, closed outlines whether the partition is strong or degenerate. The essay's point
  predicts the main overclaim of a bubbles map: readers take outlines as facts. m5-12 already
  plans a shuffle baseline for modularity per level and to mark weak levels "in the map's
  metadata and in the viewer". The evidence here argues that the viewer mark must be visible on
  the outlines (e.g. lighter or dashed outlines for weak levels), not only in the "About" panel.
  Cost: a style token. Test: show strong and weak levels with and without the mark; ask "are
  these real groups?".
- *Distance is not a measure.* Supports D17's own statement; the jazz R² = 0.167 is one more
  data point that layout distance and graph distance diverge even for a good force layout.
- *The essay's quality metric (Noack's normalised edge length) is r4-maps' territory.*

**Safe claims and do-not-claim.** Safe: "practitioners of visual network analysis read
clusters, centres and bridges from force layouts and warn that distances are not measures".
Do not cite it as evidence of what readers actually perceive: there is no study.

**Citation leads.** Calatayud et al. 2019 (solution landscape of community detection);
Rieder & Röhle 2017 (Gephi users without understanding); Grandjean & Jacomy 2019.

**Decision proposed.** adopt (as the argument for visible weak-level marking in m5-12).

## viegas-2007-manyeyes

```yaml
title: "Many Eyes: A Site for Visualization at Internet Scale"
authors: Fernanda B. Viégas, Martin Wattenberg, Frank van Ham, Jesse Kriss, Matt McKeon
year: 2007
venue: IEEE TVCG 13(6):1121–1128 (InfoVis 2007)
doi: 10.1109/TVCG.2007.70577
record: crossref:10.1109/tvcg.2007.70577
fulltext: https://research.tue.nl/p/file/document/3080757/Metis225961.pdf (TU/e repository, publisher's PDF)
local: /home/tux/graphlab/papers/r10-users/2007-viegas-manyeyes.pdf sha256:72652e1a4944c7933b032aa02b1e8a0c57a899db681e1f289a89efe352852c61
read: full
read_parts: [§1–7, Table 1, Table 2, Figs. 1–4]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [rahman-2025-annotations]
```

**Problem and contract.** A public web site where anyone uploads a table or text, makes an
interactive visualization, and discusses it. The aim is "scale the audience", not the
data. It is a design paper with a usage report of the first two months. There is no
controlled study.

**How it works.** Data model: one table of typed columns (text or numeric) or free text,
with user metadata (required title, source, description) (§3.1). Data sets are immutable:
an edit could invalidate visualizations and the comments on them (§3.3). Each data set,
visualization and comment has a fixed URL (§2). Sharing and pointing (§5.1.2):
- A new visualization's default view becomes a bookmark.
- When a user writes a comment, they can attach a "snapshot": a new unique URL that holds
  the state of the visualization (filtering, navigation, encoding parameters).
- A comment shows a thumbnail of its state; a click on it sets the live visualization to
  that state (Fig. 4).
- "Annotation" is a selection highlight (shift or control click) saved with the comment.
  In the network diagram a selected node also highlights its edges (§5.1.2).
- Off-site: every bookmark has its own URL; a "blog this" button gives HTML with a static
  image and a link back (§5.2). RSS feeds for new items and for comments on one item.
Graph component: force-directed layout in a zoomable view, "graphs up to a thousand
nodes in a couple of seconds"; input is an edge table `{From: T, To: T}` (§4.1.3,
Table 1).

**Results, with their conditions.** First two months after the 23 January 2007 launch
(§6). All counts are the authors' log figures; no method of counting is given.
- About 400,000 non-robot page views, 100,000 sessions, 1,463 registered users.
- About 2,100 data sets, 1,700 visualizations, about 450 comments. About 90% of comments
  are on visualizations, not data sets.
- 42% of registered users uploaded at least one data set; 29% made at least one
  visualization; 625 uploaded, 425 made a visualization, 113 left a comment. So about 8%
  of registered users commented, and there was about one comment per four
  visualizations (my arithmetic from §6).
- Of uploaders, 63% gave a source and 40% a source URL, with no requirement (§6).
- Table 2 (share of visualizations by type, lab members excluded): bubble chart 15%,
  network diagram 12%, tag cloud 11% (on the site one month), treemap 10%.
- Users "frequently" rearranged graph layouts by hand (§7); no number.
- Users asked to edit data; they uploaded many versions of one file to fix errors (§3.3).
What it does not report: how many comments carried a snapshot or a highlight, how often
snapshot URLs were opened, or any task success. So the paper shows the design exists and
was used a little; it does not show that state-in-comments helped.

**Limits.** Two months, a self-selected public audience, early publicity, counts rounded
("about"). No user study, no comparison. The authors call the annotation scheme
"extremely simple" (§7). The graph component is small (about 1,000 nodes) and the
content is not like Everygraph's large hierarchical maps. 2007 web (Java applets).

**Takeaways for Everygraph.**
1. *URL state is the floor, and a state needs a note.* Many Eyes joined the view state to
   a short text (snapshot plus comment). Everygraph's m5-06 already plans URL state
   (position, zoom, selection, colour mode). Minimal addition: an optional short text in
   the link or in the share dialog, shown in the caption strip when the link opens. Where:
   `plan/issues/m5-06-viewer-ux.md`. Cost: small (one URL field, one caption line).
   Risk: a long note in a URL; a note can name people. Alternative: no note; the sharer
   writes context in the chat message that carries the link (what most users do anyway).
2. *Immutability keeps pointers valid.* Many Eyes froze data sets so comments and
   bookmarks stay true. An Everygraph link with a region id is only valid for the same
   map. `docs/spec/egmap.md` § 2.2 holds no map or graph identity, so a viewer cannot
   tell a stale link from a good one. Minimal fix: a short content hash of the `.egmap`
   in the URL state; the viewer warns when it differs. Cost: one hash at export, one
   check at load. Privacy: a hash of the `.egmap` itself reveals nothing beyond the file;
   do not use the `.eg` graph identity for a summary map (it lets anyone with a candidate
   graph confirm the source, see soilandreyes-2022-rocrate).
3. *Static image plus link.* "Blog this" equals m5-06's PNG/SVG export with caption.
   Add the link (or the map name and date) to the caption, so the image points back.
4. *Selection highlight as annotation.* The cheapest "annotation" is a saved selection.
   For Everygraph that is selection in the URL state; it needs nothing more for 0.1.
Cheapest falsifiable test: in the m5-06 five-person session, one person must point a
colleague to one region and one link. Compare link only vs link with a one-line note.
Measure whether the receiver finds the right region and states the point within one
minute. If link only succeeds for 5 of 5, the note is not needed for 0.1.

**Safe claims and do-not-claim.** Safe: "Many Eyes shared view state through unique URLs
attached to comments and froze data sets so comments stay valid (§3.3, §5.1.2)." Safe:
"In two months about 450 comments were posted on about 1,700 visualizations (§6)." Do not
claim that bookmarks or annotations improved collaboration or understanding: no such
measure exists in the paper. Do not claim graph users needed these features.

**Citation leads.** Heer, Viégas, Wattenberg, "Voyagers and Voyeurs" (CHI 2007, sense.us;
view sharing, threaded comments, with usage data). Wattenberg and Kriss 2006 (social
data analysis). Later Many Eyes usage studies (Danis et al.) are worth a search.

**Decision proposed.** adopt (URL state with an optional note and a map hash, inside
m5-06); reject comment threads for 0.1 (they need a server; § 8 non-goals).

## vigo-2013-benchmarking

```yaml
title: "Benchmarking web accessibility evaluation tools: measuring the harm of sole reliance on automated tests"
authors: Markel Vigo, Justin Brown, Vivienne Conway
year: 2013
venue: W4A '13 (10th International Cross-Disciplinary Conference on Web Accessibility), Article 1, pp. 1-10
doi: 10.1145/2461121.2461124
record: crossref:10.1145/2461121.2461124 (openalex:W2059464277, closed access)
fulltext: none legal found; abstract read at https://ro.ecu.edu.au/ecuworks2013/236/ (Edith Cowan University repository, metadata only)
local: none
read: abstract
read_parts: [Abstract (ECU repository record)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** How much of WCAG 2.0 conformance do automated tools
check, how much do they find, and how often are they wrong? Six tools (AChecker,
SortSite, Total Validator, TAW, Deque, AMP) on nine pages, compared with expert
evaluation (abstract; tool names from secondary listings, not verified).

**How it works.** Not read. The abstract defines three measures: coverage (share of
success criteria a tool tests), completeness (share of true violations found) and
correctness (share of reports that are true).

**Results, with their conditions.** From the abstract only: coverage is at most 50%
of success criteria; completeness ranges from 14% to 38%; the tools with higher
completeness have lower correctness (66-71%). The authors summarize: relying only
on automated tests means 1 of 2 success criteria is not analysed and, of those
analysed, about 4 of 10 violations are caught. Table values seen in a search-engine
excerpt are not used here: not read in the paper.

**Limits.** 2013 tools and WCAG 2.0; nine pages; the expert ground truth and its
agreement are not known to this reader. Tools have changed since (axe-core did not
exist in its current form).

**Takeaways for Everygraph.** Same direction as deque-2021-coverage from an
independent academic source: automated tools miss most violations and some report
false ones. For m5-11 this supports custom probes plus a hand audit. It does not
give a current figure for axe-core.

**Safe claims and do-not-claim.** Safe: "an academic benchmark found automated
tools covered at most half of WCAG 2.0 criteria and found 14-38% of violations
(Vigo et al. 2013, abstract)." Do not quote it as a figure for today's axe-core.

**Citation leads.** Power et al. CHI 2012 (guidelines are half the story);
Brajnik's work on evaluation methods; Frazao and Duarte W4A 2020 "Comparing
accessibility evaluation plug-ins" (10.1145/3371300.3383346); pool-2023-metatesting.

**Decision proposed.** monitor; full text in missing-a11y.md (medium priority). It
would sharpen, not change, the decision taken on deque-2021-coverage.

## w3c-2023-wcag22

```yaml
title: Web Content Accessibility Guidelines (WCAG) 2.2
authors: W3C Accessibility Guidelines Working Group
year: 2023
venue: W3C Recommendation (first published 5 October 2023; edition read dated 12 December 2024)
doi: none
record: w3c:TR/WCAG22 (standard; no scholarly record)
fulltext: https://www.w3.org/TR/WCAG22/
local: /home/tux/graphlab/papers/r10-users/w3c/wcag22.html sha256:6e3c5fe397257cae509a2fb4752b73062cf8cbeb92c2cec618989b17e4cf7057 (text: w3c/wcag22.txt)
read: full
read_parts: [SC 1.4.1, 1.4.3, 1.4.4, 1.4.5, 1.4.10, 1.4.11, 2.1.2, 2.1.4, 2.3.3, 2.4.7, 2.4.11, 2.5.1, 2.5.7, 2.5.8, 4.1.1 (removed), 4.1.3; § 5 Conformance (start); glossary: image of text, text, status message]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [deque-2021-coverage, wang-2024-lowvision, sechayk-2026-oncursor, angerbauer-2022-cvd]
```

**Problem and contract.** The normative text of the criteria that
`plan/issues/m5-11-perf-accessibility.md`, `docs/research/sota-human-factors.md`
(challenge 5) and `design/preview/style/foundations.html` § 9 cite. Kind: standard.
What each one requires, word for word where it matters.

**How it works (the criteria, as written).**
- 1.4.1 Use of Color (A): colour is not the only visual means of conveying
  information, indicating an action, prompting a response or distinguishing an
  element.
- 1.4.3 Contrast (Minimum) (AA): text and images of text at least 4.5:1, large
  text 3:1. Exception "Incidental": text that is "part of a picture that contains
  significant other visual content" has no contrast requirement.
- 1.4.4 Resize Text (AA): text resizes to 200% without assistive technology and
  without loss. The glossary defines "text" as characters that "can be
  programmatically determined".
- 1.4.10 Reflow (AA): no two-dimensional scrolling at 320 CSS px width, "except for
  parts of the content which require two-dimensional layout"; Note 2 names "maps
  and diagrams" and "interfaces where it is necessary to keep toolbars in view".
- 1.4.11 Non-text Contrast (AA): 3:1 against adjacent colours for (a) visual
  information needed to identify UI components and states, (b) "parts of graphics
  required to understand the content", except when a particular presentation is
  essential.
- 2.1.2 No Keyboard Trap (A): focus can leave any component by keyboard; if this
  needs more than arrows, Tab or standard exit keys, the user is told how.
- 2.1.4 Character Key Shortcuts (A): a single-character shortcut can be turned off,
  remapped to include a modifier, or is active only when its component has focus.
- 2.3.3 Animation from Interactions: **Level AAA**. Motion animation triggered by
  interaction can be disabled, unless essential.
- 2.4.7 Focus Visible (AA); 2.4.11 Focus Not Obscured (Minimum) (AA, new in 2.2):
  the focused component is not entirely hidden by author content.
- 2.5.7 Dragging Movements (AA, new): every dragging function works with a single
  pointer without dragging, unless dragging is essential.
- 2.5.8 Target Size (Minimum) (AA, new): 24 by 24 CSS px, or spacing so that 24 px
  circles do not intersect; exceptions: equivalent control, inline, user agent,
  essential.
- 4.1.3 Status Messages (AA): status messages (glossary: results of an action,
  waiting state, progress, errors) can be programmatically determined through role
  or properties so that assistive technology presents them without moving focus.
- 4.1.1 Parsing: "Obsolete and removed" in 2.2.
- Conformance (§ 5.2): a page conforms at AA only if it satisfies all A and AA
  criteria, or provides a conforming alternate version.

**Results, with their conditions.** Not applicable (standard). Read against the
plan, five points:
1. m5-11 lists 2.3.3 in "A WCAG 2.2 AA checklist". 2.3.3 is AAA. Keeping it is
   fine; calling it AA is wrong.
2. Text and outlines drawn into the canvas map: map labels are text in "a picture
   that contains significant other visual content", so 1.4.3 does not require
   their contrast, and 1.4.4 does not apply because canvas text is not
   programmatically determined. Region outlines and the focus ring do fall under
   1.4.11 (parts of graphics required to understand; state of a component). So
   m5-11's "200% browser zoom scaling the map's text" is a product rule beyond
   WCAG, not a WCAG check.
3. 1.4.10 exempts the map itself; it still applies to the panel, caption strip,
   search and dialogs at 320 px.
4. 2.1.4 allows the document-level `/ + - 0` shortcuts only if they can be turned
   off or remapped, or are active only while the map has focus (already in
   sota-human-factors.md, challenge 3).
5. A WCAG AA claim covers all A and AA criteria of a whole page, including the
   ones no tool tests.

**Limits.** WCAG is written for web content in general. It says nothing on how to
make a zoomable map of millions of marks usable at magnification, nothing on
cognitive load beyond a few criteria, and AA does not include 2.3.3. Conformance
is not usability (see elavsky-2022-chartability on Power et al. 2012).

**Takeaways for Everygraph.**
- m5-11: relabel the list as "WCAG 2.2 AA items and product rules beyond WCAG";
  move 2.3.3 and "map text at 200%" into the product rules. Cost: an edit.
- `design/DECISIONS.md` (new row, or the "Usability, accessibility and hardware
  checks" row): the product states its own figures for the map picture, since WCAG
  does not: map labels at 4.5:1 against the canvas behind them, region outlines and
  selection rings at 3:1. Test: sample pixels in Playwright screenshots.
- m5-06/m5-10: a 2.1.2 test that the notebook widget and the map release focus with
  Tab and Esc.

**Safe claims and do-not-claim.** Safe after the probes pass: "the viewer's HTML
passes axe-core and these listed WCAG 2.2 AA checks." Do not write "WCAG 2.2 AA
conformant" unless every A and AA criterion was checked on every page and state,
by hand where no tool can.

**Citation leads.** Understanding documents for 1.4.11 and 2.5.7 (w3.org/WAI/WCAG22/
Understanding/); WCAG2ICT (applying WCAG to non-web software: relevant to the CLI
and the notebook); W3C low-vision requirements (w3c.github.io/low-vision-a11y-tf/
requirements.html), cited by wang-2024-lowvision; COGA "Making Content Usable".

**Decision proposed.** adopt (as the reference text), with the relabelling and the
product rules above.

## w3c-2026-apg

```yaml
title: "ARIA Authoring Practices Guide: Tree View Pattern; Grid (Interactive Tabular Data and Layout Containers) Pattern"
authors: W3C Web Accessibility Initiative (ARIA Authoring Practices Task Force)
year: 2026
venue: W3C WAI, ARIA Authoring Practices Guide (APG), living document, non-normative
doi: none
record: w3c:WAI/ARIA/apg (no scholarly record; page has no edition date)
fulltext: https://www.w3.org/WAI/ARIA/apg/patterns/treeview/ ; https://www.w3.org/WAI/ARIA/apg/patterns/grid/
local: /home/tux/graphlab/papers/r10-users/w3c/apg-treeview.html sha256:b92a1b1f17d437a869fa6ce0e53f26f1823a2e6149cc56440afca3a635714cac ; /home/tux/graphlab/papers/r10-users/w3c/apg-grid.html sha256:8c1e09e9ddb065dca17c16107825cb1a6707768a5bac40d798b1d6e29b21bb30
read: full
read_parts: [Tree View: About, Terms, Keyboard Interaction, Roles/States/Properties, notes. Grid: About, data grid keys, layout grid keys, focus inside cells, Roles/States/Properties]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** The two widget patterns the earlier review cited for the
map's non-visual route (tree of regions, m5-16) and for "children as a table". The
APG is guidance, not a standard: nothing in it is a WCAG conformance requirement.

**How it works (what the patterns say).**
Tree view:
- Keys (vertical tree): Right opens a closed node, or moves to the first child of
  an open node; Left closes an open node, or moves to the parent; Up/Down move to
  the previous/next visible node without opening or closing; Home/End to the
  first/last visible node; Enter performs the default action. Type-ahead is
  "recommended for all trees, especially for trees with more than 7 root nodes":
  typing a character moves focus to the next node whose name starts with it. `*`
  (optional) expands all siblings.
- Roles: `tree`, `treeitem`, `group`; `aria-expanded` only on parent nodes (end
  nodes must not have it); a label by `aria-labelledby` or `aria-label`.
- "If the complete set of available nodes is not present in the DOM due to dynamic
  loading ... each node has `aria-level`, `aria-setsize`, and `aria-posinset`
  specified."
- Focus and selection are distinct; "selection follows focus" is optional and can
  "severely degrade accessibility" in some cases. `aria-activedescendant` is an
  alternative to moving DOM focus.
Grid:
- A composite widget: one tab stop; arrows move between cells; Page Up/Down,
  Home/End, Ctrl+Home/End. Keys are active once focus is inside the grid.
- In a data grid every cell is focusable or contains one focusable element, since
  screen readers in application mode read only focusable content and labels.
- When rows are loaded dynamically, `aria-rowcount`/`aria-colcount` give the
  totals and `aria-rowindex`/`aria-colindex` the positions. `aria-readonly` only on
  editable grids.

**Results, with their conditions.** None (guidance). The examples are file
directories and small tables; no size limits, no performance notes.

**Limits.** Non-normative; patterns describe expected screen-reader behaviour, which
varies by screen reader and browser (fan-2023-covid § 3.13 saw a visualization
detected by one combination and not another). No user evidence is cited on the
pages.

**Takeaways for Everygraph.**
- m5-16 (the tree route): the lazily built region tree must set `aria-level`,
  `aria-setsize`, `aria-posinset` on every rendered node (the earlier review already
  says so). New: type-ahead is recommended; with more than 7 top regions it applies.
  This clashes with the document-level `/ + - 0` shortcuts only if those stay
  global; scoping them to the map canvas (WCAG 2.1.4, see w3c-2023-wcag22) removes
  the clash. Test: Playwright, focus a treeitem, type a letter, assert focus moved.
- Esc is not part of the tree pattern; "Esc goes up a level" (foundations § 9) is a
  product choice. Left already goes to the parent. Keep Esc for leaving the map
  (2.1.2) and say so in the instructions.
- "Children as a table" (m5-16): if the table is paged or virtualised, use the grid
  or table pattern with `aria-rowcount` = the exact child count, so "row 3 of
  1,204" is announced.

**Safe claims and do-not-claim.** Safe: "the region tree follows the APG tree view
pattern (keys and properties listed)". Do not say APG compliance makes it usable
with a screen reader: that needs screen-reader users (H4 rule in
`design/DECISIONS.md`).

**Citation leads.** APG "Developing a Keyboard Interface" and "Grid and Table
Properties" practices; APG tree examples with computed vs declared properties.

**Decision proposed.** adopt for m5-16's keyboard and ARIA model, with the
type-ahead and row-count additions.

## wall-2019-value

```yaml
title: "A Heuristic Approach to Value-Driven Evaluation of Visualizations"
authors: Emily Wall, Meeshu Agnihotri, Laura Matzen, Kristin Divis, Michael Haass, Alex Endert, John Stasko
year: 2019
venue: IEEE Transactions on Visualization and Computer Graphics 25(1) (IEEE VIS 2018)
doi: 10.1109/TVCG.2018.2865146
record: crossref:10.1109/tvcg.2018.2865146
fulltext: https://www.osti.gov/servlets/purl/1485468 (OSTI accepted manuscript, SAND2018-11898J; scanned, text from OCR, Figs. 5–7 tables partly garbled)
local: /home/tux/graphlab/papers/r10-users/2019-wall-value.pdf sha256:7fe04c7a4d9dfeb799776aba012aa62bf061e6f79b1467922f0c85e83b2bda88
read: full
read_parts: [abstract, §1–10, Figs. 1–3, Fig. 5 (averages), Fig. 7 (heuristic list, as far as OCR allows)]
retrieved: 2026-11-30
area: r10-users
cites: [saraiya-2005-insight, shneiderman-2006-mils, forsell-2010-heuristics]
cited_by: []
```

**Problem and contract.** Stasko's value equation V = T + I + E + C (time, insight,
essence, confidence) was descriptive. The paper turns it into a rating instrument
("ICE-T") that visualization-literate raters fill in after using an interactive
visualization. It targets value, not usability, and does not produce a list of problems
(§9).

**How it works.** Heuristics built in five stages (Fig. 2, §4): literature (17 items),
four brainstorms (70 items), a workshop, affinity diagramming, trial ratings; rephrased
where raters read them differently. Result: 4 components → guidelines → 21 low-level
heuristics (§6.2), each rated 1–7 or N/A; scores averaged up the hierarchy (§5.3).
Assessment (§6): 23 invited, 15 visualization researchers completed (12 male, 3 female;
7–30 years of experience, mean 14). They rated three student-built interactive
visualizations of the same U.S. colleges data, order counterbalanced, plus a 1–4
confidence per rating. No time limit; time spent not recorded (§6.3).

**Results, with their conditions.**
- Mean overall score: Vis B 5.30, Vis A 4.67, Vis C 3.96, matching the course
  instructors' grades and the authors' own ranking (§7.1, Fig. 5). 11 of 15 raters
  scored B highest; 11 scored C lowest.
- Rater-to-group correlation (each rater vs the mean): A r = 0.68, B r = 0.75, C r =
  0.54 (§7.1.1). By component: insight 0.56, time 0.58, confidence 0.55, essence 0.49
  (p = 0.06).
- Power analysis: with mean r = 0.66, α = 0.05, β = 0.20, "five raters would be
  sufficient" (§7.1.2).
- Mean rating confidence 3.22 of 4 (SD 0.70) (§7.3). Raters were sceptical of the method
  in free comments; wanted a persona or task and relative rather than absolute rating
  (§7.4). Raters used N/A inconsistently (§8).

**Limits.** Three visualizations, one dataset, one rater population (experts). The
validation is agreement with course grades of the same three projects (§10, "not a formal
validation"). The rater-to-group correlation includes each rater in the group mean, which
inflates it; the "5 raters" figure is a power calculation for detecting that correlation,
not evidence that 5 raters rank new tools correctly. Simple averaging weights heuristics
unequally (§10). No people other than experts, no comparison with insight-based results
(left as future work, §10).

**Takeaways for Everygraph.**
- Nielsen's ten heuristics check usability; they do not ask whether the map conveys the
  essence of the graph or misleads. ICE-T has items that fit Everygraph's map directly:
  "provides a big-picture perspective", "avoids misleading representations", "helps
  understand data quality", "supports smooth transitions between levels of detail" (Fig. 7).
  Where: m5-06 heuristic pass, and m5-12 (honest map). Cost: a 21-item form per state
  reviewed. Licence: the form is published at visvalue.org (terms not checked).
- Rating by an agent is outside what the paper tested: raters were human vis experts. If
  used with agent raters, treat the scores as formative and report the spread across
  independent runs, as Wall reports rater agreement.
- The paper's own fix applies to m5-06: give raters the intended users and task before
  rating (§8). The m5-06 personas already do this.
- Cheapest test: two independent rating passes over the same viewer build; if the
  per-heuristic scores disagree by more than about one scale point on most items, drop
  the numbers and keep the comments.

**Safe claims and do-not-claim.** Safe: "a 21-item value heuristic set rated by 15 vis
experts ranked three student visualizations in the order the instructors did (Fig. 5)".
Do not claim ICE-T is validated against outcomes, or that five raters suffice in general.

**Citation leads.** Stasko 2014 "Value-driven evaluation of visualizations" (BELIV);
Tarrell et al. 2014 BELIV (heuristic evaluation pitfalls); Zuk & Carpendale 2006;
Amar & Stasko 2005 knowledge precepts; visvalue.org; later uses of ICE-T (forward
citations, 2019–2026).

**Decision proposed.** experiment (add the ICE-T items that concern essence and
misleading representation to the m5-06 heuristic pass, beside Nielsen's ten).

## wang-2019-graphprotector

```yaml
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
```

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

## wang-2023-nlgraph

```yaml
title: "Can Language Models Solve Graph Problems in Natural Language?"
authors: Heng Wang, Shangbin Feng, Tianxing He, Zhaoxuan Tan, Xiaochuang Han, Yulia Tsvetkov
year: 2023
venue: NeurIPS 2023
arxiv: 2305.10037
record: arxiv:2305.10037
fulltext: https://arxiv.org/pdf/2305.10037
local: /home/tux/graphlab/papers/r10-users/2023-wang-nlgraph.pdf sha256:b2ea3c68bea575ee28630810acac7566f8d590e2363840a87a72a315ff3d45dd
read: full
read_parts: [§1–7, Tables 1–5, Fig. 1–5, Limitations, App. D–E captions and text (Tables 6–10, Fig. 6), App. E.2 GPT-4 qualitative tables skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [fatemi-2024-talklikeagraph, tang-2025-grapharena, li-2024-prograph, jin-2024-llmgraphsurvey]
```

**Problem and contract.** Can an LLM solve graph problems when the graph is written as text
in the prompt? No tools, no code. Eight tasks: connectivity, cycle, topological sort,
shortest path, maximum flow, bipartite matching, Hamilton path, one GNN layer.

**How it works.** Random graphs (G(n,p)); easy/medium/hard by size: e.g. connectivity n 5–10,
11–25, 26–35 (Table 1). 5,902 problems in the standard set (used), 29,370 in the extended
set. Answers are checked by a program (validity, optimality) with partial credit for path,
flow and GNN. Main model text-davinci-003; code-davinci-002 in App. E.1; GPT-3.5-turbo and
GPT-4 only on 19 hand-picked problems, qualitatively (App. E.2). Prompting: zero-shot,
few-shot, CoT, zero-shot CoT, least-to-most, self-consistency; plus their "build-a-graph"
and "algorithmic" instructions.

**Results, with their conditions.**
- Accuracy falls with graph size even on simple tasks (Table 2, CoT): connectivity 94.3%
  (easy) → 82.2% (medium) → 77.2% (hard, 26–35 nodes); cycle 84.7 → 63.3 → 53.3 (random =
  50); shortest path exact match 63.9% easy, 29.5% hard.
- Shortest-path accuracy drops as the number of nodes on the optimal path grows (App. D,
  Fig. 6).
- Hard tasks are near zero: topological sort and max flow with CoT are in single digits on
  hard sets (Fig. 2); GNN simulation exact accuracy 31% at best (Table 3).
- Spurious cues: on connectivity, chains (connected nodes of degree 1) and cliques (busy
  nodes not connected) drop accuracy by 23.6 and 7.4 points on average, up to 44.5
  (Table 4). The model counts mentions instead of finding paths.
- Few-shot exemplars do not help on Hamilton path or matching, and more exemplars do not
  help (Fig. 3–4). Build-a-graph and algorithmic prompts add 3.07–16.85 points on cycle and
  shortest path only (Table 5).
- GPT-4: "still far from being a robust reasoner" (App. E.2; 19 cases, no rate).

**Limits.** 2023 models, mostly one model. Graphs of at most 35 nodes. Standard set only
"due to monetary costs". No tool or code condition, so it cannot say how much tools help.
GPT-4 not measured quantitatively.

**Takeaways for Everygraph.**
- Even at 26–35 nodes, a text-only graph gives wrong connectivity about one time in five
  (Table 2). An agent must never be handed an edge list and asked to reason on it.
  m9-02's tools must answer reachability, paths and counts themselves. Where: m9-02 scope
  (already "shortest path", add an explicit "are A and B connected" with yes/no and the
  path length). Cost small.
- The chain/clique result says LLMs read "frequently mentioned" as "central/connected". A
  tool returning a truncated neighbour list invites the same error. Every list result needs
  "shown X of Y" and an explicit note that absence from the list means "not shown", not
  "not connected". Test: an evaluation question whose answer depends on an omitted row.
- Do not rely on prompt tricks in docs ("think step by step about the graph"); the gains
  are small and vanish on harder tasks (Table 5).

**Safe claims and do-not-claim.** Safe: "with the graph as text, text-davinci-003's
connectivity accuracy fell from 94% to 77% as graphs grew from 5–10 to 26–35 nodes, and
models relied on spurious cues (Wang et al. 2023, Tables 2 and 4)". Do not claim these
numbers for current models.

**Citation leads.** GraphArena and ProGraph (2024) as follow-ups with code/tool conditions;
GraphQA (Fatemi); GPT4Graph (Guo et al. 2023, arXiv 2305.15066); Graph-ToolFormer (Zhang
2023, arXiv 2304.11116).

**Decision proposed.** adopt (as evidence for exact tools and "shown X of Y"; do not quote
its numbers for 2026 models).

## wang-2024-lowvision

```yaml
title: How Do Low-Vision Individuals Experience Information Visualization?
authors: Yanan Wang, Yuhang Zhao, Yea-Seul Kim
year: 2024
venue: CHI '24, 15 pages
doi: 10.1145/3613904.3642188
record: crossref:10.1145/3613904.3642188
fulltext: https://pages.cs.wisc.edu/~yeaseulkim/assets/papers/2024_low-vision.pdf (author page; CC BY 4.0)
local: /home/tux/graphlab/papers/r10-users/2024-wang-lowvision.pdf sha256:d9f836093dcb2ed324d92b589f9d9fd8d8b081ee84e9b4152de9f4413309bd58
read: full
read_parts: [Abstract, §1-6, Table 1, Figs. 1-12 (captions)]
retrieved: 2026-11-30
area: r10-users
cites: [szpiro-2016-lowvision, angerbauer-2022-cvd, elavsky-2022-chartability, kim-2021-designspace, sharif-2021-screenreader, lundgard-2022-fourlevel, zong-2022-screenreader]
cited_by: [sechayk-2026-oncursor]
```

**Problem and contract.** Accessible-visualization research targets screen-reader
users; people who use their remaining vision are overlooked. How do low-vision
people read charts with their own assistive technology? Found by this cluster's
search; it is the strongest primary source on the magnification need.

**How it works.** Contextual inquiry over Zoom, about 70 minutes each (M = 72.4)
(§4.1). 11 legally blind low-vision adults (3 women, 8 men, 25-78 years), chosen at
random from 48 survey respondents until themes saturated; acuity 20/150 to 20/800;
fields from full to 2 degrees; 8 with light sensitivity, 5 with colour blindness
(Table 1, §4.5.1). 12 real charts from news and government sites (bar, pie, line,
scatter/bubble); each participant saw 3, explored freely, then did 3 analytic tasks
per chart (Amar et al. taxonomy) (§4.2-4.3). Thematic analysis: 15 themes, 215 codes
(§4.4).

**Results, with their conditions** (qualitative, n = 11).
- All 11 used screen magnifiers or zoom daily; 6 also used screen readers; 3 used
  very large monitors; 3 used colour filters (§4.5.2).
- The default magnification for general use was not right for charts; users wanted
  to change zoom per task with one key (§4.5.5).
- Building an overview was the hardest step: under magnification the chart did not
  fit; users scanned edges or quadrants, counted elements, and still missed corners;
  some wanted the chart smaller (§4.5.4).
- Users memorized legends, positions and patterns to avoid panning back (§4.5.4).
- Colour inversion and dark-mode tools gave inconsistent results; one inverted
  chart came out light grey on light background, another broke the legend
  colours (Figs. 8-9, §4.5.5).
- Screen reader and magnifier "compete" for focus (§4.5.5).
- All participants complained about thin, light, sparse grid lines and ticks.
  The authors compute that a common "helpful" grid line (black at alpha 0.2 on
  white) is 1.6:1 and ggplot2's default 1.3:1, against WCAG 1.4.11's 3:1 (§5.1).
- Low contrast between marks and background, not hue, caused most "colour"
  problems; small size and closeness lowered perceived contrast further (§4.5.6,
  §5.1). Thin leader lines were missed even when they met contrast rules, because
  users did not expect them (§5.1).
- Legend, axes, units and other data points fall outside the zoomed view (§5.1).
- Bar and pie charts were easier than scatterplots; sorted data helped; an axis on
  the right was not found (§4.5.6). Users read labels, not angles or lengths (§5.1).
- Proposed tool goals (§5.3): learn the user's condition; support an overview that
  fits the zoom; show context (axes, units) near the focus; re-render to enforce
  guidelines; place important marks in the usable field.

**Limits.** 11 people, remote, simple chart types; the authors name network diagrams
as untested (§5.4). No performance measures. Visual functions are confounded and
self-reported.

**Takeaways for Everygraph.**
- A user need the plan does not name: magnification. The viewer is a zoomable map
  that people will also magnify with the OS. Under OS magnification the caption
  strip, breadcrumb and legend (top or bottom edges) leave the view. Proposal for
  m5-06: the focused region's name, level, count and "shown X of Y" also appear
  next to the focus (a compact label or the inspection panel docked by the
  selection), and the breadcrumb is reachable by one key. Test: Playwright at
  400% page zoom and a 640 × 360 viewport; assert the focused region's name and
  count are on screen.
- Region outlines (1.5 px at 12%/5% tint on a dark canvas) look like the thin,
  light grid lines users missed here. Product rule in m5-11: outlines and the
  selection ring ≥ 3:1 against the canvas and the fill, and ≥ 2 px at the default
  zoom. Test by pixel sampling.
- Dark canvas only: good for light sensitivity, but OS inversion turns it light and
  may break the palette; Windows forced colours does not reach WebGL. Test with
  Playwright `forcedColors: 'active'` and `colorScheme: 'light'`; record what
  breaks; decide in DECISIONS whether the canvas follows `prefers-contrast` and
  `forced-colors` (for example, a high-contrast palette with thicker outlines).
- The agent-driven session cannot represent this: it sees full screenshots, not a
  2-degree field at 500%. A session can only emulate it by cropping screenshots
  around the pointer; that is a heuristic, not evidence.

**Safe claims and do-not-claim.** Safe: "low-vision users read charts through
magnification and lose context outside the view (Wang et al. 2024, n = 11)." Do not
claim the map supports low-vision users before a session with them.

**Citation leads.** Prakash et al. ASSETS 2024 (low-vision bar-chart perception) and
TVCG 2025 GraphLite (smartphones); Alcaraz-Martinez et al. (WCAG vs non-WCAG charts
with low-vision users); Theofanos and Redish (magnifiers miss context); W3C
low-vision requirements; Zhao et al. (head-mounted enhancement).

**Decision proposed.** adopt: add magnification and forced colours to the m5-11 list
and the m5-06 design; experiment with focus-adjacent context.

## wang-2025-misportray

```yaml
title: Large language models that replace human participants can harmfully misportray and flatten identity groups
authors: Angelina Wang, Jamie Morgenstern, John P. Dickerson
year: 2025
venue: Nature Machine Intelligence
doi: 10.1038/s42256-025-00986-z
arxiv: 2402.01908
record: openalex:W4407662298
fulltext: https://arxiv.org/pdf/2402.01908 (v3, 2025-02-03)
local: /home/tux/graphlab/papers/r10-users/2025-wang-misportray.pdf sha256:7fa673a8adbc49ddd822a3508fde25424ff04417e38b9f266cf7fc7fa5635d5d
read: full
read_parts: [abstract, introduction, misportrayal results and Fig. 3, flattening results and Fig. 4–5, essentialization, methods summary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** Can LLMs prompted with a demographic identity stand in for
participants of that identity?

**How it works.** Four LLMs answer nine questions while prompted as one of 16 identities
(race, gender, age, and disability, including "impaired vision: blind, low vision,
colorblind"). Their answers are compared with answers from 3,200 human participants who
hold the identity (in-group) and with humans asked to imitate it (out-group imitation),
over six similarity metrics. Diversity of answers is compared too.

**Results, with their conditions.**
- *Misportrayal.* On the identity-contingent questions (R1), the persona "person with
  impaired vision" was significantly more like out-group imitations than like in-group
  answers in 18 of 24 metric × model comparisons; on R2, 27 of 48. Similar for non-binary
  people and others (results section, Fig. 3). The authors link this to groups that are
  often talked about by outsiders.
- *Flattening.* LLM answers are less diverse than human in-group answers; raising the
  temperature to 1.4 made GPT-4 incoherent before semantic diversity reached the human
  level (Fig. 4–5).
- Inference-time fixes (identity-coded names instead of labels, higher temperature) reduce
  but do not remove the effects.

**Limits.** Survey-style text questions, not interface tasks; US participants; 2023–2024
models.

**Takeaways for Everygraph.**
- An agent briefed "as a screen-reader user" is the kind of persona this study measured as
  closer to an outsider's imitation than to blind people's own answers. For m5-16 the
  agent session is valid only as an operability check of the keyboard and accessibility
  tree; it must not be briefed or reported as representing blind users. Where: m5-16 text,
  `design/DECISIONS.md` "Usability, accessibility and hardware checks". Cost: wording only.
- m5-06 briefs each agent "as one of the target personas". Personas will make answers
  look varied while flattening them; report per-task findings, not per-persona
  differences.

**Safe claims and do-not-claim.** Safe: "LLM personas of people with impaired vision
answered more like outsiders imitating them than like the group itself (Wang et al.
2025)". Do not claim it measured interface use.

**Citation leads.** Santurkar et al. 2023; Argyle 2023; disability-simulation critiques
cited in the paper (Nario-Redmond et al. 2017).

**Decision proposed.** adopt (wording of m5-06 and m5-16 agent sessions).

## wattenberg-2016-tsne

```yaml
title: How to use t-SNE effectively
authors: Martin Wattenberg, Fernanda Viégas, Ian Johnson
year: 2016
venue: Distill 1(10)
doi: 10.23915/distill.00002
record: openalex:W2542768043
fulltext: https://distill.pub/2016/misread-tsne/ (CC BY 2.0)
local: /home/tux/graphlab/papers/r10-users/2016-wattenberg-tsne.html sha256:fc0fc797b11ef2bd4cf74aeeb296a07f74bb91b557b4b8ec0af5df75ce441c7d (HTML, text extracted to txt/2016-wattenberg-tsne.txt; interactive figures not run)
read: full
read_parts: [all text sections 1–6, conclusion; figures seen only as described in the text]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [hograefer-2020-maplike]
```

**Problem and contract.** An explanatory essay on misreading t-SNE plots, using synthetic data
with known structure. No user study.

**How it works.** Runs of t-SNE (tsnejs) on Gaussians, lines, nested clusters, knots, at
several perplexities and step counts; the reader compares the plot with the known truth.

**Results, with their conditions.**
- Hyperparameters change the picture; runs stopped early give "pinched" shapes (§1).
- "Cluster sizes in a t-SNE plot mean nothing": clusters 10× apart in spread look the same size
  (§2).
- "Distances between well-separated clusters … may mean nothing"; no single perplexity shows
  global geometry when cluster sizes differ (§3).
- Random noise can look clustered at low perplexity (§4).
- Topology may need several plots; some runs break a knot into pieces (§6).

**Limits.** About t-SNE only; illustrative, not measured; no readers tested.

**Takeaways for Everygraph.**
- *Everygraph's map avoids two of the six traps by construction*: disc area is exact (count),
  and the layout is deterministic (D17). It shares the third: distance between top regions
  means little (D17's own measurement). The caption should say both what is exact (area,
  nesting, counts) and what is not (distance between unrelated regions). Saying what is exact
  is a cheap way to earn calibrated trust.
- *Determinism is not stability.* One deterministic picture hides how much the picture would
  change under a different but equivalent input (node order, a seed in Leiden). The essay's
  practice — look at several runs — maps onto a metamorphic check (mcnutt-2020-mirages): permute
  node ids, recompute, compare sibling placement. Where: an issue under `plan/issues/` (lab
  experiment, small). Test: rank correlation of sibling positions across 5 permutations on lj.
- *"Noise can look like clusters"* is the visual form of the resolution-limit and
  random-graph-communities point m5-12 already plans for the docs.

**Safe claims and do-not-claim.** Safe: "for t-SNE, cluster sizes and between-cluster distances
can be meaningless". Do not transfer to Everygraph's disc packing without measuring (area there
is exact by design).

**Citation leads.** Kobak & Berens 2019 (art of using t-SNE); McInnes UMAP docs on
interpretation; Chari & Pachter 2023 ("specious art" of single-cell embeddings).

**Decision proposed.** adopt (caption wording: list what is exact; plus a permutation-stability
lab check).

## wu-2021-idd

```yaml
title: Understanding Data Accessibility for People with Intellectual and Developmental Disabilities
authors: Keke Wu, Emma Petersen, Tahmina Ahmad, David Burlinson, Shea Tanis, Danielle Albers Szafir
year: 2021
venue: CHI '21, Article 606, 16 pages
doi: 10.1145/3411764.3445743
record: crossref:10.1145/3411764.3445743
fulltext: https://stateofthestates.ku.edu/sites/stateofthestates/files/2023-03/CHI-Paper.pdf (copy hosted by the State of the States project site, ku.edu)
local: /home/tux/graphlab/papers/r10-users/2021-wu-idd.pdf sha256:cdc98fadb1aadcbefe753f29ea5a12efaa76e1b3d7efb0fc64b5f92189a8a3e6
read: full
read_parts: [Abstract, §1-6.1, Table 1, Figs. 1-5 (captions)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: [elavsky-2022-chartability, angerbauer-2022-cvd, sechayk-2026-oncursor]
```

**Problem and contract.** Do visualization guidelines made with neurotypical
participants hold for people with intellectual and developmental disabilities
(IDD)? Three factors: chart type, embellishment (abstract, chart junk, icons),
continuity (continuous vs discrete marks). Scope: simple charts of self-advocacy
data, not interactive or network views.

**How it works.** Remote, moderated Zoom sessions (§4.3). 34 participants, 12 with
IDD (6 intellectual disability, 6 autism), 22 without, ages mean 30.3 (§4.4).
Stimuli: D3 charts 900 × 550 px; time series (bar, line; 18 points) and
proportions (pie, stacked bar, treemap; 5 categories) × 3 embellishments × 2
continuities, each for two tasks (§4.1). Tasks with 2-3 answer options, set with
practitioners to avoid frustration: extrema, trend, value interval, comparison
(§4.2). Synthetic data with tuned difficulty (§4.2.1). 15 tutorial items with
feedback. Interviews between blocks (hierarchical preference questions). GLiMs
per task with ability level and design factors; 95% bootstrapped CIs (§5,
Table 1). $10 gift card.

**Results, with their conditions** (Table 1, Figs. 3-5).
- People with IDD were above chance on all tasks; ability level was significant in
  all eight models.
- Chart type, value estimation: with IDD, stacked bars 54.2% ± 10.2% vs pie 25.0% ±
  10.3% (χ²(5,32) = 10.264, p < .006); pie was below chance. Non-disabled
  participants showed no chart-type effect. Overall, bars beat lines for extrema
  (90.3% vs 80.6%) (§5.1).
- Embellishment: icons sped up trend judgments (11.6 s vs 14.6 s chart junk and
  14.7 s abstract) but widened the extrema accuracy gap (IDD 81.3% vs control
  98.9%) (§5.2). Autistic participants tended to prefer abstract marks;
  participants with intellectual disability liked embellishment (qualitative).
- Continuity: discrete marks raised extrema accuracy for IDD from 79.2% to 91.7%
  and made trend detection about 20% faster (21.1 s to 16.8 s); control unchanged
  (§5.3).
- Guidelines (§6): avoid pie charts; use familiar metaphors (stairs, pizza);
  manage visual complexity; use discrete encodings for axis-aligned charts. The
  designs that helped IDD did not hurt the control group.

**Limits.** 12 participants with IDD, two diagnoses pooled, recruited through a
self-advocacy network; no correction for the many tests in Table 1 (the paper
notes some p values only as marginal); 2-3 answer options make chance high
(33-50%); synthetic data; static charts; no interaction, no zoom, no hierarchy.
Authors state that no design fits all and that sample size prevents analysis of
individual differences (§6.1).

**Takeaways for Everygraph.**
- The plan has no item for cognitive access. The DECISIONS row checks with
  Nielsen's heuristics and an LLM agent; neither represents people with IDD, and
  this paper shows their results differ from non-disabled baselines in ways an
  agent would not predict (pie below chance, icons helping speed but hurting
  accuracy).
- What transfers is general and cheap: plain-language captions (m5-12's caption
  strip), exact counts as numbers next to areas (the map already labels counts),
  discrete and labelled rather than area-only quantities, few simultaneous
  encodings. Where: `design/DECISIONS.md` as a rule for the caption strip and the
  inspection panel; Chartability's Understandable and Assistive items as the
  check. Cost: wording review. Risk: low.
- Not transferable: any effect size to a zoomable network map. Nobody has tested
  people with IDD on node-link or nested-region maps (none found in this cluster).

**Safe claims and do-not-claim.** Safe: "we follow plain-language and
label-the-number rules suggested for cognitive access (Wu et al. 2021)." Do not
claim the viewer is usable by people with cognitive disabilities: no such test is
planned, and the evidence base is 12 people on simple charts.

**Citation leads.** Wu et al. 2023 "Data, data, everywhere" (arXiv 2303.05655);
Wu et al. ASSETS 2024 "Our stories, our data" (arXiv 2408.16072); arXiv 2309.12194
(cognitively accessible visualizations); arXiv 2608.17039 "What cognitive
accessibility reveals about data visualization" (2026); W3C COGA "Cognitive
Accessibility User Research"; Haroz et al. ISOTYPE (working memory).

**Decision proposed.** defer the claim, adopt the cheap rules: the plan should say
plainly that cognitive access is not evaluated in 0.1.

## xu-2020-provenancesurvey

```yaml
title: "Survey on the Analysis of User Interactions and Visualization Provenance"
authors: Kai Xu, Alvitta Ottley, Conny Walchshofer, Marc Streit, Remco Chang, John Wenskovitch
year: 2020
venue: EuroVis 2020 STAR (Computer Graphics Forum 39(3):757–783)
doi: 10.1111/cgf.14035
record: crossref:10.1111/cgf.14035
fulltext: https://osf.io/jux76/download (OSF author copy)
local: /home/tux/graphlab/papers/r10-users/2020-xu-provenancesurvey.pdf sha256:3749e848d96104b6bc23c72835aaa98f7495680dd047a74aad021b3a1d563a98
read: full
read_parts: [§1–11, Fig. 1–2, Table 1 (paper list; tag cells not recoverable from text), references skimmed for leads; Fig. 3–4 per-category counts garbled in the text extraction]
retrieved: 2026-11-30
area: r10-users
cites: [ragan-2016-provenance, gratzl-2016-clue, shrinivasan-2008-aruvi, callahan-2006-vistrails]
cited_by: []
```

**Problem and contract.** A state-of-the-art report on *analysis* of interaction and
provenance data in visualization, organised as WHY (goals), WHAT (encodings), HOW
(analysis methods). Scope is narrow by design: only work that does "meta-analysis" (Ragan's
sixth purpose) on logs from many users or long series from one user (§3). Plain recording
and sharing, collaborative sensemaking without log analysis, and undo/redo ("the most
simplistic cases", §8) are out of scope. So the survey says little about recall, action
recovery or presentation, which are Everygraph's real questions.

**How it works.** Systematic screening of 4 journals and 5 venues, 2009–2019 (§4.1), plus
known work and the Dagstuhl 18462 report. Three tagging rounds after Beck et al. (§4.2):
266 candidate papers, 105 kept (§4.2, Table 1). Two authors coded each venue they were not
first assigned to; disagreements were discussed; no agreement statistic is given.
- WHY (§6): understanding the user; evaluation of systems and algorithms; adaptive
  systems; model steering; replication, verification and re-application; report
  generation and storytelling.
- WHAT (§7): sequence (interaction type, application state, user state, taxonomy-based,
  image space, temporal signal), grammar (logic rules, scripts, specifications), model,
  graph (entity/concept graphs, history graphs).
- HOW (§8): classification, pattern analysis, probabilistic models, program synthesis,
  interactive visual analysis.

**Results, with their conditions.** What is shown to work, as reported (all second-hand;
the survey runs no study and does not grade evidence):
- Recall: Ragan, Goodall, Tung 2015 found a visual history aid gave "a substantial
  benefit" to memory of the process (§8.4); Chen et al. 2014 reported better recall of the
  chronological states with their parametric model (§8.4). No effect sizes are given.
- Understanding the user: Dou et al. 2009 recovered parts of analysts' findings and
  strategies from logs (§6.1); classification of users from low-level mouse data (§7.1.1).
- Adaptive systems: Battle et al. ForeCache, provenance-aware prefetching "improved system
  latency by 430%" (§6.3). Only system-side numbers appear in the survey.
- Replication / re-application: described by systems (VisTrails, Wrangler, KnowledgePearls,
  §6.5), not by evaluations.
- Interview evidence: Madanagopal, Ragan, Benjamin 2019 found provenance needs change during
  the analysis and with the analyst's role (§8.4).
- Open problems the authors state:
  - Inferring high-level provenance (tasks, insight) from low-level logs and asking users
    to externalize through notes "Neither approach has been very successful": poor
    inference ("even human experts can only achieve about 2/3 accuracy", no citation
    attached) and "the distraction and cognitive load introduced by the externalization"
    (§10.2).
  - Chunking a session into analysis steps is unsolved (§10.3).
  - No cross-tool provenance format exists; trade-off between screenshot (compatible, poor
    semantics) and rich state (§10.4).
  - Provenance analysis can infer personal traits; privacy risk is under-studied (§9).
  - Few surveyed papers release code or data, so the field itself is hard to reproduce (§9).

**Limits.** Scope excludes the purposes Everygraph most needs (§3). Per-category counts
(Fig. 3–4) could not be read from the text extraction, so I report none. No quality
grading of the 105 papers; "shown to work" claims are the cited authors' claims. The venue
list (§4.1) omits CSCW and database venues, where much reproducibility work sits. The 2/3 accuracy figure has no visible source.

**Takeaways for Everygraph.**
1. Do not build automatic insight capture or "smart" history (chunking, intent inference,
   recommendations). The survey's own verdict is that it does not work reliably (§10.2,
   §10.3). Where: non-goal line in `docs/api-sketch.md` § 8. Cost: none.
2. Annotation has a real cost: externalization distracts (§10.2). So if notes come, make
   them optional and short: a text note on a region id, never a prompt. Defer to after 0.1
   (`plan/issues/m9-06-desktop-app.md` already plans annotations).
3. Store *application state*, not interaction events (§7.1.2): Everygraph's viewer state
   is small (position, zoom, selection, colour mode; `plan/issues/m5-06-viewer-ux.md`), so a
   snapshot per step is cheap and readable. Logging clicks would serve meta-analysis,
   which Everygraph does not need, and adds a privacy surface (§9).
4. The format trade-off (§10.4) argues for both: m5-06's PNG/SVG export (compatible) should
   carry the view URL and the graph identity in its caption or metadata (semantic link).
   Cost: small. Risk: the graph digest is a fingerprint; for `reveal="summary"` do not
   embed it (see the earlier warning in `docs/research/sota-human-factors.md`).
5. Cheapest falsifiable test for (3): a round-trip property test: for random view states,
   encode to URL, decode, re-render; region ids and selection must be equal. It fails if
   any state field is lost. No users needed.

**Safe claims and do-not-claim.** Safe: "a 2020 survey of 105 papers found that inferring
analysts' high-level reasoning from logs, or asking them to annotate, has not been very
successful (Xu et al. 2020, §10.2)"; "no common provenance format exists across tools".
Do not claim: that the survey shows history features improve analysis (it scopes them out);
any per-category paper count; the 430 % figure as a user benefit (it is latency).

**Citation leads.** Ragan, Goodall, Tung CHI 2015; Madanagopal, Ragan, Benjamin CG&A 2019
(provenance in practice); Stitz et al. KnowledgePearls TVCG 2019; Mathisen et al.
InsideInsights 2019; Fekete et al. Dagstuhl 18462 report 2019; Heer et al. graphical
histories TVCG 2008; Battle et al. ForeCache 2016; Gotz and Zhou 2009 (action taxonomy).

**Decision proposed.** adopt as a negative constraint (no automatic insight capture, no
interaction logging in 0.1); monitor for later work on chunking and standards.

## xu-2026-mcperrors

```yaml
title: "MCP Error Messages Written for Developers Hurt the Most Capable Agents Most"
authors: Xiaonan Xu, Wenjing Wu
year: 2026
venue: arXiv preprint (v2, 29 Sep 2026), cs.SE
arxiv: 2609.35381
record: openalex:W7214802591 (arXiv API rate-limited)
fulltext: https://arxiv.org/pdf/2609.35381 (v2)
local: /home/tux/graphlab/papers/r10-users/2026-mcperrormessages.pdf sha256:dd898ac1a490d45c67c025fb31d1d351f671cd1357182e9b71b5bff4169ddc45
code: https://github.com/WenJing95/tool-error-text (not read)
read: full
read_parts: [§1–8, Tables 1–6, filter prompt §4.3; references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [mcp-2025-spec]
cited_by: []
```

**Problem and contract.** MCP servers often wrap developer APIs, and their error messages
tell the reader to run a command, edit a config, open a page or wait. An agent that can
only call tools cannot do these. Does the "next step" in an error message help or hurt
such agents? Added on a lead from the area agent.

**How it works.** (1) Survey: 150 most-starred MCP servers using an official SDK, up to 30
error sites each, 3,001 messages, labelled by OpenAI Codex agents with a released codebook
(§3). (2) Experiment: 168 scenarios from BFCL v4 multi-turn tasks (24 per failure type,
7 types), replayed to a failing call, then six error texts per scenario: generic notice,
cause only, correct step (two phrasings), incorrect step (executable, unavailable) (Tables
2–3). Five OpenAI models, reasoning effort high, three samples each, 15,120 trials; agents
have only the task's tools. Success = BFCL state check. 95% intervals by bootstrap over
scenarios (§4.4). (3) A one-sentence prompt that deletes the "what to do" sentences.

**Results, with their conditions.**
- Survey (Table 1): 949 of 3,001 messages give a next step; 477 of these depend on the
  caller. Credential errors: 62 of 67 steps ask for config, web page or terminal. Rate
  limits: 20 of 30 say "wait and retry" without naming the call (§3).
- Expired credentials (Table 4, mean of five models): cause only 82% recovery; cause + a
  terminal command 45%; cause + "Call ticket_login first." 84%; command deleted by the
  filter prompt 82%. The loss from the command grew with model capability: 18 points
  (GPT-5.5) to 69 (GPT-6 Astra, 6% recovery).
- Rate limit (Table 5): "Wait before retrying." 6%; "Wait a few seconds and call <tool>
  again" 88%, at about one extra call (1.42 vs 0.37 calls per trial).
- When the error lies in the agent's own call (wrong unit, missing field, wrong tool,
  missing resource), text hardly mattered: within 4 points of the generic notice (Table 6).
  When the failure is invisible in the call (permission, rate limit), the cause alone left
  most tasks unrecovered: a named repair step was needed (missing permission 53% vs 28%
  for "Please re-authorize").

**Limits.** One model family (OpenAI), BFCL tasks only, one turn. Survey labels from LLM
agents, not people (no agreement figure in the parts read). Preprint; two authors. Model
behaviour may shift with new releases (the paper's own point). The "capable models stop
most" explanation rests on vendor statements, not on a mechanism test.

**Takeaways for Everygraph.**
- m9-02's budgets create exactly the "invisible" failure class: a call that hits a row,
  byte or time limit fails or truncates for a reason the agent cannot see in its own
  arguments. Every budget error and every `truncated: true` must name the next tool call
  ("call `neighbours(node, limit=…, cursor=…)` for the next page", "call
  `region_card(id)` for a summary") rather than a vague hint. Where: m9-02, and
  `docs/ux-contract.md` § 6.1 for MCP and Python messages. Cost small.
- Never put shell commands, config edits or "see the docs at URL" as the only step in an
  MCP error. The Python and CLI messages of `ux-contract` § 6.1 may name commands for
  humans; the MCP layer needs its own wording. Test: replay the m9-02 evaluation with
  forced budget errors; measure recovery with "cause only" vs "cause + named tool call".
- Errors in the agent's own arguments (unknown node id, bad metric name) are mostly
  self-correcting from the cause; a short cause plus the valid choices is enough.

**Safe claims and do-not-claim.** Safe: "naming the tool call to repeat raised recovery on
rate limits from 6% to 88% (Xu and Wu 2026, Table 5, five OpenAI models, BFCL tasks)". Do
not generalize the model ranking to other vendors.

**Citation leads.** RFC 9457 problem details; Anthropic "writing tools for agents" guide;
MCP tool-description defect studies (ref. 15) and REST-wrapping study (ref. 18) in the
paper; BFCL v4.

**Decision proposed.** adopt (error wording rule for m9-02 and the MCP part of
`ux-contract` § 6.1).

## yang-2020-tactilenetwork

```yaml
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
```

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

## yoghourdjian-2021-scalability

```yaml
title: Scalability of network visualisation from a cognitive load perspective
authors: Vahan Yoghourdjian, Yalong Yang, Tim Dwyer, Lee Lawrence, Michael Wybrow, Kim Marriott
year: 2021
venue: IEEE VIS 2020 (TVCG 27(2))
doi: 10.1109/TVCG.2020.3030459
record: crossref:10.1109/tvcg.2020.3030459
fulltext: https://arxiv.org/abs/2008.07944 (v1, preprint)
local: /home/tux/graphlab/papers/r10-users/2021-yoghourdjian-scalability.pdf sha256:561ce333a4bad395c7ab0c3966fd7719bc28d9b02083be4b747790deb092351a
read: full
read_parts: [abstract, §1–8, Fig. 1–7, Table 1; §6 feature regression read quickly]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** At what size and density does a node-link diagram stop working
for a task that needs the topology? Found by a keyword search for evaluated large-graph
work (searches-tools.md); r4-maps has no card for it.

**How it works.** Lab study, 22 participants (14 men, 8 women; all with a computer-science
background; 9 often meet node-link diagrams and shortest paths). Task: count the nodes on
the shortest path between two highlighted nodes, or answer "unsure". Stimuli:
Barabási–Albert graphs, 25–175 nodes in steps of 25, density (edges/nodes) 2, 4, 6, two
graphs per cell = 42 plus 3 training; WebCola force layout; static SVG, **no interaction**
(§3). Measures: accuracy, time, 9-point difficulty, pupil dilation, heart-rate variability,
32-channel dry EEG.

**Results, with their conditions.**
- Wrong or unsure more than 50% of the time for ≥ 100 nodes at density 2, ≥ 75 nodes at
  density 4, ≥ 50 nodes at density 6; at density 6 and ≥ 75 nodes accuracy is about
  16.67%, chance level (§4.1, Fig. 5).
- Repeated-measures correlation of node count with difficulty r_rm(901) = 0.71, 95% CI
  [0.67, 0.74]; with error (unsure weighted 2) 0.55 [0.50, 0.59] (§4.1).
- Physiological load first rises with hardness, then falls (participants appear to give
  up); correlations with hardness are weak, e.g. pupil 0.09 [0.01, 0.17] (Table 1).
- Global layout features (e.g. crossings) mattered more than features of the path (§6).

**Limits.** One task, one graph model, one layout, no interaction (the authors say interactive
highlighting as in Ghoniem et al. was deliberately removed). Students and staff with CS
background. EEG noisy, 20 of 22 usable. Unsure-weighting chosen after looking at the
correlation (sensitivity check reported in supplement, not read).

**Takeaways for Everygraph.**
- Supports D25 / "links drawn for the selection only" and the decision to *compute* paths
  (story 3, "avoid hubs") rather than let users trace them: even 100-node sparse drawings
  defeat visual path-finding. Level, with evidence now.
- Gives a number for m9-16 (local topological view): a re-laid selection meant for reading
  paths should stay under about 50–100 nodes depending on density, or highlight the
  computed path. State a cap in m9-16 and cite this paper; the cap is a design guide, not a
  measured limit for Everygraph's interactive view.
- Do not use it to judge the map itself: the map shows regions, not node-link diagrams.

**Safe claims and do-not-claim.** Safe: "for static node-link drawings of scale-free graphs,
22 participants failed shortest-path tasks more than half the time beyond 50–100 nodes
(Yoghourdjian et al. 2021)". Do not generalize to interactive views or to other tasks.

**Citation leads.** Ghoniem et al. 2005 (matrix vs node-link); Ware et al. 2002 (path
cognitive cost); Yoghourdjian et al. 2018 survey of 152 node-link studies' graph sizes;
Okoe et al. 2018 (node-link vs matrix, 864 crowd participants).

**Decision proposed.** adopt as evidence; add a size cap note to m9-16.

## zhao-2024-tada

```yaml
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
```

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

## zhou-2025-graphrag

```yaml
title: "In-Depth Analysis of Graph-Based RAG in a Unified Framework"
authors: Yingli Zhou, Yaodong Su, Youran Sun, Shu Wang, Taotao Wang, Runyuan He, Yongwei Zhang, Sicong Liang, Xilin Liu, Yuchi Ma, Yixiang Fang
year: 2025
venue: PVLDB 18(13), 5623–5637
doi: 10.14778/3773731.3773738
arxiv: 2503.04338
record: crossref:10.14778/3773731.3773738
fulltext: https://arxiv.org/abs/2503.04338 (v2, 27 Apr 2026)
local: /home/tux/graphlab/papers/human-factors/2025-zhou-graphrag-unified.pdf sha256:b5efb4f2bfa88c4eb48434aed7933798af19b72f94ee3513042ab1742f13a341
code: https://github.com/JayLZhou/GraphRAG (not read)
read: full
read_parts: [§1–10, Tables 1–10, Fig. 2–13; references skimmed; the technical report [74] it defers to was not read]
retrieved: 2026-11-30
area: r10-users
cites: [edge-2024-graphrag, sarthi-2024-raptor, guo-2024-lightrag]
cited_by: []
```

**Problem and contract.** Twelve graph-based RAG methods were never compared under the
same settings. The authors re-implement them in one framework (graph building, index,
operators, retrieval and generation) and test them on 6 "specific" QA datasets (gold
answers) and 5 "abstract" QA datasets (no gold answers).

**How it works.** Five graph types (passage graph, tree, KG, textual KG, rich KG; Table 2)
and 19 retrieval operators in five groups: node, relationship, chunk, subgraph,
community (§6.1, Table 3). Defaults: Llama-3-8B, max 8,096 tokens, greedy decoding,
top-k = 4, BGE-M3 embeddings, 1,200-token chunks (§7.1). Specific QA: accuracy/recall
by "gold answer contained in output". Abstract QA: 125 GPT-4o-generated questions per
dataset, GPT-4o pairwise judge (Edge's protocol) on comprehensiveness, diversity,
empowerment, overall (§7.1). Methods that did not finish in two days are marked "—".

**Results, with their conditions.**
- Specific QA (Table 5): RAPTOR is best or second on most datasets; graph-only retrieval
  (G-retriever, ToG) can be worse than no retrieval (Quality: G-retriever 31.8 vs
  ZeroShot 37.1). Keeping the original text chunks is "crucial" (§7.2 (2)).
- Cost per query, specific QA: VanillaRAG 1–2 s; ToG 35–70 s and 11–17 k tokens;
  agent-style methods (KGP, ToG) are the most expensive (Table 6).
- Index cost: rich KG can take "up to 40×" the tokens of a tree (§7.2 Exp. 2, Fig. 4);
  HotpotQA yields 57,384 communities, so community reports cost about as much as the
  graph itself (Fig. 5).
- Abstract QA: global GraphRAG (GGraphRAG) takes 231–712 s and 130 k–449 k tokens per
  query on four of five datasets (Table 10; Agriculture 712.3 s, 448,762 tokens).
  "57× more time and 210× more tokens" than VanillaRAG on MultihopSum (§7.3 Exp. 2).
- GGraphRAG does not dominate everywhere: on Mix, HLightRAG beats it 85/74/88/86% on
  the four metrics (Fig. 6); on the other four datasets GGraphRAG leads (Figs. 7–10).
- CheapRAG (their variant): vector-filter communities by similarity to the query, then
  map-reduce only over the top communities plus original chunks (§7.3 Exp. 3). Tokens:
  3,784 vs 353,889 on MultihopSum, but 11,720 vs 10,922 on Mix (more than GGraphRAG)
  (Table 10). Against GGraphRAG on "overall" it wins 69, 68, 71% on three datasets and
  is about level or behind on CS (51) and Legal (46) (Fig. 11, as I read the figure: the
  cells are CheapRAG's win rate over the row method; the caption does not say). It loses
  on diversity on three datasets (21–43%). "Better than GGraphRAG" in the text is too
  strong.
- Lessons: high-level summaries help multi-hop and abstract questions (L3, L4);
  community reports beat RAPTOR's chunk-cluster summaries for abstract QA (L4).

**Limits.** One small default model (Llama-3-8B); top-k = 4 for all; LLM-generated
abstract questions and LLM judge with no human check; no confidence intervals or
significance tests anywhere; many details deferred to an unrefereed technical report.
Text corpora only (0.6–13.5 M tokens, Table 4): graphs are extracted by LLMs, not given.
Nothing on exact numeric answers or on graphs of 10⁶+ nodes.

**Takeaways for Everygraph.**
1. m9-02 drill tool: CheapRAG's gain is from *selecting* communities before reading them
   (Table 10). Our drill gets the same effect with no LLM in the loop: the agent reads
   ≤ 64 child region cards and picks. Cost and latency stay bounded by the fan-out cap.
   Test: on the 30-question set, count tool calls and bytes returned for drill vs a
   flat "search all regions" tool.
2. Budgets matter more than method. The spread between methods (1 s to 712 s, 100 to
   449 k tokens per query) dwarfs quality gaps of a few points. m9-02's per-tool byte and
   row limits are the right control; report bytes per answer in the evaluation.
3. "Agent" operators (LLM chooses nodes or edges at each hop: ToG, KGP) cost the most and
   are not the most accurate (Tables 5–6). Prefer tools that do the traversal in the
   engine (k-hop, shortest path, top-k) and return a table, over step-by-step LLM walks.
4. Keep raw data reachable from a summary (L2, §7.2 (2)): a region card must link to its
   nodes and edges by id, so an agent can fetch the detail.

**Safe claims and do-not-claim.** Safe: "In a 12-method comparison, global GraphRAG took
up to 712 s and about 449 k tokens per question (Zhou et al. 2025, Table 10); filtering
communities by relevance first cut tokens up to about 94× on one dataset." Do not say
"CheapRAG is better than GraphRAG" without the per-dataset caveat (Fig. 11), and do not
cite the win rates as accuracy.

**Citation leads.** Technical report [74] (detailed costs, failure cases); Han et al.
2025 RAG vs GraphRAG (arXiv 2502.11371); HippoRAG (2405.14831); G-retriever
(2402.07630); ToG; Chat2Graph (graph-native agent system).

**Decision proposed.** adopt (bounded, engine-side selection before reading, as in
m9-02's drill) — the cost numbers are the useful part; quality claims are LLM-judged.

## zhou-2026-sim2real

```yaml
title: Mind the Sim2Real Gap in User Simulation for Agentic Tasks
authors: Xuhui Zhou, Weiwei Sun, Qianou Ma, Yiqing Xie, Jiarui Liu, Weihua Du, Sean Welleck, Yiming Yang, Graham Neubig, Sherry Tongshuang Wu, Maarten Sap
year: 2026
venue: COLM 2026
arxiv: 2603.11245
record: datacite:10.48550/arXiv.2603.11245
fulltext: https://arxiv.org/pdf/2603.11245 (v2, 2026-07-31)
local: /home/tux/graphlab/papers/r10-users/2026-sim2real-usersim.pdf sha256:5aa252346e70d75c6d7811f967cdb60d15540f25aba4bee81895194196162a09
read: partial
read_parts: [abstract, §1 (results summary and contributions), §5 agent success vs human baseline (Fig. and text around 63.6%), conclusion; per-model tables skimmed]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
```

**Problem and contract.** LLM "user simulators" stand in for people when interactive
agents are evaluated. How far is their behaviour and feedback from real users'?

**How it works.** The full τ-bench protocol run with 451 real people on 165 tasks, against
31 LLM simulators (proprietary, open and specialized). A User-Sim Index (USI) scores how
close a simulator's behaviour and feedback are to humans' on four behavioural dimensions
and eight feedback dimensions.

**Results, with their conditions.**
- Best simulator USI 76.0 against 92.7 for humans (§1, Table 1).
- Simulators are too cooperative and uniform, give all information up front, show no real
  uncertainty, and "quietly pivot rather than push back" on agent errors (§1).
- They create an "easy mode": agent success with simulators reached up to 77.8% against a
  human baseline of 63.6%.
- As evaluators, LLMs inflated quality ratings (GPT-5.1 overestimated human-likeness by
  55% and the overall score by 18% of the scale).
- Higher general capability did not mean more faithful simulation (abstract; per-family
  correlation in the first figure: r = 0.91 for GPT models, not significant for the others).

**Limits.** Conversational customer-service tasks, not GUI or visual interfaces; one
benchmark.

**Takeaways for Everygraph.** The strongest current evidence on the direction of the error:
LLM stand-ins make tasks look easier and products look better than people find them. For
m5-06, m7-10 and m8-08, an agent success is weak evidence of human success, and an agent
failure is strong evidence of a problem. Report agent failures as findings; never report
agent success as a rate. The judge that scores a session should not be the same kind of
model that acts in it (inflated ratings). Where: `design/DECISIONS.md` "Usability,
accessibility and hardware checks" (wording of what agent sessions show), m5-06 acceptance.
Cost: wording.

**Safe claims and do-not-claim.** Safe: "LLM user simulators inflated agent success above a
451-person human baseline (63.6% vs up to 77.8%) and rated interactions more positively
(Zhou et al. 2026)". Do not transfer the numbers to visual interfaces.

**Citation leads.** seshadri-2026-lostinsimulation; τ-bench (Yao et al.); RealUserSim
(arXiv 2605.20204); "Human vs. Agent in task-oriented conversations" (arXiv 2509.17619).

**Decision proposed.** adopt (direction of bias in the session protocol).

## zong-2022-screenreader

```yaml
title: Rich Screen Reader Experiences for Accessible Data Visualization
authors: Jonathan Zong, Crystal Lee, Alan Lundgard, JiWoong Jang, Daniel Hajas, Arvind Satyanarayan
year: 2022
venue: EuroVis 2022 (Computer Graphics Forum 41(3):15-27)
doi: 10.1111/cgf.14519
record: openalex:W4280523692
fulltext: https://arxiv.org/pdf/2205.04917
local: /home/tux/graphlab/papers/human-factors/2022-zong-rich-screen-reader.pdf sha256:a3757ef6edd7f52b22b829455202b3d4f45d4774e048b504ab5d17f9aab47b5c
read: full
read_parts: [Abstract, §1-6, Table 1, Fig. 1-2 captions, reference list]
retrieved: 2026-11-30
area: r10-users
cites: [sharif-2021-screenreader, lundgard-2022-fourlevel, chundury-2022-sensory]
cited_by: [elavsky-2023-datanavigator, zhao-2024-tada]
```

**Problem and contract.** Alt text and a data table are the usual screen-reader access to a
chart. Alt text gives only the author's takeaway; a table forces a row-by-row read. The paper
asks what richer screen-reader experiences look like and proposes three design dimensions:
structure (form and entities), navigation (structural, spatial, targeted) and description
(content, composition, verbosity). Scope: speech output of desktop screen readers (JAWS, NVDA,
VoiceOver) on web charts made with Vega-Lite. Sonification, braille and touch are out of scope
(§6.2).

**How it works.** Six months of co-design with one blind co-author (Hajas), weekly one-hour
meetings, 15 prototypes (§3). Prototypes are trees: root = chart, then encodings (axes, legend,
x-y grid), then intervals or categories, leaves = data points (§3.1, Fig. 1a). Implementation
detail that matters: "As deeply nested structures and dynamic content are not well-supported by
ARIA, we implemented our designs as in-memory data structures. Event listeners update the user's
position in the structure on keypress, and write text descriptions to an ARIA-Live region" (§4).
So the prototypes are not ARIA `tree` widgets. Keys: arrows move up/down a level and between
siblings; Shift+Left/Right is a lateral move to the same place in the next facet; WASD is a
spatial move in the x-y grid; dropdown menus give targeted jumps (§4, §5.1). The position in the
tree drives a Vega-Lite selection that highlights the attended points for sighted viewers (§4).

Evaluation (§5): 13 blind and low-vision participants, 90-minute Zoom sessions, Cooperative
Usability Testing (guide and logger roles, then a joint interpretation phase). Recruited via
the authors' contacts and Twitter, $50 each. 7 totally blind, 4 light perception, 2 low vision;
7 Windows (3 JAWS, 4 NVDA), 6 Mac VoiceOver. Three prototypes in a fixed order, not
counterbalanced: TABLE (Cars data, 393 rows), MULTI-VIEW (barley trellis, structural plus
lateral plus WASD), TARGET (penguins scatterplot, plus targeted dropdowns). Six Likert items.

**Results, with their conditions.**
- Table 1, ease of learning: TABLE median 4 (mean 4.15), MULTI-VIEW 3 (2.69), TARGET 3 (3.15).
  Friedman chi2(2, N=13) = 15.05, p < 0.01, Kendall's W = 0.58; Nemenyi: MULTI-VIEW harder than
  TABLE (p < 0.01), TARGET not different (§5.2).
- No other item differed significantly and none had a large effect (§5.2). Perceived usefulness
  median 4 for all three (means 4.15, 4.00, 4.15). Browse/explore was low for all: medians 2, 2,
  3 (Table 1).
- Qualitative (§5.3): every participant named tables as their main access route; tables are
  "familiar, tedious, but necessary"; participants read at most 20-30 rows. Eight wanted filter
  and sort. Prior experience with tactile graphics or programming made trees easier; two
  participants (P8, P10) struggled with non-tabular forms. Participants oriented by "edges" and
  corners and wanted a known origin to return to (Home/End, §3.2).
- Description design findings come from the co-designer, not from the study: say the level
  only when it changes, not on lateral moves (§3.3, Composition); order matters (context first
  vs datum first depends on task); verbosity should be controllable; "a house with many smaller
  rooms with doors is better than ... one big room" (§3.2, bounded spaces).
- Preferences for verbosity, speed and order "varied widely among our study participants in
  ways that did not correlate with education level or experience with data" (§6.1).
- §6.1 also says: "alt text and data tables provide a good baseline ... visualization authors
  should consider adopting our design dimensions ... only after these initial pieces are in
  place."

**Limits.** n = 13, one session each, fixed order (learning and fatigue confounded with the
prototype), Likert only, no task accuracy or time measured. The three prototypes differ in
dataset as well as design, so no contrast isolates a design factor. Small charts (hundreds of
points), no networks, no hierarchy deeper than about four levels, no zoom. The design
dimensions rest mainly on one co-designer. Low-vision users had different needs (magnifier plus
verbose written text, in-situ tooltips; §6.2) that were not tested.

**Takeaways for Everygraph.**
1. m5-16 structure layer (issue `plan/issues/m5-16-nonvisual-navigation.md`). The paper supports
   a tree with structural moves, a known origin (Home), bounded "rooms", level announced only on
   change, and a highlight synced to the canvas. These are design guidance from co-design, not
   tested effects. The paper does not support "ARIA tree with `aria-setsize`/`aria-posinset`" as
   such: its prototypes avoid the ARIA tree role and speak through a live region. Both routes are
   open; the plan should pick one knowingly. An ARIA `tree` gets native "3 of 64" announcements
   and screen-reader browse mode; a live region gives full control of wording and verbosity but
   depends on live-region timing, which varies across screen readers. Cheapest falsifiable test:
   build both on lj, drive NVDA (Windows runner) or at least the Chromium accessibility tree in
   Playwright, and check what is announced on each key.
2. m5-16 description template: add a verbosity setting (at least terse vs verbose) and a fixed
   order rule (context first or value first, user choice). The paper's §6.1 finding that
   preferences vary widely is the reason. Cost: small. Risk: more settings to test.
3. m5-16 "children as a table": supported (§5.3). Add sort, because 8/13 asked for sort and
   filter, and because a table of up to 64 rows is still long to read.
4. Targeted navigation (search, breadcrumb as landmarks): supported as a design idea; TARGET was
   not significantly better than TABLE on any item.
5. Do not use "alt text plus a table fails" as the motivation. The paper itself calls them "a good
   baseline" (§6.1); the 211%/61% figure is cited second-hand from Sharif et al. 2021 (§2) and
   must be checked there (see sharif-2021-screenreader).

**Safe claims and do-not-claim.**
- Safe: "Zong et al. propose structure, navigation and description as design dimensions and
  report that 13 BLV participants rated tree prototypes as useful as a table (median 4/5), found
  them harder to learn, and still wanted tables."
- Safe: "Their prototypes speak through an ARIA live region and highlight the focused data for
  sighted viewers."
- Do not claim that trees beat tables, that the design is "validated", or that it scales to
  networks or millions of nodes. Do not claim the paper shows alt text plus tables "fail".

**Citation leads.** Olli (Blanco, Zong, Satyanarayan, VIS 2022 short, the toolkit form of this
work); Umwelt (Zong et al. CHI 2024, 10.1145/3613904.3641996, adds sonification and editing);
Kim, Joshi et al. "Accessible visualization: design space" (KJRK21, information granularity);
Jung et al. "Communicating visualizations without visuals" (order of description); Frokjaer and
Hornbaek 2005 CUT method; Apple VoiceOver Data Comprehension.

**Decision proposed.** adopt (as design guidance for m5-16: tree, origin, level-on-change,
table kept, synced highlight), with two corrections to the plan: the ARIA-tree-vs-live-region
choice is open, and verbosity control is missing.
