---
id: lecuyer-2017-parallelrng
title: Random numbers for parallel computers: Requirements and methods, with emphasis on GPUs
authors: Pierre L'Ecuyer, David Munger, Boris Oreshkin, Richard Simard
year: 2017
venue: Mathematics and Computers in Simulation 135, 3–17
doi: 10.1016/j.matcom.2016.05.005
record: openalex:W2416145065 (OA status hybrid, licence CC BY per OpenAlex and Semantic Scholar); HAL hal-01399537
fulltext: owner download, 2026-11-30 (publisher version, CC BY)
local: /home/tux/graphlab/papers/r7-trust/2017-lecuyer-parallelrng.pdf sha256:b3511855ca454ce342c0bae289136c651a7fa4d718af92bc13e14d2fc072596e
code: none
read: full
read_parts: [§1–6 (references skimmed)]
retrieved: 2026-11-30
area: r7-trust
cites: [salmon-2011-philox]
cited_by: []
---
**Problem and contract.** A survey of what parallel simulation needs from random number
generators (many streams, reproducibility, small state) and of the methods and libraries
that provide it, with emphasis on GPUs.

**How it works / Results.**
- Requirements (§ 1): many virtual streams that behave as independent; exact
  reproducibility across machines, thread counts and runs; common random numbers, i.e.
  "the same random numbers are used for the same purpose across configurations".
- Ways to make streams (§ 4): one shared stream (rejected: not reproducible, a
  bottleneck); different parameters per stream (independence must be tested); leapfrog;
  equally spaced blocks of one long sequence (the usual way; test the dependence across
  streams with interleaved vectors in TestU01); random seeds (overlap probability ≈ s²ℓ/ρ);
  and, for counter-based generators, **a different key per stream**: "one can just take
  its ID number (or a bijective function of it) as the key", with the caveat that the
  independence of different keys rests on the cipher assumption and "is not formally
  proved" (§ 4).
- Where to assign streams (§ 4, § 6): **not to threads or processing elements** but to
  tasks and to each use of random numbers in the model; otherwise results depend on how
  work is assigned. A task may need several streams.
- Counter-based generators (§ 3): state = counter, all work in the output function;
  any position can be computed directly; Philox, Threefry and ARS are Crush-resistant
  "and this was a prime criterion in their design"; "there is no theoretical analysis of
  uniformity for their point sets". cuRAND and clRNG ship Philox-4×32-10.
- Dynamic trees of streams (§ 4): when streams must split during the run without a
  central monitor, seeding by hashing is accepted, with collision probability made small.

**Limits.** A survey: no new measurements; GPU-centred.

**Takeaways for Everygraph.**
1. **Confirms the key schema of `rng.rs`.** Our draws are keyed by purpose and entity
   (seed, purpose, entity, level, round, draw), never by thread or worker: exactly the
   assignment §§ 4 and 6 recommend for reproducibility across thread counts. The key is
   `seed XOR (tag · 0x9E37_79B9_7F4A_7C15)` (`crates/everygraph-core/src/rng.rs` l. 146),
   a bijective function of the tag for a fixed seed: the method the paper describes. The
   paper gives no warning against XOR-derived keys; it warns only that key independence
   is an assumption about the cipher.
2. **One residual risk, quantified by the paper's own formula:** two different (seed,
   tag) pairs can give the same 64-bit key. For s keys drawn at random the chance of any
   collision is about s²/2^64 (§ 4): ≈ 2^-24 for a million (seed, purpose) pairs. Not a
   reason to change anything; worth one sentence in `rng.rs`'s schema comment.
3. The paper's test recommendation (TestU01 on interleaved streams) is what Salmon et
   al. ran for Philox (salmon-2011-philox); no new test is needed for us.

**Safe claims and do-not-claim.** Safe: "L'Ecuyer et al. (2017) recommend assigning
streams to tasks and uses, not to threads, and describe per-stream keys of a
counter-based generator as a simple method whose independence is assumed, not proved".
Do not cite it for Philox's statistical quality: cite Salmon et al. 2011.

**Citation leads.** L'Ecuyer et al. RngStreams (2002); clRNG (L'Ecuyer et al.); TestU01
(L'Ecuyer and Simard 2007); Claessen and Pałka 2013 (splittable generators by hashing);
Passerat-Palmbach TaskLocalRandom.

**Decision proposed.** adopt as background — keep Philox and the key schema; add the
collision note to the `rng.rs` comment when that file is next touched.
