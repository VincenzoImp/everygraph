---
id: oneil-1993-lruk
title: The LRU-K Page Replacement Algorithm for Database Disk Buffering
authors: Elizabeth J. O'Neil, Patrick E. O'Neil, Gerhard Weikum
year: 1993
venue: SIGMOD 1993, pp. 297–306
doi: 10.1145/170035.170081
record: Crossref 10.1145/170035.170081
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/1993-oneil-lruk.pdf sha256:009e3b51298ed6188f2fec5e07015a46896a528e0ab96881ebf21e5fc1bb9922
read: full
read_parts: [§1–§5, Fig. 2.1 pseudocode, Tables 4.1–4.3, references]
retrieved: 2026-11-30
area: r11-architecture
cites: [chou-1985-dbmin, sacco-1982-hotset]
cited_by: [johnson-1994-2q, megiddo-2003-arc]
---
**Problem and contract.** LRU keeps a page for a long time after one reference, so it
cannot tell frequently used pages from rarely used ones (Example 1.1: B-tree leaves
against record pages) and lets one-time scans flush hot pages (Example 1.2). LRU-K ranks
pages by their backward K-distance, the time back to the K-th most recent reference.

**How it works.**
- Victim = the page with the largest backward K-distance; pages with fewer than K
  references (distance ∞) go first, with LRU among them (Def. 2.2).
- *Correlated Reference Period* (§2.1.1): references within a short time-out (about 5 s)
  count as one, and a new page is not dropped inside it.
- *Retained Information Period* (§2.1.2): the history HIST(p) is kept for pages that are no
  longer in memory (about 200 s, from the Five Minute Rule), otherwise a page referenced
  at intervals just above its residence time is never seen twice.
- Fig. 2.1 gives the pseudocode; a search tree finds the victim in practice.
- Optimality (§3): under the *independent reference model* (each page has a fixed
  reference probability), LRU-K is the best rule given the last K references; the
  expected cost with m buffers is below any other rule's with m − 1 buffers (Theorem 3.3,
  proof in the technical report).

**Results, with their conditions.** Simulation of a prototype buffer manager.
- Two pools (100 hot, 10,000 cold pages, alternating references; Table 4.1): at B = 60
  buffers LRU-2 hits 0.291; LRU-1 needs about 140 buffers for the same ratio, so
  B(1)/B(2) = 2.3. LRU-3 is closer to the optimum A0, but adapts more slowly.
- Zipf 80-20 over 1,000 pages (Table 4.2): smaller gains (milder skew).
- One-hour OLTP trace of a bank, about 470,000 references to a 20 GB CODASYL database
  (Table 4.3): LRU-2 more than doubles the hit ratio of LRU-1 at ≤ 600 buffers; at 1,400
  buffers (the Five-Minute-Rule size) B(1)/B(2) = 1.5; above about 3,000 the policies tie.

**Limits.** The optimality result rests on the independent reference model. A cyclic scan
breaks it completely: every page has the same reference interval, longer than the cache.
In such a scan each page is evicted before its second reference, so LRU-K behaves as LRU
and keeps nothing (our inference; the paper does not test cyclic scans). History for
non-resident pages costs memory the paper leaves open (§5).

**Takeaways for Everygraph.** It does not address our case, where the scanned file is the
working set. Relevant only if a cache ever holds hot lists beside a scan (for example
point queries beside a streamed kernel). Then the two ideas worth copying are the
correlated-reference time-out and the retained history, not K > 2.

**Safe claims and do-not-claim.** Safe: "LRU-K resists one-time scans and, under the
independent reference model, is optimal given the last K references (O'Neil et al. 1993,
§3)". Do not claim it helps cyclic scans larger than the cache.

**Decision proposed.** reject for this problem (confirmed by the full read).
