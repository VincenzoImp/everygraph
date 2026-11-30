---
id: stylos-2008-sap
title: "A Case Study of API Redesign for Improved Usability"
authors: Jeffrey Stylos, Benjamin Graf, Daniela K. Busse, Carsten Ziegler, Ralf Ehret, Jan Karstens
year: 2008
venue: VL/HCC 2008
doi: 10.1109/VLHCC.2008.4639083
fulltext: http://www.cs.cmu.edu/~NatProg/papers/Stylos2008SAPCaseStudy.pdf
local: /home/tux/graphlab/papers/r12-interfaces/2008-stylos-sap.pdf sha256:3e6579bf8f754e59ec997521dbf7d1657be792e841827ce8d7954b88a5f2a931
read: full
read_parts: [all sections]
retrieved: 2026-11-30
area: r12-interfaces
record: OpenAlex via citegraph (linked to 10 seeds); DOI https://doi.org/10.1109/vlhcc.2008.4639083
cites: []
cited_by: [myers-2016-apiusability]
---
**Problem and contract.** SAP's business-rules API (BRFplus) was hard for application
developers; the team designed a task-level wrapper with user-centred methods and tested
it.

**How it works.** Stakeholder interviews, requirements sessions and a pseudo-code study
(six participants wrote the code they would expect: high-level, about a dozen lines, rules
as tables); a wrapper API from that; a think-aloud evaluation.

**Results, with their conditions.** Six remote participants, 90 minutes: five finished the
first task, four the first two, three all three. A BRFplus developer with intimate
knowledge of the original API needed 120 minutes for the same tasks on it. No controlled
comparison.

**Limits.** Small, informal, one company.

**Takeaways for Everygraph.**
- Everygraph's Python layer is such a task-level wrapper over the Rust API (api-sketch
  § 4 mirrors § 3 by design). The pseudo-code (natural programming) step is cheap to run
  with agents before the 0.1 freeze: give the ten stories without the API and compare the
  code written with ours (formative only; r10 for method). Where: m8-08.

**Safe claims and do-not-claim.** Safe: "a task-level wrapper designed from users'
pseudo-code let most of six developers finish tasks an expert needed 120 minutes for on
the original API". Do not present it as a controlled result.

**Citation leads.** Natural programming (Myers, Pane, Ko 2004).

**Decision proposed.** adopt (an elicitation step in m8-08).
