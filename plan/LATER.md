# Later

An idea that has no issue yet, and no open issue or hardening issue of its area takes it
(CLAUDE.md § 2). One line each: the idea, its area, its source (a pull request, an issue,
a review or a document). A correctness finding never goes here: it is a box or an issue
that a release waits for. A milestone's close reads this file when it writes the next
wave, and moves each line it takes into an issue.

| Idea | Area | Source |
|---|---|---|
- A wider x86 decoder (AVX2) for the adjacency codec: SSSE3 only today; `docs/research/sota-storage.md` challenge 10 calls it unexplored (from m2-03).
- A `Held` whose representation is degrees, events or a property panics in `represent::built` from the planner's keep-or-drop loop; sessions hold only raw lists, in-lists and projections today (from the review of PR #809).
