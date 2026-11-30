---
id: naor-2001-antipersistence
title: "Anti-persistence: History Independent Data Structures"
authors: Moni Naor, Vanessa Teague
year: 2001
venue: STOC 2001
doi: 10.1145/380752.380844
record: crossref:10.1145/380752.380844 (via Crossref search, pass 2)
fulltext: https://www.wisdom.weizmann.ac.il/~naor/PAPERS/history.pdf (author page, full version of 9 August 2001)
local: /home/tux/graphlab/papers/r9-dynamic/2001-naor-antipersistence.pdf sha256:3eb7bd3447f6a54c8a47c90fe473d38faa87adf606640698db925aee901d863c
code: none
read: partial
read_parts: [abstract, §1, §2 definitions (weak and strong history independence), canonical representations discussion]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: [bender-2016-antipersistence]
---
**Problem and contract.** Data structures whose memory representation reveals nothing
about the order of past operations — only the current content.

**How it works.** Definitions of weak and strong history independence (§2); a structure
is strongly history independent when every sequence of operations reaching the same
content yields the same distribution of representations — canonical representations
are the simplest way. Constructions: open-addressing hash tables, dynamic perfect
hashing, history-independent memory allocation.

**Results, with their conditions.** Theory and constructions; no system measurements.

**Limits.** Privacy motivation; dictionaries only.

**Takeaways for Everygraph.**
- *Vocabulary for ADR 0028 A3.* "A merged run is byte-identical to the run an encoder
  writes for the same pairs" means the run encoding is a canonical representation:
  strongly history independent with respect to how runs were merged. Write it that way
  in m9-11, and test it as such (any merge order, same bytes).
- *But Everygraph's ids are deliberately history-dependent*: graph order after appends is
  "the base, then each segment's new ids in first-appearance order" (S3). So the whole
  file is history independent only *given the batch sequence*. The graph identity should
  reflect exactly that: a function of the ordered batches, not of the physical runs
  (synthesis R1).

**Safe claims and do-not-claim.** Safe: "A canonical representation is strongly history
independent (Naor & Teague 2001)." Do not claim privacy properties for `.eg`.

**Citation leads.** Hartline et al. (Algorithmica 2005, characterization; missing);
Bender et al. 2016 (history-independent PMA and B-tree).

**Decision proposed.** adopt the vocabulary for m9-11.
