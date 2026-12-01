---
title: A file whose spare header block holds garbage stays readable after a torn update
milestone: F1 · Foundations
labels: type:feature, area:format, P0, risk:medium, size:S
---
**Goal.** Two crashes in a row never make a `.eg` file unreadable while an older commit is intact.

**Context.** Found by {{#m2-29-fault-injection-io}} (PR #518). A power cut leaves garbage in header block B. The next update writes block B and tears after byte 12: the block then has the right magic and byte order but a garbage major version, so the reader classes the file as "foreign" and refuses it, although block A holds an intact older commit. To reproduce: allow `Fate::Garbage` on header writes in the first crash of `crash_recover_commit_crash` (`crates/everygraph-format/tests/container.rs`); it fails with "format version 12366.63718".

**Design.** A header block counts only when its own checksum verifies; the version check runs on a verified block. With one valid block, the reader opens that commit, as production double-buffered headers do (SQLite's journal header, ext4's superblock backups).

**Acceptance criteria**
- [ ] `crash_recover_commit_crash` allows garbage on header writes in its first crash and passes at every step.
- [ ] A file with one verified header block and one torn block opens at the verified commit; `verify --deep` reports the torn block.
- [ ] `docs/spec/eg-container.md` states the rule.

**Depends on** {{#f1-15-eg-identity-and-results}}
