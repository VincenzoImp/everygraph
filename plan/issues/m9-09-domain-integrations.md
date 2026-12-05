---
title: Domain integrations: GraphSense, OpenAleph, research datasets
milestone: 0.x · Project
labels: type:feature, area:interop, P2, risk:medium, size:M, later
---
**Goal.** Specialists get a macro view of their own data in the tools they already use, so Everygraph has real users without competing with mature domain platforms.

**Context**
- GraphSense (MIT) analyses cryptoassets at address level; OpenAleph (MIT fork of OCCRP Aleph) holds FollowTheMoney entity graphs. Both lack a map at scale.
- The founder's field uses Telegram forward and mention networks, Nostr follow graphs and Bluesky snapshots.
- The blockchain showcase ({{#m8-06-showcase-blockchain}}) already imports GraphSense TagPacks.

**Design**
- Production practice: loaders as documented examples, as Polars and DuckDB ship extension and dataset recipes.
- GraphSense: import address clusters and TagPacks as node properties; link from a map region to their dashboard; ask the maintainers about a "map view".
- OpenAleph: import FollowTheMoney entity graphs.
- Loaders and worked examples for Telegram, Nostr and Bluesky; the OpenAlex and Software Heritage loaders kept as examples.

**Acceptance criteria**
- [ ] Each loader has a test on a small public sample and a worked example in the docs.
- [ ] One external group uses Everygraph on its own data and reports back (link in the issue).

**Depends on** {{#m8-08-release}}
