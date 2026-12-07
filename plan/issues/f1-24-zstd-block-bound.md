---
title: A compressed input cannot claim more decoded bytes than its format allows
milestone: F1 · Foundations
labels: type:feature, area:ingest, P1, risk:low, size:S
---
**Goal.** Ingest refuses a zstd input whose block declares more than the format's 128 KiB, instead of decoding it.

**Context.** The nightly fuzz run 46724241426 (found by the sweep of PR #591) has a 16-byte zstd frame that makes ingest read 1,044,646 lines, far above the fuzz harness's limit on work per input; it reproduces on stable. The frame's compressed block holds one repeated `\n` declared at 1,044,646 bytes; ruzstd 0.9.1 accepts it, although RFC 8878 caps a block at 128 KiB. Input: `\0(\xb5/\xfd\x01'\0-\0\0m\n\xff\n\0`.

**Design.** Check block sizes in `crates/everygraph-ingest/src/text/decompress.rs` before decoding (or bound the decoder's output per block), and report the input as damaged with the error of `docs/ux-contract.md` § 6.1. Report the defect upstream to ruzstd.

**Acceptance criteria**
- [x] The input above is refused as damaged; it joins the text fuzz corpus, replayed in CI.
- [x] A frame whose blocks are within the format decodes as before (same rows on the oracle's compressed inputs).
