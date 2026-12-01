// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The facts of a result's run (`everygraph_kernels::result`) as a person reads them and
//! as the documents of `run` and `info` hold them (`docs/ux-contract.md` P-9).

use everygraph_engine::run::{RunFacts, Table};
use everygraph_kernels::result::{Fact, FactSpec, regime_name};
use serde_json::{Value, json};

use crate::render::{Style, count};

/// The facts of `table` that have a phrase, as a person reads them (§ 4.1): only those of
/// the summary when `summary`; the detail of the phase line otherwise.
pub(crate) fn facts_text(table: &Table, summary: bool, style: Style) -> String {
    table
        .facts()
        .filter(|(f, _)| f.summary || !summary)
        .filter_map(|(f, v)| phrase(f, v))
        .collect::<Vec<_>>()
        .join(style.dot())
}

/// Fact `fact` in the words of `spec`.
pub(crate) fn phrase(spec: &FactSpec, fact: Fact) -> Option<String> {
    let (one, many) = spec.phrase?;
    let (n, text) = match fact {
        Fact::Count(n) => (n, count(n)),
        Fact::Real(x) => (2, x.to_string()),
        Fact::Bool(_) => return None,
    };
    Some(if n == 1 { one } else { many }.replace("{}", &text))
}

pub(crate) fn fact_json(fact: Fact) -> Value {
    match fact {
        Fact::Count(n) => n.into(),
        Fact::Real(x) => serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number),
        Fact::Bool(b) => b.into(),
    }
}

/// The facts of the summary, or `null` when there are none.
pub(crate) fn summary_json(table: &Table) -> Value {
    let summary: serde_json::Map<String, Value> = table
        .facts()
        .filter(|(f, _)| f.summary)
        .map(|(f, v)| (f.name.to_owned(), fact_json(v)))
        .collect();
    if summary.is_empty() {
        Value::Null
    } else {
        Value::Object(summary)
    }
}

/// What the executor measured of the run (`meta.run`), its absent facts left out, with
/// the error of the memory estimate (P-9).
pub(crate) fn run_json(run: &RunFacts) -> Value {
    let mut out = serde_json::Map::new();
    let mut put = |k: &str, v: Option<Value>| {
        if let Some(v) = v {
            out.insert(k.to_owned(), v);
        }
    };
    put("regime", run.regime.map(|r| regime_name(r).into()));
    put("read_mode", run.read_mode.clone().map(Value::from));
    put("resident_share", run.resident_share.map(Value::from));
    put("threads", run.threads.map(Value::from));
    let reserved: serde_json::Map<String, Value> = run
        .reserved
        .iter()
        .map(|(p, b)| (p.clone(), (*b).into()))
        .collect();
    put(
        "reserved_bytes",
        (!run.reserved.is_empty()).then(|| reserved.into()),
    );
    put("estimate_bytes", run.estimate.map(Value::from));
    put("peak_memory_bytes", run.peak.map(Value::from));
    if let (Some(estimate), Some(peak)) = (run.estimate, run.peak) {
        let absolute = i64::try_from(i128::from(estimate) - i128::from(peak)).ok();
        put(
            "estimate_error",
            Some(json!({"relative": run.estimate_error(), "absolute": absolute})),
        );
    }
    put("passes_counted", run.passes_counted.map(Value::from));
    put("passes", run.passes.map(Value::from));
    put("bytes_read", run.bytes_read.map(Value::from));
    let rates: serde_json::Map<String, Value> = run
        .rates
        .iter()
        .map(|(n, r)| (n.clone(), (*r).into()))
        .collect();
    put("rates", (!run.rates.is_empty()).then(|| rates.into()));
    let adaptations: Vec<Value> = run
        .adaptations
        .iter()
        .map(|a| json!({"pass": a.pass, "what": a.what, "why": a.why}))
        .collect();
    put(
        "adaptations",
        (!run.adaptations.is_empty()).then(|| adaptations.into()),
    );
    put("wall_ns", run.wall_ns.map(Value::from));
    put("cpu_ns", run.cpu_ns.map(Value::from));
    Value::Object(out)
}
