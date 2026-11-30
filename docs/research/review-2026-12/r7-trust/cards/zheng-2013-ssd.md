---
id: zheng-2013-ssd
title: Understanding the Robustness of SSDs under Power Fault
authors: Mai Zheng, Joseph Tucek, Feng Qin, Mark Lillibridge
year: 2013
venue: FAST 2013 (11th USENIX Conference on File and Storage Technologies)
doi: none (USENIX open access; https://www.usenix.org/conference/fast13/technical-sessions/presentation/zheng)
record: s2:7c2b7448c867d3db2edebb2280eb3977bb2d67f8 (DBLP conf/fast/ZhengTQL13)
fulltext: USENIX open PDF (copy taken by the earlier review)
local: /home/tux/graphlab/papers/testing/2013-zheng-ssd-power-fault.pdf sha256:42174236846ef0231755a92d7141c79395a6b9543598c827882e72f8220fa52f
read: partial
read_parts: [abstract, §1–3 (failure types Table 1, record format Table 2, serializability checking), §4 setup, §5–5.2 (Tables 4–5, Fig. 7–8)]
retrieved: 2026-11-30
area: r7-trust
cites: []
cited_by: []
---
**Problem and contract.** Do SSDs keep the data they acknowledged when power is cut?
15 SSDs (5 vendors) and 2 HDDs, raw devices, `O_SYNC | O_DIRECT` writes (each write
returns only after a cache flush), noop scheduler.

**How it works.** A custom circuit cuts device power, driven over the serial port so no
software layer is warned. Each written record carries checksum, timestamp, block number,
worker id and operation count (Table 2), so a checker can detect bit corruption, flying
writes, shorn (partial-sector) writes, metadata corruption, dead devices and
**unserializable** writes (a completed synchronous write lost or reordered).

**Results, with their conditions.** More than 3,000 fault cycles; at least 100 per SSD
except SSD#3 (Table 4). Abstract and §5.1: 13 of 15 SSDs failed; every failed device lost
data it had acknowledged. Table 5: unserializable writes on 8 SSDs and HDD#1; bit
corruption on 3; shorn writes on 3 (two "enterprise-class"); one third of SSD#3 lost
after 8 faults; SSD#1 bricked after 136. No flying writes. Fig. 8: serialization errors
per fault range from 0 to about 991 per device.

**Limits.** 2013 consumer and enterprise drives; one workload type for most tests; no
file system on top.

**Takeaways for Everygraph.**
1. Our crash model (`crash_images`, `tests/container.rs` l. 895–980) keeps everything
   before the last sync (`durable` = all ops up to the sync) — it assumes an honest
   flush. Zheng's "unserializable writes" are exactly the violation. Challenge 1e(1)
   ("fates that drop a write before the last sync") is **still open**: the only cases
   are static (a flipped TOC byte, l. 500 and l. 1170).
2. What happens under a lying flush, by the protocol: TOC lost but header on disk → TOC
   hash fails → fallback with a report (spec § 7). A **section** write lost, TOC and
   header on disk → the file opens at the new generation and the section fails its hash
   only at `verify`/use. So the promise "never a mix" holds only with an honest sync;
   with a lying one it is "never a *silent* mix". Test: enumerate, for each commit, images
   where one write before the step-2 sync is Lost/Garbage and later writes are Whole;
   assert open is the new or the older commit, and `verify_all` flags exactly the
   damaged section when it is the new one. Seconds; same harness.
3. Shorn writes below 512 B are covered for the header (cut at every byte) and at three
   cut points for other writes.
Do not try to reproduce power cuts: no rig, no root; this paper is the evidence base.

**Safe claims and do-not-claim.** Safe: "13 of 15 SSDs lost acknowledged writes under
power faults (Zheng et al. 2013)". Do not claim modern drives behave the same; the
sample is 2013 hardware.

**Citation leads.** Zheng et al. "Torturing databases for fun and profit" (OSDI 2014);
Tseng et al. "Understanding the impact of power loss on flash memory" (DAC 2011);
later SSD power-loss studies (2020s).

**Decision proposed.** adopt the lying-flush image set (Challenge 1e(1)) and the
"never a silent mix" wording in spec § 8.
