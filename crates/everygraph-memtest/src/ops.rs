// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The operations under test, each called as the command line and the Python module call
//! it, on an [`Input`] prepared from a [`Recipe`]: the files a user would have (the edge
//! list, the graph file) and the arrays a streamed run reads from.

use std::fmt::Debug;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use everygraph_community::Mode;
use everygraph_core::{ByteSource, Memory, MemoryError};
use everygraph_engine::planner;
use everygraph_engine::run::Call;
use everygraph_format::container::{Container, Provenance, compact};
use everygraph_format::verify::{Depth, verify};
use everygraph_ingest::build::{
    BuildError, BuildOptions, GraphOptions, OUT_DATA, OUT_INDEX, Progress, Sample, Silent,
};
use everygraph_ingest::graph::{Graph, OpenError};
use everygraph_ingest::ids::{ColumnType, DictionaryError, Key, KeySource, build_dictionary};
use everygraph_ingest::native::{Job, JobScratch, Output, Spec, WriteError, write};
use everygraph_ingest::text::{Delimiter, Header, TextOptions, TextReader};
use everygraph_io::{FileSink, FileSource, MmapSource};
use everygraph_kernels::components::{self, WccOptions};
use everygraph_kernels::degrees::{self, Loop};
use everygraph_kernels::edge_map::{Compressed, Error, Plan, Settings, Source};
use everygraph_kernels::kcore;
use everygraph_kernels::operation::Value;
use everygraph_kernels::pagerank::{self, PageRank};
use everygraph_kernels::sssp::{Sssp, sssp};
use everygraph_kernels::traversal::{Bfs, bfs};

use crate::graphs::Recipe;

/// Threads of every operation, so that per-thread buffers are the same at every size.
pub const THREADS: NonZeroUsize = NonZeroUsize::new(4).unwrap();

/// An ingest on 16 threads: its blocks in flight, one per thread, are most of its
/// smallest budget.
pub const WIDE_INGEST: Op = Op::Ingest {
    threads: NonZeroUsize::new(16).unwrap(),
    directed: false,
};

/// The ingests of a directed graph, whose in-adjacency reads blocks of out-lists, one
/// per thread, after the out-adjacency is written: on [`THREADS`] and on 16 threads.
pub const DIRECTED_INGESTS: [Op; 2] = [
    Op::Ingest {
        threads: THREADS,
        directed: true,
    },
    Op::Ingest {
        threads: NonZeroUsize::new(16).unwrap(),
        directed: true,
    },
];

/// Rows per chunk of the dictionary's key source.
const KEY_CHUNK: usize = 1 << 12;

const EDGES: &str = "edges.txt";
const GRAPH: &str = "graph.eg";

/// What an operation reads: files in a directory, opened. Made outside the measurement.
#[derive(Debug)]
pub struct Input {
    /// The directory of the files.
    pub dir: PathBuf,
    /// Nodes of the graph.
    pub nodes: u32,
    text: MmapSource,
    graph: MmapSource,
    /// The graph file opened for positional reads, as Python opens it for a streamed
    /// run.
    file: Container<FileSource>,
    costs: Vec<f64>,
    lines: Vec<usize>,
}

impl Input {
    /// Writes the files of `recipe` into `dir` (made if needed) and opens them.
    ///
    /// # Panics
    ///
    /// If a file cannot be written or the graph cannot be built: the test's own setup.
    pub fn prepare(recipe: &Recipe, dir: &Path) -> Self {
        std::fs::create_dir_all(dir).expect("the input directory");
        std::fs::write(dir.join(EDGES), recipe.text()).expect("the edge list");
        let text = MmapSource::open(dir.join(EDGES)).expect("the edge list");
        let scratch = dir.join("scratch");
        std::fs::create_dir_all(&scratch).expect("the scratch directory");
        ingest_into(
            &text,
            &Memory::unlimited(),
            &scratch,
            &dir.join(GRAPH),
            (THREADS, false),
        )
        .expect("the build");
        std::fs::remove_dir(&scratch).expect("an empty scratch directory");
        Self::reopen(dir)
    }

    /// Opens the files [`prepare`](Self::prepare) wrote into `dir`.
    ///
    /// # Panics
    ///
    /// If its files cannot be read.
    pub fn reopen(dir: &Path) -> Self {
        let text = MmapSource::open(dir.join(EDGES)).expect("the edge list");
        let graph = MmapSource::open(dir.join(GRAPH)).expect("the graph file");
        let g = Graph::open(&graph, &Memory::unlimited()).expect("the graph");
        let (nodes, entries) = (g.nodes(), g.index().entries());
        drop(g);
        Self {
            dir: dir.to_path_buf(),
            nodes,
            lines: line_starts(text.as_slice().unwrap_or_default()),
            text,
            graph,
            file: FileSource::open(dir.join(GRAPH))
                .and_then(|f| Container::open(f).map_err(std::io::Error::other))
                .expect("the graph file"),
            costs: (0..entries).map(|e| 1.0 + (e % 7) as f64).collect(),
        }
    }

    /// The budget in which an operation on this input on `threads` threads has `ledger`
    /// bytes for its ledger, beside its reserve (`docs/ux-contract.md` P-21).
    #[must_use]
    pub fn budget_for(&self, ledger: u64, threads: NonZeroUsize) -> u64 {
        ledger.saturating_add(everygraph_core::reserve(
            threads.get(),
            self.graph.len(),
            ledger,
        ))
    }

    /// The ledger of an operation on this input on `threads` threads within `budget`.
    #[must_use]
    pub fn ledger_within(&self, budget: u64, threads: NonZeroUsize) -> u64 {
        everygraph_core::ledger_within(budget, threads.get(), self.graph.len())
    }

    /// Heap bytes the input holds: what a child process holds before the operation.
    #[must_use]
    pub fn heap_bytes(&self) -> u64 {
        ((self.costs.len() + self.lines.len()) * 8) as u64
    }
}

/// Where each chunk of [`KEY_CHUNK`] lines starts, and the end.
fn line_starts(text: &[u8]) -> Vec<usize> {
    let mut starts = vec![0];
    starts.extend(
        text.iter()
            .enumerate()
            .filter(|&(_, &b)| b == b'\n')
            .map(|(i, _)| i + 1)
            .skip(KEY_CHUNK - 1)
            .step_by(KEY_CHUNK)
            .filter(|&i| i < text.len()),
    );
    starts.push(text.len());
    starts
}

/// The text options of every build here: tab-separated, no header.
fn text_options() -> TextOptions {
    TextOptions {
        delimiter: Delimiter::Byte(b'\t'),
        header: Header::Absent,
        ..TextOptions::default()
    }
}

/// Builds the graph of the edge list `text` into the file `out`, as `everygraph ingest`
/// does.
fn ingest_into<S: ByteSource + Sync>(
    text: S,
    memory: &Memory,
    scratch: &Path,
    out: &Path,
    (threads, directed): (NonZeroUsize, bool),
) -> Result<(), Failure> {
    let reader = TextReader::open(text, &text_options()).map_err(other)?;
    let graph = GraphOptions {
        directed,
        ..GraphOptions::default()
    };
    let options = BuildOptions::new(graph, threads);
    // Decided at its cut as the command line decides it: planned in the budget whose
    // ledger `memory` is.
    let ledger = memory.available();
    let budget = ledger.saturating_add(everygraph_core::reserve(threads.get(), 0, ledger));
    let plan =
        ingest_plan(&reader, (threads, directed), Some(budget)).filter(|_| ledger < u64::MAX);
    let checkpoint = plan
        .as_ref()
        .map(|plan| planner::Checkpoint::new(plan, memory, &Silent));
    let progress: &dyn Progress = checkpoint.as_ref().map_or(&Silent, |c| c);
    let spec = Spec {
        operation: "memtest",
        output: out.display().to_string(),
        ..Spec::default()
    };
    let job = Job::open(scratch, &spec, &Silent).map_err(other)?;
    let provenance = Provenance {
        engine: "everygraph-memtest".into(),
        ..Provenance::default()
    };
    match write(
        &reader,
        &options,
        memory,
        job.scratch(),
        &job,
        Output::File(out),
        provenance,
        progress,
        &|| true,
    ) {
        Ok(_) => Ok(()),
        Err(WriteError::Build(e)) => Err(Failure::of(build_refused(&e), e)),
        Err(e) => Err(other(e)),
    }
}

/// The plan of an ingest of `reader` on `threads` threads, of a directed graph or not, as
/// the command line makes it on a machine whose memory is not known: in a budget of
/// `budget` bytes, or in the least it admits. `None` for an input with no sample.
fn ingest_plan<S: ByteSource + Sync>(
    reader: &TextReader<S>,
    (threads, directed): (NonZeroUsize, bool),
    budget: Option<u64>,
) -> Option<planner::BuildPlan> {
    let sample = Sample::of(reader).expect("a sample")?;
    let graph = GraphOptions {
        directed,
        ..GraphOptions::default()
    };
    let input = planner::BuildInput {
        sample,
        options: BuildOptions::new(graph, threads),
        python: String::new(),
    };
    let request = planner::Request {
        threads: Some((threads, planner::Origin::Argument)),
        memory: budget.map(|b| (b, planner::Origin::Argument)),
        ..planner::Request::default()
    };
    let unknown = planner::Machine {
        cores: threads,
        hardware_threads: threads,
        memory: None,
        storage: None,
        pages: everygraph_io::PAGES.rounding(),
    };
    planner::build(&input, &unknown, &request).ok()
}

/// Why an operation did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The budget was too small: the variant of the operation's error type that says
    /// so (DESIGN D2), written out.
    Budget(String),
    /// Any other error, written out.
    Other(String),
}

impl Failure {
    fn of(budget: bool, e: impl Debug) -> Self {
        if budget {
            Self::Budget(format!("{e:?}"))
        } else {
            Self::Other(format!("{e:?}"))
        }
    }
}

fn other(e: impl Debug) -> Failure {
    Failure::Other(format!("{e:?}"))
}

fn build_refused(e: &BuildError) -> bool {
    match e {
        BuildError::Budget(_) => true,
        BuildError::Memory(e) => memory_refused(e),
        BuildError::Dictionary(e) => matches!(e, DictionaryError::Budget(_)),
        _ => false,
    }
}

fn memory_refused(e: &MemoryError) -> bool {
    matches!(e, MemoryError::Budget(_))
}

fn kernel(e: Error) -> Failure {
    Failure::of(matches!(&e, Error::Memory(m) if memory_refused(m)), e)
}

/// The identifiers of the edge list, both ends of each row, as the dictionary reads them.
struct Keys<'a> {
    input: &'a Input,
}

impl KeySource for Keys<'_> {
    fn column(&self) -> ColumnType {
        ColumnType::Utf8
    }

    fn chunks(&self) -> usize {
        self.input.lines.len() - 1
    }

    fn read_chunk(
        &self,
        chunk: usize,
        f: &mut dyn FnMut(u64, Key<'_>) -> Result<(), DictionaryError>,
    ) -> Result<(), DictionaryError> {
        let text = self.input.text.as_slice().unwrap_or_default();
        let lines = &text[self.input.lines[chunk]..self.input.lines[chunk + 1]];
        let first = (chunk * KEY_CHUNK * 2) as u64;
        let keys = lines
            .split(|&b| b == b'\n')
            .flat_map(|line| line.split(|&b| b == b'\t'))
            .filter(|key| !key.is_empty());
        for (i, key) in keys.enumerate() {
            f(first + i as u64, Key::Bytes(key))?;
        }
        Ok(())
    }
}

/// How a kernel reads its lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regime {
    /// The compressed lists of the graph file, mapped (the in-memory mode, D11).
    Mapped,
    /// The compressed lists of the graph file, read by positional reads in windows of
    /// the smallest size (the semi-external mode).
    Streamed,
}

/// A kernel of `everygraph-kernels`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    /// `PageRank`, f64.
    PageRank,
    /// BFS from node 0, with parents.
    Bfs,
    /// BFS from node 0, hops only.
    Hops,
    /// SSSP from node 0.
    Sssp,
    /// Weakly connected components, numbered.
    Wcc,
    /// Core numbers.
    KCore,
    /// Degrees.
    Degrees,
    /// Leiden, deterministic mode.
    Leiden,
    /// Leiden, fast mode.
    LeidenFast,
}

/// An operation under test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// `everygraph ingest`: the edge list to a graph file, checked, on `threads` threads,
    /// directed or not.
    Ingest {
        /// The threads of the build and of its pool.
        threads: NonZeroUsize,
        /// Whether the graph is directed, with an in-adjacency.
        directed: bool,
    },
    /// The identifier dictionary of the edge list's keys (#34).
    Dictionary,
    /// A kernel over the graph file.
    Kernel(Kernel, Regime),
    /// `everygraph verify --deep`.
    Verify,
    /// `everygraph compact`: a copy of the graph file with its live sections.
    Compact,
}

/// Untracked heap that an operation holds today, outside the ledger, in some of its
/// phases, with the issue that removes it. The suite exempts those phases only, and
/// checks that they still hold it, so that the entry goes with the fix.
#[derive(Clone, Copy, Debug)]
pub struct Known {
    /// The operation.
    pub op: Op,
    /// The phases exempt: those whose purpose, the last reservation before them
    /// ([`untracked_by_phase`](crate::counting::untracked_by_phase)), starts with one of
    /// these.
    pub phases: &'static [&'static str],
    /// The most anonymous bytes these phases can add to the control group's peak, which
    /// cannot be split by phase.
    pub bound: u64,
    /// The most bytes the counting allocator can find beyond the ledger and the
    /// reserve's part for the heap (`untracked`, `docs/ux-contract.md` P-21).
    pub untracked: u64,
    /// Whether a budget below the declared minimum is refused only after the work has
    /// begun, instead of before it.
    pub refuses_late: bool,
    /// What is held, and the issue.
    pub why: &'static str,
}

/// The phase of an ingest that holds a fixed buffer outside the ledger: the time before
/// its first reservation (the reader's buffer for the sample of the text).
const INGEST_PHASES: &[&str] = &["(before any reservation)"];

/// The blocks being read are reserved (`build/rows.rs`, `InFlight`), and so is the
/// dictionary's read buffer (`for_each_record_chunk`, `ids/build.rs`); what the counting
/// allocator still finds in the ingest's phases is the plan's sample of the first block
/// (`Sample::of`), before any reservation ([`INGEST_PHASES`]): the block's text, its rows
/// parsed whole and a hash of each identifier, 15.7 MB on `sparse text ids` at 2^18 and
/// 2^20 nodes, where the first block is a whole 4 MiB (exploratory, PR #744, slice 2 of
/// #711). It is freed before the build begins, so the control group's anonymous memory
/// holds what the allocator keeps of it: at most 2.9 MiB beyond `reserve(4, 0, 0)` on
/// `random` at 2^22 nodes in three nightly runs (CI runs 47523423506, 47529120248,
/// 47535361279).
const INGEST_BOUND: u64 = 4 << 20;

/// What the 16-thread ingests hold beyond `reserve(16, 0, 0)`, as the counting allocator
/// finds it, until `f1-39-ingest-holds-what-it-plans` (#711) finds and reserves it:
/// at most 44.8 MiB in three nightly runs on the GitHub runners (the directed ingest on
/// `sparse text ids`, CI run 47529120248; 25.6 MiB undirected), and the figure moves with
/// the load. The worst seen and half of it again, rounded up.
const WIDE_INGEST_UNTRACKED: u64 = 64 << 20;

const INGEST_WHY: &str = "the build holds a fixed buffer outside the ledger before its first \
    reservation; a budget below the build's own estimate is refused \
    only after the first pass (plan/issues/f1-39-ingest-holds-what-it-plans.md)";

const WIDE_INGEST_WHY: &str = "as every ingest, and on 16 threads heap that grows with the \
    threads and that no reservation counts (plan/issues/f1-39-ingest-holds-what-it-plans.md)";

/// The known findings. The first entry covers every ingest that has no entry of its own.
pub const KNOWN: [Known; 3] = [
    Known {
        op: Op::Ingest {
            threads: THREADS,
            directed: false,
        },
        phases: INGEST_PHASES,
        bound: INGEST_BOUND,
        untracked: INGEST_BOUND,
        refuses_late: true,
        why: INGEST_WHY,
    },
    Known {
        op: WIDE_INGEST,
        phases: INGEST_PHASES,
        bound: INGEST_BOUND,
        untracked: WIDE_INGEST_UNTRACKED,
        refuses_late: true,
        why: WIDE_INGEST_WHY,
    },
    Known {
        op: DIRECTED_INGESTS[1],
        phases: INGEST_PHASES,
        bound: INGEST_BOUND,
        untracked: WIDE_INGEST_UNTRACKED,
        refuses_late: true,
        why: WIDE_INGEST_WHY,
    },
];

/// The known finding of `op`, if there is one: its own entry, or for an ingest the first
/// ingest's.
#[must_use]
pub fn known(op: Op) -> Option<&'static Known> {
    let ingest = |op| matches!(op, Op::Ingest { .. });
    KNOWN
        .iter()
        .find(|k| k.op == op)
        .or_else(|| KNOWN.iter().find(|k| ingest(k.op) && ingest(op)))
}

/// Every operation, each kernel in both regimes.
pub const OPS: [Op; 21] = {
    use Kernel::{Bfs, Degrees, Hops, KCore, Leiden, LeidenFast, PageRank, Sssp, Wcc};
    use Regime::{Mapped, Streamed};
    [
        Op::Ingest {
            threads: THREADS,
            directed: false,
        },
        Op::Dictionary,
        Op::Kernel(PageRank, Mapped),
        Op::Kernel(Bfs, Mapped),
        Op::Kernel(Hops, Mapped),
        Op::Kernel(Sssp, Mapped),
        Op::Kernel(Wcc, Mapped),
        Op::Kernel(KCore, Mapped),
        Op::Kernel(Degrees, Mapped),
        Op::Kernel(Leiden, Mapped),
        Op::Kernel(LeidenFast, Mapped),
        Op::Kernel(PageRank, Streamed),
        Op::Kernel(Bfs, Streamed),
        Op::Kernel(Hops, Streamed),
        Op::Kernel(Sssp, Streamed),
        Op::Kernel(Wcc, Streamed),
        Op::Kernel(KCore, Streamed),
        Op::Kernel(Degrees, Streamed),
        Op::Kernel(Leiden, Streamed),
        Op::Verify,
        Op::Compact,
    ]
};

impl Op {
    /// A name for reports and for the command line of a child process.
    #[must_use]
    pub fn name(self) -> String {
        match self {
            Self::Ingest { threads, directed } => {
                let mut name = String::from("ingest");
                if directed {
                    name.push_str("/directed");
                }
                if threads != THREADS {
                    name.push_str(&format!("/{threads}-threads"));
                }
                name
            }
            Self::Kernel(k, r) => format!("{k:?}/{r:?}").to_lowercase(),
            other => format!("{other:?}").to_lowercase(),
        }
    }

    /// The operation of [`name`](Self::name).
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        OPS.into_iter()
            .chain([WIDE_INGEST])
            .chain(DIRECTED_INGESTS)
            .find(|op| op.name() == name)
    }

    /// The threads the operation runs on.
    #[must_use]
    pub const fn threads(self) -> NonZeroUsize {
        match self {
            Self::Ingest { threads, .. } => threads,
            _ => THREADS,
        }
    }

    /// The smallest budget the engine declares for the operation on `input` before it
    /// runs, below which it refuses before any work, in the ledger: the least of the
    /// build's plan (`everygraph_engine::planner::build`) for an ingest, and the planner's
    /// (`everygraph_engine::planner`) for a kernel that `run` has, on the mapped graph
    /// file of an undirected graph. `None` where nothing is declared yet.
    ///
    /// # Panics
    ///
    /// If the edge list cannot be read.
    #[must_use]
    pub fn declared_minimum(self, input: &Input) -> Option<u64> {
        match self {
            Self::Ingest { threads, directed } => {
                let reader = TextReader::open(&input.text, &text_options()).expect("the edge list");
                // The least of the plan, in the ledger: its budget less the reserve.
                let least = ingest_plan(&reader, (threads, directed), None)?.peak_bytes();
                Some(everygraph_core::ledger_within(least, threads.get(), 0))
            }
            Self::Kernel(kernel, Regime::Mapped) => kernel.planned_minimum(input),
            _ => None,
        }
    }

    /// Whether the operation takes a budget. One that does not is still checked: all
    /// its heap is untracked, which must stay bounded.
    #[must_use]
    pub const fn budgeted(self) -> bool {
        !matches!(self, Self::Compact)
    }

    /// Runs the operation on `input` within `memory`, with `scratch` (an empty
    /// directory) for its files. A file it leaves there is a leak.
    ///
    /// # Errors
    ///
    /// The operation's error: [`Failure::Budget`] for the error that says the budget is
    /// too small, and for a report of `verify` that leaves a check undone for want of
    /// memory.
    pub fn run(self, input: &Input, memory: &Memory, scratch: &Path) -> Result<(), Failure> {
        match self {
            Self::Ingest { threads, directed } => {
                let out = scratch.join(GRAPH);
                let built = ingest_into(&input.text, memory, scratch, &out, (threads, directed));
                let _ = std::fs::remove_file(out);
                built
            }
            Self::Dictionary => {
                let options = everygraph_ingest::ids::BuildOptions::default();
                let job = JobScratch::create(scratch, "dictionary").map_err(other)?;
                match build_dictionary(&Keys { input }, &options, memory.accountant(), &job) {
                    Ok(built) if !built.dictionary.is_empty() => Ok(()),
                    Ok(built) => Err(other(format!("no keys, {} invalid", built.invalid.count))),
                    Err(e) => Err(Failure::of(matches!(e, DictionaryError::Budget(_)), e)),
                }
            }
            Self::Kernel(kernel, Regime::Mapped) => {
                let g = Graph::open(&input.graph, memory)
                    .map_err(|e| Failure::of(matches!(e, OpenError::Budget(_)), e))?;
                // Planned, as `run::execute` is: a budget below the plan's peak is
                // refused before any work. The budget is what is left, what the open
                // file holds, and the reserve, which the ledger leaves out.
                let held = u64::try_from(g.index().heap_bytes()).unwrap_or(u64::MAX);
                let budget = input.budget_for(memory.available().saturating_add(held), THREADS);
                if let Some(r) = kernel
                    .plan(&g, input, budget, 0)
                    .and_then(|p| p.refusal().cloned())
                {
                    return Err(Failure::Budget(r.why));
                }
                let data = g.data().map_err(other)?;
                let lists = Compressed::mapped(g.index(), &data).map_err(other)?;
                kernel.run(&lists, input, memory)
            }
            Self::Kernel(kernel, Regime::Streamed) => {
                // As `run::execute` streams: the index of the mapped file, the data part
                // by positional reads of the file.
                let g = Graph::open(&input.graph, memory)
                    .map_err(|e| Failure::of(matches!(e, OpenError::Budget(_)), e))?;
                let data = input.file.section(OUT_DATA).map_err(other)?;
                let lists = Compressed::streamed(g.index(), &data, 0).map_err(other)?;
                kernel.run(&lists, input, memory)
            }
            Self::Verify => {
                let report = verify(&input.graph, Depth::Deep, memory).map_err(other)?;
                if !report.is_intact() {
                    Err(other(report.problems))
                } else if report.unchecked.is_empty() {
                    Ok(())
                } else {
                    let short = |u: &String| u.contains("not enough memory");
                    Err(Failure::of(
                        report.unchecked.iter().all(short),
                        report.unchecked,
                    ))
                }
            }
            Self::Compact => {
                let from = Container::open(&input.graph).map_err(other)?;
                let out = scratch.join(GRAPH);
                let sink = FileSink::create(&out).map_err(other)?;
                let done = compact(&from, sink).map(drop).map_err(other);
                let _ = std::fs::remove_file(out);
                done
            }
        }
    }
}

impl Kernel {
    /// The operation of `run` this kernel is, as [`Kernel::run`] calls it.
    fn operation(self) -> Option<Call> {
        let (name, given) = match self {
            Self::PageRank => ("pagerank", None),
            Self::Bfs => ("bfs", Some(("source", Value::Node(0)))),
            Self::Wcc => ("components", None),
            Self::KCore => ("kcore", None),
            Self::Degrees => ("degrees", None),
            Self::Leiden => ("communities", None),
            Self::LeidenFast => ("communities", Some(("deterministic", Value::Bool(false)))),
            Self::Hops | Self::Sssp => return None,
        };
        everygraph_engine::call(name, given).ok()
    }

    /// The planner's smallest ledger for this kernel on [`THREADS`] threads, with the
    /// opening of the graph file: what [`Op::run`] does in the mapped regime. The
    /// reserve is left out, as the tests' ledgers leave it out.
    fn planned_minimum(self, input: &Input) -> Option<u64> {
        let g = Graph::open(&input.graph, &Memory::unlimited()).ok()?;
        let opened = g.container().get(OUT_INDEX)?.len.saturating_mul(3);
        self.plan(&g, input, u64::MAX >> 2, opened)
            .map(|p| p.peak_bytes() - p.reserve())
    }

    /// The plan of this kernel on the open graph `g` of `input` within `budget`, the file
    /// having needed `opened` bytes to open; `None` where the planner has no such
    /// operation, or for a directed graph, whose lists `run` reads otherwise.
    fn plan(
        self,
        g: &Graph<&MmapSource>,
        input: &Input,
        budget: u64,
        opened: u64,
    ) -> Option<planner::Plan> {
        let op = self.operation()?;
        if g.directed() {
            return None;
        }
        let stats = g.stats(&Memory::unlimited()).ok()?;
        let mut facts = planner::Graph::of(
            g.index(),
            &stats.profile,
            None,
            input.graph.len(),
            g.edges(),
        );
        facts.opened = opened;
        let machine = planner::Machine {
            cores: THREADS,
            hardware_threads: THREADS,
            memory: None,
            storage: None,
            pages: everygraph_io::PAGES.rounding(),
        };
        let request = planner::Request {
            memory: Some((budget, planner::Origin::Argument)),
            force: planner::Force {
                threads: Some(THREADS),
                ..planner::Force::default()
            },
            ..planner::Request::default()
        };
        planner::plan(&op, &facts, &machine, &request).ok()
    }

    /// Runs the kernel on `lists`.
    fn run<S: Source>(self, lists: &S, input: &Input, memory: &Memory) -> Result<(), Failure> {
        let settings = Settings::default();
        if let Self::Leiden | Self::LeidenFast = self {
            let options = everygraph_community::Options {
                mode: if self == Self::Leiden {
                    Mode::Deterministic
                } else {
                    Mode::Fast
                },
                ..everygraph_community::Options::default()
            };
            return everygraph_community::leiden(lists, memory, settings, &options)
                .map(drop)
                .map_err(kernel);
        }
        Plan::with(lists, memory, settings, |plan| match self {
            Self::PageRank => {
                let strength = pagerank::strength(&plan, None, false, memory)?;
                let s = strength.as_slice().ok_or(Error::Invalid("one segment"))?;
                let graph = pagerank::Graph {
                    lists: &plan,
                    weights: None,
                    directed: false,
                };
                pagerank::pagerank::<_, f64>(&graph, s, &PageRank::default(), memory).map(drop)
            }
            Self::Bfs => {
                let p = Bfs {
                    max_hops: None,
                    parents: true,
                };
                bfs(&plan, Some(&plan), 0, &p, memory).map(drop)
            }
            Self::Hops => bfs(&plan, Some(&plan), 0, &Bfs::default(), memory).map(drop),
            Self::Sssp => sssp(&plan, &input.costs, 0, &Sssp::default(), memory).map(drop),
            Self::Wcc => {
                let options = WccOptions {
                    symmetric: true,
                    sample: true,
                };
                let labels = components::wcc(&plan, memory, options)?;
                let numbered = components::number(&labels, memory)?;
                drop((labels, numbered));
                Ok(())
            }
            Self::KCore => kcore::kcore(&plan, memory).map(drop),
            Self::Degrees => degrees::degrees(&plan, memory, Loop::Twice).map(drop),
            Self::Leiden | Self::LeidenFast => Err(Error::Invalid("Leiden runs without a plan")),
        })
        .map_err(kernel)
    }
}
