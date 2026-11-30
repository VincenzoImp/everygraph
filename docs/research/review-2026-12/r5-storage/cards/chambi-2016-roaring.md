---
id: chambi-2016-roaring
title: Better bitmap performance with Roaring bitmaps
authors: Samy Chambi, Daniel Lemire, Owen Kaser, Robert Godin
year: 2016
venue: Software: Practice and Experience 46(5)
doi: 10.1002/spe.2325
arxiv: 1402.6407
record: openalex:W2145195191; crossref:10.1002/spe.2325
fulltext: https://arxiv.org/abs/1402.6407 (v10, 15 Mar 2016)
local: /home/tux/graphlab/papers/r5-storage/2016-chambi-roaring.pdf sha256:9a30e699d91678a458fb399e9e91dde5b2b30cb2d5e86cf6d86ed89a95d83ee5
code: https://github.com/RoaringBitmap/RoaringBitmap (Java, Apache-2.0; not cloned)
read: full
read_parts: [§1–6, Alg. 1–4, Fig. 1–2, Tables I–II]
retrieved: 2026-11-30
area: r5-storage
cites: [lemire-2016-simdintersect]
cited_by: [lemire-2016-roaring, lemire-2018-croaring]
---
Note: `papers/storage/2016-lemire-roaring.pdf` is a different paper (arXiv 1603.06549, run
containers; card `lemire-2016-roaring`). This one was downloaded from arXiv for this review.

**Problem and contract.** A compressed set of 32-bit integers with fast union, intersection,
membership, insert and delete. Exact.

**How it works.** The universe is cut into chunks of 2^16 values keyed by the top 16 bits
(§2). A chunk with ≤ 4096 values is a sorted array of 16-bit values; a denser chunk is a 2^16-bit
bitmap (8 KiB). Keys are a sorted array; lookup is binary search on keys, then a bit test or a
binary search (§3). Bitmap∩bitmap first counts with `popcnt`, then writes a bitmap or an array
(Alg. 3). Array∩array uses merge if sizes differ < 64×, else galloping (§4).

**Results, with their conditions.** Java 7, AMD FX-8150 3.6 GHz, one thread, in memory.
- Synthetic (Fig. 2, 10^5 ints, density 2^-10…0.5): Roaring 4–5× faster than WAH/Concise for
  AND; Java `BitSet` best on dense data, "> 10× slower" on sparse data.
- Real data (Table II, 100 pairwise ops, 200 sampled bitmaps): BitSet/Roaring time for AND is
  0.42 (CensusIncome, density 0.17) and 0.64 (Weather, 0.064), but 730 (Census1881, 0.0012)
  and 28 (Wikileaks, 0.0013). BitSet uses 2.9–3.5× Roaring's memory when dense, 42–55× when
  sparse. Roaring 8–23 bits/item at density ~10^-3 (Table I).
- Census 2000 (30 values per bitmap over 37 M): Roaring used 4× Concise's memory.
Left out: sorted arrays and hash sets (omitted "for simplicity", §5.1); iteration cost;
memory-allocation cost of BitSet clones counted inside the timing; multi-threading.

**Limits.** The authors: assumes density ≳ 0.1 %; below that "a bitmap is unlikely to be the
proper data structure" (§2). Ours: database bitmaps over universes ≤ 4.3 M, not graph
frontiers over 4–65 M nodes.

**Takeaways for Everygraph.** See `lemire-2018-croaring` for the frontier analysis. This paper
fixes the crossover: a plain bitset is about 2× faster than Roaring at densities ≥ ~6 %, and
Roaring wins by 1–3 orders of magnitude at ~0.1 %, where a bitset also costs ~40× the memory.

**Safe claims and do-not-claim.** Citable, with conditions (Java 7, one thread,
AMD FX-8150): on real data a Java `BitSet` takes 0.42–0.64 of Roaring's AND time at
densities 0.064–0.17 but 28–730× Roaring's time at density about 0.001 (Table II). Do not
claim: results against sorted arrays or hash sets (left out, §5.1), multi-threaded results,
or anything about graph frontiers.

**Citation leads.** Successors carded (lemire-2016-roaring,
lemire-2018-croaring). Rust `roaring` crate (software; licence and wasm build unchecked).

**Decision proposed.** defer (folded into `lemire-2018-croaring`).
