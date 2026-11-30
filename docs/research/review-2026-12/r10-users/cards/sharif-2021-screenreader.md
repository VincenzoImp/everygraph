---
id: sharif-2021-screenreader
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
---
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
