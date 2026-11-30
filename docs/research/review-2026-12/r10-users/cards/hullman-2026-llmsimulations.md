---
id: hullman-2026-llmsimulations
title: "This human study did not involve human subjects: Validating LLM simulations as behavioral evidence"
authors: Jessica Hullman, David Broska, Huaman Sun, Aaron Shaw
year: 2026
venue: arXiv preprint (cs.AI)
arxiv: 2602.15785
record: datacite:10.48550/arXiv.2602.15785
fulltext: https://arxiv.org/pdf/2602.15785 (v1)
local: /home/tux/graphlab/papers/r10-users/2026-humanstudy-llmsim.pdf sha256:4e70dc188e6a667f72f1ad0103c16d57724ded3bdd27a2451de663c944c3bbcc
read: partial
read_parts: [abstract, §1, §2, §3 (heuristic validation and its threats), §4.1, §5 statistical calibration (overview); appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** When can LLM-simulated participants support valid inference about
people? A methods paper for behavioural experiments.

**How it works (§3–5).** Two strategies. *Heuristic validation* ("validate then simulate"):
show that simulated and human responses match in some setting, then treat them as
interchangeable; useful for exploration, but without the guarantees confirmatory research
needs, and threatened by training leakage, prompt sensitivity and shifts between the
validated and the new setting. *Statistical calibration*: collect a small human sample
beside many simulations and correct the simulated estimate with it (prediction-powered
inference and related estimators, §5); under explicit assumptions (human sample drawn from
the same scenarios, independent and identically distributed) the estimate is valid and
more precise than the human sample alone.

**Results, with their conditions.** A framework and assumptions, with examples from the
literature; no new experiment.

**Limits.** Written for social-science experiments with causal effects; usability task
success fits the frame only loosely.

**Takeaways for Everygraph.** This gives the only route by which agent sessions could ever
contribute to a *claim*: pair them with a small study of people on the same tasks and
calibrate. Without the human sample, agent results stay exploratory, as the DECISIONS row
already says. If a study with people is run after 0.1 (m8-08, "advisable"), run the same
tasks through the agent harness at the same time, so that the agent runs can later be
calibrated and reused. Where: m8-08, the DECISIONS row. Cost: none now.

**Safe claims and do-not-claim.** Safe: "LLM simulations support confirmatory claims only
with a human sample and a statistical correction (Hullman et al. 2026)". Do not cite it as
endorsing agent-only usability claims.

**Citation leads.** Angelopoulos et al. 2023 (prediction-powered inference); Egami et al.
2024 (design-based supervised learning); Manning and Horton 2025.

**Decision proposed.** adopt (frame for what agent sessions may claim; plan the paired
human study after 0.1).
