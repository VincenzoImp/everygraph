// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The facts of a result's run (`everygraph_kernels::result`) as a person reads them and
//! as the documents of `run` and `info` hold them (`docs/ux-contract.md` P-9).

use everygraph_engine::run::Table;
use everygraph_kernels::result::{Fact, FactSpec};
use serde_json::Value;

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
