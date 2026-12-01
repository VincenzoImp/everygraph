// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A graph that [`build`](crate::build) wrote, opened for reading: its out-adjacency,
//! its in-adjacency when the file holds one (a directed graph), its identifier
//! dictionary and what its provenance says (`docs/api-sketch.md` § 3.2).
//!
//! Opening reads the header, the table of contents, the small sections (each checked
//! against its hash: `everygraph_format::verify`, [`Depth::Fast`]) and the index of each
//! adjacency, which is held in memory under the budget. The data part, the statistics
//! (`docs/spec/eg-adjacency.md` § 3.3) and the dictionary's large arrays are read on
//! demand from the source.

use std::fmt;

use everygraph_core::{
    ByteSource, InsufficientBudget, Memory, MemoryKind, ReadError, Reservation, widen,
};
use everygraph_format::adjacency::{
    AdjacencyEvents, AdjacencyIndex, AdjacencyStats, DegreeProfile, FormatError, ListCounts,
    MAX_SECTION_BYTES, STATS_HEAP_BYTES,
};
use everygraph_format::container::{Container, ContainerError, Kind, Section};
use everygraph_format::verify::{Depth, verify};

use crate::build::{
    BuildError, IN_DATA, IN_EVENTS, IN_INDEX, IN_STATS, OUT_DATA, OUT_EVENTS, OUT_INDEX, OUT_STATS,
    PROVENANCE, read_section,
};
use crate::ids::{Dictionary, DictionaryError};

/// Why a graph file cannot be opened.
#[derive(Debug)]
#[non_exhaustive]
pub enum OpenError {
    /// The source failed to deliver bytes.
    Read(ReadError),
    /// The file is not a graph, or fails its quick integrity check: the section it is
    /// in (`None` for the header and the table of contents) and what is wrong.
    Corrupt {
        /// The section, if the problem is in one.
        section: Option<String>,
        /// What is wrong: one sentence, without a full stop.
        what: String,
    },
    /// The index of the out-adjacency does not fit the budget.
    Budget(InsufficientBudget),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(e) => e.fmt(f),
            Self::Corrupt {
                section: Some(s),
                what,
            } => write!(f, "{s}: {what}"),
            Self::Corrupt {
                section: None,
                what,
            } => f.write_str(what),
            Self::Budget(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for OpenError {}

fn corrupt(section: &str, what: impl fmt::Display) -> OpenError {
    OpenError::Corrupt {
        section: Some(section.to_owned()),
        what: what.to_string(),
    }
}

impl From<ContainerError> for OpenError {
    fn from(e: ContainerError) -> Self {
        match e {
            ContainerError::Read(e) => Self::Read(e),
            other => Self::Corrupt {
                section: None,
                what: other.to_string(),
            },
        }
    }
}

/// One adjacency of a graph file: its index, held in memory, and its section names.
struct Lists {
    index: AdjacencyIndex,
    _held: Reservation,
    /// Its index, data, events and statistics sections.
    names: [&'static str; 4],
}

impl Lists {
    fn open<S: ByteSource>(
        file: &Container<S>,
        names: [&'static str; 4],
        memory: &Memory,
    ) -> Result<Self, OpenError> {
        let [index_name, data, ..] = names;
        let mut held = Reservation::empty(memory, "adjacency index", MemoryKind::Anonymous);
        let bytes = read_section(file.source(), file.get(index_name), index_name, &mut held)
            .map_err(|e| match e {
                BuildError::Budget(b) => OpenError::Budget(b),
                BuildError::Container(ContainerError::Read(e)) => OpenError::Read(e),
                other => corrupt(index_name, other),
            })?;
        let index =
            AdjacencyIndex::parse(&bytes).map_err(|e: FormatError| corrupt(index_name, e))?;
        drop(bytes);
        let heap = u64::try_from(index.heap_bytes()).unwrap_or(u64::MAX);
        held.try_resize(heap).map_err(OpenError::Budget)?;
        if file.get(data).map(|e| e.len) != Some(index.data_bytes()) {
            return Err(corrupt(data, "its length is not the one its index gives"));
        }
        Ok(Self {
            index,
            _held: held,
            names,
        })
    }

    /// The statistics of this adjacency, under `memory`. A record this reader cannot
    /// use (another kind, version or length, or counted from other sections) is
    /// ignored: the section is optional, and its degree counts come from the index
    /// (`docs/spec/eg-adjacency.md` § 3.3).
    fn stats<S: ByteSource>(
        &self,
        file: &Container<S>,
        memory: &Memory,
    ) -> Result<Stats, OpenError> {
        let mut held = Reservation::empty(memory, "adjacency statistics", MemoryKind::Anonymous);
        let index = &self.index;
        let read = match file.get(self.names[3]) {
            Some(entry)
                if entry.kind == Kind::ADJACENCY_STATS && entry.len <= widen(MAX_SECTION_BYTES) =>
            {
                // Read on the stack: the heap a record read takes is the entries per
                // range the profile keeps.
                let mut buf = [0; MAX_SECTION_BYTES];
                let bytes = &mut buf[..usize::try_from(entry.len).unwrap_or(0)];
                file.source()
                    .read_at(entry.offset, bytes)
                    .map_err(OpenError::Read)?;
                held.try_grow(widen(DegreeProfile::heap_bytes_for(index.nodes())))
                    .map_err(OpenError::Budget)?;
                let hash = |name| file.get(name).map_or([0; 32], |e| e.hash);
                let binding = AdjacencyStats::binding(&hash(self.names[0]), &hash(self.names[1]));
                AdjacencyStats::parse(bytes, index, &binding)
                    .map_err(|e| corrupt(self.names[3], e))?
            }
            _ => None,
        };
        let (degrees, lists) = match read {
            Some(read) => {
                let (degrees, lists) = read.into_parts();
                (degrees, Some(lists))
            }
            None => {
                held.try_grow(widen(STATS_HEAP_BYTES))
                    .map_err(OpenError::Budget)?;
                (DegreeProfile::of(index), None)
            }
        };
        held.try_resize(widen(degrees.heap_bytes()))
            .map_err(OpenError::Budget)?;
        Ok(Stats {
            degrees,
            lists,
            held,
        })
    }
}

/// The statistics of one adjacency of a graph file ([`Graph::stats`]).
#[derive(Debug)]
#[non_exhaustive]
pub struct Stats {
    /// The degree counts: from the `.stats` section, or, for a file without one that
    /// this reader can use, counted from the index. The same either way.
    pub degrees: DegreeProfile,
    /// The loops and log-gap bits, from the `.stats` section; `None` without one.
    pub lists: Option<ListCounts>,
    /// What the budget holds for them.
    pub held: Reservation,
}

/// A graph file, open.
pub struct Graph<S> {
    file: Container<S>,
    out: Lists,
    inn: Option<Lists>,
    directed: bool,
    edges: u64,
    weight: Option<String>,
}

impl<S> fmt::Debug for Graph<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Graph")
            .field("nodes", &self.out.index.nodes())
            .field("edges", &self.edges)
            .field("directed", &self.directed)
            .finish_non_exhaustive()
    }
}

impl<S: ByteSource + Sync> Graph<S> {
    /// Opens the graph held by `source`, with the index under `memory`.
    ///
    /// # Errors
    ///
    /// [`OpenError::Corrupt`] for a file that is not a graph or fails the quick check;
    /// [`OpenError::Read`] when the source fails; [`OpenError::Budget`] when an index
    /// does not fit.
    pub fn open(source: S, memory: &Memory) -> Result<Self, OpenError> {
        let report = verify(&source, Depth::Fast, memory).map_err(OpenError::Read)?;
        if let Some(p) = report.problems.into_iter().next() {
            return Err(OpenError::Corrupt {
                section: p.section,
                what: p.what,
            });
        }
        let file = Container::open(source)?;
        let provenance = file
            .read_provenance(PROVENANCE)
            .map_err(|e| corrupt(PROVENANCE, e))?;
        let parameter = |key: &str| {
            provenance
                .parameters
                .get(key)
                .ok_or_else(|| corrupt(PROVENANCE, format!("no parameter {key}")))
        };
        let directed = parameter("directed")?
            .parse()
            .map_err(|_| corrupt(PROVENANCE, "directed is not true or false"))?;
        let edges = parameter("counts.edges")?
            .parse()
            .map_err(|_| corrupt(PROVENANCE, "counts.edges is not a count"))?;
        let out = Lists::open(&file, [OUT_INDEX, OUT_DATA, OUT_EVENTS, OUT_STATS], memory)?;
        let inn = match file.get(IN_INDEX) {
            Some(_) => Some(Lists::open(
                &file,
                [IN_INDEX, IN_DATA, IN_EVENTS, IN_STATS],
                memory,
            )?),
            None => None,
        };
        let agree = |i: &AdjacencyIndex, o: &AdjacencyIndex| {
            (i.nodes(), i.entries(), i.has_events()) == (o.nodes(), o.entries(), o.has_events())
        };
        if inn.as_ref().is_some_and(|i| !agree(&i.index, &out.index)) {
            return Err(corrupt(
                IN_INDEX,
                "its nodes, entries or events flag are not the out-adjacency's",
            ));
        }
        Ok(Self {
            file,
            out,
            inn,
            directed,
            edges,
            weight: provenance.parameters.get("weight").cloned(),
        })
    }

    /// Nodes.
    #[must_use]
    pub fn nodes(&self) -> u32 {
        self.out.index.nodes()
    }

    /// Stored edges: every event counts (`docs/api-sketch.md` § 3.2, `num_edges`).
    #[must_use]
    pub fn edges(&self) -> u64 {
        self.edges
    }

    /// Whether the graph is directed.
    #[must_use]
    pub fn directed(&self) -> bool {
        self.directed
    }

    /// The weight column declared when the graph was read, if one was.
    #[must_use]
    pub fn weight(&self) -> Option<&str> {
        self.weight.as_deref()
    }

    /// The index of the out-adjacency: the lists of an undirected graph.
    #[must_use]
    pub fn index(&self) -> &AdjacencyIndex {
        &self.out.index
    }

    /// The statistics of the out-adjacency (`docs/spec/eg-adjacency.md` § 3.3), read
    /// under `memory`: from its `.stats` section, or for a file without one that this
    /// reader can use, the degree counts from one pass over the index.
    ///
    /// # Errors
    ///
    /// [`OpenError::Corrupt`] for a version-1 record that breaks a rule;
    /// [`OpenError::Read`] when the source fails; [`OpenError::Budget`] when the counts
    /// do not fit.
    pub fn stats(&self, memory: &Memory) -> Result<Stats, OpenError> {
        self.out.stats(&self.file, memory)
    }

    /// The data part of the out-adjacency.
    ///
    /// # Errors
    ///
    /// None for a file that [`open`](Self::open) accepted; the container's error
    /// otherwise.
    pub fn data(&self) -> Result<Section<'_, S>, ContainerError> {
        self.file.section(self.out.names[1])
    }

    /// The number of events of each entry of the out-adjacency, from its `.events`
    /// section, with the reservation under `memory` of the sequence it decodes when first
    /// read (twice the section: its words and their select samples); `None` when no pair
    /// repeats, so that every entry has one event.
    ///
    /// # Errors
    ///
    /// [`OpenError::Corrupt`] for a section that is not the index's, or that is not
    /// held in memory (a map or a heap buffer); [`OpenError::Budget`] when the sequence
    /// does not fit.
    pub fn events(
        &self,
        memory: &Memory,
    ) -> Result<Option<(AdjacencyEvents<'_>, Reservation)>, OpenError> {
        self.events_of(&self.out, memory)
    }

    /// The index of the in-adjacency of a directed graph (DESIGN D6); `None` when the
    /// file does not hold one: an undirected graph, or one built without it.
    #[must_use]
    pub fn in_index(&self) -> Option<&AdjacencyIndex> {
        self.inn.as_ref().map(|l| &l.index)
    }

    /// As [`stats`](Self::stats), for the in-adjacency; `None` when the file holds no
    /// in-adjacency.
    ///
    /// # Errors
    ///
    /// As for [`stats`](Self::stats).
    pub fn in_stats(&self, memory: &Memory) -> Result<Option<Stats>, OpenError> {
        self.inn
            .as_ref()
            .map(|l| l.stats(&self.file, memory))
            .transpose()
    }

    /// The data part of the in-adjacency.
    ///
    /// # Errors
    ///
    /// [`ContainerError::NoSuchSection`] when the file holds no in-adjacency.
    pub fn in_data(&self) -> Result<Section<'_, S>, ContainerError> {
        self.file
            .section(self.inn.as_ref().map_or(IN_DATA, |l| l.names[1]))
    }

    /// As [`events`](Self::events), for the in-adjacency; `None` as well when the file
    /// holds no in-adjacency.
    ///
    /// # Errors
    ///
    /// As [`events`](Self::events).
    pub fn in_events(
        &self,
        memory: &Memory,
    ) -> Result<Option<(AdjacencyEvents<'_>, Reservation)>, OpenError> {
        self.inn
            .as_ref()
            .map_or(Ok(None), |l| self.events_of(l, memory))
    }

    fn events_of<'a>(
        &'a self,
        lists: &'a Lists,
        memory: &Memory,
    ) -> Result<Option<(AdjacencyEvents<'a>, Reservation)>, OpenError> {
        if !lists.index.has_events() {
            return Ok(None);
        }
        let name = lists.names[2];
        let entry = self
            .file
            .get(name)
            .ok_or_else(|| corrupt(name, "missing, though the index announces it"))?;
        let bytes = self
            .file
            .source()
            .slice(entry.offset..entry.offset + entry.len)
            .ok_or_else(|| corrupt(name, "not held in memory"))?;
        let held = memory
            .reserve(
                "adjacency events",
                MemoryKind::Anonymous,
                entry.len.saturating_mul(2),
            )
            .map_err(OpenError::Budget)?;
        let events = AdjacencyEvents::parse(bytes, &lists.index).map_err(|e| corrupt(name, e))?;
        Ok(Some((events, held)))
    }

    /// The identifier dictionary, whose resident part is held under `memory`.
    ///
    /// # Errors
    ///
    /// [`DictionaryError::Corrupt`] for a dictionary that does not match the adjacency;
    /// budget and read errors.
    pub fn dictionary<'a>(
        &'a self,
        memory: &'a Memory,
    ) -> Result<Dictionary<'a, Section<'a, S>>, DictionaryError> {
        let d = Dictionary::open(memory.accountant(), |name| self.file.section(name).ok())?;
        if d.len() != self.nodes() {
            return Err(DictionaryError::Corrupt(
                "the dictionary and the adjacency differ in nodes",
            ));
        }
        Ok(d)
    }

    /// The container.
    #[must_use]
    pub fn container(&self) -> &Container<S> {
        &self.file
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use everygraph_core::{MemorySource, NodeId};
    use everygraph_format::container::Provenance;

    use super::*;
    use crate::build::{self, BuildOptions, GraphOptions, Silent};
    use crate::ids::{MemoryScratch, OwnedKey};
    use crate::text::{TextOptions, TextReader};

    /// The bytes of the graph of the edge list `text`.
    fn built(text: &str, directed: bool) -> Vec<u8> {
        let reader = TextReader::open(MemorySource::new(text.as_bytes()), &TextOptions::default())
            .expect("a text edge list");
        let graph = GraphOptions {
            directed,
            ..GraphOptions::default()
        };
        let options = BuildOptions::new(graph, NonZeroUsize::MIN);
        let memory = Memory::unlimited();
        let sink = MemorySource::new(Vec::new());
        let unfinished = build::build(&reader, &options, &memory, &MemoryScratch, sink, &Silent)
            .expect("a build");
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
        assert_eq!(read.degrees.max_degree(), 299);
        assert_eq!(read.degrees, DegreeProfile::of(with.index()));
        // What the budget holds is the entries per range the profile keeps.
        assert_eq!(read.held.bytes(), read.degrees.heap_bytes() as u64);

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
        assert_eq!(counted.degrees, read.degrees);
        assert_eq!(counted_in.degrees, read_in.degrees);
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
        later[8] = 2;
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
            assert_eq!(read.degrees, DegreeProfile::of(g.index()));
            assert!(read.lists.is_none());
        }
        // The star's longest list, not the path's.
        let g = Graph::open(MemorySource::new(&files[1][..]), &memory).expect("a graph");
        assert_eq!(g.stats(&memory).expect("counted").degrees.max_degree(), 3);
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

    #[test]
    fn the_index_is_held_under_the_budget() {
        let bytes = built("1 2\n2 3\n", false);
        let tiny = Memory::from(std::sync::Arc::new(everygraph_core::Budget::new(16)));
        let refused = Graph::open(MemorySource::new(&bytes[..]), &tiny);
        assert!(matches!(refused, Err(OpenError::Budget(_))), "{refused:?}");
    }
}
