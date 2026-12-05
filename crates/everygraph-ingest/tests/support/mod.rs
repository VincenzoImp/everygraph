// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the crate's tests share, each helper once.

#![allow(dead_code, reason = "each test crate uses a part of it")]

use std::io::Write as _;
use std::path::Path;

pub mod build;
// Positioned reads through `FileExt`; its tests (heap_peak, retention) are Unix-only.
#[cfg(unix)]
pub mod dictionary;
pub mod parquet;
pub mod stores;

/// The names in directory `dir`, sorted.
pub fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// `bytes` as one gzip member.
pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// The rows of `g` as a tab-separated edge list.
pub fn text_of(g: &everygraph_oracle::graph::Graph) -> Vec<u8> {
    let mut text = Vec::new();
    for (u, v) in g.src.iter().zip(&g.dst) {
        text.extend_from_slice(format!("{u}\t{v}\n").as_bytes());
    }
    text
}
