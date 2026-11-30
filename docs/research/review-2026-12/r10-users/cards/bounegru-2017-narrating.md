---
id: bounegru-2017-narrating
title: "Narrating networks: exploring the affordances of networks as storytelling devices in journalism"
authors: Liliana Bounegru, Tommaso Venturini, Jonathan Gray, Mathieu Jacomy
year: 2017
venue: Digital Journalism 5(6):699–730 (online 2016)
doi: 10.1080/21670811.2016.1186497
record: openalex:W2464634328
fulltext: https://arxiv.org/pdf/1801.01322 (author pre-print, same text as the HAL deposit hal-01672285)
local: /home/tux/graphlab/papers/r10-users/2017-bounegru-narrating.pdf sha256:1fc9eb5873ea741150ed33d971606bd5375fcaf1c94cdb79182925df7dc3d91a
read: full
read_parts: [all sections; figures are placeholders in the pre-print ("[Figure n near here]")]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** Which stories network pictures tell in journalism, and how
readers are led to them. Qualitative, multimodal analysis.

**How it works.** A collection of 45 journalism pieces using networks (from interviews
with journalists, Data Journalism Awards, NICAR, mailing lists); 13 analysed in depth,
those with enough surrounding context. Reading protocol from Bertin and from the authors'
framework on node position, size and hue; headline, lead, caption and body anchor the
reading. Categories formed by emergent coding, each shown with three examples.

**Results, with their conditions.** Five narrative readings:
1. associations around a single actor (ego network; interaction: click a node to make it
   the centre);
2. detecting key players (hubs; node size and centrality);
3. mapping alliances and oppositions (clusters and structural holes; colour and density);
4. evolution of associations over time (time menus, animation);
5. revealing hidden ties (paths between actors, often across clusters; select a node,
   highlight its paths, dim the rest).
Text is essential: without headline and caption the reading was "improbable", and pieces
without context were dropped. Interaction is crucial for readings 1 and 4. The authors
blame "hairball" comparisons on a missing vocabulary to "storify" networks.

**Limits.** 13 pieces, chosen as illustrations; no claim of coverage; categories overlap;
readings are the authors' own, not tested with readers.

**Takeaways for Everygraph.** These five are the tasks of the "present" and "consume"
side that the analysis taxonomies skip. Coverage:
1. Ego network — Python `khop` + `subgraph`; viewer: select a node, links drawn (V8). No
   "re-centre on this node" view; the map position is fixed. Acceptable.
2. Key players — `top`, colour by PageRank/degree (m5-06). Covered.
3. Alliances and oppositions — the community map and links of the selection. The
   absence of links (structural holes) is not shown: links appear only for the
   selection and "edges not drawn are not absent" (m5-12). A region panel line "no
   links to regions X, Y" would make absence explicit; cheap from the quotient. Test:
   ask an agent session "which top regions do not connect to region 4?" with and without
   it.
4. Evolution over time — time strip with fixed layout (V11). Covered at one window at a
   time; no change view between two windows.
5. Hidden ties — `path` with "avoid hubs" (V10). Covered.
The text finding supports the caption strip (V12) and m5-12's rule that no image leaves
without its caption. Missing: author text on the map (a title, a note per region) for a
shared map. That is the annotation gap again, here for presentation. Where: an issue
"author notes in a shared map" after m5-09; must obey `reveal`.

**Safe claims and do-not-claim.** Safe: "journalistic network graphics fall into five
recurring narrative readings (Bounegru et al. 2017)". Do not claim readers understand
these readings; it was not tested.

**Citation leads.** Venturini, Jacomy, Jensen 2021 (card venturini-2021-networks exists);
Segel and Heer 2010 narrative visualization; Bach et al. 2016 on network narratives;
figshare list of 45 pieces (doi via figshare 3126523).

**Decision proposed.** adopt (structural-hole line in the region panel as an experiment;
author notes as a lead).
