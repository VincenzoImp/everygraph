---
id: sassaman-2013-langsec
title: Security Applications of Formal Language Theory
authors: Len Sassaman, Meredith L. Patterson, Sergey Bratus, Michael E. Locasto
year: 2013
venue: IEEE Systems Journal 7(3), 489–500
doi: 10.1109/JSYST.2012.2222000
record: crossref:10.1109/JSYST.2012.2222000
fulltext: journal version not open; read the Dartmouth technical report TR2011-709 (Nov 2011, same title, adds Anna Shubina) at https://www.cs.dartmouth.edu/~sergey/langsec/papers/langsec-tr.pdf
local: /home/tux/graphlab/papers/r7-trust/2011-sassaman-langsec-tr.pdf sha256:84a18480481e6e5219283f4677ecaeb01b75b94255ca54c4da3360aa2a78ac1c
read: partial
read_parts: [TR only: abstract, §1–2, §3.1 (Chomsky hierarchy, length fields), §6 (parse tree differential), §10 (principles 1–2, Postel)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [bratus-2017-parser]
---
**Problem and contract.** Treat valid inputs as a formal language and input handling as
its recognizer; exploits are unexpected computation by crafted input.

**How it works.** §3.1: a length field that says how long another part is makes the
language at least context-sensitive (HTTP Content-Length, IPv4 IHL). §5.2 proves PKCS#1
context-sensitive. §6: "parse tree differential" — two implementations parse one input
into different trees (X.509 CN with an embedded NUL). §10 Principle 1: grant the parser
minimal computational power; Principle 2: composition is secure only if the components'
parsers are equivalent; strict reading of Postel's law.

**Results, with their conditions.** Position paper; examples, one proof, no measurement.
The TR is the predecessor of the journal paper; I did not read the journal text
(IEEE, closed; tried langsec.org/papers/langsec-tr.pdf — no response).

**Limits.** Theory-heavy; equivalence of parsers is undecidable beyond simple classes,
so the advice is design restraint, not a check.

**Takeaways for Everygraph.** Principle 2 is a test: wherever two readers of one format
exist (`Container::open` vs `verify`; later a browser `.egmap` reader vs the Rust one;
our Parquet wrapper vs DuckDB/pyarrow), differential fuzz them and require the same
accept/reject and the same values. The container fuzz target already does the first
pair. Cost: one target per new reader. Our formats keep length fields (context-
sensitive by nature); the mitigation is R-lengths in bratus-2017-parser.

**Safe claims and do-not-claim.** Safe: "length fields make a format context-sensitive
(Sassaman et al.)". Do not cite the journal version as read.

**Citation leads.** Kaminsky, Patterson, Sassaman "PKI layer cake" (FC 2010);
Bratus et al. ;login: 2011 "Exploit programming"; Bangert & Zeldovich Nail (OSDI 2014).

**Decision proposed.** adopt (differential rule for any second reader); otherwise monitor.
