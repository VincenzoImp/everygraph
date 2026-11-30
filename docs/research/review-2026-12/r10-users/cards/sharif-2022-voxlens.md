---
id: sharif-2022-voxlens
title: "VoxLens: Making Online Data Visualizations Accessible with an Interactive JavaScript Plug-In"
authors: Ather Sharif, Olivia H. Wang, Alida T. Muongchan, Katharina Reinecke, Jacob O. Wobbrock
year: 2022
venue: CHI '22 (CHI Conference on Human Factors in Computing Systems), pp. 1-19
doi: 10.1145/3491102.3517431
record: openalex:W4225166214 (bibliographic data confirmed via crossref:10.1145/3491102.3517431)
fulltext: https://faculty.washington.edu/wobbrock/pubs/chi-22.04.pdf
local: /home/tux/graphlab/papers/r10-users/2022-sharif-voxlens.pdf sha256:5460b9a611d90d76dceecba44689a590a5d6c2d2f1af16a14f4455617bc0a81c
code: https://github.com/athersharif/voxlens and https://github.com/athersharif/sonifier (named in §1, §3.1.4; not read; licence not stated in the paper; the paper itself is CC BY 4.0)
read: full
read_parts: [Abstract, §1-8, Tables 1-8, Figs. 1-5 (captions; plots are images), Appendix A-C, references]
retrieved: 2026-11-30
area: r10-users
cites: [sharif-2021-screenreader]
cited_by: []
---
**Problem and contract.** A JavaScript plug-in that makes a chart usable with a screen
reader with one line of code, for any of ChartJS, D3 and Google Charts. Scope: 2-D,
single-series bar, line and scatter charts (§3, §3.4, §7). Voice input needs the Web
Speech API, so it works fully only in Chrome (§3.4, §7). No networks, trees, maps or
hierarchies.

**How it works.**
- Three modes, each on a key shortcut (Table 1; Ctrl+Shift or Option plus A/1, S/2, M/3,
  I/4 for instructions). On focus the chart announces its type, title and how to get
  instructions (§3.2.1).
- Question-and-answer (§3.1.2): press a key, hear a beep, speak a free-form question.
  Speech via Web Speech API and P5 Speech; commands matched with approximate string
  matching. Commands (Table 2): maximum, minimum, axis labels, ranges, mean, median, mode,
  variance, standard deviation, sum, "[x label] value" for one point, commands list,
  help. Several commands in one utterance give one combined answer. Each answer echoes the
  question ("I heard you ask about the maximum. The maximum is ...") and unknown input gets
  "Command not recognized".
- Summary (§3.1.3): one fixed sentence template (Lundgard and Satyanarayan Level 1):
  title, x axis, y axis with range, max with its label, min with its label, average. No
  trend yet (stated as work under way). No verbosity levels; personalization is future
  work. Wizard-of-Oz users asked for "only the minimum amount of information" by default.
- Sonification (§3.1.4): each point maps linearly to 130-650 Hz (min to max) with Tone.js;
  a sawtooth sound marks steps along x; discrete notes; no speed control.
- Output path (§3.3): text goes into a temporary off-screen `div` with `aria-live` (plus
  `role="alert"` on macOS), read by the user's own screen reader with its own voice and
  speed, then removed from the DOM. The plug-in sets the container's `aria-label`
  (§3.5).
- Design process: Wizard-of-Oz study with 5 screen-reader users (Table 7) (§3.1.1).

**Evaluation design (§4).**
- 22 screen-reader users recruited; 1 failed the tutorial and was dropped; N = 21, 189
  trials (§4.1, §4.4). Mean age 45.3. Paid $20.
- Interactive tutorial first: mean 12.6 min (SD 6.8) (§4.3).
- Same libraries, data sets, question categories, complexity levels and 4-option
  multiple choice as sharif-2021-screenreader (§4.2).
- **The control group is not new.** VX = no is the 36 screen-reader users of Sharif 2021
  (§4.4). It is a historical control: different people, a different session, no tutorial,
  no random assignment. The paper does not say whether any person took part in both.
  Comparisons with sighted users also reuse the 2021 sighted group.
- Stimuli detail (§4.2): ChartJS canvas with `role="img"` and `aria-label` = title; no
  scaffolding on Google Charts and D3; Google Charts has its hidden table.
- Measures: binary accuracy (AEI); IT = time of screen-reader focus on the chart element.
- Models: mixed logistic regression AEI <- VX + VX x VL + VX x CMP + VX x DF + Age +
  Subject; linear mixed model on log IT with the same terms (§4.4). Main effects of VL,
  CMP, DF left out on purpose.
- Interviews with 6 of the 21 (§4.5); NASA-TLX with all 21 (§5.4).

**Results, with their conditions.**
- Accuracy (§5.1, Table 3, Table 4): 141/189 (75 %) with VoxLens vs 109/324 (34 %)
  without; "122 % improvement" (relative). chi2(1, N=57)=38.16, p<.001, Cramer's V=.14.
  VX x VL chi2(4, N=57)=82.82, p<.001, V=.20; VX x DF chi2=17.95, p=.001; VX x CMP
  chi2=8.90, p=.064.
- By library (Table 3): ChartJS 11 % -> 79 %, D3 17 % -> 75 %, **Google Charts 73 % ->
  70 %**. With a data table present, VoxLens gave no gain in accuracy. The whole 122 % comes
  from the two libraries with no real text alternative.
- By difficulty with VoxLens (Table 3): low 92 %, medium 60 %, high 71 %. By complexity:
  low 83 %, medium 76 %, high 65 %.
- Time (§5.2, Table 5): 54.1 s (SD 21.9) vs 84.6 s (SD 75.2), "36 % lower".
  F(4,54)=12.66, p=.001, partial eta2=.19. VX x VL F(4,444)=33.89, eta2=.23; VX x DF
  eta2=.12; VX x CMP not significant (p=.118). Age F(1,54)=5.03, p=.029 (text) but listed
  with df 4 in Table 5.
- Against sighted users (2021 data) (§5.1, §5.2, §6.3): accuracy difference not
  significant (p = .077; the authors say this does not show the gap is closed); gap "from
  62 % to 15 %". Time: SRU effect F(4,54)=48.84, eta2=.48; VoxLens users took 99 % more
  time than sighted users (54.1 s vs 27.2 s).
- Mode use and errors (§6.2): Q&A 71.9 % of uses, summary 22.5 %, sonification 5.5 %. Of
  Q&A uses, 49.9 % were recognized and answered; 34 % failed speech parsing; 16.1 % asked
  for unsupported commands (e.g. "correlation coefficient"). Answers: 75 % correct, 11 %
  wrong, 15 % "unable". Of 48 not-correct answers, 25 (52 %) were symmetry comparisons.
- Interviews (§5.3, n=6): Q&A the "top" feature; summary a good start; sonification helps
  with trend; users want personal settings (summary on/off, sonification speed,
  continuous tone).
- NASA-TLX (§5.4, 1-20 scale): physical 3.4, temporal 5.7, performance 5.6 (lower =
  better), mental 7.8, effort 9.9, frustration 8.3. No baseline to compare.

**Limits.**
- Historical control with a tutorial only in the treatment group; time and practice
  effects and cohort differences are confounded with VoxLens. Not a randomized or
  within-subject comparison.
- Statistical reporting has errors: df of 4 for a two-level factor (VX, SRU, Age) in
  Table 5 and §5.2; "F(444)=14.41" missing a df; chi2(4) for VX x VL where 2 is expected;
  §5.2 says p<.05 where Table 5 says .001. Appendix Table 8 "Both Groups" column repeats
  the 2021 Table 6 numbers (e.g. 40.6/28.0, 67.5/78.7, 127.0/127.4) and its N do not add
  up to 57 (e.g. > 70: means 217.1 and 60.1 cannot average to 127.0). Treat secondary
  numbers with care.
- Speech recognition failed half the time (§6.2), yet accuracy rose: the gain likely
  comes from computed answers (max, min, mean) more than from voice.
- Small charts (5-170 points), single series, 2-D; questions match the commands exactly
  (max, min, value); that favours a query tool.
- Interviews with 6 users, chosen from enthusiasts of the tool; "game-changer" quotes
  are not evidence of effect.

**Takeaways for Everygraph.**
- Computed answers beat walking the data. The largest gain is on order statistics and
  lookups that VoxLens computes (Table 3: low difficulty 92 %). For m5-16, add to the
  structure layer a small set of keyboard "answer" keys or a text query, not voice:
  largest child, smallest child, count, total, strongest link, "find child by name".
  They map to the existing search and description template. Answer through the existing
  `aria-live` panel, echoing the question ("Largest child: ..."). Cost: small (data are
  already in the map). Risk: low. Alternative: rely on table sorting only. Cheapest
  falsifiable test: in the agent session, compare steps and errors for "which child of
  region X is largest" with and without the key.
- Voice input: do not adopt. Half of the commands failed (§6.2), Chrome only (§7).
- Verbosity and description levels: VoxLens has one fixed summary and no levels; users
  asked for "minimum by default" and for settings (§3.1.3, §5.3.5). It gives no tested
  design for verbosity control. m5-16's template (kind, count, position, strongest link,
  "shown X of Y"; level only when it changes) already covers the same content plus
  structure. A terse/full switch is cheap but untested here.
- Sonification: 5.5 % of uses (§6.2), only for Cartesian trends (§3.1.4). A community
  hierarchy has no natural x order. Defer.
- Output through the user's own screen reader via `aria-live` and removal from the DOM
  after reading (§3.3) matches m5-16's "only the focused element in the DOM". Watch the
  `aria-label` override conflict they report (§3.5).
- The paper does not test navigation (no tree, no arrow-key traversal of points). It
  says nothing for or against m5-16's ARIA tree, fan-out 64, synced canvas highlight, or
  "children as a table". The Google Charts row (73 % -> 70 %) suggests a query layer adds
  little on top of a table for accuracy; its time gain there is only in Fig. 5.
- Licence of the code not stated in the paper; nothing to reuse without checking the
  repository's licence file.

**Safe claims and do-not-claim.**
- Safe: "VoxLens raised screen-reader users' accuracy on 2-D charts from 34 % to 75 % and
  cut time from 84.6 s to 54.1 s, against a historical control (Sharif et al. 2022,
  Tables 3-5)." "Most uses were question-and-answer (71.9 %); sonification was used 5.5 %
  of the time (§6.2)."
- Do not claim: a randomized or controlled comparison; that VoxLens closes the gap with
  sighted users (p = .077, and time is still about 2x); a gain where a data table exists
  (73 % -> 70 %); that voice input works (49.9 % recognized); anything about graphs,
  hierarchies or verbosity levels.

**Citation leads.** Lundgard and Satyanarayan 2022, four-level model of semantic content
(10.1109/tvcg.2021.3114770); Sharif et al. ASSETS'22 geospatial (10.1145/3517428.3550363);
Sharif et al. W4A'23 drill-down (10.1145/3587281.3587961); Zhao et al. 2008 iSonic
(10.1145/1352782.1352786); Kim, Hoque, Agrawala CHI'20 chart question answering
(10.1145/3313831.3376467); Marriott et al. 2021 call to action (10.1145/3457875);
Srinivasan et al. CHI'21 natural-language utterances for visualization.

**Decision proposed.** experiment, narrowly: add computed "answer" keys (extrema, count,
total, strongest link) to the m5-16 structure layer and test them in the agent session.
Reject voice input. Defer sonification. Monitor the authors' later work (W4A'23
drill-down, ASSETS'22 geospatial).
