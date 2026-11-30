---
id: fan-2023-covid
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
---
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
