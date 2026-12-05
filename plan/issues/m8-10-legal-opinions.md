---
title: Professional trademark and freedom-to-operate opinions, advisable before 0.1
milestone: F5 · Packages and v0.1 launch
labels: type:decision, area:launch, P1, risk:high, size:S, later
---
**Goal.** Professional answers on the name and on two patents, recorded before the first release, or the reason they were skipped.

**Context**
- The project's own look-ups (`docs/legal/`) gather facts; they are not advice. They found a pending US trademark application for the identical name and goods (`docs/legal/name-check.md`, US serial 50223142) and two granted patents with elements near the tile pyramid (`docs/legal/patent-check.md`).
- The repository is public; the owner accepted both risks for that (`design/DECISIONS.md`, "When the repository becomes public", 2026-11-25). The opinions are advisable before {{#m8-08-release}}, not a gate (REPORT § 10 item 10).
- The owner registered `everygraph.dev` and `everygraph.org` (comment on #10, 2026-11-25). `docs/legal/name-check.md` and `docs/STATE.md` still list them as to do (audit D-24).
- No review area covered legal work (audit `issues.md` § 2).

**Design**
- Claude prepares the briefs and the documents; engaging and paying a professional is the owner's action (CLAUDE.md § 8).
- Trademark: a clearance search in the US, EU and UK (classes 9 and 42), and a filing if advised.
- Patents: the questions at the end of `docs/legal/patent-check.md`, put to a patent attorney with `docs/spec/egmap.md` in hand.
- The answers, and any design change they cause, go into an ADR.

**Acceptance criteria**
- [ ] `docs/legal/name-check.md` and `docs/STATE.md` record the domains as registered, and the status of the GitHub organization and the npm scope `@everygraph` as checked on a stated date.
- [ ] The status of US serial 50223142 is re-checked and recorded at the end of each milestone up to the release.
- [ ] Briefs for the trademark and patent professionals are in `docs/legal/`.
- [ ] The answers are on file as an ADR, or the opinions are skipped with the reason written down; the release checklist of {{#m8-08-release}} has that box ticked.

**Depends on** {{#m0-09-name-trademark}}

**Needs the owner's hands.** Engaging and paying a professional.
