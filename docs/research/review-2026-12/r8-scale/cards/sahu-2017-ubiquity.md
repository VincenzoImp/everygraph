---
id: sahu-2017-ubiquity
title: "The ubiquity of large graphs and surprising challenges of graph processing"
authors: Siddhartha Sahu, Amine Mhedhbi, Semih Salihoglu, Jimmy Lin, M. Tamer Özsu
year: 2017
venue: PVLDB 11(4):420–431, 2017
doi: 10.14778/3164135.3164139 (Crossref lists it as 10.1145/3186728.3164139)
record: crossref:10.1145/3186728.3164139
fulltext: https://www.vldb.org/pvldb/vol11/p420-sahu.pdf
local: /home/tux/graphlab/papers/r8-scale/2017-sahu-ubiquity.pdf sha256:7c083a16a9ca486e9bd0850654d2f8fdfba207bfa418a0352c1d15651e5b98cf
read: partial
read_parts: [abstract, §1, §4 graph sizes (Tables 5–6, text on > 1 B edges and the e-mail review), §5 architecture choices (Table 14 text), §6 challenges summary]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** An online survey of 89 graph users plus a review of mailing-list
and issue messages: what graphs, sizes, computations and software they use, and their
main challenges.

**Results, with their conditions.** 20 participants (8 researchers, 12 practitioners)
reported graphs with more than 1 B edges, from organizations of every size (Table 6). The
survey's top size option was 1 B edges; in reviewed e-mails the authors found 42 users
with 1–10 B-edge graphs, 17 with 10–100 B, and 7 over 100 B. Scalability is the most
pressing challenge, then visualization. Of 45 who chose distributed architectures, 29 had
graphs over 100 M edges.

**Limits.** Self-selected, 2017; sizes beyond 1 B edges come from e-mails, not a sample.

**Takeaways for Everygraph.** The 10–100 B-edge band is real but rare among users; above
100 B is a handful. This supports the plan's order: semi-external on workstations first,
server scale (m9-13) after 0.1, and the fully external regime as research. It also
supports "visualization at scale" (m9-14) as a real user need.

**Safe claims and do-not-claim.** Safe: the counts as reported, with the 2017 and
self-selection caveats. Do not claim a size distribution of all users.

**Citation leads.** Its follow-up (VLDBJ 2020); Lin's "scale up vs scale out" essays;
McSherry COST.

**Decision proposed.** adopt (as evidence for scope and order of m9).
