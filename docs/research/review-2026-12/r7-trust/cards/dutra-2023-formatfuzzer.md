---
id: dutra-2023-formatfuzzer
title: "FormatFuzzer: Effective Fuzzing of Binary File Formats"
authors: Rafael Dutra, Rahul Gopinath, Andreas Zeller
year: 2023
venue: ACM TOSEM 33(2), pp. 1-29
doi: 10.1145/3628157
record: crossref:10.1145/3628157 (arxiv:2109.11277)
fulltext: https://arxiv.org/abs/2109.11277 (local copy from the earlier review)
local: /home/tux/graphlab/papers/testing/2023-dutra-formatfuzzer.pdf sha256:ba0ec4ed20dc71896d23739f330c536ade8fe13b1c485ba26b19ce6e79164134
read: partial
read_parts: [abstract, §1, §5 (decision seeds), §6 (smart mutations), §7 RQ1-RQ8 takeaways and setup, Table 2-3 captions]
retrieved: 2026-11-30
area: r7-trust
cites: [claessen-2000-quickcheck]
cited_by: []
---
**Problem and contract.** Format-agnostic fuzzers (AFL, libFuzzer) waste most inputs on
invalid binary files. FormatFuzzer compiles a 010 Editor binary template into C++ that is a
parser, a generator and a mutator for the format.

**How it works.** Every generator decision (a length, a chunk type, an optional field) reads
bytes from a *decision seed* (§5). Given a decision seed, generation is deterministic; parsing
a file reconstructs a decision seed that regenerates it (not unique). Mutating the decision
seed - by AFL, or by "smart" operators (abstraction, replacement, insertion, deletion of whole
chunks; §6.2) - yields files that are still valid with high probability. "Evil" decisions
deliberately break constraints (checksums, sizes) to reach error handling.

**Results, with their conditions.** Xeon E5-4650L, 64 cores, 756 GB, Debian 10; 24 h per
fuzzer on one core, 10 runs per experiment (§7).
- Valid files: about 4.9x more than AFL (geometric mean; min 1.2x) (Takeaway 4).
- Smart mutations over decision seeds give higher validity than chunk-copy mutations as in
  AFLSmart (Table 3, Takeaway 5).
- Format-aware and agnostic fuzzing cover different lines; AFL+FormatFuzzer beats black-box
  generation (Takeaways 9-11).
- Bugs: in "initial fuzzing experiments", 16 distinct segfaults (by stack trace) and 8 aborts
  in ffmpeg, at least 8 distinct bugs fixed; others in timidity (RQ8).

**Limits.** Authors: templates must be extended for generation (Table 1 lines of code).
Mine: effectiveness is measured as validity and coverage; bugs come from exploratory runs,
counted by stack trace, with no comparison arm - Klees' ground-truth rule is not met
(klees-2018-fuzzing). No statistical test reported in the parts I read.

**Takeaways for Everygraph.**
1. *Decision seeds = our "odd byte" mode.* The adjacency target already encodes a small CSR
   from the input and then damages it; per the brief, targets now exist for container,
   columns, hierarchy, egmap and text. Make the pattern uniform: every structured target
   reads its *decisions* through one `arbitrary::Unstructured` (lengths, section kinds,
   counts), so libFuzzer's mutations act on decisions, and a separate tail damages bytes
   ("evil" decisions). Where: `crates/everygraph-format/fuzz/fuzz_targets/*`. Cost: small
   per target. Cheapest test: measure the fraction of inputs that pass `open` on the
   container target with and without the decision layer, over one 10-minute run each.
2. *Validity is the cheap metric.* Report the share of fuzz inputs that reach the decoder
   past the header check; if it is < 10%, the target mostly tests the header parser.
3. *Do not adopt the toolchain* (010 templates → C++); Rust's `arbitrary` gives the same idea.
4. Same idea for graphs: maciver-2020-hypothesis's byte-stream generator; one shared
   decision-driven graph generator could serve proptest, fuzzing and shrinking.

**Safe claims and do-not-claim.** Safe: "generating from decision seeds keeps mutated binary
inputs valid far more often than format-agnostic mutation". Do not cite its bug counts as a
comparison with other fuzzers.

**Citation leads.** AFLSmart (Pham et al., TSE 2019; verify); Nautilus/Superion grammar
fuzzers (cited in §7); libFuzzer structure-aware fuzzing docs; `arbitrary` crate docs.

**Decision proposed.** adopt (decision-seed layer in every structured fuzz target; validity
share reported nightly).
