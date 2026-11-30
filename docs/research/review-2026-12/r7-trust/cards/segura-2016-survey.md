---
id: segura-2016-survey
title: A Survey on Metamorphic Testing
authors: Sergio Segura, Gordon Fraser, Ana B. Sánchez, Antonio Ruiz-Cortés
year: 2016
venue: IEEE TSE 42(9), 805-824
doi: 10.1109/TSE.2016.2532875
record: crossref:10.1109/TSE.2016.2532875 (s2:59aae60c09f779c8581a5f23711e6b0310198424, openAccess GREEN, CC BY-NC-ND)
fulltext: https://idus.us.es/bitstreams/d8fffc33-4eb5-4bb4-a3d6-c4ddab3f7cb6/download (authors' version, idUS, Univ. Sevilla handle 11441/38271)
local: /home/tux/graphlab/papers/r7-trust/2016-segura-metamorphic-survey.pdf sha256:2e7996d42db8bf5bfc163ab6ad36cc897bf3fe0376d486aadcb10e47f88b1a0b
read: partial
read_parts: [abstract, §1-2, §4.1-4.3, §6.1-6.6, §7 (Challenges 1-6); §5 application domains skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [chen-2018-metamorphic, ba-2026-coverage, rigger-2022-intramorphic]
---
**Problem and contract.** A systematic survey of 119 papers on metamorphic testing (MT),
1998-2015: how relations (MRs) are built and chosen, how source inputs are generated, where
MT was applied, and how papers evaluate it. No new experiment.

**How it works.** Literature review with stated search and selection (§3). The relevant parts
are §4.1 (properties of good MRs), §4.3 (source test cases), §6 (evaluation practice) and §7
(open challenges). The idUS deposit also holds a 159-page technical report (v1.3) with the
per-paper tables; I stored it but did not read it
(`/home/tux/graphlab/papers/r7-trust/2016-segura-metamorphic-report-v1.3.pdf`).

**Results, with their conditions.** All are secondary evidence, summarised from cited studies:
- Good MRs make the follow-up execution *differ* from the source one (Chen et al. [27];
  confirmed by several studies; Cao et al. [47]: 83 faulty programs, fault detection correlates
  with distance between execution profiles, branch-coverage Manhattan distance) (§4.1).
- MRs "in the form of equalities or linear equations" and MRs close to the implementation
  were less effective; good MRs come from the *semantics* of the problem (Mayer & Guderlei
  [38], determinant programs with seeded faults) (§4.1). Contradicted by [27]: no settled
  guideline (Challenge 1).
- MRs targeting *components* beat MRs on the whole system (Just & Schweiggert [49,50];
  Xie et al. [51]) (§4.1).
- Composing MRs works when the parts have similar "tightness" (Liu et al. [54]) (§4.2).
- Random source inputs beat hand-written ones as seeds for MRs in [68], [69] (§4.3).
- Papers use mostly 5-9 MRs (39%); "fewer than 10 is usually sufficient" (Fig. 9, §6.4).
- Liu et al. [4] (TSE 2014): 3-6 diverse MRs, even ad hoc, had fault detection similar to a
  full oracle on five algorithmic programs (§6.6).
- About 295 real faults found by MT in 36 tools by 2015 (§6.3); most evaluations use mutants.

**Limits.** Survey-level claims; the strength of each depends on small studies with seeded
faults in small programs (§6.1: sizes 12-12,795 LOC). "Fewer than 10 MRs suffice" is a count
of what papers did, not a measured saturation. Effectiveness metrics are mutation score and
fault-detection ratio (§6.5), which inherit the limits in just-2014-mutants.

**Takeaways for Everygraph.**
1. *Order of m3-16's relations.* The surveyed evidence ranks relations by how different the
   follow-up run is and by tightness. For graph kernels this favours R2 disjoint union and
   R3 induced subgraph (different sizes, different chunk boundaries, exact composition), R5
   reverse (different adjacency source), R7 scaling by 2^k (bit-exact, very tight) over R1
   relabel (same structure, mostly same paths) and R12 isolated nodes (loose: few paths
   change). Cheapest test: measure each relation's kill count on the seeded bugs and on
   cargo-mutants mutants of one kernel (see ba-2026-coverage for a cheaper proxy).
2. *Component-level relations.* Put relations on the edge-map framework and the reducers
   (m3-01) as well as on whole kernels; the survey's evidence favours component MRs.
3. *Stop at about 10.* The plan's R1-R13 is at the high end; build 5-6 diverse ones first,
   measure, then decide whether R8-R10, R12 earn their CI time.
4. Seeds for MRs should be random generated graphs plus the hand corpus, not the corpus alone.

**Safe claims and do-not-claim.** Safe: "a survey of 119 papers found MT applied widely and
mostly evaluated with mutants; good relations change the execution and are derived from the
semantics". Do not claim "3-6 relations equal an oracle" as a general law: it is one study of
five small programs (Liu et al. 2014), cited here second-hand.

**Citation leads.** Liu, Kuo, Towey, Chen, "How effectively does metamorphic testing
alleviate the oracle problem?", TSE 40(1) 2014; Mayer & Guderlei, COMPSAC 2006 [38]; Cao et al.
[47] (MR effectiveness vs test-case dissimilarity); (from memory, verify) Segura et al. 2018,
"Metamorphic relation patterns for query-based systems" (MET workshop) - directly relevant to
m7 views; Chen et al. 2016 METRIC (category-choice MR identification).

**Decision proposed.** adopt as the guideline source for m3-16's ordering and size (with the
caveats above); chase Liu 2014 and Segura 2018 patterns.
