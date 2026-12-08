// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A graph file opened as the build wrote it, and files it refuses or reads without
//! their optional parts.

use std::num::NonZeroUsize;

use everygraph_core::{ByteSource, Memory, MemorySource, NodeId};
use everygraph_format::adjacency::{DegreeProfile, MAX_SECTION_BYTES};
use everygraph_format::container::{Container, Kind, Provenance};

use everygraph_ingest::build::{
    self, BuildOptions, GraphOptions, IN_STATS, OUT_DATA, OUT_INDEX, OUT_STATS, PROVENANCE, Silent,
};
use everygraph_ingest::graph::*;
use everygraph_ingest::ids::{MemoryScratch, OwnedKey};
use everygraph_ingest::text::{TextOptions, TextReader};

/// The bytes of the graph of the edge list `text`.
fn built(text: &str, directed: bool) -> Vec<u8> {
    built_with(text, directed, true)
}

/// The same, with the in-adjacency of a directed graph or without.
fn built_with(text: &str, directed: bool, in_adjacency: bool) -> Vec<u8> {
    let reader = TextReader::open(MemorySource::new(text.as_bytes()), &TextOptions::default())
        .expect("a text edge list");
    let graph = GraphOptions {
        directed,
        ..GraphOptions::default()
    };
    let mut options = BuildOptions::new(graph, NonZeroUsize::MIN);
    options.in_adjacency = in_adjacency;
    let memory = Memory::unlimited();
    let sink = MemorySource::new(Vec::new());
    let unfinished =
        build::build(&reader, &options, &memory, &MemoryScratch, sink, &Silent).expect("a build");
    unfinished
        .commit(Provenance::default())
        .expect("a commit")
        .0
        .into_inner()
}

#[test]
fn opens_what_the_build_wrote() {
    let bytes = built("5 7\n7 9\n9 5\n5 7\n", false);
    let memory = Memory::unlimited();
    let g = Graph::open(MemorySource::new(&bytes[..]), &memory).expect("a graph");
    assert_eq!((g.nodes(), g.edges(), g.directed()), (3, 4, false));
    assert_eq!(g.index().entries(), 6);
    let d = g.dictionary(&memory).expect("its dictionary");
    let keys: Vec<OwnedKey> = (0..3)
        .map(|i| d.key(NodeId::new(i)).expect("a key"))
        .collect();
    assert_eq!(keys, [5, 7, 9].map(OwnedKey::UInt));
    let (events, _held) = g
        .events(&memory)
        .expect("a sound section")
        .expect("a repeated pair");
    let counts: Vec<u64> = events.multiplicities().expect("counts").collect();
    assert_eq!(counts.iter().sum::<u64>(), 8);
    assert_eq!(counts.iter().filter(|&&m| m == 2).count(), 2);
    assert!(g.in_index().is_none() && g.in_events(&memory).expect("none").is_none());
    let bytes = built("1 2\n1 2\n3 1\n", true);
    let d = Graph::open(MemorySource::new(&bytes[..]), &memory).expect("a graph");
    assert!(d.directed());
    let inn = d.in_index().expect("an in-adjacency");
    assert_eq!(
        (inn.degree(NodeId::new(0)), inn.degree(NodeId::new(1))),
        (1, 1)
    );
    assert_eq!(d.in_data().expect("its data").len(), inn.data_bytes());
    let (events, _held) = d
        .in_events(&memory)
        .expect("a sound section")
        .expect("a repeated pair");
    let counts: Vec<u64> = events.multiplicities().expect("counts").collect();
    assert_eq!(counts, [1, 2]);
}

#[test]
fn no_events_without_repeated_pairs() {
    let bytes = built("1 2\n2 3\n", false);
    let g = Graph::open(MemorySource::new(&bytes[..]), &Memory::unlimited()).expect("a graph");
    assert!(
        g.events(&Memory::unlimited())
            .expect("no section")
            .is_none()
    );
}

#[test]
fn refuses_what_is_not_a_whole_graph() {
    let memory = Memory::unlimited();
    let not_ours = Graph::open(MemorySource::new(&b"not a graph"[..]), &memory);
    assert!(matches!(not_ours, Err(OpenError::Corrupt { .. })));
    let mut bytes = built("1 2\n2 3\n", false);
    let file = Container::open(MemorySource::new(&bytes[..])).expect("a container");
    let at = usize::try_from(file.get(OUT_INDEX).expect("an index").offset).expect("small");
    bytes[at] ^= 0xFF;
    let damaged = Graph::open(MemorySource::new(&bytes[..]), &memory);
    assert!(
        matches!(&damaged, Err(OpenError::Corrupt { section: Some(s), .. }) if s == OUT_INDEX),
        "{damaged:?}"
    );
}

/// A file without `.stats` sections reads the degree counts that the sections
/// hold, counted from the index, and without the list counts; the sections are the
/// only bytes the statistics add to the file.
#[test]
fn a_file_without_statistics_reads_the_same_degree_counts() {
    use everygraph_format::container::{Writer, compact};

    // A hub, a ring and a loop, directed.
    let mut text: String = (1..300).map(|i| format!("0 {i}\n")).collect();
    text.extend((1..300).map(|i| format!("{i} {}\n", i % 299 + 1)));
    text.push_str("7 7\n");
    let bytes = built(&text, true);
    let memory = Memory::unlimited();
    let with = Graph::open(MemorySource::new(&bytes[..]), &memory).expect("a graph");
    let read = with.stats(&memory).expect("its statistics");
    let read_in = with
        .in_stats(&memory)
        .expect("sound")
        .expect("an in-adjacency");
    let counts = read.lists.expect("a .stats section");
    assert_eq!(counts.loops, 0, "loops dropped by default");
    assert!(read_in.lists.is_some());
    assert_eq!(read.profile.max_degree(), 299);
    assert_eq!(read.profile, DegreeProfile::of(with.index()));
    // What the budget holds is the entries per range the profile keeps.
    assert_eq!(read.held.bytes(), read.profile.heap_bytes() as u64);

    let file = Container::open(MemorySource::new(&bytes[..])).expect("a container");
    let stats: u64 = [OUT_STATS, IN_STATS]
        .map(|name| {
            let e = file.get(name).expect("a .stats section");
            assert!(e.len <= MAX_SECTION_BYTES as u64);
            // Its bytes and at least 16 zero bytes, to a multiple of 4096
            // (`docs/spec/eg-container.md` § 1).
            (e.len + 16).div_ceil(4096) * 4096
        })
        .iter()
        .sum();
    let mut writer = Writer::update(MemorySource::new(bytes.clone())).expect("a writer");
    writer.remove(OUT_STATS).expect("removed");
    writer.remove(IN_STATS).expect("removed");
    writer.commit().expect("a commit");
    let removed = Container::open(writer.into_sink()).expect("a container");
    let without = compact(&removed, MemorySource::new(Vec::new()))
        .expect("compacted")
        .into_inner();
    let same = compact(&file, MemorySource::new(Vec::new())).expect("compacted");
    let same = Container::open(same).expect("a container");
    let hash = same.get(OUT_STATS).map(|e| e.hash);
    assert_eq!(
        hash,
        file.get(OUT_STATS).map(|e| e.hash),
        "compact keeps it"
    );
    assert_eq!(
        same.source().len(),
        bytes.len() as u64,
        "the build left no slack"
    );
    let added = (bytes.len() - without.len()) as u64;
    assert!(
        (stats..=stats + 4096).contains(&added),
        "{added} bytes for {stats} of sections"
    );

    let g = Graph::open(MemorySource::new(&without[..]), &memory).expect("a graph");
    let counted = g.stats(&memory).expect("counted from the index");
    let counted_in = g
        .in_stats(&memory)
        .expect("sound")
        .expect("an in-adjacency");
    assert_eq!(counted.profile, read.profile);
    assert_eq!(counted_in.profile, read_in.profile);
    assert!(counted.lists.is_none() && counted_in.lists.is_none());
    assert_eq!(counted.held.bytes(), read.held.bytes());
}

/// A `.stats` record that this reader cannot use reads as if it were absent: one of
/// a later version and longer, and one left beside the index and data of another
/// graph of the same nodes and entries.
#[test]
fn a_stats_record_it_cannot_use_is_ignored_at_open() {
    use everygraph_format::container::Writer;
    type Edit<'a> = &'a dyn Fn(&mut Writer<MemorySource<Vec<u8>>>);

    let memory = Memory::unlimited();
    let path = built("1 2\n2 3\n3 4\n", false);
    let star = built("1 2\n1 3\n1 4\n", false);
    let replace = |edit: Edit<'_>| {
        let mut w = Writer::update(MemorySource::new(path.clone())).expect("a writer");
        edit(&mut w);
        w.commit().expect("a commit");
        w.into_sink().into_inner()
    };
    let section = |bytes: &[u8], name: &str| {
        let file = Container::open(MemorySource::new(bytes)).expect("a container");
        let s = file.section(name).expect("the section");
        let mut out = vec![0; usize::try_from(s.len()).expect("small")];
        s.read_at(0, &mut out).expect("read");
        out
    };
    let record = section(&path, OUT_STATS);
    let mut later = record.clone();
    later[8] = 3;
    later.resize(9000, 1);
    let files = [
        replace(&|w| {
            w.remove(OUT_STATS).expect("removed");
            w.add_section(OUT_STATS, Kind::ADJACENCY_STATS, &later, None)
                .expect("added");
        }),
        replace(&|w| {
            for (name, kind) in [
                (OUT_INDEX, Kind::ADJACENCY_INDEX),
                (OUT_DATA, Kind::ADJACENCY_DATA),
            ] {
                w.remove(name).expect("removed");
                w.add_section(name, kind, &section(&star, name), Some(PROVENANCE))
                    .expect("added");
            }
        }),
    ];
    for bytes in &files {
        let g = Graph::open(MemorySource::new(&bytes[..]), &memory).expect("a graph");
        let read = g.stats(&memory).expect("counted from the index");
        assert_eq!(read.profile, DegreeProfile::of(g.index()));
        assert!(read.lists.is_none());
    }
    // The star's longest list, not the path's.
    let g = Graph::open(MemorySource::new(&files[1][..]), &memory).expect("a graph");
    assert_eq!(g.stats(&memory).expect("counted").profile.max_degree(), 3);
    // A section named as statistics but of another kind is never read as them: the
    // quick check refuses the file, as for a misnamed `.events` section.
    let misnamed = replace(&|w| {
        let private = Kind::new(0x8000_0001).expect("a kind");
        w.remove(OUT_STATS).expect("removed");
        w.add_section(OUT_STATS, private, &record, None)
            .expect("added");
    });
    let refused = Graph::open(MemorySource::new(&misnamed[..]), &memory);
    assert!(
        matches!(&refused, Err(OpenError::Corrupt { section: Some(s), .. }) if s == OUT_STATS),
        "{refused:?}"
    );
}

/// Each `.stats` record holds the size of its in-lists: the in-adjacency's for the
/// out-adjacency, whether the build wrote the in-adjacency or only counted it, the
/// out-adjacency's for the in-adjacency, its own on an undirected graph. A version-1
/// record, as older files hold, reads as not known.
#[test]
fn the_statistics_hold_the_size_of_the_in_lists() {
    use everygraph_format::adjacency::{AdjacencyStats, InLists};
    use everygraph_format::container::Writer;

    let memory = Memory::unlimited();
    let size = |index: &everygraph_format::adjacency::AdjacencyIndex| InLists {
        data_bytes: index.data_bytes(),
        max_degree: DegreeProfile::of(index).max_degree(),
    };
    // A hub of in-lists far from the hub of out-lists, and a ring.
    let mut text: String = (1..300)
        .map(|i| {
            format!(
                "{i} 600
"
            )
        })
        .collect();
    text.extend((1..400).map(|i| {
        format!(
            "{i} {}
",
            (i * 7) % 401 + 1
        )
    }));
    let with = built(&text, true);
    let g = Graph::open(MemorySource::new(&with[..]), &memory).expect("a graph");
    let inn = g.in_index().expect("an in-adjacency");
    let out_stats = g.stats(&memory).expect("its statistics");
    let in_stats = g.in_stats(&memory).expect("sound").expect("in-adjacency");
    assert_eq!(out_stats.in_lists, Some(size(inn)));
    assert_eq!(in_stats.in_lists, Some(size(g.index())));
    assert!(size(inn).max_degree >= 299);

    let without = built_with(&text, true, false);
    let g = Graph::open(MemorySource::new(&without[..]), &memory).expect("a graph");
    assert!(g.in_index().is_none());
    assert_eq!(g.stats(&memory).expect("sound").in_lists, Some(size(inn)));
    let file = Container::open(MemorySource::new(&with[..])).expect("a container");
    let counted = Container::open(MemorySource::new(&without[..])).expect("a container");
    assert_eq!(
        file.get(OUT_STATS).map(|e| e.hash),
        counted.get(OUT_STATS).map(|e| e.hash),
        "counted or transposed, the same record"
    );

    let undirected = built(&text, false);
    let g = Graph::open(MemorySource::new(&undirected[..]), &memory).expect("a graph");
    assert_eq!(
        g.stats(&memory).expect("sound").in_lists,
        Some(size(g.index()))
    );

    // The record rewritten as version 1: the same counts, the in-lists not known.
    let stats = g.stats(&memory).expect("sound");
    let lists = stats.lists.expect("a record");
    let older = AdjacencyStats::new(stats.profile.clone(), lists);
    let mut w = Writer::update(MemorySource::new(undirected.clone())).expect("a writer");
    let hash = |name| w.get(name).expect("a section").hash;
    let binding = AdjacencyStats::binding(&hash(OUT_INDEX), &hash(OUT_DATA));
    w.remove(OUT_STATS).expect("removed");
    w.add_section(
        OUT_STATS,
        Kind::ADJACENCY_STATS,
        &older.to_bytes(&binding),
        None,
    )
    .expect("added");
    w.commit().expect("a commit");
    let bytes = w.into_sink().into_inner();
    let g = Graph::open(MemorySource::new(&bytes[..]), &memory).expect("a graph");
    let read = g.stats(&memory).expect("sound");
    assert_eq!((read.lists, read.in_lists), (Some(lists), None));
    assert_eq!(read.profile, stats.profile);
}

#[test]
fn the_index_is_held_under_the_budget() {
    let bytes = built("1 2\n2 3\n", false);
    let tiny = Memory::from(std::sync::Arc::new(everygraph_core::Budget::new(16)));
    let refused = Graph::open(MemorySource::new(&bytes[..]), &tiny);
    assert!(matches!(refused, Err(OpenError::Budget(_))), "{refused:?}");
}

/// The graph file of the edge list `text`, with `provenance`.
fn built_with_provenance(text: &[u8], provenance: Provenance) -> Vec<u8> {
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
        let bytes = built_with_provenance(b"1 2\n2 3\n", provenance);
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
    let bytes = built_with_provenance(&text, Provenance::default());
    let memory = Memory::unlimited();
    let graph = Graph::open(MemorySource::new(&bytes[..]), &memory).unwrap();
    let (events, _held) = graph.events(&memory).unwrap().unwrap();
    let mut got: Vec<u64> = events.multiplicities().unwrap().collect();
    got.sort_unstable();
    // Each undirected pair is in the lists of both its nodes.
    let expected: Vec<u64> = counts.iter().flat_map(|&c| [c, c]).collect();
    assert_eq!(got, expected);
}
