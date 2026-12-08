// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Reservations and the report of one budget: what is refused, what is held after each
//! change, and the per-purpose lines.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use everygraph_core::{
    Budget, InsufficientBudget, Memory, MemoryAccountant, MemoryError, MemoryKind, Reservation, par,
};
use proptest::prelude::*;

use crate::support::config;

const PURPOSES: [&str; 3] = ["ranks", "frontier", "mapped"];

/// A change to the reservations of one budget. An index picks a live reservation,
/// modulo their number.
#[derive(Clone, Debug)]
enum Op {
    Reserve(usize, MemoryKind, u64),
    Grow(usize, u64),
    Shrink(usize, u64),
    Resize(usize, u64),
    Drop(usize),
}

/// Sizes around the limit, beyond a 32-bit address space, and at the top of `u64`.
fn bytes(limit: u64) -> impl Strategy<Value = u64> {
    prop_oneof![
        4 => 0..=limit.saturating_add(2).min(300),
        1 => Just(1_u64 << 40),
        1 => Just(u64::MAX - 1),
        1 => Just(u64::MAX),
    ]
}

fn op(limit: u64) -> impl Strategy<Value = Op> {
    let kind = prop_oneof![
        3 => Just(MemoryKind::Anonymous),
        1 => Just(MemoryKind::FileBacked)
    ];
    prop_oneof![
        3 => (0..PURPOSES.len(), kind, bytes(limit)).prop_map(|(p, k, b)| Op::Reserve(p, k, b)),
        2 => (any::<usize>(), bytes(limit)).prop_map(|(i, b)| Op::Grow(i, b)),
        2 => (any::<usize>(), bytes(limit)).prop_map(|(i, b)| Op::Shrink(i, b)),
        2 => (any::<usize>(), bytes(limit)).prop_map(|(i, b)| Op::Resize(i, b)),
        1 => any::<usize>().prop_map(Op::Drop),
    ]
}

fn ops() -> impl Strategy<Value = (u64, Vec<Op>)> {
    prop_oneof![1_u64..200, Just(u64::MAX)]
        .prop_flat_map(|limit| (Just(limit), prop::collection::vec(op(limit), 0..40)))
}

/// What the budget must hold: the rules of `Budget` written plainly. Anonymous bytes
/// are limited; file-backed bytes are counted, never limited, and their counters
/// saturate.
#[derive(Default)]
struct Model {
    limit: u64,
    used: u64,
    peak: u64,
    file: u64,
    file_peak: u64,
    /// (purpose, file-backed) to (current, peak), for each pair ever granted bytes.
    lines: BTreeMap<(&'static str, bool), (u64, u64)>,
}

impl Model {
    fn grow(
        &mut self,
        purpose: &'static str,
        kind: MemoryKind,
        held: u64,
        more: u64,
    ) -> Result<(), InsufficientBudget> {
        if more == 0 {
            return Ok(());
        }
        let refused = InsufficientBudget::new(purpose, more, self.limit - self.used);
        held.checked_add(more).ok_or(refused)?;
        let file = kind == MemoryKind::FileBacked;
        if file {
            self.file = self.file.saturating_add(more);
            self.file_peak = self.file_peak.max(self.file);
        } else {
            let total = self.used.checked_add(more).filter(|&t| t <= self.limit);
            self.used = total.ok_or(refused)?;
            self.peak = self.peak.max(self.used);
        }
        let line = self.lines.entry((purpose, file)).or_default();
        line.0 = line.0.saturating_add(more);
        line.1 = line.1.max(line.0);
        Ok(())
    }

    fn shrink(&mut self, purpose: &'static str, kind: MemoryKind, less: u64) {
        if less == 0 {
            return;
        }
        let file = kind == MemoryKind::FileBacked;
        if file {
            self.file = self.file.saturating_sub(less);
        } else {
            self.used -= less;
        }
        let line = self.lines.get_mut(&(purpose, file)).unwrap();
        line.0 = line.0.saturating_sub(less);
    }
}

proptest! {
    #![proptest_config(config())]

    /// Any sequence of reservations, growths, shrinks, resizes and drops on one budget
    /// holds what a plain model of the rules holds after each step: a refusal names the
    /// bytes asked and those available and changes nothing; the limit, the peaks, the
    /// file-backed bytes and the line of each purpose follow; a reservation states its
    /// bytes; and once all are dropped nothing is held.
    #[test]
    fn a_budget_holds_what_its_reservations_state((limit, ops) in ops()) {
        let budget = Arc::new(Budget::new(limit));
        let memory = Memory::from(Arc::clone(&budget));
        let mut model = Model { limit, ..Model::default() };
        let mut live: Vec<Reservation> = Vec::new();
        for op in ops {
            let pick = |i: usize, live: &[Reservation]| (!live.is_empty()).then(|| i % live.len());
            match op {
                Op::Reserve(p, kind, bytes) => {
                    let expected = model.grow(PURPOSES[p], kind, 0, bytes);
                    let got = memory.reserve(PURPOSES[p], kind, bytes);
                    prop_assert_eq!(got.as_ref().map(Reservation::bytes).map_err(|e| *e), expected.map(|()| bytes));
                    live.extend(got);
                }
                Op::Grow(i, more) => if let Some(i) = pick(i, &live) {
                    let r = &mut live[i];
                    let expected = model.grow(r.purpose(), r.kind(), r.bytes(), more);
                    prop_assert_eq!(r.try_grow(more), expected);
                }
                Op::Shrink(i, less) => if let Some(i) = pick(i, &live) {
                    let r = &mut live[i];
                    model.shrink(r.purpose(), r.kind(), less.min(r.bytes()));
                    r.shrink(less);
                }
                Op::Resize(i, bytes) => if let Some(i) = pick(i, &live) {
                    let r = &mut live[i];
                    let held = r.bytes();
                    let expected = if bytes >= held {
                        model.grow(r.purpose(), r.kind(), held, bytes - held).map(|()| bytes)
                    } else {
                        model.shrink(r.purpose(), r.kind(), held - bytes);
                        Ok(bytes)
                    };
                    prop_assert_eq!(r.try_resize(bytes).map(|()| r.bytes()), expected);
                    prop_assert_eq!(r.bytes(), expected.unwrap_or(held));
                }
                Op::Drop(i) => if let Some(i) = pick(i, &live) {
                    let r = live.swap_remove(i);
                    model.shrink(r.purpose(), r.kind(), r.bytes());
                }
            }
            prop_assert_eq!((budget.used(), budget.peak()), (model.used, model.peak));
            prop_assert_eq!(memory.available(), limit - model.used);
            let report = budget.report();
            prop_assert_eq!((report.limit, report.used, report.peak), (limit, model.used, model.peak));
            prop_assert_eq!((report.file_backed, report.file_backed_peak), (model.file, model.file_peak));
            let lines: Vec<_> = report
                .purposes
                .iter()
                .map(|l| ((l.purpose, l.kind == MemoryKind::FileBacked), (l.current, l.peak)))
                .collect();
            let expected: Vec<_> = model.lines.iter().map(|(&k, &v)| (k, v)).collect();
            prop_assert_eq!(lines, expected);
        }
        drop(live);
        prop_assert_eq!(budget.used(), 0);
    }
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
