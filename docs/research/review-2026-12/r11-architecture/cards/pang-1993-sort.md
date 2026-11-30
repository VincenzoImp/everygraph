---
id: pang-1993-sort
title: Memory-Adaptive External Sorting
authors: HweeHwa Pang, Michael J. Carey, Miron Livny
year: 1993
venue: VLDB 1993, pp. 618–629
doi: none
record: Semantic Scholar 2e8b99e1c07b4ef63606cc983b736f24f0de72e0
fulltext: https://www.vldb.org/conf/1993/P618.PDF (copy fetched by the earlier review)
local: /home/tux/graphlab/papers/io-memory/1993-pang-memory-adaptive-sort.pdf sha256:e69831ecf8e8d8ea09a670d2acc306ad0dc6a7cc5f1beaf9c92befe0480c7268
read: partial
read_parts: [§1–§3, start of §5.2–5.3, Tables 6–7, §7]
cites: [pang-1993-pphj]
cited_by: [zhang-1997-mergesort, davison-1994-mcrhj]
retrieved: 2026-11-30
area: r11-architecture
---
Read by a helper agent of this area.

**Problem and contract.** The system takes memory from a running external sort and gives
it back; the sort keeps running.

**How it works.** In the split phase, replacement selection can release memory at once;
quicksort must finish its run first. In the merge phase: suspension, MRU paging of input
buffers, or dynamic splitting of a merge step into sub-steps that fit, combined again when
memory returns.

**Results, with their conditions.** Simulation. With fixed memory, response time is flat
from 0.6 MB until 20 MB, where it drops suddenly because the relation then sorts in
memory (Table 6 text): a cliff. Under fluctuating memory, dynamic splitting 178 s, paging
228 s, suspension 307 s (Table 7, quicksort with naive merge). Adaptation delay under
1 ms.

**Takeaways for Everygraph.** Evidence that "flat, then a drop at full fit" is structural
for algorithms that only gain from memory when everything fits. Splitting work into units
that fit is the shape O1 copies: resident blocks and streamed blocks.

**Safe claims and do-not-claim.** Safe: "in simulation, dynamic splitting beat paging and
suspension." Do not claim real-system measurements.

**Decision proposed.** monitor (background on the cliff mechanism).
