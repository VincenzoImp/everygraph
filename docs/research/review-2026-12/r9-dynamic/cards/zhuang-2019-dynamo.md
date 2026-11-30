---
id: zhuang-2019-dynamo
title: "DynaMo: Dynamic Community Detection by Incrementally Maximizing Modularity"
authors: Di Zhuang, J. Morris Chang, Mingchen Li
year: 2019
venue: IEEE TKDE (online 2019; arXiv 1709.08350)
arxiv: 1709.08350
doi: 10.1109/tkde.2019.2951419
record: crossref:10.1109/tkde.2019.2951419; arxiv:1709.08350
fulltext: https://arxiv.org/pdf/1709.08350
local: /home/tux/graphlab/papers/r9-dynamic/2019-zhuang-dynamo.pdf sha256:660102f60cfb176ba35d33cd44be9a5d0c4e44006555899babdc87b2cd598634
code: https://github.com/nogrady/dynamo [MIT, checked through the GitHub API] (not cloned)
read: partial
read_parts: [abstract, §1, method overview (incremental modularity gain per change type)]
retrieved: 2026-11-30
area: r9-dynamic
cites: []
cited_by: []
---
**Problem and contract.** Update a modularity-based partition after edge and node
changes, as good as rerunning Louvain on each snapshot but faster.

**How it works.** Each kind of change (intra- or inter-community edge addition or
removal, node addition or removal) gets a rule for which vertices to re-examine, with
incremental modularity gains; then Louvain-style moves on those (method section).

**Results, with their conditions.** Better than Louvain and five dynamic algorithms on 6
real and 10,000 synthetic networks (abstract); tables not read.

**Limits.** Sequential; history-dependent like every incremental method.

**Takeaways for Everygraph.** One more instance of the pattern "warm start + affected
set": nothing beyond `sahu-2024-dfleiden`. Confirms the family; no new decision.

**Safe claims and do-not-claim.** Safe: "DynaMo updates modularity communities by rules
per change type." No numbers.

**Citation leads.** Aynaud & Guillaume; Rossetti & Cazabet survey.

**Decision proposed.** monitor.
