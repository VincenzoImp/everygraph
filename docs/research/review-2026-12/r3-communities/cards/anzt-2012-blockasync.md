---
id: anzt-2012-blockasync
title: A Block-Asynchronous Relaxation Method for Graphics Processing Units
authors: Hartwig Anzt, Stanimire Tomov, Jack Dongarra, Vincent Heuveline
year: 2012
venue: Euro-Par 2012 workshops / IPDPS 2012 workshops (venue not resolved through an API)
record: none (author copy on netlib; DOI not resolved)
fulltext: https://netlib.org/utk/people/JackDongarra/PAPERS/europar-2012-block-asunc-relax-gpu.pdf
local: /home/tux/graphlab/papers/r3-communities/2012-anzt-blockasync.pdf sha256:a9fe1ab6f2380cd9381a3e93d7412e2bbc8ff9d3d446a633fa30f989408aeaee
code: none
read: abstract
read_parts: [abstract, §I, method paragraph on async-(k) (local Jacobi iterations inside a thread block, asynchronous updates across blocks)]
retrieved: 2026-11-30
cites: []
cited_by: []
area: r3-communities
---
Linear relaxation on GPUs: several local iterations inside each block (subdomain),
asynchronous updates across blocks. **Takeaway.** Only a loose precedent for option B:
the local/global split is the same idea, but across blocks it is asynchronous (not
deterministic), and it solves linear systems, not a combinatorial objective. **Safe
claims.** "Block-local iteration with coarser global coupling is an established
relaxation scheme". **Do not claim** it supports deterministic block schedules.
**Citation leads.** Chazan–Miranker (chaotic relaxation); domain decomposition.
**Decision proposed.** reject as evidence for B beyond the analogy.
