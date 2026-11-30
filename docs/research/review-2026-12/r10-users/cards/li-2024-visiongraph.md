---
id: li-2024-visiongraph
title: "VisionGraph: Leveraging Large Multimodal Models for Graph Theory Problems in Visual Context"
authors: Yunxin Li, Baotian Hu, Haoyuan Shi, Wei Wang, Longyue Wang, Min Zhang
year: 2024
venue: ICML 2024 (PMLR 235)
arxiv: 2405.04950
record: arxiv:2405.04950
fulltext: https://arxiv.org/pdf/2405.04950 (v1)
local: /home/tux/graphlab/papers/r10-users/2024-li-visiongraph.pdf sha256:83c2b8e9e5c7423ae8b7930108e46e62d510ac2fd55636cd04bd823fa695253a
read: partial
read_parts: [abstract, §1, §3 benchmark (Table 1), §4.1 perception results, Table 3, §4.2]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** How well do large multimodal models read a drawn node-link graph
(count nodes, list edges) and solve graph problems (connectivity, cycles, shortest path,
flow, matching, Hamiltonian path) from the picture?

**How it works.** A benchmark of rendered small graphs in easy, medium and hard sets by node
count (Table 1), with two perception questions and one problem per image. GPT-4V, Gemini
Pro, Qwen and fine-tuned open models are tested; the authors add a description-program-
reasoning chain.

**Results, with their conditions.** All models have "inferior perception accuracy for
graphical structures" (abstract). For edge recognition the error rate was higher than the
correct rate for every model (§4.1). Zero-shot connectivity accuracy: GPT-4V 46.49%, Gemini
40.97% (Table 3); fine-tuned open models reached about 62–68%.

**Limits.** Small synthetic drawings (tens of nodes); 2024 models; no maps, no zoom, no
regions.

**Takeaways for Everygraph.** A model reading a screenshot cannot be trusted to read
structure from a node-link picture even at tens of nodes. An agent-driven viewer session
must read counts and identities from the accessibility tree and the panels, never infer
them from the canvas. This also says that Everygraph's design choice to print exact counts
in text beside the map (caption, inspection panel) is what makes an agent session
possible at all. Where: m5-06 and m5-16 session protocol; m9-02 (an agent should call
tools, not look at the map). Cost: none. Test: ask an agent session to report a region's
node count from the canvas alone and from the panel; compare with the file.

**Safe claims and do-not-claim.** Safe: "multimodal models misread edges of small drawn
graphs more often than they read them right (Li et al. 2024)". Do not extrapolate the
numbers to current models; re-test.

**Citation leads.** NLGraph (Wang et al. 2023); GITA (Wei et al. 2024); VisionGraph
follow-ups 2025–2026.

**Decision proposed.** monitor (re-test with the model used for the sessions).
