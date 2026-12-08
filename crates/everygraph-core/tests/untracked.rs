// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The process's ledger of memory reserved, against which heap beyond it is measured
//! (`everygraph_core::untracked`, `docs/ux-contract.md` P-21). Alone in its test binary:
//! the ledger is global to the process.

#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::disallowed_macros
)]

use std::sync::Arc;

use everygraph_core::{Budget, Memory, MemoryKind, PROCESS_ITSELF, untracked};

const ANON: MemoryKind = MemoryKind::Anonymous;

/// The ledger counts each byte a call reserves once: a call's own reservations, in its
/// budget, but neither the root's part for its calls (their claims) nor the process's
/// part of the reserve; and once released, nothing. The heap a counting allocator
/// reports is measured against it, over the window of the oldest measurement alive.
#[test]
fn the_ledger_counts_each_reserved_byte_once() {
    let measure = untracked::Measure::start();
    assert_eq!(measure.peak(), None, "no allocator counts yet");
    let root = Arc::new(Budget::new(1 << 20));
    let itself = Memory::from(Arc::clone(&root))
        .reserve(PROCESS_ITSELF, ANON, 1_000)
        .unwrap();
    // The claim, booked in the root, is larger than what the call reserves of it.
    let call = Memory::from(Arc::new(Budget::within(&root, 1 << 19, 8_000).unwrap()));
    let state = call.reserve("state", ANON, 5_000).unwrap();
    let file = call.reserve("map", MemoryKind::FileBacked, 7_000).unwrap();
    untracked::allocated(9_000);
    assert_eq!(measure.peak(), Some(4_000));
    drop((state, file, itself, call));
    untracked::allocated(4_001);
    assert_eq!(measure.peak(), Some(4_001), "released, nothing is counted");

    // A measurement that starts after the last one ended sees only its own window; one
    // that starts while another runs shares the older window.
    drop(measure);
    let measure = untracked::Measure::start();
    assert_eq!(measure.peak(), Some(0));
    untracked::allocated(300);
    let inner = untracked::Measure::start();
    untracked::allocated(100);
    assert_eq!((measure.peak(), inner.peak()), (Some(300), Some(300)));
}
