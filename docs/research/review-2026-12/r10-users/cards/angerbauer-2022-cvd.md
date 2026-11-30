---
id: angerbauer-2022-cvd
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
---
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
