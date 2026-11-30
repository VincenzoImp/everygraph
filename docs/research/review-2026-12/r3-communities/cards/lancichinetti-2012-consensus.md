---
id: lancichinetti-2012-consensus
title: Consensus clustering in complex networks
authors: Andrea Lancichinetti, Santo Fortunato
year: 2012
venue: Scientific Reports 2:336
doi: 10.1038/srep00336
arxiv: 1203.6093
record: openalex W2070746915 (arXiv 1203.6093)
fulltext: https://arxiv.org/pdf/1203.6093
local: /home/tux/graphlab/papers/r3-communities/2012-lancichinetti-consensus.pdf sha256:a1b8aca40e4c74b7c83b9190eea846a52270f79234e89d786091cbd5eb5c44cb
code: none
read: abstract
read_parts: [abstract, introduction, method outline (threshold τ on the consensus matrix)]
retrieved: 2026-11-30
cites: []
cited_by: [jeub-2018-consensus, tabatabaee-2025-fastensemble]
area: r3-communities
---
Run a stochastic method n_P times, build the consensus (co-classification) matrix,
threshold at τ, re-cluster, repeat until stable. More stable and more accurate on LFR.
**Takeaway.** The baseline of consensus methods; our determinism makes one run
repeatable, not stable, so a seed ensemble is still the way to measure stability.
**Safe claims.** "Consensus improves stability and accuracy on LFR". **Do not claim** it
is affordable at Friendster scale. 
**Citation leads.** ECG; FastConsensus; jeub-2018-consensus.

**Decision proposed.** defer (offline).
