---
title: The friction the F1 close's dogfood found is fixed or decided
milestone: F2 · Engine on every machine
labels: type:feature, area:cli, P1, risk:low, size:M
---
**Goal.** A user who follows the stories of `docs/api-sketch.md` on the command line or in Python does not trip on the frictions the dogfood of the F1 close met. Each is fixed, or decided with its reason in `design/DECISIONS.md`.

**Context.** The dogfood pass of the F1 close (lane G, `87465c446a1a:plan/f1-close-plan.md`; PR #811 fixed its defects) listed these frictions; they sat in one box of {{#f2-44-progress-and-stop-checks}} until 2026-12-08. Elsewhere now: no progress on long runs is {{#f2-44-progress-and-stop-checks}}'s goal; a loose budget named while opening is {{#f2-49-refusal-words}}'s; SNAP's `# Directed graph` comment is {{#f2-37-signed-ids-leftovers}}'s; the scratch and output estimates of an ingest are {{#f2-06-ingest-product}}'s; operations that read a weight column are {{#f2-07-expose-kernels}}'s.
- A visible change follows an approved preview under `design/preview/` (CLAUDE.md § 8).

**Acceptance criteria**
- [ ] `explain` takes `--top` and `--out` as `run` does, so the budget it names is the real command's (today it has neither, and its budget can be wrong for the command that follows)
- [ ] `--top N` ranks by the column the operation's result is about, not by the last column (today the smallest groups and the farthest nodes come first): the rule per operation in the contract, with a golden transcript
- [ ] The ingest plan's "needs peak" line says the build's peak, not the budget again
- [ ] A run whose RSS is far above its budget says that the rest are file-backed pages the system can drop (P-16's words, `docs/ux-contract.md`), so a user does not read it as a broken promise
- [ ] `info` lists a graph's weight and time columns
- [ ] The unread columns of a headerless file are reported in the ingest plan, as a header's unread columns are
- [ ] `run bfs NODE FILE`: the order of the arguments is decided against the other commands (`FILE` first elsewhere) by a preview, and the parser follows it
- [ ] Python: `progress="plain"`, `Table.write`, `explain` printing on stderr, the resume notice and docstrings that cite design sections: each fixed, or decided in `design/DECISIONS.md` with its reason
- [ ] The communities summary prints the modularity it reached
- [ ] `--dry-run --json` writes the JSON document only: no text on stderr

**Depends on** {{#f2-49-refusal-words}} (the same catalogue and renderer, `everygraph-host`)
