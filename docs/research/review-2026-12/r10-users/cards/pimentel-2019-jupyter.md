---
id: pimentel-2019-jupyter
title: A Large-Scale Study About Quality and Reproducibility of Jupyter Notebooks
authors: João Felipe Pimentel, Leonardo Murta, Vanessa Braganholo, Juliana Freire
year: 2019
venue: MSR 2019 (IEEE/ACM 16th International Conference on Mining Software Repositories)
doi: 10.1109/MSR.2019.00077
record: crossref:10.1109/msr.2019.00077
fulltext: https://leomurta.github.io/papers/pimentel2019a.pdf
local: /home/tux/graphlab/papers/r10-users/2019-pimentel-jupyter.pdf sha256:6df8ff3e890a49d220de5a78d8705bc13212e4fa481ea94181a736618c676f67
read: full
read_parts: [§I–VIII, Table I, Figs. 1–13]
retrieved: 2026-11-30
area: r10-users
cites: [rule-2018-notebooks]
cited_by: [samuel-2024-jupyter]
---
**Problem and contract.** Notebooks are sold as reproducible. The study measures, on all
notebooks on GitHub, the practices that affect reproducibility, and then tries to re-run the
Python ones and compare their outputs with the stored outputs. It is a mining study: no
participants, no notion of what the authors of the notebooks intended.

**How it works.** GitHub repositories created 2013-01-01 to 2018-04-16 with "Jupyter Notebook"
as a language: 265,143 repositories, 1,450,071 notebooks (§III-B). After removing invalid,
empty and duplicate notebooks (SHA1 of cell sources and output formats): 1,159,166 notebooks
from 264,023 repositories. Seven research questions (RQ1–7) on markdown, names, modules,
tests, stored outputs, execution order, and reproducibility. For RQ7 they took the Python
notebooks with an "unambiguous execution order" (no repeated execution counters, no running
cell; 863,878 notebooks), built a conda environment with the declared Python version, installed
`setup.py`, `requirements.txt` and `Pipfile` if present (else the whole Anaconda distribution),
ran the cells in execution-counter order with a 5-minute limit, and compared outputs.

**Results, with their conditions.**
- Of 863,878 attempted executions, 24.11% (208,323) finished without an error, and 4.03%
  produced the same results as stored (§I, §IV-G; 173,487 of the finished ones differed).
- Dependencies: only 13.72% (118,483) of the run set declared dependencies; installation failed
  for 75,059 of these. Failure rate per file type: `setup.py` 67.55%, `requirements.txt` 61.17%,
  `Pipfile` 65.20% (§IV-G). Causes of install failure: 35.04% need unavailable files, 24.77%
  malformed, 25.67% need a prior package, 8.73% need external tools, 4.77% other systems,
  1.02% wrong Python version.
- Exceptions during runs (Fig. 12, §IV-G): ImportError/ModuleNotFoundError 29.23% of
  executions; NameError 14.53% (hidden state, out-of-order cells, or their own top-down choice);
  FileNotFoundError/IOError 12.59% (absolute paths, data not in the repository). 9,982 hit the
  time limit; 570,476 raised an exception.
- A surprise: 45.18% of notebooks from repositories *with* declared dependencies failed on
  imports, against 31.24% without (they got the bloated Anaconda). Dependency files are
  incomplete.
- Execution (§IV-F): of unambiguous-order notebooks, 36.36% have cells out of order; 76.90%
  have at least one skip in the execution counter (66.08% excluding the first cell).
- Differences grow toward the end of a notebook (Fig. 13); among notebooks that did not
  reproduce, half differ in more than 53% of their cells.
- Narrative (§IV-A): 30.93% of notebooks have no markdown cell; markdown concentrates at the top.

**Limits.** The authors list: no isolation between runs (one install can change the system);
GitHub mining perils; 21.83% look like course exercises (keyword check); construct issues in
the "test" heuristic; repositories changed during the year-long collection (§VI). What I see:
"same results" compares stored outputs, and the paper does not discuss outputs that differ by
nature (random numbers without a seed, timestamps, memory addresses, progress bars, dict
order in Python < 3.7). So 4.03% is a floor that mixes true non-reproducibility with harmless
noise; the paper does not split them. Running in counter order rather than top-down is a
choice that can both cause and hide NameErrors. Data dependencies are measured only by the
exception they raise. The corpus is 2013–2018.

**Takeaways for Everygraph.**
1. *Environment and inputs, not the algorithm, are what fails.* The top three failure causes
   are missing modules, hidden state, missing files. Everygraph's `.eg` provenance record
   already names inputs with digest and engine version (`eg-container.md` § 6). What it cannot
   fix is the user's notebook around it. Cheapest help: a one-call "how this was made" text
   (`t.meta` or `g.provenance()` printing engine version, input digests, parameters, seed) that
   a user can paste into a paper or README. Cost: small; the data exists. Test: take a story-5
   notebook, run it on a clean machine with only `pip install everygraph==X`, check the
   result hashes match (`api-sketch.md` § 2.11 result hash). Where: an issue under M8 docs or
   m8-08 release ("a reproducible notebook" example).
2. *Absolute paths break sharing.* 12.59% FileNotFound. Provenance records keep "a path as
   given"; a re-run on another machine must not depend on it. The graph identity (BLAKE3 of
   sections) is the right key; the path is only a hint. Make sure `everygraph verify` or a
   re-run says "input not found at PATH; the file with digest D is needed", not a bare error.
   Where: `docs/ux-contract.md` error rules.
3. *Out-of-order execution and hidden state.* The session-only results of § 2.8 (views,
   `bfs`) are hidden state by design. They are keyed by content, so a re-run gets the same
   value, which is better than Python variables. No change; worth saying in docs.
4. *Determinism removes the "harmless noise" class.* Because Everygraph promises bit-equal
   results (§ 2.11), an Everygraph result in a notebook would never be among the "different
   results" for noise reasons. That is a claim we can test, not a claim we can cite this paper for.

**Safe claims and do-not-claim.** Safe: "in a 2019 study of 863,878 Python notebooks from
GitHub, 24% ran without error and 4% reproduced their stored outputs; missing dependencies were
the most common failure (Fig. 12)". Do not claim: that 96% of notebooks are wrong (outputs may
differ for harmless reasons); that the numbers hold for research notebooks (the corpus is all
of GitHub, much of it course work).

**Citation leads.** Collberg et al. 2015 (24.9% build rate, computer systems research);
ReproZip and its Jupyter plugin (Chirigati et al.); noWorkflow (Pimentel et al., provenance of
Python scripts); Kery et al. CHI 2018 (21 interviews, notebook cleaning); Wang et al. 2020
"Restoring execution environments of Jupyter notebooks" (forward).

**Decision proposed.** adopt (as evidence) — supports keeping input digests and engine version
in every result's provenance, and adding a printable "how this was made" summary; no new
mechanism needed.
