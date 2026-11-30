---
id: ducasse-2018-interactivemaps
title: Accessible Interactive Maps for Visually Impaired Users
authors: Julie Ducasse, Anke M. Brock, Christophe Jouffrais
year: 2017
venue: Chapter in "Mobility of Visually Impaired People" (Springer International Publishing), pp. 537-584
doi: 10.1007/978-3-319-54446-5_17
arxiv: 2208.14685
record: crossref:10.1007/978-3-319-54446-5_17
fulltext: https://arxiv.org/pdf/2208.14685 (author manuscript marked "To appear"; also https://inria.hal.science/hal-01515347v1/document)
local: /home/tux/graphlab/papers/r10-users/2018-ducasse-interactivemaps.pdf sha256:a25f4c2f6ccdb4b9a6cc20708559335d312c5fdd7a42a0f8774ba9e02a5d7f41
read: full
read_parts: [§I.1-I.3, §II.1.1-II.1.4, §II.2.1-II.2.4, §III.1.1-III.1.3, §III.2.1-III.2.2, §III.3.1-III.3.2, §III.4.1-III.4.4, §IV, references (scanned)]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
Note on the id: Crossref gives the issue date 2017-08-22, so `year` is 2017. The id keeps
"2018" as assigned by the area agent; the area agent may rename it.

**Problem and contract.** A narrative review of interactive maps for visually impaired
(VI) people, up to about 2016. It proposes a classification and terms, compares the
classes on cost, content, readability and interactivity, reviews studies of spatial
learning, and compares maps with other graphics (§I.3). Search: ACM DL, SpringerLink, IEEE
Xplore, Google Scholar; only prototypes made for VI people, peer-reviewed, implemented;
one publication per prototype (§I.3). It does not report how many works it found or
screened, and it has no summary table. It is not a systematic review. The text read is
the author manuscript; page numbers of the Springer version could not be checked, so this
card cites sections. Brock and Jouffrais are authors of several studies the chapter
reports (Brock et al. 2014, 2015; Ducasse et al. 2016; Bardot et al. 2014, 2016).

**How it works (the classification, §II).**
- Digital Interactive Maps (DIMs): the display is only digital (§II.1).
  - Regular 2-D pointing devices: keyboard, joystick, tangible pointers (mouse, stylus on a
    digitizer, a tracked toy) (§II.1.1).
  - Pointing devices with somatosensory feedback: force feedback (mice, gamepads, Phantom,
    Falcon, GRAB) and cutaneous feedback (pin mice, latero-tactile displays) (§II.1.2).
  - Finger-based exploration: touch devices (touchpads, phones, tablets, tabletops) and
    camera tracking (§II.1.3).
- Hybrid Interactive Maps (HIMs): a digital and a physical display (§II.2).
  - Interactive Tactile Maps: raised-line overlays on touch screens, camera-tracked tactile
    or 3-D printed maps, the erasable LineSpace (§II.2.1).
  - Tangible Maps: physical objects that stand for map elements (§II.2.2).
  - Refreshable Tactile Maps: raised-pin displays (§II.2.3).
- Two cross-cutting ideas: the number of points of contact, and whether the device gives a
  stable haptic reference frame (§I.2.2, §III.1.2). Keyboard and joystick are "isometric":
  movement is relative to the last position, so the user cannot feel where the cursor is
  (§III.1.2).

**Results, with their conditions.** All results below are secondary: the chapter reports
other studies, often without n or statistics. Sample sizes are as the chapter states them.
- Keyboard maps. iSonic (Zhao et al. 2008): a 3x3 grid on the numeric keypad plus arrow
  keys; most participants used the 3x3 keys to move and the arrows for adjacency questions;
  7 participants solved "complex tasks" (§II.1.1, §II.1.3). Delogu et al. 2010, keyboard
  against tablet on a sonified map: no significant difference in map recognition; tablet
  users explored more regions, changed direction more and were faster; the authors blame
  the missing haptic reference frame and step-by-step moves (§II.1.1; n not given). Both
  Zhao and Delogu report that keyboard users found it hard to know where the cursor was
  (§III.1.2). The chapter concludes that keyboards suit commands better than 2-D
  exploration (§II.1.4).
- Interactive against plain tactile maps (§II.2.1, §III.2.2):
  - Brock et al. 2015: 24 blind participants, an unknown neighbourhood, the same content on
    a raised-line map with a braille legend and on an interactive raised-line map.
    Interactivity "significantly shortened exploration time and increased user
    satisfaction"; the chapter does not report a gain in spatial-learning accuracy. Same
    authors as the chapter.
  - Wang, Li and Li 2012: the interactive map was quicker in 64% of cases for finding start
    and end points, not for route exploration; the chapter itself warns of a confound (the
    tactile map had no text).
  - Weir et al. 2012: participants preferred an interactive raised-line map to a
    touchscreen or keyboard DIM (n not given). Wang et al. 2009: 6 blind users, positive
    comments only.
  - Zeng and Weber 2014: 10 blind users; reading street names and planning a journey
    worked on a raised-pin display and on a raised-line map, and failed on a tablet DIM.
  - Jacobson 1996: an interactive tactile map gave more accurate sketches than route
    learning with a mobility instructor (n not given).
- DIMs and spatial learning (§III.2.2): blind-participant studies are small (Jacobson 1998,
  5 VI + 5 blind; Heuten et al. 2007, 11; Yairi et al. 2008, 4; Simonnet et al. 2009, 2;
  Picinali et al. 2014, 5 + 5; Yatani et al. 2012, 10 blind + 2 low vision). The chapter's
  own conclusion: with DIMs, spatial learning "was limited to simple topological features"
  except in Yairi et al. 2008.
- Relational descriptions: Lohmann and Habel 2012, 24 blindfolded sighted participants;
  adding speech about relations between items gave more precise spatial knowledge, more
  for landmarks than for routes (§III.2.2).
- Other techniques: Kane et al. 2011, 14 blind users on a tabletop: Touch-and-Speak was
  fastest, then Edge Projection; VoiceOver had significantly more wrong answers and ranked
  lower (§II.1.3). Bardot et al. 2016, 12 VI participants: a Grid-Filter technique was
  efficient for selection and comparison (§II.1.3). Brock et al. 2015 observed that users
  prefer no interactive feedback on a first exploration (§III.1.2).
- Zoom and pan (§III.1.3, §II.2.4, §III.4.3):
  - "Performing zooming and panning operations on DIM, without any tactile cue, leads to
    sensory and cognitive challenges that have not yet been addressed in any experimental
    study" (§III.1.3).
  - On tactile overlays, a new scale needs a new overlay. The user must stop, restart the
    exploration, and find reference points common to both views; scales not prepared in
    advance are impossible (§III.1.3, §II.2.4). Tangible maps must be rebuilt to rescale
    (Shaer et al. 2009, "scalability") (§III.1.3).
  - When the view moves under a fixed device ("inertial displacement"), the reference frame
    is lost without good feedback (§III.1.2).
  - Poppinga et al. 2011, 8 blindfolded sighted users: drawings after the "zoomed-out" map
    were less accurate than after the "zoomed-in" map; up to 15 minutes to sketch a small
    map (§II.1.3, §III.1.1, §III.2.2).
  - The chapter proposes no semantic or hierarchical zoom. The nearest ideas it reports
    are "levels of information": two levels switched by a key (Petit et al. 2008), levels
    reached by repeated tapping (Talking TMAP), user-set scale and level of detail (De
    Felice et al. 2007), adaptive level of detail (Levesque et al. 2012), a scroll bar that
    shows which part is displayed (Shimada et al. 2010), and iSonic's functions: a "gist"
    overview played as a sound sequence, details on demand, information level, "situate"
    (state of the interface), select, brush between table and map, filter, search
    (§II.1.2, §II.2.3, §II.2.4, §III.1.3). None of these was tested for zoom as such.
  - The research agenda asks for interaction techniques for zooming, panning, annotating
    and collaborating (§IV).
- Maps and other graphics (§III.3.2): all graphics use dots, lines, areas and labels; the
  authors found no "significant difference" between maps and diagrams on layout,
  complexity, dynamics and use. This is an analytic judgement, not a test, and the authors
  say comparative experiments are needed. One graph-structure system is named (Bernareggi
  et al. 2008: insert, delete, connect nodes) (§III.3.1).

**Limits.**
- Narrative review, no counts, no quality appraisal, no effect sizes. Many cited studies
  have n below 12, blindfolded sighted participants, or no statistics.
- The strongest comparative evidence (Brock et al. 2015) is the authors' own and concerns
  interactive against plain tactile maps, both with a physical overlay. It says nothing
  about screen-reader-only or keyboard maps.
- Literature ends about 2016. Screen-reader navigation of web visualizations (Zong 2022,
  Olli, Data Navigator) came later and is absent.
- All maps are geographic, small (a neighbourhood, a country's regions, up to about twelve
  tangible objects in Ducasse et al. 2016, §II.2.2). None has a deep hierarchy or more than
  a few hundred elements.

**Takeaways for Everygraph.**
1. The m5-16 ARIA tree is a keyboard DIM: no tactile cue, step moves. The chapter's
   evidence says such users lose track of position (§III.1.2). The m5-16 answer, a
   structural position ("3 of 64") and a breadcrumb instead of a spatial cursor, is the
   right kind of compensation (iSonic's "situate"), but no study here tests it. Where:
   m5-16 description template. Test: in the agent session, after a random sequence of
   moves, ask the agent where it is; count wrong answers.
2. Descending a level is the abstract equivalent of changing scale. The chapter names two
   costs: the interruption, and the need for reference points common to both views
   (§III.1.3). m5-16 already speaks the level only when it changes. Add, on each descent,
   the parent's name and the child's share of it ("in R12, 3 of 64, 4% of R12"), so one
   reference survives the change. Where: the description template in m5-16. Cost: a few
   words per announcement; risk: verbosity. Test: the same "where am I" probe, with and
   without the parent context.
3. An overview before details is missing in m5-16. iSonic's "gist" and Bardot's spatial
   overview are the reported precedents (§III.1.3), and Brock 2015 users wanted to explore
   quietly first (§III.1.2). A text "gist" of the children (count, size spread, the largest
   few) on entering a region fits the tree. Where: m5-16 scope or a follow-up issue.
   Sonified gist: defer, needs real users.
4. Relations help: speech about relations between items improved spatial knowledge
   (Lohmann and Habel 2012, blindfolded sighted, §III.2.2). This supports "strongest
   connection with its weight" in the m5-16 template, with low confidence.
5. Do not add a free 2-D cursor over the canvas for non-visual users. The chapter's
   evidence on keyboard and joystick cursors (§II.1.1, §III.1.2) and the meaningless
   geometry of the Everygraph layout point the same way.
6. Synced canvas highlight for a sighted helper: the only support here is the general
   claim that hybrid maps help collaboration and that Mappie's colours serve low-vision
   and sighted users (§II.2.1). Weak, but no evidence against.

**Safe claims and do-not-claim.**
- Safe: "Zoom and pan on non-tactile interactive maps had not been studied experimentally
  as of this review (Ducasse et al. 2017, §III.1.3)."
- Safe: "Keyboard users of sonified maps reported trouble knowing their position (Zhao et
  al. 2008; Delogu et al. 2010; as reviewed in §III.1.2)."
- Safe: "In one study of 24 blind participants, an interactive raised-line map shortened
  exploration time and raised satisfaction over the same map without interaction (Brock et
  al. 2015, reported in §II.2.1)."
- Do not claim the review shows interactive maps improve spatial learning in general, nor
  that it supports keyboard or screen-reader maps: its positive evidence is mostly on
  tactile-overlay maps.
- Do not claim it proposes or validates semantic or hierarchical zoom: it does neither.
- Do not claim its findings transfer to network maps: §III.3.2 is a judgement, untested.

**Citation leads.** Brock et al. 2015 (10.1080/07370024.2014.924412); Delogu et al. 2010
(10.3109/17483100903100277); Kane et al. 2011 Access Overlays (10.1145/2047196.2047232);
Poppinga et al. 2011 TouchOver map (10.1145/2037373.2037458); Zeng, Miao, Weber 2014
(10.1093/iwc/iwu006); Levesque et al. 2012 adaptive level of detail in refreshable tactile
graphics; Lohmann and Habel 2012 (relational verbal descriptions); Bardot et al. 2016
(10.1145/2935334.2935342); Bernareggi et al. 2008 graph structures
(10.1145/1358628.1358747); Yatani et al. 2012 SpaceSense (10.1145/2207676.2207734).
Forward: citers on "non-visual zoom", "hierarchical navigation" and accessible maps after
2017 (e.g. Brock's later work).

**Decision proposed.** experiment (cheap). Keep the m5-16 tree. Add the parent context on
level change and a text gist of the children to the description template, and test both
with the agent "where am I" probe. Defer sonification and any spatial cursor.
