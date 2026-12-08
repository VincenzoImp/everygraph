// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The clock of a call: its readings never go back, the time a call leaves out is not
//! counted, the thread's processor time grows with its work, and the wall time a file
//! records is after 2020. Only orders are checked, never a duration.

#![forbid(unsafe_code)]

use everygraph_core::Clock;
use everygraph_io::{CallClock, now_ns};

/// Busy work until `clock` reads past `ns`, so that time passes without a sleep; the
/// reading.
fn until_past(clock: &CallClock, ns: u64) -> u64 {
    let mut spins = 0_u64;
    loop {
        spins = std::hint::black_box(spins + 1);
        let now = clock.now_ns();
        if now > ns {
            return now;
        }
    }
}

/// A reference clock started first reads at least as much as the call's clock plus all
/// the time the call left out. The left-out part lasts longer than everything before it
/// and at least 5 ms, so a call that counted it would read more than the reference
/// allows. The left-out part's value comes back.
#[test]
fn time_left_out_of_a_call_is_not_counted() {
    let reference = CallClock::start();
    let mut call = CallClock::start();
    let before = reference.now_ns();
    let mut inside = 0;
    let out = call.leave_out(|| {
        inside = until_past(&CallClock::start(), before.max(5_000_000));
        "value"
    });
    assert_eq!(out, "value");
    let read = call.now_ns();
    assert!(
        reference.now_ns() >= read + inside,
        "the call counted part of the {inside} ns it left out"
    );
}

/// Readings of the wall time and of the thread's processor time never go back, and the
/// processor time grows with busy work on Linux, macOS and Windows.
#[test]
fn readings_never_go_back_and_processor_time_grows_with_work() {
    let clock = CallClock::start();
    let by_reference: &dyn Clock = &clock;
    let mut last = clock.now_ns();
    for _ in 0..100 {
        let now = by_reference.now_ns();
        assert!(now >= last);
        last = now;
    }
    let before = clock.thread_cpu_ns();
    assert_eq!(
        before.is_some(),
        cfg!(any(unix, windows)),
        "the platform states the thread's time"
    );
    // Windows counts in ticks of about 15.6 ms: work until the reading moves.
    while let Some(start) = before
        && clock.thread_cpu_ns().unwrap() <= start
    {
        until_past(&clock, clock.now_ns());
    }
    assert!(clock.thread_cpu_ns() >= before);
}

/// The wall time a file records is after 2020-01-01 (1.577e18 ns since 1970).
#[test]
fn the_recorded_wall_time_is_after_2020() {
    assert!(now_ns().is_some_and(|ns| ns > 1_577_836_800_000_000_000));
}
