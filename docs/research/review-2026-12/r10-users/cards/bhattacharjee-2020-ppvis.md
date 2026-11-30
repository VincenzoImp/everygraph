---
id: bhattacharjee-2020-ppvis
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
---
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
