---
title: The form of fully external PageRank and WCC
milestone: Research
labels: type:experiment, area:engine, P1, risk:high, size:M, later
---
**Goal.** Choose, by counts on our graphs and order, the form of the fully external regime (node state on disk): 2-D streaming over a grid artifact, vertex passing through spill buckets, or replicated sources. The choice keeps D14.

**Context**
- REPORT § 6.12: node state larger than RAM is the step after u32 ids (about 8 G nodes at 16 B per node in 128 GB, arithmetic); the form is open and r8 E3's pair counts decide (REPORT § 4.8, § 11 item 6; `coherence.md` § 3.5: do not fix the form before E3).
- 2-D form (r8 § 2): destination ranges in RAM in turn, source state read per block; each destination adds its in-neighbours in ascending source order with each term's lane fixed by its position, so sums are bit-identical to the in-RAM pull for any grid size. Its cost: four lane accumulators per destination (16 B per destination in f32), so the lane rule costs more than reading the adjacency once at Software Heritage's scale (r8 § 2, arithmetic). r8 E2 (with {{#m1-08-memory-bandwidth}}) measures one lane against four in RAM.
- Spill form (Seraph style): about 8 B per entry per iteration, about 29 GB per PageRank iteration on Friendster (arithmetic); its sum order depends on the buckets unless sorted. The only measurement that favours it is from 2002 (Chen, Gan and Suel § 5.4, § 6.2).
- State in explicit batches, never mmap (r8 § 2). The same grid artifact serves ids beyond 2^32 ({{#m9-07-u64-ids-server-scale}}).
- Order-free sums change the comparison: with fixed-point integer accumulation (ADR 0014, "Float scans: order-free sums first"; evaluated by {{#m1-08-memory-bandwidth}}) neither form needs lanes or sorted spills, and the spill form's bucket order no longer changes bits.

**Design**
- Production practice: GridGraph and GraphChi's grids; Haveliwala's block-based PageRank; DFOGraph and G-Store as the measured references (r8 § 2).
- r8 E3: count, for d = 2…64 blocks, the distinct (source block, destination) and (source, destination block) pairs on Friendster, twitter-2010 and the WDC host graph, in input order and in a locality order. Counts only; no timing.
- From the counts and the result of {{#m1-08-memory-bandwidth}}'s order-free sums (or, if they were rejected, the lane result), the bytes per iteration of each form, by arithmetic (labelled).
- A lab prototype of the winning form for PageRank on Friendster with the node state forced external, checked bit for bit against the in-RAM pull.

**Acceptance criteria**
- [ ] E3's pair counts in a result file under `lab/`.
- [ ] A design note with each form's bytes per iteration per graph (arithmetic, labelled) and the choice.
- [ ] The prototype's result hash equals the in-RAM pull's; its bytes read match the note's figure.

**Depends on** {{#f1-03-node-array}}, {{#m8-08-release}}
