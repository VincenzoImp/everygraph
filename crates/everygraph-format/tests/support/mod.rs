// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the format's integration tests share.

#![allow(dead_code, reason = "each test crate uses a part of it")]

use everygraph_core::{ByteSink, ByteSource, Memory, MemorySource, ReadError};
use everygraph_format::container::{Kind, Provenance, Writer};
use everygraph_format::identity;
use everygraph_oracle::rng::SplitMix64;
use proptest::prelude::ProptestConfig;

/// Miri interprets the tests about 1000 times slower: it runs a sample.
pub const MIRI: bool = cfg!(miri);

/// Few cases under Miri, and no failure file (Miri's isolation hides the file system).
pub fn config() -> ProptestConfig {
    ProptestConfig {
        cases: if MIRI { 2 } else { 256 },
        failure_persistence: if MIRI {
            None
        } else {
            ProptestConfig::default().failure_persistence
        },
        ..ProptestConfig::default()
    }
}

/// `lists` as offsets and targets.
pub fn csr(lists: &[Vec<u32>]) -> (Vec<u64>, Vec<u32>) {
    let mut offsets = vec![0u64];
    for l in lists {
        offsets.push(offsets.last().unwrap() + l.len() as u64);
    }
    (offsets, lists.concat())
}

/// `len` bytes that depend only on `seed`.
pub fn bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut rng = SplitMix64::new(seed);
    (0..len).map(|_| rng.next_u64().to_le_bytes()[0]).collect()
}

/// [`identity::seal`], directed as `record` says; a graph whose lists do not decode
/// gets `record` without an identity.
pub fn seal<S: ByteSink + Sync>(w: &mut Writer<S>, name: &str, record: Provenance) {
    let directed = record
        .parameters
        .get("directed")
        .is_some_and(|d| d == "true");
    if identity::seal(w, name, record.clone(), directed, &Memory::unlimited()).is_ok() {
        return;
    }
    let bare: Vec<String> = w
        .entries()
        .filter(|e| e.provenance.is_none() && e.kind != Kind::PROVENANCE)
        .map(|e| e.name.to_string())
        .collect();
    w.add_provenance(name, &record).unwrap();
    for section in bare {
        w.set_provenance(&section, Some(name)).unwrap();
    }
}

/// A source read only by copies, as a file being written is: a reader reads each part
/// it needs into a buffer.
pub struct Unmapped<'a>(pub &'a MemorySource<Vec<u8>>);

impl ByteSource for Unmapped<'_> {
    fn len(&self) -> u64 {
        self.0.len()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), ReadError> {
        self.0.read_at(offset, buf)
    }
}
