// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A plan as people and programs read it: the step table of `explain`
//! (`docs/ux-contract.md` § 3.4), the plan document (§ 3.6) and the error document of
//! a refusal (§ 6.1), with the numbers as § 2.6 writes them.

use std::fmt;

use everygraph_core::{AccessHint, SystemMemory};
use serde_json::{Value, json};

use everygraph_kernels::operation::{Call, Literal, Rep, Times, Type, Unsupported, Value as Arg};
use everygraph_kernels::result::regime_name;

use super::{
    Band, Estimate, Origin, Plan, ReadWhy, Refusal, Regime, Resident, Shortfall, Supply, Tier, Way,
    When,
};
use crate::represent;

/// For figures in text and in a document's floats.
pub(super) fn to_f64(x: u64) -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a printed figure of a few digits"
    )]
    let x = x as f64;
    x
}

/// A size in powers of 10, one decimal below 100 (§ 2.6).
pub(super) fn size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "kB", "MB", "GB", "TB"];
    let (mut value, mut unit) = (to_f64(bytes), 0);
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    match (unit, value) {
        (0, _) => format!("{bytes} B"),
        (_, v) if v < 100.0 => format!("{v:.1} {}", UNITS[unit]),
        (_, v) => format!("{v:.0} {}", UNITS[unit]),
    }
}

/// A budget that can be typed, rounded up (P-14): a multiple of 1 GB from 4 GB, of
/// 0.5 GB from 1 GB, of 100 MB from 100 MB; below, two significant digits.
#[must_use]
pub fn typed(bytes: u64) -> String {
    if bytes < 100_000_000 {
        let bytes = bytes.max(1);
        let step = 10_u64.pow(bytes.ilog10().saturating_sub(1));
        let up = bytes.div_ceil(step) * step;
        let (scale, unit) = match up {
            u if u < 1000 => (1, "B"),
            u if u < 1_000_000 => (1000, "kB"),
            _ => (1_000_000, "MB"),
        };
        let whole = up / scale;
        let decimals = if scale == 1 || whole >= 10 { 0 } else { 1 };
        return format!("{:.decimals$}{unit}", to_f64(up) / to_f64(scale));
    }
    let step = match bytes {
        b if b < 1_000_000_000 => 100_000_000,
        b if b < 4_000_000_000 => 500_000_000,
        _ => 1_000_000_000,
    };
    let up = bytes.div_ceil(step) * step;
    if up % 1_000_000_000 == 0 {
        format!("{}GB", up / 1_000_000_000)
    } else if up >= 1_000_000_000 {
        format!("{:.1}GB", to_f64(up) / 1e9)
    } else {
        format!("{}MB", up / 1_000_000)
    }
}

/// A count with thousands separators.
pub(crate) fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// Why a default budget is the smallest that fits, and so leaves the edges of a graph
/// file on disk (P-11).
const NO_FIGURE: &str = "the system reports no memory figure";

fn origin(o: Origin) -> &'static str {
    match o {
        Origin::Argument => "argument",
        Origin::Graph => "graph",
        Origin::Environment => "environment",
        Origin::Default => "default",
    }
}

fn advice_name(a: AccessHint) -> &'static str {
    match a {
        AccessHint::Sequential => "read in order",
        AccessHint::Random => "random, no read-ahead",
        AccessHint::WillNeed => "warmed ahead",
        _ => "default read-ahead",
    }
}

/// How the Python call of `call` starts, before its keywords: the parameters every call
/// gives, by name, and the flags it sets, the entry's first.
fn python(call: &Call) -> String {
    let mut text = format!("g.{}(", call.name());
    if let Some(flag) = call.entry().flag {
        text.push_str(&format!("{flag}=True, "));
    }
    for (p, value) in call.args().iter() {
        if p.default.is_none() {
            text.push_str(&format!("{}, ", p.name));
        } else if p.ty == Type::Bool && *value == Arg::Bool(true) {
            text.push_str(&format!("{}=True, ", p.name));
        }
    }
    text
}

/// How often the passes `times` read the lists, as `explain` writes it (ux-contract
/// P-8): the bound of an open-ended operation.
fn how_often(times: Times) -> String {
    match times {
        Times::Between(_, 0) => "no pass".to_owned(),
        Times::Between(low, high) => {
            let unit = if high == 1 { "pass" } else { "passes" };
            let bound = if low == high { "" } else { "at most " };
            format!("{bound}{high} {unit}")
        }
        Times::Open(words) => words.to_owned(),
    }
}

fn budget_way(call: &Call, bytes: u64, note: &str) -> Way {
    let typed = typed(bytes);
    Way {
        command: format!("--memory {typed}"),
        python: format!("{}memory=\"{typed}\")", python(call)),
        note: note.to_owned(),
        needs_bytes: Some(bytes),
    }
}

/// P-16: a budget above the machine's memory in all, asked for a call that would run on
/// `threads` threads.
pub(super) fn too_much(call: &Call, bytes: u64, memory: &SystemMemory, threads: usize) -> Refusal {
    let free = memory.available();
    Refusal {
        error: "UsageError",
        operation: call.name(),
        message: "The memory budget is more than this machine has.".to_owned(),
        why: format!(
            "The budget asks for {}; this machine has {} of memory in all.",
            size(bytes),
            size(memory.total())
        ),
        shortfall: None,
        machine_memory_bytes: Some(memory.total()),
        ways_forward: vec![
            budget_way(call, free, "what is free now"),
            Way {
                command: "leave out --memory".to_owned(),
                python: "leave out memory=".to_owned(),
                note: format!("the default: {} now", size(memory.default_budget(threads))),
                needs_bytes: None,
            },
        ],
        when: When::Before,
    }
}

/// A plan that serves a kept result the file does not hold: it was made for another
/// file, or told of a result `run::kept` did not find.
impl Refusal {
    pub(crate) fn not_kept(call: &Call) -> Self {
        Self {
            error: "Unsupported",
            operation: call.name(),
            message: format!("The kept result of {} is not in this file.", call.name()),
            why: "the plan was made for a kept result that the file does not hold".to_owned(),
            shortfall: None,
            machine_memory_bytes: None,
            ways_forward: Vec::new(),
            when: When::Before,
        }
    }
}

/// An operation that this graph, or this version, cannot run, with the way forward its
/// entry declares.
pub(super) fn unsupported(call: &Call, refused: Unsupported) -> Refusal {
    let ways_forward = if refused.instead.is_empty() {
        Vec::new()
    } else {
        vec![instead(call, &refused)]
    };
    Refusal {
        error: "Unsupported",
        operation: call.name(),
        message: format!("{} cannot be done on this graph.", call.name()),
        why: refused.reason.to_owned(),
        shortfall: None,
        machine_memory_bytes: None,
        ways_forward,
        when: When::Before,
    }
}

/// The call of `refused.instead`: `call` with those parameters set, or its flag left
/// out. The `weight` of `docs/api-sketch.md` § 2.4 is spelled as each interface takes
/// it: `--no-weight` and `weight=False` for pairs.
fn instead(call: &Call, refused: &Unsupported) -> Way {
    let flag = call.entry().flag;
    let changed = |name: &str| refused.instead.iter().any(|(n, _)| *n == name);
    let mut python = format!("g.{}(", call.name());
    let mut given = Vec::new();
    if let Some(flag) = flag.filter(|f| !changed(f)) {
        given.push(format!("{flag}=True"));
    }
    for (p, value) in call.args().iter() {
        if changed(p.name) {
            continue;
        }
        if p.default.is_none() {
            given.push(p.name.to_owned());
        } else if p.ty == Type::Bool && *value == Arg::Bool(true) {
            given.push(format!("{}=True", p.name));
        }
    }
    let mut command = Vec::new();
    for (name, value) in refused.instead {
        let option = name.replace('_', "-");
        let (cli, py) = match value {
            Literal::Bool(false) if Some(*name) == flag => (format!("leave out --{option}"), None),
            Literal::Bool(b) => (
                if *b {
                    format!("--{option}")
                } else {
                    format!("--no-{option}")
                },
                Some(format!("{name}={}", if *b { "True" } else { "False" })),
            ),
            Literal::Choice("pairs") if *name == "weight" => {
                ("--no-weight".to_owned(), Some("weight=False".to_owned()))
            }
            Literal::Choice(c) => (format!("--{option} {c}"), Some(format!("{name}=\"{c}\""))),
            Literal::Count(x) => (format!("--{option} {x}"), Some(format!("{name}={x}"))),
            Literal::Int(x) => (format!("--{option} {x}"), Some(format!("{name}={x}"))),
            Literal::Real(x) => (format!("--{option} {x}"), Some(format!("{name}={x}"))),
            Literal::Unset => (format!("leave out --{option}"), None),
        };
        command.push(cli);
        given.extend(py);
    }
    python.push_str(&given.join(", "));
    python.push(')');
    Way {
        command: command.join(" "),
        python,
        note: refused.gives.to_owned(),
        needs_bytes: None,
    }
}

/// P-13: the plan's state and buffers do not fit its budget, even on one thread when
/// the planner chose `first` threads. `on` plans another call as `plan` was planned, on
/// its threads: a lighter value of a parameter is offered when its plan fits.
pub(super) fn refusal(
    plan: &Plan,
    first: std::num::NonZeroUsize,
    on: &dyn Fn(&Call) -> Plan,
) -> Refusal {
    let cost = &plan.cost;
    let machine = plan.machine.memory.map(|m| m.total());
    let smallest = plan.peak_bytes();
    let possible = machine.is_none_or(|m| smallest <= m);
    // Without a bound, the peak is the least the run needs, not a budget that works.
    // With one, it is the smallest budget that works, whether this machine has it or not.
    let known = plan.bounded();
    let call = &plan.call;
    let state = if plan.graph.kept {
        smallest
    } else {
        cost.state()
    };
    let bytes_each = state / cost.nodes.max(1);
    let mut ways = Vec::new();
    if !known {
        ways.push(budget_way(
            call,
            smallest,
            &format!(
                "the least it needs; the {} need more, by the graph",
                cost.unknown.map_or("rest", |(name, _)| name)
            ),
        ));
    } else if possible {
        let note = if plan.threads < first {
            let unit = if plan.threads.get() == 1 {
                "thread"
            } else {
                "threads"
            };
            format!("the smallest budget that works, on {} {unit}", plan.threads)
        } else {
            "the smallest budget that works".to_owned()
        };
        ways.push(budget_way(call, smallest, &note));
    } else {
        let at_least = format!("a machine with at least {} of memory", typed(smallest));
        ways.push(Way {
            command: at_least.clone(),
            python: at_least,
            note: String::new(),
            needs_bytes: Some(smallest),
        });
    }
    for p in call.entry().params {
        let Some((value, note)) = &p.lighter else {
            continue;
        };
        let Ok(lighter) = call.with(p.name, Arg::from(*value)) else {
            continue;
        };
        if call.args().value(p.name) == Some(&Arg::from(*value)) {
            continue;
        }
        let needs = on(&lighter).peak_bytes();
        if needs <= plan.budget {
            let shown = match value {
                Literal::Choice(c) => ((*c).to_owned(), format!("\"{c}\"")),
                other => {
                    let text = lighter
                        .parameters()
                        .into_iter()
                        .find(|(name, _)| *name == p.name)
                        .map_or_else(|| format!("{other:?}"), |(_, v)| v);
                    (text.clone(), text)
                }
            };
            ways.push(Way {
                command: format!("--{} {}", p.name.replace('_', "-"), shown.0),
                python: format!("{}{}={})", python(call), p.name, shown.1),
                note: (*note).to_owned(),
                needs_bytes: Some(needs),
            });
        }
    }
    let what = if cost.raw.planned() > 0 {
        "per-node state and the raw copy of the edges"
    } else if cost.projection.planned() > 0 {
        "per-node state and the edges of both directions merged"
    } else if cost.inn.planned() > 0 {
        "per-node state and the edges turned around"
    } else {
        "per-node state"
    };
    // The rest of what it needs: the readers' buffers, what the open graph and the
    // session hold, and the reserve.
    let rest = smallest.saturating_sub(state);
    let mut why = format!(
        "{} needs {}: {} for {what} ({} nodes × {} bytes)",
        call.name(),
        size(smallest),
        size(state),
        count(cost.nodes),
        bytes_each
    );
    if rest > 0 {
        why.push_str(&format!(
            ", and {} for buffers and the graph's indexes",
            size(rest)
        ));
    }
    why.push('.');
    let on_disk = cost.raw.planned() == 0 && cost.projection.planned() == 0;
    match machine {
        Some(m) if !possible => why.push_str(&format!(
            " The budget is {}, and this machine has {} of memory in all, so no budget \
             on it is enough.",
            size(plan.budget),
            size(m)
        )),
        _ => why.push_str(&format!(" The budget is {}.", size(plan.budget))),
    }
    if on_disk {
        why.push_str(" The edges stay on disk either way.");
    }
    Refusal {
        error: "InsufficientBudget",
        operation: call.name(),
        message: "Not enough memory for this step.".to_owned(),
        why,
        shortfall: Some(Shortfall {
            needs_bytes: smallest,
            state_bytes: state,
            what,
            on_disk,
            budget_bytes: plan.budget,
            smallest_budget_bytes: known.then_some(smallest),
            nodes: cost.nodes,
            bytes_each,
        }),
        machine_memory_bytes: machine,
        ways_forward: ways,
        when: When::Before,
    }
}

impl Refusal {
    /// The error document (ux-contract § 6.1, `urn:everygraph:schema:error:1`).
    #[must_use]
    pub fn to_json(&self) -> String {
        self.document().to_string()
    }

    fn document(&self) -> Value {
        let mut doc = json!({
            "schema": 1,
            "error": self.error,
            "message": self.message,
            "why": self.why,
        });
        let fields = doc.as_object_mut().expect("an object");
        let mut put = |key: &str, value: Value| {
            fields.insert(key.to_owned(), value);
        };
        if let Some(s) = &self.shortfall {
            put("step", json!(self.operation));
            put("needs_bytes", json!(s.needs_bytes));
            put("budget_bytes", json!(s.budget_bytes));
            put("smallest_budget_bytes", json!(s.smallest_budget_bytes));
            // Absent, a refusal came before any work (M-5).
            if self.when == When::Checkpoint {
                put("when", json!("checkpoint"));
            }
            put(
                "arithmetic",
                json!({"count": s.nodes, "unit": "nodes", "bytes_each": s.bytes_each}),
            );
        }
        if self.error == "Unsupported" {
            put("operation", json!(self.operation));
            put("reason", json!(self.why));
        }
        if let Some(m) = self.machine_memory_bytes {
            put("machine_memory_bytes", json!(m));
        }
        let ways: Vec<Value> = self
            .ways_forward
            .iter()
            .map(|w| {
                let mut way = json!({"command": w.command, "python": w.python, "note": w.note});
                if let Some(b) = w.needs_bytes {
                    way["needs_bytes"] = json!(b);
                }
                way
            })
            .collect();
        put("ways_forward", Value::Array(ways));
        put("changed", json!(false));
        doc
    }
}

fn estimate(e: Estimate) -> Value {
    json!({"value": e.value, "low": e.low, "high": e.high, "basis": e.basis})
}

fn bytes(b: u64, basis: &str) -> Value {
    json!({"value": b, "low": b, "high": b, "basis": basis})
}

/// One row of the step table: what, where, the memory it holds, the work.
struct Step {
    what: &'static str,
    place: &'static str,
    memory: Option<u64>,
    work: Option<String>,
}

impl Plan {
    fn steps(&self) -> Vec<Step> {
        let cost = &self.cost;
        if self.graph.kept {
            return vec![Step {
                what: "read the kept result",
                place: "memory",
                memory: Some(cost.output),
                work: None,
            }];
        }
        let mut steps = vec![Step {
            what: "keep per-node state",
            place: "memory",
            memory: Some(
                cost.state() - cost.raw.planned() - cost.projection.planned() - cost.inn.planned(),
            ),
            work: match cost.unknown {
                Some((name, _)) => Some(format!("and the {name}: no bound")),
                None if cost.more() > 0 => Some(format!(
                    "up to {} more, then {} of scratch",
                    size(cost.more()),
                    size(cost.scratch)
                )),
                None => None,
            },
        }];
        let kept = |supply| match supply {
            Some(Supply::Build) => Some("once, kept for later calls"),
            Some(Supply::Held) => Some("kept from an earlier call"),
            _ => None,
        };
        for (rep, bytes, supply) in [
            (Rep::InLists, cost.inn.planned(), self.supplies.inn),
            (
                Rep::Projection,
                cost.projection.planned(),
                self.supplies.projection,
            ),
        ] {
            if let (Some(work), true) = (kept(supply), bytes > 0) {
                steps.push(Step {
                    what: represent::built(rep).step,
                    place: "memory",
                    memory: Some(bytes),
                    work: Some(work.to_owned()),
                });
            }
        }
        if self.tier == Tier::Raw {
            steps.push(Step {
                what: represent::built(Rep::Raw).step,
                place: "memory",
                memory: Some(cost.raw.planned()),
                work: Some(
                    if self.build_raw {
                        "once, kept for the next searches"
                    } else {
                        "kept from an earlier search"
                    }
                    .to_owned(),
                ),
            });
        }
        let place = if self.regime != Regime::InMemory && self.tier == Tier::Compressed {
            "edges from disk"
        } else {
            "memory"
        };
        steps.push(Step {
            what: cost.step,
            place,
            memory: Some(cost.buffers),
            work: Some(how_often(cost.passes)),
        });
        if self.stored && self.graph.path.is_some() {
            steps.push(Step {
                what: "write the result",
                place: "disk",
                memory: None,
                work: None,
            });
        }
        steps
    }

    /// Whether the budget is the default of a machine that reports no memory figure: the
    /// smallest that fits (P-11).
    fn smallest_default(&self) -> bool {
        self.budget_from == Origin::Default && self.machine.memory.is_none()
    }

    /// P-6: the regime with its arithmetic.
    fn reason(&self) -> String {
        let ratio = self.ratio();
        match (self.regime, self.resident) {
            (Regime::Streamed | Regime::Mapped, _) if self.smallest_default() => {
                NO_FIGURE.to_owned()
            }
            (Regime::InMemory, Resident::Budget) => "the graph fits the memory budget".to_owned(),
            (Regime::InMemory, Resident::Cached) => "the page cache holds the graph".to_owned(),
            (Regime::InMemory, Resident::Kept(free)) => {
                format!("the page cache can keep the graph: {} free", size(free))
            }
            _ if ratio >= 1.0 => format!("the graph is {ratio:.1}× the memory budget"),
            _ => format!(
                "the graph is {ratio:.1}× the memory budget, and the state leaves {} of it",
                size(self.budget.saturating_sub(self.peak_bytes()))
            ),
        }
    }

    /// Why the run reads the edges in its read mode (`regime.read_mode_reason`).
    fn read_reason(&self) -> String {
        match self.read_why {
            ReadWhy::Map => "in place, through the graph file's memory map".to_owned(),
            ReadWhy::Memory => "in place, from memory".to_owned(),
            ReadWhy::Forced => "forced".to_owned(),
            ReadWhy::Cached(bytes) => format!("the page cache holds {} of the edges", size(bytes)),
            ReadWhy::Fits(free) => {
                format!("the page cache can keep the edges: {} free", size(free))
            }
            ReadWhy::TooSmall(free) => {
                format!("the page cache cannot keep the edges: {} free", size(free))
            }
            ReadWhy::Unknown => "the free memory is not known".to_owned(),
            ReadWhy::NoDirect(no) => no.why().to_owned(),
        }
    }

    /// The peak as an estimate (§ 3.6): what the plan counts; at the least, what the run
    /// needs at the least; at the high end, what it can reach, which the ledger keeps
    /// within the budget when that is more than the plan counts. A plan admitted to its
    /// checkpoint counts more than the budget: its run holds the budget at most.
    fn peak_estimate(&self) -> Value {
        let peak = match self.band() {
            Band::Checkpoint => self.budget,
            _ => self.peak_bytes(),
        };
        let high = self
            .high_bytes()
            .unwrap_or(u64::MAX)
            .min(self.budget)
            .max(peak);
        json!({"value": peak, "low": self.least_bytes(), "high": high, "basis": "model"})
    }

    fn ratio(&self) -> f64 {
        to_f64(self.cost.data) / to_f64(self.budget.max(1))
    }

    fn parameters(&self) -> Value {
        let mut p = serde_json::Map::new();
        for (name, value) in self.call.parameters() {
            let v = match (value.parse::<u64>(), value.parse::<f64>()) {
                (Ok(i), _) => json!(i),
                (_, Ok(x)) => json!(x),
                _ => json!(value),
            };
            p.insert(name.to_owned(), v);
        }
        Value::Object(p)
    }

    /// The plan document (ux-contract § 3.6, `urn:everygraph:schema:plan:1`).
    #[must_use]
    pub fn to_json(&self) -> String {
        let m = &self.machine;
        let memory = m.memory;
        let storage = m.storage;
        let free_disk = storage.map(|s| s.free_bytes);
        let g = &self.graph;
        let steps: Vec<Value> = self
            .steps()
            .into_iter()
            .map(|s| json!({"step": s.what, "where": s.place, "memory_bytes": s.memory, "work": s.work}))
            .collect();
        let holders: Vec<Value> = self
            .stages
            .iter()
            .flat_map(|s| {
                s.holders.iter().map(|h| {
                    json!({
                        "name": h.name,
                        "stage": s.name,
                        "least_bytes": h.least,
                        "most_bytes": h.most,
                        "elastic": h.elastic,
                        "reclaimable": h.reclaimable,
                    })
                })
            })
            .collect();
        let phases: Vec<Value> = self
            .phases
            .iter()
            .map(|p| {
                let mut phase = json!({
                    "name": p.name,
                    "kept": p.kept,
                    "regime": regime_name(self.regime),
                });
                if let Some(e) = p.bytes_read {
                    phase["bytes_read"] = estimate(e);
                }
                phase
            })
            .collect();
        let output_path = (self.stored && !g.kept).then(|| g.path.clone()).flatten();
        let output = if output_path.is_some() {
            let mut output = json!({"path": output_path, "kind": "result"});
            if let Some(free) = free_disk {
                output["free_bytes"] = json!(free);
            }
            output
        } else {
            json!({"path": null, "kind": "none"})
        };
        // Scratch goes beside the graph file (`docs/api-sketch.md` § 2.4).
        let scratch_dir = g
            .path
            .as_deref()
            .and_then(|p| p.rsplit_once(['/', '\\']))
            .map_or(".", |(dir, _)| if dir.is_empty() { "/" } else { dir });
        // A value the platform does not report is absent, never 0 (§ 3.6).
        let mut machine = json!({
            "cores": m.cores.get(),
            "hardware_threads": m.hardware_threads.get(),
        });
        if let Some(x) = memory {
            machine["memory_bytes"] = json!(x.total());
            machine["memory_free_bytes"] = json!(x.available());
        }
        machine["memory_limit_bytes"] = json!(memory.and_then(|x| x.limit));
        let mut doc = json!({
            "schema": 1,
            "operation": self.call.name(),
            "parameters": self.parameters(),
            "input": null,
            "graph": {
                "path": g.path,
                "bytes": g.bytes,
                "nodes": g.nodes,
                "edges": g.edges,
                "directed": g.directed,
                "hints": {
                    "largest_component": g.hints.largest_component.as_ref().map(|h| json!({
                        "nodes": h.value,
                        "share": to_f64(h.value) / to_f64(u64::from(g.nodes).max(1)),
                        "from": h.from,
                    })),
                    "levels": g.hints.levels.as_ref().map(|h| json!({"value": h.value, "from": h.from})),
                },
            },
            "detected": null,
            "machine": machine,
            "budget": {
                "memory_bytes": self.budget,
                "memory_from": origin(self.budget_from),
                "above_free": memory.is_some_and(|x| self.budget > x.available()),
                "threads": self.threads.get(),
                "threads_from": origin(self.threads_from),
            },
            "regime": {
                "name": regime_name(self.regime),
                "reason": self.reason(),
                "working_bytes": self.cost.data,
                "ratio": self.ratio(),
                "read_mode": self.read_mode.name(),
                "read_mode_reason": self.read_reason(),
                // A resident share is chosen at a pass boundary (`f2-14-planner-adaptation`).
                "resident_share": 0,
            },
            "holders": holders,
            "steps": steps,
            "phases": phases,
            "estimate": {
                "peak_memory_bytes": self.peak_estimate(),
                "scratch_bytes": if self.cost.scratch == 0 {
                    bytes(0, "exact")
                } else {
                    json!({"value": self.cost.scratch, "low": 0, "high": self.cost.scratch, "basis": "model"})
                },
                "output_bytes": bytes(if output_path.is_some() { self.cost.output } else { 0 }, "model"),
            },
            "scratch": {
                "path": scratch_dir,
                "from": "default",
                "memory_backed": storage.is_some_and(|s| s.memory_backed),
            },
            "output": output,
            "fits": self.fits(),
            "refusal": self.refusal.as_ref().map(Refusal::document),
            "measured": super::measured::document(self.measured.as_ref()),
        });
        if let Some(free) = free_disk {
            doc["scratch"]["free_bytes"] = json!(free);
        }
        doc.to_string()
    }
}

impl fmt::Display for Plan {
    /// The step table of `explain` and `--dry-run` (ux-contract § 3.4).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = self
            .graph
            .path
            .as_deref()
            .map_or("the graph", |p| p.rsplit(['/', '\\']).next().unwrap_or(p));
        let params: Vec<String> = self
            .call
            .parameters()
            .into_iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect();
        write!(f, "Plan for {}() on {name}", self.call.name())?;
        if !params.is_empty() {
            write!(f, " — {}", params.join(", "))?;
        }
        writeln!(f)?;
        let budget = size(self.budget);
        match &self.refusal {
            None if !self.bounded() => writeln!(
                f,
                "  fits     peak at least {} of {budget} budget: no bound",
                size(self.peak_bytes())
            )?,
            None if self.band() == Band::Checkpoint => writeln!(
                f,
                "  fits     peak between {} and {} of {budget} budget: decided after counting",
                size(self.counting_bytes()),
                size(self.peak_bytes())
            )?,
            None => writeln!(
                f,
                "  fits     peak {} of {budget} budget",
                size(self.peak_bytes())
            )?,
            Some(r) if r.shortfall.is_some() => writeln!(
                f,
                "  fits     no — needs {}, the budget is {budget}",
                size(self.peak_bytes())
            )?,
            Some(r) => writeln!(f, "  fits     no — {}", r.why)?,
        }
        writeln!(f)?;
        for (i, s) in self.steps().iter().enumerate() {
            let memory = s.memory.map_or_else(|| "—".to_owned(), size);
            let work = s.work.as_deref().unwrap_or("");
            let row = format!(
                "  {}  {:<32} {:<16} {memory:>8}   {work}",
                i + 1,
                s.what,
                s.place
            );
            writeln!(f, "{}", row.trim_end())?;
        }
        writeln!(f)?;
        let c = &self.cost;
        writeln!(
            f,
            "  why      {} nodes × {} bytes = {} of state",
            count(c.nodes),
            c.state() / c.nodes.max(1),
            size(c.state())
        )?;
        let edges = size(self.cost.data);
        match self.regime {
            Regime::InMemory => match self.resident {
                Resident::Budget => {
                    writeln!(f, "           the edges ({edges}) fit the memory budget")?;
                }
                Resident::Cached | Resident::Kept(_) => writeln!(
                    f,
                    "           the edges ({edges}) are read from the page cache, beside the budget"
                )?,
            },
            Regime::Streamed => writeln!(
                f,
                "           the edges ({edges}) stay on disk and are read in passes, {} at a time",
                size(self.window as u64)
            )?,
            Regime::Mapped => writeln!(
                f,
                "           the edges ({edges}) stay on disk and are read as needed"
            )?,
        }
        if self.smallest_default() {
            writeln!(
                f,
                "           the budget is the smallest that fits: {NO_FIGURE}"
            )?;
        }
        writeln!(f, "  reads    {} · {}", self.read_mode, self.read_reason())?;
        let advice: Vec<String> = self
            .phases
            .iter()
            .map(|p| format!("{} {}", p.name, advice_name(p.advice)))
            .collect();
        write!(
            f,
            "  threads  {} · reads: {}",
            self.threads,
            advice.join(", ")
        )?;
        super::measured::lines(f, self.measured.as_ref())?;
        if let Some(r) = &self.refusal {
            write!(f, "\n\n  Ways forward:")?;
            for w in &r.ways_forward {
                let line = format!("    {:<24} {}", w.command, w.note);
                write!(f, "\n{}", line.trim_end())?;
            }
        }
        Ok(())
    }
}
