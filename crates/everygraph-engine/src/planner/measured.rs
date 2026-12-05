// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What `explain` adds after a run (`docs/ux-contract.md` P-20, § 3.4): the `measured`
//! part of the plan document and its lines, from the facts of the run that made the
//! result the plan serves. They say what that run did on this machine, not what another
//! run will do.

use std::fmt::{self, Write as _};

use everygraph_kernels::result::RunFacts;
use serde_json::{Value, json};

use super::document::{size, to_f64};

/// A duration as § 2.6 writes it: `ms` below 1 s, whole seconds below 1 min, then
/// `M min S s` and `H h M min`, zero parts left out.
#[must_use]
pub fn duration(seconds: f64) -> String {
    if seconds < 1.0 {
        let ms = seconds * 1000.0;
        return if ms < 10.0 {
            format!("{ms:.1} ms")
        } else {
            format!("{ms:.0} ms")
        };
    }
    // A duration is finite and far below 2^53 seconds.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "rounded"
    )]
    let whole = seconds.round().max(0.0) as u64;
    let (h, m, s) = (whole / 3600, whole / 60 % 60, whole % 60);
    match (h, m, s) {
        (0, 0, s) => format!("{s} s"),
        (0, m, 0) => format!("{m} min"),
        (0, m, s) => format!("{m} min {s} s"),
        (h, 0, _) => format!("{h} h"),
        (h, m, _) => format!("{h} h {m} min"),
    }
}

/// Seconds of `ns` nanoseconds.
fn seconds(ns: u64) -> f64 {
    to_f64(ns) / 1e9
}

/// A positive figure with no more digits than it needs to be read: whole from 10, one
/// decimal from 0.1, two significant digits below.
fn figure(x: f64) -> String {
    if x >= 10.0 {
        return format!("{x:.0}");
    }
    if x >= 0.1 {
        return format!("{x:.1}");
    }
    let (mut decimals, mut scaled) = (1, x * 10.0);
    while scaled < 10.0 && scaled > 0.0 && decimals < 12 {
        scaled *= 10.0;
        decimals += 1;
    }
    format!("{x:.decimals$}")
}

/// The `measured` part of a plan whose result `run` made; null for a run that was not
/// timed.
pub(super) fn document(run: Option<&RunFacts>) -> Value {
    let Some((run, wall)) = run.and_then(|r| Some((r, r.wall_ns?))) else {
        return Value::Null;
    };
    let changes: Vec<Value> = run
        .adaptations
        .iter()
        .map(|a| json!({"pass": a.pass + 1, "what": a.what}))
        .collect();
    json!({
        "passes": run.passes,
        "bytes_read": run.bytes_read,
        "read_bytes_per_second": run.read_rate(),
        "compute_seconds_per_gb": run.compute_per_gb(),
        "fixed_seconds": run.fixed_ns.map(seconds),
        "elapsed_seconds": seconds(wall),
        "changes": changes,
    })
}

/// The lines of the `measured` part in the step table, each after a line break; none
/// for a run that was not timed.
pub(super) fn lines(f: &mut fmt::Formatter<'_>, run: Option<&RunFacts>) -> fmt::Result {
    let Some((run, wall)) = run.and_then(|r| Some((r, r.wall_ns?))) else {
        return Ok(());
    };
    let mut facts = Vec::new();
    if let Some(p) = run.passes {
        facts.push(format!("{p} {}", if p == 1 { "pass" } else { "passes" }));
    }
    if let Some(bytes) = run.bytes_read {
        let mut read = format!("{} read", size(bytes));
        if let Some(rate) = run.read_rate() {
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
    let compute = run.compute_per_gb();
    if let Some(c) = compute {
        facts.push(format!("{} core-s per GB", figure(c)));
    }
    if !facts.is_empty() {
        write!(f, "\n  measured {}", facts.join(" · "))?;
    }
    if compute.is_some() {
        write!(
            f,
            "\n           core-s per GB: processor seconds for each GB read"
        )?;
    }
    for a in &run.adaptations {
        write!(f, "\n  changes  from pass {}, {}", a.pass + 1, a.what)?;
    }
    write!(f, "\n  elapsed  {}", duration(seconds(wall)))
}

#[cfg(test)]
mod tests {
    use super::{duration, figure};

    #[test]
    fn durations_and_figures_are_written_as_the_contract_says() {
        assert_eq!(duration(0.0013), "1.3 ms");
        assert_eq!(duration(0.25), "250 ms");
        assert_eq!(duration(38.0), "38 s");
        assert_eq!(duration(101.0), "1 min 41 s");
        assert_eq!(duration(120.0), "2 min");
        assert_eq!(duration(7500.0), "2 h 5 min");
        assert_eq!(figure(0.4), "0.4");
        assert_eq!(figure(0.043), "0.043");
        assert_eq!(figure(3.26), "3.3");
        assert_eq!(figure(17.6), "18");
    }
}
