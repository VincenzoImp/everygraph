---
id: chattopadhyay-2020-notebooks
title: "What's Wrong with Computational Notebooks? Pain Points, Needs, and Design Opportunities"
authors: Souti Chattopadhyay, Ishita Prasad, Austin Z. Henley, Anita Sarma, Titus Barik
year: 2020
venue: CHI 2020, 1-12
doi: 10.1145/3313831.3376729
fulltext: https://austinhenley.com/pubs/Chattopadhyay2020CHI_NotebookPainpoints.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2020-chattopadhyay-notebooks.pdf sha256:c269fe918c555ab50cc305cb2c990829e67dc1dcb02b58d561e76ff93f74efde
read: partial
read_parts: [abstract, introduction, method (field study, interviews, survey), pain points Setup and Reliability, Table 2, survey importance ranking (Fig.), design opportunity "Long-running computations"]
retrieved: 2026-11-30
area: r12-interfaces
record: Crossref doi:10.1145/3313831.3376729 (from the search; confirm in references.bib)
cites: []
cited_by: []
---
**Problem and contract.** What hinders data scientists who work in notebooks? Field
observations, semi-structured interviews (n = 20) and a confirmatory survey (n = 156;
98% Python, 84% Jupyter) at Microsoft and elsewhere.

**Results, with their conditions.** Nine pain points across the workflow (Table 2):
setup (loading data is a "tortuous, multi-step" process), explore and analyze (feedback
latency, kernel restarts), manage code, reliability, archival, security, share and
collaborate, reproduce and reuse, notebooks as products. Reliability: "the kernel dies"
with large data; a crash or disconnect mid-operation can leave data half-written with "no
transparency in terms of understanding how the process is being executed on the
kernel"; the easiest fix is often to rerun everything. Survey: loading and processing
data, exploring, visualizing and debugging rated most important (median 5);
long-running tasks median 4. Design opportunity: support long computations as a
first-class goal, including aborting a long cell and reverting to a safe state.

**Limits.** Self-report; one large company dominates the sample; 2019 tools.

**Takeaways for Everygraph.**
- Kernel death on large data and half-written state are exactly what Everygraph's
  budget refusal, phase checkpoints and never-half-written files address (ux-contract
  § 3, § 5; api-sketch story 9). This study is the user-side evidence that these
  features answer real notebook pain, useful for the docs and the paper (m8-07).
- "No transparency in how the process is executed" supports the plan card and the
  progress card in notebooks (ux-contract § 7).
- Loading data is the first pain: `eg.read` printing what it understood (story 1)
  targets it. A tested recipe for reading from a database or cloud store through
  DuckDB or Polars into `eg.read(table)` would close the loop (m7-06 has "SQL-shaped
  ingest"). Monitor.

**Safe claims and do-not-claim.** Safe: "data scientists report kernel crashes with
large data and inconsistent state after interrupted operations as notebook pain points
(n = 20 interviews, n = 156 survey)". Do not claim Everygraph fixes notebook
reliability in general.

**Citation leads.** Kery et al. 2018 (The story in the notebook); Rule et al. 2018;
Lau et al. 2020 (design space of notebooks, 60 systems); Head et al. 2019 (code
gathering).

**Decision proposed.** adopt (evidence for docs and the paper).
