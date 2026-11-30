---
id: lecuyer-2017-parallelrng
title: Random numbers for parallel computers: Requirements and methods, with emphasis on GPUs
authors: Pierre L'Ecuyer, David Munger, Boris Oreshkin, Richard Simard
year: 2017
venue: Mathematics and Computers in Simulation 135, 3–17
doi: 10.1016/j.matcom.2016.05.005
record: openalex:W2416145065 (OA status hybrid, licence CC BY per OpenAlex and Semantic Scholar); HAL hal-01399537
fulltext: none obtained
local: none
read: inaccessible
read_parts: []
retrieved: 2026-11-30
area: r7-trust
cites: [salmon-2011-philox]
cited_by: []
---
**Access.** The article is open access (CC BY) at the publisher, but no copy could be
fetched without passing an anti-bot or a 403:
- https://www.sciencedirect.com/science/article/pii/S0378475416300829/pdf → HTTP 403
- https://www-labs.iro.umontreal.ca/~lecuyer/myftp/papers/parallel-rng-imacs.pdf →
  "Making sure you're not a bot!" (Anubis challenge page)
- https://www.iro.umontreal.ca/~lecuyer/myftp/papers/parallel-rng-imacs.pdf → same page
- HAL record hal-01399537 (via api.archives-ouvertes.fr) lists no main file.
- Semantic Scholar openAccessPdf points to the ScienceDirect PDF above.
A person with a browser can read it at https://doi.org/10.1016/j.matcom.2016.05.005.

**What the brief asked and what stays open.** The requirements this paper is known for
(from its title and abstract-level knowledge, not verified here): multiple streams and
substreams, reproducibility independent of the number of threads, statistical testing of
streams in interleaved and parallel layouts, and its treatment of counter-based
generators such as Philox. None of these is quoted here, because the text was not read.

**What can be said without it.** The parallel-testing layouts that matter for our key
schema (many keys × contiguous or strided counters) are described and run in Salmon et
al. §2.2 (salmon-2011-philox, read in full): Philox4×32 passes them at 7 rounds. That is
the evidence the decision on question (4) rests on today.

**Takeaways for Everygraph.** None until read. Reading it would test one point of our
schema: whether L'Ecuyer et al. warn against XOR-derived keys (our key = seed XOR
tag·0x9E3779B97F4A7C15) or against structured counters for Philox.

**Safe claims and do-not-claim.** Cite only as "a survey of parallel RNG requirements";
quote nothing from it.

**Citation leads.** L'Ecuyer et al. RngStreams (2002); clRNG library; TestU01 (L'Ecuyer
and Simard 2007); Manssen, Weigel, Hartmann 2012 (GPU RNG tests).

**Decision proposed.** defer: ask the user to download the PDF by hand (CC BY), then
read §2–4 against rng.rs.
