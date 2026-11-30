---
id: sahu-2019-ubiquity
title: "The ubiquity of large graphs and surprising challenges of graph processing: extended survey"
authors: Siddhartha Sahu, Amine Mhedhbi, Semih Salihoglu, Jimmy Lin, M. Tamer Özsu
year: 2019
venue: The VLDB Journal 29(2–3):595–618, 2020 (online 2019); extends PVLDB 11(4), 2017
doi: 10.1007/s00778-019-00548-x
record: openalex:W2755658662
fulltext: https://arxiv.org/pdf/1709.03188 (v3, 2019-09-04, the journal version)
local: /home/tux/graphlab/papers/r10-users/2019-sahu-ubiquity-vldbj.pdf sha256:267a9e3ba9a3a74e375eef31be207044e07f468b728857223f660d76486d4132 (the 2017 conference text is /home/tux/graphlab/papers/human-factors/2017-sahu-ubiquity-large-graphs.pdf)
read: full
read_parts: [§1–3.5, §4, §5.1–5.2, §7, Tables 1–17; §5.3–5.6 application cases skimmed; appendices not read]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** What graphs people have, what they compute, which software they
use, and what hurts. Survey plus reviews of mailing lists, repositories and white papers,
plus 8 interviews.

**How it works.** Online survey, April 2017, 34 optional questions; 89 participants (36
researchers, 53 practitioners) recruited through mailing lists, private emails to 171
active users, Slack and Twitter of 22 products (Table 1) (§2.1). The list skews to graph
databases: they had the largest lists and most private-email and Slack channels (§2.1.2).
Over 6000 emails and issues reviewed, 299 useful (§2.3); 252 papers; 89 white papers (§4);
6 users and 2 developers interviewed (§5).

**Results, with their conditions.** All from self-selected respondents:
- Size (Table 6b): > 1 B edges 20 participants; graphs of every size are common. From
  emails: 42 users with 1–10 B edges, 17 with 10–100 B, 7 over 100 B (§3.1.2).
- Graph computations (Table 10, multiple choice from a list built from papers): connected
  components 55; neighbourhood queries 51; short/shortest paths 43; subgraph matching 33;
  ranking and centrality 32; aggregations such as triangle counts 30; reachability 27;
  partitioning 25; node similarity 18; frequent/densest subgraphs 11; MST 9; colouring 7;
  diameter 5. ML (Table 11): clustering 42; community detection 31.
- Non-query software (Table 14): graph visualization 55, far ahead of the rest.
- Challenges, top 3 of 10 (Table 16): scalability 45; visualization 39; query languages
  and APIs 39; faster algorithms 35; usability 25; benchmarks 22; graph cleaning 17.
- Hours per week (Table 17): analytics > 10 h for 23; testing 20; debugging 15; ETL 10;
  cleaning 6.
- Mailing-list requests (§3.4.2): skip paths through very high-degree vertices;
  versioning and historical queries; visualization customisation, hierarchical layouts,
  dynamic-graph animation, rendering graphs with millions of vertices.
- Interviews (§5.2): visualization used for exploration, debugging, query formulation and
  presenting to managers; no continuous streaming computation; RDBMS stays the system of
  record.

**Limits.** Convenience sample tilted to graph-database users; the choice list fixed the
answers (only 13 participants wrote extra computations); no statistics; 2017 data. The
challenge question asks for a top 3, so the counts are not severities.

**Takeaways for Everygraph.** Coverage of Table 10 by our 0.1 surfaces: components,
neighbourhood, shortest paths, centrality, triangles, reachability (`bfs`, `khop`),
clustering/communities — covered in Python and CLI. Not covered: subgraph matching (33;
non-goal, GQL subset later in m9-03), partitioning (25), node similarity beyond
`common_neighbors` (18), densest subgraphs, MST, colouring, diameter. The top five by count
are all covered; the largest uncovered one is a deliberate non-goal. The "skip paths over
high-degree vertices" request is exactly our "avoid hubs" (V10) — cite it as outside
evidence for that toggle. Visualization as the second challenge supports making the map
the product, but the survey does not say which kind of visualization. Versioning is a
non-goal in 0.1 (immutable graphs); the request is recurring, so keep the reserved room in
ADR 0028. Where: synthesis coverage table; docs page "what Everygraph computes and what
it leaves to others" (m8-02). Cost: writing.

**Safe claims and do-not-claim.** Safe: "in a 2017 survey of 89 graph-software users, 20
reported graphs over 1 B edges and visualization was the second most named challenge
(Sahu et al., Tables 6, 16)". Do not generalise counts to "most graph users"; do not
present Table 10 as frequency of use (it is "do you ever run this").

**Citation leads.** Coimbra, Francisco, Veiga 2021, "An analysis of the graph processing
landscape" (J. Big Data, arXiv 1911.11624); LDBC SNB and Graphalytics task lists.

**Decision proposed.** adopt as evidence for coverage and for "avoid hubs"; no new work.
