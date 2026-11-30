---
id: wootton-2024-chartingeda
title: "Charting EDA: Characterizing Interactive Visualization Use in Computational Notebooks with a Mixed-Methods Formalism"
authors: Dylan Wootton, Amy Rae Fox, Evan Peck, Arvind Satyanarayan
year: 2024
venue: IEEE TVCG (VIS 2024)
doi: 10.1109/TVCG.2024.3456217
arxiv: 2409.10450
fulltext: https://arxiv.org/pdf/2409.10450
local: /home/tux/graphlab/papers/r12-interfaces/2024-chartingeda.pdf sha256:3aaac3794f49d56504c3c3522503f1562aeb656a7ebc778288da9374703e006c
read: partial
read_parts: [abstract, §1, §3 method (Altair Express, within-subjects design, 25-minute tasks), the results passages on earlier relationship observations, the 80-20 pattern and pan-zoom, §7.1 limitations; found by keyword search in the text, not read in order]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (rank 275); arXiv:2409.10450
cites: [lee-2021-lux]
cited_by: []
---
**Problem and contract.** Do interactive charts in a notebook change what analysts
observe? Within-subjects lab study: 13 professional data scientists, two datasets
(counterbalanced), static vs interactive condition, think-aloud, interaction traces;
a purpose-built library (Altair Express) with a 20-minute tutorial.

**Results, with their conditions.** Interactive sessions gave observations about
relationships between attributes earlier (about 15% earlier in the session) and more
complex ones. A few representations drove most observations (top 20% of charts: 2.8
observations each; the rest 0.2). Pan-zoom was used 16 times and helped once. The
authors note earlier studies that found **no accuracy gain** from interactive
visualization on specific tasks.

**Limits.** n = 13; lab setting; a new library; partial read.

**Takeaways for Everygraph.**
- Evidence for m5-10 is mixed, not one-sided: interactivity changes the *timing and kind*
  of insight, not proven accuracy. Keep the widget's first version small: selection and
  linked highlighting (which made relationships visible), not navigation features.
- Altair Express also offers copy-and-paste of selections into code, the same need
  mage found (`kery-2020-mage`), now from a second group.

**Safe claims and do-not-claim.** Safe: "in a lab study (n = 13), interactive charts led
to earlier relationship observations; pan-zoom rarely helped". Do not claim accuracy
gains.

**Citation leads.** Batch and Elmqvist 2017 (the interactive visualization gap); B2.

**Decision proposed.** monitor (supports a small m5-10 scope).
