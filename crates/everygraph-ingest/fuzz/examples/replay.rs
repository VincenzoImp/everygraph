// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The corpora of this package's target, outside libFuzzer (`tools/fuzz.sh compare`,
//! `tools/check_fuzz_readers.py`, the nightly Miri run).

#[global_allocator]
static HEAP: everygraph_fuzz_harness::Counting = everygraph_fuzz_harness::Counting;

fn main() -> std::process::ExitCode {
    everygraph_fuzz_harness::replay(&everygraph_ingest_fuzz::TARGETS)
}
