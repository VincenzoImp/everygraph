---
title: MCP server: let AI agents question a graph
milestone: 0.x · Interfaces
labels: type:feature, area:interop, P1, risk:medium, size:M, later
---
**Goal.** An AI agent can ask a graph questions and get exact numbers and a link to the place on the map, through a read-only server whose every call stays within declared limits.

**Context**
- LLMs reason poorly over graphs given as text (`wang-2023-nlgraph`, `tang-2025-grapharena`): exact tools beat graph-as-text (r10 § 8).
- "Labels marked untrusted" is not a defence: delimiting cut targeted attack success only from 57.7% to 41.7% (`debenedetti-2024-agentdojo` Table 5), and adaptive attacks broke all twelve defences tested (`nasr-2025-attackermovessecond`). Node labels are attacker-controlled text (r10 L1).
- The MCP specification of 2026-07-28 (r10 L2): check Origin over HTTP, `structuredContent` with an `outputSchema`, `isError` with an actionable message.
- Result shape matters: naming the exact call to repeat raised recovery from 6% to 88% on rate limits (`xu-2026-mcperrors` Table 5); models read "not listed" as "not connected" (r10 L3).
- Evaluation: deterministic checks of expected calls and answers, never an LLM judge, per category, over several runs, naming host and model (r10 L4). Harness changes move results by tens of points (`tan-2026-gabench`), so no success rate is a target.
- Flat search beat top-down traversal in RAPTOR's one comparison; region cards are justified by cost and exact numbers (r10 L6).

**Design**
- Production practice: read-only MCP servers of databases (DuckDB, PostgreSQL) with typed tools and row limits.
- One server, stdio by default; loopback HTTP on 127.0.0.1 with a token and an Origin check. Read-only: no file, network or shell tools; nothing beyond the opened graph.
- Tools derived from the registry where an operation exists: graph summary, schema of properties, search, neighbours, k-hop, shortest path with constraints, community of a node, community table, top-k by a metric, view definition, "open this on the map" links; a region card (exact counts, top nodes, strongest links, children; by stable region id from {{#m4-06-hierarchy-artifact}}); a drill tool over the hierarchy and a flat search, both offered (L6).
- Every tool declares limits on time, rows and bytes. A cut result says "shown X of Y, not a sample; call `tool(...)` for more" and restates the semantics used (direction, weight) (L3).
- Labels are returned in their own typed fields, never inside prose the server writes; the "untrusted" mark is kept as a hint; the docs state the remaining risk (L1). Rate limits on tool calls; no sampling.
- The reveal level of a shared map (`full`, `summary`; {{#m5-15-summary-export}}) applies to agent sessions.

**Acceptance criteria**
- [ ] Every tool has an `outputSchema`; a test validates each tool's output against it.
- [ ] A test calls each tool with inputs that would exceed its limits; no call exceeds its declared time, rows or bytes.
- [ ] The HTTP transport refuses a wrong Origin and a missing token, and listens on 127.0.0.1 only (tests).
- [ ] An evaluation set of investigation questions on the blockchain showcase ({{#m8-06-showcase-blockchain}}), with two-level drill-down questions and one question over an injected label, scored by deterministic checks over several runs; the results per category, host and model are recorded as findings.
- [ ] The docs describe the data-exposure model and the remaining injection risk.

**Depends on** {{#m7-04-views}}, {{#m5-15-summary-export}}, {{#m8-06-showcase-blockchain}}, {{#f1-01-engine-registry}}, {{#m8-08-release}}
