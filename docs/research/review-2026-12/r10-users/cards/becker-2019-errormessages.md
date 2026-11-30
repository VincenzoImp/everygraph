---
id: becker-2019-errormessages
title: "Compiler Error Messages Considered Unhelpful: The Landscape of Text-Based Programming Error Message Research"
authors: Brett A. Becker, Paul Denny, Raymond Pettit, Durell Bouchard, Dennis J. Bouvier, Brian Harrington, Amir Kamil, Amey Karkare, Chris McDonald, Peter-Michael Osera, Janice L. Pearce, James Prather
year: 2019
venue: ITiCSE Working Group Reports 2019, 177–210
doi: 10.1145/3344429.3372508
record: crossref:10.1145/3344429.3372508
fulltext: not obtained (see missing.md); guidelines read in WG21 P2429R0, https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2022/p2429r0.pdf
local: /home/tux/graphlab/papers/r10-users/2022-wg21-p2429-errors.pdf sha256:74692b61d1db8c27b7bbbf32052eed98bb790c92afb4e0538d7ad93f2caafbbd
read: secondary
read_parts: [the guideline list as quoted in P2429R0 "Guidelines"; P2429R0 sections Readability, Cognitive load, Structured output]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** A survey of more than 300 works on compiler and run-time error
messages, ending with guidelines graded by the kind of evidence behind them (historical,
anecdotal, empirical). The grading is in the original only, which was not obtained.

**The guidelines, as quoted in P2429R0.** Increase readability (plain language, concise,
for humans); reduce cognitive load (information near the cause, no redundancy, several
modalities); give context; use a positive tone; show minimal examples of similar errors;
show solutions or hints; let the user control the presentation; scaffold the link between
concepts and the error; argue logically; report at the right time with the right amount.
P2429R0 adds a 2021 readability study: shorter, positively phrased, jargon-free messages
read better, and experts and students judge readability differently; and it recommends
structured output (JSON, SARIF) so tools can filter and present errors.

**Takeaways for Everygraph.** `docs/ux-contract.md` § 6.1 already meets most of these: one
plain sentence of what; why in at most three lines with the arithmetic; "Ways forward" as
copyable commands (solutions); the state left behind; § 6.5 on tone; the notebook card
with the traceback folded (control over presentation, M-4); one JSON document per error
(M-5, structured output). Not covered, and not needed for 0.1: examples of similar errors.
The earlier review's verdict "probably level, unverified" becomes **level, by the quoted
guidelines**; the evidence grade of each guideline stays unread. A cheap check that fits
m8-02's LLM-in-the-loop run: count how often an agent recovers from an error by using a
listed way forward.

**Safe claims and do-not-claim.** Safe: "§ 6.1 follows the published error-message
guidelines (Becker et al. 2019)". Do not claim these guidelines are each backed by
experiments: many are anecdotal or historical by the authors' own grading (not read).

**Citation leads.** Barik et al. 2017 "Do developers read compiler error messages?" (ICSE);
Denny et al. 2021 readability of error messages; arXiv 2609.35381 on error messages for
MCP agents (passed to the llmgraphs reader).

**Decision proposed.** adopt (record § 6.1 as level).
