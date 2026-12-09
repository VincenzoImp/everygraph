// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The terms of the reserve that each figure of the kernel's memory of a cell is checked
//! against (ADR 0035, decision 6). What the cell ran on and what the kernel held for it
//! are `everygraph_host::system_json` and `everygraph_host::kernel_json`.

use everygraph_core::{FileBytes, ledger_within, reserve};
use serde_json::{Value, json};

/// A reserve of `bytes` (`docs/ux-contract.md` P-21) on `threads` threads that hold
/// `files` through the system, and the part of it that each figure of the kernel is
/// checked against: the page tables their term, the page cache's index its term, the
/// kernel's memory the whole. The terms are taken from `everygraph_core::reserve` itself,
/// so that a term taken out of it is a term of 0 here.
#[must_use]
pub fn terms(threads: usize, files: FileBytes, bytes: u64) -> Value {
    let read = FileBytes { mapped: 0, ..files };
    let index = reserve(0, read, 0) - reserve(0, FileBytes::NONE, 0);
    json!({
        "bytes": bytes,
        "page_tables_bytes": bytes.saturating_sub(reserve(threads, FileBytes::NONE, 0) + index),
        "index_bytes": index,
    })
}

/// The reserve that a `budget` leaves beside its ledger on `threads` threads that map
/// `mapped` bytes of files, with its [`terms`].
#[must_use]
pub fn budget_terms(budget: u64, threads: usize, mapped: u64) -> Value {
    let files = FileBytes::mapped(mapped);
    let ledger = ledger_within(budget, threads, files);
    terms(threads, files, reserve(threads, files, ledger))
}

#[cfg(test)]
mod tests {
    use super::{FileBytes, reserve, terms};

    /// The terms add up to the reserve of `everygraph_core::reserve`, each its own part
    /// of P-21's formula: `(m + l) / 511` of page tables for the bytes mapped and
    /// `m / 435` of index for the bytes read through the page cache.
    #[test]
    fn the_terms_are_the_parts_of_the_reserve() {
        let (threads, ledger) = (4, 1 << 28);
        let files = FileBytes {
            mapped: 1 << 29,
            cached: 1 << 30,
        };
        let bytes = reserve(threads, files, ledger);
        let t = terms(threads, files, bytes);
        let index = t["index_bytes"].as_u64().unwrap();
        let tables = t["page_tables_bytes"].as_u64().unwrap();
        assert_eq!(index, (1_u64 << 30).div_ceil(435));
        assert_eq!(tables, ((1_u64 << 29) + (1 << 28)).div_ceil(511));
        assert_eq!(bytes, reserve(threads, FileBytes::NONE, 0) + index + tables);
    }
}
