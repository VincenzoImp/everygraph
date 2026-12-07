// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The text of `explain` and `--dry-run` (`docs/ux-contract.md` § 3.4,
//! `design/preview/explain.md`), drawn from the plan document (§ 3.6) alone: the
//! headline, the `fits` and `plan` lines, the step table, the stages block, the `why`,
//! `reads` and `threads` lines, what a run measured, and a refusal's ways forward.

use std::fmt::Write as _;

use serde_json::Value;

use crate::render::Surface;
use crate::text::{count, duration, figure, size};

/// The columns of the stages block: a holder's count starts at the first, every figure
/// ends at the second.
const COUNT_AT: usize = 33;
const FIGURE_END: usize = 70;

/// The text of `explain` for the plan document `doc` on `surface`, without a final line
/// break. With `unicode` false, the figures of the stages use `<=` and `...`, aligned as
/// they are, for a stream whose writer turns the other symbols (§ 2.3).
#[must_use]
pub fn explain(doc: &Value, surface: Surface, unicode: bool) -> String {
    let plan = Doc {
        doc,
        surface,
        unicode,
    };
    let mut out = String::new();
    plan.write(&mut out);
    out
}

/// A plan document as `explain` reads it.
struct Doc<'a> {
    doc: &'a Value,
    surface: Surface,
    unicode: bool,
}

/// A holder of the document's `holders`.
struct Holder<'a> {
    name: &'a str,
    least: u64,
    most: Option<u64>,
    elastic: bool,
    counted: bool,
    each: Option<(u64, u64)>,
}

impl<'a> Holder<'a> {
    fn of(h: &'a Value) -> Self {
        Self {
            name: h["name"].as_str().unwrap_or_default(),
            least: bytes(&h["least_bytes"]),
            most: h["most_bytes"].as_u64(),
            elastic: h["elastic"].as_bool() == Some(true),
            counted: h["counted"].as_bool() == Some(true),
            each: h["count"].as_u64().zip(h["each_bytes"].as_u64()),
        }
    }

    /// The bytes a plan counts for it: its most, or its least when it works in less or
    /// has no bound.
    fn planned(&self) -> u64 {
        match self.most {
            Some(most) if !self.elastic => most,
            _ => self.least,
        }
    }
}

fn bytes(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0)
}

fn array(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

/// A parameter's value as the call gave it.
fn parameter(v: &Value) -> String {
    match (v.as_u64(), v.as_f64(), v.as_str()) {
        (Some(n), _, _) => n.to_string(),
        (None, Some(x), _) => x.to_string(),
        (None, None, Some(s)) => s.to_owned(),
        _ => v.to_string(),
    }
}

/// The advice of a phase, in words.
fn advice(name: &str) -> &'static str {
    match name {
        "sequential" => "read in order",
        "random" => "random, no read-ahead",
        "will_need" => "warmed ahead",
        _ => "default read-ahead",
    }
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
fn times(h: &Holder<'_>) -> Option<String> {
    h.each.map(|(n, b)| format!("{} × {}", count(n), each(b)))
}

/// One row of the stages block: `name` from column `indent`, `count` from [`COUNT_AT`],
/// `figure` up to [`FIGURE_END`]. A name too long for its column takes a line of its own
/// when a count follows it.
fn row(out: &mut String, indent: usize, name: &str, count: &str, figure: &str) {
    let mut left = format!("{:indent$}{name}", "");
    if !count.is_empty() {
        if left.chars().count() >= COUNT_AT {
            let _ = writeln!(out, "{left}");
            left.clear();
        }
        left = format!("{left:<COUNT_AT$}{count}");
    }
    let width = left.chars().count() + figure.chars().count();
    let pad = FIGURE_END.saturating_sub(width).max(1);
    let _ = writeln!(out, "{left}{:pad$}{figure}", "");
}

impl Doc<'_> {
    fn holders(&self) -> impl Iterator<Item = (&str, Holder<'_>)> {
        array(&self.doc["holders"])
            .iter()
            .map(|h| (h["stage"].as_str().unwrap_or_default(), Holder::of(h)))
    }

    /// Whether every holder has a bound.
    fn bounded(&self) -> bool {
        self.holders().all(|(_, h)| h.most.is_some())
    }

    /// The largest stage's figure, and the largest stage's counting figure.
    fn peak(&self, key: &str) -> u64 {
        array(&self.doc["stages"])
            .iter()
            .map(|s| bytes(&s[key]))
            .max()
            .unwrap_or(0)
    }

    /// A size from `low` to `high`, as a range (`1.3 GB … 8.1 GB`).
    fn range(&self, low: u64, high: u64) -> String {
        let to = if self.unicode { "…" } else { "..." };
        format!("{} {to} {}", size(low), size(high))
    }

    /// A holder's figure: exact, `≤` a bound with no known least, or a range. Empty
    /// without a bound.
    fn figure(&self, h: &Holder<'_>) -> String {
        let at_most = if self.unicode { "≤" } else { "<=" };
        match h.most {
            None => String::new(),
            Some(most) if most == h.least => size(most),
            Some(most) if h.least == 0 => format!("{at_most} {}", size(most)),
            Some(most) => self.range(h.least, most),
        }
    }

    fn write(&self, out: &mut String) {
        let d = self.doc;
        let name = d["graph"]["path"]
            .as_str()
            .map_or("the graph", |p| p.rsplit(['/', '\\']).next().unwrap_or(p));
        let params: Vec<String> = d["parameters"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, v)| format!("{k} {}", parameter(v)))
            .collect();
        let operation = d["operation"].as_str().unwrap_or_default();
        let _ = write!(out, "Plan for {operation}() on {name}");
        if !params.is_empty() {
            let _ = write!(out, " — {}", params.join(", "));
        }
        out.push('\n');
        self.fits(out);
        let regime = &d["regime"];
        let refusal = &d["refusal"];
        if refusal.is_null() {
            let words = match regime["name"].as_str() {
                Some("in_memory") => "in memory",
                Some("mapped") => "edges on disk, read as needed",
                _ => "edges on disk, read in passes",
            };
            let reason = regime["reason"].as_str().unwrap_or_default();
            let _ = writeln!(out, "  plan     {words} — {reason}");
            if d["state"]["upper_bounds"].as_bool() == Some(true) {
                let _ = writeln!(
                    out,
                    "  note     experimental: these figures are upper bounds; a run holds far less"
                );
            }
        }
        out.push('\n');
        for (i, s) in array(&d["steps"]).iter().enumerate() {
            let memory = s["memory_bytes"]
                .as_u64()
                .map_or_else(|| "—".to_owned(), size);
            let row = format!(
                "  {}  {:<32} {:<16} {memory:>8}   {}",
                i + 1,
                s["step"].as_str().unwrap_or_default(),
                s["where"].as_str().unwrap_or_default(),
                s["work"].as_str().unwrap_or_default()
            );
            let _ = writeln!(out, "{}", row.trim_end());
        }
        out.push('\n');
        // A plan without a bound has a holder with no figure: its stages are not shown.
        let stages = self.bounded();
        if stages {
            self.stages(out);
        }
        let state = &d["state"];
        let (held, nodes) = (bytes(&state["bytes"]), bytes(&d["graph"]["nodes"]));
        if stages && state["per_node"].as_bool() != Some(true) {
            let _ = writeln!(
                out,
                "  why      {} of state, counted per holder above",
                size(held)
            );
        } else {
            let _ = writeln!(
                out,
                "  why      {} nodes × {} bytes = {} of state",
                count(nodes),
                held / nodes.max(1),
                size(held)
            );
        }
        let edges = size(bytes(&regime["working_bytes"]));
        let _ = match (regime["name"].as_str(), regime["resident"].as_str()) {
            (Some("in_memory"), Some("budget")) => {
                writeln!(out, "           the edges ({edges}) fit the memory budget")
            }
            (Some("in_memory"), _) => writeln!(
                out,
                "           the edges ({edges}) are read from the page cache, beside the budget"
            ),
            (Some("streamed"), _) => writeln!(
                out,
                "           the edges ({edges}) stay on disk and are read in passes, {} at a time",
                size(bytes(&regime["window_bytes"]))
            ),
            _ => writeln!(
                out,
                "           the edges ({edges}) stay on disk and are read as needed"
            ),
        };
        // P-11: the default of a machine that reports no memory figure.
        if d["budget"]["memory_from"] == "default" && d["machine"]["memory_bytes"].is_null() {
            let _ = writeln!(
                out,
                "           the budget is the smallest that fits: the system reports no memory figure"
            );
        }
        let _ = writeln!(
            out,
            "  reads    {} · {}",
            regime["read_mode"].as_str().unwrap_or_default(),
            regime["read_mode_reason"].as_str().unwrap_or_default()
        );
        let reads: Vec<String> = array(&d["phases"])
            .iter()
            .map(|p| {
                let name = p["name"].as_str().unwrap_or_default();
                format!(
                    "{name} {}",
                    advice(p["advice"].as_str().unwrap_or_default())
                )
            })
            .collect();
        let _ = write!(
            out,
            "  threads  {} · reads: {}",
            bytes(&d["budget"]["threads"]),
            reads.join(", ")
        );
        measured(out, &d["measured"]);
        let ways = array(&refusal["ways_forward"]);
        if !refusal.is_null() {
            out.push_str("\n\n  Ways forward:");
            for w in ways {
                let note = w["note"].as_str().unwrap_or_default();
                let line = match self.surface {
                    Surface::Command => {
                        format!(
                            "    {:<24} {note}",
                            w["command"].as_str().unwrap_or_default()
                        )
                    }
                    Surface::Python => {
                        format!(
                            "    {:<29} {note}",
                            w["python"].as_str().unwrap_or_default()
                        )
                    }
                };
                let _ = write!(out, "\n{}", line.trim_end());
            }
        }
    }

    /// The `fits` line: the peak against the budget, with where the budget came from;
    /// for a plan decided after counting, what counting holds and the most after.
    fn fits(&self, out: &mut String) {
        let d = self.doc;
        let budget = size(bytes(&d["budget"]["memory_bytes"]));
        let from = match (d["budget"]["memory_from"].as_str(), self.surface) {
            (Some("default"), _) => " (default)",
            (Some("argument"), Surface::Command) => " (--memory)",
            (Some("argument"), Surface::Python) => " (memory=)",
            _ => "",
        };
        let peak = size(self.peak("bytes"));
        let refusal = &d["refusal"];
        let counts = d["checkpoint"]["counts"].as_str();
        let _ = match (refusal.is_null(), counts) {
            (true, _) if !self.bounded() => writeln!(
                out,
                "  fits     peak at least {peak} of {budget} budget: no bound"
            ),
            (true, Some(what)) => writeln!(
                out,
                "  fits     {} of {budget} budget{from} to count {what},\n           then up to \
                 {peak}: decided once they are counted",
                size(self.peak("counting_bytes"))
            ),
            (true, None) => writeln!(out, "  fits     peak {peak} of {budget} budget{from}"),
            (false, _) => match refusal["needs_bytes"].as_u64() {
                Some(needs) => writeln!(
                    out,
                    "  fits     no — needs {}, the budget is {budget}",
                    size(needs)
                ),
                None => writeln!(
                    out,
                    "  fits     no — {}",
                    refusal["why"].as_str().unwrap_or_default()
                ),
            },
        };
    }

    /// The stages block: each stage with its figure, the peak marked, and each holder
    /// of a stage that holds more than the opened file, with its count and figure.
    fn stages(&self, out: &mut String) {
        let stages = array(&self.doc["stages"]);
        let peak = self.peak("bytes");
        let at_peak = stages.iter().position(|s| bytes(&s["bytes"]) == peak);
        out.push_str("  stages\n");
        for (i, s) in stages.iter().enumerate() {
            let stage = s["name"].as_str().unwrap_or_default();
            let name = if Some(i) == at_peak {
                format!("{stage}, at its peak")
            } else {
                stage.to_owned()
            };
            let (total, counting) = (bytes(&s["bytes"]), bytes(&s["counting_bytes"]));
            let figure = if counting < total {
                self.range(counting, total)
            } else {
                size(total)
            };
            row(out, 4, &name, "", &figure);
            let holders: Vec<Holder<'_>> = self
                .holders()
                .filter(|(of, _)| *of == stage)
                .map(|(_, h)| h)
                .collect();
            // The memory outside the ledger is the stage's last holder.
            let Some((_, ledger)) = holders.split_last() else {
                continue;
            };
            if stage == "opening" {
                continue;
            }
            for h in ledger {
                let ranged = h.least > 0 && h.most.is_some_and(|m| m > h.least);
                let count = if h.counted && ranged {
                    Some("counted first".to_owned())
                } else {
                    times(h)
                };
                row(
                    out,
                    6,
                    h.name,
                    count.as_deref().unwrap_or(""),
                    &self.figure(h),
                );
            }
            let held = ledger
                .iter()
                .map(Holder::planned)
                .fold(0, u64::saturating_add);
            row(
                out,
                6,
                "outside the ledger",
                "reserve",
                &size(total.saturating_sub(held)),
            );
        }
        out.push('\n');
    }
}

/// The lines of the `measured` part (P-20), each after a line break; none for a run
/// that was not timed.
fn measured(out: &mut String, m: &Value) {
    let Some(elapsed) = m["elapsed_seconds"].as_f64() else {
        return;
    };
    let mut facts = Vec::new();
    if let Some(p) = m["passes"].as_u64() {
        facts.push(format!("{p} {}", if p == 1 { "pass" } else { "passes" }));
    }
    if let Some(read) = m["bytes_read"].as_u64() {
        let mut read = format!("{} read", size(read));
        if let Some(rate) = m["read_bytes_per_second"].as_f64() {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a rate in bytes per second, rounded for print"
            )]
            let rate = rate.round() as u64;
            let _ = write!(read, " at {}/s", size(rate));
        }
        facts.push(read);
    }
    let compute = m["compute_seconds_per_gb"].as_f64();
    if let Some(c) = compute {
        facts.push(format!("{} core-s per GB", figure(c)));
    }
    if !facts.is_empty() {
        let _ = write!(out, "\n  measured {}", facts.join(" · "));
    }
    if compute.is_some() {
        out.push_str("\n           core-s per GB: processor seconds for each GB read");
    }
    for c in array(&m["changes"]) {
        let _ = write!(
            out,
            "\n  changes  from pass {}, {}",
            bytes(&c["pass"]),
            c["what"].as_str().unwrap_or_default()
        );
    }
    let _ = write!(out, "\n  elapsed  {}", duration(elapsed));
}
