---
id: srinivasan-2023-azimuth
title: "Azimuth: Designing Accessible Dashboards for Screen Reader Users"
authors: Arjun Srinivasan, Tim Harshbarger, Darrell Hilliker, Jennifer Mankoff
year: 2023
venue: ASSETS 2023 (The 25th International ACM SIGACCESS Conference on Computers and Accessibility), ACM, pp. 1-16
doi: 10.1145/3597638.3608405
record: openalex:W4387793649 (bibliographic data confirmed via crossref:10.1145/3597638.3608405; licence CC BY 4.0 per Crossref)
fulltext: https://arjun010.github.io/assets/papers/azimuth-assets23.pdf
local: /home/tux/graphlab/papers/r10-users/2023-srinivasan-azimuth.pdf sha256:d25042a8c8b2c262e26f8406e51631065c04264f523fee478a611b299eee0ef3
read: full
read_parts: [§1-7, InfoBoxes 1-4, Listing 1, Figs. 1-5 (captions), references; supplementary material (Likert questions) not read]
retrieved: 2026-11-30
area: r10-users
cites: [thompson-2023-chartreader, sharif-2021-screenreader, sharif-2022-voxlens]
cited_by: []
---
**Problem and contract.** Dashboards combine several coordinated views, KPIs and filter
widgets. Prior accessible-chart work treats one chart at a time and does not cover
cross-view filtering or how to announce updates (§1, §2). Azimuth turns a JSON dashboard
spec into a web page built for screen readers, a structured description, and a live
"change description" after each filter (§4, Fig. 1). Desktop and keyboard only (§6).
In-chart navigation is Highcharts' built-in accessibility, not Azimuth's (§3, §4).

**How it works.**
- Six design goals (§3): DG1 consistent DOM and heading hierarchy; DG2 explicit filter
  widgets for every implicit cross-filter, all filters in one region; DG3 description of
  structure, interactivity and key data facts; DG4 description split by headings and
  bullets, with links to components; DG5 summarize changes after an update; DG6 let the
  user switch the change description between modes.
- Structure (§4.2): filter region + canvas region; every component gets a title (made
  from measure and dimension if missing); all components at the same heading level;
  native `<select>` widgets; widget options are disabled when a filter removes the marks.
  Users then use their screen reader's own commands (H for headings, F for form fields).
- Description (§4.3, InfoBox 1), three headed sections in fixed order: Summary
  (template: title, number and type of blocks, filter fields), Data Facts (one fact per
  component; KPIs first, then visual reading order), Layout Summary (rows left to right,
  top to bottom; titles link to the components, so it is also an index).
- Change description (§4.4, InfoBoxes 2-3): starts with the extent ("8 blocks
  updated"), the active filter, then facts. `aria-live="polite"`, and also kept on the
  page so the user can re-read it. Two modes: Summary (facts for the new state, default)
  and Comparison (facts relative to the previous state: "reduced by 21105 from 29548 to
  8443"; "replaced X as the category with the lowest value").
- Shortcuts (§4.4): Alt+X reset filters; Alt+- read the change description from
  anywhere; Alt+M toggle Summary/Comparison. Each has a visible HTML equivalent (button,
  heading, radio buttons).
- Co-design (§3): two blind accessibility professionals (over 50 years of combined
  experience) over four months, weekly or bi-weekly 30-60 min sessions. Both became
  co-authors. Prototype dashboards had 3-12 components (§3).
- Evaluation (§5): 5 BLV participants (4 men, 1 woman; 4 totally blind, 1 with light
  perception), US, remote, 90 min, $75 (§5.1). Screen readers: JAWS 2, NVDA 2, VoiceOver
  1 (§5.1). Recruited through the authors' contacts; recruitment stopped at
  "saturation" (§5.1). Protocol (§5.2): ~25 min training, ~30 min eight targeted tasks
  on a flight-delay dashboard (random order, page reloaded before each), ~20 min
  open-ended exploration of a college dashboard, ~15 min debrief. Analysis: inspection of
  ~7.5 h of recordings and affinity diagramming (§5.3).

**Results, with their conditions.**
- Targeted tasks (§5.4): 3 of 5 attempted all eight tasks, one attempted 7, one 4.
  Correct: P1 8/8, P5 8/8, P4 7/8, P2 6/7, P3 4/4. Phase time 26-38 min, mean 35 min.
  The authors say these numbers "are not representative of task performance time and
  accuracy" (talk-aloud, switching to the task file, discussion included).
- Ratings (§5.4): six five-point Likert questions, mode 5, mean 4.6/5. Questions and
  per-item data are only in the supplement (not read).
- Descriptions (§5.4): all participants read them, also when optional; they slowed
  down on the layout summary and built a mental map from it (P2's paraphrase). All found
  the three sections useful.
- Change descriptions (§5.4): participants keyed through filter values and listened to
  the first bullets before deciding to go deeper; 3 of 5 asked for comparison before it
  was shown; for comparative tasks 3 used Comparison mode, 2 used Summary and computed
  by hand.
- Navigation (§5.4): strategies differed (JAWS H key, VoiceOver item chooser, browser
  find to jump to a bar label and then nearby headings).
- Learnability (§5.4): 4 of 5 said they could learn it without help; P3, the least
  familiar with data tools, needed more training.

**Limits.**
- Authors (§6): needs a larger study; only grid layouts and dropdown widgets; in-chart
  navigation is basic (Highcharts); facts are one per component and may not scale.
- Mine: n = 2 co-designers who became co-authors, then n = 5 users recruited through
  contacts; no baseline (e.g. the same dashboard without Azimuth, or Highcharts only);
  no time or error measures that the authors stand behind; Likert data not in the paper;
  observer present and talk-aloud encouraged, so social desirability is likely. The
  ordering rules (KPIs first, one fact per component) come from two people. Dashboards
  are small (3-12 components); there is no hierarchy deeper than page > component >
  Highcharts chart.

**Takeaways for Everygraph.**
1. Announce what changed, briefly, and keep it re-readable (m5-16, viewer live region).
   When focus moves on the map, the inspection panel, breadcrumb and caption change. An
   Azimuth-style change line ("extent, then key facts") in one `aria-live="polite"`
   region, also kept as text in the panel, matches our `aria-live` panel. Do not make
   every panel update live: the focused tree item already speaks; a live region on top
   doubles speech. Rule proposal: the tree item speaks on focus; the live region speaks
   only for changes not caused by focus moves (search results, a filter, a layout change).
   Cheapest test: in Playwright, count announcements per arrow press (expect one).
2. A read-again key and a verbosity toggle (m5-16 gap). Alt+- (read last change) and
   Alt+M (summary vs comparison) are concrete, modifier-based, so they fit WCAG 2.1.4 and
   our "single keys only on map focus" rule. For us: a key that re-reads the focused
   region's full description, and a toggle between short (count, position) and long
   (adds strongest connection, "shown X of Y"). Comparison mode maps to "relative to
   parent or previous sibling" ("3.2% of parent, 2nd largest"). Evidence: one study of 5.
3. Use native structure for the non-map parts (m5-16, m5-06). Users relied on their own
   screen-reader commands and browser find (§5.4). So the inspection panel, breadcrumb,
   search and share dialog should be headings, landmarks, links and native controls, not
   custom widgets. Note a tension: Data Navigator-style rendering keeps only the focused
   region and its siblings in the DOM, so browser find cannot reach other regions. Our
   search must cover this role and be reachable by a landmark.
4. Make implicit interactions explicit (DG2). Both blind co-authors had not known that
   dashboards they used could be filtered (§3). Our viewer draws links only for the
   selection; a screen-reader user must hear that this exists and how to reach it (e.g.
   "strongest connection: region B, weight w; 12 more" as a list), not only see it.
5. A layout summary on entry (m5-16 template, map level). Azimuth's three-part entry
   text (what it is, key facts, how it is laid out) is a model for the map's first
   announcement: "map of N nodes in K top regions; largest is ...; use arrows to move".
6. Agent-driven session: Azimuth's protocol (training, targeted tasks with page reload,
   open exploration, debrief) can be copied as the script for agents. Its own numbers
   show why we should not claim a success rate from such a session.

**Safe claims and do-not-claim.**
- Safe: "Azimuth (Srinivasan et al. 2023) announces dashboard changes in a polite live
  region that stays on the page, with a summary and a comparison mode; 5 BLV participants
  used it in an exploratory study (§4.4, §5)."
- Safe: "Screen-reader users in that study navigated with their own screen-reader
  commands when the page used standard headings and form controls (§5.4)."
- Do not claim: that Azimuth improves accuracy or speed (no baseline; authors disclaim
  the numbers); that its fact ordering is validated; that the live-region design scales
  to frequent updates such as focus moves on a map; that 4.6/5 means anything beyond
  five friendly participants.

**Citation leads.** Borodin et al. ASSETS 2008 "What's new? Making web page updates
accessible" (live updates); Siu et al. W4A 2021 COVID-19 data access
(10.1145/3430263.3452432); Srinivasan et al. TVCG 2018 Voder data facts
(10.1109/tvcg.2018.2865145); Potluri et al. CHI 2021 visual semantic understanding;
Blanco, Zong, Satyanarayan, Olli (VIS 2022 poster); Purich et al. on dashboards in the
wild; Sharif et al. 2022 geospatial (already a lead).

**Decision proposed.** experiment: in m5-16, prototype (a) one polite live region for
non-focus changes, (b) a re-read key and a short/long verbosity toggle, (c) an entry
summary with layout, (d) native landmarks for panel, breadcrumb and search; check each
in the agent-driven session and later with real screen-reader users. The evidence (2 +
5 people, no baseline) supports trying these, not claiming them.
