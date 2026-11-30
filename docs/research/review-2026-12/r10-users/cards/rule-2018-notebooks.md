---
id: rule-2018-notebooks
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
---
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
