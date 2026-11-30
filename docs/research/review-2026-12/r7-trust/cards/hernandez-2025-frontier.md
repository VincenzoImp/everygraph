---
id: hernandez-2025-frontier
title: Fine-Grained Application Energy and Power Measurements on the Frontier Exascale System
authors: Oscar Hernandez, Wael Elwasif
year: 2025
venue: Proceedings of the Cray User Group (CUG '25), ACM, pp. 135–146
doi: 10.1145/3757348.3757363
record: crossref:10.1145/3757348.3757363 (via doi.org content negotiation)
fulltext: https://cug.org/proceedings/cug2025_proceedings/includes/files/pap151s2-file1.pdf
local: /home/tux/graphlab/papers/r7-trust/2025-hernandez-frontier-energy.pdf sha256:3aa8083f78ee5464e6d544dc0035fc24cc74d960ce8052d8a3f39c6d702b9e07
read: partial
read_parts: [abstract, §1, §2.4 RAPL, §3.1 target system, §3.3 RAPL evaluation, §3.4 HPL text (figure traces described in text only)]
retrieved: 2026-11-30
area: r7-trust
cites: [schone-2021-zen2]
cited_by: []
---
**Problem and contract.** A tool chain (PAPI components, Score-P plugins) that puts RAPL,
rocm_smi and the out-of-band cray_pm sensors on one trace on Frontier. One AMD EPYC 7A53
"Trento" (Zen 3 class, 64 cores) and four MI250X per node (§3.1).

**How it works.** BLIS DGEMM over matrix ranks 2 to 16384, three runs each; RAPL Package0
and PP0 energy turned into power; compared visually with cray_pm CPU and memory power
(≈100 ms sensors) in Vampir (§3.3, Fig. 3).

**Results, with their conditions.** "While RAPL significantly overestimates power
consumption, it accurately captures the same power trends observed with cray_pm CPU
power" (§3.3). No number is given for the overestimate. Their own conclusion (§2.4): RAPL
is useful for relative trends, not for "precise system-level energy accounting".
Per-core hwmon energy needs elevated privileges and was not used (§2.4).

**Limits.** Qualitative only: no table, no error, no repetitions statistics. The
reference (cray_pm) is itself a vendor sensor at the socket, not a calibrated meter.
Server Zen 3, not desktop Zen 4. A workshop-style user-group paper.

**Takeaways for Everygraph.** Second, independent sign (after schone-2021-zen2 on Zen 2)
that AMD RAPL package values carry a large absolute bias but follow the shape of power.
Direction differs: Zen 2 read low against AC, Trento read high against cray_pm. So any
m9-17 energy number must be a same-machine ratio, labelled "RAPL package, modelled".

**Safe claims and do-not-claim.** Safe: "on Frontier's Zen 3 CPUs, RAPL package power
followed the trend of socket sensors but overestimated them (Hernandez and Elwasif 2025)".
Do not quote a percentage error: the paper gives none.

**Citation leads.** arXiv 2604.06056 (follow-up on MI250X/MI300A nodes; not read).

**Decision proposed.** adopt as supporting evidence for the "ratio only" rule.
