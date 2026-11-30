---
id: pang-1993-sort
title: "Memory-Adaptive External Sorting"
authors: HweeHwa Pang, Michael J. Carey, Miron Livny
year: 1993
venue: VLDB 1993
doi: none (VLDB)
fulltext: https://www.vldb.org/conf/1993/P618.PDF
local: /home/tux/graphlab/papers/io-memory/1993-pang-memory-adaptive-sort.pdf sha256:e69831ecf8e8d8ea09a670d2acc306ad0dc6a7cc5f1beaf9c92befe0480c7268
code: none (simulation)
record: pending (Semantic Scholar HTTP 429 on 2026-11-30); data from the paper
read: full
read_parts: [all 11 pages: §§ 1–7, Tables 1–9, Figs. 1–13 (the scan's OCR text; plot values only where the text states them)]
retrieved: 2026-11-30
area: r1-ooc
cites: []
cited_by: []
---
**Problem and contract.** External sorts whose memory is taken away and given back during
the run, by higher-priority work. The sort must keep progressing and use extra memory when
it comes.

**How it works.** Three ways to handle a shortage in the merge phase: **suspend** the sort;
**page** its buffers (MRU paging, the DBMS's or OS's way); or **dynamic splitting**: the
sort itself splits the current merge step into sub-steps that fit, and combines steps again
when memory returns (§ 3.2). In the split phase, replacement selection with block writes
(N = 6 pages) gives memory back fast; Quicksort must finish a run first (§ 3.1).

**Results, with their conditions.** A simulation (DeNet) of a 1993 machine: 20 MIPS CPU,
one disk, 8 KB pages, 20 MB relation, 0.3 MB memory in the baseline, Poisson streams of
small and large memory requests (§ 4). Baseline response times: 141 s (repl6, opt, split)
to 320 s (quick, opt, susp) (Fig. 6, Tables 7–9). Splitting beats paging, and paging beats
suspension, in every setting; the gap grows when memory is small or fluctuations are large
(paging's extra I/O "is proportional to the extent of the memory shortage", and paging
"is unable to utilize memory that is in excess of its initial memory allocation") (§§ 5.2,
5.4).

**Limits.** Simulation only, HDD-era costs; a single sort at a time.

**Takeaways for Everygraph.**
- The classic statement of synthesis § 4's rule: **the algorithm, not the pager, should
  adapt to memory**. Paging (our mapped regime under pressure, or swapping) costs extra I/O
  in proportion to the shortfall and cannot use memory that arrives later. Same direction
  as Crotty'22 and Kuiper'24, thirty years earlier and from a simulation. Where: T7, #296.
- Give memory back in small steps (block writes) so that a request is served without
  draining the whole operator: for Leiden's buckets (#60), spill in blocks, not all at
  once.

**Safe claims and do-not-claim.**
- Safe: in their simulation, dynamic splitting was faster than paging, and paging than
  suspension, across all memory sizes and fluctuation patterns tested.
- Do not claim: any time on modern hardware.

**Citation leads.** Partially preemptible hash joins (Pang, Carey, Livny, SIGMOD'93; scan
only, not read: see missing.md); Zhang and Larson 1997 (dynamic memory mergesort); DBMIN
(Chou and DeWitt; card `chou-1985-dbmin` in r11, read in full there).

**Decision proposed.** evidence for T7 and § 3 (operators that give memory back).
