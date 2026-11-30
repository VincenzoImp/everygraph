---
id: mytkowicz-2009-wrongdata
title: Producing wrong data without doing anything obviously wrong!
authors: Todd Mytkowicz, Amer Diwan, Matthias Hauswirth, Peter F. Sweeney
year: 2009
venue: ASPLOS XIV, pp. 265-276
doi: 10.1145/1508244.1508275
record: crossref:10.1145/1508244.1508275 (s2:3886c40229b3de318de668e0c0f4202079eb6f55)
fulltext: local copy from the earlier review (sota-measurement.md row 7; source URL not recorded); ACM PDF https://dl.acm.org/doi/pdf/10.1145/1508244.1508275 not fetched
local: /home/tux/graphlab/papers/measurement/2009-mytkowicz-wrong-data.pdf sha256:a630a6a2dd7569d81afb0c3e471eaebc8e36f7b316fcfa471d86e68939bb0a3c
read: partial
read_parts: [abstract, §1 (Fig. 1 micro-kernel), §3 setup, §4.1 link order (Fig. 2), §6 survey (summary), §7.1 setup randomization (Fig. 6-7), §7.2 causal analysis; §4.2 environment size and §5 skimmed; plots garbled in the text extract]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: [kalibera-2013-rigorous, curtsinger-2013-stabilizer, duplyakin-2023-ordering, laaber-2019-microbenchmarking]
---
**Problem and contract.** Shows "measurement bias": a setup factor that looks irrelevant
changes the conclusion. Question used: speedup of gcc -O3 over -O2 (cycles(O2)/cycles(O3))
on SPEC CPU2006 C programs; Pentium 4, Core 2 and the m5 O3CPU simulator; gcc and icc.

**How it works.** Two factors: UNIX environment size (moves the stack start) and link
order of .o files (moves code). Two remedies: setup randomization (measure each system in
many random setups and compare the distributions) and causal analysis (intervene on the
suspected cause and check the effect disappears).

**Results, with their conditions.**
- § 1, Fig. 1(b): changing the size of an unused environment variable changed a
  micro-kernel's time "frequently by about 33% and once by almost 300%" (Core 2).
- § 4.1, Fig. 2(a): perlbench compiled 33 times (default, alphabetical, 31 random link
  orders), 5 runs each; O3 speedup ranged 0.92-1.10 on Core 2, i.e. O3 is a slowdown or a
  speedup depending on link order. The best link order differs between machines.
- § 7.1.1, Fig. 6: suite-average O3 speedup varied by 7% across 66 memory layouts.
- § 7.1.2, Fig. 7: 484 setups (22 link orders x 22 environment sizes), 3 runs each:
  perlbench O3 speedup 1.007 +- 0.003 (95%).
- § 6: of 133 papers (ASPLOS, PACT, PLDI, CGO), 88 had an evaluation section; none
  adequately considered measurement bias.

**Limits.** 2008 hardware and compilers; single-threaded C; training-size inputs (Kalibera-
Jones 2013 later found smaller layout effects at reference sizes). Effects are about
alignment of hot loops and stack variables; multi-second, memory-bound parallel kernels
may be less sensitive - unmeasured for us.

**Takeaways for Everygraph.**
1. Cheap randomization of the environment: the harness launches every repetition through
   `systemd-run --scope`; it can add a padding variable of random length (seeded, recorded
   per row) to the child's environment. Stack alignment then varies across repetitions and
   its effect becomes variance, not bias. Cost: ~10 lines; risk: none. Test: kernels-orkut
   n = 10 with and without padding, compare the CI widths and medians.
2. Link-order randomization needs several builds of each binary; reserve it for A/B claims
   under ~5% (D4-style "no cost") where the evidence would otherwise be one layout.
3. Our existing big effects (D3 u64 +71-87%, D14/D15) are far above the 0.92-1.10 range
   and need no setup randomization.

**Safe claims and do-not-claim.** Safe: "one perlbench conclusion flipped with link order
(0.92-1.10, Mytkowicz et al. 2009, Fig. 2a)". Do not say layout bias is 10% for any program
on current CPUs, or that it applies to our kernels without a test.

**Citation leads.** Curtsinger-Berger 2013 (Stabilizer); Kalibera-Jones 2013 (reference
sizes); DataMill (randomized environments, cited by Papadopoulos 2019); Ioannidis 2005.

**Decision proposed.** experiment: environment padding per repetition (cheap); defer
link-order builds until a sub-5% claim needs them.
