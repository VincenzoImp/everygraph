---
id: khayat-2019-summative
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
---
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
