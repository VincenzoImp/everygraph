// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The facts of a result's run (`everygraph_kernels::result`) as a person reads them and
//! as the documents of `run` and `info` hold them (`docs/ux-contract.md` P-9).

use everygraph_engine::run::Table;
use everygraph_host::text::phrase;
use everygraph_kernels::result::Fact;
use serde_json::Value;

use crate::render::Style;

/// The facts of `table`'s summary that have a phrase, as a person reads them (§ 4.1).
pub(crate) fn facts_text(table: &Table, style: Style) -> String {
    table
        .facts()
        .filter(|(f, _)| f.summary)
        .filter_map(|(f, v)| phrase(f, v))
        .collect::<Vec<_>>()
        .join(style.dot())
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
