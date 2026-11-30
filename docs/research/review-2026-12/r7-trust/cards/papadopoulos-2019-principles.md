---
id: papadopoulos-2019-principles
title: Methodological principles for reproducible performance evaluation in cloud computing
authors: Alessandro Vittorio Papadopoulos, Laurens Versluis, Andre Bauer, Nikolas Herbst, Joakim von Kistowski, Ahmed Ali-Eldin, Cristina L. Abad, Jose Nelson Amaral, Petr Tuma, Alexandru Iosup
year: 2019
venue: IEEE Transactions on Software Engineering 47(8), pp. 1528-1543 (issue 2021; early access 2019)
doi: 10.1109/TSE.2019.2927908
record: crossref:10.1109/TSE.2019.2927908 (s2:fe6a43a5eaf71bcf33d213a21bca4d0766e5056a)
fulltext: https://www.es.mdu.se/pdf_publications/5558.pdf (author preprint, 16 pages)
local: /home/tux/graphlab/papers/r7-trust/2019-papadopoulos-principles.pdf sha256:418104c4e6ddae029d71c2a07ba2e8315d55e72d9faf957b39dafe7d4d8fbbbf
read: partial
read_parts: [abstract, §1, §2.3 principles P1-P8 with violation examples, §2.4, §4.1 and §4.3 (literature review results, Fig. 5 text); §3 SPEC Cloud IaaS use case skimmed]
retrieved: 2026-11-30
area: r7-trust
cites: [hoefler-2015-benchmarking, abedi-2017-rmit]
cited_by: []
---
**Problem and contract.** A SPEC RG Cloud group consensus: eight minimal principles for
cloud performance experiments, a check against SPEC Cloud IaaS 2018, and a systematic
review of 98 cloud papers (2012-2017, top venues, two reviewers each).

**How it works.** P1 repeated experiments: identify sources of variability, decide the
repetitions, quantify confidence. P2 workload and configuration coverage (possibly
randomized). P3 experimental setup description. P4 open artifact (versioned, time-stamped).
P5 probabilistic result description (distribution, aggregate, variation, confidence; box,
violin, ECDF plots; tails). P6 statistical evaluation of claims. P7 units. P8 cost
(model, accounted resource use, charged cost).

**Results, with their conditions.** § 4.3, Fig. 5: more than two-thirds of papers run no
repeated experiments or long runs and only 21% do both (P1); < 47% cover multiple
configurations (P2); > 52% fully describe the setup (P3); > 70% release neither code nor
data (P4); > 63% report no variance (P5); P6 absent in > 90%; P7 met by > 85%; P8 absent in
> 63%.

**Limits.** Cloud-specific (P8 cost); principles are minimal and partly generic; no
experiment shows that following them changes conclusions; inter-reviewer kappa was low
for some principles (§ 4.2, explained by skewed classes).

**Takeaways for Everygraph.**
1. A checklist for the public benchmark page (m8-03): our harness already gives P1 (n = 6,
   intervals), P3 (fingerprint, spec hash), P4 (specs and result files in the repo), P5
   (median + rank CI), P7. Missing: P5 tails and spread plots for multi-modal cases; P2
   "randomized configurations" (we fix graphs and thread counts; see Mytkowicz setup
   randomization); P8 maps to our resource view (m9-17: energy, memory over time).
2. Use it as the reviewer-facing structure of the methods page: one paragraph per P1-P8.
   Cost: docs only.

**Safe claims and do-not-claim.** Safe: "our method page follows the eight SPEC RG
principles (Papadopoulos et al. 2019)". Do not claim it is a validated standard; it is a
consensus list.

**Citation leads.** DataMill (randomized environments, ref [46]); Iosup et al. on cloud
benchmarking challenges; SPEC Cloud IaaS 2018; Folkerts et al. (cloud benchmarking).

**Decision proposed.** adopt as the outline of the m8-03 methods page.
