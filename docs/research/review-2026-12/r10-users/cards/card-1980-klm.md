---
id: card-1980-klm
title: "The keystroke-level model for user performance time with interactive systems"
authors: Stuart K. Card, Thomas P. Moran, Allen Newell
year: 1980
venue: Communications of the ACM 23(7), 396–410
doi: 10.1145/358886.358895
record: crossref:10.1145/358886.358895
fulltext: none read. ACM marks it open (Unpaywall: publisher, publishedVersion), but dl.acm.org returns a bot page to scripts and 403 to WebFetch.
local: none
read: inaccessible
read_parts: []
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Predict the time an expert user needs to execute a task with a
known method on a given interface, as a sum of operator times (keystroke, pointing,
homing, drawing, mental preparation, system response). Not read: the operator table, the
rules for placing the mental operator M, and the validation numbers could not be checked.
Bibliographic data only from Crossref. Secondary sources show that more than one operator
table is in use: Loza Bonora et al. (arXiv 2502.15095, §3.3) take values from Olson &
Olson 1990, not from this paper (local copy
`/home/tux/graphlab/papers/r10-users/2025-klm-secondary-2502.15095.pdf`), so "the KLM
operator times" is not one fixed set.

**How it works / Results.** Not read; no number is quoted here.

**Limits.** By its well-known scope (to be confirmed in the text): expert, error-free
execution of a method the user already knows; it does not model choosing a method,
learning, search, or errors.

**Takeaways for Everygraph.** m5-06 counts session time "at the operator times of the
keystroke-level model, not at the agent's own response time". That is a sound way to
remove the agent's latency, but what it yields is the expert, error-free execution time of
the path the agent took — a lower bound for a person on that path, not a prediction of a
new user's time. For a first-use exploratory task (find a node, describe a community) the
time that matters is search and understanding, which the KLM does not model. Where: m5-06,
m7-10 ("first map in under five minutes" is a novice task). Better: report action counts
and KLM time as "expert execution time of the agent's path", and keep the five-minute
claim for a study with people. Cheap test: compute the KLM time for the scripted ideal path
and for the agent's path; the ratio shows detours. Name the operator table used (source
and values) in the issue text, after reading the original.

**Safe claims and do-not-claim.** Do not quote operator values or accuracy from this card.
Do not present KLM-derived times as how long people take.

**Citation leads.** Card, Moran & Newell 1983 (book); John & Kieras 1996 (GOMS family);
CogTool (John et al. 2004) for automated KLM.

**Decision proposed.** experiment (keep KLM time as a path-cost measure, renamed), after
the full text is read (missing-evalmethods.md).
