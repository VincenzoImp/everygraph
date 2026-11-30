---
id: chen-2018-metamorphic
title: "Metamorphic Testing: A Review of Challenges and Opportunities"
authors: Tsong Yueh Chen, Fei-Ching Kuo, Huai Liu, Pak-Lok Poon, Dave Towey, T. H. Tse, Zhi Quan Zhou
year: 2018
venue: ACM Computing Surveys 51(1), art. 4
doi: 10.1145/3143561
record: crossref:10.1145/3143561
fulltext: local copy already in the testing corpus (source recorded in docs/research/sota-testing.md)
local: /home/tux/graphlab/papers/testing/2018-chen-metamorphic-review.pdf sha256:530361c287c8eae9ae0ded762b9a6bcfb151fe9a576d6e25e7a8c57256a04786
read: partial
read_parts: [abstract, §1-3, §4.1 (state of the art, Challenges 1-2), §4.2 (Challenge 3), §5.1; §5.2-8 skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [segura-2016-survey]
cited_by: [zhuang-2023-gamera]
---
**Problem and contract.** A position review by the founders of MT: definitions (MR, source
and follow-up inputs, metamorphic group; §2.2), common misunderstandings (§3), evidence and
open challenges (§4-5). It has no taxonomy of relation patterns; it defers to Segura et al.

**How it works.** Definitions 1-4 (§2.2). An MR is a *necessary* property over several inputs
and outputs. Example 1 is a graph: |SP(G,a,b)| = |SP(G,b,a)| for an undirected shortest path.
Concept 1 (§3): a property of one execution (e.g. -1 ≤ sin x ≤ 1) is not an MR - in our terms,
the oracle's invariants are not metamorphic relations.

**Results, with their conditions.** Secondary, from cited studies:
- Liu et al. [55]: on six subject programs, an average of 3-6 diverse MRs revealed at least
  90% of the faults that an oracle could detect (§4.1). Mutants in small programs.
- Chen et al. [16]: in a gene-regulatory-network program, a real fault was found by the MR
  "add a zero-weight edge" (§4.1).
- Le et al. (EMI, [50]): one simple MR (delete code not executed on input I) found more than
  100 GCC/LLVM bugs, while Tao et al.'s earlier compiler MRs found 2: "the choice of MR has a
  significant impact" (§4.2).
- MT found 3 real faults in the Siemens suite, long used as a benchmark (§4.2).
- MT detects more faults than assertion checking at a slightly higher cost (§4.1, refs 41, 97).

**Limits.** The authors (Challenge 1): no comprehensive study; small subjects; contradictory
results on which MRs are good; MR selection guidelines are "qualitative" (Challenge 2). MRs
are tested, not proved; passing gives no guarantee (§5.1). The review argues for MT
from the authors' own work; the EMI comparison mixes two different tools and generators.

**Takeaways for Everygraph.**
1. *The oracle families.* The oracle README counts "invariants" and "identity across
   configurations" as families; by Chen's definitions the first is single-run checking and the
   second is differential testing (same input, several implementations). Only m3-16 adds true
   MRs. Say so in `oracle/README.md` to keep the "≥ 2 independent families" count honest.
2. *Zero-weight edges.* R11's "add a zero-weight arc u→v ⇒ d(v) ≤ d(u)" has independent
   support here (a real fault) and in GraphFuzz (yan-2025-graphfuzz). Keep R11 early.
3. *One simple, very different MR can dominate.* EMI's lesson: pick relations whose follow-up
   run takes very different internal paths (other chunking, other source, other regime).
   For us: run each relation's follow-up under a *different* configuration from the source
   run (e.g. source in memory, follow-up out-of-core), so one relation also exercises regimes.
   Cost: none beyond the plug-in harness.
4. *Proof direction (§5.1).* For integer kernels, an MR proved once (e.g. relabel
   equivariance by construction, "no kernel reads node ids except to break ties") turns tests
   into extrapolation. Not worth tooling; worth one line in the semantics spec per kernel.

**Safe claims and do-not-claim.** Safe: "a small number of diverse MRs approached an oracle's
fault detection in one study of six programs (Liu et al., cited by Chen et al. 2018)". Do not
claim that MRs replace references, or that the 90% figure holds for graph kernels.

**Citation leads.** Liu et al. TSE 2014 [55]; Le, Afshari, Su, EMI, PLDI 2014 [50]; Chen et
al. 2009 gene-network MT [16]; METRIC [25]; semi-proving [27, 29] (refs as numbered in the review).

**Decision proposed.** adopt (definitions and the "different execution" criterion); reword
the oracle README's family names.
