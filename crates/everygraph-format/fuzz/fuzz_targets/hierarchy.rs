// SPDX-License-Identifier: Apache-2.0 OR MIT

#![no_main]

everygraph_fuzz_harness::fuzz_main!(everygraph_format_fuzz::hierarchy::TARGET);
