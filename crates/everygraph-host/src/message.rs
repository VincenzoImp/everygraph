// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Errors as both surfaces report them (`docs/ux-contract.md` § 6.1): what, why, the
//! ways forward on each surface, the further keys of the error document, and the state
//! things were left in; and the catalogue of the messages both surfaces give, each in
//! one place with its words on each surface.

use everygraph_core::{SystemMemory, reserve};
use serde_json::{Map, Value, json};

use crate::render::Surface;
use crate::text::{count, counted, parse_size, rough_size, size, typed};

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
pub enum Left {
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
    // A budget is offered as it is typed, and only within the machine: one above it is
    // a usage error (P-16).
    let budget = typed(at_least);
    let typed_bytes = parse_size(&budget).unwrap_or(at_least);
    if s.machine.is_none_or(|m| typed_bytes <= m) {
        let python = call.with(&format!("memory=\"{budget}\""));
        let note = "at least this; the whole run may need more";
        ways.push(Way::new(&format!("--memory {budget}"), &python, note).needs(at_least));
    } else {
        let phrase = format!(
            "a machine with at least {} of memory",
            rough_size(typed_bytes)
        );
        ways.push(Way::phrase(&phrase, ""));
    }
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
        Way::new(
            &format!("--memory {}", typed(free)),
            &format!("memory=\"{}\"", typed(free)),
            "what is free now",
        ),
        Way::new(
            "leave out --memory",
            "leave out memory=",
            &format!("the default: {} now", size(default)),
        ),
    ])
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

/// What the words of a plan's refusal are made from, beyond its document.
#[derive(Clone, Copy, Debug)]
pub struct Refused<'a> {
    /// The engine's refusal document (§ 6.1).
    pub document: &'a Value,
    /// For a budget: what the plan needs, in words after the operation's name
    /// (`needs 238 MB on 16 threads: …`).
    pub needs: &'a str,
    /// The edges stay on disk, whatever the budget.
    pub on_disk: bool,
    /// The machine has less memory in all than the least the plan needs.
    pub beyond_machine: bool,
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
            let machine = d["machine_memory_bytes"].as_u64();
            // At a checkpoint the run has counted what it needs (P-22).
            let counted = d["when"] == "checkpoint";
            let lead = if counted {
                format!("{}() cannot go on: it", r.operation)
            } else {
                format!("{}()", r.operation)
            };
            message.headline = format!(
                "{lead} {}; the budget is {}.",
                r.needs,
                size(d["budget_bytes"].as_u64().unwrap_or(0))
            );
            let mut after = Vec::new();
            if let (Some(machine), true) = (machine, r.beyond_machine) {
                after.push(format!(
                    "This machine has {} of memory in all, so no budget on it is enough.",
                    size(machine)
                ));
            }
            if r.on_disk && !counted {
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
