// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A graph for Python (`docs/api-sketch.md` § 3.2): a `.eg` file mapped by its stable
//! range, or the bytes of a graph built in memory. Its whole-graph algorithms are
//! planned and run with the interpreter released, in one session per graph
//! (`run::Session`). Every graph and every call holds its memory in the one ledger of
//! the process ([`root`]; ADR 0031, "Promise 2"): a graph within the budget it was
//! opened with, a call within the budget of its plan, which it claims from the root
//! before any work. Results stay in their call's budget until Python lets go of them.

use std::fs::File;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};

use arrow_array::ArrayRef;
use arrow_array::builder::{
    BinaryBuilder, FixedSizeBinaryBuilder, Int8Builder, Int16Builder, Int32Builder, Int64Builder,
    StringBuilder, UInt8Builder, UInt16Builder, UInt32Builder, UInt64Builder,
};
use arrow_schema::DataType;
use everygraph_core::ByteSource;
use everygraph_core::{
    Budget, Memory, MemoryAccountant, MemoryKind, MemoryProbe, MemorySource, NodeId,
    PROCESS_RESERVE,
};
use everygraph_engine::planner;
use everygraph_engine::run::{Call, Session};
use everygraph_format::container::Container;
use everygraph_ingest::graph::Graph as GraphFile;
use everygraph_ingest::ids::{ColumnType, Key, OwnedKey};
use everygraph_io::{FileRange, FileSource, MmapSource};
use everygraph_kernels::operation::Value;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::error::{self, Fail};
use crate::kernels::{self, Asked, Extra, Parts};
use crate::run::{Event, run};
use crate::source::Bytes;
use crate::table::{NULL, Table};

static ROOT: OnceLock<Arc<Budget>> = OnceLock::new();

/// The ledger of the process: its limit is the process budget, set by
/// [`process_budget`] when a graph or a call first needs it, and raised to any larger
/// budget given to a call or a build once it fits. It holds the process's own part of
/// the reserve once (P-21), so that no call claims it again. Its large buffers are on
/// pages of their own (`design/DECISIONS.md`, "Large buffers get pages of their own").
///
/// # Panics
///
/// If the package did not set the process budget first.
pub(crate) fn root() -> &'static Arc<Budget> {
    ROOT.get()
        .expect("the package sets the process budget first")
}

/// Sets the process budget, the first time only: `bytes` (`EVERYGRAPH_MEMORY`, which
/// the package reads and passes), or the default (P-11). Returns it.
///
/// # Errors
///
/// `InsufficientBudget` when it is less than the process's own part of the reserve:
/// every call would be refused.
#[pyfunction]
pub(crate) fn process_budget(py: Python<'_>, bytes: Option<u64>) -> PyResult<u64> {
    if let Some(root) = ROOT.get() {
        return Ok(root.limit());
    }
    let limit = bytes.unwrap_or_else(|| {
        let memory = everygraph_io::ProcMemoryProbe::new().probe().ok();
        planner::default_budget(memory)
    });
    let root = Budget::new(limit).with_pages(everygraph_io::PAGES);
    // Never released: the process holds it for as long as it runs.
    if let Err(refused) =
        root.try_reserve("the process itself", MemoryKind::Anonymous, PROCESS_RESERVE)
    {
        return Err(error::budget(&refused, limit).into_err(py));
    }
    Ok(ROOT.get_or_init(|| Arc::new(root)).limit())
}

/// A budget of `limit` bytes inside the process's ledger: a graph's, or a build's.
pub(crate) fn budget(limit: u64) -> Arc<Budget> {
    let root = root();
    Arc::new(Budget::within(root, limit, 0).expect("a budget that claims nothing is never refused"))
}

/// What a graph and its results share.
pub(crate) struct Shared {
    file: GraphFile<Bytes>,
    budget: Arc<Budget>,
    memory: Memory,
    path: Option<PathBuf>,
    /// The file, held open, and its data part for the streams of a plan; `None` for a
    /// graph in memory.
    disk: Option<(File, FileRange)>,
    ids: ColumnType,
    /// What the planner reads of the file, but whether it keeps a result and what the
    /// page cache holds.
    facts: planner::Graph,
    /// The session, lent to one call at a time.
    sessions: Sessions,
}

impl Shared {
    /// Opens the graph of `bytes` under `budget`: the file at `path`, open as `file`, or
    /// a graph in memory.
    pub(crate) fn open(
        bytes: Bytes,
        disk: Option<(PathBuf, File)>,
        budget: Arc<Budget>,
    ) -> Result<Self, Fail> {
        let path = disk.as_ref().map(|(p, _)| p.clone());
        let limit = budget.limit();
        let memory = Memory::from(Arc::clone(&budget));
        let name = path.clone().unwrap_or_else(|| PathBuf::from("(in memory)"));
        let file = GraphFile::open(bytes, &memory).map_err(|e| error::open(&name, e, limit))?;
        let ids = file
            .dictionary(&memory)
            .map_err(|e| error::dictionary(e, limit))?
            .column();
        let shown = path.as_ref().map(|p| p.display().to_string());
        let bytes = file.container().source().len();
        let mut facts = planner::Graph {
            directed: file.directed(),
            ..planner::Graph::of(file.index(), shown, bytes, file.edges())
        };
        if let Some(inn) = file.in_index() {
            facts = facts.with_in(inn);
        }
        let disk = match disk {
            Some((path, handle)) => {
                let data = file
                    .data()
                    .map_err(|e| error::open(&path, e.into(), limit))?;
                let start = data.offset();
                let range = FileRange::new(&handle, start..start + data.len())
                    .map_err(|e| Fail::Os(e, path.display().to_string()))?;
                Some((handle, range))
            }
            None => None,
        };
        Ok(Self {
            file,
            budget,
            memory,
            path,
            disk,
            ids,
            facts,
            sessions: Sessions::default(),
        })
    }

    /// The graph file.
    pub(crate) fn file(&self) -> &GraphFile<Bytes> {
        &self.file
    }

    /// The budget the graph was opened with: its indexes, the events a call counts, and
    /// what its tables derive (`sizes`).
    pub(crate) fn memory(&self) -> &Memory {
        &self.memory
    }

    /// Bytes that budget holds now: the graph's indexes, and the events a call counts.
    pub(crate) fn held(&self) -> u64 {
        self.budget.used()
    }

    /// The limit of that budget.
    pub(crate) fn budget_bytes(&self) -> u64 {
        self.budget.limit()
    }

    /// The `.eg` file, or `None` for a graph in memory.
    pub(crate) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// What the planner reads of the file.
    pub(crate) fn facts(&self) -> &planner::Graph {
        &self.facts
    }

    /// The data part in the file, which a streamed plan reads in its read mode.
    pub(crate) fn stream(&self) -> Option<&FileRange> {
        self.disk.as_ref().map(|(_, range)| range)
    }

    /// The file read again by positional reads, for the results committed after it was
    /// mapped: the same file, even if its path names another now.
    pub(crate) fn reread(&self) -> Option<FileSource> {
        let (handle, _) = self.disk.as_ref()?;
        FileSource::from_file(handle.try_clone().ok()?).ok()
    }

    /// Nodes, as a row count.
    pub(crate) fn nodes(&self) -> usize {
        self.file.nodes() as usize
    }

    /// The Arrow type of the identifiers: the type of the input column.
    pub(crate) fn id_type(&self) -> DataType {
        match self.ids {
            ColumnType::Int { bits: 8 } => DataType::Int8,
            ColumnType::Int { bits: 16 } => DataType::Int16,
            ColumnType::Int { bits: 32 } => DataType::Int32,
            ColumnType::Int { .. } => DataType::Int64,
            ColumnType::UInt { bits: 8 } => DataType::UInt8,
            ColumnType::UInt { bits: 16 } => DataType::UInt16,
            ColumnType::UInt { bits: 32 } => DataType::UInt32,
            ColumnType::UInt { .. } => DataType::UInt64,
            ColumnType::Binary => DataType::Binary,
            ColumnType::FixedBinary { width } => DataType::FixedSizeBinary(i32::from(width)),
            _ => DataType::Utf8,
        }
    }

    /// The identifiers of `ids` (dense ids; [`NULL`] is null), as an array of
    /// [`id_type`](Self::id_type), each appended as it is read back.
    pub(crate) fn keys(&self, ids: impl ExactSizeIterator<Item = u32>) -> Result<ArrayRef, String> {
        let dictionary = self
            .file
            .dictionary(&self.memory)
            .map_err(|e| e.to_string())?;
        let mut keys = ids.map(|id| match id {
            NULL => Ok(None),
            id => dictionary
                .key(NodeId::new(id))
                .map(Some)
                .map_err(|e| e.to_string()),
        });
        let narrow = || "an identifier wider than its column".to_owned();
        macro_rules! ints {
            ($builder:ty, $variant:ident) => {{
                let mut b = <$builder>::new();
                for key in &mut keys {
                    match key? {
                        Some(OwnedKey::$variant(v)) => {
                            b.append_value(v.try_into().map_err(|_| narrow())?);
                        }
                        _ => b.append_null(),
                    }
                }
                Arc::new(b.finish()) as ArrayRef
            }};
        }
        Ok(match self.id_type() {
            DataType::Int8 => ints!(Int8Builder, Int),
            DataType::Int16 => ints!(Int16Builder, Int),
            DataType::Int32 => ints!(Int32Builder, Int),
            DataType::Int64 => ints!(Int64Builder, Int),
            DataType::UInt8 => ints!(UInt8Builder, UInt),
            DataType::UInt16 => ints!(UInt16Builder, UInt),
            DataType::UInt32 => ints!(UInt32Builder, UInt),
            DataType::UInt64 => ints!(UInt64Builder, UInt),
            DataType::FixedSizeBinary(width) => {
                let mut b = FixedSizeBinaryBuilder::new(width);
                for key in &mut keys {
                    match key? {
                        Some(OwnedKey::Bytes(v)) => b.append_value(v).map_err(|e| e.to_string())?,
                        _ => b.append_null(),
                    }
                }
                Arc::new(b.finish())
            }
            DataType::Binary => {
                let mut b = BinaryBuilder::new();
                for key in &mut keys {
                    match key? {
                        Some(OwnedKey::Bytes(v)) => b.append_value(v),
                        _ => b.append_null(),
                    }
                }
                Arc::new(b.finish())
            }
            _ => {
                let mut b = StringBuilder::new();
                for key in &mut keys {
                    match key? {
                        Some(OwnedKey::Text(t)) => b.append_value(t),
                        Some(other) => b.append_value(other.to_string()),
                        None => b.append_null(),
                    }
                }
                Arc::new(b.finish())
            }
        })
    }

    /// The dense ids of `keys`, `None` for each unknown one.
    fn lookup(&self, keys: &[Bound<'_, PyAny>]) -> PyResult<Vec<Option<u32>>> {
        let dictionary = self
            .file
            .dictionary(&self.memory)
            .map_err(|e| error::dictionary(e, self.budget.limit()).into_err(keys[0].py()))?;
        keys.iter()
            .map(|key| {
                let int = if let Ok(v) = key.extract::<u64>() {
                    Some(dictionary.lookup(Key::UInt(v)))
                } else if let Ok(v) = key.extract::<i64>() {
                    Some(dictionary.lookup(Key::Int(v)))
                } else {
                    None
                };
                // An integer that a text column holds as its decimal text (`-1`).
                let found = if let Some(found) = int {
                    match found {
                        Ok(None) => dictionary.lookup(Key::Bytes(key.str()?.to_str()?.as_bytes())),
                        other => other,
                    }
                } else if let Ok(v) = key.extract::<&str>() {
                    dictionary.lookup(Key::Bytes(v.as_bytes()))
                } else {
                    dictionary.lookup(Key::Bytes(key.extract::<&[u8]>()?))
                };
                found
                    .map(|id| id.map(NodeId::get))
                    .map_err(|e| error::dictionary(e, self.budget.limit()).into_err(key.py()))
            })
            .collect()
    }
}

/// A graph.
#[pyclass(frozen, module = "everygraph._native")]
pub(crate) struct Graph(pub(crate) Arc<Shared>);

/// Opens the graph file at `path` with a budget of `memory` bytes.
#[pyfunction]
pub(crate) fn open(py: Python<'_>, path: PathBuf, memory: u64) -> PyResult<Graph> {
    let opened = py.detach(|| open_path(&path, budget(memory)));
    opened
        .map(|s| Graph(Arc::new(s)))
        .map_err(|e| e.into_err(py))
}

/// Opens the graph file at `path`, mapped by its stable range (`docs/spec/eg-container.md`
/// § 11), so that a commit by another writer never changes a mapped byte.
pub(crate) fn open_path(path: &Path, budget: Arc<Budget>) -> Result<Shared, Fail> {
    let os = |e| Fail::Os(e, path.display().to_string());
    let file = File::open(path).map_err(os)?;
    let source = FileSource::from_file(file.try_clone().map_err(os)?).map_err(os)?;
    let range = Container::open(source)
        .map_err(|e| error::open(path, e.into(), budget.limit()))?
        .stable_range();
    let map = MmapSource::from_file_range(&file, range).map_err(os)?;
    Shared::open(Bytes::File(map), Some((path.to_path_buf(), file)), budget)
}

/// A graph of the bytes `bytes`, built in memory.
pub(crate) fn in_memory(bytes: Vec<u8>, budget: Arc<Budget>) -> Result<Shared, Fail> {
    Shared::open(Bytes::Memory(MemorySource::new(bytes)), None, budget)
}

/// The session of a graph, lent to one call at a time: a call on another Python thread
/// waits for it, with the interpreter released, so that each plan counts the raw copy
/// the session holds.
pub(crate) struct Sessions {
    slot: Mutex<Option<Session>>,
    given: Condvar,
}

impl Default for Sessions {
    fn default() -> Self {
        Self {
            slot: Mutex::new(Some(Session::new())),
            given: Condvar::new(),
        }
    }
}

impl Sessions {
    /// The session, once no other call holds it.
    fn take(&self, py: Python<'_>) -> Lent<'_> {
        let session = py.detach(|| {
            let mut slot = self.slot.lock().unwrap_or_else(PoisonError::into_inner);
            loop {
                if let Some(session) = slot.take() {
                    return session;
                }
                slot = self
                    .given
                    .wait(slot)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        });
        Lent {
            sessions: self,
            session: Some(session),
        }
    }
}

/// A session lent to a call, given back when the call lets go of it.
pub(crate) struct Lent<'a> {
    sessions: &'a Sessions,
    session: Option<Session>,
}

impl std::ops::Deref for Lent<'_> {
    type Target = Session;
    fn deref(&self) -> &Session {
        self.session.as_ref().expect("lent until dropped")
    }
}

impl std::ops::DerefMut for Lent<'_> {
    fn deref_mut(&mut self) -> &mut Session {
        self.session.as_mut().expect("lent until dropped")
    }
}

impl Drop for Lent<'_> {
    fn drop(&mut self) {
        let mut slot = self
            .sessions
            .slot
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *slot = self.session.take();
        self.sessions.given.notify_one();
    }
}

/// How the package asks a call to run: the budget and its origin, the most threads and
/// their origin (`argument`, `graph`, `environment`, `default`), and whether only to plan.
#[derive(FromPyObject)]
pub(crate) struct Run(Option<u64>, String, Option<NonZeroUsize>, String, bool);

impl Shared {
    /// Plans `op` as `run` asks, sends the plan document to `on_event` (`plan`, its
    /// text), and returns the plan for a dry run, refuses one that does not fit, or runs
    /// it within its budget on its threads. Then `on_event` gets each phase as it begins
    /// (`begin`), the last as it ends (`end`), or a kept phase (`kept`), with the seconds
    /// since the start and the budget's peak. The result is the table, or `None` for a
    /// dry run, with what its `meta` gains: `plan` and `plan_text` always, and `unkept`,
    /// why a result could not be kept in the file.
    fn call<'py>(
        self: &Arc<Self>,
        py: Python<'py>,
        op: &Call,
        run_as: &Run,
        on_event: &Bound<'py, PyAny>,
    ) -> PyResult<(Option<Table>, Bound<'py, PyDict>)> {
        let Run(memory, memory_from, threads, threads_from, dry_run) = run_as;
        let asked = Asked {
            memory: memory.map(|m| (m, kernels::origin(memory_from))),
            threads: threads.map(|t| (t, kernels::origin(threads_from))),
        };
        let parts = Parts::of(self, op).map_err(|e| e.into_err(py))?;
        let mut session = self.sessions.take(py);
        let root = root();
        let plan = kernels::plan(self, op, &parts, &session, asked).map_err(|e| e.into_err(py))?;
        let document = plan.to_json();
        let info = PyDict::new(py);
        info.set_item("plan", &document)?;
        info.set_item("plan_text", plan.to_string())?;
        on_event.call1(("plan", &document, None::<u64>, 0.0, 0))?;
        if *dry_run {
            return Ok((None, info));
        }
        let elsewhere = kernels::held_elsewhere(self, &session);
        if let Some(r) = plan.refusal() {
            return Err(kernels::refused(r, elsewhere).into_err(py));
        }
        let (limit, claim) = kernels::budget_of(self, &plan, &parts, &session);
        if let Some((bytes, _)) = asked.memory {
            root.raise_to(bytes);
        }
        let budget = match Budget::within(root, limit, claim) {
            Ok(b) => Arc::new(b),
            // Another call took the memory between the plan and now.
            Err(_) => {
                let elsewhere = kernels::held_elsewhere(self, &session);
                return Err(kernels::claim_refused(&plan, claim, elsewhere).into_err(py));
            }
        };
        let last = plan.phases().last().map_or(op.name(), |p| p.name);
        let out = run(py, NonZeroUsize::MIN, &budget, on_event, |events| {
            let memory = Memory::from(Arc::clone(&budget));
            if plan.kept() {
                events.send(Event::Kept(last));
            }
            let out = kernels::execute(
                self,
                &plan,
                &parts,
                &mut session,
                (&budget, &memory),
                events,
            );
            if out.is_ok() && !plan.kept() {
                events.send(Event::End(last, 0));
            }
            out
        });
        budget.settle();
        drop(session);
        let (out, unkept) = out?.map_err(|e| e.into_err(py))?;
        if let Some(why) = unkept {
            info.set_item("unkept", why)?;
        }
        let mut table = Table::per_node(Arc::clone(self), out.columns);
        for (name, ids) in out.ids {
            table = table.with_ids(name, ids);
        }
        for (key, value) in out.extra {
            match value {
                Extra::Count(c) => info.set_item(key, c)?,
                Extra::Real(x) => info.set_item(key, x)?,
                Extra::Flag(b) => info.set_item(key, b)?,
            }
        }
        // What the plan counted outside the run's own budget: the graph's indexes and
        // events, and the session's raw copy; the reserve is not a ledger's.
        let beside = plan.ledger().saturating_sub(limit);
        info.set_item("peak_memory_bytes", budget.peak() + beside)?;
        info.set_item("cached", plan.kept())?;
        Ok((Some(table), info))
    }
}

/// What a call returns: its table (`None` for a dry run) and what its `meta` gains.
type Called<'py> = PyResult<(Option<Table>, Bound<'py, PyDict>)>;

#[pymethods]
impl Graph {
    /// Nodes.
    #[getter]
    fn num_nodes(&self) -> u32 {
        self.0.file.nodes()
    }

    /// Stored edges: every event counts.
    #[getter]
    fn num_edges(&self) -> u64 {
        self.0.file.edges()
    }

    /// Whether the graph is directed.
    #[getter]
    fn directed(&self) -> bool {
        self.0.file.directed()
    }

    /// The weight column declared when the graph was read, if one was.
    #[getter]
    fn weight_column(&self) -> Option<&str> {
        self.0.file.weight()
    }

    /// The `.eg` file, or `None` for a graph in memory.
    #[getter]
    fn file(&self) -> Option<PathBuf> {
        self.0.path.clone()
    }

    /// Where the budget's buffers come from, and whether that is `everygraph_io::PAGES`.
    #[getter]
    fn pages(&self) -> (&'static str, bool) {
        let pages = everygraph_core::MemoryAccountant::pages(self.0.budget.as_ref());
        (pages.name(), pages.name() == everygraph_io::PAGES.name())
    }

    /// Bytes of the graph: the file, or what is held in memory.
    #[getter]
    fn bytes(&self) -> u64 {
        self.0.file.container().source().len()
    }

    /// One row per node, in graph order: `node`.
    fn nodes(&self) -> Table {
        Table::per_node(Arc::clone(&self.0), Vec::new())
    }

    /// The dense ids of `keys`, `None` for an unknown one.
    fn lookup(&self, keys: Vec<Bound<'_, PyAny>>) -> PyResult<Vec<Option<u32>>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        self.0.lookup(&keys)
    }

    /// `PageRank` (`everygraph.Graph.pagerank`); `personalize` holds dense ids. `edges`
    /// counts the edges of a pair, which only a graph with repeated pairs tells apart.
    #[pyo3(signature = (damping, tol, max_iter, edges, personalize, low, run, on_event))]
    #[expect(clippy::too_many_arguments, reason = "the keywords of Graph.pagerank")]
    fn pagerank<'py>(
        &self,
        py: Python<'py>,
        damping: f64,
        tol: f64,
        max_iter: u32,
        edges: bool,
        personalize: Option<Vec<u32>>,
        low: bool,
        run: Run,
        on_event: Bound<'py, PyAny>,
    ) -> Called<'py> {
        let repeats = self.0.file.index().has_events();
        let given = [
            ("damping", Value::Real(damping)),
            ("tol", Value::Real(tol)),
            ("max_iter", Value::Count(max_iter)),
            (
                "personalize",
                personalize.map_or(Value::Unset, Value::Nodes),
            ),
            ("precision", Value::Choice(if low { "low" } else { "full" })),
            (
                "weight",
                Value::Choice(if edges && repeats { "edges" } else { "pairs" }),
            ),
        ];
        self.0
            .call(py, &called("pagerank", given)?, &run, &on_event)
    }

    /// Breadth-first search from the dense id `source` (`everygraph.Graph.bfs`).
    #[pyo3(signature = (source, direction, max_hops, run, on_event))]
    fn bfs<'py>(
        &self,
        py: Python<'py>,
        source: u32,
        direction: &str,
        max_hops: Option<u32>,
        run: Run,
        on_event: Bound<'py, PyAny>,
    ) -> Called<'py> {
        let direction = match direction {
            "in" => "in",
            "both" => "both",
            _ => "out",
        };
        let given = [
            ("source", Value::Node(source)),
            ("max_hops", max_hops.map_or(Value::Unset, Value::Count)),
            ("direction", Value::Choice(direction)),
        ];
        self.0.call(py, &called("bfs", given)?, &run, &on_event)
    }

    /// Weakly or strongly connected components (`everygraph.Graph.components`).
    fn components<'py>(
        &self,
        py: Python<'py>,
        strong: bool,
        run: Run,
        on_event: Bound<'py, PyAny>,
    ) -> Called<'py> {
        let call = called("components", [("strong", Value::Bool(strong))])?;
        self.0.call(py, &call, &run, &on_event)
    }

    /// Core numbers (`everygraph.Graph.kcore`).
    fn kcore<'py>(&self, py: Python<'py>, run: Run, on_event: Bound<'py, PyAny>) -> Called<'py> {
        self.0.call(py, &called("kcore", [])?, &run, &on_event)
    }

    /// Degrees (`everygraph.Graph.degrees`), of every node or of the dense ids `nodes`,
    /// in that order; `None` among them gives a row of nulls.
    fn degrees<'py>(
        &self,
        py: Python<'py>,
        nodes: Option<Vec<Option<u32>>>,
        run: Run,
        on_event: Bound<'py, PyAny>,
    ) -> Called<'py> {
        let (table, info) = self.0.call(py, &called("degrees", [])?, &run, &on_event)?;
        match (table, nodes) {
            (Some(table), Some(ids)) => {
                let rows: Vec<u32> = ids.into_iter().map(|id| id.unwrap_or(NULL)).collect();
                Ok((Some(table.take(&rows)?), info))
            }
            (table, _) => Ok((table, info)),
        }
    }
}

/// The call of the operation `name` with `given`: a value the package checked.
fn called<'n>(name: &str, given: impl IntoIterator<Item = (&'n str, Value)>) -> PyResult<Call> {
    everygraph_engine::call(name, given)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}
