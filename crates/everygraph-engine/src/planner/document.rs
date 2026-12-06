// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A plan as people and programs read it: the step table of `explain`
//! (`docs/ux-contract.md` § 3.4), the plan document (§ 3.6) and the error document of
//! a refusal (§ 6.1), with the numbers as § 2.6 writes them.

use std::fmt;

use everygraph_core::{AccessHint, SystemMemory};
use serde_json::{Value, json};

use everygraph_kernels::operation::{
    Call, Literal, Param, Rep, Stability, Times, Type, Unsupported, Value as Arg,
};
use everygraph_kernels::result::regime_name;

use super::{
    Band, Estimate, Holder, Machine, Origin, Plan, ReadWhy, Refusal, Regime, Resident, Shortfall,
    Stage, Supply, Tier, Way, When,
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

pub(super) fn origin(o: Origin) -> &'static str {
    match o {
        Origin::Argument => "argument",
        Origin::Graph => "graph",
        Origin::Environment => "environment",
        Origin::Default => "default",
    }
}

/// The regime in the words of the plan block (P-6).
fn regime_words(r: Regime) -> &'static str {
    match r {
        Regime::InMemory => "in memory",
        Regime::Mapped => "edges on disk, read as needed",
        Regime::Streamed => "edges on disk, read in passes",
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

/// How the Python call of `call` starts, before its keywords: the parameters every call
/// gives, by name, and the flags it sets, the entry's first.
pub(super) fn python(call: &Call) -> String {
    let mut text = format!("g.{}(", call.name());
    if let Some(flag) = call.entry().flag {
        text.push_str(&format!("{flag}=True, "));
    }
    for (p, value) in call.args().iter() {
        if p.default.is_none() {
            text.push_str(&format!("{}, ", p.name));
        } else if let Some(set) = sets(p, value) {
            text.push_str(&format!("{set}, "));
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

/// The way forward of a budget of `bytes`, for a call whose Python form starts `prefix`
/// (`g.pagerank(`).
pub(super) fn budget_way(prefix: &str, bytes: u64, note: &str) -> Way {
    let typed = typed(bytes);
    Way {
        command: format!("--memory {typed}"),
        python: format!("{prefix}memory=\"{typed}\")"),
        note: note.to_owned(),
        needs_bytes: Some(bytes),
    }
}

/// P-16: a budget above the machine's memory in all, asked for `operation`, whose Python
/// form starts `prefix`, that would run on `threads` threads.
pub(super) fn too_much(
    operation: &'static str,
    prefix: &str,
    bytes: u64,
    memory: &SystemMemory,
    threads: usize,
) -> Refusal {
    let free = memory.available();
    Refusal {
        error: "UsageError",
        operation,
        message: "The memory budget is more than this machine has.".to_owned(),
        why: format!(
            "The budget asks for {}; this machine has {} of memory in all.",
            size(bytes),
            size(memory.total())
        ),
        shortfall: None,
        machine_memory_bytes: Some(memory.total()),
        ways_forward: vec![
            budget_way(prefix, free, "what is free now"),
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
        } else {
            given.extend(sets(p, value));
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

/// `n` threads, in words.
pub(super) fn threads(n: usize) -> String {
    let unit = if n == 1 { "thread" } else { "threads" };
    format!("{n} {unit}")
}

/// `bytes` as a count of items of `each` bytes says it: `8 bytes`, `4.2 MB`.
fn each(bytes: u64) -> String {
    match bytes {
        1 => "1 byte".to_owned(),
        b if b < 1000 => format!("{b} bytes"),
        b => size(b),
    }
}

/// The count behind a holder's figure, when it is one count times a size: `16 × 4.2 MB`.
fn times(h: &Holder) -> Option<String> {
    h.each.map(|(n, b)| format!("{} × {}", count(n), each(b)))
}

/// What `needs` bytes are, in the words of P-13, when its largest stage is `stage`: the
/// two largest holders of the stage with their counts, with `outside` the memory outside
/// the ledger, and the rest.
pub(super) fn largest_parts(stage: &Stage, needs: u64, outside: bool) -> String {
    let (reserve, ledger) = stage
        .holders
        .split_last()
        .map_or((None, &[][..]), |(r, l)| (Some(r), l));
    let mut largest: Vec<&Holder> = ledger.iter().collect();
    largest.sort_by_key(|h| std::cmp::Reverse(h.planned()));
    largest.truncate(2);
    largest.extend(reserve.filter(|_| outside));
    let mut parts: Vec<String> = largest
        .iter()
        .map(|h| match times(h) {
            Some(t) => format!("{} for the {} ({t})", size(h.planned()), h.name),
            None => format!("{} for the {}", size(h.planned()), h.name),
        })
        .collect();
    let rest = needs.saturating_sub(largest.iter().map(|h| h.planned()).sum());
    if rest > 0 {
        parts.push(format!("{} for the rest", size(rest)));
    }
    match parts.split_last() {
        Some((last, first)) if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => parts.concat(),
    }
}

/// P-13: the plan `full`, on the threads the call would take, does not fit its budget,
/// nor does `least`, the same call on the fewest threads; or at its checkpoint, `least`,
/// the plan of what the run counted on its threads, does not fit, and `full` is that
/// plan on the threads the call would take. `on` plans another call as `least` was
/// planned: a lighter value of a parameter is offered when its plan fits.
pub(super) fn refusal(full: &Plan, least: &Plan, on: &dyn Fn(&Call) -> Plan) -> Refusal {
    let cost = &full.cost;
    let call = &full.call;
    let machine = full.machine.memory.map(|m| m.total());
    let all = full.peak_bytes();
    let smallest = least.peak_bytes();
    let fits_machine = |bytes| machine.is_none_or(|m| bytes <= m);
    // Without a bound, the peak is the least the run needs, not a budget that works.
    // With one, it is the smallest budget that works, whether this machine has it or not.
    let known = least.bounded();
    let checkpoint = full.request.counted.is_some();
    // At its checkpoint the run needs what it counted, on the threads it runs on.
    let needs = if checkpoint { smallest } else { all };
    let works = if checkpoint {
        "the smallest budget that works for this graph"
    } else {
        "the smallest budget that works"
    };
    let mut ways = Vec::new();
    if !known {
        ways.push(budget_way(
            &python(call),
            smallest,
            &format!(
                "the least it needs; the {} need more, by the graph",
                cost.unknown.map_or("rest", |(name, _)| name)
            ),
        ));
    } else if !fits_machine(smallest) {
        let at_least = format!("a machine with at least {} of memory", typed(smallest));
        ways.push(Way {
            command: at_least.clone(),
            python: at_least,
            note: String::new(),
            needs_bytes: Some(smallest),
        });
    } else if typed(smallest) == typed(all) {
        ways.push(budget_way(&python(call), smallest, works));
    } else {
        let note = format!("{works} ({})", threads(least.threads.get()));
        ways.push(budget_way(&python(call), smallest, &note));
        if fits_machine(all) {
            let note = format!("the budget for all {}", threads(full.threads.get()));
            ways.push(budget_way(&python(call), all, &note));
        }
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
        if needs <= full.budget {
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
    let bytes_each = full.held_state() / cost.nodes.max(1);
    let words = if checkpoint {
        format!("needs {}, now counted exactly", size(needs))
    } else {
        format!(
            "needs {} on {}: {}",
            size(needs),
            threads(full.threads.get()),
            full.parts()
        )
    };
    let mut why = format!("{} {words}.", call.name());
    let beyond_machine = !fits_machine(smallest);
    match machine {
        Some(m) if beyond_machine => why.push_str(&format!(
            " The budget is {}, and this machine has {} of memory in all, so no budget \
             on it is enough.",
            size(full.budget),
            size(m)
        )),
        _ => why.push_str(&format!(" The budget is {}.", size(full.budget))),
    }
    let on_disk = cost.raw.planned() == 0 && cost.projection.planned() == 0;
    if on_disk && !checkpoint {
        why.push_str(" The edges stay on disk either way.");
    }
    Refusal {
        error: "InsufficientBudget",
        operation: call.name(),
        message: if checkpoint {
            "Not enough memory to go on."
        } else {
            "Not enough memory for this step."
        }
        .to_owned(),
        why,
        shortfall: Some(Shortfall {
            needs_bytes: needs,
            needs: words,
            on_disk,
            budget_bytes: full.budget,
            smallest_budget_bytes: known.then_some(smallest),
            beyond_machine,
            nodes: cost.nodes,
            bytes_each,
        }),
        machine_memory_bytes: machine,
        ways_forward: ways,
        when: if checkpoint {
            When::Checkpoint
        } else {
            When::Before
        },
    }
}

impl Refusal {
    /// The error document (ux-contract § 6.1, `urn:everygraph:schema:error:1`).
    #[must_use]
    pub fn to_json(&self) -> String {
        self.document().to_string()
    }

    pub(super) fn document(&self) -> Value {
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

pub(super) fn estimate(e: Estimate) -> Value {
    json!({"value": e.value, "low": e.low, "high": e.high, "basis": e.basis})
}

/// The `machine` object of a plan document. A value the platform does not report is
/// absent, never 0 (§ 3.6).
pub(super) fn machine_json(m: &Machine) -> Value {
    let mut machine = json!({
        "cores": m.cores.get(),
        "hardware_threads": m.hardware_threads.get(),
    });
    if let Some(x) = m.memory {
        machine["memory_bytes"] = json!(x.total());
        machine["memory_free_bytes"] = json!(x.available());
    }
    machine["memory_limit_bytes"] = json!(m.memory.and_then(|x| x.limit));
    machine
}

/// The `holders` of a plan document: each holder of each stage, stage by stage.
pub(super) fn holders_json(stages: &[Stage]) -> Value {
    stages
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
        .collect()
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
    /// The state the kernel holds, with the pages its arrays are rounded to: the first
    /// step, without the representations it reads.
    fn state_bytes(&self) -> u64 {
        let c = &self.cost;
        c.state() - c.raw.planned() - c.projection.planned() - c.inn.planned()
    }

    /// The state of P-13's arithmetic: with the representations the run holds, or the
    /// kept result it reads.
    fn held_state(&self) -> u64 {
        if self.graph.kept {
            self.peak_bytes()
        } else {
            self.cost.state()
        }
    }

    /// Whether the kernel's state grows with the nodes alone, so that `nodes × bytes`
    /// says what it is.
    fn per_node(&self) -> bool {
        self.graph.kept || self.cost.kernel.iter().all(|h| h.per_node)
    }

    /// Whether the kernel's holders that grow with the entries or the threads hold at
    /// most half of its state.
    fn mostly_per_node(&self) -> bool {
        let kernel = &self.cost.kernel;
        let grows: u64 = kernel
            .iter()
            .filter(|h| !h.per_node)
            .map(Holder::planned)
            .sum();
        self.graph.kept || 2 * grows <= self.cost.kernel_bytes()
    }

    /// Whether the figures of an experimental operation are upper bounds: each holder its
    /// entry declares has a bound and no known least, so a run holds less, often far less
    /// (`design/preview/explain.md` § 7).
    fn upper_bounds(&self) -> bool {
        let kernel = &self.cost.kernel;
        self.call.entry().sheet.stability == Stability::Experimental
            && !kernel.is_empty()
            && kernel.iter().all(|h| h.least == 0 && h.most.is_some())
    }

    /// The stage of the peak: the largest, the first of those.
    fn peak_stage(&self) -> Option<usize> {
        let peak = self.peak_bytes();
        self.stages.iter().position(|s| s.bytes == peak)
    }

    /// What the plan needs, in the words of P-13: the per-node state with its arithmetic,
    /// and the rest; or where the state grows mostly with the entries or the threads, the
    /// two largest holders of the peak with their counts, and the rest.
    fn parts(&self) -> String {
        let needs = self.peak_bytes();
        if self.mostly_per_node() {
            let cost = &self.cost;
            let state = self.held_state();
            let what = if cost.raw.planned() > 0 {
                "per-node state and the raw copy of the edges"
            } else if cost.projection.planned() > 0 {
                "per-node state and the edges of both directions merged"
            } else if cost.inn.planned() > 0 {
                "per-node state and the edges turned around"
            } else {
                "per-node state"
            };
            let mut text = format!(
                "{} for {what} ({} nodes × {} bytes)",
                size(state),
                count(cost.nodes),
                state / cost.nodes.max(1)
            );
            // The rest of what it needs: the readers' buffers, what the open graph and
            // the session hold, and the reserve.
            let rest = needs.saturating_sub(state);
            if rest > 0 {
                text.push_str(&format!(
                    ", and {} for buffers and the graph's indexes",
                    size(rest)
                ));
            }
            return text;
        }
        self.peak_stage().map_or_else(String::new, |i| {
            largest_parts(&self.stages[i], needs, false)
        })
    }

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
            memory: Some(self.state_bytes()),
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
            "machine": machine_json(m),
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
            "holders": holders_json(&self.stages),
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

/// Where a plan is shown: the origin of its budget and its ways forward are spelled as
/// each interface takes them (`--memory`, `memory=`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The command line.
    Command,
    /// Python.
    Python,
}

/// A plan as `explain` shows it on a [`Surface`] ([`Plan::shown`]).
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    plan: &'a Plan,
    surface: Surface,
    ascii: bool,
}

impl Plan {
    /// The text of `explain` and `--dry-run` on `surface` (ux-contract § 3.4,
    /// `design/preview/explain.md`).
    #[must_use]
    pub fn shown(&self, surface: Surface) -> Shown<'_> {
        Shown {
            plan: self,
            surface,
            ascii: false,
        }
    }
}

impl fmt::Display for Plan {
    /// The text of `explain` on the command line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shown(Surface::Command).fmt(f)
    }
}

/// The columns of the stages block: a holder's count starts at the first, every figure
/// ends at the second.
const COUNT_AT: usize = 33;
const FIGURE_END: usize = 70;

/// One row of the stages block: `name` from column `indent`, `count` from [`COUNT_AT`],
/// `figure` up to [`FIGURE_END`]. A name too long for its column takes a line of its own
/// when a count follows it.
fn row(
    f: &mut fmt::Formatter<'_>,
    indent: usize,
    name: &str,
    count: &str,
    figure: &str,
) -> fmt::Result {
    let mut left = format!("{:indent$}{name}", "");
    if !count.is_empty() {
        if left.chars().count() >= COUNT_AT {
            writeln!(f, "{left}")?;
            left.clear();
        }
        left = format!("{left:<COUNT_AT$}{count}");
    }
    let width = left.chars().count() + figure.chars().count();
    let pad = FIGURE_END.saturating_sub(width).max(1);
    writeln!(f, "{left}{:pad$}{figure}", "")
}

impl Shown<'_> {
    /// The same text with `<=` and `...` in the figures of its stages, aligned as they
    /// are, for a stream that is not Unicode (ux-contract § 2.3), whose writer turns the
    /// other symbols.
    #[must_use]
    pub fn ascii(self) -> Self {
        Self {
            ascii: true,
            ..self
        }
    }

    /// A size from `low` to `high`, as a range (`1.3 GB … 8.1 GB`).
    fn range(&self, low: u64, high: u64) -> String {
        let to = if self.ascii { "..." } else { "…" };
        format!("{} {to} {}", size(low), size(high))
    }

    /// A holder's figure: exact, `≤` a bound with no known least, or a range. `None`
    /// without a bound.
    fn figure(&self, h: &Holder) -> Option<String> {
        let at_most = if self.ascii { "<=" } else { "≤" };
        Some(match h.most? {
            most if most == h.least => size(most),
            most if h.least == 0 => format!("{at_most} {}", size(most)),
            most => self.range(h.least, most),
        })
    }

    /// The `fits` line: the peak against the budget, with where the budget came from;
    /// for a plan decided after counting, what counting holds and the most after.
    fn fits(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plan = self.plan;
        let budget = size(plan.budget);
        let from = match (plan.budget_from, self.surface) {
            (Origin::Default, _) => " (default)",
            (Origin::Argument, Surface::Command) => " (--memory)",
            (Origin::Argument, Surface::Python) => " (memory=)",
            (Origin::Graph | Origin::Environment, _) => "",
        };
        let counts = plan
            .call
            .entry()
            .checkpoint
            .filter(|_| plan.band() == Band::Checkpoint);
        match (&plan.refusal, counts) {
            (None, _) if !plan.bounded() => writeln!(
                f,
                "  fits     peak at least {} of {budget} budget: no bound",
                size(plan.peak_bytes())
            ),
            (None, Some(what)) => {
                writeln!(
                    f,
                    "  fits     {} of {budget} budget{from} to count {what},",
                    size(plan.counting_bytes())
                )?;
                writeln!(
                    f,
                    "           then up to {}: decided once they are counted",
                    size(plan.peak_bytes())
                )
            }
            (None, None) => writeln!(
                f,
                "  fits     peak {} of {budget} budget{from}",
                size(plan.peak_bytes())
            ),
            (Some(r), _) => match &r.shortfall {
                Some(s) => writeln!(
                    f,
                    "  fits     no — needs {}, the budget is {budget}",
                    size(s.needs_bytes)
                ),
                None => writeln!(f, "  fits     no — {}", r.why),
            },
        }
    }

    /// The stages block: each stage with its figure, the peak marked, and each holder
    /// of a stage that holds more than the opened file, with its count and figure.
    fn stages(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plan = self.plan;
        let peak = plan.peak_stage();
        writeln!(f, "  stages")?;
        for (i, s) in plan.stages.iter().enumerate() {
            let name = if Some(i) == peak {
                format!("{}, at its peak", s.name)
            } else {
                s.name.to_owned()
            };
            let total = if s.counting < s.bytes {
                self.range(s.counting, s.bytes)
            } else {
                size(s.bytes)
            };
            row(f, 4, &name, "", &total)?;
            let Some((_, ledger)) = s.holders.split_last() else {
                continue;
            };
            if s.name == super::OPENING {
                continue;
            }
            for h in ledger {
                let ranged = h.least > 0 && h.most.is_some_and(|m| m > h.least);
                let count = if h.counted && ranged {
                    Some("counted first".to_owned())
                } else {
                    times(h)
                };
                let shown = self.figure(h).unwrap_or_default();
                row(f, 6, h.name, count.as_deref().unwrap_or(""), &shown)?;
            }
            let reserve = s.bytes - super::total(ledger.iter().map(Holder::planned));
            row(f, 6, "outside the ledger", "reserve", &size(reserve))?;
        }
        writeln!(f)
    }
}

impl fmt::Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plan = self.plan;
        let name = plan
            .graph
            .path
            .as_deref()
            .map_or("the graph", |p| p.rsplit(['/', '\\']).next().unwrap_or(p));
        let params: Vec<String> = plan
            .call
            .parameters()
            .into_iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect();
        write!(f, "Plan for {}() on {name}", plan.call.name())?;
        if !params.is_empty() {
            write!(f, " — {}", params.join(", "))?;
        }
        writeln!(f)?;
        self.fits(f)?;
        if plan.refusal.is_none() {
            writeln!(
                f,
                "  plan     {} — {}",
                regime_words(plan.regime),
                plan.reason()
            )?;
            if plan.upper_bounds() {
                writeln!(
                    f,
                    "  note     experimental: these figures are upper bounds; a run holds far less"
                )?;
            }
        }
        writeln!(f)?;
        for (i, s) in plan.steps().iter().enumerate() {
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
        // A plan without a bound has a holder with no figure: its stages are not shown.
        let stages = plan.bounded();
        if stages {
            self.stages(f)?;
        }
        let c = &plan.cost;
        let state = plan.state_bytes();
        if stages && !plan.per_node() {
            writeln!(
                f,
                "  why      {} of state, counted per holder above",
                size(state)
            )?;
        } else {
            writeln!(
                f,
                "  why      {} nodes × {} bytes = {} of state",
                count(c.nodes),
                state / c.nodes.max(1),
                size(state)
            )?;
        }
        let edges = size(c.data);
        match plan.regime {
            Regime::InMemory => match plan.resident {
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
                size(plan.window as u64)
            )?,
            Regime::Mapped => writeln!(
                f,
                "           the edges ({edges}) stay on disk and are read as needed"
            )?,
        }
        if plan.smallest_default() {
            writeln!(
                f,
                "           the budget is the smallest that fits: {NO_FIGURE}"
            )?;
        }
        writeln!(f, "  reads    {} · {}", plan.read_mode, plan.read_reason())?;
        let advice: Vec<String> = plan
            .phases
            .iter()
            .map(|p| format!("{} {}", p.name, advice_name(p.advice)))
            .collect();
        write!(
            f,
            "  threads  {} · reads: {}",
            plan.threads,
            advice.join(", ")
        )?;
        super::measured::lines(f, plan.measured.as_ref())?;
        if let Some(r) = &plan.refusal {
            write!(f, "\n\n  Ways forward:")?;
            for w in &r.ways_forward {
                let line = match self.surface {
                    Surface::Command => format!("    {:<24} {}", w.command, w.note),
                    Surface::Python => format!("    {:<29} {}", w.python, w.note),
                };
                write!(f, "\n{}", line.trim_end())?;
            }
        }
        Ok(())
    }
}
