---
title: Viewer performance and accessibility: measured, tracked, honestly worded
milestone: F4 · The map
labels: type:infra, area:viewer, P1, risk:medium, size:M, lab-evidence
---
**Goal.** Frame time, selection latency and bundle size are measured on named configurations and tracked against regressions; accessibility is checked by named probes, and the docs claim only what the probes checked.

**Context.**
- Lab frame times (`9f0476a5d069:lab/m1-12-viewer-no-gpu`): 16.67 ms on an RTX 4090 (vsync-capped, so no headroom figure), 29–136 ms mean and 567 ms worst with software rendering.
- axe-core cannot carry the list: in Deque's own audit data automated tests found 57.38% of issues by count but covered only 16 of 50 WCAG 2.1 AA criteria (deque-2021-coverage Tables 1–3); the canvas is one element to axe (r10 A1).
- Two labels in the old text are wrong (w3c-2023-wcag22): 2.3.3 is AAA, not AA; text drawn in the canvas is exempt from 1.4.3, and 1.4.4 does not apply to it. 1.4.10 exempts the map but not its panels (r10 A2).
- Magnifier users lose legend, units and overview; a 0.2-alpha line is about 1.6:1, and a 1.5 px outline at 12% tint is thin for them (r10 A3; wang-2024-lowvision, sechayk-2026-oncursor).
- Brushing and linked updates do not tolerate delay the way zoom and pan do (liu-2014-latency, n = 16, +500 ms); agents cannot feel latency at all (r10 E5).
- Expert auditors agree only moderately (κ 0.58–0.65, fan-2023-covid); a fixed checklist helps (r10 A5).
- Production practice: Playwright with axe-core plus custom probes; browser vendors' frame-timing APIs; bundle-size tracking per release.

**Design.**
- **Configurations**, all on this host and the free runners (`design/DECISIONS.md`, "Usability, accessibility and hardware checks"): the RTX 4090 (upper bound, coordinator's window); software rendering, SwiftShader and Mesa llvmpipe (lower bound); Chromium with its GPU and CPU throttling flags as a model of an integrated GPU (a model, not a measurement). Flags recorded with every result.
- **Frame time and selection latency** from scripted zoom, pan and selection sessions in Playwright with uncapped frame timing. Software rendering and throttled runs go in a scheduled GitHub-hosted workflow within the free quota. Regressions are found by the paired-round gate of {{#m3-12-perf-tracking}} (base and head in the same job), never by a fixed frame budget.
- **Caps on a software renderer**, as decided (`design/DECISIONS.md`, "The viewer without a usable GPU"): at most 600 edges and 600 nodes per frame, half resolution while moving, a frame only when something changes. Caps driven by measured frame time are not built: they oscillated and left 20 edges on screen. This issue measures the fixed caps on the configurations above and changes the values, with a new row, only on that evidence.
- **Bundle size** of the viewer recorded per pull request that touches it; an increase is shown in the pull request. No size is a bar: the comparison is with the lab viewer and with the renderers ADR 0018 rejected for their size (deck.gl core, MapLibre GL JS), like for like (minified and gzipped).
- **The first view** on built maps: bytes, requests and the time to the first complete frame of the lj and Friendster maps from a static server, against the lab viewer's 152 KB in 18 requests on lj (ADR 0018).
- **Accessibility probes (A1)**, named in CI: pixel-sampled contrast of outlines and focus rings, a keyboard script with a trap check (WCAG 2.1.2), a 320 CSS px viewport for the panels (1.4.10), accessibility-tree snapshots, `forcedColors` and `reducedMotion` emulation, inverted-colour screenshots; axe-core is one probe among them.
- **Magnification (A3)**: outlines by rank, at least 3:1 (1.4.11): 2 px for top-level regions and the selection rings, 1.5 px below, 1 px for leaf communities (`design/DECISIONS.md`, "Outlines by rank"); and the focus context of {{#m5-06-viewer-ux}}.
- **Product rules, not WCAG checks (A2)**: map text scales with browser zoom; label contrast on the canvas. Written in `design/DECISIONS.md`.
- **Agent pass (A5)**: Chartability (elavsky-2022-chartability) as the fixed checklist beside Nielsen's heuristics; the agent's agreement with itself across runs reported.
- **Wording (A2)**: the docs say "passes axe-core X.Y and these listed checks", never "WCAG 2.2 AA conformant" unless every A and AA criterion was checked; "the palette passes simulated colour-vision-deficiency floors", not "colour-blind safe"; cognitive access is not evaluated in 0.1, and the docs say so.
- **Browser matrix**: Chromium and Firefox headless, mobile by device emulation; WebKit through Playwright if its libraries are present on this host, otherwise {{#v02-06-viewer-webkit-integrated-gpu}} (0.2).
- The measurements {{#m1-12-viewer-no-gpu}} could not take: frame cost at the two bounds and on the throttled configurations, with `9f0476a5d069:lab/m1-12-viewer-no-gpu/measure_viewer.mjs`; confirm or change the caps found on SwiftShader. A real integrated-GPU or Apple-silicon machine is {{#v02-06-viewer-webkit-integrated-gpu}}'s (owner's hardware).

**Decisions.** A row of `design/DECISIONS.md` for A2's product rules (map text scales with browser zoom; label contrast on the canvas). The software renderer's caps change only with a new row on this issue's measurements. ADR 0018 is amended with the first-view comparison, and changed if pre-rendered pixels win it. The probes' place in the gate follows the viewer's ADR ({{#m5-05-viewer-core}}).

**Lane.** Viewer (`docs/ROADMAP.md`, "F3's and F4's lanes"): `viewer/`, and its workflow under `.github/workflows/` (a file of its own, not `ci.yml`). The probes (A1) are built in block 2, so that every later block runs them; the measurements on built maps, the comparison and the docs' wording close the issue in block 5, after {{#m5-03-tile-builder}} and {{#m5-06-viewer-ux}}. The frame-time runs on the RTX 4090 are official numbers: the commands are handed back for the window of {{#f4-99-close}}.

**Acceptance criteria**
- [ ] Frame times and selection-to-panel latency on every configuration are in a result file; the paired-round gate runs on viewer pull requests.
- [ ] Under software rendering the fixed caps of the decision keep the map interactive (scripted session completes; frames drawn per second and the counts left out recorded); the WebGL 2 refusal and the software-renderer notice show their decided texts (Playwright with the GPU disabled).
- [ ] The first view compared like for like (ADR 0018): bytes, requests and time to the first complete frame of the lj and Friendster maps against the lab viewer, against the best known graph-map viewers that can show the same graph (Cosmograph, Graphistry, sigma.js with its largest loadable sample; what each could not load is recorded), and against a viewer of pre-rendered pixels for the same map; ADR 0018 amended if pixels win (2026-12-06)
- [ ] Every probe of A1 runs in CI and fails on a seeded defect (a missing focus ring, a keyboard trap, an outline below 3:1).
- [ ] The `design/DECISIONS.md` row for A2's product rules exists, and the outline probe checks the widths and the 3:1 of "Outlines by rank"; the docs' accessibility page uses A2's wording.
- [ ] The first run on `design/preview/style/viewer.html` lists the failures the build must fix, each as a checklist item here or an issue.

**Depends on** {{#m5-05-viewer-core}}, {{#m5-03-tile-builder}}, {{#m1-12-viewer-no-gpu}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Contrast, focus, hit-target and colour-independence requirements are stated and measured in `design/preview/style/foundations.html` § 9 and `data.html` § 1–2 (§ 2 measures the region colours of every pair of top-level regions that touch); the viewer meets the same figures, with 24 px targets for the selection's remove buttons and its keyboard path (`design/DECISIONS.md`, rows of 2026-11-30).
