---
title: Command-line interface
milestone: M8 · CLI, docs and v0.1 launch
labels: type:feature, area:cli, P0, risk:low, size:M
---
**Why.** The analyst persona and every automation path start at the CLI. It has a small verb set and says what it will do before doing it.

**Scope**
- [x] Verbs: `everygraph ingest`, `everygraph info`, `everygraph run <algorithm>`, `everygraph query`, `everygraph map`, `everygraph open`, `everygraph export`, `everygraph verify`, `everygraph compact`, `everygraph doctor` — ingest, run, explain, info, export, verify, compact done; query moved to {{#f2-07-expose-kernels}}, map and open to {{#f4-04-map-entry-points}}, doctor to {{#m8-12-cli-rest}} (audit of 2026-12-07)
- [x] `everygraph compact FILE [--out NEW]` over `everygraph_format::container::compact` (ADR 0027; `docs/api-sketch.md` § 5.1): without `--out` the copy is written as `FILE.partial` and renamed over `FILE` once durable, while a `FileSink` on `FILE` is held from before the copy starts until `persist` has returned (so no commit by another writer goes to the old file), so a stop leaves `FILE` as it was; with `--out NEW`, `FILE` is not changed. `info` reports the bytes `compact` would reclaim (`Container::reclaimable_bytes`)
- [x] `info` lists the stored results with size, age and provenance: the results and their provenance records (`docs/spec/eg-container.md` § 6, "Results"; `Container::results`), and marks those of an earlier graph identity, an older algorithm version or a changed input (`ListedResult::changed`) as stale (moved from {{#m2-12-artifact-cache}})
- [x] `map` commits its `communities`, `hierarchy` and `layout` phases as stored results as each finishes, so a stopped `map` keeps them and a later run shows them as `kept` (`docs/ux-contract.md` § 5.1, C-2; moved from {{#m2-12-artifact-cache}}) — moved to {{#f4-04-map-entry-points}} (audit of 2026-12-07)
- [x] Single static binary per platform, no runtime dependencies; also installed by the Python wheel — moved to {{#m6-02-wheels}} (audit of 2026-12-07)
- [x] Shared options as `docs/api-sketch.md` § 5.2 lists them, each on the commands named there: `--threads`, `--memory`, `--temp-dir`, `--dry-run`, `--json`, `--out`, `--overwrite`; `--deterministic/--fast` and `--seed` on `run communities` and `map` only — done except `--temp-dir` beyond ingest, moved to {{#m8-12-cli-rest}} (audit of 2026-12-07)
- [x] The memory budget of every command is `Budget::new(limit).with_pages(everygraph_io::PAGES)`, so that its large buffers are mapped and given back when freed (`design/DECISIONS.md`, "Large buffers get pages of their own"); a test checks that the accountant the CLI makes returns `PAGES` from `pages()`
- [x] Preflight printed before long operations, and with `--dry-run`; no `--yes`, since nothing asks ({{#m0-12-ux-contract}} S-4)
- [x] Progress with ETA on TTYs; the plain piped log otherwise, and one document with `--json` (`docs/ux-contract.md` § 9); meaningful exit codes. Progress takes the piped form (nothing redrawn, no bars, one line per finished phase) also under `TERM=dumb` and with `--progress=plain`, so a screen reader is not fed redrawn bars (`docs/ux-contract.md` S-10, added 2026-11-25, `docs/research/README.md` H6) — piped form, TERM=dumb and exit codes done; ETA and redraw moved to {{#f2-44-progress-and-stop-checks}} (audit of 2026-12-07)
- [x] Error messages that say what to do next (smallest sufficient budget, how to convert gzip, …)
- [x] `everygraph doctor`: hardware probe, storage bandwidth probe, cgroup limits, recommended settings — moved to {{#m8-12-cli-rest}} (audit of 2026-12-07)
- [x] Shell completions; man page — moved to {{#m8-12-cli-rest}} (audit of 2026-12-07)
- [x] `--json` gives exactly one document on standard output in every outcome, a stop included (stop document, exit 130/143); exit statuses 0–6, 130, 143 as `docs/ux-contract.md` § 6.4; the tests § 8 assigns to this issue: interruption and `kill -9` of `everygraph map`, the C-4 work-between-checks test, the golden transcripts — moved to {{#m8-12-cli-rest}} and {{#f4-04-map-entry-points}} (audit of 2026-12-07)
- [x] Exit status 6 for `UnknownNode`; `--overwrite`; `ingest --self-loops`, `--duplicates`, `--ids auto|string`; `export --topology-only`, which prints a one-line notice that the output is not anonymized (`docs/research/README.md` H7); `run communities --use-direction`; `map --out FILE` requires `--reveal`; a result's summary goes to standard output, the input summary and progress to standard error; a dry run is wholly on standard output (`docs/ux-contract.md` § 2.1) — done except `--use-direction` (moved to {{#f3-01-leiden-registry}}) and `map --out --reveal` (moved to {{#f4-04-map-entry-points}}) (audit of 2026-12-07)

**Built by PR #231 (2026-11-26).** `run`, `info`, `export` and `compact`, beside `ingest` and `verify`, with `clap`, the result store and the three forms of a result. Every box above that PR #231 left unticked, and the first acceptance criterion below, are owned by {{#m8-12-cli-rest}}. This issue is closed with that hand-over.

**Acceptance**
- `everygraph ingest edges.csv && everygraph map && everygraph open` produces a browsable map of a 1 M-edge file in < 10 s on a laptop
- Every command supports `--json` output validated against a schema
- The result document is validated against `urn:everygraph:schema:result:1` (`docs/api-sketch.md` § 5.3) and the document of `ingest`, `map` and `export` against `urn:everygraph:schema:file:1` (`docs/ux-contract.md` § 4.7); errors of the operating system are reported as `IoError`, an existing output that is not ours as `OutputExists`, both with exit status 1; `info`, `doctor` and `verify` have schemas of their own, written by this issue

**Depends on** {{#m2-08-csr-build}}. The first slice starts on the built graph; the other M2–M5 features join it as they merge (CLAUDE.md § 6, thin end to end first)

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** Approved in `design/preview/cli.md` and typeset in `design/preview/style/terminal.html`: the command is `everygraph` with no short alias installed; verb-then-thing shape (`everygraph run pagerank FILE`, `everygraph query path FILE A B`); starts without asking; readable tables on a terminal and plain output when piped or with `--json`; restrained colour with automatic no-colour and ASCII fallbacks; the suggested next command in bold; English only for 0.1; `GB` means 10⁹ bytes.
