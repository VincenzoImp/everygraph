// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A graph file in memory, as a build writes it.

use everygraph_core::{Memory, MemorySource};
use everygraph_format::adjacency::encode;
use everygraph_format::container::{Kind, Provenance, Writer};
use everygraph_format::identity;

/// A committed graph file in memory holding the lists `offsets`, `targets` as its
/// undirected out-adjacency, loops kept, with the provenance and the identity a build
/// records (`provenance/ingest`).
///
/// # Panics
///
/// If the lists do not encode.
#[must_use]
pub fn undirected(offsets: &[u64], targets: &[u32]) -> Writer<MemorySource<Vec<u8>>> {
    let encoded = encode(offsets, targets).unwrap();
    let mut w = Writer::create(MemorySource::new(Vec::new())).unwrap();
    let record = Provenance {
        engine: "everygraph test".into(),
        operation: "ingest".into(),
        parameters: [("directed", "false"), ("self_loops", "keep")]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect(),
        ..Provenance::default()
    };
    for (name, kind, bytes) in [
        ("adjacency.out.index", Kind::ADJACENCY_INDEX, &encoded.index),
        ("adjacency.out.data", Kind::ADJACENCY_DATA, &encoded.data),
    ] {
        w.add_section(name, kind, bytes, None).unwrap();
    }
    identity::seal(
        &mut w,
        "provenance/ingest",
        record,
        false,
        &Memory::unlimited(),
    )
    .unwrap();
    w.commit().unwrap();
    w
}
