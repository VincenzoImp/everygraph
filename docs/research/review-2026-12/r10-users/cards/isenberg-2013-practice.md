---
id: isenberg-2013-practice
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
---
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
