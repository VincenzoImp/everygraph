---
title: Opening a graph is planned as a whole and refused once, with the sum of what it needs
milestone: F2 · Engine on every machine
labels: type:feature, area:engine, P1, risk:medium, size:M
---
**Goal.** A user refused for memory while a graph opens is told, once, the budget that opens it.

**Context**
- Today the opening reserves its pieces one at a time and is refused at the first that does not fit, with that piece's figure: in the dogfood pass of the F1 close, friendster components took three tries to find a budget. The review of PR #870 ({{#f2-49-refusal-words}}) measured why a near rounding of the opening's figure does not help: on web-Google `run kcore` from `--memory 20MB` each refusal's way gives 20 → 21 → 22 → 76 MB, because the opening's bound grows with the budget (0.3 MB less is left for each 1 MB more). Until this issue, the opening's refusal keeps its 100 MB floor.
- The opening's pieces (the index, the dictionary, the statistics, the views) are known before the first is read; the planner counts them as the other holders of a run (ADR 0031).

**Acceptance criteria**
- [ ] The opening's reservations are planned together, and a refusal while opening names their sum as its smallest budget, rounded as P-14 says
- [ ] Following the ways forward from `--memory 20MB` on web-Google `run kcore` takes at most two tries
- [ ] A test opens a graph at one byte below that sum (refused, with the sum) and at the sum (opened), on a graph whose opening has at least three pieces

**Depends on** {{#f2-49-refusal-words}}
