# r5-storage: search log

Every query of the area, in order. Columns: date, tool, terms and filters, hits, kept, why.
Pass 1 is the gap-closing pass (the sources the earlier reviews could not read, by name).
Pass 2 is the citation graph (backward and forward, two hops, from 28 seeds). The readers
A–D were Opus subagents with the brief in this area's protocol; their queries are
labelled.

## Pass 1: known gaps, by name (2026-11-30)

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| A | OpenAlex, Unpaywall | doi:10.1145/3588684 (CompressGraph) | 1 | 0 | bronze OA on ACM; ACM returns 403 to scripts |
| A | Semantic Scholar API | same DOI | 1 | 0 | openAccessPdf closed |
| A | WebSearch | "CompressGraph … Rule-Based Compression pdf" | 10 | 1 | co-author's Tsinghua page has the PDF; read in full |
| A | WebSearch | rule-based graph compression 2025 Feng Zhang | 10 | 1 | lead: Feng et al., SIGMOD 2026 (updates); closed |
| A | OpenAlex | works citing CompressGraph (W4380433106) | 37 | 5 leads | Feng 2026, CompressGNN, Par-RCP, C²graph, ICDE 2025 compact representations; rest off topic |
| A | OpenAlex | works citing Laconic (W4401352035) | 13 | 0 | no new rule-based graph work |
| A | WebSearch | "Enabling Efficient Update on Rule-Based Compressed Graph" pdf OR github | 1 | 0 | ACM page only |
| B | WebSearch | Cologni Vigna "Fast, parallel, and scalable differential graph compression" | 10 | 4 | venue, abstract claims; no full text |
| B | arXiv API | au:Vigna AND ti:differential AND ti:compression; all:"differential graph compression" | 0 | 0 | no preprint |
| B | vigna.di.unimi.it/papers.php | listing | 1 | 0 | DOI only |
| B | Unpaywall, Semantic Scholar | 10.1007/978-3-032-27193-8_7 | 1 | 0 | IRIS unive preprint embargoed to 2027-06-30 |
| B | OpenAlex | same DOI | – | – | HTTP 429, no result |
| B | git | colobrodo/webgraph-rs, vigna/webgraph-rs fresh clones | 2 | 2 | Huffman code still not in webgraph-rs main; colobrodo still unlicensed |
| B | arXiv | 1402.6407 (Roaring, Chambi et al.) | 1 | 1 | the local "roaring" PDF was a different paper (1603.06549) |
| C | Unpaywall API | 6 DOIs (FrontOrder ICDE, poster, Corder, Rebo, Li–Kuo, Barik) | 6 | 1 | only Li–Kuo open (CC BY), still behind ACM's wall |
| C | OpenAlex, Semantic Scholar | the same DOIs | 7 | 0 | metadata, licence status |
| C | WebSearch | "FrontOrder frontier-guided ICDE 2025 pdf" | 9 | 0 | no PDF; ACM poster 403 |
| C | WebSearch | "GraphCSR … vldb.org pvldb" | 10 | 1 | open VLDB PDF p4255-gan |
| C | WebSearch | "When is Graph Reordering an Optimization pdf" | 10 | 1 | course-page copy (see missing.md about its status) |
| C | WebSearch | Barik IISWC 2020 OSTI | 10 | 0 | OSTI 1755111 has no full text |
| C | WebSearch | "Amortized Cost in Graph Reordering" | 10 | 0 | ACM 403; no author copy |
| C | WebSearch, GitHub API | Corder, Rebo code | 2 | 2 | Corder-TPDS-21, Rebo-IPDPS26 repositories (no licence files) |
| C | arXiv API | FrontOrder; amortized cost graph reordering; Barik | 0 | 0 | – |
| C | OpenAlex cites: (from 2023) | Balaji 55, Corder 22, Barik 24, Li–Kuo 0 | 101 | 1 | SoK on graph benchmarks (arXiv 2404.00766); leads in synthesis § 9 |
| D | crates.io API | rapidgzip-core, rapidgzip, zlib-rs, libdeflater, miniz_oxide, ruzstd, libdeflate-sys, gzp, gzippy | 9 | 5 | the pure-Rust options |
| D | git | COMBINE-lab/rapidgzip-rust, alekseizarubin/rapidgzip-rs, mxmlnkn/rapidgzip | 3 | 2 | licence, benchmarks, `unsafe`; rapidgzip-rs is a C++ wrapper |
| D | WebFetch | github.com/ebiggers/libdeflate | 1 | 1 | licence, whole-buffer API |
| D | WebSearch | zlib-rs decompression benchmark zlib-ng 2025 trifectatech blog | 9 | 2 | vendor benchmark posts |
| D | WebFetch | KillingSpark/zstd-rs README; zstd seekable format spec | 2 | 2 | ruzstd speed against libzstd; seekable format |
| D | curl | arXiv 1905.07224 (pugz) | 1 | 1 | read §I, §VI-C, §VII |
| D | WebSearch | fast graph loading edge list text to CSR parallel 2025 arXiv | 10 | 0 | GVEL, ParaGrapher, Sahu 2502.13862 only |
| D | WebSearch | Sahu 2024 faster than GVEL PIGO | 10 | 0 | no load rates in the abstract of 2502.13862 |
| D | WebSearch | graph ingestion billion edges per second loading 2025 VLDB/SIGMOD/HPDC | 9 | 0 | none about text → CSR |
| self | git | Ladybug-Memory/icebug (r6's clone), icebug-format, LadybugDB (r6's clone), apache/incubator-graphar | 4 | 4 | external CSR execution: what is zero-copy and what is decode |
| self | GitHub API | apache/arrow format/SparseTensor.fbs; apache/parquet-format Encodings.md | 2 | 2 | Arrow CSR options; DELTA_BINARY_PACKED rules |
| self | Crossref API | 10.1002/spe.2560, spe.2325, spe.2402, spe.2326 | 4 | 4 | checked the SPE DOIs reader B wrote from memory: all correct |

## Measurements made for this area (sizes only, load-independent)

| Script (in `/home/tux/graphlab/scratch/r5-storage-work/`) | What | Output |
|---|---|---|
| `parquet_count.py`, `zcount.sh` | Parquet DELTA_BINARY_PACKED and PLAIN `u64` + zstd per 1 MiB page, CSR target column; lj, web-google, roadnet-ca; `MemoryMax=4G` | synthesis § 4 |
| `residency.py` | raw bytes and entry share of lists above a degree threshold; lj, orkut, twitter-sym, Friendster; `MemoryMax=8G` | synthesis § 6 |

## Card upgrade, bibliographic records (reader E, 2026-11-30)

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| E | OpenAlex works/doi: | 19 DOIs of the paper cards (incl. FrontOrder poster, Cologni–Vigna) and 8 arXiv DOIs 10.48550/arXiv.*, 2026-11-30 | 27 | 27 | record ids, metadata check, referenced_works for cites/cited_by; GraphAr arXiv record resolves to PVLDB 10.14778/3712221.3712223 |
| E | Crossref works/<doi> | 22 DOIs (all card DOIs, GraphAr PVLDB, ParaGrapher BigData, SPIRE 2025 k²-tree) | 22 | 22 | title, authors, venue, volume, pages, print vs online year |
| E | Crossref query.bibliographic | titles + authors of the 7 arXiv-only cards (Besta, Carmona, ParaGrapher, PG-Fuse, PoTra, Mehrotra, Plaisance), rows=4 | 28 | 2 | published versions: ParaGrapher BigData 2025; Carmona–Manzini SPIRE 2025 (conference version); none for the others |
| E | arXiv API id_list | 14 arXiv ids of the cards | 14 | 14 | journal_ref and DOI fields: SP&E for the Roaring/SIMD papers, iSWAG 2015 for Masked VByte, none for Besta, PoTra, PG-Fuse, Mehrotra, ParaGrapher, GraphAr |
| E | Semantic Scholar paper/arXiv: | 7 arXiv ids, retried with waits | 7 | 1 | only 2404.00766 answered (arXiv only); the rest 429 rate-limited |
| E | OpenAlex works?search= | 6 titles for published versions | 0 | 0 | daily budget exhausted (no API key); covered by Crossref and arXiv instead |
| E | Crossref query.bibliographic | 11 citation leads (Corder poster, Syze, TADOC, k²-tree Inf. Syst., Claude–Navarro, Boldi–Vigna codes, sparse transposition, GPOP, RADAR, FuseIM, Granskog–Strigér), rows=2-3 | 30 | 9 | DOIs for the leads in E.queue.md; GPOP, RADAR and Granskog–Strigér not matched |
| E | local reference lists | grep of the reference sections of 20 local texts under /home/tux/graphlab/papers/*/txt/ for the titles of the other cards | 20 | 20 | cites/cited_by; local text overrides OpenAlex (removed PoTra → WebGraph I; added Carmona → k²-trees) |

## Second wave, bundle F: codecs (2026-11-30)

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| F | arXiv API id_list | 1709.08990, 2009.01353, 2010.15879, 1805.05208, 2605.21510, 2610.37176, 1908.10598, 1401.6399; 2026-11-30 | 8 | 8 | titles, authors, journal_ref, DOIs; Dubuisson is at v3 (23 Nov 2026), no DOI |
| F | Crossref query.bibliographic | titles of Ligra+, Zuckerli, PEF, SIMD-BP128, WebGraph-rs, Log(Graph), Apostolico–Drovandi; rows=2 | 14 | 7 | DOIs and venues; FastLanes and Clustered EF found as side hits |
| F | Crossref works/<doi> | 10.1016/j.ipl.2017.09.011, 10.1145/3415148, 10.1145/3799682.3840116, 10.1145/3210377.3210414 | 4 | 4 | metadata check (Benocci CIKM pages 8153–8161) |
| F | OpenAlex works/doi | 10.1016/j.ipl.2017.09.011 | 1 | 1 | record W2758508602, 69 citers |
| F | Semantic Scholar citations | DOI:10.1016/j.ipl.2017.09.011 (Stream VByte), limit 100, year ≥ 2022 | 55 | 25 | chase 2022–2026; kept codec-relevant ones, rejected other domains |
| F | Semantic Scholar citations | DOI:10.1109/DCC.2015.8 (Ligra+), limit 200, year ≥ 2022 | 147 | 44 | chase; most citers are dynamic stores or GPU systems |
| F | Semantic Scholar citations | DOI:10.1109/ACCESS.2020.3040673 (Zuckerli), all | 12 | 10 | chase; no fast-decoding graph codec among citers |
| F | GitHub API (gh) | powturbo/TurboPFor-Integer-Compression issue 96 | 1 | 1 | TurboBitByte vs Stream VByte benchmark conditions |
| F | MDPI open access | Algorithms 2(3):1031 PDF | 1 | 1 | full text of Apostolico–Drovandi |
| F | arXiv PDF | 2501.10479 (Severo et al.) | 1 | 0 | skimmed for the chase; not carded |
| F | local reference lists | grep of local texts (Zuckerli, PEF, Pibiri, Log(Graph), CompressGraph, LACONIC, Besta survey, Carmona) for the card titles | 8 | 8 | cites/cited_by fields |

## Second wave, bundle G: orderings (2026-11-30)

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| G | Semantic Scholar citations | arXiv:1602.08820 (BP), limit 1000, filtered year ≥ 2023 locally; 2026-11-30 | 131 total, 47 in 2023–2026 | 9 queued | one-hop forward chase; most citers are inverted-index retrieval |
| G | Semantic Scholar citations | DOI:10.1109/IPDPS.2016.110 (Rabbit Order), limit 1000, year ≥ 2023 locally | 138 total, ~70 in 2023–2026 | 8 queued | one-hop forward chase; most citers are GNN/SpMM on GPU |
| G | Semantic Scholar citations | DOI:10.1145/2882903.2915220 (Gorder), limit 1000, year ≥ 2023 locally | 198 total, ~90 in 2023–2026 | 12 queued | one-hop forward chase; storage, out-of-core and triangle-order works kept |
| G | Semantic Scholar search | "graph reordering does not help slowdown overhead evaluation" and two more | 0 | 0 | HTTP 429 (shared rate limit); not retried |
| G | arXiv API | all:reordering AND all:graph AND all:locality, max 40 | 40 | 3 | negative/overhead query; kept 2111.12281, 2306.10410, 2012.10026 |
| G | arXiv API | all:reordering AND all:graph AND (negative OR overhead OR amortized OR preprocessing), newest first, max 40 | 31 | 2 | failures/negative results query; only the GNN study (rejected) and the pre-processing survey |
| G | Crossref query.bibliographic | "graph reordering evaluation when does not help", from 2018, rows 20 | 20 | 1 | negative-results query; only Balaji–Lucia IISWC 2018 (already carded) |
| G | Crossref query.bibliographic | titles of Rabbit Order, LLP, SlashBurn, Gorder, DBG, locality analysis, [Re] Gorder; rows 3 | 21 | 6 | DOIs and venues for cards (also found the ISPASS 2021 short paper "How Do Graph Relabeling Algorithms Improve Memory Locality?") |
| G | Crossref works/<doi> | 10.1109/ICDE60146.2024.00193, 10.1109/TKDE.2025.3623928; query "Making Caches Work for Graph Analytics" | 3 | 3 | GoGraph ICDE and TKDE records; Cagra BigData 2017 DOI |
| G | arXiv API id_list | 2306.10410, 1608.01362, 2407.14544 | 3 | 3 | records for BOBA, Cagra (journal_ref IEEE BigData 2017), GoGraph |
| G | arXiv API and Crossref | "GraphBrew" | 0 / 3 | 0 | no paper for GraphBrew; carded as software |
| G | git ls-remote / shallow clone | araij/rabbit_order, datourat/Gorder, faldupriyank/dbg | 3 | 3 | commits and licences (Rabbit: NTT evaluation licence; Gorder: MIT) |
| G | Crossref works/{doi} | 10.1145/2939672.2939862; 10.1007/978-3-030-15712-8_22; 10.1145/3404835.3462991 (2026-11-30) | 3 | 3 | bibliographic records for cards |
| G | Crossref query.bibliographic | "Tradeoff Options for Bipartite Graph Partitioning Mackenzie", rows=3 (2026-11-30) | 3 | 1 | TKDE DOI 10.1109/tkde.2022.3208902 (no volume in record) |
| G | arXiv API id_list | 1602.08820 (2026-11-30) | 1 | 1 | preprint record of BP; the copy read |
| G | git ls-remote + raw.githubusercontent | jmmackenzie/enhanced-graph-bisection, mpetri/faster-graph-bisection, pisa-engine/ecir19-bisection, pisa-engine/pisa HEAD and LICENSE (2026-11-30) | 4 | 4 | commits and licences (MIT for the two Rust repos; none found for ecir19-bisection); GitHub REST API rate-limited |
| G | backward references | reference lists of the four BP papers (read in full) | ~90 | 8 | queued as pending in G1.queue.md; IR-only query-processing refs rejected silently as outside scope |
| G | Crossref works/{doi} | 10.1145/2882903.2915220; 10.1109/IISWC47752.2019.9041948; 10.1109/IISWC53511.2021.00020 (2026-11-30) | 3 | 3 | bibliographic records |
| G | DataCite dois/{doi} | 10.5281/zenodo.4836230 (2026-11-30) | 1 | 1 | ReScience record (not in Crossref) |
| G | arXiv API id_list | 2001.08448; 2111.12281 (2026-11-30) | 2 | 1 | DBG preprint confirmed; 2111.12281 is Satav et al., not the locality paper |
| G | arXiv API search | ti:"Locality Analysis of Graph Reordering"; au:Esfahani AND ti:reordering; au:Vandierendonck AND ti:locality (2026-11-30) | 0 | 0 | no arXiv copy of the IISWC 2021 paper found |
| G | raw.githubusercontent | faldupriyank/dbg @ 3737683 LICENSE, README.md, ligra/dbg.h (2026-11-30) | 3 | 3 | Apache-2.0; determinism of generateDBGMapping |
| G | local clone | competitors/Gorder @ 7ccdfe9 main.cpp, Graph.cpp, UnitHeap.cpp | 1 | 1 | tie-breaking, RNG, RCM pre-pass |
| G | backward references | reference lists of the four papers | ~160 | 3 | queued pending; hardware-cache and distributed-partitioning refs left out |

## Second wave, bundle I: containers and graph stores (2026-11-30)

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| reader | tool | terms, filters | hits | kept | why |
| I | crossref works/<doi> | 10.14778/3626292.3626298, 10.1145/3749163, 10.14778/3749646.3749672 | 3 | 3 | bibliographic records of assigned papers |
| I | arXiv API id_list | 2504.15247 | 0 (HTTP 429, 4 attempts spaced over ~10 min) | 0 | Lance record; pending |
| I | Semantic Scholar paper | arXiv:2504.15247 fields=title,year,venue,externalIds,authors | 0 (HTTP 429, 3 attempts) | 0 | Lance record; pending |
| I | Semantic Scholar citations | arXiv:2504.15247/citations limit=100 | 16 | 0 | forward chase of Lance; all application users, none decision-relevant |
| I | Lance reference list (PDF) | refs [1]-[33] read in full | 33 | 0 | backward chase; queued 13, none carded (already carded or off topic) |
| I | Semantic Scholar search | "silent data corruption file format", year 2015-2026 | 0 (HTTP 429) | 0 | failure query; pending |
| I | arXiv API search | abs:"silent data corruption" AND (storage OR file OR checksum) | 0 (HTTP 429) | 0 | failure query; pending |
| I | crossref works?query.bibliographic | "parquet file format bugs corruption", from 2018 | 20 | 0 | failure query; no format-bug study found |
| I | crossref works?query.bibliographic | "silent data corruption storage checksum", from 2015 | 20 | 0 | mostly CPU/HPC SDC; queued 2 |
| I | crossref works?query.bibliographic | "analysis of data corruption in the storage stack checksum" | 15 | 1 | Bairavasundaram TOS 2008; open FAST '08 copy from usenix.org; carded |
| I | crossref works?query.bibliographic | "silent data corruptions at scale fleet CPU", from 2020 | 10 | 0 | queued SOSP 2023 and CACM 2026 as pending |
| I | crossref works/<doi> | 10.1145/1416944.1416947 | 1 | 1 | record for bairavasundaram-2008-corruption |
| I | Crossref | works/10.1145/3589263, works/10.14778/3598581.3598587, works/10.14778/3749646.3749718 (records) | 3 | 3 | bibliographic records |
| I | Semantic Scholar citations | DOI:10.1145/3589263 (BtrBlocks), fields title,year,venue,externalIds, limit 200; 2026-11-30 | 92 | 1 carded, 11 queued pending | one-hop forward chase from BtrBlocks; most citers are float/time-series or GPU |
| I | git clone --depth 1 | github.com/vortex-data/vortex, github.com/facebookincubator/nimble | 2 | 2 | code cards |
| I | git ls-remote + raw LICENSE | maxi-k/btrblocks, cwida/FastLanes, spiraldb/fastlanes | 3 | 3 | commit and licence for code fields (GitHub API rate-limited) |
| I | Crossref works | DOIs of BYO, Terrace, PaC-trees, Aspen, CPMA (records) | 5 | 5 | bibliographic records for cards |
| I | Crossref works | BYO reference list, filter year >= 2022 | 10 | 1 | one-hop references; CPMA carded |
| I | Semantic Scholar | DOI:10.14778/3665844.3665859/citations, limit 100 | 12 | 0 carded (2 closed) | one-hop citers |
| I | Semantic Scholar | DOI:10.1145/3786646 and DOI:10.1109/HPEC62836.2024.10938461, openAccessPdf | 2 | 0 | both closed |
| I | ACM DL | pdf 10.1145/3786646 | 0 | 0 | 403 anti-bot page; stopped |
| I | arXiv abs page | 2305.05055 | 1 | 1 | CPMA open copy downloaded |
| I | arXiv API | id_list 1904.08380,2204.06077; title searches "Rule-Based Compressed Graph", "Batch-Parallel Compressed Sparse Row" | 0 | 0 | HTTP 429; not retried in a loop |
| I | Semantic Scholar search | "Kuzu Graph Database Management System" (4 tries over ~1 min) | 0 | 0 | HTTP 429 each time |
| I | Crossref query.bibliographic | "Kùzu Graph Database Management System Feng Jin Salihoglu" | 5 | 0 | CIDR paper has no DOI; found Kùzu storage leads |
| I | Crossref query.bibliographic | "Low-latency graph streaming using compressed purely-functional trees" | 3 | 1 | Aspen DOI |
| I | Crossref works/DOI | 10.14778/3514061.3514065 | 1 | 1 | record for fuchs-2022-sortledton |
| I | Crossref works/DOI | 10.1145/3698818 | 1 | 1 | record for yu-2024-lsmgraph |
| I | Crossref works?query.bibliographic | "Revisiting the Design of In-Memory Dynamic Graph Storage", rows=3 | 3 | 1 | found DOI 10.1145/3709720 for su-2025 |
| I | Crossref works/DOI | 10.1145/3709720 | 1 | 1 | record for su-2025-revisiting |
| I | arXiv API | id_list=2212.11935,2502.10959,2411.06392 | 0 (HTTP 429) | 0 | rate-limited; not retried in a loop |
| I | Semantic Scholar paper | arXiv:2212.11935 | 1 | 1 | found journal DOI 10.1007/s10766-024-00768-x |
| I | Crossref works/DOI | 10.1007/s10766-024-00768-x | 1 | 1 | record for ahmed-2022-graphtango |
| I | Semantic Scholar search | "BLAKE3 one function fast everywhere", limit=3 | 0 (HTTP 429, twice) | 0 | no record; bib from PDF title page; pending |
| I | git clone --depth 1 | BLAKE3-team/BLAKE3-specs, oconnor663/bao, BLAKE3-team/BLAKE3 | 3 | 3 | spec PDF, Bao spec, crate features and hazmat |
| I | DataCite API | dois/10.48550/arxiv.2504.15247 (Lance record; arXiv API 429) | 1 | 1 | record for pace-2025-lance |

## Second wave, bundle H: ingest, ids, parsing (2026-11-30)

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| letter | tool | terms, filters | hits | kept | why |
| H | tool | terms, filters | hits | kept | why |
| H1 | Crossref works/DOI | 10.14778/3836663.3836710 | 1 | 1 | record for csveee |
| H1 | Crossref works/DOI | 10.1007/s00778-019-00578-5 | 1 | 1 | record for simdjson |
| H1 | Crossref works/DOI | 10.14778/3377369.3377372 | 1 | 1 | record for ParPaRaw |
| H1 | Crossref works/DOI | 10.1145/3299869.3319898 | 1 | 1 | record for Ge et al. |
| H1 | Crossref works?query.bibliographic | "Instant Loading for Main Memory Databases Muhlbauer", rows=3 | 3 | 1 | DOI 10.14778/2556549.2556555 found |
| H1 | arXiv API | id_list=1902.08318,1905.13415 | 0 (HTTP 429) | 0 | rate-limited; Crossref records used |
| H1 | crates.io API | csveee | 1 (0.2.1, MIT OR Apache-2.0) | 1 | pure-Rust status of csveee |
| H1 | crates.io API | simd-json, simdutf8, csv-core | 3 | 1 | Rust port status for simdjson |
| H1 | GitHub API | repos/ackxolotl/csveee-evaluation; users/ackxolotl/repos | 0 (rate limit 403) | 0 | licence checked from clone instead |
| H1 | git clone --depth 1 | github.com/ackxolotl/csveee-evaluation, ackxolotl/csveee, simd-lite/simd-json | 3 | 3 | code status: nightly/stable, reparse, wasm, unsafe |
| H | tool | terms, filters | hits | kept | why |
| H | Crossref works | 10.1109/IPDPSW52791.2021.00050 | 1 | 1 | PIGO record |
| H | Crossref works | 10.1145/2723372.2735369 | 1 | 1 | Ringo record |
| H | arXiv API | id_list=2311.14650 (3 tries, http/https) | 0 (301, 429) | 0 | rate-limited; id/version taken from the PDF |
| H | Semantic Scholar | arXiv:2311.14650 | 0 (429) | 0 | rate-limited |
| H | Crossref works | query.bibliographic="GVEL Fast Graph Loading Edgelist Compressed Sparse Row", rows=5 | 5 | 1 | published GVEL chapter, 10.1007/978-3-031-90200-0_22 |
| H | crates.io | q=pigo | 3 | 0 | no PIGO crate |
| H | crates.io | q=gvel | 1 | 0 | no GVEL crate |
| H | GitHub (git clone --depth 1) | GT-TDAlab/PIGO, puzzlef/graph-csr-openmp, snap-stanford/snap | 3 | 3 | code checks |
| H | tool | terms, filters | hits | kept | why |
| H3 | Crossref works | query.bibliographic="Engineering In-place (Shared-memory) Sorting Algorithms Axtmann", rows=3 | 3 | 1 | record for axtmann-2022-ips4o |
| H3 | Crossref works | "Parallel Integer Sort: Theory and Practice Dong Dhulipala Gu Sun", rows=3 | 3 | 1 | PPoPP record; HOPC abstract version rejected |
| H3 | Crossref works | "High-Performance and Flexible Parallel Algorithms for Semisort and Related Problems", rows=3 | 3 | 1 | SPAA 2023 record |
| H3 | Crossref works | "A Top-Down Parallel Semisort Gu Shun Sun Blelloch", rows=3 | 3 | 1 | SPAA 2015 record |
| H3 | Crossref works/{doi} | 4 DOIs above | 4 | 4 | volume/pages, citation counts |
| H3 | crates.io API crates/{name} | ips4o, ips4o-rs, ips2ra, rdst, voracious_radix_sort, rayon, radsort, dmsort, semisort, crumsort, glidesort | 8 exist | 3 | ips4o is an empty 0.0.0 reservation; rdst, voracious, rayon carded |
| H3 | crates.io API search | ips4o; ips2ra; samplesort; "parallel radix sort"; "in-place radix"; dovetail; semisort; "integer sort" | 2/0/1/78/58/7/0/2092 | 0 new | no Rust port of IPS4o, IPS2Ra, DTSort or semisort |
| H3 | GitHub (git clone --depth 1) | Nessex/rdst, lakwet/voracious_sort | 2 | 2 | licence, unsafe count, memory notes |
| H3 | GitHub API (gh) | ips4o/ips4o, ips4o/ips2ra, ucrparlay/DovetailSort, ucrparlay/Parallel-Semisort | 4 | 4 | licences: BSD-2, BSD-2, MIT, MIT |
| H | tool | terms, filters | hits | kept | why |
| H4 | Crossref works/DOI | 10.4230/LIPIcs.SEA.2025.19, .21 | 0 (404) | 0 | LIPIcs DOIs are not in Crossref |
| H4 | Crossref works/DOI | 10.1137/1.9781611978957.1 | 1 | 1 | PHast ALENEX 2026 record |
| H4 | Crossref query.bibliographic | "PtrHash Minimal Perfect Hashing at RAM Throughput", rows=3 | 3 | 0 | unrelated old MPHF papers |
| H4 | DataCite dois/DOI | 10.4230/LIPIcs.SEA.2025.19, .21 | 2 | 1 | .21 is PtrHash; .19 is GreedyML (PDF prints wrong DOI) |
| H4 | Semantic Scholar paper | arXiv:2502.15539 | 1 | 1 | PtrHash record, DOI .21 confirmed |
| H4 | Semantic Scholar paper | arXiv:2504.17918, arXiv:2610.17833 (retries with 5–8 s waits) | 0 (429) | 0 | rate-limited |
| H4 | arXiv API | id_list=2502.15539,2504.17918,2610.17833 (4 attempts) | 0 (429) | 0 | rate-limited; PHastR record unconfirmed |
| H4 | crates.io API | crates/ph | 1 | 1 | ph 0.11.0, MIT OR Apache-2.0, repo beling/bsuccinct-rs |
| H4 | git clone --depth 1 | github.com/beling/bsuccinct-rs | 1 | 1 | @ eea2cc9 (2026-11-26), code read for determinism |
| H | arXiv API | id_list=2610.17833,2311.14650 (record check) | 2 | 2 | confirmed PHastR and GVEL records after sub-reader 429s |
| H | tool | terms, filters | hits | kept | why |
| H5 | Crossref works | 10.1109/TKDE.2023.3303341 | 1 | 1 | record for pibiri-2024-pthashem (TKDE 36(3), 2024) |
| H5 | Crossref works | query.bibliographic="Modern Minimal Perfect Hashing A Survey", rows=3 | 3 | 1 | found journal version 10.1145/3797036 |
| H5 | Crossref works | 10.1145/3797036 | 1 | 1 | record for lehmann-2026-mphfsurvey (ACM CSUR 58(10), 2026) |
| H5 | arXiv API | id_list=2506.06536,2106.02350 | 0 (HTTP 429) | 0 | rate-limited; versions read taken from the PDF headers (v3, v2) |
| H5 | crates.io API | ptr_hash, ph, sux, boomphf, pthash, phast, fmph | 5 found | 5 | pure-Rust availability; pthash is a GPL C++ binding |
| H5 | git ls-remote | jermp/pthash, ByteHamster/MPHF-Experiments HEAD | 2 | 2 | commit ids for code: fields |

The one-hop chases from csveee, PIGO and PtrHash (sub-reader H6) finished after the bundle report; their rows follow. Four Semantic Scholar queries failed on HTTP 429 and stay pending. H6 found no published deterministic, budgeted text-to-CSR build.

| Who | Tool | Terms, filters | Hits | Kept | Why |
|---|---|---|---|---|---|
| H | tool | terms, filters | hits | kept | why |
| H6 | Crossref works search | query.bibliographic="One Pass to Parse Them All Ellmann Neumann", rows=5 | 5 | 1 | csveee DOI found: 10.14778/3836663.3836710 (PVLDB, issued 2026-07) |
| H6 | Crossref works/{doi} | 10.1109/IPDPSW52791.2021.00050 (PIGO) | 1 | 1 | DOI verified; 13 references listed; is used as backward chase since S2 elides references |
| H6 | Crossref works/{doi} | 10.14778/3836663.3836710 (csveee) | 1 | 1 | 20 references (matches local txt list of 20); is-referenced-by-count 0 |
| H6 | Crossref works/{doi} x17 | resolve DOI-only references of csveee and PIGO | 17 | 3 | titles resolved; kept Multi-Hypothesis CSV, Wrangling messy CSV (+ Mitlöhner, no DOI), rest known/background |
| H6 | S2 /paper/DOI:10.14778/3836663.3836710/citations | fields title,year,venue,externalIds, limit 500 | 0 | 0 | no citers indexed (paper from 2026) |
| H6 | S2 /paper/DOI:10.14778/3836663.3836710/references | same | 0 | 0 | publisher elided references; used Crossref + local txt |
| H6 | S2 /paper/DOI:10.1109/IPDPSW52791.2021.00050/citations | same | 6 | 0 | ParaGrapher x2 already carded; hyperedge queries, PGAbB, MG-GCN x2 use PIGO only as loader |
| H6 | S2 /paper/DOI:10.1109/IPDPSW52791.2021.00050/references | same | 0 | 0 | publisher elided; used Crossref (13 refs) and local txt |
| H6 | S2 /paper/arXiv:2502.15539/citations | same | 16 | 7 | 6 already in review; kept SSHash v2, eps-cost sharding, k-perfect MPHF, JSON structural index, OnPair; rejected crypto/genomics/column |
| H6 | S2 /paper/arXiv:2502.15539/references | same | 41 | 3 | kept FMPH (Rust ph), SSHash, eps-cost sharding; ~12 already in review; rest classic theory/background |
| H6 | S2 search | "k-mer counting external memory parallel disk", year 2017-2026, limit 20 | 20 (total 47) | 2 | Tuna "To sort or to hash?" (high), BIKE deterministic; rest distributed/GPU/FPGA/genomics |
| H6 | S2 search | "de Bruijn graph construction compacted parallel", 2017-2026 | 20 (total 242) | 4 | Cuttlefish 3 (high), GGCAT (Rust), Cuttlefish 2, Bifrost; rest assembly-specific |
| H6 | S2 search | "compacted colored de Bruijn graph construction Rust", 2017-2026 | - | - | FAILED: HTTP 429 on all retries, two runs |
| H6 | S2 search | "minimal perfect hash k-mer dictionary", 2017-2026 | 20 (total 43) | 3 | LPHash, RSHash, SSHash v2; PtrHash/k-perfect already known; rest k-mer specific or crypto |
| H6 | S2 search | "k-mer counting memory budget partitioning minimizers", 2017-2026 | - | - | FAILED: HTTP 429, two runs |
| H6 | S2 search | "parallel external memory duplicate elimination hashing", 2017-2026 | - | - | FAILED: HTTP 429, two runs |
| H6 | S2 search (negative) | "graph loading bottleneck ingest time analytics", 2017-2026 | 20 (total 1006) | 0 | negative control: no hit studies graph load cost; results are generic real-time analytics, PMEM graph, GNN data loading. Supports that "ingest dominates" is rarely measured as a topic |
| H6 | S2 search | "edge list to CSR construction parallel", 2017-2026 | - | - | FAILED: HTTP 429, two runs |
| H6 | arXiv API | abs:"k-mer counting" AND abs:memory | - | - | FAILED: 429 on first run; replaced by next row |
| H6 | arXiv API | abs:"k-mer counting", max 30, relevance | 30 (18 from 2017+) | 2 | AutoCSF, 1807.01566 (low); rest approximate/distributed/genomics |
| H6 | arXiv API | abs:"de Bruijn graph" AND abs:construction AND abs:compacted | - | - | FAILED: 429 on first run; replaced by next row |
| H6 | arXiv API | abs:"de Bruijn graph" AND abs:compacted, max 30 | 30 (8 from 2017+) | 0 | string-index theory and genomics only |
| H6 | arXiv API | abs:"k-mer" AND abs:"minimal perfect hash" | 1 | 1 | LPHash (same as S2 hit) |
| H6 | arXiv API | abs:"k-mer" AND abs:"external memory" | 0 | 0 | no hits |
| H6 | arXiv API (negative) | abs:"graph loading" AND abs:bottleneck | 0 | 0 | negative control: no arXiv abstract with this phrase pair |
| H6 | arXiv API | abs:"edge list" AND abs:CSR AND abs:construction | 2 | 0 | 2012 MPI external graph build, DGAP (PMEM dynamic); both rejected |
| H6 | Crossref works/{doi} x6 | abstracts: Tuna, BIKE, Cuttlefish 3, GGCAT, SSHash v2, RSHash | 6 | 6 | triage by abstract; BIKE has no abstract in Crossref |
| H6 | crates.io API | ggcat-api, sshash, ptr_hash, ph, cuttlefish, kmc-rs, needletail | 7 | 3 | sshash 0.8.2 (COMBINE-lab/sshash-rs, Rust port), ph 0.11.0 (FMPH, Rust), ptr_hash 2.1.5; GGCAT not on crates.io (GitHub algbio/ggcat); "cuttlefish" crate is unrelated |

## Pass 2: citation graph

Pending. One run started on 2026-11-30 (`citegraph/seeds.txt`, 28 seeds, `--hops 2`, keywords on compression, ordering, CSR, ingest, residency) hit OpenAlex HTTP 429 repeatedly (the keyless budget is shared by all areas) and was stopped by PID before it wrote output. The coordinator runs the graph passes once a key is in place. One-hop chasing by the readers (OpenAlex, Crossref, Semantic Scholar) is logged above.
