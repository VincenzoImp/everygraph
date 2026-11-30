---
id: seshadri-2026-lostinsimulation
title: "Lost in Simulation: LLM-Simulated Users are Unreliable Proxies for Human Users in Agentic Evaluations"
authors: Preethi Seshadri, Samuel Cahyawijaya, Ayomide Odumakinde, Sameer Singh, Seraphina Goldfarb-Tarrant
year: 2026
venue: arXiv preprint (cs.HC)
arxiv: 2601.17087
record: datacite:10.48550/arXiv.2601.17087
fulltext: https://arxiv.org/pdf/2601.17087 (v2)
local: /home/tux/graphlab/papers/r10-users/2026-lostinsimulation.pdf sha256:0ebbda276abddbfc195e27e09dd9fb2397cd788984bc9c14ba91f08f10dd9761
read: partial
read_parts: [abstract, §1, §3 study design, results summary]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
A study with participants in the United States, India, Kenya and Nigeria (Prolific and
snowball sampling), each doing 4 of 18 τ-bench retail tasks with a GPT-4o agent, compared
with LLM-simulated users on the same tasks. Agent success varied by up to 9 percentage
points with the choice of simulator LLM; simulation underestimated success on hard tasks
and overestimated it on moderate ones; calibration was worst for AAVE and Indian English
speakers; simulated users asked more questions and were more polite, and surfaced
different failure patterns (abstract, §3).

**Takeaway for Everygraph.** Results of agent sessions depend on which model plays the
user; m5-06 and m8-08 should record the model and version with every session and, where
cheap, run two different models and report both. With `zhou-2026-sim2real`: agent outcomes
are miscalibrated in both directions, so they cannot estimate a rate.

**Safe claims and do-not-claim.** Safe: "simulated-user results vary with the simulator
model and are miscalibrated against people (Seshadri et al. 2026)". Do not cite the
dialect findings for Everygraph's users; they concern conversational English.

**Citation leads.** τ-bench; zhou-2026-sim2real.

**Decision proposed.** adopt (record the model; two models where cheap).
