---
id: haveliwala-1999-pagerank
title: "Efficient computation of PageRank"
authors: Taher H. Haveliwala
year: 1999
venue: Stanford University technical report 1999-31
doi: none
record: Stanford InfoLab record http://ilpubs.stanford.edu:8090/386/ (Semantic Scholar paper a4e7409748fa0c869dc876a67625c99cf111eb73, from its search page)
fulltext: http://ilpubs.stanford.edu:8090/386/1/1999-31.pdf (server error 500 on 2026-11-30)
local: none
read: secondary
read_parts: [described in chen-2002-iopagerank §5.2 with its cost formula]
retrieved: 2026-11-30
area: r8-scale
cites: []
cited_by: [chen-2002-iopagerank]
---
**Problem and contract.** PageRank of the 24 M-page Stanford WebBase when the rank vector
does not fit in RAM.

**How it works (from Chen et al. 2002, §5.2).** The destination vector is cut into d
blocks that fit in RAM; the link file is pre-split into d files, each holding the links
into one block, sorted by source. Each iteration scans the whole source vector once per
block: cost `(d+1)|V| + (1+ε)|L|`. Block nested-loop join in database terms.

**Results.** Not read at the source (server error). Chen et al. report it is efficient
when memory is not much smaller than the data, and loses to Split-Accumulate when it is.

**Limits.** The d-fold re-read of the source vector.

**Takeaways for Everygraph.** This is the scheme the m9-07 design note proposes, under
another name. The note should cite it, and inherit its known cost (quadratic in |V|/M).

**Safe claims and do-not-claim.** Safe: the cost formula as quoted by Chen et al. Do not
quote its timings until read.

**Citation leads.** Haveliwala's thesis § 5.3 (recommended by the author's page);
Kamvar et al. BlockRank (r2-kernels has the PDF).

**Decision proposed.** monitor (read when the server answers; listed in missing.md).
