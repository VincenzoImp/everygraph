---
id: moritz-2017-trustverify
title: "Trust, but Verify: Optimistic Visualizations of Approximate Queries for Exploring Big Data"
authors: Dominik Moritz, Danyel Fisher, Bolin Ding, Chi Wang
year: 2017
venue: CHI 2017
doi: 10.1145/3025453.3025456
record: crossref doi:10.1145/3025453.3025456
fulltext: https://idl.cs.washington.edu/files/2017-TrustButVerify-CHI.pdf
local: /home/tux/graphlab/papers/r4-maps/2017-moritz-trustverify.pdf sha256:25cc96b177a146d06bfc7cbc411cbade8c08147ddaed9968f146e43d74f4bb24
code: none
read: partial
read_parts: [abstract, introduction, study set-up (five data scientists); design sections skimmed]
retrieved: 2026-11-30
area: r4-maps
cites: []
cited_by: []
---
**Problem and contract.** Sampling gives fast approximate answers but costs trust.
*Optimistic visualization*: show the approximate answer with its uncertainty at once,
compute the exact answer in the background, and let the analyst compare the two later
and recover from errors (Pangloss system).

**How it works.** Approximate results carry error bars; each approximate view is
remembered; when the exact result arrives, the system shows whether the approximate one
was right, and the analyst can revisit decisions.

**Results.** A lab study with five expert analysts and three case studies at Microsoft:
analysts "felt more confident" and used the exact result to check preliminary findings
(abstract). Qualitative; small sample.

**Limits.** Five participants; aggregate queries only.

**Takeaways for Everygraph.**
- *Approximation must be labelled and later verifiable.* Our design already marks
  approximate results (choices.md E1) and requires exact figures when a phase ends
  (ux-contract G-9). This paper supports one more rule for any progressive or sampled
  view: keep the approximate state and show the difference once the exact one is in.
  Where: ux-contract §4.6 and the notebook cards. Cost: low.

**Safe claims and do-not-claim.** Safe: "a small study found analysts used exact
follow-ups to verify approximate views". Do not generalize from five users.

**Citation leads.** BlinkDB; Fisher et al. "Trust me, I'm partially right" (CHI 2012);
Zgraggen et al. 2017.

**Decision proposed.** adopt as a design rule (low cost).
