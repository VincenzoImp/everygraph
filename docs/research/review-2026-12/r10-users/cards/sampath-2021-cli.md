---
id: sampath-2021-cli
title: Accessibility of Command Line Interfaces
authors: Harini Sampath, Alice Merrick, Andrew Macvean
year: 2021
venue: CHI '21 (Proceedings of the 2021 CHI Conference on Human Factors in Computing Systems), Article 489, 10 pages
doi: 10.1145/3411764.3445544
record: crossref:10.1145/3411764.3445544
fulltext: https://storage.googleapis.com/gweb-research2023-media/pubtools/6065.pdf (Google Research publication page)
local: /home/tux/graphlab/papers/r10-users/2021-sampath-cli.pdf sha256:b23a360d4b9ba483c55d1b886c8ce3f587151d1bd5e5946981b692e54925c71d
read: full
read_parts: [Abstract, §1-8, Tables 1-5, Figs. 1-7 (captions), references]
retrieved: 2026-11-30
area: r10-users
cites: []
cited_by: []
---
**Problem and contract.** CLIs are often called the accessible alternative to IDEs
because they are text and keyboard. Are they accessible to developers who use
screen readers? First systematic study (§2.2). Authors are at Google; Study 2 used
Google's `gcloud` CLI.

**How it works.** Study 1: semi-structured interviews (about 90 min) with 6
developers who use screen readers and CLIs; 5 with a visual impairment, 1 sighted
who uses screen readers at work; screen readers JAWS, NVDA, VoiceOver, ChromeVox,
Orca; 2 use braille (Table 1, §3.1). Study 2: 6 legally blind developers, two
weeks, four `gcloud` tasks (install, create a VM, OCR an image with an ML service,
deploy a container), all on Windows with JAWS; one dropped out, so 5 report (§3.2,
Table 2). Diary entries with self-timed durations, three NASA-TLX-style 7-point
scales (success, effort, frustration), exit interview. Grounded-theory coding of
both studies, themes reported together (§3.3).

**Results, with their conditions.**
- Time: Task 2 took 129 (SD 111) minutes against 21 (13.4) anticipated, t(4) =
  2.34, p = 0.039; Task 4 132 (98.6) against 33 (24.9), t(4) = -2.68, p = 0.02;
  Task 3 107 (113.9) against 32 (26.1), p = 0.06 (§4.1). With n = 5 these p values
  match one-sided tests; the paper does not say which. Success ratings were mostly
  high while effort and frustration were high too (Tables 3-5, §4.1.1).
- Unstructured text (§5.2): no headings or semantics to jump by; scrolling the
  terminal buffer with a screen reader is unreliable; man pages are read linearly
  or replaced by web docs; tables are just aligned text, so users memorize the
  column order (the `top` example); long output is copied to Notepad. Users do not
  grep because they do not know the output's shape before they see it: "most CLI
  commands do not document their output contract" (§5.2.5).
- Status and progress (§5.3): silent success left users unsure; one created a
  resource twice. Progress bars and spinners are read as their characters ("little
  dots submit, little blah, blah ...").
- ASCII art and table decorations are "beyond annoying" (§5.4).
- Error messages (Study 2 only, §5.5): a regex in an error message was spoken as
  noise; one unclear error turned a 30-minute task into six hours.
- Seven recommendations (§6): (1) HTML version of all documentation; (2) a way to
  export long output to an accessible format; (3) document the output structure of
  each command; (4) a way to turn tables into another format (HTML, CSV; users
  asked for "flattened tables"); (5) every command gives status and progress;
  (6) indicators that screen readers read well (no ASCII art, no non-ASCII
  characters); (7) error messages understandable when read aloud.

**Limits.** 11 people, one CLI for Study 2, one OS and one screen reader in Study 2.
Self-timed task durations include unrelated delays (Task 1 dropped for that
reason). Recommendations are derived from themes, not tested. Blind users only: no
low-vision terminal users (large fonts, high contrast), no braille-only users
studied separately. Authors note themes that appeared in one study only may be
CLI-specific (§7).

**Takeaways for Everygraph** (against `docs/ux-contract.md` § 2.2-2.3).
- Already covered: R5 and R6 for progress (S-10: piped form under `TERM=dumb` and
  `--progress=plain`, no redrawn bars); R3 through the machine-readable form and
  `--json` (§ 3.6, § 4.6); part of R4 (tab-separated tables when piped); R1 if the
  docs site (m8-02) carries every command's reference in HTML.
- Gap 1, symbols: on a UTF-8 terminal the Unicode rendering stays under
  `TERM=dumb` and `--progress=plain` (the table in § 2.2: `TERM=dumb` removes
  colour only; ASCII is chosen by encoding). So `✓ ✗ · — → … ×` reach the screen
  reader. R6 asks for no non-ASCII characters in status. Proposal for the contract:
  `--progress=plain` and `TERM=dumb` also select the ASCII symbol set of § 2.3 for
  the whole stream (`ok`, `error:`, `warning:`, `|`, `->`). Cost: a few lines and
  a test per stream. Alternative: a separate `--ascii` switch, which a screen-reader
  user must discover.
- Gap 2, tables on a terminal: S-10 keeps tables aligned on a terminal. R4 asks for
  a way to get them in a flat form there too. `--json` and piping to a file exist;
  the docs should name them as the accessible route ("pipe to `cat`, or add
  `--json`"). A `--format tsv` on a terminal would be the direct answer.
- Gap 3, errors read aloud (R7): the error block's "why" and "Ways forward" lines
  must not contain regexes or raw byte ranges; the § 6.5 tone rules can say so.
- Cheapest falsifiable test: run three commands under Orca (or `espeak` on the
  captured stream) with `TERM=dumb --progress=plain` and count non-word tokens
  spoken. An agent can do the count from the captured bytes; a screen-reader user
  is needed for the claim.

**Safe claims and do-not-claim.** Safe: "the plain progress form follows Sampath et
al.'s recommendations 5-6." Do not claim the CLI is "screen-reader accessible": no
screen-reader user has used it, and the study is of 11 people on one CLI.

**Citation leads.** Heron 2015, "A case study into the accessibility of
text-parser based interaction", EICS 2015 (DOI not looked up); Albusays et al. ASSETS 2017 (blind developers' code navigation); Mealin
and Murphy-Hill VL/HCC 2012; Seirdy, "Best practices for inclusive CLIs" (2022,
practitioner); forward: CHI 2025 DIY workplace accessibility (10.1145/3706598.3713302).

**Decision proposed.** adopt: amend `docs/ux-contract.md` § 2.2 so that plain mode
is also ASCII, and name the flat-table routes in the docs (m8-01, m8-02).
