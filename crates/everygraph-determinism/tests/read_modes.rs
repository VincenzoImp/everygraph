// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The read modes on this platform (DESIGN D14): every operation on a stream of a file,
//! buffered and direct, gives the bits of the memory map, on the undirected lists of
//! every 24th graph of the CI corpus and on the out- and in-lists of its directed graphs;
//! and those bits are the ones recorded on Linux x86-64 in `read_modes.hashes`. A stream asked to read direct does
//! on Linux, and reads buffered on macOS and Windows. The platforms job of `ci.yml` runs
//! this test there.
//!
//! A change that is meant to change a result records the new hashes:
//! `EVERYGRAPH_BLESS=1 cargo test -p everygraph-determinism --test read_modes`, on Linux.
//! An operation that is not recorded yet is checked across read modes only.

#![forbid(unsafe_code)]
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use everygraph_core::ReadMode;
use everygraph_determinism::{
    CHUNKS, Config, Directed, Kind, Stored, corpus, directed_corpus, kernels, on, with_source,
};

fn recorded() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/read_modes.hashes")
}

/// Records `mapped`, the hashes of graph `name`, in `hashes`: the `k`-th hash of a label
/// under `name\tlabel\tk`.
fn record(hashes: &mut BTreeMap<String, String>, name: &str, mapped: Vec<(String, String)>) {
    let mut seen = BTreeMap::<String, usize>::new();
    for (label, hash) in mapped {
        let k = seen.entry(label.clone()).or_default();
        hashes.insert(format!("{name}\t{label}\t{k}"), hash);
        *k += 1;
    }
}

/// Whether a stream asked to read in `mode` reads in the mode it `got` on this platform.
fn reads_as_asked(mode: ReadMode, got: ReadMode) -> bool {
    let direct = mode == ReadMode::Direct && cfg!(target_os = "linux");
    (got == ReadMode::Direct) == direct
}

#[test]
fn every_read_mode_gives_the_hashes_of_linux() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("read-modes");
    let config = Config {
        threads: 3,
        chunk: CHUNKS[0],
        kind: Kind::Mapped,
    };
    let modes = [ReadMode::Buffered, ReadMode::Direct];
    let mut hashes = BTreeMap::new();
    for (name, lists) in corpus(24) {
        let g = Stored::new(lists, &dir);
        let mapped = on(config.threads, || {
            with_source!(g.source(Kind::Mapped), |s| kernels(
                &s,
                config.settings(),
                &g.lists.weights
            ))
        });
        for mode in modes {
            let (source, got) = g.stream(mode);
            assert!(reads_as_asked(mode, got), "{name}: {mode} reads {got}");
            let streamed = on(config.threads, || {
                with_source!(source, |s| kernels(&s, config.settings(), &g.lists.weights))
            });
            assert_eq!(streamed, mapped, "{name}: {mode} against mapped");
        }
        record(&mut hashes, &name, mapped);
    }
    for (name, out, inn) in directed_corpus(24) {
        let g = Directed {
            out: Stored::new(out, &dir),
            inn: Stored::new(inn, &dir),
        };
        let mapped = on(config.threads, || g.kernels(config));
        for mode in modes {
            let (streamed, got) = on(config.threads, || g.streamed(mode, config.settings()));
            assert!(reads_as_asked(mode, got), "{name}: {mode} reads {got}");
            assert_eq!(streamed, mapped, "{name}, directed: {mode} against mapped");
        }
        record(&mut hashes, &format!("{name} directed"), mapped);
    }
    let text: String = hashes.iter().map(|(k, h)| format!("{k}\t{h}\n")).collect();
    if std::env::var_os("EVERYGRAPH_BLESS").is_some() {
        std::fs::write(recorded(), text).unwrap();
        return;
    }
    let file = std::fs::read_to_string(recorded()).unwrap();
    let mut differ = Vec::new();
    for line in file.lines() {
        let (key, hash) = line.rsplit_once('\t').unwrap();
        match hashes.get(key) {
            Some(h) if h == hash => {}
            got => differ.push(format!("{key}: recorded {hash}, got {got:?}")),
        }
    }
    assert!(
        differ.is_empty(),
        "results differ from Linux x86-64:\n{}",
        differ.join("\n")
    );
}
