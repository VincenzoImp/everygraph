// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The text the package prints and its exceptions say, from the renderer the command
//! line shares (`everygraph_host::render`, `docs/ux-contract.md` H-0), in the Python
//! surface and the `plain` rendering, and the sizes the package reads and writes.

use everygraph_host::message::{Left, Way};
use everygraph_host::render::{Event, Made, Surface, render};
use everygraph_host::text::{self, Style};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use serde_json::Value;

/// The width Python's text is broken at (W-1).
const WIDTH: usize = 80;

/// The text of `events` as Python prints it.
pub(crate) fn python(events: &[Event<'_>]) -> String {
    render(events, Surface::Python, Style::PLAIN, WIDTH)
}

fn json(text: &str) -> PyResult<Value> {
    serde_json::from_str(text).map_err(|e| PyValueError::new_err(e.to_string()))
}

/// The headline of an operation on a graph from its plan document, and with `long` its
/// plan block (§ 3.4).
#[pyfunction]
pub(crate) fn plan_text(document: &str, long: bool) -> PyResult<String> {
    let document = json(document)?;
    Ok(python(&[Event::Plan {
        document: &document,
        long,
    }]))
}

/// The line of a phase that ended: done in `seconds`, or kept when `None` (§ 4.2).
#[pyfunction]
#[pyo3(signature = (name, detail, seconds))]
pub(crate) fn phase_line(name: &str, detail: &str, seconds: Option<f64>) -> String {
    python(&[Event::Phase {
        name,
        detail,
        seconds,
    }])
}

/// The stop block of the `stopped` object of a stop event (§ 5.4).
#[pyfunction]
pub(crate) fn stop_text(stopped: &str, written: &str) -> PyResult<String> {
    let stopped = json(stopped)?;
    Ok(python(&[Event::Stopped {
        stopped: &stopped,
        written,
    }]))
}

/// The text of an exception from its error document (M-3), with no line end after its
/// last line, which says that nothing was written, or nothing changed.
#[pyfunction]
pub(crate) fn error_text(document: &str, written: bool) -> PyResult<String> {
    let document = json(document)?;
    let left = if written { Left::Written } else { Left::Changed };
    let text = python(&[Event::Error {
        document: &document,
        left: &left,
    }]);
    Ok(text.trim_end_matches('\n').to_owned())
}

/// The text of a warning (§ 6.2), on one line with no line end.
#[pyfunction]
pub(crate) fn warning_text(message: &str, why: &str, continuing: &str) -> String {
    let ways: [Way; 0] = [];
    let text = python(&[Event::Warning {
        message,
        why,
        ways: &ways,
        continuing,
    }]);
    text.trim_end_matches('\n').to_owned()
}

/// What a read made (G-11): its name, its facts, its time, what was dropped and merged,
/// and the graph file it can be opened from again.
#[pyfunction]
#[pyo3(signature = (name, facts, seconds, dropped, merged, file))]
pub(crate) fn made_text(
    name: String,
    facts: Vec<String>,
    seconds: f64,
    dropped: Vec<String>,
    merged: u64,
    file: Option<String>,
) -> String {
    let made = Made {
        name,
        facts,
        seconds,
        dropped,
        merged,
        file,
    };
    python(&[Event::Made(&made)])
}

/// `n` and its noun, singular for one.
#[pyfunction]
pub(crate) fn counted(n: u64, one: &str, many: &str) -> String {
    text::counted(n, one, many)
}

/// An exact size or a budget (§ 2.6).
#[pyfunction]
pub(crate) fn size(bytes: u64) -> String {
    text::size(bytes)
}

/// A budget as it can be typed (P-14).
#[pyfunction]
pub(crate) fn typed(bytes: u64) -> String {
    text::typed(bytes)
}

/// A duration (§ 2.6).
#[pyfunction]
pub(crate) fn duration(seconds: f64) -> String {
    text::duration(seconds)
}

/// The bytes of a size as it is typed (`docs/api-sketch.md` § 2.3), or `None`.
#[pyfunction]
pub(crate) fn parse_size(text: &str) -> Option<u64> {
    text::parse_size(text)
}
