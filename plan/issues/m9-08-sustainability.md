---
title: Funding, governance and maintainers
milestone: 0.x · Project
labels: type:decision, area:launch, P1, risk:high, size:M, later
---
**Goal.** The project does not depend on one person: funding is applied for, governance is written, and a second maintainer holds release rights.

**Context**
- The largest non-technical risk is a single maintainer on a multi-year project; comparable projects stalled from it, or from single-company control.
- GOVERNANCE.md makes a second release-rights holder a condition of 0.1; the plan put it after (D-20; `GOVERNANCE.md`, "When there are more maintainers" and "Bus factor"). REPORT § 10 item 9 recommends amending GOVERNANCE to "after 0.1" and keeping up the search. The owner decides; {{#m8-08-release}} records the decision. If the owner keeps GOVERNANCE's condition, this issue moves before the release.
- No review area covered funding and governance (audit `issues.md` § 2).

**Design**
- Production practice: NumFOCUS-sponsored projects (governance document, maintainer ladder, fiscal host); DuckDB's foundation model for a permissive core.
- Funding applications, with the status of the 2026-11 research (re-verify every date before applying): Sovereign Tech Fund (rolling); NLnet calls; NumFOCUS small development grants; ERC Proof of Concept and national or Horizon calls through a university.
- Academic partners: graph compression and large-graph algorithm groups (the webgraph-rs authors are in Italy), computational social science labs, the GraphSense team.
- GOVERNANCE.md: decision process, maintainer ladder, release rights for at least two people, trademark ownership.
- A path to a neutral home after traction (NumFOCUS; OpenJS for the viewer; a small foundation).
- Business options that keep the core permissive (support, hosted map publishing, integration work), with the acquisition risk such a company carries for users.

**Acceptance criteria**
- [ ] At least two funding applications submitted (links or receipts in `docs/funding/`).
- [ ] A second maintainer with release rights, recorded in GOVERNANCE.md.

**Depends on** {{#m8-08-release}}

**Needs the owner's hands.** Applications, signatures and people.
