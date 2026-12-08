// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Errors as both surfaces report them (`docs/ux-contract.md` § 6.1): what, why, the
//! ways forward on each surface, the further keys of the error document, and the state
//! things were left in; and the catalogue of the messages both surfaces give, each in
//! one place with its words on each surface: the engine's refusals among them, worded
//! from the data of their documents ([`refusal`]).

use everygraph_core::{NoDirect, SystemMemory, reserve};
use everygraph_engine::CallError;
use everygraph_engine::planner::{CannotRun, Refusal, rounded_down};
use everygraph_engine::run::Call as Operation;
use everygraph_kernels::operation::{Literal, Param, Type, Value as Arg};
use serde_json::{Map, Value, json};

use crate::render::Surface;
use crate::text::{count, counted, parse_size, rough_size, size, times, to_f64, typed};

/// One way forward (M-2, M-5): what the command line shows, the same for Python, its
/// consequence (possibly empty), and the bytes it needs when that is known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Way {
    /// An option alone, a whole command, or a phrase.
    pub command: String,
    /// The same for Python: a call, or a phrase.
    pub python: String,
    /// Its consequence.
    pub note: String,
    /// The budget it needs.
    pub needs_bytes: Option<u64>,
}

impl Way {
    /// A way that is a phrase, the same on both surfaces.
    #[must_use]
    pub fn phrase(text: &str, note: &str) -> Self {
        Self::new(text, text, note)
    }

    /// A way with its command-line and its Python forms.
    #[must_use]
    pub fn new(command: &str, python: &str, note: &str) -> Self {
        Self {
            command: command.to_owned(),
            python: python.to_owned(),
            note: note.to_owned(),
            needs_bytes: None,
        }
    }

    /// The same way, with the budget it needs.
    #[must_use]
    pub fn needs(self, bytes: u64) -> Self {
        Self {
            needs_bytes: Some(bytes),
            ..self
        }
    }

    fn document(&self) -> Value {
        let mut way = json!({"command": self.command, "python": self.python, "note": self.note});
        if let Some(bytes) = self.needs_bytes {
            way["needs_bytes"] = bytes.into();
        }
        way
    }
}

/// The last line of an error (M-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LastLine {
    /// A new file was to be made: `Nothing was written.`
    Written,
    /// An existing file was involved: `Nothing was changed.`
    Changed,
    /// What was kept, and how to continue (C-8).
    Kept(String),
}

/// An error: its class (§ 6.1), what, why, the ways forward and the further keys of its
/// document.
#[derive(Clone, Debug)]
pub struct Message {
    /// The class: `InsufficientBudget`, `InvalidInput`, ….
    pub class: &'static str,
    /// One sentence of what.
    pub headline: String,
    /// Why, a line each.
    pub why: Vec<String>,
    /// The ways forward.
    pub ways: Vec<Way>,
    /// Further keys of the document (`path`, `holds`, `needs_bytes`, …).
    pub keys: Map<String, Value>,
}

impl Message {
    /// An error of `class` that says `headline`.
    #[must_use]
    pub fn new(class: &'static str, headline: impl Into<String>) -> Self {
        Self {
            class,
            headline: headline.into(),
            why: Vec::new(),
            ways: Vec::new(),
            keys: Map::new(),
        }
    }

    /// The lines that say why.
    #[must_use]
    pub fn why(mut self, why: Vec<String>) -> Self {
        self.why = why;
        self
    }

    /// The ways forward.
    #[must_use]
    pub fn ways(mut self, ways: Vec<Way>) -> Self {
        self.ways = ways;
        self
    }

    /// A further key of the document.
    #[must_use]
    pub fn key(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.keys.insert(name.to_owned(), value.into());
        self
    }

    /// The message of a command whose budget only [`MEMORY_VARIABLE`] sets (`info`,
    /// `verify`): a way forward that types a budget types the variable.
    #[must_use]
    pub fn by_variable(mut self) -> Self {
        for way in &mut self.ways {
            if let Some(typed) = way.command.strip_prefix("--memory ") {
                way.command = format!("{MEMORY_VARIABLE}={typed}");
            }
        }
        self
    }

    /// The error document (M-5). A key given as `ways_forward` (an engine's refusal
    /// brings its own) stands for the ways.
    #[must_use]
    pub fn document(&self) -> Value {
        let mut map = Map::new();
        map.insert("schema".into(), 1.into());
        map.insert("error".into(), self.class.into());
        map.insert("message".into(), self.headline.clone().into());
        if !self.why.is_empty() {
            map.insert("why".into(), self.why.join("\n").into());
        }
        map.extend(self.keys.clone());
        let ways: Vec<Value> = self.ways.iter().map(Way::document).collect();
        map.entry("ways_forward").or_insert(ways.into());
        map.insert("changed".into(), false.into());
        Value::Object(map)
    }
}

/// A call in Python, which a way forward writes again with one argument more:
/// `g.pagerank()` gives `g.pagerank(memory="6GB")`. Empty where the command line does not
/// know the call: its ways then have no Python form.
#[derive(Clone, Debug, Default)]
pub struct Call(pub String);

impl Call {
    /// The call with the argument `kw` added.
    #[must_use]
    pub fn with(&self, kw: &str) -> String {
        match self.0.strip_suffix(')') {
            Some(head) if head.ends_with('(') => format!("{head}{kw})"),
            Some(head) => format!("{head}, {kw})"),
            None => self.0.clone(),
        }
    }
}

/// The variable that gives the process's budget (`docs/api-sketch.md` § 2.4).
pub const MEMORY_VARIABLE: &str = "EVERYGRAPH_MEMORY";

/// The least budget a way forward offers when it is not a smallest that the planner
/// counted: what a refused reservation, or the machine, says is only a bound.
const LEAST_OFFERED: u64 = 100_000_000;

/// The note of a budget that is only a bound.
const AT_LEAST: &str = "at least this; the whole run may need more";

/// A budget of `bytes` or [`LEAST_OFFERED`] as a way forward types it (`100MB`), on a
/// machine of `machine` bytes of memory in all. A budget above the machine is a usage
/// error (P-16), so it is never offered. On a machine with less than [`LEAST_OFFERED`],
/// the least offered is the reserve of the process and one thread (P-21), which every
/// budget that works holds. On a machine with less than that, the error is the phrase
/// that names the machine the budget needs.
fn offered(bytes: u64, machine: Option<u64>) -> Result<String, String> {
    let size_of = |budget: &str| parse_size(budget).unwrap_or(bytes);
    let [least, small] = [LEAST_OFFERED, reserve(1, 0, 0)].map(|floor| typed(bytes.max(floor)));
    let machine_bytes = rough_size(size_of(&least));
    [least, small]
        .into_iter()
        .find(|budget| machine.is_none_or(|m| size_of(budget) <= m))
        .ok_or_else(|| format!("a machine with at least {machine_bytes} of memory"))
}

/// A step that the budget could not hold: a reservation the ledger refused.
#[derive(Clone, Copy, Debug)]
pub struct Shortfall<'a> {
    /// What asked, as the surface names it: `The build`, `pagerank`, `pagerank()`.
    pub subject: &'a str,
    /// What the step holds.
    pub step: &'a str,
    /// Bytes the step needs.
    pub needs: u64,
    /// Bytes of the budget left when it asked.
    pub available: u64,
    /// The budget.
    pub budget: u64,
    /// The machine's memory in all, if known.
    pub machine: Option<u64>,
    /// The scratch is held in memory, so it counts against the budget (P-18).
    pub scratch_in_memory: bool,
    /// What the other graphs and calls of the process hold, of the process's budget
    /// (ADR 0031, "Promise 2").
    pub held_elsewhere: Option<(u64, u64)>,
    /// `checkpoint` when the run had started (P-22).
    pub when: Option<&'a str>,
    /// What the subject needs and why the default budget is 0, when the budget is the
    /// default and that is why it is too small ([`default_zero`]): it stands in place
    /// of the figures of `needs` and `budget`.
    pub default: Option<&'a str>,
}

/// Why the default budget is 0 on `threads` threads, on a system that states `memory`
/// (P-11, `SystemMemory::default_budget`), or `None` when it is not 0.
#[must_use]
pub fn default_zero(memory: &SystemMemory, threads: usize) -> Option<String> {
    (memory.default_budget(threads) == 0).then(|| {
        format!(
            "{} for the process's reserve on {}. The default budget is 0 B: the {} free \
             now is less than the process's reserve",
            size(reserve(threads, 0, 0)),
            counted(threads as u64, "thread", "threads"),
            rough_size(memory.available()),
        )
    })
}

/// A step that the budget cannot hold (P-13 to P-15), on `surface`; `call` is the call
/// of its ways forward in Python.
///
/// A refused reservation does not give the smallest budget that would work: only that
/// it is more than what was spent before this step and this step's need. So the
/// document's `smallest_budget_bytes` is `null`, and the way forward says "at least".
#[must_use]
pub fn budget(surface: Surface, s: &Shortfall<'_>, call: &Call) -> Message {
    let at_least = s.budget.saturating_sub(s.available).saturating_add(s.needs);
    let mut ways = Vec::new();
    if s.scratch_in_memory {
        let note = "scratch on a disk, not in memory";
        ways.push(Way::new(
            "--temp-dir DIR",
            &call.with("temp_dir=\"DIR\""),
            note,
        ));
    }
    ways.push(match offered(at_least, s.machine) {
        Ok(budget) => {
            let python = call.with(&format!("memory=\"{budget}\""));
            Way::new(&format!("--memory {budget}"), &python, AT_LEAST).needs(at_least)
        }
        Err(machine) => Way::phrase(&machine, ""),
    });
    let held = held_elsewhere(s.held_elsewhere);
    let (headline, why) = match surface {
        Surface::Command => (
            "Not enough memory for this step.".to_owned(),
            {
                // At a default that says why it is too small, the reason stands in
                // the sentence, with the one figure P-11's rule uses (E11 of
                // `design/preview/explain.md`).
                let (needs, budget) = match s.default {
                    Some(why) => (format!("{} needs {why}.", s.subject), None),
                    None => (
                        format!("{} needs {} for {}.", s.subject, size(s.needs), s.step),
                        Some(format!(
                            "The budget is {}, and {} of it was left.",
                            size(s.budget),
                            size(s.available)
                        )),
                    ),
                };
                [Some(needs), budget, held]
            }
            .into_iter()
            .flatten()
            .collect(),
        ),
        Surface::Python => {
            let left = format!(
                "{} of the budget was left when it was asked for.",
                size(s.available)
            );
            (
                format!(
                    "{} needs {} for {}; the budget is {}.",
                    s.subject,
                    size(s.needs),
                    s.step,
                    size(s.budget)
                ),
                vec![
                    [Some(left), held]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" "),
                ],
            )
        }
    };
    let mut message = Message::new("InsufficientBudget", headline)
        .why(why)
        .ways(ways)
        .key("step", s.step)
        .key("needs_bytes", s.needs)
        .key("budget_bytes", s.budget)
        .key("smallest_budget_bytes", Value::Null);
    if let Some(when) = s.when {
        message = message.key("when", when);
    }
    message
}

/// A budget larger than the machine's memory in all (P-16), given as `given`
/// (`--memory 80GB`, `memory='80GB'`, `EVERYGRAPH_MEMORY=80GB`): a usage error before
/// any plan.
#[must_use]
pub fn budget_above_machine(
    given: &str,
    bytes: u64,
    total: u64,
    free: u64,
    default: u64,
) -> Message {
    Message::new(
        "UsageError",
        "The memory budget is more than this machine has.",
    )
    .why(vec![format!(
        "{given} asks for {}; this machine has {} of memory in all.",
        size(bytes),
        rough_size(total)
    )])
    .ways(vec![
        free_now(free, total),
        Way::new(
            "leave out --memory",
            "leave out memory=",
            &format!("the default: {} now", size(default)),
        ),
    ])
}

/// The way of P-16 that types what is free now, on a machine of `total` bytes with
/// `free` of them free: `free` rounded down, so that it is never more than is free.
/// With less free than the reserve of the process and one thread (P-21), which every
/// budget that works holds, the way is the least budget offered ([`offered`]), and says
/// that it is a lower bound.
fn free_now(free: u64, total: u64) -> Way {
    let memory = |budget: &str, note: &str| {
        let python = format!("memory=\"{budget}\"");
        Way::new(&format!("--memory {budget}"), &python, note)
    };
    let within = rounded_down(free);
    if within >= reserve(1, 0, 0) {
        return memory(&typed(within), "what is free now");
    }
    match offered(0, Some(total)) {
        Ok(budget) => memory(&budget, AT_LEAST),
        Err(machine) => Way::phrase(&machine, ""),
    }
}

/// A file in the way of an output (M-5): a graph file (`ours`), or another file.
#[must_use]
pub fn output_exists(path: &str, ours: bool, call: &Call) -> Message {
    let (holds, key, replace) = if ours {
        (
            "holds another graph",
            "other graph",
            "replace the other graph",
        )
    } else {
        (
            "was not written by Everygraph",
            "not ours",
            "replace the file",
        )
    };
    Message::new("OutputExists", format!("{path} exists and {holds}."))
        .key("path", path)
        .key("holds", key)
        .ways(vec![
            Way::new(
                "--out FILE",
                &call.with("out=\"FILE\""),
                "write the graph under another name",
            ),
            Way::new("--overwrite", &call.with("overwrite=True"), replace),
        ])
}

/// A graph file that is damaged, in `section` when that is known.
#[must_use]
pub fn corrupt(path: &str, what: &str, section: Option<&str>) -> Message {
    let verify = format!("everygraph verify {path}");
    Message::new("CorruptFile", format!("{path} is damaged: {what}."))
        .key("path", path)
        .key("section", section)
        .ways(vec![Way::new(&verify, &verify, "what is damaged")])
}

/// One invalid row of an input (§ 6.1).
#[derive(Clone, Debug)]
pub struct Problem {
    /// Its line, from 1.
    pub line: u64,
    /// What is wrong.
    pub problem: String,
    /// The column it is in, when one.
    pub column: Option<String>,
    /// The start of the line.
    pub excerpt: String,
}

/// The two forms of "run the same command again", after `what`.
fn again(what: &str) -> Way {
    Way::new(
        &format!("{what}, then run the same command again"),
        &format!("{what}, then run the same call again"),
        "",
    )
}

/// An input with invalid rows (M-6): each problem at its line, how many there are and
/// how many lines were checked.
#[must_use]
pub fn invalid_rows(file: &str, problems: &[Problem], invalid: u64, lines: u64) -> Message {
    let mut why = Vec::new();
    for p in problems {
        why.push(format!("{file}:{:<12}{}", p.line, p.problem));
        why.push(format!("  {}", p.excerpt));
    }
    let shown = u64::try_from(problems.len()).unwrap_or(u64::MAX);
    if invalid > shown {
        why.push(format!("and {} more", count(invalid - shown)));
    }
    why.push(format!(
        "The whole file was checked: {}, {} of them invalid.",
        counted(lines, "line", "lines"),
        count(invalid)
    ));
    let (what, fix) = match invalid {
        1 => (
            "1 line is not a valid row".to_owned(),
            "correct that line".to_owned(),
        ),
        n => (
            format!("{n} lines are not valid rows"),
            format!("correct those {} lines", count(n)),
        ),
    };
    let problems: Vec<Value> = problems
        .iter()
        .map(|p| {
            json!({"file": file, "line": p.line, "problem": p.problem, "column": p.column,
                   "excerpt": p.excerpt})
        })
        .collect();
    Message::new("InvalidInput", format!("Cannot read {file}: {what}."))
        .why(why)
        .key("problems", problems)
        .key("invalid_rows", invalid)
        .key("rows_checked", lines)
        .ways(vec![again(&fix)])
}

/// An input that changed while it was read.
#[must_use]
pub fn changed(file: &str) -> Message {
    Message::new("InvalidInput", format!("{file} changed while it was read.")).ways(vec![Way::new(
        "run the same command again once the file is complete",
        "run the same call again once the file is complete",
        "",
    )])
}

/// Identifiers that do not fit the kind of the others: the first `examples`, of
/// `count` in all; `call` is the read in Python.
#[must_use]
pub fn invalid_keys(file: &str, examples: &[String], count: u64, call: &Call) -> Message {
    let mut why: Vec<String> = examples
        .iter()
        .map(|k| format!("{k} does not fit the kind of the other identifiers"))
        .collect();
    why.push(format!(
        "{} in all.",
        counted(count, "identifier", "identifiers")
    ));
    Message::new(
        "InvalidInput",
        format!("Cannot read {file}: some identifiers do not fit their column."),
    )
    .why(why)
    .key("column", "source and target")
    .key("invalid_rows", count)
    .ways(vec![Way::new(
        "--ids string",
        &call.with("ids=\"string\""),
        "read every identifier as text",
    )])
}

/// Two stored columns of one name: a weight column named as one of the columns that
/// `--duplicates sum` stores, or one column read as the weight and the time.
#[must_use]
pub fn column_clash(file: &str, name: &str, call: &Call) -> Message {
    Message::new(
        "InvalidInput",
        format!("Cannot read {file}: two stored columns would be named {name}."),
    )
    .why(vec![
        "With --duplicates sum the graph stores edges, first and last; a weight column of \
         one of these names, or one column read as the weight and the time, would take the \
         same name."
            .to_owned(),
    ])
    .key("column", name)
    .ways(vec![
        Way::phrase("rename the column in the header", ""),
        Way::new(
            "--duplicates events",
            &call.with("duplicates=\"events\""),
            "keep each row as an event",
        ),
    ])
}

/// The result of an operation could not be kept in its graph file `file`, for `why`:
/// what the warning says, and what happens now, on `surface` (§ 6.2).
#[must_use]
pub fn unkept(surface: Surface, file: &str, why: &str) -> (String, &'static str) {
    match surface {
        Surface::Command => (
            format!("The result could not be kept in {file}."),
            "It is in the output, and is computed again next time.",
        ),
        Surface::Python => (
            format!("The result could not be kept in {file}: {why}."),
            "It is returned, and is computed again next time.",
        ),
    }
}

/// The class of an error document, as one of the classes of § 6.1.
fn class(name: &str) -> &'static str {
    const CLASSES: [&str; 11] = [
        "InsufficientBudget",
        "InsufficientDisk",
        "InvalidInput",
        "InvalidExpression",
        "UnknownNode",
        "Unsupported",
        "OutputExists",
        "CorruptFile",
        "IoError",
        "UsageError",
        "EverygraphError",
    ];
    CLASSES
        .into_iter()
        .find(|&c| c == name)
        .unwrap_or("EverygraphError")
}

/// `reason` as a sentence: its first letter capitalized, and a full stop.
fn sentence(reason: &str) -> String {
    let mut chars = reason.chars();
    let first = chars.next().map(|c| c.to_uppercase().collect::<String>());
    format!("{}{}.", first.unwrap_or_default(), chars.as_str())
}

/// The name of `operation` as `surface` writes it: `pagerank`, `pagerank()`.
fn named(surface: Surface, operation: &str) -> String {
    match surface {
        Surface::Command => operation.to_owned(),
        Surface::Python => format!("{operation}()"),
    }
}

/// An operation that `graph` cannot run, for `reason`, with its `ways` forward.
#[must_use]
pub fn unsupported(
    surface: Surface,
    operation: &str,
    graph: &str,
    reason: &str,
    ways: Vec<Way>,
) -> Message {
    let headline = format!("{} cannot be done on {graph}.", named(surface, operation));
    Message::new("Unsupported", headline)
        .why(vec![sentence(reason)])
        .key("operation", operation)
        .key("reason", reason)
        .ways(ways)
}

/// A weight column that `operation` cannot read yet on `graph`: the column `column`,
/// named or declared by the graph; `call` is the call in Python.
#[must_use]
pub fn weight_unsupported(
    surface: Surface,
    operation: &str,
    graph: &str,
    column: &str,
    call: &Call,
) -> Message {
    let reason = format!("the operations do not read weight columns yet, and {column} is one");
    let ways = vec![Way::new(
        "--no-weight",
        &call.with("weight=False"),
        "every connected pair counts 1",
    )];
    unsupported(surface, operation, graph, &reason, ways)
}

/// The call that a refusal's ways forward write again, in Python.
#[derive(Clone, Copy, Debug)]
pub enum PythonCall<'a> {
    /// An operation: its ways name the parameters every call gives and the flags it
    /// sets (`g.bfs(source, memory="6GB")`).
    Call(&'a Operation),
    /// A read, as it was asked in Python: `eg.read("edges.csv")`.
    Read(&'a str),
}

impl PythonCall<'_> {
    /// How its Python call starts, before the keyword a way adds: `g.pagerank(`,
    /// `g.bfs(source, `, `eg.read("edges.csv", `.
    fn prefix(self) -> String {
        match self {
            Self::Call(call) => {
                let mut text = format!("g.{}(", call.name());
                for given in python(call, &[]) {
                    text.push_str(&given);
                    text.push_str(", ");
                }
                text
            }
            Self::Read(read) => format!("{}, ", read.trim_end_matches(')')),
        }
    }
}

/// The keyword of a Python call that sets the flag `p` to `value`, against its default:
/// `name=True`, or `name=False` for a flag on by default.
fn sets(p: &Param, value: &Arg) -> Option<String> {
    let on = p.default == Some(Literal::Bool(true));
    match value {
        Arg::Bool(b) if p.ty == Type::Bool && *b != on => {
            Some(format!("{}={}", p.name, if *b { "True" } else { "False" }))
        }
        _ => None,
    }
}

/// What the Python call of `call` gives before its keywords, but the parameters `left`
/// names: the entry's flag, the parameters every call gives, by name, and the flags it
/// sets.
fn python(call: &Operation, left: &[&str]) -> Vec<String> {
    let mut given = Vec::new();
    if let Some(flag) = call.entry().flag.filter(|f| !left.contains(f)) {
        given.push(format!("{flag}=True"));
    }
    for (p, value) in call.args().iter() {
        if left.contains(&p.name) {
            continue;
        }
        if p.default.is_none() {
            given.push(p.name.to_owned());
        } else {
            given.extend(sets(p, value));
        }
    }
    given
}

/// The error document of the engine's refusal `r` (§ 6.1), with its words, for a call
/// asked as `asked`.
///
/// # Panics
///
/// Never: the engine's error document is JSON.
#[must_use]
pub fn refused_document(r: &Refusal, asked: PythonCall<'_>) -> Value {
    let document = serde_json::from_str(&r.to_json()).expect("a refusal document is JSON");
    refusal(&document, asked)
}

/// The error document of a refusal, from the engine's (`Refusal::to_json`), for a call
/// asked as `asked`: its `message`, its `why`, its `ways_forward`, and the `reason` of
/// an operation that cannot run, written from its `cause` and its figures.
#[must_use]
pub fn refusal(engine: &Value, asked: PythonCall<'_>) -> Value {
    let (message, why) = words(engine);
    let ways: Vec<Value> = array(&engine["cause"]["ways"])
        .iter()
        .map(|w| way(w, asked).document())
        .collect();
    let mut out = Map::new();
    for (key, value) in engine.as_object().into_iter().flatten() {
        if key == "changed" {
            out.insert("ways_forward".into(), ways.clone().into());
        }
        out.insert(key.clone(), value.clone());
        match key.as_str() {
            "error" => {
                out.insert("message".into(), message.clone().into());
                out.insert("why".into(), why.clone().into());
            }
            "operation" if engine.get("reason").is_none() => {
                out.insert("reason".into(), why.clone().into());
            }
            _ => {}
        }
    }
    Value::Object(out)
}

fn array(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn figure(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

/// The words of `n` threads: `1 thread`, `16 threads`.
fn threads(n: u64) -> String {
    counted(n, "thread", "threads")
}

/// The headline and the reason of the engine's refusal `d` (P-13, P-16, P-22, T-5).
fn words(d: &Value) -> (String, String) {
    let cause = &d["cause"];
    let operation = d["operation"]
        .as_str()
        .or(d["step"].as_str())
        .unwrap_or_default();
    match cause["code"].as_str().unwrap_or_default() {
        "budget" => {
            let counted = at_count(d);
            let headline = if counted {
                "Not enough memory to go on."
            } else {
                "Not enough memory for this step."
            };
            let (needs, budget) = needs(d);
            let mut why = match lists(d) {
                Some(lists) => format!("{}:\n{operation} {needs}.", capital(&lists)),
                None => format!("{operation} {needs}."),
            };
            match cause["named"].as_str() {
                Some("out_adjacency") => {
                    why.push_str(" The in-adjacency is counted once that is written.");
                }
                Some("identifiers") => why.push_str(" The items of each node are counted next."),
                _ => {}
            }
            match d["machine_memory_bytes"].as_u64() {
                Some(m) if cause["beyond_machine"] == true => why.push_str(&format!(
                    " The budget is {budget}, and this machine has {} of memory in all, so no \
                     budget on it is enough.",
                    size(m)
                )),
                _ => why.push_str(&format!(" The budget is {budget}.")),
            }
            if cause["on_disk"] == true && !counted {
                why.push_str(" The edges stay on disk either way.");
            }
            (headline.to_owned(), why)
        }
        "above_machine" => (
            "The memory budget is more than this machine has.".to_owned(),
            format!(
                "The budget asks for {}; this machine has {} of memory in all.",
                size(figure(&cause["asked_bytes"])),
                size(figure(&d["machine_memory_bytes"]))
            ),
        ),
        "not_kept" => (
            format!("The kept result of {operation} is not in this file."),
            "the plan was made for a kept result that the file does not hold".to_owned(),
        ),
        _ => {
            let code = cause["cannot"].as_str().unwrap_or_default();
            let reason = d["reason"].as_str().unwrap_or_else(|| because(code));
            (
                format!("{operation} cannot be done on this graph."),
                reason.to_owned(),
            )
        }
    }
}

/// Whether the refusal `d` came at a checkpoint where the run counted what it needs
/// (P-22). A refusal at a checkpoint that names the parts of what it needs counted
/// nothing: it is the plan of a sample, of a read admitted again once the plain copy of
/// its compressed input is written. It has the words of a refusal before any work, and
/// its `when` says where it came.
fn at_count(d: &Value) -> bool {
    d["when"] == "checkpoint" && d["cause"]["parts"].is_null()
}

/// What the run of the refusal `d` counted at its checkpoint, in words (E10 of
/// `design/preview/explain.md`): `the forward lists of 1,134,890 nodes hold 2,987,624
/// entries`.
fn lists(d: &Value) -> Option<String> {
    let counted = &d["cause"]["counted"];
    let lists = counted["lists"].as_str().filter(|_| at_count(d))?;
    Some(format!(
        "{lists} of {} hold {}",
        self::counted(figure(&counted["nodes"]), "node", "nodes"),
        self::counted(figure(&counted["entries"]), "entry", "entries")
    ))
}

/// `text` with its first letter in capitals.
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// What a refusal for a budget says the plan needs, after the operation's name
/// (`needs 238 MB on 16 threads: …`), and its budget, as `d` names them.
fn needs(d: &Value) -> (String, String) {
    let cause = &d["cause"];
    let (bytes, budget) = (figure(&d["needs_bytes"]), figure(&d["budget_bytes"]));
    let Some(named) = cause["named"].as_str() else {
        let words = if at_count(d) {
            format!("needs {}, now counted exactly", size(bytes))
        } else {
            format!(
                "needs {} on {}: {}",
                size(bytes),
                threads(figure(&cause["threads"])),
                parts_words(&cause["parts"], d)
            )
        };
        return (words, size(budget));
    };
    let (needs, budget) = apart(bytes, budget);
    let words = match named {
        "out_adjacency" => {
            format!("needs at least {needs} for its out-adjacency, now counted exactly")
        }
        "identifiers" => format!("works in {needs}, now its identifiers are read"),
        _ => format!("needs {needs}, now counted exactly"),
    };
    (words, budget)
}

/// What a plan's needs are made of, in the words of P-13: the per-node state with its
/// arithmetic, and the rest; or the holders the plan names, with their counts, and the
/// rest.
fn parts_words(parts: &Value, d: &Value) -> String {
    let needs = figure(&d["needs_bytes"]);
    if let Some(state) = parts["state_bytes"].as_u64() {
        let what = match parts["with"].as_str() {
            Some("raw") => "per-node state and the raw copy of the edges",
            Some("projection") => "per-node state and the edges of both directions merged",
            Some("in_lists") => "per-node state and the edges turned around",
            _ => "per-node state",
        };
        let arithmetic = &d["arithmetic"];
        let mut text = format!(
            "{} for {what} ({} nodes × {} bytes)",
            size(state),
            count(figure(&arithmetic["count"])),
            figure(&arithmetic["bytes_each"])
        );
        // The rest of what it needs: the readers' buffers, what the open graph and the
        // session hold, and the reserve.
        let rest = needs.saturating_sub(state);
        if rest > 0 {
            text.push_str(&format!(
                ", and {} for buffers and the graph's indexes",
                size(rest)
            ));
        }
        return text;
    }
    let holders = array(&parts["holders"]);
    let mut words: Vec<String> = holders
        .iter()
        .map(|h| {
            let bytes = figure(&h["bytes"]);
            let name = h["name"].as_str().unwrap_or_default();
            match h["count"].as_u64().zip(h["each_bytes"].as_u64()) {
                Some((n, each)) => format!("{} for the {name} ({})", size(bytes), times(n, each)),
                None => format!("{} for the {name}", size(bytes)),
            }
        })
        .collect();
    let named: u64 = holders.iter().map(|h| figure(&h["bytes"])).sum();
    let rest = needs.saturating_sub(named);
    if rest > 0 {
        words.push(format!("{} for the rest", size(rest)));
    }
    match words.split_last() {
        Some((last, first)) if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => words.concat(),
    }
}

/// `a` and `b` as sizes (§ 2.6), with as many more decimals as they need to read apart.
fn apart(a: u64, b: u64) -> (String, String) {
    let (mut x, mut y) = (size(a), size(b));
    let unit = [
        (1_000_000_000_000, "TB"),
        (1_000_000_000, "GB"),
        (1_000_000, "MB"),
        (1000, "kB"),
    ]
    .into_iter()
    .find(|&(scale, _)| a.max(b) >= scale);
    if let Some((scale, unit)) = unit {
        for decimals in 1..=scale.ilog10() {
            if x != y {
                break;
            }
            let decimals = usize::try_from(decimals).unwrap_or(0);
            let at = |n: u64| format!("{:.decimals$} {unit}", to_f64(n) / to_f64(scale));
            (x, y) = (at(a), at(b));
        }
    }
    (x, y)
}

/// Why an operation cannot run, for a reason of the engine's own (`cause.cannot`).
#[must_use]
pub fn because(code: &str) -> &'static str {
    match code {
        "segmented" => {
            "its state of one value per node or per entry is above 1 GiB, which this target \
             cuts into segments that the kernels do not read"
        }
        "no_bound" => "it holds state of no memory bound, which a stable operation may not do",
        "no_property" => {
            "it reads an edge property, and this version reads no edge property of a graph \
             file"
        }
        "no_raw_copy" => {
            "a raw copy needs its offsets in one segment and every list within one part, \
             which on this target hold at most 1 GiB, and this graph has more nodes or a \
             longer list"
        }
        "no_raw_in" => {
            "a raw copy holds the out-lists only, and on a directed graph this operation \
             reads the in-lists too"
        }
        "raw_streamed" => "the raw copy is decoded into memory, so it cannot be streamed",
        "no_stream_in" => {
            "the streamed regime reads the out-lists only, and on a directed graph this \
             operation reads the in-lists too"
        }
        "no_regime" => "the operation does not run in this regime",
        "no_transpose" => {
            "on a directed graph it needs the in-adjacency, which this file does not hold, \
             and building it needs its offsets and entries each in one segment"
        }
        "no_built_weights" => {
            "on a directed graph it counts the edges of each pair along the in-adjacency, \
             which this file does not hold; in-lists built from the out-lists have no events"
        }
        "lacks_in_lists" => {
            "on a directed graph it needs the in-adjacency, which these lists do not include"
        }
        "lacks_projection" => {
            "on a directed graph it reads the undirected projection, which `execute` merges"
        }
        "lacks_property" => "it reads an edge property, which these lists do not include",
        _ => "",
    }
}

/// Why a call of an operation could not be made.
#[must_use]
pub fn call_error(e: &CallError) -> String {
    match e {
        CallError::Operation(name) => format!("no operation {name}"),
        CallError::Flags(a, b) => format!("{a} and {b} select two operations: set one"),
        CallError::Args(e) => e.to_string(),
    }
}

/// Why an operation cannot run: its entry's reason, or the engine's own.
#[must_use]
pub fn cannot(c: CannotRun) -> &'static str {
    match c {
        CannotRun::Declared(u) => u.reason,
        other => because(other.code()),
    }
}

/// A way forward of the engine's refusal (`cause.ways`), worded for a call asked as
/// `asked`.
fn way(w: &Value, asked: PythonCall<'_>) -> Way {
    let change = &w["change"];
    let prefix = asked.prefix();
    let (command, python) = match change["kind"].as_str().unwrap_or_default() {
        "budget" => {
            let memory = change["memory_bytes"].as_u64().map(typed);
            let threads = change["threads"].as_u64();
            let command: Vec<String> = [
                memory.as_ref().map(|m| format!("--memory {m}")),
                threads.map(|t| format!("--threads {t}")),
            ]
            .into_iter()
            .flatten()
            .collect();
            let python: Vec<String> = [
                memory.as_ref().map(|m| format!("memory=\"{m}\"")),
                threads.map(|t| format!("threads={t}")),
            ]
            .into_iter()
            .flatten()
            .collect();
            (command.join(" "), format!("{prefix}{})", python.join(", ")))
        }
        "machine" => {
            // The figure rounded up as a budget is, written as a size (`84 GB`).
            let bytes = figure(&change["memory_bytes"]);
            let at_least = format!(
                "a machine with at least {} of memory",
                rough_size(parse_size(&typed(bytes)).unwrap_or(bytes))
            );
            (at_least.clone(), at_least)
        }
        "default" => (
            "leave out --memory".to_owned(),
            "leave out memory=".to_owned(),
        ),
        "lighter" => lighter(change, asked),
        _ => instead(&change["parameters"], asked),
    };
    let mut note = note(&w["note"]);
    if let Some(then) = then(&w["then"]) {
        note = format!("{note}; {then}");
    }
    let way = Way::new(&command, &python, &note);
    match w["needs_bytes"].as_u64() {
        Some(bytes) => way.needs(bytes),
        None => way,
    }
}

/// The way of the lighter value of a parameter (`cause.ways[].change`), for a call.
fn lighter(change: &Value, asked: PythonCall<'_>) -> (String, String) {
    if !matches!(asked, PythonCall::Call(_)) {
        return (String::new(), String::new());
    }
    let parameter = change["parameter"].as_str().unwrap_or_default();
    let (cli, py) = match &change["value"] {
        Value::String(c) => (c.clone(), format!("\"{c}\"")),
        x => (number(x), number(x)),
    };
    (
        format!("--{} {cli}", parameter.replace('_', "-")),
        format!("{}{parameter}={py})", asked.prefix()),
    )
}

/// The call with the parameters `set` (`cause.ways[].change.parameters`), or its flag
/// left out. The `weight` of `docs/api-sketch.md` § 2.4 is spelled as each interface
/// takes it: `--no-weight` and `weight=False` for pairs.
fn instead(set: &Value, asked: PythonCall<'_>) -> (String, String) {
    let PythonCall::Call(call) = asked else {
        return (String::new(), String::new());
    };
    let flag = call.entry().flag;
    let set = set.as_object().cloned().unwrap_or_default();
    let changed: Vec<&str> = set.keys().map(String::as_str).collect();
    let mut given = python(call, &changed);
    let mut command = Vec::new();
    for (name, value) in &set {
        let option = name.replace('_', "-");
        let (cli, py) = match value {
            Value::Bool(false) if Some(name.as_str()) == flag => {
                (format!("leave out --{option}"), None)
            }
            Value::Bool(b) => (
                if *b {
                    format!("--{option}")
                } else {
                    format!("--no-{option}")
                },
                Some(format!("{name}={}", if *b { "True" } else { "False" })),
            ),
            Value::String(c) if c == "pairs" && name == "weight" => {
                ("--no-weight".to_owned(), Some("weight=False".to_owned()))
            }
            Value::String(c) => (format!("--{option} {c}"), Some(format!("{name}=\"{c}\""))),
            Value::Null => (format!("leave out --{option}"), None),
            x => {
                let x = number(x);
                (format!("--{option} {x}"), Some(format!("{name}={x}")))
            }
        };
        command.push(cli);
        given.extend(py);
    }
    (
        command.join(" "),
        format!("g.{}({})", call.name(), given.join(", ")),
    )
}

/// A number of a document, as Rust writes it: `0.000001`, not `1e-6`.
fn number(v: &Value) -> String {
    match (v.as_u64(), v.as_i64(), v.as_f64()) {
        (Some(n), _, _) => n.to_string(),
        (None, Some(n), _) => n.to_string(),
        (None, None, Some(x)) => x.to_string(),
        _ => v.to_string(),
    }
}

/// What a way forward gives (`cause.ways[].note`).
fn note(n: &Value) -> String {
    let bytes = || size(figure(&n["bytes"]));
    let on = || threads(figure(&n["threads"]));
    match n["kind"].as_str().unwrap_or_default() {
        "free" => "what is free now".to_owned(),
        "default" => format!("the default: {} now", bytes()),
        "least" if n["threads"].is_u64() => format!("the least it needs ({})", on()),
        "least" => "the least it needs".to_owned(),
        "least_on_one" => format!("the least it needs on 1 thread is {}", bytes()),
        "least_for_all" => format!("the least for all {}", on()),
        "smallest" => {
            let mut text = "the smallest budget that works".to_owned();
            if n["counted"] == true {
                text.push_str(" for this graph");
            }
            if n["threads"].is_u64() {
                text.push_str(&format!(" ({})", on()));
            }
            text
        }
        "smallest_on_one" => format!(
            "the smallest budget that works for this graph on 1 thread is {}",
            bytes()
        ),
        "works" => format!("a budget that works for this graph ({})", on()),
        "works_on_one" => format!("on 1 thread it works in {}", bytes()),
        "for_all" => format!("the budget for all {}", on()),
        "gives" => n["words"].as_str().unwrap_or_default().to_owned(),
        _ => String::new(),
    }
}

/// What a run may still need beyond a way forward (`cause.ways[].then`).
fn then(t: &Value) -> Option<String> {
    Some(match t["kind"].as_str()? {
        "unbounded" => format!(
            "the {} need more, by the graph",
            t["holder"].as_str().unwrap_or("rest")
        ),
        "per_node" => "the per-node state needs more, by the input".to_owned(),
        "in_adjacency" => {
            "the in-adjacency is counted once the out-adjacency is written".to_owned()
        }
        "items" => "the items of each node are counted next".to_owned(),
        _ => return None,
    })
}

/// Why a plan reads its edges in its read mode (`regime.read_mode_because`).
pub(crate) fn read_because(b: &Value) -> Option<String> {
    let bytes = || size(figure(&b["bytes"]));
    let no = |why: NoDirect| why.why().to_owned();
    Some(match b["code"].as_str()? {
        "map" => "in place, through the graph file's memory map".to_owned(),
        "memory" => "in place, from memory".to_owned(),
        "forced" => "forced".to_owned(),
        "cached" => format!("the page cache holds {} of the edges", bytes()),
        "fits" => format!("the page cache can keep the edges: {} free", bytes()),
        "too_small" => format!("the page cache cannot keep the edges: {} free", bytes()),
        "platform" => no(NoDirect::Platform),
        "memory_backed" => no(NoDirect::MemoryBacked),
        "refused" => no(NoDirect::Refused),
        "unopened" => no(NoDirect::Unopened),
        _ => "the free memory is not known".to_owned(),
    })
}

/// Why the regime is what it is (P-6, `regime.because`), for a working set of `ratio`
/// times the budget, of a build when `build`.
pub(crate) fn regime_because(b: &Value, ratio: f64, build: bool) -> String {
    let rest = if build {
        "the rest of the build"
    } else {
        "the state"
    };
    match b["code"].as_str().unwrap_or_default() {
        "forced" => "forced".to_owned(),
        "no_figure" => "the system reports no memory figure".to_owned(),
        "fits" => "the graph fits the memory budget".to_owned(),
        "build_fits" => format!("the graph fits the memory budget ({ratio:.1}×)"),
        "cached" => "the page cache holds the graph".to_owned(),
        "cache_keeps" => format!(
            "the page cache can keep the graph: {} free",
            size(figure(&b["bytes"]))
        ),
        _ => match b["bytes"].as_u64() {
            Some(left) => format!(
                "the graph is {ratio:.1}× the memory budget, and {rest} leaves {} of it",
                size(left)
            ),
            None => format!("the graph is {ratio:.1}× the memory budget"),
        },
    }
}

/// What a plan's step does (`steps[].how`).
pub(crate) fn work(how: &Value) -> Option<String> {
    let calls = how["for"] == "calls";
    Some(match how["code"].as_str()? {
        "unbounded" => format!(
            "and the {}: no bound",
            how["holder"].as_str().unwrap_or_default()
        ),
        "grows" => format!(
            "up to {} more, then {} of scratch",
            size(figure(&how["more_bytes"])),
            size(figure(&how["scratch_bytes"]))
        ),
        "built" if calls => "once, kept for later calls".to_owned(),
        "built" => "once, kept for the next searches".to_owned(),
        "held" if calls => "kept from an earlier call".to_owned(),
        "held" => "kept from an earlier search".to_owned(),
        // How often the passes read the lists (P-8): the bound of an open-ended one.
        "passes" => {
            let (low, high) = (figure(&how["low"]), figure(&how["high"]));
            if high == 0 {
                "no pass".to_owned()
            } else {
                let unit = if high == 1 { "pass" } else { "passes" };
                let bound = if low == high { "" } else { "at most " };
                format!("{bound}{high} {unit}")
            }
        }
        _ => how["words"].as_str().unwrap_or_default().to_owned(),
    })
}

/// What the words of a plan's refusal are made from, beyond its document.
#[derive(Clone, Copy, Debug)]
pub struct Refused<'a> {
    /// The refusal's error document, with its words ([`refusal`]).
    pub document: &'a Value,
    /// What the other graphs and calls of the process hold, of the process's budget.
    pub held_elsewhere: Option<(u64, u64)>,
    /// The operation.
    pub operation: &'a str,
    /// The graph, as the surface names it.
    pub graph: &'a str,
}

/// A plan's refusal, on `surface`: its document, with the headline and why of
/// `surface` (story 8 of `docs/api-sketch.md` for a budget in Python).
#[must_use]
pub fn refused(surface: Surface, r: &Refused<'_>) -> Message {
    let d = r.document;
    let text = |key: &str| d[key].as_str().unwrap_or_default().to_owned();
    let mut message = Message::new(class(&text("error")), text("message")).why(vec![text("why")]);
    if let Value::Object(keys) = d {
        for (key, value) in keys {
            if !matches!(
                key.as_str(),
                "schema" | "error" | "message" | "why" | "changed"
            ) {
                message = message.key(key, value.clone());
            }
        }
    }
    match (message.class, surface) {
        ("Unsupported", _) => {
            let reason = d["reason"].as_str().unwrap_or(&text("why")).to_owned();
            let keys = std::mem::take(&mut message.keys);
            let mut out = unsupported(surface, r.operation, r.graph, &reason, Vec::new());
            for (key, value) in keys {
                out.keys.entry(key).or_insert(value);
            }
            out
        }
        ("InsufficientBudget", Surface::Python) => {
            let cause = &d["cause"];
            let machine = d["machine_memory_bytes"].as_u64();
            let counted = at_count(d);
            let lead = if let Some(lists) = lists(d) {
                format!("{}() cannot go on: {lists}, so it", r.operation)
            } else if counted {
                format!("{}() cannot go on: it", r.operation)
            } else {
                format!("{}()", r.operation)
            };
            message.headline = format!(
                "{lead} {}; the budget is {}.",
                needs(d).0,
                size(d["budget_bytes"].as_u64().unwrap_or(0))
            );
            let mut after = Vec::new();
            if let (Some(machine), true) = (machine, cause["beyond_machine"] == true) {
                after.push(format!(
                    "This machine has {} of memory in all, so no budget on it is enough.",
                    size(machine)
                ));
            }
            if cause["on_disk"] == true && !counted {
                after.push("The edges stay on disk either way.".to_owned());
            }
            if let Some(held) = held_elsewhere(r.held_elsewhere) {
                after.push(held);
            }
            message.why = if after.is_empty() {
                Vec::new()
            } else {
                vec![after.join(" ")]
            };
            message
        }
        _ => message,
    }
}

/// What the other graphs and calls of the process hold of its budget, when they hold
/// anything (ADR 0031, "Promise 2").
fn held_elsewhere(held: Option<(u64, u64)>) -> Option<String> {
    held.filter(|&(held, _)| held > 0).map(|(held, process)| {
        format!(
            "Other graphs and calls of this process hold {} of its budget of {}.",
            size(held),
            size(process)
        )
    })
}

/// The process's own reserve that its budget cannot hold (P-21), on `surface`: the
/// refusal of [`budget`] with `Everygraph` as its subject, whose budget Python sets
/// with [`MEMORY_VARIABLE`]. The reserve is exact, so the smallest budget of the
/// process is known: the reserve.
#[must_use]
pub fn process(surface: Surface, s: &Shortfall<'_>) -> Message {
    let smallest = s.budget.saturating_sub(s.available).saturating_add(s.needs);
    let mut message = budget(
        surface,
        &Shortfall {
            subject: "Everygraph",
            ..*s
        },
        &Call::default(),
    );
    for way in &mut message.ways {
        if let Some(typed) = way.command.strip_prefix("--memory ") {
            way.python = format!("{MEMORY_VARIABLE}={typed}");
        }
    }
    // What is left of the budget says nothing here: nothing was spent before. What the
    // reserve is for says why the budget must hold it (P-21). A default of 0 says its
    // reason in the sentence instead (E11 of `design/preview/explain.md`).
    if s.default.is_none() {
        let reserve = "It is the process's reserve, held once beside every call: the \
                       runtime's data, the main thread's stack and the allocator's first arena."
            .to_owned();
        match surface {
            Surface::Command => message.why.truncate(1),
            Surface::Python => message.why.clear(),
        }
        message.why.push(reserve);
    }
    message.key("smallest_budget_bytes", smallest)
}

/// The reserve of a command that does not plan (`info`, `export`, `verify`), which its
/// budget cannot hold (P-21): the process, the command's threads and the page tables of
/// its mapped file.
#[derive(Clone, Copy, Debug)]
pub struct Reserve<'a> {
    /// The reserve on the command's threads.
    pub needs: u64,
    /// The reserve on one thread.
    pub on_one: u64,
    /// The command's threads.
    pub threads: usize,
    /// The budget.
    pub budget: u64,
    /// The machine's memory in all, if known.
    pub machine: Option<u64>,
    /// Why the budget, the default, is 0 ([`default_zero`]).
    pub default: Option<&'a str>,
}

/// The refusal of a command whose budget does not hold its reserve, on the command line.
/// The command does not plan: the reserve is a lower bound, not the smallest budget that
/// works, so `smallest_budget_bytes` is null and the way says "at least". On one thread
/// the words are those of the process's own reserve ([`process`]). On more, the reserve
/// is said with its threads, and one thread is the first way forward where the machine
/// has its reserve: with its budget, or alone when the budget given holds it.
#[must_use]
pub fn below_reserve(r: &Reserve<'_>) -> Message {
    let shortfall = Shortfall {
        subject: "Everygraph",
        step: "the process itself",
        needs: r.needs,
        available: r.budget,
        budget: r.budget,
        machine: r.machine,
        scratch_in_memory: false,
        held_elsewhere: None,
        when: None,
        default: r.default,
    };
    let mut message = process(Surface::Command, &shortfall);
    if r.threads > 1 {
        let on = counted(r.threads as u64, "thread", "threads");
        message.why = vec![match r.default {
            Some(why) => format!("Everygraph needs {why}."),
            None => format!(
                "Everygraph needs {} for the process's reserve on {on}. The budget is {}.",
                size(r.needs),
                size(r.budget)
            ),
        }];
        let memory = |budget: &str, threads: &str, bytes: u64| {
            Way::new(&format!("--memory {budget}{threads}"), "", AT_LEAST).needs(bytes)
        };
        message.ways = match offered(r.on_one, r.machine) {
            Ok(_) if r.budget >= r.on_one => {
                let note = format!("the least it needs on 1 thread is {}", size(r.on_one));
                vec![Way::new("--threads 1", "", &note).needs(r.on_one)]
            }
            Ok(budget) => vec![memory(&budget, " --threads 1", r.on_one)],
            Err(machine) => vec![Way::phrase(&machine, "")],
        };
        if let (Ok(_), Ok(budget)) = (offered(r.on_one, r.machine), offered(r.needs, r.machine)) {
            message.ways.push(memory(&budget, "", r.needs));
        }
    }
    message.key("smallest_budget_bytes", Value::Null)
}

/// An identifier that is not a node of `graph`; with `of`, the number of the
/// identifiers given that are not, and of all given.
#[must_use]
pub fn unknown_node(node: &str, graph: &str, of: Option<(u64, u64)>) -> Message {
    let why = of
        .filter(|&(unknown, _)| unknown > 1)
        .map(|(unknown, given)| {
            format!(
                "{} of the {} given are not in it.",
                count(unknown),
                count(given)
            )
        });
    Message::new("UnknownNode", format!("{node} is not in {graph}."))
        .why(why.into_iter().collect())
        .key("node", node)
        .ways(vec![Way::phrase(
            "check the identifier: it is matched as the input wrote it",
            "",
        )])
}

/// A column the input does not have, or cannot have for `reason`; `header` lists the
/// columns its header has, when it has one (`design/DECISIONS.md`, "Python's words
/// where the contract gives none").
#[must_use]
pub fn unknown_column(file: &str, reason: &str, column: &str, header: Option<&str>) -> Message {
    Message::new("InvalidInput", format!("Cannot read {file}: {reason}."))
        .why(
            header
                .map(|h| format!("The header has: {h}."))
                .into_iter()
                .collect(),
        )
        .key("column", column)
        .ways(vec![match header {
            Some(_) => Way::phrase("name a column the header has", ""),
            // A file with no header is read by position.
            None => Way::phrase(
                "leave out the names: the first two columns are the source and target",
                "",
            ),
        }])
}

/// A column `column` beyond the `header` columns of the input's header, asked for by
/// position when no column was named.
#[must_use]
pub fn short_header(file: &str, reason: &str, column: &str) -> Message {
    Message::new("InvalidInput", format!("Cannot read {file}: {reason}."))
        .key("column", column)
        .ways(vec![
            Way::phrase("name the source and target columns the header has", ""),
            again("correct the file"),
        ])
}

/// An input that cannot be read for `reason`, which no other entry says.
#[must_use]
pub fn unreadable(file: &str, reason: &str) -> Message {
    Message::new("InvalidInput", format!("Cannot read {file}: {reason}."))
        .ways(vec![again("correct the file")])
}

/// Another run of the same job holds its scratch directory.
#[must_use]
pub fn busy() -> Message {
    Message::new("EverygraphError", "Another run of this job is in progress.")
        .ways(vec![again("wait for it to end")])
}

/// An error of the engine that no other class describes.
#[must_use]
pub fn internal(what: &str) -> Message {
    Message::new("EverygraphError", what).ways(vec![Way::phrase(
        "report it at https://github.com/VincenzoImp/everygraph/issues",
        "",
    )])
}
