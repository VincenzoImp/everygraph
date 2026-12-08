// SPDX-License-Identifier: Apache-2.0 OR MIT

//! What the monitor reads of the process and of its control group. The monitor's steps
//! against a ledger run in `everygraph-memtest`'s `tests/monitor.rs`, in a scope of
//! their own.

#![forbid(unsafe_code)]

use std::io;
use std::path::Path;
use std::sync::Arc;

use everygraph_core::Budget;
use everygraph_io::{Monitor, Reading, own_anon, own_group};

/// On Linux the process states its anonymous memory and, under cgroup v2, its group's
/// figures, which hold at least that memory; elsewhere neither is known.
#[test]
fn the_process_and_its_group_state_their_memory_on_linux() {
    let anon = own_anon();
    assert_eq!(anon.is_some_and(|a| a > 0), cfg!(target_os = "linux"));
    if let Some(group) = own_group() {
        let reading = Reading::of(&group).unwrap();
        assert!(
            reading.current >= reading.anon && reading.anon > 0,
            "{reading:?}"
        );
    }
    assert!(own_group().is_none() || cfg!(any(target_os = "linux", target_os = "android")));
}

/// A group that cannot be read is an error that names the file.
#[test]
fn a_missing_group_is_an_error_that_names_the_file() {
    let error = Reading::of(Path::new("/nonexistent/everygraph-group")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(error.to_string().contains("memory.current"), "{error}");
}

/// Dropping a monitor stops its thread at once, after however many steps it took.
#[test]
fn a_monitor_stops_when_dropped() {
    let monitor = Monitor::start(Arc::new(Budget::new(1 << 30)), 0, false);
    let seen = monitor.seen();
    assert!(seen.drifts <= seen.steps);
    drop(monitor);
}
