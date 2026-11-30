---
id: kery-2020-mage
title: "mage: Fluid Moves Between Code and Graphical Work in Computational Notebooks"
authors: Mary Beth Kery, Donghao Ren, Fred Hohman, Dominik Moritz, Kanit Wongsuphasawat, Kayur Patel
year: 2020
venue: UIST 2020, 140-151
doi: 10.1145/3379337.3415842
arxiv: 2009.10643
fulltext: https://arxiv.org/pdf/2009.10643
local: /home/tux/graphlab/papers/r12-interfaces/2020-kery-mage.pdf sha256:2ca3e6ada3f1ecf5719dc26b1f6aabbc67967790805d9dcebd7972ffafcffc0a
read: full
read_parts: [all sections: introduction, prior work and design constraints, system overview (summon, handoff, templates), six example tools, practitioner study with its limitations and results, future work, conclusion; completed 2026-11-30 in the continuation round]
retrieved: 2026-11-30
area: r12-interfaces
record: arXiv:2009.10643
cites: []
cited_by: []
---
**Problem and contract.** Notebook widgets whose direct manipulation is reflected back
into generated code, so a GUI action leaves a repeatable record.

**How it works.** A Python API on top of ipywidgets; a tool author writes an HTML/JS
widget and its state logic; a magic command summons the widget on a variable; widget
edits produce code in a cell, and code edits update the widget. Notebook kernels do not
let a widget change user variables, so mage fills a per-action code template (`$DF`,
`$COL` blanks, one template per target library, chosen by type checks), injects the code
into the cell that summoned the widget, and re-executes that cell. Conflicts between GUI
and code are avoided by a rule borrowed from Dreamweaver: every attribute either has a
widget for all its values or no widget at all.

**Results, with their conditions.** Exploratory study with nine professional data
workers (thematic analysis, no task metrics). All nine "wanted easier ways to select
data and use direct manipulation to pull a selection into code". Novices valued
generated code; experts rejected tools for tasks they type faster. Generating code per
action creates redundant code (future work).

**Limits.** n = 9, all from one large technology company; most tools were shown as
paper prototypes, by design, to collect conceptual feedback. The authors state the
study "does not serve as a usability evaluation of mage". No undo; no measurement.

**Takeaways for Everygraph.**
- Two-way selection between the map widget and Python (`m.selection.nodes()`,
  `m.highlight()`, `m5-10-jupyter-widget`) is what practitioners asked for in this study.
- A selection made by clicking has no record in the notebook. A cheap fix in the spirit
  of mage: the widget can show (or copy to the clipboard) the call that reproduces the
  selection, for example `g.subgraph(c[4])` or `m.hierarchy.of(...)`. Where: m5-10 scope;
  provenance belongs to r10-users. Cost: one button and a string. Test: an agent-driven
  session reproduces a clicked selection from the copied code.

- The full read confirms the takeaway's weight and lowers its strength: the evidence is
  a need-finding session, not a test of a "copy as code" action. Keep the decision as an
  experiment, not as a requirement. The template idea is the cheap form of it: the map
  widget does not rewrite cells, it offers the one string that reproduces the selection.

**Safe claims and do-not-claim.** Safe: "in a formative study with paper prototypes
(n = 9, one company) all participants wanted to pull visual selections into code". Do
not generalize to a usability result, and do not claim mage was evaluated.

**Citation leads.** B2 (Wu, Hellerstein, Satyanarayan, UIST 2020); anywidget; Rule et al.
CHI 2018.

**Decision proposed.** experiment (a "copy as code" action on the selection).
