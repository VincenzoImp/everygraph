---
id: chau-2011-apolo
title: "Apolo: making sense of large network data by combining rich user interaction and machine learning"
authors: Duen Horng Chau, Aniket Kittur, Jason I. Hong, Christos Faloutsos
year: 2011
venue: CHI 2011
doi: 10.1145/1978942.1978967
record: crossref:10.1145/1978942.1978967
fulltext: https://poloclub.github.io/polochau/papers/11-chi-apolo.pdf (author copy)
local: /home/tux/graphlab/papers/r10-users/2011-chau-apolo.pdf sha256:dfe8b755936b41f98e64237ac5faebd0291b235b2d2ec60d3587a1cc71ebb99b
read: full
read_parts: [abstract, introduction, related work, "Apolo in action", features, evaluation (participants, design, results, Fig. 10–12), discussion and limitations]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Large networks are hard to make sense of from an overview.
Apolo supports *bottom-up* sensemaking: start from one known node, expand neighbourhoods
on demand, and let the user define groups by exemplars, from which the system infers how
much every other node belongs to each group.

**How it works.** A citation network of about 83,000 papers and 150,000 edges (crawled 3
hops from one paper). The user starts from one paper and its 10 most relevant neighbours;
pins nodes in a free layout; creates named groups; marks exemplars; belief propagation
then scores every node's membership in each group, shown as colour saturation; the user
adds "next 10 most cited neighbours" or "suggested articles for a group", ranks a set in
place, stars, annotates and hides nodes.

**Results, with their conditions.** 12 participants (CS students or staff), between
subjects, 6 with Apolo and 6 with Google Scholar, 25 minutes to find papers for two given
themes of a survey. Two expert judges (agreement as cosine similarity 0.97 and 0.86) scored
relevance. Mean relevance score higher with Apolo: Welch t(9.7) = 2.32, p < 0.022 as
printed (two-tailed). Subjective ratings favourable (Fig. 11–12); complaints: too many
edges, missing abstracts.

**Limits.** n = 6 per condition; two themes given by the experimenters (group creation not
evaluated); a literature-search task, not a network-analysis task; a moderate graph; the
baseline is a search engine, not another graph tool.

**Takeaways for Everygraph.**
- Everygraph's viewer is top-down: a precomputed hierarchy of the whole graph, navigated
  from the root. Apolo and the degree-of-interest line of work argue that analysts often
  start from a node they know and grow outwards, with groups of *their* making. Everygraph
  has the pieces (search with fly-to, selection back to Python, `highlight`,
  `neighbors`, `khop` in the API; `personalize=` listed for PageRank in `docs/api-sketch.md` § 9) but no viewer path "start from this node, show its
  most relevant neighbourhood". Where: a gap note for m5-06 and the representation list of
  r4-maps (local topological view, m9-16). Cost: medium (a local view). Test: a task "find
  the 20 nodes most related to node X" done through the map only vs through Python; count
  steps.
- User-defined groups from exemplars are a form of annotation that also computes. The
  plan has no annotation at all (see synthesis). A minimal form: named node sets, saved
  with the map's URL state or beside the working map, usable as seeds in Python.

**Safe claims and do-not-claim.** Safe: "a bottom-up exploration tool helped 6
participants find more relevant papers than 6 using a search engine (Chau et al. 2011)".
Do not claim it shows bottom-up beats overview-first in general.

**Citation leads.** van Ham & Perer 2009 (degree of interest); Pirolli & Card 2005;
Russell et al. 1993 (cost structure of sensemaking); Pienta et al. 2015 (sensemaking
challenges, same group); Jigsaw (Stasko 2008).

**Decision proposed.** defer (a local, seed-driven view after 0.1), and record the gap.
