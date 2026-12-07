// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Reads a Parquet edge table with the Parquet reader and prints one JSON line: what
//! was read, the sums of the integer ids (to compare with another reader of the same
//! file), and the wall time of each of `--repeat` passes. Threads come from
//! `RAYON_NUM_THREADS`.
//!
//! ```sh
//! cargo run --release -p everygraph-ingest --example parquet_read -- FILE \
//!     [--source NAME --target NAME] [--repeat N]
//! ```

#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros,
    reason = "a native program: files and the clock"
)]

use std::path::Path;
use std::time::Instant;

use everygraph_core::Memory;
use everygraph_ingest::parquet::{ParquetOptions, ParquetReader};
use everygraph_ingest::text::{Batch, Column, Ids};
use everygraph_io::FileSource;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.first() else {
        eprintln!("usage: parquet_read FILE [--source NAME --target NAME] [--repeat N]");
        std::process::exit(2);
    };
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let repeat: usize = value("--repeat").map_or(1, |n| n.parse().expect("a count"));
    let options = ParquetOptions {
        source: value("--source").map(Column::Name),
        target: value("--target").map(Column::Name),
        ..ParquetOptions::default()
    };
    let memory = Memory::unlimited();
    let source = FileSource::open(Path::new(path)).expect("an input file");
    let reader = ParquetReader::open(source, &options, &memory).expect("a Parquet file");
    let sum = |ids: &Ids| match ids {
        Ids::Integer(v) => v.iter().fold(0_u64, |s, &x| s.wrapping_add(x)),
        Ids::Signed(v) => v
            .iter()
            .fold(0_u64, |s, &x| s.wrapping_add(x.cast_unsigned())),
        Ids::String(s) => s.iter().map(|b| b.len() as u64).sum(),
    };
    let mut seconds = Vec::new();
    let mut out = (0, 0, 0);
    for _ in 0..repeat {
        let start = Instant::now();
        let read = reader
            .read(&memory, |b: &Batch| {
                (b.len() as u64, sum(&b.source), sum(&b.target))
            })
            .expect("readable");
        seconds.push(start.elapsed().as_secs_f64());
        out = read
            .batches
            .iter()
            .fold((0, 0_u64, 0_u64), |(n, s, t), &(bn, bs, bt)| {
                (n + bn, s.wrapping_add(bs), t.wrapping_add(bt))
            });
    }
    println!(
        "{{\"file\":{path:?},\"rows\":{},\"row_groups\":{},\"source_sum\":{},\"target_sum\":{},\"seconds\":{seconds:?}}}",
        out.0,
        reader.layout().row_groups,
        out.1,
        out.2
    );
}
