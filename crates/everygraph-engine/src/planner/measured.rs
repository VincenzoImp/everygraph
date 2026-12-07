// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What `explain` adds after a run (`docs/ux-contract.md` P-20, § 3.4): the `measured`
//! part of the plan document, from the facts of the run that made the result the plan
//! serves. They say what that run did on this machine, not what another run will do.

use everygraph_kernels::result::RunFacts;
use serde_json::{Value, json};

use super::document::to_f64;

/// Seconds of `ns` nanoseconds.
fn seconds(ns: u64) -> f64 {
    to_f64(ns) / 1e9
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
