---
id: ansel-2009-dmtcp
title: "DMTCP: Transparent checkpointing for cluster computations and the desktop"
authors: Jason Ansel, Kapil Arya, Gene Cooperman
year: 2009
venue: IPDPS 2009 (read as arXiv cs/0701037)
doi: 10.1109/IPDPS.2009.5161063
arxiv: cs/0701037
record: arXiv:cs/0701037
fulltext: https://arxiv.org/abs/cs/0701037
local: /home/tux/graphlab/papers/r8-scale/2009-ansel-dmtcp.pdf sha256:f8f1e62f3b738ca265d23d0ffbeb29d603e584372cc62aa5b4630cc6bebe0c67
read: abstract
read_parts: [abstract, §1]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: []
---
**Problem and contract.** Checkpoint and restart unmodified processes (and groups of
processes) from user space.

**Takeaways for Everygraph.** The alternative to application checkpoints: image the
process. For us it costs the whole resident memory per checkpoint (tens of GB), does not
survive a binary upgrade, and cannot be verified against the input as m9-18 asks
("invalidated by any change of input, options or version"). Application-level snapshots
of per-node state are smaller and verifiable. Reject for the product; a user may still
use DMTCP or CRIU on their own.

**Decision proposed.** reject (application-level checkpoints instead).
