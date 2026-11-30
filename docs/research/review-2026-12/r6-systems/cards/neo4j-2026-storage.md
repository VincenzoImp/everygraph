---
id: neo4j-2026-storage
title: "Neo4j store formats and GQL conformance (Operations and Cypher manuals)"
authors: Neo4j, Inc.
year: 2026
venue: vendor documentation
record: none
read: secondary
read_parts: [subagent: neo4j.com/docs/operations-manual/current/database-internals/store-formats/; Cypher Manual GQL conformance overview and unsupported mandatory features]
retrieved: 2026-11-30
area: r6-systems
cites: []
cited_by: []
---
Read by a subagent (Opus, medium effort, 2026-11-30); items marked "checked" were re-read by me at the source.

**Facts.** Block format (Enterprise, recommended): a node gets a 128 B block of two 64 B records (labels and properties; relationships); about 5 relationships and small properties inline; larger data in dynamic stores, dense B+ trees or a huge store; up to 2^48 nodes. Aligned and record formats are linked lists on disk. No numbers. Cypher 25 "supports the majority of mandatory GQL features"; the unsupported mandatory ones are session, transaction, CURRENT_GRAPH, schema reference and reserved words, none about read-only pattern matching.

**Takeaways.** Their locality unit is a 128 B node block; ours is a compressed record. Neo4j's Cypher covers the read-only GQL core, a reference for what m9-03 must not promise less than.

**Safe claims and do-not-claim.** Safe: quote the manual's wording only. Do not claim speed for the block format.

**Citation leads.** Neo4j 5 block format release notes.

**Decision proposed.** monitor.
