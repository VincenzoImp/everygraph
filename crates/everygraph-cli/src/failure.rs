// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Errors and refusals (`docs/ux-contract.md` § 6.1): the text on standard error, or
//! with `--json` the error document on standard output, and the exit status (§ 6.4);
//! and the failures built from what went wrong in the library crates.

use std::io::{self, Write};
use std::path::Path;

use everygraph_core::InsufficientBudget;
use everygraph_engine::planner::Refusal;
use everygraph_host::message::{Left, Message, Way};
use everygraph_host::render::{Event, Surface, render};
use everygraph_ingest::build::BuildError;
use everygraph_ingest::text::TextError;
use serde_json::{Value, json};

use crate::render::{WIDTH, count, counted, rough_size, size, typed};

/// Exit status 1: failed for a reason not listed below (§ 6.4).
pub(crate) const FAILED: u8 = 1;
/// Exit status 2: the command line cannot be understood or honoured.
pub(crate) const USAGE: u8 = 2;
/// Exit status 3: the input is not valid.
pub(crate) const INVALID: u8 = 3;
/// Exit status 4: refused for lack of memory or disk.
pub(crate) const NO_MEMORY: u8 = 4;
/// Exit status 5: a graph file is damaged.
pub(crate) const DAMAGED: u8 = 5;
/// Exit status 6: no such node.
pub(crate) const UNKNOWN_NODE: u8 = 6;

/// An error, with its message (§ 6.1), the state it leaves things in and its exit
/// status.
#[derive(Debug)]
pub(crate) struct Failure(Box<Inner>);

#[derive(Debug)]
struct Inner {
    message: Message,
    status: u8,
    /// The last line (M-1, C-8).
    left: Left,
    /// A clean stop: its block is printed already, and it is not an error (§ 5.4).
    stopped: bool,
}

impl Failure {
    pub(crate) fn new(class: &'static str, headline: String, status: u8) -> Self {
        Self::of(Message::new(class, headline), status)
    }

    /// The failure of `message`, with exit status `status`.
    pub(crate) fn of(message: Message, status: u8) -> Self {
        Self(Box::new(Inner {
            message,
            status,
            left: Left::Written,
            stopped: false,
        }))
    }

    /// A clean stop, whose block is printed already: nothing more is printed, and the
    /// exit status is `status` (C-7).
    pub(crate) fn stopped(status: u8) -> Self {
        let mut stop = Self::new("Stopped", String::new(), status);
        stop.0.stopped = true;
        stop
    }

    /// The last line says what was kept, instead of `Nothing was written.` (C-8).
    pub(crate) fn left(mut self, line: String) -> Self {
        self.0.left = Left::Kept(line);
        self
    }

    /// The lines that say why.
    pub(crate) fn why(mut self, why: Vec<String>) -> Self {
        self.0.message.why = why;
        self
    }

    /// The ways forward: what can be typed, and what it does.
    pub(crate) fn ways(mut self, ways: Vec<(String, String)>) -> Self {
        self.0.message.ways = ways
            .into_iter()
            .map(|(command, note)| Way::new(&command, "", &note))
            .collect();
        self
    }

    /// A further key of the document (`path`, `holds`, `needs_bytes`, …).
    pub(crate) fn key(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.0.message.keys.insert(name.to_owned(), value.into());
        self
    }

    /// The operation was on an existing file: the last line is `Nothing was changed.`
    pub(crate) fn on_existing_file(mut self) -> Self {
        if self.0.left == Left::Written {
            self.0.left = Left::Changed;
        }
        self
    }

    /// The exit status.
    pub(crate) fn status(&self) -> u8 {
        self.0.status
    }

    /// Prints the error, and with `json` its document, and returns the exit status.
    pub(crate) fn report(&self, json: bool) -> u8 {
        if self.0.stopped {
            return self.0.status;
        }
        self.print_text();
        if json {
            let _ = writeln!(io::stdout(), "{}", self.document());
        }
        self.0.status
    }

    /// Prints the text form on standard error (M-1, M-2).
    pub(crate) fn print_text(&self) {
        let document = self.document();
        let event = Event::Error {
            document: &document,
            left: &self.0.left,
        };
        let text = render(&[event], Surface::Command, crate::render::stderr(), WIDTH);
        let _ = io::stderr().write_all(text.as_bytes());
    }

    /// The error document (M-5).
    pub(crate) fn document(&self) -> Value {
        self.0.message.document()
    }
}

/// A warning in the shape of M-8, on standard error: what, its consequence, the ways to
/// avoid it, and what happens now.
pub(crate) fn warning(message: &str, why: &str, ways: &[Way], continuing: &str) {
    let event = Event::Warning {
        message,
        why,
        ways,
        continuing,
    };
    let text = render(&[event], Surface::Command, crate::render::stderr(), WIDTH);
    let _ = io::stderr().write_all(text.as_bytes());
}

/// A usage error, with the help of `command` as the way forward.
pub(crate) fn usage(what: String, command: &str) -> Failure {
    let help = if command.is_empty() {
        "everygraph --help".to_owned()
    } else {
        format!("everygraph {command} --help")
    };
    Failure::new("UsageError", what, USAGE).ways(vec![(help, String::new())])
}

/// The operating system's reason, without its error number.
pub(crate) fn reason(e: &io::Error) -> String {
    let text = e.to_string();
    text.split(" (os error").next().unwrap_or(&text).to_owned()
}

/// An operating-system error on `path`; `verb` is `read` or `write`.
pub(crate) fn io(verb: &str, path: &Path, e: &io::Error) -> Failure {
    let way = if verb == "read" {
        "check the path, and that the file can be read"
    } else {
        "check that the directory exists, can be written and has room"
    };
    Failure::new(
        "IoError",
        format!("Cannot {verb} {}: {}.", path.display(), reason(e)),
        FAILED,
    )
    .key("path", path.display().to_string())
    .ways(vec![(way.into(), String::new())])
}

/// A graph file that is damaged or is not one.
pub(crate) fn corrupt(path: &Path, what: &dyn std::fmt::Display) -> Failure {
    Failure::new(
        "CorruptFile",
        format!("{} is damaged: {what}.", path.display()),
        DAMAGED,
    )
    .ways(vec![(
        format!("everygraph verify {}", path.display()),
        "what is damaged".into(),
    )])
    .on_existing_file()
}

/// An output in the way that `--overwrite` was not given for. `ours` says whether it
/// is a graph file.
pub(crate) fn output_exists(output: &Path, ours: bool) -> Failure {
    let (holds, key) = if ours {
        ("holds another graph", "other graph")
    } else {
        ("was not written by Everygraph", "not ours")
    };
    Failure::new(
        "OutputExists",
        format!("{} exists and {holds}.", output.display()),
        FAILED,
    )
    .key("path", output.display().to_string())
    .key("holds", key)
    .ways(vec![
        ("--out NEW".into(), "write it under another name".into()),
        ("--overwrite".into(), "replace it".into()),
    ])
}

/// An input that changed while it was read.
pub(crate) fn changed(input: &Path) -> Failure {
    Failure::new(
        "InvalidInput",
        format!("{} changed while it was read.", input.display()),
        INVALID,
    )
    .ways(vec![(
        "run the same command again once the file is complete".into(),
        String::new(),
    )])
}

/// A failure of the text reader on `input`.
pub(crate) fn text(input: &Path, e: TextError) -> Failure {
    let file = input.display().to_string();
    match e {
        TextError::Read(cause) => {
            Failure::new("IoError", format!("Cannot read {file}: {cause}."), FAILED)
                .key("path", file)
        }
        TextError::InvalidRows(summary) => {
            let mut why = Vec::new();
            let mut problems = Vec::new();
            for p in &summary.problems {
                why.push(format!("{file}:{:<12}{p}", p.line));
                why.push(format!("  {}", String::from_utf8_lossy(&p.excerpt)));
                problems.push(json!({"file": file, "line": p.line, "problem": p.to_string()}));
            }
            let shown = u64::try_from(summary.problems.len()).unwrap_or(u64::MAX);
            if summary.invalid_rows > shown {
                why.push(format!("and {} more", count(summary.invalid_rows - shown)));
            }
            why.push(format!(
                "The whole file was checked: {}, {} of them invalid.",
                counted(summary.lines, "line", "lines"),
                count(summary.invalid_rows)
            ));
            let fix = if summary.invalid_rows == 1 {
                "correct that line, then run the same command again".to_owned()
            } else {
                format!(
                    "correct those {} lines, then run the same command again",
                    count(summary.invalid_rows)
                )
            };
            let (invalid, lines) = (summary.invalid_rows, summary.lines);
            let headline = format!("Cannot read {file}: {}.", TextError::InvalidRows(summary));
            Failure::new("InvalidInput", headline, INVALID)
                .why(why)
                .key("problems", problems)
                .key("invalid_rows", invalid)
                .key("rows_checked", lines)
                .ways(vec![(fix, String::new())])
        }
        other @ (TextError::UnknownColumn { .. }
        | TextError::NoHeader { .. }
        | TextError::BeyondHeader { .. }) => {
            Failure::new("UsageError", format!("Cannot read {file}: {other}."), USAGE)
                .ways(vec![("everygraph ingest --help".into(), String::new())])
        }
        other => Failure::new(
            "InvalidInput",
            format!("Cannot read {file}: {other}."),
            INVALID,
        )
        .ways(vec![(
            "correct the file, then run the same command again".into(),
            String::new(),
        )]),
    }
}

/// A failure of the build of `input` under `budget` on a machine of `machine` bytes.
pub(crate) fn build(input: &Path, budget: u64, machine: Option<u64>, e: BuildError) -> Failure {
    match e {
        BuildError::Text(e) => text(input, e),
        BuildError::Budget(refused) => memory("The build", budget, machine, &refused),
        BuildError::InputChanged => changed(input),
        BuildError::InvalidKeys(keys) => {
            let mut why: Vec<String> = keys
                .first
                .iter()
                .map(|k| format!("{} does not fit the kind of the other identifiers", k.key))
                .collect();
            why.push(format!(
                "{} in all.",
                counted(keys.count, "identifier", "identifiers")
            ));
            Failure::new(
                "InvalidInput",
                format!(
                    "Cannot read {}: some identifiers do not fit their column.",
                    input.display()
                ),
                INVALID,
            )
            .why(why)
            .ways(vec![(
                "--ids string".into(),
                "read every identifier as text".into(),
            )])
        }
        BuildError::Scratch(e) => io("write", Path::new("the scratch files"), &e),
        BuildError::ScratchRead(e) => io("read", Path::new("the scratch files"), &e),
        BuildError::ColumnClash(name) => Failure::new(
            "InvalidInput",
            format!(
                "Cannot read {}: two stored columns would be named {name}.",
                input.display()
            ),
            INVALID,
        )
        .why(vec![
            "With --duplicates sum the graph stores edges, first and last; a weight \
             column of one of these names, or one column read as the weight and the time, \
             would take the same name."
                .to_owned(),
        ])
        .ways(vec![
            ("rename the column in the header".into(), String::new()),
            (
                "--duplicates events".into(),
                "keep each row as an event".into(),
            ),
        ]),
        other => internal(&format!("The build failed: {other}.")),
    }
}

/// An error of the engine that no other class describes.
pub(crate) fn internal(what: &str) -> Failure {
    Failure::new("EverygraphError", what.to_owned(), FAILED).ways(vec![(
        "report it at https://github.com/VincenzoImp/everygraph/issues".into(),
        String::new(),
    )])
}

/// A step that the budget cannot hold (P-13 to P-15). `what` is the subject of the
/// first line of why: `The build needs …`, `pagerank needs …`.
///
/// A refused reservation does not give the smallest budget that would work: only that
/// it is more than what was spent before this step and this step's need, so the
/// document's `smallest_budget_bytes` is `null` and the way forward says "at least".
pub(crate) fn memory(
    what: &str,
    budget: u64,
    machine: Option<u64>,
    refused: &InsufficientBudget,
) -> Failure {
    let at_least = budget
        .saturating_sub(refused.available)
        .saturating_add(refused.needed);
    let way = if machine.is_none_or(|m| at_least <= m) {
        (
            format!("--memory {}", typed(at_least)),
            "at least this; the whole run may need more".to_owned(),
        )
    } else {
        (
            format!("a machine with at least {} of memory", rough_size(at_least)),
            String::new(),
        )
    };
    Failure::new(
        "InsufficientBudget",
        "Not enough memory for this step.".into(),
        NO_MEMORY,
    )
    .why(vec![
        format!(
            "{what} needs {} for {}.",
            size(refused.needed),
            refused.purpose
        ),
        format!(
            "The budget is {}, and {} of it was left.",
            size(budget),
            size(refused.available)
        ),
    ])
    .key("step", refused.purpose)
    .key("needs_bytes", refused.needed)
    .key("budget_bytes", budget)
    .key("smallest_budget_bytes", Value::Null)
    .ways(vec![way])
}

/// The failure of an engine's refusal: its error document, with the exit status of its
/// error. A refusal of a call on a graph file says so with [`Failure::on_existing_file`].
pub(crate) fn refused(r: &Refusal) -> Failure {
    let status = match r.error {
        "InsufficientBudget" => NO_MEMORY,
        "UsageError" | "Unsupported" => USAGE,
        _ => FAILED,
    };
    let mut failure = Failure::new(r.error, r.message.clone(), status)
        .why(vec![r.why.clone()])
        .ways(
            r.ways_forward
                .iter()
                .map(|w| (w.command.clone(), w.note.clone()))
                .collect(),
        );
    if let Ok(Value::Object(document)) = serde_json::from_str::<Value>(&r.to_json()) {
        for (key, value) in document {
            if !matches!(key.as_str(), "schema" | "error" | "message" | "why") {
                failure = failure.key(&key, value);
            }
        }
    }
    failure
}
