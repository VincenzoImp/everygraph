---
id: miller-2026-mllmstress
title: Exploring MLLMs Perception of Network Visualization Principles
authors: Jacob Miller, Markus Wallinger, Ludwig Felder, Timo Brand, Henry Förster, Johannes Zink, Chunyang Chen, Stephen Kobourov
year: 2026
venue: IEEE TVCG (accepted 2026)
doi: 10.1109/TVCG.2026.3681983
arxiv: 2506.14611
record: crossref:10.1109/tvcg.2026.3681983
fulltext: https://arxiv.org/pdf/2506.14611 (v2, 2026-04-09)
local: /home/tux/graphlab/papers/r10-users/2026-mllm-networkprinciples.pdf sha256:ccd36187527f6d49260098ae78c5a40f65c7045ed7e5483a6152c3bc673f051a
read: partial
read_parts: [abstract, §1, §3 the replicated human study, §5 results (Fig. 3, Table 1 text), §6 discussion (skimmed)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Can multimodal LLMs replace human participants in a perception
study of node-link layouts? The authors replicate a human study in which people judged
which of two drawings of the same network (10, 25 or 50 nodes) has lower stress.

**How it works.** 45 pairs per setting, three instruction settings that mirror the human
groups (untrained, trained, expert), GPT-4o, Gemini-2.5 and Qwen2.5; then tuned prompts.

**Results, with their conditions.** Humans: 68% (untrained), 75% (trained), 78% (expert)
against a 33% guessing baseline. MLLMs in the trained setting: 77.3%, 81.5%, 78.7%; with
only the expert instruction they dropped (69.9%, 67.6%, 54.2%). On pairs with *equal*
stress the proprietary models were near 0%, worse than guessing, where humans were about
50% (§5, Fig. 3, Table 1). Tuned prompts beat trained humans by about 3–7 points. Models'
explanations used the same visual proxies people reported (even spread, uniform edge
lengths).

**Limits.** One holistic judgment on small layouts; aggregate human accuracy vs individual
model runs; no zoomable maps.

**Takeaways for Everygraph.** Together with `li-2024-visiongraph` this bounds what an agent
can do from a screenshot of the map: holistic "which looks better/more spread" judgments
are near human level, but reading exact structure is not, and "no difference" is answered
badly. An agent session may comment on the map's overall look; every count, identity or
"these two are the same" judgment must come from the accessibility tree or the panels.
Where: m5-06 session protocol. Cost: none.

**Safe claims and do-not-claim.** Safe: "MLLMs matched trained humans on judging which of
two small layouts has lower stress, but failed on equal pairs (Miller et al. 2026)". Do not
generalize to reading counts or paths.

**Citation leads.** The original human stress-perception study ([38] in the paper, Mooney
et al.?); visual proxies of layout quality (r4 area).

**Decision proposed.** monitor.
