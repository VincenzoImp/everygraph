---
id: shi-2025-gdsagent
title: "GDS Agent for Advanced Graph Algorithmic Reasoning"
authors: Borun Shi, Lusine Adunts, Ioannis Panagiotas
year: 2025
venue: arXiv technical report (Neo4j), v3 of 24 Nov 2026; first version 2025
arxiv: 2508.20637
record: openalex:W4414449162 (arXiv API rate-limited; OpenAlex title is v1 "GDS Agent for Graph Algorithmic Reasoning", v3 PDF retitled)
fulltext: https://arxiv.org/pdf/2508.20637 (v3)
local: /home/tux/graphlab/papers/r10-users/2025-gdsagent.pdf sha256:82bd85ca99088b33657a4299caf1fc728d41d88fcf891b51c4ab13cd21306743
code: https://github.com/neo4j-contrib/gds-agent (not read; licence not checked); benchmarks https://github.com/brs96/gds-agent-benchmarks (not read)
read: full
read_parts: [§1–6, Tables 1–2, Fig. 1–9, App. A (69-tool list), App. B (tool spec), App. C–D text and captions (Fig. 10–13); long transcripts in App. E (Fig. 16–17) skimmed; references skimmed]
retrieved: 2026-11-30
area: r10-users
cites: [fatemi-2024-talklikeagraph, wang-2023-nlgraph, tang-2025-grapharena, li-2024-prograph, tan-2026-gabench]
cited_by: []
---
**Problem and contract.** A vendor technical report. It describes an MCP server that gives an
LLM Neo4j's Graph Data Science (GDS) algorithms as tools, plus a "skill": instructions about
workflow, good practice and error handling. The graph stays in the database and is never put
in the prompt (§6). It is the closest published system to Everygraph's m9-02.

**How it works.**
- 69 tools in version 1.2.0 (App. A):
  - schema, projection and result tools: `get_neo4j_schema`, `project_graph_cypher`,
    `list_graphs`, `get_graph_info`, `drop_graph`, `stream_node_properties`,
    `stream_relationships`, and an arbitrary read query, `read_neo4j_cypher`;
  - one tool per algorithm: 11 centrality, 16 community, 2 similarity, 15 path, 5 embedding;
  - 8 ML tools and 3 session tools.
- Each tool has a JSON spec with described parameters. Descriptions point to the next
  tool, e.g. "inspect with list_graphs or create with project_graph_cypher" (App. B).
- Workflow (§3, Fig. 3): read the schema; project a named in-memory graph with Cypher
  (numeric properties only, no strings); run the algorithm.
  - The model picks a `node_identifier_property` (e.g. "name"), so it talks in names, not
    internal ids.
  - Results come back as a dataframe serialized to text.
  - Modes: `stream` (return rows) or `mutate` (write a property into the projection,
    which is read later with Cypher).
- Large results: a tool returns at most 500 rows, with a warning (Fig. 6, Fig. 9). The
  warning says:
  - the rows are "in internal node ID order: not sorted by score, not a random sample";
  - "Do not rank, estimate, generalise or pick examples from these rows";
  - how to get the full result: mutate mode plus a Cypher query with ORDER BY and LIMIT.
- Evaluation:
  - ln-v1: London underground, 88 questions (§4.2).
  - got-v1: Game of Thrones, 2,565 nodes and 8,923 relationships (App. D).
  - Each question has expected tool calls, parameters and answers.
  - Metrics: tool precision, recall, F1, parameter match, answer match (Table 1).
- Two open-ended cases:
  - Bybit theft: about 17 M Ethereum transfers, checked against the FBI's list of 51
    addresses.
  - FlyWire connectome: 127,978 neurons and 2.6 M edges, compared with a published study.

**Results, with their conditions.**
- ln-v1, six models (Table 1). Tool recall is 0.92–0.99 and parameter match 0.90–0.96 for
  the five reasoning models (GPT-4o 0.725). Tool precision is only 0.54–0.83.
- Answer match varies widely: GPT-4o 0.295, Sonnet-5-5 0.658, GPT-5.5 0.735, GPT-5.6-sol
  0.755. The authors call 0.735 vs 0.755 noise (about 2 of 88 questions).
- Answer match follows tool precision: models that make fewer extra calls answer better
  (§4.2).
- The failures are mostly not in the algorithm call (§4.2):
  - Projection choices: links stored in both directions doubled degrees. One k-core
    question got the answers 4, 2 and 8.
  - Reading of the question: GPT-4o read "nearest" as network distance and did not check
    that it had returned five stations.
  - Accepting a tool result versus working around it: longest path on a cyclic graph got
    "no path" in half the runs and an invented path in the other half.
- Turns and tokens are low, except when a result exceeded the maximum tool output size
  (e.g. Dijkstra from one source). The agent then re-ran in mutate mode and read pages
  with Cypher, which explains the high token use (§4.2, Fig. 5).
- Bybit, GPT-5, 15 runs per arm (Table 2). Mean (median) addresses found, of 51:
  - with the MCP tools: 27.0 (30) at medium effort, 31.6 (39) at high effort;
  - writing Python against the same GDS client: 18.4 (2) at medium, 19.4 (27) at high.
  - Runs are bimodal: low runs (≤ 7 found) were 4 and 2 with the tools, 8 and 5 without.
  - The comparison isolates the tools and skill, not the algorithms: 27 of 30 code runs
    also called GDS.
  - Median time about 6 vs 13 min at medium effort (Fig. 7). The code arm writes about 3x
    more output tokens; cost is about the same.
  - Precision is a lower bound, median ≤ 0.40.
- FlyWire (§5, one transcript):
  - The agent's numbers were close to the published ones: mean distance 3.9 vs 3.91;
    weakly connected 97.5% vs 98.8%; strongly connected 90.4% vs 93.3%.
  - When PageRank stopped at 100 iterations without converging, the agent re-ran it.
  - After the "500 of 127,978 rows" warning, it read the top ranks with Cypher instead of
    ranking the truncated rows.

**Limits.**
- Written by the vendor about its own product.
- Benchmarks are small graphs (London underground, about 2.5 k nodes) with
  author-written questions.
- No intervals on Table 1. Bybit is a single task, and FlyWire a single transcript.
- No baseline with the graph given as text.
- `read_neo4j_cypher` gives the model arbitrary read queries.
- No security discussion at all: no prompt injection, no labels treated as untrusted
  (grep of the full text). Bybit data holds attacker-made look-alike addresses, but no
  injection was tested.

**Takeaways for Everygraph.**
- m9-02's design is confirmed in its main lines by a working system on graphs of
  10^5–10^7 edges: algorithms as tools, graph never in the prompt, results as tables.
  It is not confirmed for 10^9 edges.
- The truncation message is the most useful design detail found. m9-02's "truncated flag"
  is not enough; the message must say:
  - the total ("500 of 7,466 rows");
  - the order of the shown rows and that they are not a sample;
  - an explicit "do not rank or generalise from these rows";
  - the exact call that gets the needed answer (top-k sorted server-side).
  Better still, m9-02 tools should sort by the metric and offer top-k by default, so the
  first page is the useful one. Where: m9-02 scope; error/notice wording in `ux-contract`
  § 6.1. Cost small.
  Test: an evaluation question whose answer sits outside the first page.
- Most wrong answers came from projection and reading choices, not the algorithm call
  (§4.2). Everygraph's fixed graph semantics (#36: what "undirected" and "events" mean)
  remove the projection step that caused the k-core spread. Keep the agent from choosing
  projections. Tool results should restate the semantics used, e.g. "undirected, each pair
  once, weight = value".
- Tool precision predicts answer quality, and extra calls are bad (Table 1). Fewer,
  composite tools (region card, top-k) fit this; 69 single-algorithm tools may not.
  Untested.
- Evaluation template for m9-02's 30 questions: expected tool calls, parameters and
  answers, scored as tool precision, recall, parameter match and answer match (Table 1).
  Count rounds and tokens. Report several runs, because outcomes are bimodal (Table 2).
- Do not copy `read_neo4j_cypher`, an arbitrary query tool. It widens what an injected
  instruction can do. m9-02 is read-only and scoped to one graph; keep it that way.

**Safe claims and do-not-claim.**
- Safe: "Neo4j's GDS MCP agent called the expected algorithm tools with recall 0.92–0.99
  on an 88-question benchmark, but final answers matched only 0.30–0.76, mostly because
  of projection and question-reading choices (Shi et al., Table 1, §4.2)".
- Do not claim "tools beat code" in general. That is one task with bimodal runs, and both
  arms used GDS.

**Citation leads.**
- GraphWalk (Ghandi et al. 2026): traversal tools keep accuracy as graphs grow.
- GraphSeek (Besta et al. 2026): planned graph operations beat query generation.
- NGDBench (2026).
- GraphCogent (Wang et al. 2025).
- Zhang et al. 2026: reasoning models on large textual graphs.
- Maurya and Liu 2026: random-walk summaries.

**Decision proposed.** adopt, for the truncation-notice wording, sorted top-k defaults and
the evaluation metrics. Experiment: compare composite tools with per-algorithm tools in
the m9-02 evaluation.
