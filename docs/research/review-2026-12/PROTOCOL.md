# Review of 2026-12: protocol

The owner paused product work on 2026-11-27. On 2026-11-30 the owner asked for a full review
before work resumes. The review has seven steps:

1. an audit;
2. a deep, systematic review of the state of the art;
3. experiments that check the decisive claims;
4. a review of the architecture;
5. a rewrite of the plan;
6. the scope of 0.1 and of the releases after it;
7. a report to the owner.

Development starts again only after the owner approves the report.

This file says how the review is done, where its results go, and when an area counts as
covered. The areas and their seed lists are in [AREAS.md](AREAS.md). The owner's questions,
which every area answers where they apply, are in [QUESTIONS.md](QUESTIONS.md).

## Rules

- **Not a decision document.** A finding becomes a decision only through the plan
  (`plan/issues/`) or an ADR (CLAUDE.md § 5), after the owner's review.
- **No pretended reading.** Every source has a card with its read depth and the parts
  read. A claim that changes a decision is checked at its primary source (page, table or
  figure, or file and line) and named in the card.
- **Legal access only.** Use:
  - publishers' open pages and arXiv;
  - author and institutional pages;
  - OpenReview, Zenodo and Software Heritage;
  - OpenAlex, Crossref and Unpaywall to find open copies.

  Never use shadow libraries, and never bypass a paywall, a login or an anti-bot wall. A
  source that stays closed after a real search goes to the area's `missing.md`. The owner
  can supply it.
- **Storage.**
  - **PDFs and other full texts:** `/home/tux/graphlab/papers/<area>/`, outside the
    repository. Their SHA-256 goes in the card. Only files the licence allows go into the
    repository.
  - **Code of other projects:** clone into `/home/tux/graphlab/scratch/competitors/<name>/`.
    Record the commit read and the licence. Copy no code into Everygraph; reuse is a
    separate decision after a licence check.
- **Machine use.**
  - Reading and network work are free.
  - Builds of other projects, benchmarks and anything that loads the machine for more than
    a few minutes are coordinated: ask the coordinator first.
  - Every data-loading run goes under `systemd-run --user --scope -p MemoryMax=… -p
    MemorySwapMax=0`.
  - Scratch goes under `/home/tux/graphlab/scratch/`, never `/tmp`.
- **Language.** Simple Technical English, as everywhere in the repository.

## Where results go

```
docs/research/review-2026-12/
  PROTOCOL.md  AREAS.md  QUESTIONS.md
  <area>/
    search-log.md   every query: tool, date, terms, filters, hits, kept, why
    cards/<id>.md   one card per source (format below)
    synthesis.md    the area's answer: findings, takeaways table, open doubts
    missing.md      sources not obtained after a real search
  audit/            the audit of the repository (code, contracts, plan)
  REPORT.md         the consolidated report to the owner (written last)
```

**Card id.** The id is the first author's family name, the year and one word, in lower
case with hyphens: `yang-2024-seraph`. For software without a paper, use `<project>-<year of
the commit read>`.

**One branch per area** (`research/<area>`), and one pull request per checkpoint, touching
only `docs/research/review-2026-12/<area>/`. The coordinator merges the pull requests.

## Card format

```markdown
---
id: yang-2024-seraph
title: …
authors: …
year: 2024
venue: FAST 2024
doi: …            # or arxiv: …
fulltext: <url>   # the copy read
local: /home/tux/graphlab/papers/<area>/<file> sha256:<hash>
code: <url> @ <commit> (licence)
read: full | partial | abstract | code | secondary | inaccessible
read_parts: [§1–7, Tables 2–4, Fig. 5, Appendix A, src/engine.cc]
retrieved: 2026-12-01
area: r1-ooc
---
**Problem and contract.** What the work computes, and under which semantics, precision
and resource model.

**How it works.** The data structures, the algorithm, the scheduling and the I/O, enough to
reimplement the idea. Cite pseudocode, sections, or files and lines.

**Results, with their conditions.** The numbers that matter, each with its table or
figure, machine, dataset variant, threads, memory limit and cold or warm cache. State
what the comparison counted and what it left out.

**Limits.** The authors' own limits, and the ones we see.

**Takeaways for Everygraph.** For each takeaway:
- where it would go (code, ADR, issue);
- the conditions under which it helps;
- its cost and risk;
- the licence;
- the alternatives;
- the cheapest falsifiable test.

**Decision proposed.** adopt | experiment | defer | reject | monitor, and why.
```

Cards for marginal sources may be short (`read: abstract`, a one-line reason). A source
that influences a decision may not be abstract-only.

## When an area is covered

An area counts as covered when all four hold:

1. Every gap the earlier reviews named for the area is closed: read in full, or listed in
   `missing.md` with the search done and the decision it blocks. The earlier reviews are
   `docs/research/*.md`, `sota-review-2026-11.md` § 9 and `sota-coverage.md`.
2. Two search passes in a row find no new technique that matters for a decision. The
   passes differ in their query families, and they snowball backward and forward from the
   five most relevant works. The search log shows both passes.
3. Every takeaway that would change a decision cites its primary source, and a second
   reader checked it: the coordinator, or the coherence pass of CLAUDE.md § 6.
4. The area's `synthesis.md` answers the questions of QUESTIONS.md that apply to it, or
   says why it cannot.

The review as a whole is finished when every area is covered, the audit is done, the
decisive experiments have run (or are blocked, with the reason), and REPORT.md lists what
was studied in full, what was excluded, and what is missing. The state of the art stays a
living register: after the review, each milestone close adds one search pass per area.
