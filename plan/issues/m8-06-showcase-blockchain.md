---
title: Showcase 3: a blockchain transaction graph with public labels
milestone: 0.2 · Queries and the live map
labels: type:feature, area:launch, P1, risk:medium, size:L, later
---
**Goal.** A follow-the-money walkthrough on public data that exercises the hard inputs together: a directed multigraph with amounts, timestamps and 42-byte address ids, investigated in live mode.

**Context**
- Commercial tools for this cost tens of thousands per year and keep data on their servers. GraphSense (MIT) is strong on address-level investigation with heavy infrastructure; a macro view complements it ({{#m9-09-domain-integrations}}).
- Amounts and times are stored as columns ({{#m2-34-build-columns}}). Live mode, overlays and the widget are 0.2 ({{#m5-08-live-mode}}, {{#m5-13-attribute-overlays}}, {{#m5-10-jupyter-widget}}).

**Design**
- A notebook: a bounded period of public Ethereum transactions with address ids, value and block time → `.eg` → communities → map.
- Public address labels (GraphSense TagPacks, open) imported as node properties and shown on the map.
- The walkthrough in live mode: find an address, its community, its strongest counterparties, paths to labelled exchanges avoiding hubs, activity over time.
- A privacy and ethics note: public-chain data only; no attribution beyond imported public labels.

**Acceptance criteria**
- [ ] The notebook runs end to end in CI on a small period and on the full period on this host, every phase under one stated budget (result file with peaks).
- [ ] A recorded walkthrough of the investigation.
- [ ] The ethics note is in the notebook and in the docs.

**Depends on** {{#m5-08-live-mode}}, {{#m5-13-attribute-overlays}}, {{#m5-10-jupyter-widget}}, {{#m7-02-shortest-paths}}, {{#m8-08-release}}
