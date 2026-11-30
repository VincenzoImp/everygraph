---
id: chou-1985-dbmin
title: An Evaluation of Buffer Management Strategies for Relational Database Systems
authors: Hong-Tai Chou, David J. DeWitt
year: 1985
venue: VLDB 1985, pp. 127–141 (journal version Algorithmica 1(1–4), 1986)
doi: none for VLDB; journal 10.1007/BF01840450
record: Crossref 10.1007/bf01840450 (journal version)
fulltext: https://www.vldb.org/conf/1985/P127.PDF
local: /home/tux/graphlab/papers/r11-architecture/1985-chou-dbmin.pdf sha256:d61053c8cc979b7aa95b30817b6cab1deb96479395d4def0774c0a9b254eed04
read: full
read_parts: [§1–§5 in the OCR text; the figures of §4 (throughput curves) are not legible in the scan and were not used]
retrieved: 2026-11-30
area: r11-architecture
cites: [sacco-1982-hotset]
cited_by: [oneil-1993-lruk, zukowski-2007-cscans]
---
First read by a helper agent of this area. Read in full by the area on 2026-11-30
(continuation round) from the OCR text: §4 (simulation, six algorithms, load control) and
§5 added. The "looping sequential … MRU" statement is at lines 822–829 and 1014 of
`txt/1985-chou-dbmin.txt`.

**Problem and contract.** How to split one buffer pool among concurrent queries whose
access patterns are known from their plans.

**How it works.** The query locality set model splits each query's references into simple
patterns per file: straight, clustered, looping sequential, random. DBMIN gives each
file instance a locality set with a size and a local policy. For looping sequential
access: "The entire file that is being repeatedly scanned should be kept in memory if
possible. If the file is too large to fit in memory, an MRU replacement algorithm should
be used." A load controller admits a query only when the sum of its locality sets fits.

**Results, with their conditions.** Multi-user simulation of 1985: DBMIN 7–13% more
throughput than the hot-set algorithm; RAND, FIFO and CLOCK thrashed without load
control. No hit-against-memory curve for one looping scan was read.

§4.3 adds load control to the simple algorithms: with it, every simple algorithm beat the
working-set algorithm and came close to the hot set algorithm. The authors warn against
reading this literally: a feedback load controller "can only respond after an undesirable
condition has been detected", reacts badly to many small queries, and costs run-time
sampling, where DBMIN's controller is predictive (§4.3).

**Limits.** Small simulated relations; MRU argued from earlier work, not measured on one
long cyclic scan; locality-set sizes fixed in advance.

**Takeaways for Everygraph.** The planner already is a DBMIN-like admission controller:
each operation declares its state and readers, and the plan is refused when they do not
fit. The missing part is the policy for the looping-sequential adjacency when it does
not fit: MRU in an owned buffer, which hits as much as a pinned prefix
(`belady-1966-min` card's arithmetic). Where: a resident-prefix source (synthesis, design note 1).

**Safe claims and do-not-claim.** Safe: "QLSM/DBMIN recommends keeping a looping-
sequential file resident when possible and MRU otherwise." Do not claim that the paper
measured hits against buffer size for one looping scan.

**Citation leads.** Thorington and Irwin 1972 (MRU for cyclic references, not traced);
Sacco and Schkolnick, TODS 1986 (missing.md).

The full read adds one argument for planning the division before the run: predictive
admission from declared locality sets avoids the lag and the oscillation of a feedback
controller (§4.3). This matches T4's rule 4 (divide at plan time from the index).

**Decision proposed.** adopt as the model of the planner's memory allocation: a declared
locality set per holder, with admission control on their sum.
