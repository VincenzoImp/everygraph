---
id: claessen-2000-quickcheck
title: "QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs"
authors: Koen Claessen, John Hughes
year: 2000
venue: ICFP 2000, 268-279
doi: 10.1145/351240.351266
record: crossref:10.1145/351240.351266 (s2:75d28729e96691eb85ae2b34e791473a24062ce5, marked CLOSED)
fulltext: http://web.archive.org/web/20070626203230/http://www.md.chalmers.se/~koen/Papers/quick.ps (authors' page, linked from https://www.cse.chalmers.se/~rjmh/QuickCheck/; converted with ps2pdf)
local: /home/tux/graphlab/papers/r7-trust/2000-claessen-quickcheck.pdf sha256:1644eee33af0e6b245d5f4715ba65fa0a9961c1b0d36932dd52db660aa7df81f
read: full
read_parts: [§1-7 (author preprint; layout differs from the ACM version, content assumed equal)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [loscher-2017-targeted, goldstein-2024-pbt, dutra-2023-formatfuzzer]
---
**Problem and contract.** Random testing of pure functions against properties written in the
host language. A property is a Boolean function of random inputs; 100 passing cases by
default. No coverage measure, no adequacy criterion (§6.1).

**How it works.** Type class `Arbitrary` gives a generator per type; combinators `oneof`,
`frequency`, `sized` (§3). Conditional properties `p ==> q` discard inputs that fail `p`,
up to 1,000 candidates (§2.3). `classify` and `collect` report the distribution of the inputs
actually tested (§2.4). The *size bound*: one global parameter every generator may read; it
grows from small to large over a run, so early tests are small and counterexamples tend to be
small (§3.2). No shrinking in this paper; Gill's `smaller :: a -> [a]` extension is reported as
a user contribution (§5.4). The Gen "monad" breaks the monad laws on seeds, holding only in
distribution (§6.4).

**Results, with their conditions.** Case studies, no quantitative evaluation (§5). Key
observations:
- Insertion into ordered lists with the precondition `ordered xs`: 49% of tested lists had
  length 0 and 32% length 1, because the precondition rejects long lists (§2.4).
- Unification: over 95% of tests that met the precondition had a variable as one term, so
  every property "passed" without real testing; a custom generator cut trivial cases to
  20-25% (§5.1.4, "A false sense of security").
- Errors found split "roughly evenly" between generators, specifications and programs (§6.6).
- In Lava, random *input sizes* found missing size cases that formal verification at fixed
  sizes had not covered (§5.2.5).

**Limits.** Authors: no coverage, the user must inspect distributions (§6.6). Mine: case
studies only; evidence is anecdotal; the ICFP text was read from the preprint.

**Takeaways for Everygraph.**
1. *Measure the distribution.* Our strategies (`crates/everygraph-oracle/src/strategies.rs`)
   draw a family (16 leaves, union recursion) and decorations; kept loops come at 15%
   (`arb_spec`), isolates and loops at 0-4. Nothing reports what was tested. Add a
   `classify`-style tally to the proptest harness (n, m, loops kept, components, max degree,
   weight kind, chunk-boundary hits) and fail CI if a class we rely on falls below a floor
   (e.g. < 5% kept loops, < 5% graphs crossing a chunk boundary). Where: oracle strategies
   and `tests/properties.rs`. Cost: ~60 lines. Test: print the tally once; I expect few
   graphs that cross the HubNearChunk boundary when n is drawn up to 60.
2. *Generators, not preconditions.* m3-16 relations with preconditions (R2 PageRank "no
   dangling nodes", R11 "c on the returned path") must use generators that satisfy them, not
   `prop_assume!`, or most cases become trivial (the 49%/95% effect).
3. *Size schedule.* proptest grows sizes too, but our `max_n` is fixed per call site; draw
   small first and large later in the nightly run (QuickCheck's schedule) rather than one cap.
4. *Bugs in specs count.* Expect a third of m3-16 failures to be wrong relations (e.g. PageRank
   R2 under dangling nodes). Budget review time for that; do not treat each failure as a
   kernel bug.

**Safe claims and do-not-claim.** Safe: "QuickCheck introduced type-driven generators, a
global size bound and distribution monitoring; its authors warn of a false sense of security
when preconditions skew inputs". Do not cite it for shrinking (later work) or for any
effectiveness number.

**Citation leads.** Hughes, "Experiences with QuickCheck" (2016); Claessen et al. 2010
("SmallCheck and Lazy SmallCheck", exhaustive small inputs); Hypothesis
(maciver-2020-hypothesis); Etna (Shi, Keles et al., JFP, arXiv 2603.27002) for measuring
generators.

**Decision proposed.** adopt the distribution tally and the generator-over-precondition rule.
