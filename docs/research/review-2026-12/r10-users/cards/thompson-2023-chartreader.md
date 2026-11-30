---
id: thompson-2023-chartreader
title: "Chart Reader: Accessible Visualization Experiences Designed with Screen Reader Users"
authors: John R. Thompson, Jesse J. Martinez, Alper Sarikaya, Edward Cutrell, Bongshin Lee
year: 2023
venue: CHI 2023 (Proceedings of the 2023 CHI Conference on Human Factors in Computing Systems), ACM, pp. 1-18
doi: 10.1145/3544548.3581186
record: openalex:W4366549553 (bibliographic data confirmed via crossref:10.1145/3544548.3581186)
fulltext: https://cutrell.org/papers/Thompson-CHI2023-ChartReader.pdf
local: /home/tux/graphlab/papers/r10-users/2023-thompson-chartreader.pdf sha256:a127130b6b372080ffa5bb79b9e930ca6628e0c0db898f88022984cd24c7bfba
read: full
read_parts: [§1-7, Tables 1-3, Figs. 1-6 (captions), references; supplementary material not read]
retrieved: 2026-11-30
area: r10-users
cites: [sharif-2021-screenreader, sharif-2022-voxlens]
cited_by: [srinivasan-2023-azimuth]
---
**Problem and contract.** Most web charts do not work with screen readers. Alt text is
shallow and a raw table is a burden (§1). The authors build Chart Reader, a web
"accessibility engine" that turns a chart into a keyboard-navigable hierarchy with
descriptions, author-written insights and sonification. It needs no plugin, no special
screen reader and no extra hardware (§1, §2.4). It extends Zong et al. 2022 (structure,
navigation, description) with two more design dimensions: non-speech audio and focus
(filtering) (Table 1). Scope: single-series line, multi-series line, stacked bar (§3.2,
§6.5). Node-link diagrams and maps are named as future work (§6.5).

**How it works.**
- Inputs: a tidy CSV with no missing values, an insights JSON (title, label, target
  range or values, type), a chart configuration JSON (§4.1.1).
- Structure (§4.1.2, Figs. 2-3): a summary description on the page; then five branches
  Data Insights, X-Axis, Y-Axis, Data Points, Filters (plus Compare Series for
  multi-series). Insights are grouped by type, then individual insights. X bins hold
  per-series averages (numeric) or totals (categorical); Y bins hold spans of data per
  value range. From an insight or a bin the user can jump to the data it targets.
- Keys (Table 3, §4.1.2): Enter down a level, Esc up; Left/Right siblings; Up/Down
  between series (v3); Home/End first/last sibling; Page Up/Down jump 5 siblings;
  single-letter jumps to top-level regions (I, X, Y, D, F). Shift + Enter plays the
  element's data as tones; Shift + a navigation key moves and sonifies instead of
  speaking. When sonification stops, the last value is spoken.
- Speech on focus: on Tab into the chart the screen reader hears the chart, a prompt
  "press Enter to start", then the summary insight (§4.3). At the first level, "Data
  insights. There are 11 total data insights: 1 summary, 5 trends, 4 landmarks, 1
  statistics" (§4.3). Each item ends with its position, e.g. "10 of 19 bins" (§4.4),
  "4 of 5 trends" (§4.3). When the user switches series, the series name is spoken first
  "to call attention to the change in structure" (§4.4).
- Audio: pitch on a log scale relative to the Y-axis height, square waves (§2.2, §5
  "External consistency"); stereo panning to compare series; a "bonk" earcon at a
  boundary; a "drip" for an invalid sonify (Table 3).
- Document mode: a key exposes the focused description as normal page text, so the user
  can read it by sentence, word or character (§5 "Reading vs. Announcements").
- Method (§3): "parallel co-design", one-on-one remote sessions over five months, three
  one-hour sessions per partner, prototype revised between rounds (Fig. 1). 10 BLV
  partners (7 men, 3 women), all recruited from Microsoft by an internal mailing list
  (§3.1). Screen readers: NVDA 9, JAWS 5, Narrator 6 (§3.1). 3 born blind, 3 lost
  vision in childhood, 3 in adulthood, 1 low vision (§3.1). Several had long experience
  building assistive technology (e.g. 18 years) (§3.1). 7 of 10 attended all three
  sessions (§3.2). Two questions per session (Table 2), for engagement, not as a test.
  Analysis: deductive coding with five codes (positive, negative, unusual, requested
  feature, bug) (§3.2).

**Results, with their conditions.** All results are qualitative design lessons (§5). No
task accuracy, time, error count, or rating is reported, including for the Table 2
questions.
- Hierarchy: kept from session 1 to 3 and made deeper; partners called it "a zoom-in and
  zoom-out model" (P6) and asked later for lateral moves across branches, e.g. x-axis to
  y-axis (§5 "Orthogonal, varied access").
- Boundaries beat wrap-around: a boundary earcon was "more useful for navigation and
  orientation than having wrap around" (§5 "Orientation and signposts"). Home/End and
  letter jumps were added as signposts and as an escape when lost (same section).
- Verbosity: removing redundant parts (e.g. the series name inside a series) had "a
  mixed reception"; partners still wanted the full data at times (§5 "Orientation").
- Key conflicts: most partners accepted Enter/Esc for levels; one expected Up/Down
  arrows for levels. The authors keep Enter/Esc and propose customizable keys (§5
  "External consistency"). The low-vision partner expected Up/Down in a vertical list.
- Insights: partners asked for a fixed template per insight type ("a predictable
  format", P5) and for descriptions of tangible things, not visual metaphors (§5
  "Describe insights, not annotations").
- Long spoken descriptions are hard to remember and slow to replay; hence document mode,
  which some found clumsy because they must switch screen-reader modes (§5 "Reading vs.
  Announcements").
- Requested but not built: user-defined bins, queries like "find the nearest peak",
  and a "where am I" description of the current location and nearby points of interest
  (§5 "Random access to data").
- Sonification was liked when driven by navigation (Shift + arrows), not as autonomous
  playback; interleaving speech and tones across several series was "difficult to
  follow"; more than two stereo series could not be separated (§5 "Interoperability",
  "Enabling comparisons").
- Web platform limits: NVDA says "selected" whenever Shift is held; Caps Lock is eaten by
  the screen reader; no API tells the page the speech rate, so timing cannot be
  synchronized (§6.2).

**Limits.**
- Authors: focus on blind users, little visual support for low vision (§6.4); works best
  for expert screen-reader users (§6.4); datasets chosen by the team (§6.4); fewer
  sessions than planned and partners forgot controls between sessions (§6.4); needs a
  larger evaluation and tutorials (§6.5).
- Mine: the sample is 10 colleagues of the authors at one company, several of them AT
  professionals; this is an expert, friendly population. Each lesson is backed by one to
  three quotes, not by counts of how many partners agreed. There is no comparison with a
  table or with Zong's tree. The charts are small (e.g. 19 year bins, 5 series, 5
  countries, §4.4-4.5); nothing is said about hundreds of siblings. Insights are written
  by the author (§4.1.1); automatic generation is open (§6.5). The tree is a fixed chart
  grammar (axes, bins), not a data hierarchy like Everygraph's.

**Takeaways for Everygraph.**
1. Key redundancy for levels (`design/DECISIONS.md`, "The map's keyboard model";
   m5-16). Chart Reader uses Enter/Esc for levels and arrows for siblings; one partner
   expected arrows for levels (§5). Our model uses arrows for levels and also Enter/Esc
   (foundations § 9). Keep both bindings. Cost: none. Test: Playwright checks that Down
   and Enter give the same focus and announcement.
2. No wrap-around among siblings; announce the edge (m5-16 description template). With
   64 siblings sorted by size, "64 of 64" plus a short "last" (or an earcon) is enough.
   Evidence is one boundary-tone design change in co-design (§5), not a measurement.
3. Add Home/End (first/last sibling) and Page Up/Down (jump a fixed number) to the m5-16
   key list. Fan-out up to 64 makes these more useful than in a 19-bin axis. Home is
   "first sibling" in Chart Reader and in the WAI-ARIA tree pattern, but "root" in m5-16:
   this is a conflict to settle in the keyboard model row. Proposal: Home/End =
   first/last sibling (tree convention); root via a separate key or the breadcrumb.
4. Speak the summary first, details on demand (m5-16 template). Chart Reader speaks the
   chart summary and summary insight on entry, then counts by type at each level, then
   the item with "k of n". This supports our order (kind, count, position) and "level
   only when it changes" (§4.4 series-first on change). It does not test any order.
5. A "where am I" key and a readable copy of the description (m5-16 scope gap). Partners
   asked for location relative to nearby points (§5) and for review of long text
   (document mode, §5). For us: a key that reads the breadcrumb path and counts; and the
   inspection panel as ordinary text outside the `role=tree` widget so browse mode works.
6. Sonification: defer. Chart Reader's audio relies on a sequential order (§6.5 says it
   is unclear for maps). Our siblings sorted by size are a sequence, so a Shift+arrow
   tone per size would be cheap, but no study supports it for hierarchies.
7. Agent-driven session (m5-16): the platform bugs in §6.2 (NVDA "selected" on Shift,
   speech timing) are invisible to a Playwright agent. The agent session can check
   structure and text, not screen-reader behaviour. Keep "usable with a screen reader"
   behind a real session, as m5-16 already says.

**Safe claims and do-not-claim.**
- Safe: "In a co-design study with 10 blind or low-vision screen-reader users, a
  hierarchical tree with Enter/Esc levels, arrow siblings, Home/End, boundary cues and
  grouped, templated insights was kept and refined across three rounds (Thompson et al.
  2023, §5, Table 3)."
- Safe: "Partners preferred hard boundaries to wrap-around (§5)."
- Do not claim: that Chart Reader improves accuracy or speed (no measure reported); that
  sonification helps blind users understand hierarchies or maps; that the key bindings
  are validated for all screen-reader users (one partner disagreed, all were Microsoft
  staff).

**Citation leads.** Siu et al. CHI 2022 audio data narratives (10.1145/3491102.3517678);
Fan et al. TACCESS 2022 (10.1145/3557899); Holloway et al. Infosonics CHI 2022
(10.1145/3491102.3517465); Hennig et al. 2017 accessible web maps (10.14714/CP88.1391);
Chundury et al. TVCG 2021 (10.1109/TVCG.2021.3114829); Lundgard and Satyanarayan 2022
(already a lead); forward: Azimuth (srinivasan-2023-azimuth) cites it.

**Decision proposed.** adopt (as design input for m5-16): keep Enter/Esc as redundant
level keys, add Home/End/Page keys, hard edges with an edge cue, summary-first order, a
"where am I" key, readable panel text. defer: sonification. Evidence is qualitative and
from an expert in-house sample, so treat each item as a hypothesis for the formative
session, not as a validated result.
