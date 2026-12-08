// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Reservations and the report of one budget: what is refused, what is held after each
//! change, and the per-purpose lines.

use std::sync::atomic::Ordering;

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryAccountant, MemoryError, MemoryKind, par,
};

use crate::support::budget;

#[test]
fn a_refused_reservation_reports_the_shortfall_and_reserves_nothing() {
    let (budget, memory) = budget(100);
    let ranks = memory.reserve("ranks", MemoryKind::Anonymous, 60).unwrap();
    assert_eq!(memory.available(), 40);

    let refused = memory
        .reserve("frontier", MemoryKind::Anonymous, 41)
        .unwrap_err();
    assert_eq!(refused, InsufficientBudget::new("frontier", 41, 40));
    assert_eq!(budget.used(), 60);

    drop(ranks);
    let frontier = memory
        .reserve("frontier", MemoryKind::Anonymous, 41)
        .unwrap();
    assert_eq!(memory.available(), 59);
    assert_eq!(frontier.bytes(), 41);
}

#[test]
fn a_reservation_grows_shrinks_and_is_given_back_on_drop() {
    let (budget, memory) = budget(100);
    let mut held = memory.reserve("state", MemoryKind::Anonymous, 10).unwrap();
    held.try_grow(50).unwrap();
    assert_eq!((held.bytes(), budget.used()), (60, 60));

    // A refused growth keeps what was held.
    assert_eq!(
        held.try_grow(41).unwrap_err(),
        InsufficientBudget::new("state", 41, 40)
    );
    assert_eq!((held.bytes(), budget.used()), (60, 60));

    held.shrink(15);
    assert_eq!((held.bytes(), budget.used()), (45, 45));
    held.shrink(1000);
    assert_eq!((held.bytes(), budget.used()), (0, 0));

    held.try_resize(70).unwrap();
    held.try_resize(30).unwrap();
    assert_eq!((held.bytes(), budget.used()), (30, 30));
    drop(held);
    assert_eq!(budget.used(), 0);
    assert_eq!(budget.peak(), 70);
}

/// File-backed memory is recorded, not limited: a mapping larger than the budget
/// is accepted, and anonymous memory is still refused.
#[test]
fn file_backed_memory_is_recorded_but_not_limited() {
    let (budget, memory) = budget(100);
    let mapped = memory
        .reserve("mapped adjacency", MemoryKind::FileBacked, 1 << 40)
        .unwrap();
    assert_eq!(memory.available(), 100);
    assert_eq!(budget.report().file_backed, 1 << 40);

    let refused = memory
        .reserve("decoded adjacency", MemoryKind::Anonymous, 1 << 40)
        .unwrap_err();
    assert_eq!(refused.purpose, "decoded adjacency");

    drop(mapped);
    let report = budget.report();
    assert_eq!((report.file_backed, report.file_backed_peak), (0, 1 << 40));
    assert_eq!(budget.peak(), 0);
}

/// More than a 32-bit `usize` can count: the request is refused, not truncated.
#[test]
fn requests_beyond_the_address_space_are_expressible() {
    let (_, memory) = budget(1 << 30);
    let refused = memory
        .reserve("offsets", MemoryKind::Anonymous, 1 << 40)
        .unwrap_err();
    assert_eq!(
        refused,
        InsufficientBudget::new("offsets", 1 << 40, 1 << 30)
    );
}

/// A total that overflows `u64` is a refusal, not a wrap-around, even on an
/// unlimited budget.
#[test]
fn a_reservation_that_would_overflow_is_refused() {
    let memory = Memory::unlimited();
    let mut held = memory
        .reserve("state", MemoryKind::Anonymous, u64::MAX - 1)
        .unwrap();
    assert!(held.try_grow(2).is_err());
    assert_eq!(held.bytes(), u64::MAX - 1);
}

#[test]
fn the_errors_read_as_sentences() {
    let refused = InsufficientBudget::new("pagerank ranks", 4096, 1024);
    assert_eq!(
        refused.to_string(),
        "4096 bytes needed for pagerank ranks but only 1024 bytes of the memory budget are available"
    );
    assert_eq!(MemoryError::from(refused).to_string(), refused.to_string());
    assert_eq!(
        MemoryError::AllocationFailed {
            purpose: "ranks",
            bytes: 8
        }
        .to_string(),
        "the system could not allocate 8 bytes for ranks, within the memory budget"
    );
}

#[test]
fn the_report_keeps_current_and_peak_per_purpose() {
    let budget = Budget::new(1000);
    budget
        .try_reserve("ranks", MemoryKind::Anonymous, 400)
        .unwrap();
    budget
        .try_reserve("frontier", MemoryKind::Anonymous, 300)
        .unwrap();
    budget.release("frontier", MemoryKind::Anonymous, 300);
    budget
        .try_reserve("frontier", MemoryKind::Anonymous, 100)
        .unwrap();
    budget
        .try_reserve("ranks", MemoryKind::FileBacked, 5000)
        .unwrap();
    assert!(
        budget
            .try_reserve("scratch", MemoryKind::Anonymous, 501)
            .is_err()
    );

    let report = budget.report();
    assert_eq!((report.limit, report.used, report.peak), (1000, 500, 700));
    assert_eq!((report.file_backed, report.file_backed_peak), (5000, 5000));
    let lines: Vec<_> = report
        .purposes
        .iter()
        .map(|p| (p.purpose, p.kind, p.current, p.peak))
        .collect();
    assert_eq!(
        lines,
        [
            ("frontier", MemoryKind::Anonymous, 100, 300),
            ("ranks", MemoryKind::Anonymous, 400, 400),
            ("ranks", MemoryKind::FileBacked, 5000, 5000),
        ],
        "a refused reservation leaves no line"
    );
}

#[test]
#[should_panic(expected = "more than the budget has reserved")]
fn releasing_more_than_reserved_is_a_bug() {
    let budget = Budget::new(100);
    budget.try_reserve("a", MemoryKind::Anonymous, 10).unwrap();
    budget.release("a", MemoryKind::Anonymous, 11);
}

/// Reservations from many chunks at once never exceed the limit, and the books
/// balance at the end.
#[test]
fn concurrent_reservations_respect_the_limit() {
    use std::num::NonZeroUsize;
    use std::sync::atomic::AtomicU64;

    let budget = Budget::new(1000);
    let granted = AtomicU64::new(0);
    par::for_each_range(64, NonZeroUsize::new(1).unwrap(), |range| {
        for _ in range {
            if budget
                .try_reserve("chunk", MemoryKind::Anonymous, 100)
                .is_ok()
            {
                granted.fetch_add(1, Ordering::Relaxed);
                assert!(budget.used() <= 1000);
                budget.release("chunk", MemoryKind::Anonymous, 100);
            }
        }
    });
    assert!(granted.load(Ordering::Relaxed) >= 1);
    assert_eq!(budget.used(), 0);
    assert!(budget.peak() <= 1000);
}
