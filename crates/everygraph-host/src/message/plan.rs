// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The words of a plan document: why it reads as it does, its regime, and its steps.

use everygraph_core::NoDirect;
use serde_json::Value;

use super::engine::figure;
use crate::text::{size, size_up};

/// Why a plan reads its edges in its read mode (`regime.read_mode_because`).
pub(crate) fn read_because(b: &Value) -> Option<String> {
    let bytes = || size(figure(&b["bytes"]));
    let no = |why: NoDirect| why.why().to_owned();
    Some(match b["code"].as_str()? {
        "map" => "in place, through the graph file's memory map".to_owned(),
        "memory" => "in place, from memory".to_owned(),
        "forced" => "forced".to_owned(),
        "cached" => format!("the page cache holds {} of the edges", bytes()),
        "fits" => format!("the page cache can keep the edges: {} free", bytes()),
        "too_small" => format!("the page cache cannot keep the edges: {} free", bytes()),
        "budget" => format!(
            "the budget lacks {} to read through the page cache",
            size_up(figure(&b["bytes"]))
        ),
        "platform" => no(NoDirect::Platform),
        "memory_backed" => no(NoDirect::MemoryBacked),
        "refused" => no(NoDirect::Refused),
        "unopened" => no(NoDirect::Unopened),
        _ => "the free memory is not known".to_owned(),
    })
}

/// Why the regime is what it is (P-6, `regime.because`), for a working set of `ratio`
/// times the budget, of a build when `build`.
pub(crate) fn regime_because(b: &Value, ratio: f64, build: bool) -> String {
    let rest = if build {
        "the rest of the build"
    } else {
        "the state"
    };
    match b["code"].as_str().unwrap_or_default() {
        "forced" => "forced".to_owned(),
        "no_figure" => "the system reports no memory figure".to_owned(),
        "fits" => "the graph fits the memory budget".to_owned(),
        "build_fits" => format!("the graph fits the memory budget ({ratio:.1}×)"),
        "cached" => "the page cache holds the graph".to_owned(),
        "cache_keeps" => format!(
            "the page cache can keep the graph: {} free",
            size(figure(&b["bytes"]))
        ),
        _ => match b["bytes"].as_u64() {
            Some(left) => format!(
                "the graph is {ratio:.1}× the memory budget, and {rest} leaves {} of it",
                size(left)
            ),
            None => format!("the graph is {ratio:.1}× the memory budget"),
        },
    }
}

/// What a plan's step does (`steps[].how`).
pub(crate) fn work(how: &Value) -> Option<String> {
    let calls = how["for"] == "calls";
    Some(match how["code"].as_str()? {
        "unbounded" => format!(
            "and the {}: no bound",
            how["holder"].as_str().unwrap_or_default()
        ),
        "grows" => format!(
            "up to {} more, then {} of scratch",
            size(figure(&how["more_bytes"])),
            size(figure(&how["scratch_bytes"]))
        ),
        "built" if calls => "once, kept for later calls".to_owned(),
        "built" => "once, kept for the next searches".to_owned(),
        "held" if calls => "kept from an earlier call".to_owned(),
        "held" => "kept from an earlier search".to_owned(),
        // How often the passes read the lists (P-8): the bound of an open-ended one.
        "passes" => {
            let (low, high) = (figure(&how["low"]), figure(&how["high"]));
            if high == 0 {
                "no pass".to_owned()
            } else {
                let unit = if high == 1 { "pass" } else { "passes" };
                let bound = if low == high { "" } else { "at most " };
                format!("{bound}{high} {unit}")
            }
        }
        _ => how["words"].as_str().unwrap_or_default().to_owned(),
    })
}
