---
id: leskovec-2010-kronecker
title: "Kronecker graphs: An approach to modeling networks"
authors: Jure Leskovec, Deepayan Chakrabarti, Jon Kleinberg, Christos Faloutsos, Zoubin Ghahramani
year: 2010
venue: Journal of Machine Learning Research 11:985–1042, 2010
doi: none
record: publisher page https://jmlr.org/papers/volume11/leskovec10a/leskovec10a.pdf (title page read; the DBLP API did not answer on 2026-11-30)
fulltext: https://jmlr.org/papers/volume11/leskovec10a/leskovec10a.pdf
local: /home/tux/graphlab/papers/r8-scale/2010-leskovec-kronecker.pdf sha256:9c2e4dfec4f5cb4196ac3ba775d0d1911f1c8b933e7611f0be624962b74b4f2b
read: abstract
read_parts: [abstract, §1, §2 patterns list]
retrieved: 2026-11-30
area: r8-scale
cites: [chakrabarti-2004-rmat]
cited_by: [graph500-2026-spec]
---
**Problem and contract.** A generative model (Kronecker powers of an initiator matrix) and
a fitting method (KronFit) for real networks.

**Takeaways for Everygraph.** Background for the Graph500 generator only. The model
reproduces heavy tails, small diameter and densification; it does not reproduce the
locality of web crawls, which matters for compression and for any combining-based
fully external scheme (chen-2002-iopagerank). Synthetic scale tests therefore
underestimate how well combining works and overestimate compressed size.

**Safe claims and do-not-claim.** Safe: the model reproduces the listed patterns per the
authors. Do not use it as a stand-in for web graphs in codec or I/O claims.

**Citation leads.** Seshadhri, Pinar, Kolda (JACM 2013) on stochastic Kronecker flaws;
Graph500.

**Decision proposed.** monitor.
