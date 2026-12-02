// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the public accessors of a read give back: the columns of a batch, the plain text
//! of a compressed input, the cause of a failed read, and the weight column a graph file
//! records.

use std::error::Error;
use std::io::Write;
use std::num::NonZeroUsize;

use everygraph_core::{ByteSource, Memory, MemorySource, ReadError};
use everygraph_format::container::Provenance;
use everygraph_ingest::build::{self, BuildOptions, GraphOptions, Silent};
use everygraph_ingest::graph::Graph;
use everygraph_ingest::ids::MemoryScratch;
use everygraph_ingest::text::{Delimiter, Ids, Strings, TextError, TextOptions, TextReader};

#[test]
fn a_batch_gives_its_columns_back() {
    let options = TextOptions {
        kind: Some(2.into()),
        ..TextOptions::default()
    };
    let reader =
        TextReader::open(MemorySource::new(&b"a,b,x\nc,d,\"y\"\"z\"\n"[..]), &options).unwrap();
    let batches = reader.read(|b| b).unwrap().batches;
    let [batch] = &batches[..] else {
        panic!("one batch: {batches:?}")
    };
    let Ids::String(sources) = &batch.source else {
        panic!("string ids")
    };
    assert!(!batch.source.is_empty() && !sources.is_empty());
    assert_eq!(sources.iter().collect::<Vec<_>>(), [b"a", b"c"]);
    let kinds = batch.kind.as_ref().unwrap();
    assert_eq!(kinds.iter().collect::<Vec<&[u8]>>(), [&b"x"[..], b"y\"z"]);
    assert!(Ids::Integer(Vec::new()).is_empty() && Strings::default().is_empty());
}

#[test]
fn a_compressed_input_decompresses_to_its_text() {
    let text: Vec<u8> = (0..5_000)
        .flat_map(|i| format!("{i} {}\n", i * 7).into_bytes())
        .collect();
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(&text).unwrap();
    let gzip = gzip.finish().unwrap();
    let reader = TextReader::open(MemorySource::new(&gzip[..]), &TextOptions::default()).unwrap();
    let mut plain = Vec::new();
    assert_eq!(
        reader.decompress_into(&mut plain).unwrap(),
        text.len() as u64
    );
    assert!(plain == text, "the plain text differs");
}

/// The delimiter is the one found outside quotes, and a single line of names is a row,
/// not a header.
#[test]
fn detection_skips_quoted_delimiters_and_keeps_a_lone_line() {
    let reader = TextReader::open(
        MemorySource::new(&b"\"a,b\";c\n\"d,e\";f\n"[..]),
        &TextOptions::default(),
    )
    .unwrap();
    assert_eq!(reader.layout().delimiter, Delimiter::Byte(b';'));
    let reader =
        TextReader::open(MemorySource::new(&b"a b\n"[..]), &TextOptions::default()).unwrap();
    assert!(reader.layout().header.is_none());
    assert_eq!(reader.read(|b| b.len()).unwrap().batches, [1]);
}

/// A source whose every read fails.
#[derive(Debug)]
struct Failing;

impl ByteSource for Failing {
    fn len(&self) -> u64 {
        100
    }

    fn read_at(&self, _: u64, _: &mut [u8]) -> Result<(), ReadError> {
        Err(ReadError::Backend("the disk is gone".into()))
    }
}

#[test]
fn a_failed_read_keeps_its_cause() {
    let error = TextReader::open(Failing, &TextOptions::default()).unwrap_err();
    assert!(matches!(error, TextError::Read(_)), "{error}");
    let cause = error.source().unwrap();
    assert!(cause.is::<ReadError>(), "{cause}");
}

/// The graph file of the edge list `text`, with `provenance`.
fn built(text: &[u8], provenance: Provenance) -> Vec<u8> {
    let reader = TextReader::open(MemorySource::new(text), &TextOptions::default()).unwrap();
    let options = BuildOptions::new(GraphOptions::default(), NonZeroUsize::MIN);
    let sink = MemorySource::new(Vec::new());
    let unfinished = build::build(
        &reader,
        &options,
        &Memory::unlimited(),
        &MemoryScratch,
        sink,
        &Silent,
    )
    .unwrap();
    unfinished.commit(provenance).unwrap().0.into_inner()
}

#[test]
fn a_graph_gives_back_the_weight_column_it_was_read_with() {
    for weight in [None, Some("w")] {
        let mut provenance = Provenance::default();
        if let Some(w) = weight {
            provenance.parameters.insert("weight".into(), w.into());
        }
        let bytes = built(b"1 2\n2 3\n", provenance);
        let graph = Graph::open(MemorySource::new(&bytes[..]), &Memory::unlimited()).unwrap();
        assert_eq!(graph.weight(), weight);
    }
}

/// Multiplicities of every size come back, those of one byte and of several (LEB128).
#[test]
fn a_graph_gives_back_large_multiplicities() {
    let counts = [1_u64, 2, 127, 128, 300, 20_000];
    let mut text = Vec::new();
    for (pair, &count) in counts.iter().enumerate() {
        for _ in 0..count {
            text.extend_from_slice(format!("{pair} {}\n", pair + 100).as_bytes());
        }
    }
    let bytes = built(&text, Provenance::default());
    let memory = Memory::unlimited();
    let graph = Graph::open(MemorySource::new(&bytes[..]), &memory).unwrap();
    let (events, _held) = graph.events(&memory).unwrap().unwrap();
    let mut got: Vec<u64> = events.multiplicities().unwrap().collect();
    got.sort_unstable();
    // Each undirected pair is in the lists of both its nodes.
    let expected: Vec<u64> = counts.iter().flat_map(|&c| [c, c]).collect();
    assert_eq!(got, expected);
}
