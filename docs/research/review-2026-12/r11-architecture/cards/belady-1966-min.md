---
id: belady-1966-min
title: A Study of Replacement Algorithms for a Virtual-Storage Computer
authors: L. A. Belady
year: 1966
venue: IBM Systems Journal 5(2):78–101
doi: 10.1147/sj.52.0078
record: Crossref 10.1147/sj.52.0078
fulltext: owner download (2026-11-30)
local: /home/tux/graphlab/papers/r11-architecture/1966-belady-replacement.pdf sha256:10d63d2e833fd454ae8518c7b0c6cf60cb418b22e274521558f772b7f520ca1e
read: full
read_parts: [all 24 pages of the scan as text: probabilistic model (pp. 81–83), Class 1–3 algorithms (pp. 83–86), MIN and its special version (pp. 86–89), simulation (pp. 89–100), summary, appendix; the text layer of some figure pages is garbled, so figure values are not quoted]
retrieved: 2026-11-30
area: r11-architecture
cites: []
cited_by: [switakowski-2012-pbm]
---
**Problem and contract.** Which block to push out of memory when a new block must be
pulled in, for one program in a paged ("virtual-storage") machine with c blocks of memory
and s blocks of program. Cost = the number of pulls (misses); a special version also
counts pushes of changed blocks (write-backs).

**How it works.**
- Three classes of online rules (p. 81): Class 1 uses no history (RAND, FIFO); Class 2
  uses recent use (bits P "referenced" and A "changed": S-3, AR-1, T, ML; LT is LRU);
  Class 3 also keeps history of blocks outside memory (the Atlas rule).
- **MIN** (pp. 86–89) is offline: it needs the whole reference string from a pre-run. It
  delays each push decision until enough later references single out the block to
  push: a block referenced again before the next pull is "disqualified"; when c − 1 blocks
  are disqualified, the remaining one is the right victim. The steps use three registers
  (current, complete, temporary) and one index per block. Output: the minimum number of
  pulls k (k − c pushes for s > c) and, if wanted, the sequence of pushes.
- A special MIN marks changed blocks as active and minimizes pulls plus pushes; it can
  need slightly more pulls than plain MIN (p. 89).
- **Efficiency** of a rule = MIN pulls / the rule's pulls, so 0 < efficiency ≤ 1 (p. 89).

**Results, with their conditions.** IBM 7094 programs (8 sample programs, appendix)
traced by an interpreter (SIM). "In most cases, the simulated algorithms generated only
two to three times as many replacements as the theoretical minimum" (summary, p. 100).
Replacements fall steeply as blocks get smaller (about u/c^k with 1.5 < k < 2.5 across
half a dozen programs, p. 94), but drum latency and table size limit small blocks.
"Too much reliance on cumulative information actually resulted in lower efficiency"
(p. 100). The probabilistic model (random references) gives RAND's efficiency as a
function of s/c (Fig. 3).

**Limits.** One program at a time; 1960s programs; the paper does not state MIN in the
"evict the block used farthest in the future" form that later texts use, and it does not
analyse cyclic scans.

**Takeaways for Everygraph.** A pass over the adjacency in node order is fully known in
advance, so MIN is computable for it. The earlier helper's simulation (100 pages with 40
cached, 1,000 with 400; 4 and 11 passes) gave the same hits per pass after the first for
MIN, MRU, a pinned set and LRU with alternating direction (the cache size, when misses
bypass the cache), and 0 for forward LRU. That is our derivation, not Belady's text; the
script was not kept. Arithmetic check: for a pinned set of C bytes out of D, a pass reads
D − C; MRU on a cyclic string keeps C − 1 or C pages for the same reason. The full read
adds one point: Belady's special MIN counts write-backs too. Our streamed passes are
read-only, so plain MIN (pulls only) is the right bound for O1; if a holder ever spills
dirty state, the bound must count pushes as well.

**Safe claims and do-not-claim.** Safe: "MIN is optimal for the number of pulls given the
future reference string (Belady 1966, pp. 86–89)"; "heuristic rules made two to three
times the minimum number of replacements on Belady's programs". Do not claim that Belady
states the cyclic-scan result, or the "farthest next use" wording.

**Citation leads.** Mattson, Gecsei, Slutz, Traiger 1970 (stack algorithms, doi
10.1147/sj.92.0078, not fetched).

**Decision proposed.** adopt as the bound the cost model and its tests use (unchanged).
