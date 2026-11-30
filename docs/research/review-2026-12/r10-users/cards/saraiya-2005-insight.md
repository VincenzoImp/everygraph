---
id: saraiya-2005-insight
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
---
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
