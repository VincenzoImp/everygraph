---
title: Feedback loop without telemetry
milestone: 0.2 · Queries and the live map
labels: type:infra, area:launch, P2, risk:low, size:S, later
---
**Goal.** Learn who uses Everygraph and what breaks, without the product ever phoning home.

**Context**
- The north-star metric is "people who reached their first map". A local-first tool must not send telemetry; adoption is read from public signals and direct contact.
- Structure alone can identify people: Narayanan and Shmatikov re-identified 30.8% of the mapped users of an anonymized Twitter graph (S&P'09). So a structure-only export is never called "anonymized" (`docs/research/README.md` H7).
- {{#m9-03-gql-subset}} starts with a demand check from this loop.

**Design**
- Production practice: Ruff, Polars and DuckDB use issue templates, discussions and public download counts; none needs telemetry for this.
- No telemetry in the engine or the viewer; the README says so.
- Issue templates: a bug with `everygraph doctor` output; a performance report with an `everygraph-bench` spec; a dataset that broke something.
- Discussions enabled; a chat channel for early adopters.
- Public signals tracked monthly in `docs/reports/adoption/`: downloads, stars, public `.egmap` files found, citations, questions asked.
- A "send us your worst graph" call through `everygraph export --topology-only`, which prints a one-line notice that the output is not anonymized; the call asks for the data owner's consent.

**Acceptance criteria**
- [ ] The templates are live and a test issue from each renders.
- [ ] The first monthly signals file exists.
- [ ] `export --topology-only` prints the notice (test in the CLI suite).

**Depends on** {{#m8-08-release}}
