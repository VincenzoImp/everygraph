// SPDX-License-Identifier: Apache-2.0 OR MIT

#![no_main]

everygraph_fuzz_harness::fuzz_main!(everygraph_ingest_fuzz::parquet::TARGET);
