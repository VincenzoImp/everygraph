// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The registry as the package reads it (`everygraph_engine::listing`): each operation's
//! name, doc line, parameters, flags, columns and facts, from which the package makes
//! its `Graph` methods; and a call of an operation from the values the package gives,
//! each read by its parameter's type.

use everygraph_engine::{Listed, run::Call};
use everygraph_kernels::operation::{Literal, Range, Type, Value};
use everygraph_kernels::result::ColumnSpec;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

/// Every operation of the registry, in the order the help lists them: a `dict` each.
#[pyfunction]
pub(crate) fn operations(py: Python<'_>) -> PyResult<Bound<'_, PyList>> {
    let items = everygraph_engine::listing()
        .iter()
        .map(|l| describe(py, l))
        .collect::<PyResult<Vec<_>>>()?;
    PyList::new(py, items)
}

/// `listed` as a `dict`: `name`, `doc`, `domain`, `params`, `flags` (`(flag, dict)`
/// each, the `dict` of the entry it selects), `columns` and `directed_columns`
/// (`(name, doc)` each), and `facts` (`(name, doc)` each).
fn describe<'py>(py: Python<'py>, listed: &Listed) -> PyResult<Bound<'py, PyDict>> {
    let entry = listed.entry;
    let out = PyDict::new(py);
    out.set_item("name", entry.name)?;
    out.set_item("doc", entry.doc)?;
    out.set_item("domain", listed.domain.name())?;
    let params = PyList::empty(py);
    for p in entry.params {
        let param = PyDict::new(py);
        let (ty, choices): (&str, &[&str]) = match p.ty {
            Type::Bool => ("bool", &[]),
            Type::Count => ("count", &[]),
            Type::Int => ("int", &[]),
            Type::Real => ("real", &[]),
            Type::Node => ("node", &[]),
            Type::Nodes => ("nodes", &[]),
            Type::Choice(choices) => ("choice", choices),
            Type::Property => ("property", &[]),
        };
        param.set_item("name", p.name)?;
        param.set_item("type", ty)?;
        param.set_item("choices", choices)?;
        param.set_item("required", p.default.is_none())?;
        param.set_item("default", p.default.map(|d| literal(py, d)).transpose()?)?;
        param.set_item("doc", p.doc)?;
        match p.range {
            Some(Range::Whole(a, b)) => param.set_item("range", (a, b))?,
            Some(Range::Real(a, b)) => param.set_item("range", (a, b))?,
            None => param.set_item("range", py.None())?,
        }
        param.set_item("range_text", p.range.map(|r| r.to_string()))?;
        params.append(param)?;
    }
    out.set_item("params", params)?;
    let flags = listed
        .flags
        .iter()
        .map(|(f, l)| Ok((*f, describe(py, l)?)))
        .collect::<PyResult<Vec<_>>>()?;
    out.set_item("flags", flags)?;
    let columns = |specs: &[ColumnSpec]| -> Vec<(&str, &str)> {
        specs.iter().map(|c| (c.name, c.doc)).collect()
    };
    out.set_item("columns", columns(listed.undirected))?;
    out.set_item("directed_columns", columns(listed.directed))?;
    let facts: Vec<(&str, &str)> = listed.facts.iter().map(|f| (f.name, f.doc)).collect();
    out.set_item("facts", facts)?;
    Ok(out)
}

/// A declared value as Python's.
fn literal(py: Python<'_>, value: Literal) -> PyResult<Bound<'_, PyAny>> {
    Ok(match value {
        Literal::Unset => py.None().into_bound(py),
        Literal::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
        Literal::Count(x) => x.into_pyobject(py)?.into_any(),
        Literal::Int(x) => x.into_pyobject(py)?.into_any(),
        Literal::Real(x) => x.into_pyobject(py)?.into_any(),
        Literal::Choice(c) => c.into_pyobject(py)?.into_any(),
    })
}

/// The call of the operation `name` with `params` by name, the others at their
/// defaults.
///
/// # Errors
///
/// `ValueError` for a name or a parameter that no entry of the registry has, or a value
/// its parameter does not take; `TypeError` for a value not of its type.
pub(crate) fn call(name: &str, params: &Bound<'_, PyDict>) -> PyResult<Call> {
    let entries: Vec<_> = everygraph_engine::operations()
        .into_iter()
        .filter(|e| e.name == name)
        .collect();
    let mut given = Vec::with_capacity(params.len());
    for (key, value) in params {
        let key: String = key.extract()?;
        // A flag selects an entry of the name: it is a `bool`.
        let ty = entries
            .iter()
            .flat_map(|e| e.params)
            .find(|p| p.name == key)
            .map(|p| p.ty)
            .or_else(|| {
                entries
                    .iter()
                    .any(|e| e.flag == Some(&key))
                    .then_some(Type::Bool)
            })
            .ok_or_else(|| PyValueError::new_err(format!("{name} has no parameter {key}")))?;
        given.push((key, self::value(ty, &value)?));
    }
    everygraph_engine::call(name, given.iter().map(|(k, v)| (k.as_str(), v.clone())))
        .map_err(|e| PyValueError::new_err(e.to_string()))
}

/// `value` as a value of type `ty`; `None` is unset.
fn value(ty: Type, value: &Bound<'_, PyAny>) -> PyResult<Value> {
    if value.is_none() {
        return Ok(Value::Unset);
    }
    Ok(match ty {
        Type::Bool => Value::Bool(value.extract()?),
        Type::Count => Value::Count(value.extract()?),
        Type::Int => Value::Int(value.extract()?),
        Type::Real => Value::Real(value.extract()?),
        Type::Node => Value::Node(value.extract()?),
        Type::Nodes => Value::Nodes(value.extract()?),
        Type::Choice(choices) => {
            let chosen: String = value.extract()?;
            let found = choices.iter().find(|c| **c == chosen);
            Value::Choice(found.copied().ok_or_else(|| {
                PyValueError::new_err(format!("{chosen:?} is not one of {choices:?}"))
            })?)
        }
        Type::Property => Value::Text(value.extract()?),
    })
}
